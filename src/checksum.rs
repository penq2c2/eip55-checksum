use std::fmt;

const RATE: usize = 136;
const ROUND_CONSTANTS: [u64; 24] = [
    0x0000000000000001,
    0x0000000000008082,
    0x800000000000808a,
    0x8000000080008000,
    0x000000000000808b,
    0x0000000080000001,
    0x8000000080008081,
    0x8000000000008009,
    0x000000000000008a,
    0x0000000000000088,
    0x0000000080008009,
    0x000000008000000a,
    0x000000008000808b,
    0x800000000000008b,
    0x8000000000008089,
    0x8000000000008003,
    0x8000000000008002,
    0x8000000000000080,
    0x000000000000800a,
    0x800000008000000a,
    0x8000000080008081,
    0x8000000000008080,
    0x0000000080000001,
    0x8000000080008008,
];

const RHO: [u32; 25] = [
    0, 1, 62, 28, 27, 36, 44, 6, 55, 20, 3, 10, 43, 25, 39, 41, 45, 15, 21, 8, 18, 2, 61, 56, 14,
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddressError {
    Empty,
    BadLength(usize),
    InvalidHex(char),
}

impl fmt::Display for AddressError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AddressError::Empty => write!(f, "address is empty"),
            AddressError::BadLength(length) => {
                write!(f, "address body must be 40 hex characters, got {length}")
            }
            AddressError::InvalidHex(character) => {
                write!(f, "invalid hex character: {character}")
            }
        }
    }
}

impl std::error::Error for AddressError {}

pub fn checksum(address: &str) -> Result<String, AddressError> {
    let body = address
        .strip_prefix("0x")
        .or_else(|| address.strip_prefix("0X"))
        .unwrap_or(address);

    if body.is_empty() {
        return Err(AddressError::Empty);
    }

    let character_count = body.chars().count();
    if character_count != 40 {
        return Err(AddressError::BadLength(character_count));
    }

    for character in body.chars() {
        if !character.is_ascii_hexdigit() {
            return Err(AddressError::InvalidHex(character));
        }
    }

    let lower = body.to_ascii_lowercase();
    let hash = keccak256(lower.as_bytes());
    let mut out = String::with_capacity(42);
    out.push_str("0x");

    for (index, byte) in lower.bytes().enumerate() {
        let nibble = if index % 2 == 0 {
            hash[index / 2] >> 4
        } else {
            hash[index / 2] & 0x0f
        };

        if byte.is_ascii_alphabetic() && nibble >= 8 {
            out.push((byte as char).to_ascii_uppercase());
        } else {
            out.push(byte as char);
        }
    }

    Ok(out)
}

pub fn keccak256(data: &[u8]) -> [u8; 32] {
    let mut state = [0u64; 25];
    let mut offset = 0;

    while offset + RATE <= data.len() {
        xor_block(&mut state, &data[offset..offset + RATE]);
        keccak_f(&mut state);
        offset += RATE;
    }

    let mut final_block = [0u8; RATE];
    let remaining = data.len() - offset;
    final_block[..remaining].copy_from_slice(&data[offset..]);
    final_block[remaining] ^= 0x01;
    final_block[RATE - 1] ^= 0x80;
    xor_block(&mut state, &final_block);
    keccak_f(&mut state);

    let mut digest = [0u8; 32];
    for (index, chunk) in digest.chunks_exact_mut(8).enumerate() {
        chunk.copy_from_slice(&state[index].to_le_bytes());
    }
    digest
}

fn xor_block(state: &mut [u64; 25], block: &[u8]) {
    for (index, chunk) in block.chunks_exact(8).enumerate() {
        let mut lane = [0u8; 8];
        lane.copy_from_slice(chunk);
        state[index] ^= u64::from_le_bytes(lane);
    }
}

fn keccak_f(state: &mut [u64; 25]) {
    for round_constant in ROUND_CONSTANTS {
        let mut c = [0u64; 5];
        for x in 0..5 {
            c[x] = state[x] ^ state[x + 5] ^ state[x + 10] ^ state[x + 15] ^ state[x + 20];
        }

        for x in 0..5 {
            let d = c[(x + 4) % 5] ^ c[(x + 1) % 5].rotate_left(1);
            for y in 0..5 {
                state[x + 5 * y] ^= d;
            }
        }

        let mut b = [0u64; 25];
        for x in 0..5 {
            for y in 0..5 {
                let index = x + 5 * y;
                let new_x = y;
                let new_y = (2 * x + 3 * y) % 5;
                b[new_x + 5 * new_y] = state[index].rotate_left(RHO[index]);
            }
        }

        for y in 0..5 {
            for x in 0..5 {
                let index = x + 5 * y;
                state[index] =
                    b[index] ^ ((!b[(x + 1) % 5 + 5 * y]) & b[(x + 2) % 5 + 5 * y]);
            }
        }

        state[0] ^= round_constant;
    }
}
