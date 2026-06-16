Feature: Teleology structs
  Scenario: teleology decl happy path
    Given the rstrong parser
    And a corpus like:
    """
:[foo: 10, bar: baz]
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind                      | span-start | span-end |
      |-----|---------------------------|------------|----------|
      | 0   | Literal(Numeric           | 1,7        | 1,8      |
      | 1   | TeleCell                  | 1,2        | 1,8      |
      | 2   | Ident                     | 1,16       | 1,18     |
      | 3   | TeleCell                  | 1,11       | 1,18     |
      | 4   | Tele(Struct               | 1,0        | 1,19     |
    And the flattened AST should have ident-like expressions matching:
      | pos | kind            | raw           | span-start | span-end |
      |-----|-----------------|---------------|------------|----------|
      | 2   | Ident           | baz           | 1,16       | 1,18     |
    And the expression at position 4 should reference these children:
      | pos |
      |-----|
      | 1   |
      | 3   |
  Scenario: teleology decl happy path trailing delim
    Given the rstrong parser
    And a corpus like:
    """
:[foo: 10,]
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind                      | span-start | span-end |
      |-----|---------------------------|------------|----------|
      | 0   | Literal(Numeric           | 1,7        | 1,8      |
      | 1   | TeleCell                  | 1,2        | 1,8      |
      | 2   | Tele(Struct               | 1,0        | 1,10     |
    And the expression at position 2 should reference these children:
      | pos |
      |-----|
      | 1   |
  Scenario: teleology decl happy path with atom/scalar cell
    Given the rstrong parser
    And a corpus like:
    """
:[foo: 10, bar]
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind                      | span-start | span-end |
      |-----|---------------------------|------------|----------|
      | 0   | Literal(Numeric           | 1,7        | 1,8      |
      | 1   | TeleCell                  | 1,2        | 1,8      |
      | 2   | Tele(Atom                 | 1,11       | 1,13     |
      | 3   | Tele(Struct               | 1,0        | 1,14     |
  Scenario: tele struct with nested struct
    Given the rstrong parser
    And a corpus like:
    """
:[foo: 10, [bar: 42]]
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind                      | span-start | span-end |
      |-----|---------------------------|------------|----------|
      | 0   | Literal(Numeric           | 1,7        | 1,8      |
      | 1   | TeleCell                  | 1,2        | 1,8      |
      | 2   | Literal(Numeric           | 1,17       | 1,18     |
      | 3   | TeleCell                  | 1,12       | 1,18     |
      | 4   | Tele(Struct               | 1,11       | 1,19     |
      | 5   | Tele(Struct               | 1,0        | 1,20     |
  Scenario: tele struct with nested struct, leading colon
    Given the rstrong parser
    And a corpus like:
    """
:[foo: 10, :[bar: 42]]
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind                      | span-start | span-end |
      |-----|---------------------------|------------|----------|
      | 0   | Literal(Numeric           | 1,7        | 1,8      |
      | 1   | TeleCell                  | 1,2        | 1,8      |
      | 2   | Literal(Numeric           | 1,18       | 1,19     |
      | 3   | TeleCell                  | 1,13       | 1,19     |
      | 4   | Tele(Struct               | 1,11       | 1,20     |
      | 5   | Tele(Struct               | 1,0        | 1,21     |
