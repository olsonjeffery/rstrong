@rstrong
@parser
@fn-invoke
Feature: Atom expressions
  Reasoning about these as expressions that are, for AST purposes,
  values (like a literal, or an identifier, etc), separate from
  their symbolic/logical value in type-checking or value bind etc

  Scenario: an expression consisting of a signed numeric int
    Given the rstrong parser
    And a corpus like:
    """
-100
    """
    When the corpus is parsed
    Then the flattened AST should have Literal expressions matching:
      | pos | kind            | raw     | span-start  | span-end  |
      |-----|-----------------|---------|-------------|-----------|
      | 0   | NumericInt      | -100    | 1,0         | 1,3       |
    And the numeric at flattened AST position 0 should be signed

  Scenario: an expression consisting of a numeric int
    Given the rstrong parser
    And a corpus like:
    """
1
    """
    When the corpus is parsed
    Then the flattened AST should have Literal expressions matching:
      | pos | kind            | raw     | span-start  | span-end  |
      |-----|-----------------|---------|-------------|-----------|
      | 0   | NumericInt      | 1       | 1,0         | 1,0       |
    And the numeric at flattened AST position 0 should be unsigned

  Scenario: an expression consisting of a numeric decimal
    Given the rstrong parser
    And a corpus like:
    """
1.2
    """
    When the corpus is parsed
    Then the flattened AST should have Literal expressions matching:
      | pos | kind            | raw     | span-start  | span-end  |
      |-----|-----------------|---------|-------------|-----------|
      | 0   | NumericDecimal  | 1.2     | 1,0         | 1,2       |

  Scenario: an expression consisting of a boolean false expression
    Given the rstrong parser
    And a corpus like:
    """
false
    """
    When the corpus is parsed
    Then the flattened AST should have Literal expressions matching:
      | pos | kind            | raw     | span-start  | span-end |
      |-----|-----------------|---------|-------------|----------|
      | 0   | Boolean         | false   | 1,0         | 1,4      |

  Scenario: an expression consisting of a boolean true expression
    Given the rstrong parser
    And a corpus like:
    """
true
    """
    When the corpus is parsed
    Then the flattened AST should have Literal expressions matching:
      | pos | kind            | raw     | span-start  | span-end |
      |-----|-----------------|---------|-------------|----------|
      | 0   | Boolean         | true    | 1,0         | 1,3      |

  Scenario: an expression consisting of a tick string expression
    Given the rstrong parser
    And a corpus like:
    """
`foo`
    """
    When the corpus is parsed
    Then the flattened AST should have Literal expressions matching:
      | pos | kind            | raw           | span-start | span-end |
      |-----|-----------------|---------------|------------|----------|
      | 0   | String          | foo           | 1,0        | 1,4      |

  Scenario: an expression consisting of a string expression
    Given the rstrong parser
    And a corpus like:
    """
"some string"
    """
    When the corpus is parsed
    Then the flattened AST should have Literal expressions matching:
      | pos | kind            | raw           | span-start | span-end |
      |-----|-----------------|---------------|------------|----------|
      | 0   | String          | some string   | 1,0        | 1,12     |

  Scenario: an expression consisting of a char expression
    Given the rstrong parser
    And a corpus like:
    """
'a'
    """
    When the corpus is parsed
    Then the flattened AST should have Literal expressions matching:
      | pos | kind            | raw           | span-start | span-end |
      |-----|-----------------|---------------|------------|----------|
      | 0   | Char            | a             | 1,0        | 1,2      |

  Scenario: an expression consisting of a bound identifier
    Given the rstrong parser
    And a corpus like:
    """
some-ident
    """
    When the corpus is parsed
    Then the flattened AST should have ident-like expressions matching:
      | pos | kind            | raw           | span-start | span-end |
      |-----|-----------------|---------------|------------|----------|
      | 0   | BoundIdent      | some-ident     | 1,0        | 1,9      |

  Scenario: an expression consisting of a tag
    Given the rstrong parser
    And a corpus like:
    """
@le-tag
    """
    When the corpus is parsed
    Then the flattened AST should have ident-like expressions matching:
      | pos | kind            | raw           | span-start | span-end |
      |-----|-----------------|---------------|------------|----------|
      | 0   | Tag             | le-tag        | 1,0        | 1,6      |

  Scenario: an expression consisting of the unit expr
    Given the rstrong parser
    And a corpus like:
    """
()
    """
    When the corpus is parsed
    Then the flattened AST should have Literal expressions matching:
      | pos | kind            | raw           | span-start | span-end |
      |-----|-----------------|---------------|------------|----------|
      | 0   | Unit            | ()            | 1,0        | 1,1      |
