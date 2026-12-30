Feature: Select the ROMix table index with Integerify
  Integerify reads a little-endian 64-bit integer from the first eight bytes
  of the last 64-byte block, not from the start of the lane.

  Scenario Outline: Reading the final block for different lane sizes
    Given a zeroed block with r <r> and last-block integer "<integer>"
    When I apply Integerify
    Then the integer should equal "<integer>"

    Examples:
      | r | integer          |
      | 1 | 0000000000000001 |
      | 1 | 8877665544332211 |
      | 2 | 0123456789abcdef |
