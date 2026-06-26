//! Checksum primitives used by the `crc` command line tool.
//!
//! Two algorithms are provided: the IEEE CRC-32 found in zip and png, and
//! Adler-32 from the zlib specification. Both accept a seed value so callers
//! can resume a digest across buffer boundaries.

pub mod adler;
pub mod crc;

pub use adler::{adler32, adler32_update};
pub use crc::{crc32, crc32_update};

/// Supported digest algorithms.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Algo {
    Crc32,
    Adler32,
}

impl Algo {
    /// Parse an `--algo` value. Matching is case insensitive.
    pub fn parse(value: &str) -> Option<Algo> {
        match value.to_ascii_lowercase().as_str() {
            "crc32" => Some(Algo::Crc32),
            "adler32" | "adler" => Some(Algo::Adler32),
            _ => None,
        }
    }

    /// Name used in output lines and error messages.
    pub fn as_str(self) -> &'static str {
        match self {
            Algo::Crc32 => "crc32",
            Algo::Adler32 => "adler32",
        }
    }

    /// Run the algorithm over a complete buffer.
    pub fn digest(self, data: &[u8]) -> u32 {
        match self {
            Algo::Crc32 => crc32(data),
            Algo::Adler32 => adler32(data),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_known_names() {
        assert_eq!(Algo::parse("CRC32"), Some(Algo::Crc32));
        assert_eq!(Algo::parse("adler"), Some(Algo::Adler32));
        assert_eq!(Algo::parse("sha1"), None);
    }

    #[test]
    fn digest_matches_free_functions() {
        let data = b"rpc-endpoints";
        assert_eq!(Algo::Crc32.digest(data), crc32(data));
        assert_eq!(Algo::Adler32.digest(data), adler32(data));
    }
}
