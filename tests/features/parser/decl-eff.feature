Feature: Decl: Effect
  Scenario: Eff data happy path
    Given the rstrong parser
    And a corpus like:
    """
eff :[do-thing: [args: [first: $String, second: $Boolean], ret: $Boolean]]
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind                      | span-start | span-end |
      |-----|---------------------------|------------|----------|
      | 0   | Pulldown                  | 1,31       | 1,37     |
      | 1   | TeleCell                  | 1,24       | 1,37     |
      | 2   | Pulldown                  | 1,48       | 1,55     |
      | 3   | TeleCell                  | 1,40       | 1,55     |
      | 4   | Tele(Struct               | 1,23       | 1,56     |
      | 5   | TeleCell                  | 1,17       | 1,56     |
      | 6   | Pulldown                  | 1,64       | 1,71     |
      | 7   | TeleCell                  | 1,59       | 1,71     |
      | 8   | Tele(Struc                | 1,16       | 1,72     |
      | 9   | TeleCell                  | 1,6        | 1,72     |
      | 10  | EffDecl                   | 1,0        | 1,73     |
  
