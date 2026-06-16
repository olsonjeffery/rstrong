use cucumber::World;

use crate::steps::{charset::CharsetSpecsContext, parser::ParserSpecsContext};

pub type TheWorld = SpecsWorld;

#[derive(Clone, Default, Debug, World)]
pub struct SpecsWorld {
    pub corpus: String,
    pub charset_specs: CharsetSpecsContext,
    pub parser_specs: ParserSpecsContext,
}
