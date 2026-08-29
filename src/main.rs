#![forbid(unsafe_code)]

mod checksum;

use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    match run(&args) {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(text) => {
            eprintln!("error: {text}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &[String]) -> Result<String, String> {
    if args.len() == 2 && (args[1] == "--help" || args[1] == "-h") {
        return Ok(usage());
    }
    if args.len() != 3 || args[1] != "checksum" {
        return Err(usage());
    }
    checksum::checksum(&args[2]).map_err(|err| err.to_string())
}

fn usage() -> String {
    [
        "usage: cargo run -- checksum <address>",
        "",
        "examples:",
        "  cargo run -- checksum 0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359",
        "  cargo run -- --help",
    ]
    .join("\n")
}
