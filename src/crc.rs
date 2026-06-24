//! IEEE CRC-32, the reflected polynomial 0xEDB88320 used by zip, png and gzip.

use std::sync::OnceLock;

/// Reflected form of the CRC-32 polynomial.
const POLYNOMIAL: u32 = 0xEDB8_8320;

fn table() -> &'static [u32; 256] {
    static TABLE: OnceLock<[u32; 256]> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut entries = [0u32; 256];
        let mut index = 0usize;
        while index < 256 {
            let mut value = index as u32;
            let mut bit = 0;
            while bit < 8 {
                value = if value & 1 == 1 {
                    POLYNOMIAL ^ (value >> 1)
                } else {
                    value >> 1
                };
                bit += 1;
            }
            entries[index] = value;
            index += 1;
        }
        entries
    })
}

/// Checksum a buffer starting from the canonical seed of zero.
pub fn crc32(data: &[u8]) -> u32 {
    crc32_update(0, data)
}

/// Continue a CRC-32 digest across buffer boundaries.
///
/// Feeding the return value back in as `seed` yields the same checksum as one
/// call over the concatenated input, which is what the CLI relies on when it
/// reads a file in fixed size blocks.
pub fn crc32_update(seed: u32, data: &[u8]) -> u32 {
    let lookup = table();
    let mut state = !seed;
    for &byte in data {
        let slot = ((state ^ u32::from(byte)) & 0xFF) as usize;
        state = lookup[slot] ^ (state >> 8);
    }
    !state
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input_is_zero() {
        assert_eq!(crc32(b""), 0);
    }

    #[test]
    fn check_vector() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn quick_brown_fox() {
        let text = b"The quick brown fox jumps over the lazy dog";
        assert_eq!(crc32(text), 0x414F_A339);
    }

    #[test]
    fn incremental_matches_single_pass() {
        let data = b"{\"jsonrpc\":\"2.0\",\"method\":\"eth_blockNumber\"}";
        let split = 11;
        let first = crc32_update(0, &data[..split]);
        assert_eq!(crc32_update(first, &data[split..]), crc32(data));
    }

    #[test]
    fn table_is_stable() {
        let lookup = table();
        assert_eq!(lookup[0], 0);
        assert_eq!(lookup[1], 0x7707_3096);
    }
}
