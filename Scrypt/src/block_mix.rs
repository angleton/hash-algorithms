//! Stage 4: Salsa20/8 mixing followed by even/odd block reordering.

use crate::{BLOCK_SIZE, block_length, salsa20::salsa20_8};

/// Mix exactly `128 * r` bytes. Panics for zero `r` or a mismatched block.
pub fn block_mix(block: &[u8], r: usize) -> Vec<u8> {
    assert_eq!(
        block.len(),
        block_length(r),
        "block must contain 128 * r bytes"
    );
    let mut x = [0u8; BLOCK_SIZE];
    x.copy_from_slice(&block[(2 * r - 1) * BLOCK_SIZE..2 * r * BLOCK_SIZE]);
    let mut y = vec![0u8; block.len()];

    for i in 0..2 * r {
        for byte in 0..BLOCK_SIZE {
            x[byte] ^= block[i * BLOCK_SIZE + byte];
        }
        salsa20_8(&mut x);
        y[i * BLOCK_SIZE..(i + 1) * BLOCK_SIZE].copy_from_slice(&x);
    }

    let mixed = y.clone();
    for i in 0..r {
        y[i * BLOCK_SIZE..(i + 1) * BLOCK_SIZE]
            .copy_from_slice(&mixed[(2 * i) * BLOCK_SIZE..(2 * i + 1) * BLOCK_SIZE]);
        y[(r + i) * BLOCK_SIZE..(r + i + 1) * BLOCK_SIZE]
            .copy_from_slice(&mixed[(2 * i + 1) * BLOCK_SIZE..(2 * i + 2) * BLOCK_SIZE]);
    }
    y
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "block must contain 128 * r bytes")]
    fn test_stage_04_block_mix_rejects_incomplete_block() {
        block_mix(&[0; 127], 1);
    }

    #[test]
    #[should_panic(expected = "r must be positive")]
    fn test_stage_04_block_mix_rejects_zero_block_size() {
        block_mix(&[], 0);
    }
}
