use rstrong_lib::{
    corpus_span::CorpusSpan,
    lexer::{Lexeme, LexemeKind},
};

use anyhow::{Context, Result, anyhow};

use crate::{
    Expr, FastRef, IdentLikeExpr, LiteralExpr, TeleAtomExpr, TeleCellExpr, TeleExpr,
    pr_impl::{PeekableLexemes, integrate_expr_vecs},
};

enum CellParseProgress {
    Begin,
    ScalarCell(TeleExpr),
    JustTagAnnotations(Vec<IdentLikeExpr>),
    IncompletePairCell {
        tag_annotations: Option<Vec<IdentLikeExpr>>,
        key_name: TeleAtomExpr,
    },
    DoneHaveCell(Vec<Expr>, Lexeme),
    DoneNoCell(Lexeme),
}

pub fn parse_tele(pi: &mut PeekableLexemes<'_>, outer: bool) -> Result<Vec<Expr>> {
    // guard peek
    let has_tele_prefix = match pi.peek_or_die().context("parse_tele(): peek_or_die fail")? {
        Lexeme {
            content: LexemeKind::TelePrefix,
            ..
        } => true,
        d if outer => {
            return Err(anyhow!(
                "parse_tele(): expected tele prefix at start; got {:?}",
                d
            ));
        }
        _ => false,
    };
    // advance past opening tele prefix
    let start_span = if has_tele_prefix {
        pi.next()
            .ok_or(anyhow!(
                "parse_tele: expected consumed lexeme; isn't there; shouldn't happen"
            ))?
            .span
    } else {
        pi.peek_or_die()?.span
    };

    // next going to be a tuple or struct opening delim, which should drive
    // subsequent behavior
    match pi
        .peek_or_die()
        .context("parse_tele(): going for opening tele delim, got None")?
    {
        // containers (tuple, set, struct, union)
        Lexeme {
            content: LexemeKind::TupleDelimOpen,
            ..
        } => parse_tele_tuple_or_set(pi, start_span),
        Lexeme {
            content: LexemeKind::StructDelimOpen,
            ..
        } => parse_tele_struct_or_union(pi, start_span),
        // ATOMS
        Lexeme { content: lk, .. } if is_lexeme_kind_a_tele_atom(lk) => parse_tele_atom(pi),
        d => Err(anyhow!(
            "parse_tele: expected parsing tuple content, instead got {:?}",
            d
        )),
    }
}

fn parse_tele_atom(pi: &mut PeekableLexemes<'_>) -> Result<Vec<Expr>> {
    let Lexeme { content: lk, span } = pi.next().ok_or(anyhow!(
        "parse_tele_atom expected to pull next off of lexeme stream, got None"
    ))?;
    match lk {
        LexemeKind::CharLiteral(c) => Ok(vec![Expr::Tele(TeleExpr::Atom(
            *span,
            crate::TeleAtomExpr::TeleLiteral(LiteralExpr::Char(*span, *c)),
        ))]),
        LexemeKind::BooleanLiteral(c) => Ok(vec![Expr::Tele(TeleExpr::Atom(
            *span,
            crate::TeleAtomExpr::TeleLiteral(LiteralExpr::Boolean(*span, *c)),
        ))]),
        LexemeKind::NumericLiteral(repr, nk) => Ok(vec![Expr::Tele(TeleExpr::Atom(
            *span,
            crate::TeleAtomExpr::TeleLiteral(match nk {
                rstrong_lib::lexer::NumericKind::UnsignedInt => LiteralExpr::NumericInt {
                    span: *span,
                    raw_repr: repr.to_owned(),
                    signed: false,
                },
                rstrong_lib::lexer::NumericKind::SignedInt => LiteralExpr::NumericInt {
                    span: *span,
                    raw_repr: repr.to_owned(),
                    signed: true,
                },
                rstrong_lib::lexer::NumericKind::UnsignedDecimal => LiteralExpr::NumericDecimal {
                    span: *span,
                    raw_repr: repr.to_owned(),
                    signed: false,
                },
                rstrong_lib::lexer::NumericKind::SignedDecimal => LiteralExpr::NumericDecimal {
                    span: *span,
                    raw_repr: repr.to_owned(),
                    signed: true,
                },
            }),
        ))]),
        LexemeKind::StringLiteral(repr) => Ok(vec![Expr::Tele(TeleExpr::Atom(
            *span,
            TeleAtomExpr::TeleLiteral(LiteralExpr::String(*span, repr.to_owned())),
        ))]),
        LexemeKind::Ident(repr) => Ok(vec![Expr::Tele(TeleExpr::Atom(
            *span,
            TeleAtomExpr::Ident(IdentLikeExpr(*span, repr.to_owned())),
        ))]),
        // should only be tag tags, not keynames
        LexemeKind::IdentTag(repr) => Ok(vec![Expr::Tele(TeleExpr::Atom(
            *span,
            TeleAtomExpr::Tag(IdentLikeExpr(*span, repr.to_owned())),
        ))]),
        LexemeKind::IdentPulldown(repr) => Ok(vec![Expr::Tele(TeleExpr::Atom(
            *span,
            TeleAtomExpr::Pulldown(IdentLikeExpr(*span, repr.to_owned())),
        ))]),
        LexemeKind::IdentTyAbs(repr) => Ok(vec![Expr::Tele(TeleExpr::Atom(
            *span,
            TeleAtomExpr::TyAbs(IdentLikeExpr(*span, repr.to_owned())),
        ))]),
        LexemeKind::RangeSplatSpreadDelim => Ok(vec![Expr::Tele(TeleExpr::Atom(
            *span,
            crate::TeleAtomExpr::Splat,
        ))]),
        LexemeKind::Unit => Ok(vec![Expr::Tele(TeleExpr::Atom(
            *span,
            crate::TeleAtomExpr::Unit,
        ))]),
        d => Err(anyhow!(
            "parse_tele_atom expected parsable lexemekind to parse but got {:?}",
            d
        )),
    }
}

fn is_lexeme_kind_a_tele_atom(lk: &LexemeKind) -> bool {
    matches!(
        lk,
        LexemeKind::CharLiteral(_)
            | LexemeKind::BooleanLiteral(_)
            | LexemeKind::NumericLiteral(_, _)
            | LexemeKind::StringLiteral(_)
            | LexemeKind::Ident(_)
            | LexemeKind::IdentTag(_)
            | LexemeKind::IdentPulldown(_)
            | LexemeKind::IdentTyAbs(_)
            | LexemeKind::RangeSplatSpreadDelim
            | LexemeKind::Unit
    )
}

fn parse_tele_tuple_or_set(
    pi: &mut PeekableLexemes<'_>,
    start_span: CorpusSpan,
) -> Result<Vec<Expr>> {
    // guard peek
    match pi
        .peek_or_die()
        .context("parse_tele_tuple_or_set(): lead delim peek_or_die fail")?
    {
        Lexeme {
            content: LexemeKind::TupleDelimOpen,
            ..
        } => {}
        d => {
            return Err(anyhow!(
                "parse_tele_tuple_or_set(): expected tuple delim open at start; got {:?}",
                d
            ));
        }
    }
    // advance past opening delim
    let _ = pi.next();

    #[derive(Copy, Clone, Debug)]
    enum TeleTupleDelimKind {
        Unknown,
        Tuple,
        Set,
    }

    let mut delim_kind = TeleTupleDelimKind::Unknown;
    let mut output_fast = Vec::new();
    let mut child_fastrefs = Vec::new();

    let last_delim = loop {
        match pi
            .peek_or_die()
            .context("parse_tele_tuple_or_set: in entry processing loop")?
        {
            Lexeme {
                content: LexemeKind::TeleUnionDelim,
                ..
            } => match delim_kind {
                TeleTupleDelimKind::Unknown => delim_kind = TeleTupleDelimKind::Set,
                TeleTupleDelimKind::Set => {}
                TeleTupleDelimKind::Tuple => {
                    return Err(anyhow!(
                        "parse_tele_tuple_or_set: had prior delim of tuple then got set delim; malformed"
                    ));
                }
            },
            Lexeme {
                content: LexemeKind::DataCellDelim,
                ..
            } => match delim_kind {
                TeleTupleDelimKind::Unknown => delim_kind = TeleTupleDelimKind::Tuple,
                TeleTupleDelimKind::Tuple => {}
                TeleTupleDelimKind::Set => {
                    return Err(anyhow!(
                        "parse_tele_tuple_or_set: had prior delim of set then got tuple delim; malformed"
                    ));
                }
            },
            Lexeme {
                content: LexemeKind::TupleDelimClose,
                ..
            } => {
                // yuck
                break (*(pi.next().ok_or(anyhow!(
                    "got closing delim for tuple, expected to take it out of stack, but got None"
                ))?))
                .clone();
            }
            _ => {
                // everything else we call parse_tele and get expect to get out
                // some scalar..
                let parsed_entry = parse_tele(pi, false)?;
                output_fast = crate::pr_impl::integrate_expr_vecs(output_fast, parsed_entry)?;
                child_fastrefs.push(FastRef(output_fast.len() - 1));

                // and after we continue to skip the post-match code that eats the delims
                // for above arms
                continue;
            }
        }
        // if we are here then we know we got a delim, so lets eat past it
        pi.eat_or_die()?;
    };

    // got close of tuple span; already advanced by closing delim via pi.next() in break statement
    // of loop
    let final_span = extract_tele_tuple_set_span(start_span, last_delim)?;
    match delim_kind {
        // a single cell? assume struct tele
        TeleTupleDelimKind::Unknown | TeleTupleDelimKind::Tuple => {
            let tele_struct = Expr::Tele(TeleExpr::Tuple(final_span, child_fastrefs));
            output_fast.push(tele_struct);
            Ok(output_fast)
        }
        TeleTupleDelimKind::Set => {
            let tele_union = Expr::Tele(TeleExpr::Set(final_span, child_fastrefs));
            output_fast.push(tele_union);
            Ok(output_fast)
        }
    }
}

#[allow(unused_assignments)]
fn parse_tele_struct_or_union(
    pi: &mut PeekableLexemes<'_>,
    start_span: CorpusSpan,
) -> Result<Vec<Expr>> {
    // guard peek
    match pi.peek_or_die().context("parse_tele(): peek_or_die fail")? {
        Lexeme {
            content: LexemeKind::StructDelimOpen,
            ..
        } => {}
        d => {
            return Err(anyhow!(
                "parse_tele_struct(): expected struct delim open at start; got {:?}",
                d
            ));
        }
    }
    // advance past opening delim
    let _ = pi.next();

    #[derive(Debug, Clone, Copy)]
    enum TeleCellDelimKind {
        Unknown,
        Struct,
        Union,
    }

    // move to determine if this is a struct or union
    let mut delim_kind = TeleCellDelimKind::Unknown;
    let mut output_fast = Vec::new();
    let mut child_fastrefs = Vec::new();
    let mut got_closing_delim = false;
    let last_delim = loop {
        let (parsed_cell, peeked_delim) = parse_tele_cell(pi)?;
        match peeked_delim.content {
            LexemeKind::StructDelimClose => {
                got_closing_delim = true;
            }
            LexemeKind::DataCellDelim => match delim_kind {
                TeleCellDelimKind::Unknown => delim_kind = TeleCellDelimKind::Struct,
                d => {
                    if let TeleCellDelimKind::Struct = d {
                        // got another struct delim,
                        // as expected
                    } else {
                        // got something different after changing from initial Unknown state
                        // fail out
                        return Err(anyhow!(
                            "delim_kind was set to {:?}, but received a {:?} delim ; shouldn't happen - data cell delims must remain consistent within a single Tele container (struct, union, tuple)",
                            delim_kind,
                            peeked_delim
                        ));
                    }
                }
            },
            LexemeKind::TeleUnionDelim => match delim_kind {
                TeleCellDelimKind::Unknown => delim_kind = TeleCellDelimKind::Union,
                d => {
                    if let TeleCellDelimKind::Union = d {
                        // got another union delim,
                        // as expected
                    } else {
                        // got something different after changing from initial Unknown state
                        // fail out
                        return Err(anyhow!(
                            "delim_kind was set to {:?}, but received a {:?} delim ; shouldn't happen - data cell delims must remain consistent within a single Tele container (struct, union, tuple)",
                            delim_kind,
                            peeked_delim
                        ));
                    }
                }
            },
            lk @ LexemeKind::TupleDelimClose => {
                return Err(anyhow!(
                    "parse_tele_struct_or_union got invalid delim {:?}",
                    lk
                ));
            }
            _ => {} // we will add what we have and move onto next iter
        }
        output_fast = crate::pr_impl::integrate_expr_vecs(output_fast, parsed_cell)?;
        child_fastrefs.push(FastRef(output_fast.len() - 1));
        if got_closing_delim {
            break peeked_delim;
        }
    };
    let final_span = extract_tele_sturct_union_span(start_span, last_delim)?;
    match delim_kind {
        // a single cell? assume struct tele
        TeleCellDelimKind::Unknown | TeleCellDelimKind::Struct => {
            let tele_struct = Expr::Tele(TeleExpr::Struct(final_span, child_fastrefs));
            output_fast.push(tele_struct);
            Ok(output_fast)
        }
        TeleCellDelimKind::Union => {
            let tele_union = Expr::Tele(TeleExpr::Union(final_span, child_fastrefs));
            output_fast.push(tele_union);
            Ok(output_fast)
        }
    }
}

/// working on the tip of the lexeme stream, it chews on it until it has a complete
/// cell, and returns what the peeked delimeter is coming up
fn parse_tele_cell(pi: &mut PeekableLexemes<'_>) -> Result<(Vec<Expr>, Lexeme)> {
    let mut cell_state = CellParseProgress::Begin;
    let start_span = pi.peek_or_die()?.span;
    let (output_fast, found_delim) = loop {
        cell_state = match cell_state {
            CellParseProgress::Begin => ptc_begin(pi)?,
            CellParseProgress::ScalarCell(tele_scalar_expr) => {
                ptc_scalar_cell(pi, tele_scalar_expr)?
            }
            CellParseProgress::JustTagAnnotations(ident_like_exprs) => {
                ptc_just_tag_annotations(pi, ident_like_exprs)?
            }
            CellParseProgress::IncompletePairCell {
                tag_annotations,
                key_name,
            } => ptc_incomplete_pair_cell(pi, tag_annotations, key_name, &start_span)?,
            CellParseProgress::DoneHaveCell(exprs, lexeme_kind) => break (exprs, lexeme_kind),
            CellParseProgress::DoneNoCell(lexeme_kind) => break (Vec::new(), lexeme_kind),
        }
    };
    Ok((output_fast, found_delim))
}

fn ptc_incomplete_pair_cell(
    pi: &mut PeekableLexemes<'_>,
    tags: Option<Vec<IdentLikeExpr>>,
    key_name: TeleAtomExpr,
    start_span: &CorpusSpan,
) -> Result<CellParseProgress> {
    // up next should be the value/parsed_tele of the cell
    match pi.peek_or_die()? {
        Lexeme {
            content: LexemeKind::DataCellDelim,
            ..
        }
        | Lexeme {
            content: LexemeKind::TeleUnionDelim,
            ..
        } => match &key_name {
            tae @ TeleAtomExpr::Ident(IdentLikeExpr(ident_span, _)) => {
                if tags.is_none() {
                    Ok(CellParseProgress::ScalarCell(TeleExpr::Atom(
                        *ident_span,
                        tae.clone(),
                    )))
                } else {
                    Err(anyhow!(
                        "ptc_incomplete_pair_cell() encountered cell-end delims; shouldn't happen with incomplete pair"
                    ))
                }
            }
            _ => Err(anyhow!(
                "ptc_incomplete_pair_cell() encountered cell-end delims; shouldn't happen with incomplete pair"
            )),
        },
        Lexeme {
            content: LexemeKind::StructDelimClose,
            ..
        } => match &key_name {
            tae @ TeleAtomExpr::Ident(IdentLikeExpr(ident_span, _)) => {
                if tags.is_none() {
                    Ok(CellParseProgress::ScalarCell(TeleExpr::Atom(
                        *ident_span,
                        tae.clone(),
                    )))
                } else {
                    Err(anyhow!(
                        "ptc_incomplete_pair_cell() encountered enclosing tele group close delims; shouldn't happen with incomplete pair"
                    ))
                }
            }
            _ => Err(anyhow!(
                "ptc_incomplete_pair_cell() encountered enclosing tele group close delims; shouldn't happen with incomplete pair"
            )),
        },
        _ => {
            // something to parse and turn this into a full pair cell
            let parsed_tele = parse_tele(pi, false)?;
            match (*pi.peek_or_die()?).clone() {
                l @ Lexeme {
                    content: LexemeKind::DataCellDelim,
                    ..
                }
                | l @ Lexeme {
                    content: LexemeKind::TeleUnionDelim,
                    ..
                }
                | l @ Lexeme {
                    content: LexemeKind::StructDelimClose,
                    ..
                } => {
                    let end_span = parsed_tele
                        .last()
                        .as_ref()
                        .ok_or(anyhow!(
                            "pulling last off of parsed_tele, expected Some, got none"
                        ))?
                        .get_span();
                    let pair_span = CorpusSpan {
                        code_unit: start_span.code_unit,
                        extent: (start_span.extent.0, end_span.extent.1),
                    };
                    let pair_child_ref = FastRef(parsed_tele.len() - 1);
                    let pair_expr = Expr::TeleCell(TeleCellExpr {
                        span: pair_span,
                        tags,
                        k: key_name,
                        v: pair_child_ref,
                    });
                    let merged_fast = integrate_expr_vecs(parsed_tele, vec![pair_expr])?;
                    pi.eat_or_die()?;
                    Ok(CellParseProgress::DoneHaveCell(merged_fast, l.clone()))
                }
                d => Err(anyhow!(
                    "ptc_incomplete_pair_cell() after parsing cell got incompatiable next lexeme of {:?}, curr parsed_tele: {:?}, content of pair: tags {:?} keyname {:?}",
                    tags,
                    key_name,
                    d,
                    parsed_tele,
                )),
            }
        }
    }
}

fn ptc_just_tag_annotations(
    pi: &mut PeekableLexemes<'_>,
    mut cell_state: Vec<IdentLikeExpr>,
) -> Result<CellParseProgress> {
    match pi
        .next()
        .ok_or(anyhow!(
            "ptc_just_tag_annotations: initial next() call expected Some lexeme but got None"
        ))?
        .clone()
    {
        Lexeme {
            content: LexemeKind::StructDelimClose,
            ..
        }
        | Lexeme {
            content: LexemeKind::DataCellDelim,
            ..
        }
        | Lexeme {
            content: LexemeKind::TeleUnionDelim,
            ..
        } => Err(anyhow!(
            "ptc_just_tag_annotations(): got cell-close delim but have only tag content;
                not enough to build a complete tele cell"
        )),
        Lexeme {
            content: LexemeKind::IdentTag(peeked_label),
            span: peeked_span,
        } => {
            cell_state.push(IdentLikeExpr(peeked_span, peeked_label));
            Ok(CellParseProgress::JustTagAnnotations(cell_state))
        }
        Lexeme {
            content: LexemeKind::IdentTyAbs(peeked_label),
            span: peeked_span,
        } => Ok(CellParseProgress::IncompletePairCell {
            tag_annotations: Some(cell_state),
            key_name: TeleAtomExpr::TyAbs(IdentLikeExpr(peeked_span, peeked_label)),
        }),
        Lexeme {
            content: LexemeKind::IdentPulldown(peeked_label),
            span: peeked_span,
        } => Ok(CellParseProgress::IncompletePairCell {
            tag_annotations: Some(cell_state),
            key_name: TeleAtomExpr::Pulldown(IdentLikeExpr(peeked_span, peeked_label)),
        }),
        Lexeme {
            content: LexemeKind::Ident(peeked_label),
            span: peeked_span,
        }
        | Lexeme {
            content: LexemeKind::IdentFieldKey(peeked_label),
            span: peeked_span,
        } => Ok(CellParseProgress::IncompletePairCell {
            tag_annotations: Some(cell_state),
            key_name: TeleAtomExpr::Ident(IdentLikeExpr(peeked_span, peeked_label)),
        }),
        d => Err(anyhow!(
            "ptc_just_tag_annotations: expected a next lexeme to build a paired cell, but instead got {:?}",
            d
        )),
    }
}

fn ptc_scalar_cell(
    pi: &mut PeekableLexemes<'_>,
    cell_state: TeleExpr,
) -> Result<CellParseProgress> {
    match (*pi.peek_or_die()?).clone() {
        // the end of the enclosing Tele-collection or cell
        // indicates a true scalar in this entry and not a pair
        l @ Lexeme {
            content: LexemeKind::StructDelimClose,
            ..
        }
        | l @ Lexeme {
            content: LexemeKind::DataCellDelim,
            ..
        }
        | l @ Lexeme {
            content: LexemeKind::TeleUnionDelim,
            ..
        } => {
            let expr = Expr::Tele(cell_state);
            pi.eat_or_die()?;
            Ok(CellParseProgress::DoneHaveCell(vec![expr], l.clone()))
        }
        // we got some other next lexeme that indicates that this is
        // more than a scalar; let's look at the existing scalar and
        // see what to do there
        d => match cell_state {
            TeleExpr::Atom(lhand_span, lhand_atom) => {
                // we have to look at what's already in the lefthand atom
                match lhand_atom {
                    crate::TeleAtomExpr::Unit => Err(anyhow!(
                        "ptc_scalar_cell: no valid pair that starts with unit"
                    )),
                    lhand_atom_expr @ crate::TeleAtomExpr::Pulldown(_)
                    | lhand_atom_expr @ crate::TeleAtomExpr::FieldKey(_)
                    | lhand_atom_expr @ crate::TeleAtomExpr::Ident(_)
                    | lhand_atom_expr @ crate::TeleAtomExpr::TyAbs(_) => {
                        let rhand_cell_expr = parse_tele(pi, false)?;
                        ptc_atom_lhand(pi, lhand_span, None, lhand_atom_expr, rhand_cell_expr)
                    }
                    crate::TeleAtomExpr::Splat => Err(anyhow!(
                        "ptc_scalar_cell: expect end of tele cell after splat, but got {:?}",
                        d
                    )),
                    crate::TeleAtomExpr::Tag(curr_scalar_content) => {
                        // examine next lexeme (d);
                        match d {
                            Lexeme {
                                content: LexemeKind::IdentTag(peeked_label),
                                span: peeked_span,
                            } => {
                                // its another TagStyle::Tag,
                                // we return Just Tags
                                Ok(CellParseProgress::JustTagAnnotations(vec![
                                    curr_scalar_content,
                                    IdentLikeExpr(peeked_span, peeked_label),
                                ]))
                            }
                            Lexeme {
                                content: LexemeKind::IdentFieldKey(peeked_label),
                                span: peeked_span,
                            } => {
                                // it's the keyname; so this is a pair with a leading
                                // tag
                                Ok(CellParseProgress::IncompletePairCell {
                                    tag_annotations: Some(vec![curr_scalar_content]),
                                    key_name: TeleAtomExpr::Ident(IdentLikeExpr(
                                        peeked_span,
                                        peeked_label,
                                    )),
                                })
                            }
                            d => Err(anyhow!(
                                "ptc_scalar_cell: current scalar is a Tag,
                                so expected next Lexeme to be something that could build a Pair, but
                                couldn't; got {:?}",
                                d
                            )),
                        }
                    }
                    crate::TeleAtomExpr::TeleLiteral(literal_expr) => Err(anyhow!(
                        "ptc_scalar_cell: have literal of {:?} in lhand position, expected end of cell/structure, but got {:?}",
                        literal_expr,
                        d
                    )),
                }
            }
            TeleExpr::Tuple(..)
            | TeleExpr::Set(..)
            | TeleExpr::Struct(..)
            | TeleExpr::Union(..) => Err(anyhow!(
                "ptc_scalar_cell: expect end of tele cell after tuple-collection, but got {:?}",
                d
            )),
        },
    }
}

fn ptc_atom_lhand(
    pi: &mut PeekableLexemes<'_>,
    lhand_span: CorpusSpan,
    tags: Option<Vec<IdentLikeExpr>>,
    lhand_atom_expr: crate::TeleAtomExpr,
    rhand_cell_expr: Vec<Expr>,
) -> std::result::Result<CellParseProgress, anyhow::Error> {
    // we have the un-keynamed key for a cell (maybe a binding + type)
    // we will parse the next Expr and slot it in
    let cell_span = CorpusSpan {
        code_unit: lhand_span.code_unit,
        extent: (
            lhand_span.extent.0,
            rhand_cell_expr
                .last()
                .ok_or(anyhow!(
                    "ptc_atom_lhand: lhand Ident
                                cell parse: expected Some result in parsed rhand expr, got None"
                ))?
                .get_span()
                .extent
                .1,
        ),
    };
    let cell_expr = Expr::TeleCell(TeleCellExpr {
        span: cell_span,
        tags,
        k: lhand_atom_expr,
        v: FastRef(rhand_cell_expr.len() - 1),
    });
    let ret_expr = integrate_expr_vecs(rhand_cell_expr, vec![cell_expr])?;
    match pi
        .next()
        .ok_or(anyhow!(
            "ptc_atom_lhand: after assembling cell,
                                expected there to be next Lexeme, got none"
        ))?
        .clone()
    {
        l @ Lexeme {
            content: LexemeKind::StructDelimClose,
            ..
        }
        | l @ Lexeme {
            content: LexemeKind::DataCellDelim,
            ..
        }
        | l @ Lexeme {
            content: LexemeKind::TeleUnionDelim,
            ..
        } => {
            pi.eat_or_die()?;
            Ok(CellParseProgress::DoneHaveCell(ret_expr, l.clone()))
        }
        d => Err(anyhow!(
            "ptc_atom_lhand: expected delim/tele close delim, but got {:?}",
            d
        )),
    }
}

fn ptc_begin(pi: &mut PeekableLexemes<'_>) -> Result<CellParseProgress> {
    match (*pi.peek_or_die()?).clone() {
        // the end of the enclosing Tele-collection; no-cell
        // because of trailing delim
        l @ Lexeme {
            content: LexemeKind::StructDelimClose,
            ..
        } => {
            pi.eat_or_die()?;
            Ok(CellParseProgress::DoneNoCell(l.clone()))
        }

        // an empty cell .. actually an error?
        Lexeme {
            content: LexemeKind::TeleUnionDelim,
            ..
        }
        | Lexeme {
            content: LexemeKind::DataCellDelim,
            ..
        } => Err(anyhow!("ptc_begin: empty cell, not allowed")),
        // building a tag/ident scalar or starting a pair
        Lexeme {
            content: LexemeKind::IdentTag(tag_label),
            span,
        } => {
            pi.eat_or_die()?;
            // Just Tag Annotations so far
            Ok(CellParseProgress::JustTagAnnotations(vec![IdentLikeExpr(
                span,
                tag_label.to_owned(),
            )]))
        }
        Lexeme {
            content: LexemeKind::Ident(label),
            span,
        } => {
            pi.eat_or_die()?;
            // a pair!
            Ok(CellParseProgress::IncompletePairCell {
                tag_annotations: None,
                key_name: TeleAtomExpr::Ident(IdentLikeExpr(span, label.clone())),
            })
        }
        Lexeme {
            content: LexemeKind::IdentFieldKey(label),
            span,
        } => {
            pi.eat_or_die()?;
            // a pair!
            Ok(CellParseProgress::IncompletePairCell {
                tag_annotations: None,
                key_name: TeleAtomExpr::FieldKey(IdentLikeExpr(span, label.clone())),
            })
        }
        // a cell containing presumably some kind of scalar
        _ => {
            // smth we gotta parse
            let parsed_tele = parse_tele(pi, false)?;
            let peeked_lexeme = pi.peek_or_die()?;
            match parsed_tele.last().as_ref().ok_or(anyhow!("parse_tele_cell_begin hit parsed-sub tele, expected to pull expr off output, but nothing's there"))? {
                Expr::Tele(tele_scalar_expr) => match tele_scalar_expr {
                  d @ TeleExpr::Atom(_, _) => Ok(CellParseProgress::ScalarCell(d.clone())),
                    TeleExpr::Tuple(_, _)
                    | TeleExpr::Set(_, _)
                    | TeleExpr::Struct(_, _)
                    | TeleExpr::Union(_, _) => Ok(CellParseProgress::DoneHaveCell(parsed_tele, (*peeked_lexeme).clone())),
                },
                d => Err(anyhow!("parse_tele_cell_begin expected parsed-sub-expr to be some scalar tele, but was {:?}", d)),
            }
        }
    }
}

fn extract_tele_tuple_set_span(
    start_span: CorpusSpan,
    last_delim: Lexeme,
) -> Result<CorpusSpan, anyhow::Error> {
    let tuple_span = match last_delim {
        Lexeme {
            content: LexemeKind::TupleDelimClose,
            span,
        } => CorpusSpan {
            code_unit: start_span.code_unit,
            extent: (start_span.extent.0, span.extent.1),
        },
        d => {
            return Err(anyhow!(
                "expected a tuple delim close to end tele, but got {:?}",
                d
            ));
        }
    };
    Ok(tuple_span)
}

fn extract_tele_sturct_union_span(
    start_span: CorpusSpan,
    last_delim: Lexeme,
) -> Result<CorpusSpan, anyhow::Error> {
    let struct_span = match last_delim {
        Lexeme {
            content: LexemeKind::StructDelimClose,
            span,
        } => CorpusSpan {
            code_unit: start_span.code_unit,
            extent: (start_span.extent.0, span.extent.1),
        },
        d => {
            return Err(anyhow!(
                "expected a struct delim close to end tele, but got {:?}",
                d
            ));
        }
    };
    Ok(struct_span)
}
