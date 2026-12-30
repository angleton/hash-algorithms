Feature: Finalize the Scrypt key
  The final single-iteration PBKDF2 pass uses the password as its key and
  the concatenated ROMix lanes as its salt.

  Scenario: Finalizing the first RFC 7914 Scrypt vector
    Given the password "" and salt ""
    And the Scrypt parameters N 16, r 1, p 1, and output length 64
    And the binary block "79ccc193629debca047f0b70604bf6b62ce3dd4a9626e355fafc6198e6ea2b46d58413673b99b029d665c357601fb426a0b2f4bba200ee9f0a43d19b571a9c71ef1142e65d5a266fddca832ce59faa7cac0b9cf1be2bffca300d01ee387619c4ae12fd4438f203a0e4e1c47ec314861f4e9087cb33396a6873e8f9d2539a4b8e"
    When I finalize the Scrypt key
    Then the resulting key should equal "77d6576238657b203b19ca42c18a0497f16b4844e3074ae8dfdffa3fede21442fcd0069ded0948f8326a753a0fc81f17e8d3e0fb2e0d3628cf35e20c38d18906"
