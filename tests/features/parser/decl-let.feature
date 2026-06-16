Feature: Decl: Let
  Scenario: let expr with single ident binding
    Given the rstrong parser
    And a corpus like:
    """
{
  let foo = bar();
}
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind                      | span-start | span-end |
      |-----|---------------------------|------------|----------|
      | 0   | Ident                     | 2,6        | 2,8      |
      | 1   | Ident                     | 2,12       | 2,14     |
      | 2   | Invoke                  | 2,12       | 2,16     |
      | 3   | LetDecl                   | 2,2        | 2,16     |
      | 4   | Statement                 | 2,2        | 2,17     |
      | 5   | Block                     | 1,0        | 3,0      |
  Scenario: let expr with tele binding
    Given the rstrong parser
    And a corpus like:
    """
{
  let :(foo, bar) = bar();
}
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind                      | span-start | span-end |
      |-----|---------------------------|------------|----------|
      | 0   | Ident                     | 2,8        | 2,10     |
      | 1   | Ident                     | 2,13       | 2,15     |
      | 2   | Tele(Tuple                | 2,6        | 2,16     |
      | 3   | Ident                     | 2,20       | 2,22     |
      | 4   | Invoke                  | 2,20       | 2,24     |
      | 5   | LetDecl                   | 2,2        | 2,24     |
      | 6   | Statement                 | 2,2        | 2,25     |
      | 7   | Block                     | 1,0        | 3,0      |
