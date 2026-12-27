//! Integration coverage for the published checksum vectors.

use crc_tool::{adler32, adler32_update, crc32, crc32_update, Algo};

#[test]
fn published_vectors() {
    assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
    assert_eq!(crc32(b""), 0);
    assert_eq!(adler32(b""), 1);
}

#[test]
fn chunked_digests_match_whole_buffer() {
    let payload = b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"eth_chainId\"}";
    let split = 17;
    let crc = crc32_update(0, &payload[..split]);
    assert_eq!(crc32_update(crc, &payload[split..]), crc32(payload));
    let adler = adler32_update(1, &payload[..split]);
    assert_eq!(adler32_update(adler, &payload[split..]), adler32(payload));
}

#[test]
fn algorithm_dispatch_matches() {
    let payload = b"rpc-endpoints";
    assert_eq!(Algo::Crc32.digest(payload), crc32(payload));
    assert_eq!(Algo::Adler32.digest(payload), adler32(payload));
}
