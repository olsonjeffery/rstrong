Feature: Teleology sets
  Scenario: teleology set decl happy path
    Given the rstrong parser
    And a corpus like:
    """
:(10 | baz)
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind                      | span-start | span-end |
      |-----|---------------------------|------------|----------|
      | 0   | Numeric           | 1,2        | 1,3      |
      | 1   | Ident                     | 1,7        | 1,9      |
      | 2   | Tele(Set                | 1,0        | 1,10      |
    And the flattened AST should have ident-like expressions matching:
      | pos | kind            | raw           | span-start | span-end |
      |-----|-----------------|---------------|------------|----------|
      | 1   | Ident           | baz           | 1,7        | 1,9      |
    And the expression at position 2 should reference these children:
      | pos |
      |-----|
      | 0   |
      | 1   |
  Scenario: tele set with nested struct
    Given the rstrong parser
    And a corpus like:
    """
:(@foo | [bar: 42])
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind                      | span-start | span-end |
      |-----|---------------------------|------------|----------|
      | 0   | Tag               | 1,2        | 1,5      |
      | 1   | Numeric           | 1,15       | 1,16     |
      | 2   | TeleCell                  | 1,10        | 1,16     |
      | 3   | Tele(Struct               | 1,9        | 1,17     |
      | 4   | Tele(Set                | 1,0        | 1,18     |
  Scenario: tele set with nested struct, leading colon
    Given the rstrong parser
    And a corpus like:
    """
:(@foo | :[bar: 42])
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind                      | span-start | span-end |
      |-----|---------------------------|------------|----------|
      | 0   | Tag               | 1,2        | 1,5      |
      | 1   | Numeric           | 1,16       | 1,17     |
      | 2   | TeleCell                  | 1,11       | 1,17     |
      | 3   | Tele(Struct               | 1,9        | 1,18     |
      | 4   | Tele(Set                | 1,0        | 1,19     |
