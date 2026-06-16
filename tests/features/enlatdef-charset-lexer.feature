Feature: EnLatDef Charset Lexer
    # Charsets are a user-specifiable collection of unicode characters/glyphs, along with a preference for LtR or RtL support
    # they govern lexing rules for rstrong forms/notation. They allow the rstrong language to exist in multiple varieties that
    # are tailored to a specific locale or usecase
    Scenario: en-lat-def unsigned decimal
        Given the en-lat-def charset for rstrong
        And a corpus like:
        """
12.0
        """
        When the corpus is fully lexed
        Then it should be lexer valid
        And the last lexeme should have a raw value of "12.0"
        And the last lexeme should have a numeric kind of Unsigned Decimal
    Scenario: en-lat-def signed decimal
        Given the en-lat-def charset for rstrong
        And a corpus like:
        """
-12.0
        """
        When the corpus is fully lexed
        Then it should be lexer valid
        And the last lexeme should have a raw value of "-12.0"
        And the last lexeme should have a numeric kind of Signed Decimal
    Scenario: en-lat-def unsigned natural
        Given the en-lat-def charset for rstrong
        And a corpus like:
        """
12
        """
        When the corpus is fully lexed
        Then it should be lexer valid
        And the last lexeme should have a raw value of "12"
        And the last lexeme should have a numeric kind of Unsigned Int
    Scenario: en-lat-def signed natural
        Given the en-lat-def charset for rstrong
        And a corpus like:
        """
-12
        """
        When the corpus is fully lexed
        Then it should be lexer valid
        And the last lexeme should have a raw value of "-12"
        And the last lexeme should have a numeric kind of Signed Int
    ################################
    #                              #
    ################################
    Scenario: en-lat-def forbids use of any arithmetic operator in identifier prefixes
        Given the en-lat-def charset for rstrong
        Then the following symbols should be forbidden as identifier prefixes or suffixes:
        | symbol |
        | /      |
        | *      |
        | -      |
        | +      |
    Scenario: en-lat-def forbids use of some symbols anywhere in identifier
        #period, comma, caret, ampersand, exclamation-point, question-mark in identifiers
        # gt/lt
        Given the en-lat-def charset for rstrong
        Then the following symbols should be forbidden anywhere in identifiers:
        | symbol |
        | .      |
        | ,      |
        | ^      |
        | &      |
        | !      |
        | ?      |
        | <      |
        | >      |
        | #      |
    Scenario: en-lat-def pulldowns are prefixed with a dollar sign
        Given the en-lat-def charset for rstrong
        And a corpus like:
        """
fn :[tyabs: ?T, args: [foo $Bar]] { .. }
        """
        When the corpus is fully lexed
        Then it should be lexer valid
        And the corpus should be lexed as:
        | kind                  | raw-val   |
        |-----------------------|-----------|
        | Keyword               | fn        |
        | TelePrefix            | :         |
        | StructDelimOpen       | [         |
        | FieldKey              | tyabs:    |
        | TyAbs                 | T         |
        | DataCellDelim         | ,         |
        | FieldKey              | args:     |
        | StructDelimOpen       | [         |
        | Ident                 | foo       |
        | Pulldown              | Bar       |
        | StructDelimClose      | ]         |
        | StructDelimClose      | ]         |
        | BlockDelimOpen        | {         |
        | RangeSplatSpreadDelim | ..        |
        | BlockDelimClose       | }         |
    Scenario: en-def uses the 'at sign' as tag prefix
        Given the en-lat-def charset for rstrong
        Then symbol "@" should be reserved for tag prefix
    Scenario: en-def uses the colon as the tag suffix
        Given the en-lat-def charset for rstrong
        Then symbol ":" should be reserved for tag suffix
    Scenario: en-lat-deff tag lexing
        Given the en-lat-def charset for rstrong
        And a corpus like:
        """
@some-tag
        """
        When the corpus is fully lexed
        Then it should be lexer valid
        And the corpus should be lexed as:
        | kind                  | raw-val    |
        |-----------------------|------------|
        | Tag                   | @some-tag  |
    Scenario: en-lat-def uses parens for tuple begin/end
        Given the en-lat-def charset for rstrong
        Then "(" and ")" should be the tuple delimiters
    Scenario: en-lat-def uses box braces for struct-like data
        Given the en-lat-def charset for rstrong
        Then "[" and "]" should be the struct delimiters
    Scenario: en-lat-def uses curly braces for block delimeters
        Given the en-lat-def charset for rstrong
        Then "{" and "}" should be the block delimiters
    Scenario: en-def uses commas for data cell delimiting (tuple & struct)
        Given the en-lat-def charset for rstrong
        Then "," should be the data cell delimiter
    Scenario: en-def uses semicolons for block statement delimiting
        Given the en-lat-def charset for rstrong
        Then ";" should be the block statement delimiter
    Scenario: en-def uses semicolons for block statement delimiting
        Given the en-lat-def charset for rstrong
        And a corpus like:
        """
some-act(1.2);
        """
        When the corpus is fully lexed
        Then it should be lexer valid
        And the corpus should be lexed as:
        | kind                  | raw-val   |
        |-----------------------|-----------|
        | Ident                 | some-act  |
        | TupleDelimOpen        | (         |
        | Numeric               | 1.2       |
        | TupleDelimClose       | )         |
        | StatementDelim        | ;         |
    Scenario: en-lat-def tuple content
        Given the en-lat-def charset for rstrong
        And a corpus like:
        """
(foo, bar, 1)
        """
        When the corpus is fully lexed
        Then it should be lexer valid
        And the corpus should be lexed as:
        | kind                  | raw-val   |
        |-----------------------|-----------|
        | TupleDelimOpen        | (         |
        | Ident                 | foo       |
        | DataCellDelim         | ,         |
        | Ident                 | bar       |
        | DataCellDelim         | ,         |
        | Numeric               | 1         |
        | TupleDelimClose       | )         |
    Scenario: en-lat-def uses double-colon to specify enum::varient relationship
        Given the en-lat-def charset for rstrong
        And a corpus like:
        """
Foo::bar
        """
        When the corpus is fully lexed
        Then it should be lexer valid
        And the corpus should be lexed as:
        | kind                  | raw-val   |
        |-----------------------|-----------|
        | Ident                 | Foo       |
        | UnionVariantSeparator | ::        |
        | Ident                 | bar       |
  Scenario: en-lat-def has property access, shown by a period between the container and the property
        Given the en-lat-def charset for rstrong
        And a corpus like:
        """
some-value.some-prop
        """
        When the corpus is fully lexed
        Then it should be lexer valid
        And the corpus should be lexed as:
        | kind                   | raw-val    |
        |------------------------|------------|
        | Ident                  | some-value |
        | ValuePropertySeparator | .          |
        | Ident                  | some-prop  |
    Scenario: en-def uses an period to connect the data and function-identifier being invoked
        Given the en-lat-def charset for rstrong
        And a corpus like:
        """
val.some-func()
        """
        When the corpus is fully lexed
        Then it should be lexer valid
        And the corpus should be lexed as:
        | kind                   | raw-val    |
        |------------------------|------------|
        | Ident                  | val        |
        | ValuePropertySeparator | .          |
        | Ident                  | some-func  |
        | Unit                   | ()         |
    Scenario: en-def uses a single-colon to separate a tag from the start of the teleology
        Given the en-lat-def charset for rstrong
        And a corpus like:
        """
:[foo: Bar, baz]
        """
        When the corpus is fully lexed
        Then it should be lexer valid
        And the corpus should be lexed as:
        | kind                  | raw-val   |
        |-----------------------|-----------|
        | TelePrefix            | :         |
        | StructDelimOpen       | [         |
        | FieldKey              | foo:      |
        | Ident                 | Bar       |
        | DataCellDelim         | ,         |
        | Ident                 | baz       |
        | StructDelimClose      | ]         |
    Scenario: en-lat-def uses a pipe character to separate unioned entries in a teleology
        Given the en-lat-def charset for rstrong
        And a corpus like:
        """
:[Foo | Bar]
        """
        When the corpus is fully lexed
        Then it should be lexer valid
        And the corpus should be lexed as:
        | kind                  | raw-val   |
        |-----------------------|-----------|
        | TelePrefix            | :         |
        | StructDelimOpen       | [         |
        | Ident                 | Foo       |
        | TeleUnionDelim        |           |
        | Ident                 | Bar       |
        | StructDelimClose      | ]         |
    Scenario: en-def uses a single-colon to separate a tag from the start of the teleogoloy
        Given the en-lat-def charset for rstrong
        And a corpus like:
        """
let val = a-func-that-returns-a-result()?
        """
        When the corpus is fully lexed
        Then it should be lexer valid
        And the corpus should be lexed as:
        | kind                  | raw-val                       |
        |-----------------------|-------------------------------|
        | Keyword               | let                           |
        | Ident                 | val                           |
        | AssignmentOp          | =                             |
        | Ident                 | a-func-that-returns-a-result  |
        | Unit                  | ()                            |
        | ResultUnwrapOp        | ?                             |
    Scenario: en-lat-def uses a leading two-periods for a "splat"/spread operator, optionally followed by an identifier
        Given the en-lat-def charset for rstrong
        And a corpus like:
        """
:[foo: Bar, ..]
        """
        When the corpus is fully lexed
        Then it should be lexer valid
        And the corpus should be lexed as:
        | kind                  | raw-val   |
        |-----------------------|-----------|
        | TelePrefix            | :         |
        | StructDelimOpen       | [         |
        | FieldKey              | foo:      |
        | Ident                 | Bar       |
        | DataCellDelim         | ,         |
        | RangeSplatSpreadDelim | ..        |
        | StructDelimClose      | ]         |
    Scenario: en-lat-def uses a triple-period/elipsis to represent a range
        Given the en-lat-def charset for rstrong
        And a corpus like:
        """
0..some-val
        """
        When the corpus is fully lexed
        Then it should be lexer valid
        And the corpus should be lexed as:
        | kind                   | raw-val    |
        |------------------------|------------|
        | Numeric                | 0          |
        | RangeSplatSpreadDelim  | ..         |
        | Ident                  | some-val   |
    Scenario: en-lat-def uses "_" to indicate an unmapped identfier
        Given the en-lat-def charset for rstrong
        And a corpus like:
        """
let :(foo, _) = some-action()
        """
        When the corpus is fully lexed
        Then it should be lexer valid
        And the corpus should be lexed as:
        | kind                  | raw-val       |
        |-----------------------|---------------|
        | Keyword               | let           |
        | TelePrefix            | :             |
        | TupleDelimOpen        | (             |
        | Ident                 | foo           |
        | DataCellDelim         | ,             |
        | Ident                 | _             |
        | TupleDelimClose       | )             |
        | AssignmentOp          | =             |
        | Ident                 | some-action   |
        | Unit                  | ()            |
    Scenario: en-lat-def uses double-quotes as a string delimeter (happy path)
        Given the en-lat-def charset for rstrong
        And a corpus like:
        """
"basic string"
        """
        When the corpus is fully lexed
        Then it should be lexer valid
        And the corpus should be lexed as:
        | kind                   | raw-val        |
        |------------------------|----------------|
        | StringLiteral          | "basic string" |
    Scenario: en-lat-def uses double-quotes as a string delimeter (escaped quotes)
        Given the en-lat-def charset for rstrong
        And a corpus like:
        """
"\"basic string\""
        """
        When the corpus is fully lexed
        Then it should be lexer valid
        And the corpus should be lexed as:
        | kind          | raw-val              |
        |---------------|----------------------|
        | StringLiteral | "\\"basic string\\"" |
    Scenario: en-lat-def uses the tick-mark as a string delimeter
        Given the en-lat-def charset for rstrong
        And a corpus like:
        """
`tick" string`
        """
        When the corpus is fully lexed
        Then it should be lexer valid
        And the corpus should be lexed as:
        | kind                   | raw-val        |
        |------------------------|----------------|
        | StringLiteral          | "tick" string" |
    Scenario: en-lat-def uses single-quote as the char delimeter
        Given the en-lat-def charset for rstrong
        And a corpus like:
        """
'x'
        """
        When the corpus is fully lexed
        Then it should be lexer valid
        And the corpus should be lexed as:
        | kind                   | raw-val |
        |------------------------|---------|
        | CharLiteral            | 'x'     |
