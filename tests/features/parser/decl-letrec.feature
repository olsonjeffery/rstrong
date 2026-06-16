Feature: Decl: Letrec
  Scenario: letrec with simple local binding
    Given the rstrong parser
    And a corpus like:
    """
letrec {
  :[Int] = THEFT-load("/core-types");
  foo = fn :[args: (), ret: ()] {};
}
fn :[args: [id-val: $Int], ret: $Int] {
  foo();
  id-val
}
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind                      | span-start | span-end |
      |-----|---------------------------|------------|----------|
      | 0   | Ident                     | 2,4        | 2,6      |
      | 1   | Tele(Struct               | 2,2        | 2,7      |
      | 2   | Ident                     | 2,11        | 2,20      |
      | 3   | String                    | 2,22       | 2,34     |
      | 4   | Invoke                  | 2,11       | 2,35     |
      | 5   | LetRecBinding             | 2,2        | 2,36     |
      | 6   | Ident                     | 3,2        | 3,4      |
      | 7   | Unit                      | 3,19        | 3,20      |
      | 8   | TeleCell                  | 3,13       | 3,20     |
      | 9   | Unit                      | 3,28       | 3,29     |
      | 10   | TeleCell                  | 3,23       | 3,29     |
      | 11  | Tele(Struct               | 3,11       | 3,30     |
      | 12  | Block                     | 3,32       | 3,33     |
      | 13  | FnDecl                    | 3,8        | 3,33     |
      | 14  | LetRecBinding             | 3,2        | 3,34     |
      | 15  | Pulldown                  | 5,20        | 5,23     |
      | 16  | TeleCell                  | 5,12        | 5,23     |
      | 17  | Tele(Struct               | 5,11       | 5,24     |
      | 18  | TeleCell                  | 5,5        | 5,24     |
      | 19  | Pulldown                  | 5,32        | 5,35     |
      | 20  | TeleCell                  | 5,27        | 5,35     |
      | 21  | Tele(Struct               | 5,3        | 5,36     |
      | 22  | Ident                     | 6,2        | 6,4      |
      | 23  | Invoke                  | 6,2        | 6,6      |
      | 24  | Statement                 | 6,2        | 6,7      |
      | 25  | Ident                     | 7,2        | 7,7      |
      | 26  | Statement                 | 7,2        | 7,7      |
      | 27  | Block                     | 5,38       | 8,0      |
      | 28  | FnDecl                    | 5,0        | 8,0      |
      | 29  | LetRecDecl                | 1,0        | 8,0      |
