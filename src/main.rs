use std::env;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process;

use schain::resolver::resolve_chain;

const USAGE: &str = "usage: schain [--max-hops N] <path>";

#[derive(Debug)]
struct Options {
    path: PathBuf,
    max_hops: usize,
}

fn main() {
    if let Err(code) = run() {
        process::exit(code);
    }
}

fn run() -> Result<(), i32> {
    let options = match parse_args(env::args_os().skip(1)) {
        Ok(Some(options)) => options,
        Ok(None) => {
            println!("{USAGE}");
            return Ok(());
        }
        Err(message) => {
            eprintln!("{message}");
            eprintln!("{USAGE}");
            return Err(2);
        }
    };

    match resolve_chain(&options.path, options.max_hops) {
        Ok(resolution) => {
            println!("{}", resolution.target.display());
            Ok(())
        }
        Err(error) => {
            eprintln!("{error}");
            Err(1)
        }
    }
}

fn parse_args<I>(args: I) -> Result<Option<Options>, String>
where
    I: IntoIterator<Item = OsString>,
{
    let mut max_hops = 32usize;
    let mut path: Option<PathBuf> = None;
    let mut iter = args.into_iter();

    while let Some(arg) = iter.next() {
        let text = arg.to_str();
        if text == Some("-h") || text == Some("--help") {
            return Ok(None);
        }
        if text == Some("--max-hops") {
            let value = iter
                .next()
                .ok_or_else(|| "missing value for --max-hops".to_string())?;
            max_hops = parse_hops(&value)?;
            continue;
        }
        if let Some(value) = text.and_then(|text| text.strip_prefix("--max-hops=")) {
            max_hops = parse_hops(&OsString::from(value))?;
            continue;
        }
        if arg.to_string_lossy().starts_with('-') {
            return Err(format!("unknown option: {}", arg.to_string_lossy()));
        }
        if path.is_some() {
            return Err("expected exactly one path".to_string());
        }
        path = Some(PathBuf::from(arg));
    }

    if max_hops == 0 {
        return Err("max hops must be greater than zero".to_string());
    }

    let path = path.ok_or_else(|| "missing path".to_string())?;
    Ok(Some(Options { path, max_hops }))
}

fn parse_hops(value: &OsString) -> Result<usize, String> {
    let text = value
        .to_str()
        .ok_or_else(|| "max hops must be valid UTF-8".to_string())?;
    text.parse::<usize>()
        .map_err(|_| "max hops must be a positive integer".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<OsString> {
        values.iter().map(OsString::from).collect()
    }

    #[test]
    fn parses_path_with_defaults() {
        let options = parse_args(args(&["/usr/bin/python3"])).unwrap().unwrap();
        assert_eq!(options.path, PathBuf::from("/usr/bin/python3"));
        assert_eq!(options.max_hops, 32);
    }

    #[test]
    fn parses_max_hops() {
        let options = parse_args(args(&["--max-hops", "4", "/tmp/link"]))
            .unwrap()
            .unwrap();
        assert_eq!(options.max_hops, 4);
    }

    #[test]
    fn rejects_zero_hops() {
        let error = parse_args(args(&["--max-hops", "0", "/tmp/link"])).unwrap_err();
        assert!(error.contains("greater than zero"));
    }
}
