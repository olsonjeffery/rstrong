use cucumber::{gherkin::Step, given};

use crate::common::SpecsWorld;

use anyhow::Result;

pub mod charset;
pub mod parser;

#[given(regex = r#"^a corpus like:(\w?.*)$"#)]
pub fn given_a_corpus_like(world: &mut SpecsWorld, step: &Step) -> Result<()> {
    world.corpus = step
        .docstring
        .clone()
        .ok_or_else(|| anyhow!("expected a docstring on Step, was none"))?;
    Ok(())
}
