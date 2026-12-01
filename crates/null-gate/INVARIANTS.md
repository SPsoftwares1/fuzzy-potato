# Null Gate codec invariants

- A frame is exactly a four-byte unsigned big-endian payload length followed by that many bytes.
- Payload bytes are opaque: zero bytes, invalid UTF-8, and all byte values are preserved.
- Decoding never advances beyond the supplied input and returns the consumed byte count.
- The configured maximum is checked before payload slicing.
- Successful decoding is zero-copy; the payload slice borrows the input.
- Fuzzing asserts successful frames round-trip byte-for-byte and consume only valid spans.

## Fuzzing

Install cargo-fuzz and run from the repository root:

```sh
cargo install cargo-fuzz
cargo fuzz run decode -- -max_len=1048580
```
