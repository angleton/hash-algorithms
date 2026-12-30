//! From-scratch educational BLAKE3 in unkeyed mode.
//! Blocks, compression, chunk chaining, tree reduction, and root output are
//! exposed for stage-level BDD tests. This is not a production implementation.

pub mod chunk;
pub mod compression;
pub mod tree;

use compression::{ROOT, compress};

pub const HASH_SIZE: usize = 32;

/// Compression inputs for a chunk's final block or a parent node.
#[derive(Debug, Clone, Copy)]
pub struct Output {
    pub input_chaining_value: [u32; 8],
    pub block_words: [u32; 16],
    pub counter: u64,
    pub block_len: u32,
    pub flags: u32,
}

impl Output {
    pub fn chaining_value(&self) -> [u32; 8] {
        let words = compress(
            self.input_chaining_value,
            self.block_words,
            self.counter,
            self.block_len,
            self.flags,
        );
        std::array::from_fn(|index| words[index])
    }

    fn root_block(&self, output_counter: u64) -> [u8; 64] {
        // Root output uses the output-block counter, not the chunk counter.
        let words = compress(
            self.input_chaining_value,
            self.block_words,
            output_counter,
            self.block_len,
            self.flags | ROOT,
        );
        let mut bytes = [0; 64];
        for (destination, word) in bytes.chunks_exact_mut(4).zip(words) {
            destination.copy_from_slice(&word.to_le_bytes());
        }
        bytes
    }

    /// Stage 5: emit root bytes, using a new counter for each 64-byte block.
    pub fn root_bytes(&self, output_len: usize) -> Vec<u8> {
        let mut bytes = vec![0; output_len];
        for (counter, destination) in bytes.chunks_mut(64).enumerate() {
            destination.copy_from_slice(&self.root_block(counter as u64)[..destination.len()]);
        }
        bytes
    }
}

/// Compute the standard 256-bit BLAKE3 digest.
pub fn digest(message: &[u8]) -> [u8; HASH_SIZE] {
    let bytes = tree::root_output(message).root_block(0);
    let mut digest = [0; HASH_SIZE];
    digest.copy_from_slice(&bytes[..HASH_SIZE]);
    digest
}

/// Compute unkeyed BLAKE3 extendable output of the requested length.
pub fn extend(message: &[u8], output_len: usize) -> Vec<u8> {
    tree::root_output(message).root_bytes(output_len)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stage_01_block_parsing_preserves_length_and_little_endian_words() {
        let words = chunk::block_words(b"abc");
        assert_eq!(words[0], 0x00636261);
        assert!(words[1..].iter().all(|&word| word == 0));
        let output = chunk::chunk_output(b"abc", 7);
        assert_eq!(output.block_len, 3);
        assert_eq!(output.counter, 7);
        assert_eq!(
            output.flags,
            compression::CHUNK_START | compression::CHUNK_END
        );
    }

    #[test]
    fn test_stage_02_compression_uses_both_halves_of_counter() {
        let counter = (1u64 << 32) + 7;
        let words = chunk::block_words(b"abc");
        let actual = compress(
            compression::IV,
            words,
            counter,
            3,
            compression::CHUNK_START | compression::CHUNK_END,
        );
        for other_counter in [0, 7, 1u64 << 32] {
            assert_ne!(
                actual,
                compress(
                    compression::IV,
                    words,
                    other_counter,
                    3,
                    compression::CHUNK_START | compression::CHUNK_END,
                )
            );
        }
    }

    #[test]
    fn test_stage_03_full_chunk_keeps_last_block_for_root_output() {
        let input: Vec<_> = (0..1024).map(|index| (index % 251) as u8).collect();
        let output = chunk::chunk_output(&input, 0);
        assert_eq!(output.block_len, 64);
        assert_eq!(output.flags, compression::CHUNK_END);
        assert_eq!(output.root_bytes(32), blake3::hash(&input).as_bytes());
    }

    #[test]
    fn test_stage_04_tree_boundaries_match_reference() {
        for length in [
            0, 1, 2, 3, 63, 64, 65, 127, 128, 129, 1023, 1024, 1025, 2048, 2049, 3072, 3073, 4096,
            4097, 5120, 6144, 7168, 8192, 8193, 16385, 31744, 32768, 32769, 65537,
        ] {
            let input: Vec<_> = (0..length).map(|index| (index % 251) as u8).collect();
            assert_eq!(
                digest(&input),
                *blake3::hash(&input).as_bytes(),
                "length {length}"
            );
        }
    }

    #[test]
    fn test_stage_05_extended_output_matches_reference_across_output_blocks() {
        for input_len in [0, 65, 1024, 1025, 3073, 8193] {
            let input: Vec<_> = (0..input_len).map(|index| (index % 251) as u8).collect();
            for output_len in [0, 1, 31, 32, 33, 63, 64, 65, 127, 128, 131, 1024] {
                let mut expected = vec![0; output_len];
                blake3::Hasher::new()
                    .update(&input)
                    .finalize_xof()
                    .fill(&mut expected);
                assert_eq!(
                    extend(&input, output_len),
                    expected,
                    "input {input_len}, output {output_len}"
                );
                if output_len >= HASH_SIZE {
                    assert_eq!(digest(&input), expected[..HASH_SIZE]);
                }
            }
        }
    }

    #[test]
    #[should_panic(expected = "block must not exceed 64 bytes")]
    fn test_stage_01_rejects_oversized_block() {
        chunk::block_words(&[0; 65]);
    }

    #[test]
    #[should_panic(expected = "chunk must not exceed 1024 bytes")]
    fn test_stage_03_rejects_oversized_chunk() {
        chunk::chunk_output(&[0; 1025], 0);
    }
}
