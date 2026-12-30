Feature: Parse BLAKE3 blocks
  Blocks contain sixteen little-endian words. Partial blocks are zero-filled
  without adding the marker or length suffix used by SHA-256.

  Scenario Outline: Parsing a short message
    Given the message "<message>"
    When I parse the BLAKE3 block
    Then the first little-endian word should equal "<word>"
    And the remaining words should be zero

    Examples:
      | message | word     |
      |         | 00000000 |
      | abc     | 00636261 |
