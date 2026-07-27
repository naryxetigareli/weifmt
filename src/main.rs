mod wei;

use std::env;
use std::io::{self, BufRead, BufReader};
use std::process;
use wei::{format_csv_line, format_wei, CSV_HEADER};

const USAGE: &str = "weifmt [OPTIONS] [WEI...]

Options:
  --csv       print wei,ether CSV rows
  -h, --help  show this help
  --version   show the version

With no WEI arguments, values are read one per line from stdin.";

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if let Err(message) = run(&args) {
        eprintln!("weifmt: {message}");
        process::exit(1);
    }
}

fn run(args: &[String]) -> Result<(), String> {
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        println!("{USAGE}");
        return Ok(());
    }
    if args.iter().any(|arg| arg == "--version") {
        println!("weifmt {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let csv = args.iter().any(|arg| arg == "--csv");
    for arg in args {
        if arg == "--csv" {
            continue;
        }
        if arg.starts_with('-') {
            return Err(format!("unknown option: {arg}"));
        }
    }
    let values: Vec<&String> = args.iter().filter(|arg| !arg.starts_with('-')).collect();
    if values.is_empty() {
        let stdin = io::stdin();
        let reader = BufReader::new(stdin.lock());
        let mut wrote_header = false;
        for line in reader.lines() {
            let line = line.map_err(|err| format!("read stdin: {err}"))?;
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            if csv && !wrote_header {
                println!("{CSV_HEADER}");
                wrote_header = true;
            }
            emit(trimmed, csv)?;
        }
        if csv && !wrote_header {
            println!("{CSV_HEADER}");
        }
        return Ok(());
    }
    if csv {
        println!("{CSV_HEADER}");
    }
    for value in values {
        emit(value, csv)?;
    }
    Ok(())
}

fn emit(raw: &str, csv: bool) -> Result<(), String> {
    let wei = raw
        .parse::<u128>()
        .map_err(|_| format!("invalid wei value: {raw}"))?;
    if csv {
        println!("{}", format_csv_line(wei));
    } else {
        println!("{}", format_wei(wei));
    }
    Ok(())
}
