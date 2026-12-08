#[path = "../src/checksum.rs"]
mod checksum;

use checksum::{checksum, AddressError};

#[test]
fn rejects_invalid_character_after_valid_prefix() {
    let address = format!("0x{}z", "0".repeat(39));
    assert_eq!(checksum(&address), Err(AddressError::InvalidHex('z')));
}

#[test]
fn preserves_digits_in_output() {
    let out = checksum("0x0000000000000000000000000000000000000000").unwrap();
    assert_eq!(out, "0x0000000000000000000000000000000000000000");
}

#[test]
fn rejects_prefix_only_input() {
    assert_eq!(checksum("0x"), Err(AddressError::Empty));
}
