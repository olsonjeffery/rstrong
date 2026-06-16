Feature: Teleology Atoms
  Scenario: tele struct with splat
    Given the rstrong parser
    And a corpus like:
    """
:[foo: 10, ..]
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind                      | span-start | span-end |
      |-----|---------------------------|------------|----------|
      | 0   | NumericInt           | 1,7        | 1,8      |
      | 1   | TeleCell                  | 1,2        | 1,8      |
      | 2   | Splat                  | 1,11       | 1,12     |
      | 3   | Tele(Struct               | 1,0        | 1,13     |
  Scenario: tele struct with decimal & bool
    Given the rstrong parser
    And a corpus like:
    """
:[foo: 10.0, bar: true]
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind                      | span-start | span-end |
      |-----|---------------------------|------------|----------|
      | 0   | NumericDecimal            | 1,7        | 1,10     |
      | 1   | TeleCell                  | 1,2        | 1,10     |
      | 2   | Boolean                   | 1,18       | 1,21     |
      | 3   | TeleCell                  | 1,13       | 1,21     |
      | 4   | Tele(Struct               | 1,0        | 1,22     |
  Scenario: tele struct with ident field key + string/char
    Given the rstrong parser
    And a corpus like:
    """
:[foo "1", bar: 'x']
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind                      | span-start | span-end |
      |-----|---------------------------|------------|----------|
      | 0   | String                    | 1,6        | 1,8      |
      | 1   | TeleCell                     | 1,2        | 1,8      |
      | 2   | Char                      | 1,16       | 1,18     |
      | 3   | TeleCell                  | 1,11       | 1,18      |
      | 4   | Tele(Struct               | 1,0        | 1,19     |
  Scenario: tele struct with unit
    Given the rstrong parser
    And a corpus like:
    """
:[foo: ()]
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind                      | span-start | span-end |
      |-----|---------------------------|------------|----------|
      | 0   | Unit                      | 1,7        | 1,8      |
      | 1   | TeleCell                  | 1,2        | 1,8      |
      | 2   | Tele(Struct               | 1,0        | 1,9     |
