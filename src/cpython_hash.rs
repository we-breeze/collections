//! The 64-bit CPython 3.12 hashes used by the collection order backend.

use std::{env, hash::Hasher, sync::OnceLock};

use siphasher::sip::SipHasher13;

use crate::CPythonHash;

impl CPythonHash for i64 {
    fn cpython_hash(&self) -> i64 {
        const MODULUS: i64 = (1 << 61) - 1;
        match self % MODULUS {
            -1 => -2,
            hash => hash,
        }
    }
}

impl CPythonHash for &str {
    fn cpython_hash(&self) -> i64 {
        string_hash(self)
    }
}

impl CPythonHash for String {
    fn cpython_hash(&self) -> i64 {
        string_hash(self)
    }
}

impl<A: CPythonHash, B: CPythonHash> CPythonHash for (A, B) {
    fn cpython_hash(&self) -> i64 {
        const PRIME_1: u64 = 11_400_714_785_074_694_791;
        const PRIME_2: u64 = 14_029_467_366_897_019_727;
        const PRIME_5: u64 = 2_870_177_450_012_600_261;
        let mut hash = PRIME_5;
        for item in [self.0.cpython_hash(), self.1.cpython_hash()] {
            hash = hash
                .wrapping_add((item as u64).wrapping_mul(PRIME_2))
                .rotate_left(31)
                .wrapping_mul(PRIME_1);
        }
        match hash.wrapping_add(2 ^ (PRIME_5 ^ 3_527_539)) as i64 {
            -1 => 1_546_275_796,
            hash => hash,
        }
    }
}

fn string_hash(value: &str) -> i64 {
    static KEY: OnceLock<(u64, u64)> = OnceLock::new();
    let &(key0, key1) = KEY.get_or_init(string_hash_key);
    if value.is_empty() {
        return 0;
    }
    let mut hasher = SipHasher13::new_with_keys(key0, key1);
    if value.is_ascii() {
        hasher.write(value.as_bytes());
    } else {
        // CPython hashes its compact Unicode storage at a uniform width
        // selected by the largest code point, with native-endian code units.
        let largest = value.chars().max().expect("nonempty string") as u32;
        match largest {
            0..=0xff => {
                for character in value.chars() {
                    hasher.write(&[character as u8]);
                }
            }
            0x100..=0xffff => {
                for character in value.chars() {
                    hasher.write(&(character as u16).to_ne_bytes());
                }
            }
            _ => {
                for character in value.chars() {
                    hasher.write(&(character as u32).to_ne_bytes());
                }
            }
        }
    }
    match hasher.finish() as i64 {
        -1 => -2,
        hash => hash,
    }
}

fn string_hash_key() -> (u64, u64) {
    let seed = match env::var("PYTHONHASHSEED") {
        Ok(value) => value
            .parse::<u32>()
            .expect("CPython string order requires a fixed PYTHONHASHSEED from 0 to 4294967295"),
        Err(env::VarError::NotPresent) => 1,
        Err(env::VarError::NotUnicode(_)) => panic!("PYTHONHASHSEED must be a number"),
    };
    if seed == 0 {
        return (0, 0);
    }
    // CPython's lcg_urandom expands the seed into its hash secret. SipHash
    // uses the first sixteen bytes.
    let mut state = seed;
    let mut key = [0; 16];
    for byte in &mut key {
        state = state.wrapping_mul(214_013).wrapping_add(2_531_011);
        *byte = (state >> 16) as u8;
    }
    let (left, right) = key.split_at(8);
    (
        u64::from_le_bytes(left.try_into().unwrap()),
        u64::from_le_bytes(right.try_into().unwrap()),
    )
}
