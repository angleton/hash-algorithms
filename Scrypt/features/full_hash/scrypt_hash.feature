Feature: Derive a Scrypt key
  Scrypt combines PBKDF2, Salsa20/8, and a memory-hard ROMix to derive a key.

  Scenario Outline: Deriving keys from known vectors
    Given the password "<password>" and salt "<salt>"
    And the Scrypt parameters N <n>, r <r>, p <p>, and output length <length>
    When I derive the Scrypt key
    Then the resulting key should equal "<key>"

    Examples:
      | password | salt | n  | r | p | length | key |
      |          |      | 16 | 1 | 1 | 64     | 77d6576238657b203b19ca42c18a0497f16b4844e3074ae8dfdffa3fede21442fcd0069ded0948f8326a753a0fc81f17e8d3e0fb2e0d3628cf35e20c38d18906 |
      | pleaseletmein | SodiumChloride | 16 | 1 | 2 | 64 | 4906a835dadabea036bdb0bddbc7687ff7674613ab7a858669323554d1986b5b39ff8ca4806612db046122e0cacf03067a73831a3e5c6dbba950fdef5a35c917 |
      | password | NaCl | 1024 | 8 | 16 | 64 | fdbabe1c9d3472007856e7190d01e9fe7c6ad7cbc8237830e77376634b3731622eaf30d92e22a3886ff109279d9830dac727afb94a83ee6d8360cbdfa2cc0640 |

  Scenario Outline: Larger blocks, multiple lanes, and partial output
    Given the password "password" and salt "salt"
    And the Scrypt parameters N <n>, r <r>, p <p>, and output length <length>
    When I derive the Scrypt key
    Then the resulting key should equal "<key>"

    Examples:
      | n  | r | p | length | key |
      | 2  | 1 | 1 | 1      | 6d |
      | 16 | 2 | 1 | 33     | 3542784e3a6729fcad3e831acde065935863ac59ddc77ddc69043bb55f1a883784 |
      | 16 | 2 | 2 | 65     | 75943de5532eb6487899f817fdd2384f3257392cbaa1808e369d0403f72de9ba94342fc7143921b21999152177caabd7f7d5309f39c3707e69c7bd3ee5268b4905 |
      | 16 | 1 | 1 | 0      | |

  Scenario: Following every pipeline step for the first RFC vector
    Given the password "" and salt ""
    And the Scrypt parameters N 16, r 1, p 1, and output length 64
    When I expand the Scrypt input
    Then the block should equal "f7ce0b653d2d72a4108cf5abe912ffdd777616dbbb27a70e8204f3ae2d0f6fad89f68f4811d1e87bcc3bd7400a9ffd29094f0184639574f39ae5a1315217bcd7894991447213bb226c25b54da86370fbcd984380374666bb8ffcb5bf40c254b067d27c51ce4ad5fed829c90b505a571b7f4d1cad6a523cda770e67bceaaf7e89"
    When I mix each Scrypt lane
    Then the block should equal "79ccc193629debca047f0b70604bf6b62ce3dd4a9626e355fafc6198e6ea2b46d58413673b99b029d665c357601fb426a0b2f4bba200ee9f0a43d19b571a9c71ef1142e65d5a266fddca832ce59faa7cac0b9cf1be2bffca300d01ee387619c4ae12fd4438f203a0e4e1c47ec314861f4e9087cb33396a6873e8f9d2539a4b8e"
    When I finalize the Scrypt key
    Then the resulting key should equal "77d6576238657b203b19ca42c18a0497f16b4844e3074ae8dfdffa3fede21442fcd0069ded0948f8326a753a0fc81f17e8d3e0fb2e0d3628cf35e20c38d18906"