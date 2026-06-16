Feature: Decl: Data
  Scenario: Struct data happy path
    Given the rstrong parser
    And a corpus like:
    """
data :[first: $String, second: $Boolean]
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind                      | span-start | span-end |
      |-----|---------------------------|------------|----------|
      | 0   | Pulldown                  | 1,14       | 1,20     |
      | 1   | TeleCell                  | 1,7        | 1,20     |
      | 2   | Pulldown                  | 1,31       | 1,38     |
      | 3   | TeleCell                  | 1,23       | 1,38     |
      | 4   | Tele(Struct               | 1,5        | 1,39     |
      | 5   | DataDecl                  | 1,0        | 1,39     |
  Scenario: Tuple data happy path
    Given the rstrong parser
    And a corpus like:
    """
data :($String, :[first: $String, second: $Boolean])
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind                      | span-start | span-end |
      |-----|---------------------------|------------|----------|
      | 0   | Pulldown                  | 1,7       | 1,13     |
      | 1   | Pulldown                  | 1,25       | 1,31     |
      | 2   | TeleCell                  | 1,18        | 1,31     |
      | 3   | Pulldown                  | 1,42       | 1,49     |
      | 4   | TeleCell                  | 1,34       | 1,49     |
      | 5   | Tele(Struct               | 1,16        | 1,50     |
      | 6   | Tele(Tuple               | 1,5        | 1,51     |
      | 7   | DataDecl                  | 1,0        | 1,51     |
  Scenario: Union data happy path
    Given the rstrong parser
    And a corpus like:
    """
data :[Foo | Bar: ($String, $Boolean)]
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind                      | span-start | span-end |
      |-----|---------------------------|------------|----------|
      | 0   | Ident                  | 1,7       | 1,9     |
      | 1   | Pulldown                  | 1,19       | 1,25     |
      | 2   | Pulldown                  | 1,28       | 1,35     |
      | 3   | Tele(Tuple               | 1,18        | 1,36     |
      | 4   | TeleCell                  | 1,13       | 1,36     |
      | 5   | Tele(Union               | 1,5        | 1,37     |
      | 6   | DataDecl                  | 1,0        | 1,37     |
  Scenario: Set data happy path
    Given the rstrong parser
    And a corpus like:
    """
data :($String | $String)
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind                      | span-start | span-end |
      |-----|---------------------------|------------|----------|
      | 0   | Pulldown                  | 1,7       | 1,13     |
      | 1   | Pulldown                  | 1,17       | 1,23     |
      | 2   | Tele(Set               | 1,5        | 1,24     |
      | 3   | DataDecl                  | 1,0        | 1,24     |
