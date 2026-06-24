//! Checksum primitives used by the `crc` command line tool.

pub mod crc;

pub use crc::{crc32, crc32_update};
