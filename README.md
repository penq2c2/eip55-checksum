# eip55-checksum

A small Rust learning project for EIP-55 address checksum casing. It keeps the Ethereum address readable while making case changes detectable.

## Why this exists

EIP-55 encodes a checksum in the capitalisation of hex letters. This repo implements the checksum without third-party crates, so the Keccak-256 step is visible and testable.

## What it does

- Accepts a 40-character hex address with or without a `0x` prefix.
- Lowercases the address before hashing.
- Computes Keccak-256 over the lowercase hex text.
- Uppercases each `a`-`f` when the matching hash nibble is 8 or higher.
- Returns a `0x`-prefixed checksummed address.
- Reports empty, wrong-length, and non-hex input as typed errors.

## Usage

```sh
cargo run -- checksum 0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359
```

Output:

```text
0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359
```

Show the short help:

```sh
cargo run -- --help
```

## Edge cases

- Input without `0x` is accepted.
- `0X` is accepted as a prefix.
- Error exits use status code `2`.
- The checksum only changes letter case; digits are left alone.

## Tests

```sh
cargo test
```

The tests cover the empty Keccak-256 vector and several EIP-55 examples.

## Notes

This is intentionally std-only. The Keccak-f[1600] permutation lives in `src/checksum.rs`; the CLI is a thin wrapper in `src/main.rs`.
