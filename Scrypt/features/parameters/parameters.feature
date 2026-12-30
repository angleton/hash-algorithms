Feature: Validate Scrypt cost parameters
  N must be a power of two greater than one; r and p must be positive.
  Invalid costs are rejected before memory-hard work begins.

  Scenario Outline: Valid costs
    Given the Scrypt parameters N <n>, r <r>, p <p>, and output length 32
    When I validate the Scrypt parameters
    Then the parameters should be accepted

    Examples:
      | n  | r | p |
      | 2  | 1 | 1 |
      | 16 | 2 | 2 |

  Scenario Outline: Invalid costs
    Given the Scrypt parameters N <n>, r <r>, p <p>, and output length 32
    When I validate the Scrypt parameters
    Then the parameter error should equal "<error>"

    Examples:
      | n  | r | p | error |
      | 0  | 1 | 1 | n must be a power of two greater than one |
      | 1  | 1 | 1 | n must be a power of two greater than one |
      | 3  | 1 | 1 | n must be a power of two greater than one |
      | 16 | 0 | 1 | r and p must be positive |
      | 16 | 1 | 0 | r and p must be positive |
