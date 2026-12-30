Feature: Chain BLAKE3 blocks within a chunk
  Chunks contain at most sixteen 64-byte blocks. The first block has flag 1,
  the last has flag 2, and a single-block chunk has both flags.

  Scenario Outline: Retaining the last block and its metadata
    Given an input of <length> bytes repeating values 0 through 250
    When I process the chunk with counter 7
    Then the final block length should be <block_length>
    And the chunk counter should be 7
    And the final block flags should be <flags>

    Examples:
      | length | block_length | flags |
      | 0      | 0            | 3     |
      | 63     | 63           | 3     |
      | 64     | 64           | 3     |
      | 65     | 1            | 2     |
      | 1023   | 63           | 2     |
      | 1024   | 64           | 2     |
