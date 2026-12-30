Feature: Compute HMAC-SHA256
  HMAC authenticates the password-keyed messages used by both PBKDF2 passes.
  Keys longer than 64 bytes must first be hashed. These are RFC 4231 vectors.

  Scenario: A short key
    Given the HMAC key "4a656665" and message "what do ya want for nothing?"
    When I calculate HMAC-SHA256
    Then the resulting key should equal "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"

  Scenario: A key longer than the SHA-256 block
    Given an HMAC key of 131 bytes each equal to "aa" and message "Test Using Larger Than Block-Size Key - Hash Key First"
    When I calculate HMAC-SHA256
    Then the resulting key should equal "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54"
