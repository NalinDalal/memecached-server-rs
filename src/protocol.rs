use std::str::FromStr;
use std::time::{Duration, Instant};

#[derive(Debug)]
pub enum Command {
    Get { key: String },
    Set     { key: String, flags: u16, exptime: i64, bytes: usize, noreply: bool },
    Add     { key: String, flags: u16, exptime: i64, bytes: usize, noreply: bool },
    Replace { key: String, flags: u16, exptime: i64, bytes: usize, noreply: bool },
    Append  { key: String, flags: u16, exptime: i64, bytes: usize, noreply: bool },
    Prepend { key: String, flags: u16, exptime: i64, bytes: usize, noreply: bool },
}

impl Command {
    pub fn parse(line: &str) -> Result<Command, String> {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.is_empty() { return Err("empty command".into()); }
        let cmd = parts[0].to_ascii_lowercase();

        match cmd.as_str() {
            "get" => {
                if parts.len() != 2 { return Err("usage: get <key>".into()); }
                Ok(Command::Get { key: parts[1].to_string() })
            }
            "set" | "add" | "replace" | "append" | "prepend" => {
                if parts.len() < 5 {
                    return Err("usage: <cmd> <key> <flags> <exptime> <bytes> [noreply]".into());
                }
                let key = parts[1].to_string();
                let flags = u16::from_str(parts[2]).map_err(|_| "flags must be u16")?;
                let exptime = i64::from_str(parts[3]).map_err(|_| "exptime must be i64")?;
                let bytes = usize::from_str(parts[4]).map_err(|_| "bytes must be usize")?;
                let noreply = parts.get(5)
                                   .map(|s| s.to_ascii_lowercase() == "noreply")
                                   .unwrap_or(false);

                Ok(match cmd.as_str() {
                    "set"     => Command::Set     { key, flags, exptime, bytes, noreply },
                    "add"     => Command::Add     { key, flags, exptime, bytes, noreply },
                    "replace" => Command::Replace { key, flags, exptime, bytes, noreply },
                    "append"  => Command::Append  { key, flags, exptime, bytes, noreply },
                    _         => Command::Prepend { key, flags, exptime, bytes, noreply },
                })
            }
            _ => Err(format!("unknown command: {}", cmd)),
        }
    }
}

pub fn exptime_to_deadline(exptime: i64) -> Option<Instant> {
    if exptime == 0 {
        None
    } else if exptime < 0 {
        Some(Instant::now())
    } else {
        Some(Instant::now() + Duration::from_secs(exptime as u64))
    }
}

