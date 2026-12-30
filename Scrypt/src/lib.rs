//! Educational Scrypt with independently testable pipeline stages.

pub mod block_mix;
pub mod pbkdf2;
pub mod romix;
pub mod salsa20;

pub const BLOCK_SIZE: usize = 64;

/// Validate the supported cost parameters without allocating ROMix memory.
pub fn validate_parameters(n: u32, r: u32, p: u32) -> Result<(), &'static str> {
    if n <= 1 || !n.is_power_of_two() {
        return Err("n must be a power of two greater than one");
    }
    if r == 0 || p == 0 {
        return Err("r and p must be positive");
    }
    Ok(())
}

pub(crate) fn block_length(r: usize) -> usize {
    assert!(r > 0, "r must be positive");
    128usize.checked_mul(r).expect("r is too large")
}

/// Stage 2: expand the password and salt into `p` lanes of `128 * r` bytes.
pub fn expand_input(password: &[u8], salt: &[u8], r: u32, p: u32) -> Vec<u8> {
    assert!(r > 0 && p > 0, "r and p must be positive");
    let parallel_len = block_length(r as usize)
        .checked_mul(p as usize)
        .expect("p and r are too large");
    pbkdf2::pbkdf2_hmac_sha256(password, salt, parallel_len)
}

/// Derive `output_len` bytes using Scrypt's standard parameters.
///
/// Panics for invalid cost parameters or unrepresentable sizes. As before,
/// requesting zero bytes is supported and returns an empty derived key.
pub fn derive_key(
    password: &[u8],
    salt: &[u8],
    n: u32,
    r: u32,
    p: u32,
    output_len: usize,
) -> Vec<u8> {
    validate_parameters(n, r, p).unwrap_or_else(|error| panic!("{error}"));
    let mut b = expand_input(password, salt, r, p);
    for block in b.chunks_exact_mut(block_length(r as usize)) {
        romix::romix(block, n as usize, r as usize);
    }
    pbkdf2::pbkdf2_hmac_sha256(password, &b, output_len)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stage_07_output_lengths_preserve_the_known_key_prefix() {
        let expected = hex::decode(
            "75943de5532eb6487899f817fdd2384f3257392cbaa1808e369d0403f72de9ba9\
             4342fc7143921b21999152177caabd7f7d5309f39c3707e69c7bd3ee5268b4905",
        )
        .unwrap();
        for length in [0, 1, 31, 32, 33, 63, 64, 65] {
            assert_eq!(
                derive_key(b"password", b"salt", 16, 2, 2, length),
                expected[..length],
                "output length {length}",
            );
        }
    }

    #[test]
    #[should_panic(expected = "n must be a power of two greater than one")]
    fn test_stage_01_derivation_rejects_non_power_of_two_cost() {
        derive_key(b"", b"", 3, 1, 1, 32);
    }

    #[test]
    #[should_panic(expected = "r and p must be positive")]
    fn test_stage_01_derivation_rejects_zero_block_size() {
        derive_key(b"", b"", 16, 0, 1, 32);
    }

    #[test]
    #[should_panic(expected = "r and p must be positive")]
    fn test_stage_01_derivation_rejects_zero_lane_count() {
        derive_key(b"", b"", 16, 1, 0, 32);
    }
}
