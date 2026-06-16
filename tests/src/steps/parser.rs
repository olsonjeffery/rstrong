use cucumber::{gherkin::Step, given, then, when};

use anyhow::{Context, Result};
use parser::{do_parse, Expr, FastRef, IdentLikeExpr, LiteralExpr, TeleAtomExpr, TeleExpr};

use crate::common::TheWorld;

use super::charset::{given_en_def_charset_for_rstrong, when_the_corpus_is_fully_lexed};

#[derive(Clone, Debug, Default)]
pub struct ParserSpecsContext {
    pub fast: Vec<Expr>,
}

#[given(expr = "the rstrong parser")]
pub fn given_the_rstrong_parser(world: &mut TheWorld) -> Result<()> {
    given_en_def_charset_for_rstrong(world)?;
    world.parser_specs = ParserSpecsContext { fast: Vec::new() };
    Ok(())
}

#[when(expr = "the corpus is parsed")]
pub fn when_the_corpus_is_parsed(world: &mut TheWorld) -> Result<()> {
    when_the_corpus_is_fully_lexed(world)?;
    let lexemes = world.charset_specs.lexemes.clone();
    let exprs = do_parse(lexemes)?;
    world.parser_specs.fast = exprs;
    Ok(())
}

#[then(expr = "the flattened AST should have Literal expressions matching:")]
pub fn then_the_flattened_ast_should_have_literal_exprs(
    world: &mut TheWorld,
    step: &Step,
) -> Result<()> {
    let _fast = world.parser_specs.fast.clone();
    if let Some(table) = step.table().as_ref() {
        for (row_idx, row) in table.rows.iter().skip(2).enumerate() {
            let col0 = row
                .first()
                .ok_or(anyhow!("expected 1st col val in row {}", row_idx))?;
            let expected_l_kind = row
                .get(1)
                .ok_or(anyhow!("expected 2nd col val in row {}", row_idx))?;
            let expected_raw_expr = row
                .get(2)
                .ok_or(anyhow!("expected 3rd col val in row {}", row_idx))?;
            let col3 = row
                .get(3)
                .ok_or(anyhow!("expected 4th col val in row {}", row_idx))?;
            let start_span_str = col3.split(',').collect::<Vec<&str>>();
            let (start_line, start_col) = (
                start_span_str
                    .first()
                    .ok_or(anyhow!("start_span_str.first"))?
                    .to_owned()
                    .parse::<usize>()?,
                start_span_str
                    .last()
                    .ok_or(anyhow!("start_span_str.last"))?
                    .to_owned()
                    .parse::<usize>()?,
            );
            let col4 = row
                .get(4)
                .ok_or(anyhow!("expected 5th col val in row {}", row_idx))?;
            let end_span_str = col4.split(',').collect::<Vec<&str>>();
            let (end_line, end_col) = (
                end_span_str
                    .first()
                    .ok_or(anyhow!("end_span_str.first"))?
                    .to_owned()
                    .parse::<usize>()?,
                end_span_str
                    .last()
                    .ok_or(anyhow!("end_span_str.last"))?
                    .to_owned()
                    .parse::<usize>()?,
            );

            let fast_pos: usize = col0
                .parse()
                .context("couldn't convert col0 contents to usize")?;

            let target_expr = _fast.get(fast_pos).ok_or(anyhow!(
                "expected to find an Expr in flattened AST at idx {}, but didn't",
                fast_pos
            ))?;

            if !format!("{:?}", target_expr).contains(expected_l_kind) {
                return Err(anyhow!(
                    "expect kind matching something like '{:?}' but it was '{}'",
                    target_expr,
                    expected_l_kind,
                ));
            }

            match target_expr {
                Expr::Literal(le) => match le {
                    parser::LiteralExpr::String(span, raw_repr)
                    | parser::LiteralExpr::NumericInt { span, raw_repr, .. }
                    | parser::LiteralExpr::NumericDecimal { span, raw_repr, .. } => {
                        assert_eq!(
                            raw_repr, expected_raw_expr,
                            "raw representations of literal don't match"
                        );
                        assert_eq!(span.extent.0.line, start_line, "actual:expected start line");
                        assert_eq!(span.extent.0.col, start_col, "actual:expected start col");
                        assert_eq!(span.extent.1.line, end_line, "actual:expected end line");
                        assert_eq!(span.extent.1.col, end_col, "actual:expected end col");
                    }
                    parser::LiteralExpr::Boolean(span, v) => {
                        assert_eq!(
                            format!("{:?}", v),
                            *expected_raw_expr,
                            "actual:expected raw repr"
                        );
                        assert_eq!(span.extent.0.line, start_line, "actual:expected start line");
                        assert_eq!(span.extent.0.col, start_col, "actual:expected start col");
                        assert_eq!(span.extent.1.line, end_line, "actual:expected end line");
                        assert_eq!(span.extent.1.col, end_col, "actual:expected end col");
                    }
                    parser::LiteralExpr::Char(span, raw_repr) => {
                        assert_eq!(
                            *raw_repr,
                            expected_raw_expr.chars().last().ok_or(anyhow!("should've been able to pull a char off of the expected raw repr value"))?,
                            "raw representations of literal don't match"
                        );
                        assert_eq!(span.extent.0.line, start_line, "actual:expected start line");
                        assert_eq!(span.extent.0.col, start_col, "actual:expected start col");
                        assert_eq!(span.extent.1.line, end_line, "actual:expected end line");
                        assert_eq!(span.extent.1.col, end_col, "actual:expected end col");
                    }
                    parser::LiteralExpr::Unit(span) => {
                        // unit has a value of 'unit', but who cares being unit
                        // is the point of unit
                        assert_eq!(span.extent.0.line, start_line, "actual:expected start line");
                        assert_eq!(span.extent.0.col, start_col, "actual:expected start col");
                        assert_eq!(span.extent.1.line, end_line, "actual:expected end line");
                        assert_eq!(span.extent.1.col, end_col, "actual:expected end col");
                    }
                },
                e => return Err(anyhow!("expected a literal Expr, got {:?}", e)),
            }
        }
    }
    Ok(())
}

#[then(expr = "the numeric at flattened AST position {int} should be unsigned")]
pub fn then_the_numeric_at_flattened_ast_position_should_be_unsigned(
    world: &mut TheWorld,
    fast_pos: usize,
) -> Result<()> {
    let fast = &world.parser_specs.fast;
    let target = fast
        .get(fast_pos)
        .ok_or(anyhow!("expected value at pos {}, but was None", fast_pos))?;
    match target {
        Expr::Literal(LiteralExpr::NumericDecimal { signed, .. })
        | Expr::Literal(LiteralExpr::NumericInt { signed, .. }) => assert!(
            !signed,
            "expected signed on found numeric decimal/integer item to be false, but was true"
        ),
        d => return Err(anyhow!("expected a LiteralExpr::Numeric*, but got {:?}", d)),
    }
    Ok(())
}

#[then(expr = "the numeric at flattened AST position {int} should be signed")]
pub fn then_the_numeric_at_flattened_ast_position_should_be_signed(
    world: &mut TheWorld,
    fast_pos: usize,
) -> Result<()> {
    let fast = &world.parser_specs.fast;
    let target = fast
        .get(fast_pos)
        .ok_or(anyhow!("expected value at pos {}, but was None", fast_pos))?;
    match target {
        Expr::Literal(LiteralExpr::NumericDecimal { signed, .. })
        | Expr::Literal(LiteralExpr::NumericInt { signed, .. }) => assert!(
            signed,
            "expected signed on found numeric decimal/integer item to be true, but was false"
        ),
        d => return Err(anyhow!("expected a LiteralExpr::Numeric*, but got {:?}", d)),
    }
    Ok(())
}

#[then(expr = "the flattened AST should have ident-like expressions matching:")]
pub fn then_the_flattened_ast_at_position_should_be_a_bound_identifier_named(
    world: &mut TheWorld,
    step: &Step,
) -> Result<()> {
    let _fast = world.parser_specs.fast.clone();
    if let Some(table) = step.table().as_ref() {
        for (row_idx, row) in table.rows.iter().skip(2).enumerate() {
            let col0 = row
                .first()
                .ok_or(anyhow!("expected 1st col val in row {}", row_idx))?;
            let expected_ident_kind = row
                .get(1)
                .ok_or(anyhow!("expected 2nd col val in row {}", row_idx))?;
            let expected_ident_name = row
                .get(2)
                .ok_or(anyhow!("expected 3rd col val in row {}", row_idx))?;
            let col3 = row
                .get(3)
                .ok_or(anyhow!("expected 4th col val in row {}", row_idx))?;
            let col4 = row
                .get(4)
                .ok_or(anyhow!("expected 5th col val in row {}", row_idx))?;
            let start_span_str = col3.split(',').collect::<Vec<&str>>();
            let (start_line, start_col) = (
                start_span_str
                    .first()
                    .ok_or(anyhow!("start_span_str.first"))?
                    .to_owned()
                    .parse::<usize>()?,
                start_span_str
                    .last()
                    .ok_or(anyhow!("start_span_str.last"))?
                    .to_owned()
                    .parse::<usize>()?,
            );
            let end_span_str = col4.split(',').collect::<Vec<&str>>();
            let (end_line, end_col) = (
                end_span_str
                    .first()
                    .ok_or(anyhow!("end_span_str.first"))?
                    .to_owned()
                    .parse::<usize>()?,
                end_span_str
                    .last()
                    .ok_or(anyhow!("end_span_str.last"))?
                    .to_owned()
                    .parse::<usize>()?,
            );

            let fast_pos: usize = col0
                .parse()
                .context("couldn't convert col0 contents to usize")?;

            let target_expr = _fast.get(fast_pos).ok_or(anyhow!(
                "expected to find an Expr in flattened AST at idx {}, but didn't",
                fast_pos
            ))?;

            if !format!("{:?}", target_expr).contains(expected_ident_kind) {
                return Err(anyhow!(
                    "expect ident kind matching something like '{:?}' but it was '{}'",
                    target_expr,
                    expected_ident_kind,
                ));
            }

            match target_expr {
                Expr::TyAbs(IdentLikeExpr(span, actual_name))
                | Expr::PulldownExpand(IdentLikeExpr(span, actual_name))
                | Expr::Tag(IdentLikeExpr(span, actual_name))
                | Expr::FieldKey(IdentLikeExpr(span, actual_name))
                | Expr::BoundIdent(IdentLikeExpr(span, actual_name)) => {
                    assert_eq!(
                        actual_name, expected_ident_name,
                        "actual:expected ident name"
                    );
                    assert_eq!(span.extent.0.line, start_line, "actual:expected start line");
                    assert_eq!(span.extent.0.col, start_col, "actual:expected start col");
                    assert_eq!(span.extent.1.line, end_line, "actual:expected end line");
                    assert_eq!(span.extent.1.col, end_col, "actual:expected end col");
                }
                Expr::Tele(TeleExpr::Atom(
                    span,
                    TeleAtomExpr::Ident(IdentLikeExpr(_, actual_name)),
                )) => {
                    assert_eq!(
                        actual_name, expected_ident_name,
                        "actual:expected ident name"
                    );
                    assert_eq!(span.extent.0.line, start_line, "actual:expected start line");
                    assert_eq!(span.extent.0.col, start_col, "actual:expected start col");
                    assert_eq!(span.extent.1.line, end_line, "actual:expected end line");
                    assert_eq!(span.extent.1.col, end_col, "actual:expected end col");
                }
                e => return Err(anyhow!("expected BoundIdentExpr, but got {:?}", e)),
            }
        }
    }
    Ok(())
}

#[then(expr = "the flattened AST should be populated as:")]
pub fn then_the_flattened_ast_should_be_populated_as(
    world: &mut TheWorld,
    step: &Step,
) -> Result<()> {
    let _fast = world.parser_specs.fast.clone();
    if let Some(table) = step.table().as_ref() {
        for (row_idx, row) in table.rows.iter().skip(2).enumerate() {
            let col0 = row
                .first()
                .ok_or(anyhow!("expected 1st col val in row {}", row_idx))?;
            let fast_pos = col0
                .parse::<usize>()
                .context("expced to convert col0 to a usize, but couldn't")?;
            let expected_expr_kind = row
                .get(1)
                .ok_or(anyhow!("expected 2nd col val in row {}", row_idx))?;
            let col2 = row
                .get(2)
                .ok_or(anyhow!("expected 2nd col val in row {}", row_idx))?;
            let (start_line, start_col) = pull_line_col_from(col2)?;
            let col3 = row
                .get(3)
                .ok_or(anyhow!("expected 3rd col val in row {}", row_idx))?;
            let (end_line, end_col) = pull_line_col_from(col3)?;

            let target_expr = _fast.get(fast_pos).ok_or(anyhow!(
                "expected entry at fast_pos {}, but was None",
                fast_pos
            ))?;
            if !format!("{:?}", target_expr).contains(expected_expr_kind) {
                return Err(anyhow!(
                    "expect expr kind at fast_pos {} matching something like '{}' but it was '{:?}'",
                    fast_pos,
                    expected_expr_kind,
                    target_expr,
                ));
            }
            let actual_span = target_expr.get_span();
            assert_eq!(
                actual_span.extent.0.line, start_line,
                "fast_pos: {} actual:expected start line",
                fast_pos
            );
            assert_eq!(
                actual_span.extent.0.col, start_col,
                "fast_pos {} actual:expected start col",
                fast_pos
            );
            assert_eq!(
                actual_span.extent.1.line, end_line,
                "fast_pos {} actual:expected end line",
                fast_pos
            );
            assert_eq!(
                actual_span.extent.1.col, end_col,
                "fast_pos {} actual:expected end col",
                fast_pos
            );
        }
    }
    Ok(())
}

#[then(expr = "the expression at position {int} should reference these children:")]
pub fn then_the_expression_at_position_should_reference_these_children(
    world: &mut TheWorld,
    target_fast_pos: usize,
    step: &Step,
) -> Result<()> {
    let _fast = world.parser_specs.fast.clone();
    let target_expr = _fast.get(target_fast_pos).ok_or(anyhow!(
        "expected entry at fast_pos {}, but was None",
        target_fast_pos
    ))?;
    if let Some(table) = step.table().as_ref() {
        for (row_idx, row) in table.rows.iter().skip(2).enumerate() {
            let col0 = row
                .first()
                .ok_or(anyhow!("expected 1st col val in row {}", row_idx))?;
            let expected_child_fast_pos = col0
                .parse::<usize>()
                .context("expected to convert col0 to a usize, but couldn't")?;
            let actual_child_fast_refs = target_expr.get_child_fast_refs()?;
            assert!(
                actual_child_fast_refs.contains(&FastRef(expected_child_fast_pos)),
                "expected fast_pos {} to be a child of target at pos {}, but wasn't",
                expected_child_fast_pos,
                target_fast_pos
            );
        }
    }
    Ok(())
}

fn pull_line_col_from(input: &str) -> Result<(usize, usize)> {
    let start_span_str = input.split(',').collect::<Vec<&str>>();
    let (start_line, start_col) = (
        start_span_str
            .first()
            .ok_or(anyhow!("start_span_str.first"))?
            .to_owned()
            .parse::<usize>()?,
        start_span_str
            .last()
            .ok_or(anyhow!("start_span_str.last"))?
            .to_owned()
            .parse::<usize>()?,
    );
    Ok((start_line, start_col))
}
