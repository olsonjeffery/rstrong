Feature: Teleology tuples
  Scenario: teleology decl happy path
    Given the rstrong parser
    And a corpus like:
    """
:(10, baz)
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind                      | span-start | span-end |
      |-----|---------------------------|------------|----------|
      | 0   | Numeric           | 1,2        | 1,3      |
      | 1   | Ident                     | 1,6        | 1,8      |
      | 2   | Tele(Tuple                | 1,0        | 1,9      |
    And the flattened AST should have ident-like expressions matching:
      | pos | kind            | raw           | span-start | span-end |
      |-----|-----------------|---------------|------------|----------|
      | 1   | Ident           | baz           | 1,6        | 1,8      |
    And the expression at position 2 should reference these children:
      | pos |
      |-----|
      | 0   |
      | 1   |
  Scenario: teleology decl happy path trailing delim
    Given the rstrong parser
    And a corpus like:
    """
:(@foo,)
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind                      | span-start | span-end |
      |-----|---------------------------|------------|----------|
      | 0   | Tag               | 1,2        | 1,5      |
      | 1   | Tele(Tuple                | 1,0        | 1,7      |
    And the expression at position 1 should reference these children:
      | pos |
      |-----|
      | 0   |
  Scenario: tele struct with nested struct
    Given the rstrong parser
    And a corpus like:
    """
:(@foo, [bar: 42])
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind                      | span-start | span-end |
      |-----|---------------------------|------------|----------|
      | 0   | Tag               | 1,2        | 1,5      |
      | 1   | Numeric           | 1,14       | 1,15     |
      | 2   | TeleCell                  | 1,9        | 1,15     |
      | 3   | Tele(Struct               | 1,8        | 1,16     |
      | 4   | Tele(Tuple                | 1,0        | 1,17     |
  Scenario: tele struct with nested struct, leading colon
    Given the rstrong parser
    And a corpus like:
    """
:(@foo, :[bar: 42])
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind                      | span-start | span-end |
      |-----|---------------------------|------------|----------|
      | 0   | Tag               | 1,2        | 1,5      |
      | 1   | Numeric           | 1,15       | 1,16     |
      | 2   | TeleCell                  | 1,10       | 1,16     |
      | 3   | Tele(Struct               | 1,8        | 1,17     |
      | 4   | Tele(Tuple                | 1,0        | 1,18     |
