Feature: Expand bytes with single-iteration PBKDF2-HMAC-SHA256
  Scrypt uses one PBKDF2 iteration in both passes. Block indices are big-endian
  and output is truncated to the requested byte length.

  Scenario Outline: RFC 7914 section 11 vector and its prefixes
    Given the password "passwd" and salt "salt"
    And the Scrypt parameters N 16, r 1, p 1, and output length <length>
    When I run single-iteration PBKDF2-HMAC-SHA256
    Then the resulting key should equal "<key>"

    Examples:
      | length | key |
      | 0      | |
      | 1      | 55 |
      | 32     | 55ac046e56e3089fec1691c22544b605f94185216dde0465e68b9d57c20dacbc |
      | 33     | 55ac046e56e3089fec1691c22544b605f94185216dde0465e68b9d57c20dacbc49 |
      | 64     | 55ac046e56e3089fec1691c22544b605f94185216dde0465e68b9d57c20dacbc49ca9cccf179b645991664b39d77ef317c71b845b1e30bd509112041d3a19783 |
