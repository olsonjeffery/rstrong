use std::{cell::RefCell, default::Default, rc::Rc};

use cucumber::{gherkin::Step, given, then, when};

use anyhow::Result;
use enlatdef_lexer::charset::{enlatdef::EnLatDefCharSet, CharSet, TodoCharSet};
use enlatdef_lexer::lexer::Lexer;
use rstrong_lib::lexer::{Lexeme, LexemeKind, NumericKind};

use crate::common::{SpecsWorld, TheWorld};

#[derive(Clone, Debug)]
pub struct CharsetSpecsContext {
    pub lexemes: Vec<Lexeme>,
    pub last_err: Option<String>,
    pub charset: Rc<RefCell<dyn CharSet>>,
}

impl Default for CharsetSpecsContext {
    fn default() -> Self {
        Self {
            lexemes: Default::default(),
            last_err: Default::default(),
            charset: Rc::new(RefCell::new(TodoCharSet {})),
        }
    }
}

#[given(expr = "the en-lat-def charset for rstrong")]
pub fn given_en_def_charset_for_rstrong(world: &mut SpecsWorld) -> Result<()> {
    world.charset_specs = CharsetSpecsContext {
        lexemes: Vec::new(),
        last_err: None,
        charset: Rc::new(RefCell::new(EnLatDefCharSet {})),
    };
    Ok(())
}

#[when("the corpus is fully lexed")]
pub fn when_the_corpus_is_fully_lexed(world: &mut SpecsWorld) -> Result<()> {
    //let corpus = world.corpus.clone();
    let mut lexemes: Vec<Lexeme> = Vec::new();
    let mut lexer = Lexer::new(world.charset_specs.charset.clone(), world.corpus.chars(), 0);
    loop {
        match lexer.next_lexeme() {
            Ok(Some(Lexeme {
                content: LexemeKind::Invalid(i),
                span,
                ..
            })) => {
                return Err(anyhow!(
                    "lexer returned Invalid, message: {:?} {:?}",
                    i,
                    span
                ))
            }
            Ok(Some(l)) => {
                lexemes.push(l);
            }
            Ok(None) => break,
            Err(e) => {
                world.charset_specs.last_err = Some(e.to_string());
                return Err(anyhow!(
                    "got an err from lexing: {:?} lexemes: {:?}",
                    e,
                    lexemes
                ));
            }
        };
    }
    world.charset_specs.lexemes = lexemes;
    Ok(())
}

#[then("it should be lexer valid")]
pub fn then_it_should_be_lexer_valid(world: &mut TheWorld) -> Result<()> {
    let has_invalids =
        world
            .charset_specs
            .lexemes
            .iter()
            .fold((false, " ".to_owned()), |acc, curr| {
                if let LexemeKind::Invalid(c) = curr.content.clone() {
                    (true, c)
                } else {
                    acc
                }
            });
    if has_invalids.0 {
        return Err(anyhow!(
            "have an invalid lexeme parsed in output: {:?}; complete sequence: {:?}",
            has_invalids.1,
            world.charset_specs.lexemes.clone()
        ));
    }
    let has_err = world.charset_specs.last_err.is_some();
    if has_err {
        return Err(anyhow!(
            "have lexer error: {:?}",
            world
                .charset_specs
                .last_err
                .as_ref()
                .ok_or(anyhow!("expected last_err to be populated; wasn't"))?
        ));
    }
    Ok(())
}

#[then(regex = r#"^the corpus should be lexed as:$"#)]
pub fn then_the_corpus_should_be_lexed_as(world: &mut SpecsWorld, step: &Step) -> Result<()> {
    if let Some(table) = step.table().as_ref() {
        // make sure the len of the table matches the number of lexemes in charset_specs
        let table_len = table.rows.iter().skip(2).count();
        let lexemes_count = world.charset_specs.lexemes.len();
        assert_eq!(
            table_len, lexemes_count,
            "Expected {} lexemes, got {}; raw lexemes: {:?}",
            table_len, lexemes_count, &world.charset_specs.lexemes
        );

        // iterate through table, compare with lexemes by collection idx
        for (lexeme_idx, row) in table.rows.iter().skip(2).enumerate() {
            // skip header
            assert_eq!(
                2,
                row.len(),
                "expected 2 entries, got {}; raw content: {:?}",
                row.len(),
                row
            );
            let lexeme = world.charset_specs.lexemes.get(lexeme_idx).ok_or(anyhow!(
                "exepected a lexeme in results at position {}",
                lexeme_idx
            ))?;

            let expected_kind = row
                .first()
                .ok_or(anyhow!("expected content in cell 1 of row.. wasn't there"))?
                .to_lowercase()
                .clone();

            let actual_lexeme_kind = format!("{:?}", &lexeme.content).to_lowercase();
            if !actual_lexeme_kind.contains(&expected_kind) {
                return Err(anyhow!(
                    "expected lexeme kind: {:?} actual: {:?}",
                    expected_kind,
                    actual_lexeme_kind
                ));
            }

            let expected_raw_value = row.get(1).ok_or(anyhow!(
                "expected content in cell 2 of row, but wasn't there"
            ))?;
            if String::is_empty(expected_raw_value) {
                continue; // when we are passed an empty raw-value
                          // we interpret that as a sign to skip the check
            }
            let actual_raw_value = &world
                .charset_specs
                .charset
                .borrow()
                .get_raw_lexeme_value(&lexeme.content);
            assert_eq!(expected_raw_value, actual_raw_value);
        }
        Ok(())
    } else {
        Err(anyhow!("expected a table to be defined, was None"))
    }
}

#[then(expr = "the last lexeme should have a raw value of {string}")]
pub fn then_the_last_lexeme_should_have_a_raw_value_of(
    world: &mut TheWorld,
    expected_raw_val: String,
) -> Result<()> {
    let target = world
        .charset_specs
        .lexemes
        .last()
        .ok_or(anyhow!("expected at least one lexeme, there were none"))?;
    assert_eq!(
        world
            .charset_specs
            .charset
            .borrow()
            .get_raw_lexeme_value(&target.content),
        expected_raw_val
    );
    Ok(())
}

#[then("the last lexeme should have a numeric kind of Unsigned Decimal")]
pub fn then_the_last_lexeme_should_have_a_numeric_kind_of_unsigned_decimal(
    world: &mut TheWorld,
) -> Result<()> {
    let target = world
        .charset_specs
        .lexemes
        .last()
        .ok_or(anyhow!("expected at least one lexeme, there were none"))?;
    match target.content.clone() {
        LexemeKind::NumericLiteral(_, numeric_kind) => {
            assert_eq!(numeric_kind, NumericKind::UnsignedDecimal);
        }
        n => return Err(anyhow!("expected Numeric lexeme, got {:?}", n)),
    }
    Ok(())
}

#[then("the last lexeme should have a numeric kind of Signed Decimal")]
pub fn then_the_last_lexeme_should_have_a_numeric_kind_of_signed_decimal(
    world: &mut TheWorld,
) -> Result<()> {
    let target = world
        .charset_specs
        .lexemes
        .last()
        .ok_or(anyhow!("expected at least one lexeme, there were none"))?;
    match target.content.clone() {
        LexemeKind::NumericLiteral(_, numeric_kind) => {
            assert_eq!(numeric_kind, NumericKind::SignedDecimal);
        }
        n => return Err(anyhow!("expected Numeric lexeme, got {:?}", n)),
    }
    Ok(())
}

#[then("the last lexeme should have a numeric kind of Unsigned Int")]
pub fn then_the_last_lexeme_should_have_a_numeric_kind_of_unsigned_int(
    world: &mut TheWorld,
) -> Result<()> {
    let target = world
        .charset_specs
        .lexemes
        .last()
        .ok_or(anyhow!("expected at least one lexeme, there were none"))?;
    match target.content.clone() {
        LexemeKind::NumericLiteral(_, numeric_kind) => {
            assert_eq!(numeric_kind, NumericKind::UnsignedInt);
        }
        n => return Err(anyhow!("expected Numeric lexeme, got {:?}", n)),
    }
    Ok(())
}

#[then("the last lexeme should have a numeric kind of Signed Int")]
pub fn then_the_last_lexeme_should_have_a_numeric_kind_of_signed_int(
    world: &mut TheWorld,
) -> Result<()> {
    let target = world
        .charset_specs
        .lexemes
        .last()
        .ok_or(anyhow!("expected at least one lexeme, there were none"))?;
    match target.content.clone() {
        LexemeKind::NumericLiteral(_, numeric_kind) => {
            assert_eq!(numeric_kind, NumericKind::SignedInt);
        }
        n => return Err(anyhow!("expected Numeric lexeme, got {:?}", n)),
    }
    Ok(())
}

#[then(expr = "the following symbols should be forbidden anywhere in identifiers:")]
fn the_following_symbols_should_be_forbidden_anywhere_in_identifiers(
    world: &mut TheWorld,
    step: &Step,
) -> Result<()> {
    // Write code here that turns the phrase above into concrete actions
    if let Some(table) = step.table().as_ref() {
        for row in table.rows.iter().skip(1) {
            // skip header
            assert_eq!(1, row.len());
            let expected_forbidden = &row[0];
            assert!(
                world
                    .charset_specs
                    .charset
                    .borrow()
                    .is_forbidden_identifier_symbol(expected_forbidden),
                "expected {} to be forbidden, wasn't",
                expected_forbidden
            );
        }
        Ok(())
    } else {
        Err(anyhow!("expected a table to be defined, was None"))
    }
}

#[then(expr = "the following symbols should be forbidden as identifier prefixes or suffixes:")]
fn the_following_symbols_should_be_forbidden_as_identifier_prefixes_or_suffixes(
    world: &mut TheWorld,
    step: &Step,
) -> Result<()> {
    // Write code here that turns the phrase above into concrete actions
    if let Some(table) = step.table().as_ref() {
        for row in table.rows.iter().skip(1) {
            // skip header
            assert_eq!(1, row.len());
            let expected_forbidden = &row[0];
            assert!(
                world
                    .charset_specs
                    .charset
                    .borrow()
                    .is_forbidden_identifier_prefix_suffix(expected_forbidden),
                "expected {} to be forbidden, wasn't",
                expected_forbidden
            );
        }
        Ok(())
    } else {
        Err(anyhow!("expected a table to be defined, was None"))
    }
}

#[then(expr = "symbol {string} should be reserved for tag prefix")]
fn identifier_should_be_reserved_for_tag_prefix(
    world: &mut TheWorld,
    expected: String,
) -> Result<()> {
    assert!(world
        .charset_specs
        .charset
        .borrow()
        .is_rw_for_tagstyle_tag(&expected));
    Ok(())
}

#[then(expr = "symbol {string} should be reserved for tag suffix")]
fn identifier_should_be_reserved_for_tag_suffix(
    world: &mut TheWorld,
    expected: String,
) -> Result<()> {
    assert!(world
        .charset_specs
        .charset
        .borrow()
        .is_rw_for_tagstyle_keyname(&expected));
    Ok(())
}
#[then(expr = "{string} and {string} should be the tuple delimiters")]
fn and_should_be_the_tuple_delimeters(
    world: &mut TheWorld,
    expected_start: String,
    expected_end: String,
) -> Result<()> {
    assert!(world
        .charset_specs
        .charset
        .borrow()
        .is_tuple_delimeter(&expected_start));
    assert!(world
        .charset_specs
        .charset
        .borrow()
        .is_tuple_delimeter(&expected_end));
    Ok(())
}
#[then(expr = "{string} and {string} should be the struct delimiters")]
fn and_should_be_the_struct_delimeters(
    world: &mut TheWorld,
    expected_start: String,
    expected_end: String,
) -> Result<()> {
    assert!(world
        .charset_specs
        .charset
        .borrow()
        .is_struct_delimeter(&expected_start));
    assert!(world
        .charset_specs
        .charset
        .borrow()
        .is_struct_delimeter(&expected_end));
    Ok(())
}
#[then(expr = "{string} and {string} should be the block delimiters")]
fn and_should_be_the_block_delimeters(
    world: &mut TheWorld,
    expected_start: String,
    expected_end: String,
) -> Result<()> {
    assert!(world
        .charset_specs
        .charset
        .borrow()
        .is_block_delimeter(&expected_start));
    assert!(world
        .charset_specs
        .charset
        .borrow()
        .is_block_delimeter(&expected_end));
    Ok(())
}
#[then(expr = "{string} should be the data cell delimiter")]
fn then_should_be_the_data_delimter(world: &mut TheWorld, expected_delim: String) -> Result<()> {
    assert!(world
        .charset_specs
        .charset
        .borrow()
        .is_data_cell_delimter(&expected_delim));
    Ok(())
}
#[then(expr = "{string} should be the block statement delimiter")]
fn then_should_be_the_block_statement_delimter(
    world: &mut TheWorld,
    expected_delim: String,
) -> Result<()> {
    assert!(world
        .charset_specs
        .charset
        .borrow()
        .is_block_statement_delimter(&expected_delim));
    Ok(())
}
