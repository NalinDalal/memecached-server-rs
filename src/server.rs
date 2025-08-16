use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

use crate::protocol::{exptime_to_deadline, Command};
use crate::store::Store;

pub fn run(addr: &str, store: Store) -> io::Result<()> {
    let listener = TcpListener::bind(addr)?;
    eprintln!("listening on {}", addr);

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let store = store.clone();
                thread::spawn(move || {
                    if let Err(e) = handle_client(stream, store) {
                        eprintln!("client error: {}", e);
                    }
                });
            }
            Err(e) => eprintln!("accept error: {}", e),
        }
    }
    Ok(())
}

fn handle_client(stream: TcpStream, store: Store) -> io::Result<()> {
    let peer = stream.peer_addr().ok();
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut writer = stream;

    loop {
        let mut line = Vec::new();
        if read_crlf_line(&mut reader, &mut line)? == 0 {
            // connection closed
            break;
        }

        let line_str = String::from_utf8_lossy(&line);
        let line_trim = line_str.trim_end_matches(['\r', '\n']);
        if line_trim.is_empty() {
            continue;
        }

        match Command::parse(line_trim) {
            Ok(Command::Get { key }) => {
                if let Some((flags, val)) = store.get(&key) {
                    writeln!(writer, "VALUE {} {} {}", key, flags, val.len())?;
                    writer.write_all(&val)?;
                    writer.write_all(b"\r\n")?;
                }
                writer.write_all(b"END\r\n")?;
            }

            Ok(ref cmd @ Command::Set { ref key, flags, exptime, bytes, noreply })
            | Ok(ref cmd @ Command::Add { ref key, flags, exptime, bytes, noreply })
            | Ok(ref cmd @ Command::Replace { ref key, flags, exptime, bytes, noreply })
            | Ok(ref cmd @ Command::Append { ref key, flags, exptime, bytes, noreply })
            | Ok(ref cmd @ Command::Prepend { ref key, flags, exptime, bytes, noreply }) => {
                // read data block
                let mut data = vec![0u8; bytes];
                reader.read_exact(&mut data)?;

                // trailing CRLF
                let mut crlf = [0u8; 2];
                reader.read_exact(&mut crlf)?;
                if crlf != [b'\r', b'\n'] {
                    writeln!(writer, "CLIENT_ERROR bad data chunk")?;
                    continue;
                }

                let deadline = exptime_to_deadline(exptime);
                let exists = store.exists(&key);
                let stored = match cmd {
                    Command::Set { .. } => {
                        store.set(key.clone(), flags, deadline, data);
                        true
                    }
                    Command::Add { .. } => {
                        if exists {
                            false
                        } else {
                            store.set(key.clone(), flags, deadline, data);
                            true
                        }
                    }
                    Command::Replace { .. } => {
                        if exists {
                            store.set(key.clone(), flags, deadline, data);
                            true
                        } else {
                            false
                        }
                    }
                    Command::Append { .. } => store.append(key, data).is_some(),
                    Command::Prepend { .. } => store.prepend(key, data).is_some(),
                    _ => false,
                };

                if !noreply {
                    if stored {
                        writer.write_all(b"STORED\r\n")?;
                    } else {
                        writer.write_all(b"NOT_STORED\r\n")?;
                    }
                }
            }

            Err(e) => {
                writeln!(writer, "CLIENT_ERROR {}", e)?;
            }
        }
    }

    if let Some(p) = peer {
        eprintln!("client {} disconnected", p);
    }
    Ok(())
}

// read a CRLF-terminated line (without CRLF). returns 0 on EOF.
fn read_crlf_line<R: Read>(reader: &mut BufReader<R>, buf: &mut Vec<u8>) -> io::Result<usize> {
    buf.clear();
    let n = reader.read_until(b'\n', buf)?;
    if n == 0 {
        return Ok(0);
    }
    if buf.ends_with(b"\n") {
        buf.pop();
    }
    if buf.ends_with(b"\r") {
        buf.pop();
    }
    Ok(n)
}

