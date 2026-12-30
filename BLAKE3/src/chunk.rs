//! Stages 1 and 3: parse blocks and chain them within 1024-byte chunks.

use crate::Output;
use crate::compression::{CHUNK_END, CHUNK_START, IV};

pub const BLOCK_SIZE: usize = 64;
pub const CHUNK_SIZE: usize = 1024;

/// Parse up to 64 bytes as little-endian words, zero-filling a partial block.
/// BLAKE3 does not append a marker or a message-length suffix.
pub fn block_words(block: &[u8]) -> [u32; 16] {
    assert!(block.len() <= BLOCK_SIZE, "block must not exceed 64 bytes");
    let mut padded = [0; BLOCK_SIZE];
    padded[..block.len()].copy_from_slice(block);
    std::array::from_fn(|index| {
        u32::from_le_bytes(
            padded[index * 4..index * 4 + 4]
                .try_into()
                .expect("word contains four bytes"),
        )
    })
}

/// Retain the final block's inputs so root output can apply the ROOT flag.
/// Panics if `chunk` exceeds 1024 bytes. Empty input is one zero-length block.
pub fn chunk_output(chunk: &[u8], counter: u64) -> Output {
    assert!(
        chunk.len() <= CHUNK_SIZE,
        "chunk must not exceed 1024 bytes"
    );
    let block_count = chunk.len().div_ceil(BLOCK_SIZE).max(1);
    let mut chaining_value = IV;
    for index in 0..block_count {
        let start = index * BLOCK_SIZE;
        let end = (start + BLOCK_SIZE).min(chunk.len());
        let block = &chunk[start..end];
        let flags = if index == 0 { CHUNK_START } else { 0 }
            | if index + 1 == block_count {
                CHUNK_END
            } else {
                0
            };
        let output = Output {
            input_chaining_value: chaining_value,
            block_words: block_words(block),
            counter,
            block_len: block.len() as u32,
            flags,
        };
        if index + 1 == block_count {
            return output;
        }
        chaining_value = output.chaining_value();
    }
    unreachable!("a chunk always has at least one block")
}
