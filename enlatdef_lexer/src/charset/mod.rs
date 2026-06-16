use core::fmt;

use rstrong_lib::lexer::LexemeKind;

pub mod enlatdef;

pub trait CharSet {
    // predicates
    fn is_numeric_decimal_separator(&self, c: char) -> bool;
    fn is_numeric_sign(&self, c: char) -> bool;
    fn is_forbidden_identifier_symbol(&self, s: &str) -> bool;
    fn is_forbidden_identifier_prefix_suffix(&self, s: &str) -> bool;
    fn is_tuple_delimeter(&self, s: &str) -> bool;
    fn is_struct_delimeter(&self, s: &str) -> bool;
    fn is_block_delimeter(&self, s: &str) -> bool;
    fn is_data_cell_delimter(&self, s: &str) -> bool;
    fn is_block_statement_delimter(&self, s: &str) -> bool;
    fn is_valid_ident_char(&self, c: char) -> bool;
    fn is_rw_for_tagstyle_tag(&self, s: &str) -> bool;
    fn is_rw_for_tagstyle_keyname(&self, s: &str) -> bool;
    fn is_intra_delim_separator(&self, s: &str) -> bool;
    // returns strings of fix lexemes (eg intra-delim-setp)
    fn get_raw_lexeme_value(&self, lk: &LexemeKind) -> String;
}

/// Used for default implementations of CharSet where you want to ensure it is
/// reset to a "real" CharSet implementation
#[derive(Clone, Default)]
pub struct TodoCharSet {}

impl fmt::Debug for dyn CharSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EnLatDefCharSet").finish()
    }
}

impl CharSet for TodoCharSet {
    fn is_numeric_decimal_separator(&self, _c: char) -> bool {
        todo!()
    }

    fn is_numeric_sign(&self, _c: char) -> bool {
        todo!()
    }

    fn is_forbidden_identifier_symbol(&self, _s: &str) -> bool {
        todo!()
    }

    fn is_forbidden_identifier_prefix_suffix(&self, _s: &str) -> bool {
        todo!()
    }

    fn is_rw_for_tagstyle_tag(&self, _s: &str) -> bool {
        todo!()
    }

    fn is_rw_for_tagstyle_keyname(&self, _s: &str) -> bool {
        todo!()
    }

    fn is_tuple_delimeter(&self, _s: &str) -> bool {
        todo!()
    }
    fn is_struct_delimeter(&self, _s: &str) -> bool {
        todo!()
    }
    fn is_block_delimeter(&self, _s: &str) -> bool {
        todo!()
    }
    fn is_data_cell_delimter(&self, _s: &str) -> bool {
        todo!()
    }
    fn is_block_statement_delimter(&self, _s: &str) -> bool {
        todo!()
    }
    fn get_raw_lexeme_value(&self, _lk: &LexemeKind) -> String {
        todo!()
    }
    fn is_intra_delim_separator(&self, _s: &str) -> bool {
        todo!()
    }
    fn is_valid_ident_char(&self, _c: char) -> bool {
        todo!()
    }
}
