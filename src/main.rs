mod wei;

use std::env;
use wei::format_wei;

fn main() {
    let value = env::args().nth(1).unwrap_or_else(|| "0".to_string());
    match value.parse::<u128>() {
        Ok(wei) => println!("{}", format_wei(wei)),
        Err(_) => {
            eprintln!("weifmt: invalid wei value: {value}");
            std::process::exit(1);
        }
    }
}
