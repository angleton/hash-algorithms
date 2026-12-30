//! Stage 2: seven rounds of BLAKE3's compression function.

pub const IV: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];

pub const CHUNK_START: u32 = 1;
pub const CHUNK_END: u32 = 2;
pub const PARENT: u32 = 4;
pub const ROOT: u32 = 8;

const PERMUTATION: [usize; 16] = [2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8];

fn mix(state: &mut [u32; 16], indices: [usize; 4], x: u32, y: u32) {
    let [a, b, c, d] = indices;
    state[a] = state[a].wrapping_add(state[b]).wrapping_add(x);
    state[d] = (state[d] ^ state[a]).rotate_right(16);
    state[c] = state[c].wrapping_add(state[d]);
    state[b] = (state[b] ^ state[c]).rotate_right(12);
    state[a] = state[a].wrapping_add(state[b]).wrapping_add(y);
    state[d] = (state[d] ^ state[a]).rotate_right(8);
    state[c] = state[c].wrapping_add(state[d]);
    state[b] = (state[b] ^ state[c]).rotate_right(7);
}

/// Compress one block using its actual byte length, counter, and domain flags.
pub fn compress(
    chaining_value: [u32; 8],
    mut message: [u32; 16],
    counter: u64,
    block_len: u32,
    flags: u32,
) -> [u32; 16] {
    assert!(block_len <= 64, "block length must not exceed 64 bytes");
    let mut state = [0; 16];
    state[..8].copy_from_slice(&chaining_value);
    state[8..12].copy_from_slice(&IV[..4]);
    state[12] = counter as u32;
    state[13] = (counter >> 32) as u32;
    state[14] = block_len;
    state[15] = flags;

    for round in 0..7 {
        mix(&mut state, [0, 4, 8, 12], message[0], message[1]);
        mix(&mut state, [1, 5, 9, 13], message[2], message[3]);
        mix(&mut state, [2, 6, 10, 14], message[4], message[5]);
        mix(&mut state, [3, 7, 11, 15], message[6], message[7]);
        mix(&mut state, [0, 5, 10, 15], message[8], message[9]);
        mix(&mut state, [1, 6, 11, 12], message[10], message[11]);
        mix(&mut state, [2, 7, 8, 13], message[12], message[13]);
        mix(&mut state, [3, 4, 9, 14], message[14], message[15]);
        if round < 6 {
            message = PERMUTATION.map(|index| message[index]);
        }
    }
    for index in 0..8 {
        state[index] ^= state[index + 8];
        state[index + 8] ^= chaining_value[index];
    }
    state
}
