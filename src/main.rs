#[path = "lib.rs"]
mod tool;

use std::env;
use std::io::{self, Read};
use std::process::ExitCode;

use tool::selector_hex;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(code) => ExitCode::from(code),
    }
}

fn run() -> Result<(), u8> {
    let mut csv = false;
    let mut signatures = Vec::new();
    for arg in env::args().skip(1) {
        match arg.as_str() {
            "--help" | "-h" => {
                print_help();
                return Ok(());
            }
            "--version" | "-V" => {
                println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--csv" => csv = true,
            value if value.starts_with('-') => {
                eprintln!("unknown flag: {value}");
                return Err(2);
            }
            value => signatures.push(value.to_string()),
        }
    }

    if signatures.is_empty() {
        let mut input = String::new();
        if io::stdin().read_to_string(&mut input).is_err() {
            eprintln!("failed to read stdin");
            return Err(1);
        }
        signatures = input
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect();
    }

    if signatures.is_empty() {
        eprintln!("no signatures supplied");
        return Err(2);
    }

    let mut rows = Vec::new();
    for signature in &signatures {
        match selector_hex(signature) {
            Ok(selector) => rows.push((signature.clone(), selector)),
            Err(error) => {
                eprintln!("{signature}: {error}");
                return Err(1);
            }
        }
    }

    if csv {
        println!("signature,selector");
        for (signature, selector) in &rows {
            println!("\"{}\",{}", signature, selector);
        }
    } else {
        for (_, selector) in &rows {
            println!("{selector}");
        }
    }
    Ok(())
}

fn print_help() {
    println!("Usage: {} [--csv] <signature>...", env!("CARGO_PKG_NAME"));
    println!("Resolve Solidity function signatures to 4-byte selectors.");
    println!();
    println!("Options:");
    println!("  --csv      write signature,selector rows");
    println!("  -h, --help print this message");
    println!("  -V, --version print package version");
}
