Feature: Expand Scrypt input into independent lanes
  The initial PBKDF2 pass emits 128 * r * p bytes before ROMix.

  Scenario: The initial expansion from the first RFC 7914 Scrypt vector
    Given the password "" and salt ""
    And the Scrypt parameters N 16, r 1, p 1, and output length 64
    When I expand the Scrypt input
    Then the block should equal "f7ce0b653d2d72a4108cf5abe912ffdd777616dbbb27a70e8204f3ae2d0f6fad89f68f4811d1e87bcc3bd7400a9ffd29094f0184639574f39ae5a1315217bcd7894991447213bb226c25b54da86370fbcd984380374666bb8ffcb5bf40c254b067d27c51ce4ad5fed829c90b505a571b7f4d1cad6a523cda770e67bceaaf7e89"

  Scenario Outline: Lane count and block size determine expansion length
    Given the password "password" and salt "salt"
    And the Scrypt parameters N 16, r <r>, p <p>, and output length 32
    When I expand the Scrypt input
    Then the expanded input should contain <bytes> bytes

    Examples:
      | r | p | bytes |
      | 1 | 1 | 128   |
      | 1 | 2 | 256   |
      | 2 | 3 | 768   |
