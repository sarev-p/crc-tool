//! Adler-32 as specified by RFC 1950, the checksum carried inside zlib streams.

/// Largest prime below 65536, the modulus from the specification.
const MODULUS: u32 = 65_521;

/// Block size that keeps the running sums inside a u32 before reduction.
const NMAX: usize = 5_552;

/// Checksum a buffer starting from the canonical seed of one.
pub fn adler32(data: &[u8]) -> u32 {
    adler32_update(1, data)
}

/// Continue an Adler-32 digest across buffer boundaries.
///
/// The low half of the seed is the running `a` sum and the high half is the
/// running `b` sum, so `adler32_update(adler32_update(1, a), b)` equals
/// `adler32(a ++ b)`.
pub fn adler32_update(seed: u32, data: &[u8]) -> u32 {
    let mut low = seed & 0xFFFF;
    let mut high = (seed >> 16) & 0xFFFF;
    for chunk in data.chunks(NMAX) {
        for &byte in chunk {
            low += u32::from(byte);
            high += low;
        }
        low %= MODULUS;
        high %= MODULUS;
    }
    (high << 16) | low
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input_is_one() {
        assert_eq!(adler32(b""), 1);
    }

    #[test]
    fn check_vector() {
        assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
    }

    #[test]
    fn incremental_matches_single_pass() {
        let data = b"{\"jsonrpc\":\"2.0\",\"method\":\"net_version\"}";
        let split = 9;
        let first = adler32_update(1, &data[..split]);
        assert_eq!(adler32_update(first, &data[split..]), adler32(data));
    }

    #[test]
    fn handles_multiple_blocks() {
        let data = vec![0xFFu8; NMAX * 2 + 7];
        let mut low = 1u32;
        let mut high = 0u32;
        for &byte in &data {
            low = (low + u32::from(byte)) % MODULUS;
            high = (high + low) % MODULUS;
        }
        assert_eq!(adler32(&data), (high << 16) | low);
    }
}
