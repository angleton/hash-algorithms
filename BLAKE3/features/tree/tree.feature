Feature: Reduce the BLAKE3 chunk tree
  Parent nodes combine left and right chaining values in a left-balanced tree.
  Non-power-of-two chunk counts must preserve the correct subtree shape.

  Scenario Outline: Reducing multiple chunks to root output
    Given an input of <length> bytes repeating values 0 through 250
    When I reduce the BLAKE3 tree
    Then the root should be a parent node
    When I emit 32 root bytes
    Then the resulting bytes should equal "<digest>"

    Examples:
      | length | digest                                                           |
      | 1025   | d00278ae47eb27b34faecf67b4fe263f82d5412916c1ffd97c8cb7fb814b8444 |
      | 2048   | e776b6028c7cd22a4d0ba182a8bf62205d2ef576467e838ed6f2529b85fba24a |
      | 2049   | 5f4d72f40d7a5f82b15ca2b2e44b1de3c2ef86c426c95c1af0b6879522563030 |
      | 3072   | b98cb0ff3623be03326b373de6b9095218513e64f1ee2edd2525c7ad1e5cffd2 |
      | 4096   | 015094013f57a5277b59d8475c0501042c0b642e531b0a1c8f58d2163229e969 |
      | 8192   | aae792484c8efe4f19e2ca7d371d8c467ffb10748d8a5a1ae579948f718a2a63 |
