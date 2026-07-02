use std::env;
use std::path::PathBuf;
use std::process;

use schain::resolver::resolve_chain;

fn main() {
    let mut args = env::args_os().skip(1);
    let path = match args.next() {
        Some(path) => PathBuf::from(path),
        None => {
            eprintln!("usage: schain <path>");
            process::exit(2);
        }
    };

    match resolve_chain(&path, 32) {
        Ok(resolution) => println!("{}", resolution.target.display()),
        Err(error) => {
            eprintln!("{error}");
            process::exit(1);
        }
    }
}
