//! Stages 5 and 6: Integerify and the memory-hard ROMix.

use crate::{BLOCK_SIZE, block_length, block_mix::block_mix};

/// Read the first eight bytes of the last 64-byte block, little-endian.
pub fn integerify(block: &[u8], r: usize) -> u64 {
    let block_len = block_length(r);
    assert_eq!(block.len(), block_len, "block must contain 128 * r bytes");
    let offset = block_len - BLOCK_SIZE;
    u64::from_le_bytes(
        block[offset..offset + 8]
            .try_into()
            .expect("Integerify reads eight bytes"),
    )
}

/// Mix exactly `128 * r` bytes with a power-of-two cost greater than one.
pub fn romix(block: &mut [u8], n: usize, r: usize) {
    assert!(
        n > 1 && n.is_power_of_two(),
        "n must be a power of two greater than one"
    );
    let block_len = block_length(r);
    assert_eq!(block.len(), block_len, "block must contain 128 * r bytes");
    let table_len = n.checked_mul(block_len).expect("ROMix table is too large");

    let mut x = block.to_vec();
    let mut v = Vec::with_capacity(table_len);

    // Fill V with the sequential states; this is the memory-hard portion.
    for _ in 0..n {
        v.extend_from_slice(&x);
        x = block_mix(&x, r);
    }

    // Revisit pseudo-random prior states before the final BlockMix step.
    for _ in 0..n {
        let j = (integerify(&x, r) & (n - 1) as u64) as usize;
        for (left, right) in x.iter_mut().zip(&v[j * block_len..(j + 1) * block_len]) {
            *left ^= right;
        }
        x = block_mix(&x, r);
    }

    block.copy_from_slice(&x);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stage_05_integerify_preserves_high_bits_and_uses_last_block() {
        let mut block = [0xff; 256];
        block[192..200].copy_from_slice(&0x8877665544332211u64.to_le_bytes());
        assert_eq!(integerify(&block, 2), 0x8877665544332211);
    }

    #[test]
    #[should_panic(expected = "n must be a power of two greater than one")]
    fn test_stage_06_romix_rejects_invalid_cost() {
        romix(&mut [0; 128], 3, 1);
    }

    #[test]
    #[should_panic(expected = "block must contain 128 * r bytes")]
    fn test_stage_06_romix_rejects_mismatched_block_size() {
        romix(&mut [0; 128], 16, 2);
    }
}
