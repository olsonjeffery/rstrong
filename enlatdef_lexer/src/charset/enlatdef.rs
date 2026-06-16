use std::{collections::HashMap, sync::LazyLock};

use rstrong_lib::lexer::{KeywordKind, LexemeKind};

use super::CharSet;

pub const OPEN_TUPLE_DELIM: char = '(';
pub const CLOSE_TUPLE_DELIM: char = ')';
pub const OPEN_STRUCT_DELIM: char = '[';
pub const CLOSE_STRUCT_DELIM: char = ']';
pub const OPEN_BLOCK_DELIM: char = '{';
pub const CLOSE_BLOCK_DELIM: char = '}';
pub const DATA_CELL_DELIM: char = ',';
pub const ALLOWED_PAREN_DELIM_SYMBOLS: [&str; 2] = ["(", ")"];
pub const ALLOWED_STRUCT_DELIM_SYMBOLS: [&str; 2] = ["[", "]"];
pub const ALLOWED_BLOCK_DELIM_SYMBOLS: [&str; 2] = ["{", "}"];
pub const DQ_STRING_DELIM: char = '"';
pub const TICK_STRING_DELIM: char = '`';
pub const CHAR_DELIM: char = '\'';
pub const VALUE_PROPERTY_DELIM: char = '.';
pub const ASSIGNMENT_OP: char = '=';
pub const RESULT_UNWRAP_OP: char = '?';
pub const STATEMENT_DELIM: char = ';';
pub const TELE_UNION_DELIM: char = '|';
pub const PULLDOWN_PREFIX: char = '$';
pub const BOOLEAN_TRUE_LITERAL: &str = "true";
pub const BOOLEAN_FALSE_LITERAL: &str = "false";
pub const TAG_SYMBOL: &str = "@";
pub const FIELD_KEY_SYMBOL: &str = ":";

pub const KW_FN: &str = "fn"; //
pub const KW_FNSET: &str = "fnset";
pub const KW_DYAD: &str = "dyad";
pub const KW_DATA: &str = "data"; //
pub const KW_META: &str = "meta";
pub const KW_EFFECT: &str = "effect";
pub const KW_EFF: &str = "eff";
pub const KW_HANDLER: &str = "handler";
pub const KW_HANDLE: &str = "handle";
pub const KW_MATCH: &str = "match"; //
pub const KW_LET: &str = "let"; //
pub const KW_LETREC: &str = "letrec";
pub const KW_RETURN: &str = "return";
pub const KW_BREAK: &str = "break";
pub const KW_LOOP: &str = "loop";
pub const KW_IF: &str = "if";
pub const KW_ELSE: &str = "else";

static FORBIDDEN_IDENT_PREFIX_SUFFIX: LazyLock<HashMap<String, ()>> = LazyLock::new(|| {
    let mut m = HashMap::new();
    m.insert("+".to_owned(), ());
    m.insert("-".to_owned(), ());
    m.insert("*".to_owned(), ());
    m.insert("/".to_owned(), ());
    m
});

static FORBIDDEN_IDENT_SYMBOLS: LazyLock<HashMap<String, ()>> = LazyLock::new(|| {
    let mut m = HashMap::new();
    m.insert(VALUE_PROPERTY_DELIM.to_string().to_owned(), ());
    m.insert(",".to_owned(), ());
    m.insert("^".to_owned(), ());
    m.insert("&".to_owned(), ());
    m.insert("!".to_owned(), ());
    m.insert("$".to_owned(), ());
    m.insert("?".to_owned(), ());
    m.insert("<".to_owned(), ());
    m.insert(">".to_owned(), ());
    m.insert("#".to_owned(), ());
    m.insert("=".to_owned(), ());
    m.insert("\"".to_owned(), ());
    m.insert("'".to_owned(), ());
    m.insert("`".to_owned(), ());
    m.insert("|".to_owned(), ());
    m
});

/// The English-Latin-Default Character Set for the Rstrong programming language
#[derive(Clone, Default)]
pub struct EnLatDefCharSet {}

impl EnLatDefCharSet {
    pub fn new() -> Self {
        EnLatDefCharSet {}
    }
}

impl CharSet for EnLatDefCharSet {
    fn is_numeric_decimal_separator(&self, c: char) -> bool {
        c == '.'
    }

    fn is_numeric_sign(&self, c: char) -> bool {
        c == '-'
    }

    fn is_forbidden_identifier_symbol(&self, s: &str) -> bool {
        FORBIDDEN_IDENT_SYMBOLS.contains_key(s)
    }

    fn is_forbidden_identifier_prefix_suffix(&self, s: &str) -> bool {
        FORBIDDEN_IDENT_PREFIX_SUFFIX.contains_key(s)
    }

    fn is_tuple_delimeter(&self, s: &str) -> bool {
        ALLOWED_PAREN_DELIM_SYMBOLS.contains(&s)
    }

    fn is_struct_delimeter(&self, s: &str) -> bool {
        ALLOWED_STRUCT_DELIM_SYMBOLS.contains(&s)
    }

    fn is_block_delimeter(&self, s: &str) -> bool {
        ALLOWED_BLOCK_DELIM_SYMBOLS.contains(&s)
    }

    fn is_rw_for_tagstyle_tag(&self, s: &str) -> bool {
        TAG_SYMBOL == s
    }

    fn is_rw_for_tagstyle_keyname(&self, s: &str) -> bool {
        FIELD_KEY_SYMBOL == s
    }
    fn is_data_cell_delimter(&self, s: &str) -> bool {
        "," == s
    }
    fn is_block_statement_delimter(&self, s: &str) -> bool {
        ";" == s
    }
    fn is_intra_delim_separator(&self, s: &str) -> bool {
        self.get_raw_lexeme_value(&LexemeKind::UnionVariantSeparator) == s
    }

    fn get_raw_lexeme_value(&self, lk: &LexemeKind) -> String {
        match lk {
            LexemeKind::UnionVariantSeparator => "::".to_owned(),
            LexemeKind::NumericLiteral(v, _numeric_kind) => v.to_owned(),
            LexemeKind::TelePrefix => ":".to_string(),
            LexemeKind::DataCellDelim => DATA_CELL_DELIM.to_string(),
            LexemeKind::StructDelimOpen => OPEN_STRUCT_DELIM.to_string(),
            LexemeKind::StructDelimClose => CLOSE_STRUCT_DELIM.to_string(),
            LexemeKind::TupleDelimOpen => OPEN_TUPLE_DELIM.to_string(),
            LexemeKind::TupleDelimClose => CLOSE_TUPLE_DELIM.to_string(),
            LexemeKind::BlockDelimOpen => OPEN_BLOCK_DELIM.to_string(),
            LexemeKind::BlockDelimClose => CLOSE_BLOCK_DELIM.to_string(),
            LexemeKind::ValuePropertySeparator => VALUE_PROPERTY_DELIM.to_string(),
            LexemeKind::RangeSplatSpreadDelim => {
                format!("{}{}", VALUE_PROPERTY_DELIM, VALUE_PROPERTY_DELIM)
            }
            LexemeKind::AssignmentOp => ASSIGNMENT_OP.to_string(),
            LexemeKind::ResultUnwrapOp => RESULT_UNWRAP_OP.to_string(),
            LexemeKind::StatementDelim => STATEMENT_DELIM.to_string(),
            LexemeKind::StringLiteral(s) => format!("\"{}\"", s),
            LexemeKind::CharLiteral(c) => format!("'{}'", c),
            LexemeKind::TeleUnionDelim => TELE_UNION_DELIM.to_string(),
            LexemeKind::Ident(s) => s.clone(),
            LexemeKind::IdentTag(s) => format!("{}{}", TAG_SYMBOL, s),
            LexemeKind::IdentFieldKey(s) => format!("{}{}", s, FIELD_KEY_SYMBOL),
            LexemeKind::IdentPulldown(s) => s.clone(),
            LexemeKind::IdentTyAbs(s) => s.clone(),
            LexemeKind::Unit => "()".to_owned(),
            LexemeKind::Keyword(KeywordKind::Fn) => KW_FN.to_owned(),
            LexemeKind::Keyword(KeywordKind::Let) => KW_LET.to_owned(),
            LexemeKind::Keyword(KeywordKind::Data) => KW_DATA.to_owned(),
            LexemeKind::Keyword(KeywordKind::Letrec) => KW_LETREC.to_owned(),
            LexemeKind::Keyword(KeywordKind::Match) => KW_MATCH.to_owned(),
            _ => "unknown!".to_owned(), // really shouldn't happen
        }
    }

    fn is_valid_ident_char(&self, c: char) -> bool {
        let c_str = c.to_string();
        c.is_alphanumeric()
            || (!c.is_whitespace()
                && !self.is_rw_for_tagstyle_tag(&c_str)
                && !self.is_rw_for_tagstyle_keyname(&c_str)
                && !self.is_forbidden_identifier_symbol(&c_str)
                && !self.is_block_delimeter(&c_str)
                && !self.is_block_statement_delimter(&c_str)
                && !self.is_data_cell_delimter(&c_str))
                && !ALLOWED_BLOCK_DELIM_SYMBOLS.contains(&c_str.as_str())
                && !ALLOWED_STRUCT_DELIM_SYMBOLS.contains(&c_str.as_str())
                && !ALLOWED_PAREN_DELIM_SYMBOLS.contains(&c_str.as_str())
    }
}
