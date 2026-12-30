Feature: Compress a BLAKE3 block
  Seven rounds mix the chaining value, block words, counter, length, and flags.
  Root output is distinct from a non-root chaining value.

  Scenario: Compressing the empty message with root domain separation
    Given the message ""
    When I compress an empty root block
    Then the resulting bytes should equal "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262"
