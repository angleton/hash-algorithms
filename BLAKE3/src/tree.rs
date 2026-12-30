//! Stage 4: combine chunk chaining values into BLAKE3's left-balanced tree.

use crate::Output;
use crate::chunk::{CHUNK_SIZE, chunk_output};
use crate::compression::{IV, PARENT};

pub fn parent_output(left: [u32; 8], right: [u32; 8]) -> Output {
    let mut block_words = [0; 16];
    block_words[..8].copy_from_slice(&left);
    block_words[8..].copy_from_slice(&right);
    Output {
        input_chaining_value: IV,
        block_words,
        counter: 0,
        block_len: 64,
        flags: PARENT,
    }
}

pub fn root_output(message: &[u8]) -> Output {
    subtree_output(message, 0)
}

fn subtree_output(message: &[u8], first_chunk: u64) -> Output {
    if message.len() <= CHUNK_SIZE {
        return chunk_output(message, first_chunk);
    }
    let chunk_count = message.len().div_ceil(CHUNK_SIZE);
    // The left subtree is the largest power of two strictly below chunk_count.
    let left_chunks = chunk_count.next_power_of_two() / 2;
    let split = left_chunks * CHUNK_SIZE;
    let left = subtree_output(&message[..split], first_chunk);
    let right = subtree_output(&message[split..], first_chunk + left_chunks as u64);
    parent_output(left.chaining_value(), right.chaining_value())
}
