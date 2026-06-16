Feature: Decl: Function: fn
  Scenario: Parameterless function decl
    Given the rstrong parser
    And a corpus like:
    """
fn :[args: (), ret: $Boolean] {
  true
}
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind                      | span-start | span-end |
      |-----|---------------------------|------------|----------|
      | 0   | Unit                      | 1,11        | 1,12     |
      | 1   | TeleCell                  | 1,5        | 1,12     |
      | 2   | Pulldown                  | 1,20        | 1,27     |
      | 3   | TeleCell                  | 1,15        | 1,27     |
      | 4   | Tele(Struct               | 1,3        | 1,28     |
      | 5   | Boolean                   | 2,2        | 2,5      |
      | 6   | Statement                 | 2,2        | 2,5      |
      | 7   | Block                     | 1,30       | 3,0      |
      | 8   | FnDecl                  | 1,0        | 3,0      |
  Scenario: fn with empty block
    Given the rstrong parser
    And a corpus like:
    """
fn :[args: (), ret: $Boolean] {}
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind                      | span-start | span-end |
      |-----|---------------------------|------------|----------|
      | 0   | Unit                      | 1,11        | 1,12     |
      | 1   | TeleCell                  | 1,5        | 1,12     |
      | 2   | Pulldown                  | 1,20        | 1,27     |
      | 3   | TeleCell                  | 1,15        | 1,27     |
      | 4   | Tele(Struct               | 1,3        | 1,28     |
      | 5   | Block                     | 1,30       | 1,31      |
      | 6   | FnDecl                  | 1,0        | 1,31      |
