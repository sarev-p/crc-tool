# crc-tool

A small command line utility that reports CRC-32 (IEEE, reflected polynomial
0xEDB88320) and Adler-32 checksums for files. Both digests live in this crate
and are implemented with the Rust standard library only.

Input is streamed in 64 KiB blocks, so large JSON-RPC capture files are read
with constant memory. Output is one line per file: hexadecimal checksum,
algorithm name, then path.

```
cargo run --quiet -- endpoints.json --algo crc32
```

The default seed is 0 for crc32 and 1 for adler32, matching the canonical
starting values; --seed overrides it in hexadecimal.

Exit codes: 0 success, 1 unreadable input, 2 bad usage.

Source: https://github.com/sarev-p/crc-tool
