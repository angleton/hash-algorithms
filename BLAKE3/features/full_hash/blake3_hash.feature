Feature: Compute a BLAKE3 hash
  BLAKE3 maps a byte message to a 256-bit digest through block compression,
  chunk chaining, tree reduction, and root serialization.

  Scenario Outline: Hashing known messages
    Given the message "<message>"
    When I calculate the BLAKE3 hash
    Then the resulting bytes should equal "<digest>"

    Examples:
      | message | digest                                                           |
      |         | af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262 |
      | abc     | 6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85 |

  Scenario Outline: Hashing official boundary vectors
    Given an input of <length> bytes repeating values 0 through 250
    When I calculate the BLAKE3 hash
    Then the resulting bytes should equal "<digest>"

    Examples:
      | length | digest                                                           |
      | 63     | e9bc37a594daad83be9470df7f7b3798297c3d834ce80ba85d6e207627b7db7b |
      | 64     | 4eed7141ea4a5cd4b788606bd23f46e212af9cacebacdc7d1f4c6dc7f2511b98 |
      | 65     | de1e5fa0be70df6d2be8fffd0e99ceaa8eb6e8c93a63f2d8d1c30ecb6b263dee |
      | 1023   | 10108970eeda3eb932baac1428c7a2163b0e924c9a9e25b35bba72b28f70bd11 |
      | 1024   | 42214739f095a406f3fc83deb889744ac00df831c10daa55189b5d121c855af7 |
