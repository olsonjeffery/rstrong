Feature: Non-declaration Compound Expressions
  Scenario: Value-property access
    Given the rstrong parser
    And a corpus like:
    """
some-outer.some-inner
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind            | span-start | span-end |
      |-----|-----------------|------------|----------|
      | 0   | BoundIdent      | 1,0        | 1,9      |
      | 1   | BoundIdent      | 1,11       | 1,20     |
      | 2   | ValuePropAccess | 1,0        | 1,20     |
    And the flattened AST should have ident-like expressions matching:
      | pos | kind            | raw           | span-start | span-end |
      |-----|-----------------|---------------|------------|----------|
      | 0   | BoundIdent      | some-outer    | 1,0        | 1,9      |
      | 1   | BoundIdent      | some-inner    | 1,11       | 1,20     |

  Scenario: Fn Invoke
    Given the rstrong parser
    And a corpus like:
    """
{
  a-nice-fn(36, "foo");
}
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind            | span-start | span-end |
      |-----|-----------------|------------|----------|
      | 0   | BoundIdent      | 2,2        | 2,10     |
      | 1   | Literal         | 2,12       | 2,13     |
      | 2   | Literal         | 2,16       | 2,20     |
      | 3   | Invoke        | 2,2        | 2,21     |
      | 4   | Statement       | 2,2        | 2,22     |
      | 5   | Block           | 1,0        | 3,0      |
  Scenario: Another Fn Invoke
    Given the rstrong parser
    And a corpus like:
    """
{
  THEFT-load("/foo");
}
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind            | span-start | span-end |
      |-----|-----------------|------------|----------|
      | 0   | BoundIdent      | 2,2        | 2,11     |
      | 1   | Literal         | 2,13       | 2,18     |
      | 2   | Invoke        | 2,2        | 2,19     |
      | 3   | Statement       | 2,2        | 2,20     |
      | 4   | Block           | 1,0        | 3,0      |
    And the flattened AST should have ident-like expressions matching:
      | pos | kind            | raw           | span-start | span-end |
      |-----|-----------------|---------------|------------|----------|
      | 0   | BoundIdent      | THEFT-load     | 2,2        | 2,11    |
    And the flattened AST should have Literal expressions matching:
      | pos | kind            | raw           | span-start | span-end |
      |-----|-----------------|---------------|------------|----------|
      | 1   | String         | /foo            | 2,13       | 2,18    |
    And the expression at position 2 should reference these children:
      | pos |
      |-----|
      | 0   |
      | 1   |
    And the expression at position 3 should reference these children:
      | pos |
      |-----|
      | 2   |
    And the expression at position 4 should reference these children:
      | pos |
      |-----|
      | 3   |

  Scenario: Paramless Fn Invoke
    Given the rstrong parser
    And a corpus like:
    """
{
  a-nicer-fn();
}
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind            | span-start | span-end |
      |-----|-----------------|------------|----------|
      | 0   | BoundIdent      | 2,2        | 2,11     |
      | 1   | Invoke        | 2,2        | 2,13     |
      | 2   | Statement       | 2,2        | 2,14     |
      | 3   | Block           | 1,0        | 3,0      |
    And the flattened AST should have ident-like expressions matching:
      | pos | kind            | raw           | span-start | span-end |
      |-----|-----------------|---------------|------------|----------|
      | 0   | BoundIdent      | a-nicer-fn     | 2,2        | 2,11    |
    And the expression at position 1 should reference these children:
      | pos |
      |-----|
      | 0   |
    And the expression at position 2 should reference these children:
      | pos |
      |-----|
      | 1   |
    And the expression at position 3 should reference these children:
      | pos |
      |-----|
      | 2   |

  Scenario: BFCS Fn Invoke
    Given the rstrong parser
    And a corpus like:
    """
{
  outer-item.some-fn();
}
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind            | span-start | span-end |
      |-----|-----------------|------------|----------|
      | 0   | BoundIdent      | 2,2        | 2,11     |
      | 1   | BoundIdent      | 2,13       | 2,19     |
      | 2   | Invoke        | 2,13       | 2,21     |
      | 3   | ValuePropAccess | 2,2        | 2,21     |
      | 4   | Statement       | 2,2        | 2,22     |
      | 5   | Block           | 1,0        | 3,0      |
    And the flattened AST should have ident-like expressions matching:
      | pos | kind            | raw           | span-start | span-end |
      |-----|-----------------|---------------|------------|----------|
      | 0   | BoundIdent      | outer-item    | 2,2        | 2,11     |
      | 1   | BoundIdent      | some-fn       | 2,13       | 2,19     |
    And the expression at position 2 should reference these children:
      | pos |
      |-----|
      | 1   |
    And the expression at position 3 should reference these children:
      | pos |
      |-----|
      | 0   |
      | 2   |
    And the expression at position 4 should reference these children:
      | pos |
      |-----|
      | 3   |
    And the expression at position 5 should reference these children:
      | pos |
      |-----|
      | 4   |

  Scenario: Tuple expression nesting (ie non-fn invoke)
    # this looks dumb and arbitrary atm but will make a lot more sense
    # when dyads are implemented
    Given the rstrong parser
    And a corpus like:
    """
{
(inner-fn(55.4));
}
    """
    When the corpus is parsed
    Then the flattened AST should be populated as:
      | pos | kind            | span-start | span-end |
      |-----|-----------------|------------|----------|
      | 0   | BoundIdent      | 2,1        | 2,8      |
      | 1   | Numeric         | 2,10       | 2,13     |
      | 2   | Invoke          | 2,1        | 2,14     |
      | 3   | TupleScalar     | 2,0        | 2,15     |
      | 4   | Statement       | 2,0        | 2,16     |
      | 5   | Block           | 1,0        | 3,0      |
    And the flattened AST should have ident-like expressions matching:
      | pos | kind            | raw           | span-start | span-end |
      |-----|-----------------|---------------|------------|----------|
      | 0   | BoundIdent      | inner-fn    | 2,1        | 2,8      |
    And the flattened AST should have Literal expressions matching:
      | pos | kind            | raw           | span-start | span-end |
      |-----|-----------------|---------------|------------|----------|
      | 1   | Numeric         | 55.4            | 2,10       | 2,13     |
    And the expression at position 2 should reference these children:
      | pos |
      |-----|
      | 0   |
      | 1   |
    And the expression at position 3 should reference these children:
      | pos |
      |-----|
      | 2   |
    And the expression at position 4 should reference these children:
      | pos |
      |-----|
      | 3   |
    And the expression at position 5 should reference these children:
      | pos |
      |-----|
      | 4   |
