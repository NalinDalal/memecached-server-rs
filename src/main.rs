mod server;
mod store;
mod protocol;

use std::env;
use std::io;

fn main() -> io::Result<()> {
    // default port 11211, override with: -p <port>
    let mut port: u16 = 11211;
    let args = env::args().skip(1).collect::<Vec<_>>();

    let mut i = 0;
    while i < args.len() {
        if args[i] == "-p" && i + 1 < args.len() {
            port = args[i + 1].parse().unwrap_or(11211);
            i += 2;
        } else {
            eprintln!("usage: ccmemcached [-p <port>]");
            return Ok(());
        }
    }

    let addr = format!("127.0.0.1:{}", port);
    let store = store::Store::new();
    server::run(&addr, store)
}

