#[path = "../src/checksum.rs"]
mod checksum;

use checksum::{checksum, keccak256, AddressError};

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

#[test]
fn keccak256_empty_vector() {
    assert_eq!(
        hex(&keccak256(b"")),
        "c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470"
    );
}

#[test]
fn checksums_eip55_example() {
    assert_eq!(
        checksum("0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359").unwrap(),
        "0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359"
    );
}

#[test]
fn accepts_address_without_prefix() {
    assert_eq!(
        checksum("5aaeb6053f3e94c9b9a09f33669435e7ef1beaed").unwrap(),
        "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed"
    );
}

#[test]
fn accepts_uppercase_prefix() {
    assert_eq!(
        checksum("0XDBF03B407C01E7CD3CBEA99509D93F8DDDC8C6FB").unwrap(),
        "0xdbF03B407c01E7cD3CBea99509d93f8DDDC8C6FB"
    );
}

#[test]
fn rejects_wrong_length() {
    assert_eq!(checksum("0x1234"), Err(AddressError::BadLength(4)));
}

#[test]
fn rejects_non_hex_character() {
    let address = format!("0x{}", "g".repeat(40));
    assert_eq!(checksum(&address), Err(AddressError::InvalidHex('g')));
}

#[test]
fn rejects_empty_input() {
    assert_eq!(checksum(""), Err(AddressError::Empty));
}
