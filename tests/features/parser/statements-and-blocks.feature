Feature: Statements and Blocks
  Scenario: A Basic Block + statements
    Given the rstrong parser
    And a corpus like:
    """
{
  10;
  foo;
}
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind            | span-start | span-end |
      |-----|-----------------|------------|----------|
      | 0   | Numeric         | 2,2        | 2,3      |
      | 1   | Statement       | 2,2        | 2,4      |
      | 2   | BoundIdent      | 3,2        | 3,4      |
      | 3   | Statement       | 3,2        | 3,5      |
      | 4   | Block           | 1,0        | 4,0      |
    And the expression at position 4 should reference these children:
      | pos |
      |-----|
      | 1   |
      | 3   |
    And the expression at position 1 should reference these children:
      | pos |
      |-----|
      | 0   |
    And the expression at position 3 should reference these children:
      | pos |
      |-----|
      | 2   |
  Scenario: Tail statement in Block can omit semicolon
    Given the rstrong parser
    And a corpus like:
    """
{
  10;
  foo
}
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind            | span-start | span-end |
      |-----|-----------------|------------|----------|
      | 0   | Numeric         | 2,2        | 2,3      |
      | 1   | Statement       | 2,2        | 2,4      |
      | 2   | BoundIdent      | 3,2        | 3,4      |
      | 3   | Statement       | 3,2        | 3,4      |
      | 4   | Block           | 1,0        | 4,0      |
