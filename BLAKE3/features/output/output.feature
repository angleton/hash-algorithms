Feature: Emit BLAKE3 extendable root output
  Root compression sets flag 8 and uses an output-block counter.
  The standard digest is the first 32 bytes of this output stream.

  Scenario: Output spanning three blocks
    Given the message ""
    When I reduce the BLAKE3 tree
    And I emit 131 root bytes
    Then the resulting bytes should equal "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262e00f03e7b69af26b7faaf09fcd333050338ddfe085b8cc869ca98b206c08243a26f5487789e8f660afe6c99ef9e0c52b92e7393024a80459cf91f476f9ffdbda7001c22e159b402631f277ca96f2defdf1078282314e763699a31c5363165421cce14d"

  Scenario: Requesting zero output bytes
    Given the message "abc"
    When I reduce the BLAKE3 tree
    And I emit 0 root bytes
    Then the resulting bytes should equal ""
