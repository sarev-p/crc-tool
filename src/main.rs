//! Command line front end for the checksum crate.

use std::env;
use std::fs::File;
use std::io::{self, BufReader, Read};
use std::process::ExitCode;

use crc_tool::{adler32_update, crc32_update, Algo};

const USAGE: &str = r"usage: crc <file> [--algo crc32|adler32] [--seed HEX]

Prints a hexadecimal checksum for one file. The default algorithm is crc32.
Exit codes: 0 success, 1 unreadable input, 2 usage error.";

const BLOCK: usize = 64 * 1024;

#[derive(Debug)]
struct Options {
    path: String,
    algo: Algo,
    seed: Option<u32>,
}

fn parse_args<I>(args: I) -> Result<Options, String>
where
    I: IntoIterator<Item = String>,
{
    let mut path: Option<String> = None;
    let mut algo = Algo::Crc32;
    let mut seed: Option<u32> = None;
    let mut args = args.into_iter();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => return Err(USAGE.to_string()),
            "--algo" => {
                let value = args.next().ok_or("--algo needs a value")?;
                algo = Algo::parse(&value).ok_or_else(|| format!("unknown algorithm: {value}"))?;
            }
            "--seed" => {
                let value = args.next().ok_or("--seed needs a value")?;
                let digits = value.trim_start_matches("0x");
                let parsed = u32::from_str_radix(digits, 16)
                    .map_err(|_| format!("seed is not hexadecimal: {value}"))?;
                seed = Some(parsed);
            }
            flag if flag.starts_with('-') && flag != "-" => {
                return Err(format!("unknown option: {flag}"));
            }
            file => {
                if path.is_some() {
                    return Err(format!("only one input file is supported, got {file}"));
                }
                path = Some(file.to_string());
            }
        }
    }

    let path = path.ok_or("missing input file")?;
    Ok(Options { path, algo, seed })
}

fn initial_state(algo: Algo) -> u32 {
    match algo {
        Algo::Crc32 => 0,
        Algo::Adler32 => 1,
    }
}

fn checksum_file(opts: &Options) -> io::Result<u32> {
    let file = File::open(&opts.path)?;
    let mut reader = BufReader::with_capacity(BLOCK, file);
    let mut buffer = vec![0u8; BLOCK];
    let mut state = opts.seed.unwrap_or_else(|| initial_state(opts.algo));
    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        state = match opts.algo {
            Algo::Crc32 => crc32_update(state, &buffer[..read]),
            Algo::Adler32 => adler32_update(state, &buffer[..read]),
        };
    }
    Ok(state)
}

fn main() -> ExitCode {
    let opts = match parse_args(env::args().skip(1)) {
        Ok(opts) => opts,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };
    match checksum_file(&opts) {
        Ok(sum) => {
            println!("{sum:08x}  {}  {}", opts.algo.as_str(), opts.path);
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("crc: {}: {err}", opts.path);
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn sample(name: &str, data: &[u8]) -> PathBuf {
        let mut path = env::temp_dir();
        path.push(format!("crc-cli-{}-{name}", std::process::id()));
        fs::write(&path, data).expect("write sample file");
        path
    }

    #[test]
    fn defaults_to_crc32() {
        let opts = parse_args(vec!["endpoints.json".to_string()]).expect("parse");
        assert_eq!(opts.algo, Algo::Crc32);
        assert_eq!(opts.seed, None);
    }

    #[test]
    fn reads_algorithm_and_seed() {
        let opts = parse_args(vec![
            "block.json".to_string(),
            "--algo".to_string(),
            "adler32".to_string(),
            "--seed".to_string(),
            "0x1".to_string(),
        ])
        .expect("parse");
        assert_eq!(opts.algo, Algo::Adler32);
        assert_eq!(opts.seed, Some(1));
    }

    #[test]
    fn rejects_unknown_algorithm() {
        let err = parse_args(vec![
            "block.json".to_string(),
            "--algo".to_string(),
            "sha256".to_string(),
        ])
        .unwrap_err();
        assert!(err.contains("unknown algorithm"));
    }

    #[test]
    fn hashes_file_contents() {
        let path = sample("payload", b"123456789");
        let opts = parse_args(vec![path.to_string_lossy().into_owned()]).expect("parse");
        let sum = checksum_file(&opts).expect("checksum");
        assert_eq!(sum, 0xCBF4_3926);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn adler_seed_defaults_to_one() {
        let path = sample("adler", b"Wikipedia");
        let opts = parse_args(vec![
            path.to_string_lossy().into_owned(),
            "--algo".to_string(),
            "adler32".to_string(),
        ])
        .expect("parse");
        let sum = checksum_file(&opts).expect("checksum");
        assert_eq!(sum, 0x11E6_0398);
        let _ = fs::remove_file(path);
    }
}
