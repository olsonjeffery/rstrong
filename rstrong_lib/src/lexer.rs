use crate::corpus_span::CorpusSpan;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lexeme {
    pub content: LexemeKind,
    pub span: CorpusSpan,
}

impl Lexeme {
    pub fn new(kind: LexemeKind, span: CorpusSpan) -> Self {
        Lexeme {
            content: kind,
            span,
        }
    }
}

#[derive(Default, Clone, Debug, PartialEq)]
pub enum LexemeKind {
    #[default]
    Unit, // not actually used in lexer atm
    // FIXME this sucks break these up into different ident kinds
    Ident(String),
    IdentTag(String),
    IdentPulldown(String),
    IdentTyAbs(String),
    IdentFieldKey(String),
    TupleDelimOpen,
    TupleDelimClose,
    StructDelimOpen,
    StructDelimClose,
    BlockDelimOpen,
    BlockDelimClose,
    TelePrefix,
    TeleUnionDelim,
    UnionVariantSeparator,
    ValuePropertySeparator,
    DataCellDelim,
    RangeSplatSpreadDelim,
    AssignmentOp,
    ResultUnwrapOp,
    StatementDelim,
    Keyword(KeywordKind),
    BooleanLiteral(bool),
    NumericLiteral(String, NumericKind),
    StringLiteral(String),
    CharLiteral(char),
    Invalid(String),
    Eof,
}

#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub enum KeywordKind {
    #[default]
    Fn,
    Data,
    Let,
    Letrec,
    Match,
    Eff
}

#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub enum NumericKind {
    #[default]
    UnsignedInt,
    SignedInt,
    UnsignedDecimal,
    SignedDecimal,
}
