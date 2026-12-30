//! HMAC-SHA256 and the single-iteration PBKDF2 used in stages 2 and 7.

use sha2::{Digest, Sha256};

pub fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    let mut key_block = [0u8; 64];
    if key.len() > key_block.len() {
        key_block[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        key_block[..key.len()].copy_from_slice(key);
    }

    let mut inner = Vec::with_capacity(64 + message.len());
    inner.extend(key_block.iter().map(|byte| byte ^ 0x36));
    inner.extend_from_slice(message);
    let inner_hash = Sha256::digest(&inner);

    let mut outer = Vec::with_capacity(64 + inner_hash.len());
    outer.extend(key_block.iter().map(|byte| byte ^ 0x5c));
    outer.extend_from_slice(&inner_hash);
    Sha256::digest(&outer).into()
}

/// PBKDF2-HMAC-SHA256 with exactly one iteration, as required by Scrypt.
pub fn pbkdf2_hmac_sha256(password: &[u8], salt: &[u8], output_len: usize) -> Vec<u8> {
    let block_count = output_len.div_ceil(32);
    u32::try_from(block_count).expect("derived key is too large");
    let capacity = block_count
        .checked_mul(32)
        .expect("derived key is too large");
    let mut output = Vec::with_capacity(capacity);

    for block_index in 1..=block_count {
        let index = u32::try_from(block_index).expect("derived key is too large");
        let mut input = Vec::with_capacity(salt.len() + 4);
        input.extend_from_slice(salt);
        input.extend_from_slice(&index.to_be_bytes());
        output.extend_from_slice(&hmac_sha256(password, &input));
    }

    output.truncate(output_len);
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stage_02_pbkdf2_long_password_and_partial_second_block() {
        let expected =
            hex::decode("4e9fbc963eb0986fa9bc9c6c5021065e65c535c9666c53ade96dd8b8df72d66da0")
                .unwrap();
        assert_eq!(pbkdf2_hmac_sha256(&[b'a'; 65], b"salt", 33), expected);
    }

    #[test]
    fn test_stage_02_pbkdf2_zero_output() {
        assert!(pbkdf2_hmac_sha256(b"passwd", b"salt", 0).is_empty());
    }
}
