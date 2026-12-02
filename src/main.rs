use std::env;
use std::fs;
use std::io::{self, Write};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    for file in &args {
        match fs::read(file) {
            Ok(bytes) => { let mut out = io::stdout(); out.write_all(&bytes).unwrap(); }
            Err(e) => { eprintln!("{}: {}", file, e); }
        }
    }
}