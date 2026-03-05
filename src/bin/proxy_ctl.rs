use netru::Sysproxy;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.get(1).map(String::as_str) {
        Some("--enable") => {
            let addr = args.get(2).expect("Usage: --enable <host:port>");
            Sysproxy::enable(addr).expect("Failed to enable proxy");
            println!("Proxy enabled: {addr}");
        }
        Some("--disable") => {
            Sysproxy::disable().expect("Failed to disable proxy");
            println!("Proxy disabled");
        }
        Some("--check") => {
            let enabled = Sysproxy::check().expect("Failed to check proxy");
            println!("Proxy enabled: {enabled}");
        }
        _ => {
            eprintln!("Usage:");
            eprintln!("  proxy_ctl --enable 127.0.0.1:6666");
            eprintln!("  proxy_ctl --disable");
            eprintln!("  proxy_ctl --check");
            std::process::exit(1);
        }
    }
}
