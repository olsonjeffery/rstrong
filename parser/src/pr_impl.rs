use std::iter::Peekable;

use rstrong_lib::{
    corpus_span::CorpusSpan,
    lexer::{KeywordKind, Lexeme, LexemeKind, NumericKind},
};

use crate::{
    BindingExpr, EffDeclExpr, Expr, FastRef, FnDeclExpr, IdentLikeExpr, InvokeExpr, LiteralExpr,
    MatchExpr, OuterInnerAccessExpr, StatementExpr, TeleCellExpr, TeleExpr, tele::parse_tele,
};

use anyhow::{Context, Result, anyhow};

pub struct PeekableLexemes<'a>(&'a mut Peekable<std::slice::IterMut<'a, Lexeme>>);

impl PeekableLexemes<'_> {
    pub fn peek(&mut self) -> Option<&&mut Lexeme> {
        self.0.peek()
    }

    pub fn peek_or_die(&mut self) -> Result<&&mut Lexeme> {
        match self.0.peek() {
            Some(l) => Ok(l),
            None => Err(anyhow!(
                "PeekableLexemes::peek_or_die(): expected Some got None in next"
            )),
        }
    }

    pub fn eat_or_die(&mut self) -> Result<()> {
        match self.0.next() {
            Some(_) => Ok(()),
            None => Err(anyhow!(
                "eat_or_die(): expected Some value to eat, got None"
            )),
        }
    }

    pub fn next(&mut self) -> Option<&mut Lexeme> {
        self.0.next()
    }

    #[allow(dead_code)]
    pub fn peek_llk(&self, _distinace: usize) -> Result<Lexeme> {
        todo!("peek llk not impl")
    }
}

/// `do_parse` consumes a `Vec<Lexeme>` as the `input` params, and then chews through
/// it utl encountering a `LexemeKind::Eof` (which should also be the last element),
/// returning well-formed expressions parsed along-the-way as a `Vec<Expr>`.
///
/// Will return an error if it encounters malformed Lexemes (that is: a `Lexeme`
/// in the corpus that is not expected to occur where it does; its presence
/// indicates a malformed corpus that passed the lexer step)
///
/// Will return an error if it encounters a `LexemeKind::Eof` that is not also
/// the last element of the `input`` vec.
pub fn do_parse(mut input: Vec<Lexeme>) -> Result<Vec<Expr>> {
    let mut pi = input.iter_mut().peekable();
    let mut pi = PeekableLexemes(&mut pi);

    parse_expr(&mut pi)
}

// all of the parse_* functions below take Peekable<Lexeme> iter

/// top-level parse, takes in a peekable iterator of Lexemes
fn parse_expr(pi: &mut PeekableLexemes) -> Result<Vec<Expr>> {
    let next = pi.peek();
    let next = match next {
        Some(n) => (**n).clone(),
        None => return Ok(Vec::new()),
    };

    let parsed_expr = match &next.content {
        rstrong_lib::lexer::LexemeKind::Unit => {
            Ok(vec![Expr::Literal(LiteralExpr::Unit(next.span))])
        }
        // expressable literals
        rstrong_lib::lexer::LexemeKind::BooleanLiteral(_) => parse_boolean(pi),
        rstrong_lib::lexer::LexemeKind::StringLiteral(_) => parse_string(pi),
        rstrong_lib::lexer::LexemeKind::CharLiteral(_) => parse_char(pi),
        rstrong_lib::lexer::LexemeKind::NumericLiteral(_, _) => parse_numeric(pi),
        // other atom exprs
        rstrong_lib::lexer::LexemeKind::Ident(_) => parse_ident(pi),
        rstrong_lib::lexer::LexemeKind::IdentTag(_) => parse_tag(pi),
        rstrong_lib::lexer::LexemeKind::IdentPulldown(_) => parse_pulldown(pi),
        rstrong_lib::lexer::LexemeKind::IdentTyAbs(_) => parse_tyabs(pi),
        rstrong_lib::lexer::LexemeKind::IdentFieldKey(_) => parse_field_key(pi),
        // composite exprs consisting of sub-exprs only; product tuple, block etc
        rstrong_lib::lexer::LexemeKind::BlockDelimOpen => parse_block(pi, None),
        rstrong_lib::lexer::LexemeKind::TupleDelimOpen => parse_tuple_expr(pi),
        // Keyword handling & teles; gateway to the savage frontier
        rstrong_lib::lexer::LexemeKind::Keyword(_) => parse_kw_expr(pi),
        rstrong_lib::lexer::LexemeKind::TelePrefix => parse_tele(pi, true),
        // eof/statement delim
        rstrong_lib::lexer::LexemeKind::StatementDelim => Ok(Vec::new()),
        rstrong_lib::lexer::LexemeKind::Eof => Ok(Vec::new()),
        // lexemes that should not be encountered in parse_expr as part of a
        // well-formed corpus
        rstrong_lib::lexer::LexemeKind::RangeSplatSpreadDelim => Err(anyhow!(
            "malformed lexeme corpus: range/split/spread in parse_expr"
        )),
        rstrong_lib::lexer::LexemeKind::TupleDelimClose => Err(anyhow!(
            "malformed lexeme corpus: encountered TupleDelimClose in parse_expr"
        )),
        rstrong_lib::lexer::LexemeKind::StructDelimClose => Err(anyhow!(
            "malformed lexeme corpus: encountered StructDelimClose in parse_expr"
        )),
        rstrong_lib::lexer::LexemeKind::BlockDelimClose => Err(anyhow!(
            "malformed lexeme corpus: encountered BlockDelimClose in parse_expr at {:?}",
            next.span
        )),
        rstrong_lib::lexer::LexemeKind::TeleUnionDelim => Err(anyhow!(
            "malformed lexeme corpus: encountered TeleUnionDelim unexpectedly"
        )),
        rstrong_lib::lexer::LexemeKind::UnionVariantSeparator => Err(anyhow!(
            "malformed lexeme corpus: encountered EnumVariantSeparator in parse_expr"
        )),
        rstrong_lib::lexer::LexemeKind::ValuePropertySeparator => Err(anyhow!(
            "malformed lexeme corpus: encountered ValuePropertySeparator in parse_expr"
        )),
        rstrong_lib::lexer::LexemeKind::DataCellDelim => Err(anyhow!(
            "malformed lexeme corpus: encountered DataCellDelim in parse_expr"
        )),
        rstrong_lib::lexer::LexemeKind::AssignmentOp => Err(anyhow!(
            "malformed lexeme corpus: encountered AssignmentOp in parse_expr"
        )),
        rstrong_lib::lexer::LexemeKind::ResultUnwrapOp => Err(anyhow!(
            "malformed lexeme corpus: encountered ResultUnwrapOp in parse_expr"
        )),
        rstrong_lib::lexer::LexemeKind::StructDelimOpen => Err(anyhow!(
            "struct open delim should only appear as part of data construction"
        )),
        rstrong_lib::lexer::LexemeKind::Invalid(m) => {
            Err(anyhow!("passed Lexeme chain with Invalid entry: {}", m))
        }
    };

    let mut do_again: bool = true;
    let mut out_expr = parsed_expr;
    while do_again {
        // this is annoying, but needed because
        // parsed_expr is consumed above
        let da_parsed_expr = out_expr?.clone();
        out_expr = match pi.peek() {
            Some(Lexeme {
                content: LexemeKind::ValuePropertySeparator,
                ..
            }) => {
                // value prop separator
                do_again = true;
                parse_vps(pi, da_parsed_expr)
            }

            Some(Lexeme {
                content: LexemeKind::Unit, // empty parens invoke
                ..
            })
            | Some(Lexeme {
                content: LexemeKind::TupleDelimOpen,
                ..
            }) => {
                // fn invocation
                do_again = true;
                parse_fn_invoke(pi, da_parsed_expr)
            }

            Some(_) | None => {
                do_again = false;
                Ok(da_parsed_expr)
            }
        };
    }
    out_expr
}

fn parse_kw_expr(pi: &mut PeekableLexemes<'_>) -> Result<Vec<Expr>> {
    // guard peek
    match pi
        .peek_or_die()
        .context("parse_kw_expr(): opening peek_or_die got None")?
    {
        Lexeme {
            content: LexemeKind::Keyword(_),
            ..
        } => {}
        d => {
            return Err(anyhow!(
                "parse_kw_expr(): expected kw expr to start, got {:?}",
                d
            ));
        }
    }
    // advance through opening kw
    let kw_item = pi
        .next()
        .ok_or(anyhow!("parse_kw_expr: failed to advanced past opening kw"))?
        .clone();
    let (start_span, kw) = if let Lexeme {
        content: LexemeKind::Keyword(kw),
        span: start_span,
    } = kw_item
    {
        (start_span, kw)
    } else {
        return Err(anyhow!(
            "parse_kw_expr(): opening lexeme wasn't kw, but {:?}",
            kw_item
        ));
    };

    match kw {
        KeywordKind::Fn => Ok(parse_fn_decl(pi, &start_span)?),
        KeywordKind::Data => Ok(parse_data_decl(pi, &start_span)?),
        KeywordKind::Let => Ok(parse_let_decl(pi, &start_span)?),
        KeywordKind::Letrec => Ok(parse_letrec_decl(pi, &start_span)?),
        KeywordKind::Match => Ok(parse_match(pi, &start_span)?),
        KeywordKind::Eff => Ok(parse_eff(pi, &start_span)?),
    }
}

#[allow(clippy::clone_on_copy)]
fn parse_eff(pi: &mut PeekableLexemes<'_>, eff_start_span: &CorpusSpan) -> Result<Vec<Expr>> {
    let mut all_exprs: Vec<Expr> = Vec::new();
    let mut cell_indices: Vec<FastRef> = Vec::new();

    // advance past opening of eff structure
    match pi.peek_or_die()? {
        Lexeme {
            content: LexemeKind::TelePrefix,
            ..
        } => {
            pi.eat_or_die()?;
            match pi.peek_or_die()? {
                Lexeme {
                    content: LexemeKind::StructDelimOpen,
                    ..
                } => pi.eat_or_die()?,
                d => {
                    return Err(anyhow!(
                        "expected teleprefix and then struct delim open, but got {:?}",
                        d
                    ));
                }
            }
        }
        d => {
            return Err(anyhow!(
                "start of parse_eff, expected struct-delim-opener, got {:?}",
                d
            ));
        }
    }
    let end_span = loop {
        let (op_name, op_span) = match pi.peek_or_die()? {
            Lexeme {
                content: LexemeKind::IdentFieldKey(_),
                ..
            } => {
                // advance through opening delim, on to arm parsing
                match pi
                    .next()
                    .ok_or(anyhow!("Expected to pull a lexeme off, didn't"))?
                {
                    Lexeme {
                        content: LexemeKind::IdentFieldKey(v),
                        span,
                    } => (v.clone(), span.clone()),
                    d => return Err(anyhow!("parse_eff expected IdentTag, got {:?} instead", d)),
                }
            }
            d => {
                return Err(anyhow!(
                    "parse_eff expected block delim open after body, but got {:?}",
                    d
                ));
            }
        };
        let fn_sig = parse_tele(pi, false)?;
        let fn_sig_end_span = fn_sig
            .last()
            .ok_or(anyhow!("expected a last elem, got None"))?
            .get_span();
        all_exprs = integrate_expr_vecs(all_exprs, fn_sig.clone())?;
        let fn_sig_idx = FastRef(all_exprs.len() - 1);
        let new_cell = TeleCellExpr {
            span: CorpusSpan {
                code_unit: op_span.code_unit,
                extent: (op_span.extent.0, fn_sig_end_span.extent.1),
            },
            tags: None,
            k: crate::TeleAtomExpr::FieldKey(IdentLikeExpr(op_span.clone(), op_name)),
            v: fn_sig_idx,
        };
        all_exprs = integrate_expr_vecs(all_exprs, vec![Expr::TeleCell(new_cell)])?;
        cell_indices.push(FastRef(all_exprs.len() - 1));

        match pi.peek_or_die()? {
            Lexeme {
                content: LexemeKind::DataCellDelim,
                ..
            } => {
                pi.eat_or_die()?;
                if let Lexeme {
                    content: LexemeKind::StructDelimClose,
                    ..
                } = pi.peek_or_die()?
                {
                    break pi
                        .next()
                        .ok_or(anyhow!("expected struct delim close, got None"))?;
                }
            }
            Lexeme {
                content: LexemeKind::StructDelimClose,
                ..
            } => {
                break pi
                    .next()
                    .ok_or(anyhow!("expected struct delim close 2, but got None"))?;
            }
            d => {
                return Err(anyhow!(
                    "expected struct delim close or data cell delim, but got {:?}",
                    d
                ));
            }
        };
    };
    // advance past closing struct delim
    let eff_decl = EffDeclExpr {
        span: CorpusSpan {
            code_unit: eff_start_span.code_unit,
            extent: (eff_start_span.extent.0, end_span.span.extent.1),
        },
        operations: cell_indices,
    };
    all_exprs = integrate_expr_vecs(all_exprs, vec![Expr::EffDecl(eff_decl)])?;
    Ok(all_exprs)
}

fn parse_match(pi: &mut PeekableLexemes<'_>, start_span: &CorpusSpan) -> Result<Vec<Expr>> {
    let mut output = parse_expr(pi)?;
    let body_ref = FastRef(output.len() - 1);

    match pi.peek_or_die()? {
        Lexeme {
            content: LexemeKind::BlockDelimOpen,
            ..
        } => {
            // advance through opening delim, on to arm parsing
            pi.eat_or_die()?;
        }
        d => {
            return Err(anyhow!(
                "parse_match expected block delim open after body, but got {:?}",
                d
            ));
        }
    }

    let mut arms_refs = Vec::new();
    let end_span = loop {
        if let Lexeme {
            content: LexemeKind::BlockDelimClose,
            span,
        } = pi.peek_or_die()?
        {
            let end_span = *span;
            pi.eat_or_die()?;
            break end_span;
        }
        let arm_start_span = pi.peek_or_die()?.span;
        let arm = parse_let_decl(pi, &arm_start_span)?;

        output = integrate_expr_vecs(output, arm)?;
        arms_refs.push(FastRef(output.len() - 1));
        // should be a semicolon after the let, except for the last one which may have
        // no semi and just the closing brace
        match pi.peek_or_die()? {
            Lexeme {
                content: LexemeKind::BlockDelimClose,
                span,
            } => {
                let end_span = *span;
                pi.eat_or_die()?;
                break end_span;
            }
            Lexeme {
                content: LexemeKind::StatementDelim,
                ..
            } => {
                pi.eat_or_die()?;
            }
            d => {
                return Err(anyhow!(
                    "parse_match: end of arm, expected statement delim or end of block, but got {:?}",
                    d
                ));
            }
        }
    };
    let match_expr = Expr::Match(MatchExpr {
        span: CorpusSpan {
            code_unit: start_span.code_unit,
            extent: (start_span.extent.0, end_span.extent.0),
        },
        body: body_ref,
        arms: arms_refs,
    });
    output.push(match_expr);
    Ok(output)
}

fn parse_letrec_decl(pi: &mut PeekableLexemes<'_>, start_span: &CorpusSpan) -> Result<Vec<Expr>> {
    // guard peek
    match pi
        .peek_or_die()
        .context("parse_tele_expr(): peek_or_die fail")?
    {
        Lexeme {
            content: LexemeKind::BlockDelimOpen,
            ..
        } => {}
        d => {
            return Err(anyhow!(
                "parse_letrec_expr(): expected block delim open, but got {:?}",
                d
            ));
        }
    }
    pi.eat_or_die()?;

    // process letrecbindings
    let mut output = Vec::new();
    let mut lrb_refs = Vec::new();
    loop {
        let st_start_span = match pi.peek_or_die()? {
            Lexeme {
                content: LexemeKind::BlockDelimClose,
                ..
            } => {
                break;
            }
            Lexeme {
                content: LexemeKind::Ident(_),
                ..
            } => {
                let binding = parse_ident(pi)?;
                output = integrate_expr_vecs(output, binding)?;
                *output
                    .last()
                    .ok_or(anyhow!("expected something in last of binding expr"))?
                    .get_span()
            }
            Lexeme {
                content: LexemeKind::TelePrefix,
                ..
            } => {
                let binding = parse_tele(pi, true)?;
                output = integrate_expr_vecs(output, binding)?;
                *output
                    .last()
                    .ok_or(anyhow!("expected something in last of binding expr"))?
                    .get_span()
            }
            d => {
                return Err(anyhow!(
                    "parse_letrec_expr expected value lexeme for binding start, but got {:?}",
                    d
                ));
            }
        };
        let binding_ref = FastRef(output.len() - 1);

        match pi
            .next()
            .ok_or(anyhow!("parse_letrec_binding expected next for asop"))?
        {
            Lexeme {
                content: LexemeKind::AssignmentOp,
                ..
            } => {}
            d => {
                return Err(anyhow!(
                    "parse_letrec_expr expected assignment op for letrec binding but got {:?}",
                    d
                ));
            }
        }

        // then an expr for the body
        let body_expr = parse_expr(pi)?;
        output = integrate_expr_vecs(output, body_expr)?;
        let body_ref = FastRef(output.len() - 1);

        match pi.peek_or_die()? {
            Lexeme {
                content: LexemeKind::StatementDelim,
                span: st_end_span,
            } => {
                let binding_expr = Expr::LetRecBinding(BindingExpr {
                    span: CorpusSpan {
                        code_unit: st_start_span.code_unit,
                        extent: (st_start_span.extent.0, st_end_span.extent.1),
                    },
                    binding: binding_ref,
                    body: body_ref,
                });
                output.push(binding_expr);
                let lrb_ref = FastRef(output.len() - 1);
                lrb_refs.push(lrb_ref);
                pi.eat_or_die()?;
            }
            Lexeme {
                content: LexemeKind::BlockDelimClose,
                ..
            } => {
                let st_end_span = output
                    .last()
                    .ok_or(anyhow!("expected something in last of binding expr"))?
                    .get_span();
                let binding_expr = Expr::LetRecBinding(BindingExpr {
                    span: CorpusSpan {
                        code_unit: st_start_span.code_unit,
                        extent: (st_start_span.extent.0, st_end_span.extent.1),
                    },
                    binding: binding_ref,
                    body: body_ref,
                });
                output.push(binding_expr);
            }
            d => {
                return Err(anyhow!(
                    "parse_letrec_expr bindings.. got invalid end of binding; expects statement delim or block close but got {:?}; current output: {:?}",
                    d,
                    output
                ));
            }
        }
    }
    // eat closing brace from letrecbindings
    pi.eat_or_die()?;

    // TODO next is meta
    // grab tail
    let tail_expr = parse_expr(pi)?;
    let end_span = *tail_expr
        .last()
        .ok_or(anyhow!("expected last item for tail expr"))?
        .get_span();
    output = integrate_expr_vecs(output, tail_expr)?;
    let tail_ref = FastRef(output.len() - 1);
    let letrec_expr = Expr::LetRecDecl(crate::LetRecDeclExpr {
        bindings: lrb_refs,
        meta: None,
        tail: tail_ref,
        span: CorpusSpan {
            code_unit: start_span.code_unit,
            extent: (start_span.extent.0, end_span.extent.1),
        },
    });
    output.push(letrec_expr);
    Ok(output)
}

fn parse_let_decl(pi: &mut PeekableLexemes<'_>, _start_span: &CorpusSpan) -> Result<Vec<Expr>> {
    // peek next lexeme.. should be either an
    // ident or a tele
    let binding_expr = match pi.peek_or_die()? {
        Lexeme {
            content: LexemeKind::Ident(_),
            ..
        } => parse_ident(pi)?,
        Lexeme {
            content: LexemeKind::TelePrefix,
            ..
        } => parse_tele(pi, true)?,
        _ => {
            return Err(anyhow!(
                "parse_let_decl: expect either ident or a teleology binding"
            ));
        }
    };

    match pi.next().ok_or(anyhow!(
        "parse_let_decl: expect assignment op after binding, got None"
    ))? {
        Lexeme {
            content: LexemeKind::AssignmentOp,
            ..
        } => {}
        d => {
            return Err(anyhow!(
                "parse_let_decl: expect assignment op after binding, got {:?}",
                d
            ));
        }
    }

    let body_expr = parse_expr(pi)?;

    let binding_ref = FastRef(binding_expr.len() - 1);

    let mut output = integrate_expr_vecs(binding_expr, body_expr)?;

    let body_ref = FastRef(output.len() - 1);

    let body_span = body_ref.ref_or_die(&output)?.get_span();

    let let_expr = Expr::LetDecl(BindingExpr {
        span: CorpusSpan {
            code_unit: _start_span.code_unit,
            extent: (_start_span.extent.0, body_span.extent.1),
        },
        binding: binding_ref,
        body: body_ref,
    });

    output.push(let_expr);

    Ok(output)
}

fn parse_data_decl(pi: &mut PeekableLexemes<'_>, start_span: &CorpusSpan) -> Result<Vec<Expr>> {
    let mut output = parse_tele(pi, true)?;
    let decl_ref = FastRef(output.len() - 1);
    let decl_tele = decl_ref.ref_or_die(&output)?;
    let decl_span = *decl_tele.get_span();
    let data_span = CorpusSpan {
        code_unit: start_span.code_unit,
        extent: (start_span.extent.0, decl_span.extent.1),
    };
    let data_decl_expr = match decl_tele {
        Expr::Tele(TeleExpr::Tuple(..)) => {
            Expr::DataDecl(crate::DataDeclExpr::Tuple(data_span, decl_ref))
        }
        Expr::Tele(TeleExpr::Struct(..)) => {
            Expr::DataDecl(crate::DataDeclExpr::Struct(data_span, decl_ref))
        }
        Expr::Tele(TeleExpr::Set(..)) => {
            Expr::DataDecl(crate::DataDeclExpr::Set(data_span, decl_ref))
        }
        Expr::Tele(TeleExpr::Union(..)) => {
            Expr::DataDecl(crate::DataDeclExpr::Union(data_span, decl_ref))
        }
        _ => {
            return Err(anyhow!(
                "Expected to parse a tele product/sum expr, but got {:?}",
                decl_tele
            ));
        }
    };
    output.push(data_decl_expr);
    Ok(output)
}

fn parse_fn_decl(pi: &mut PeekableLexemes<'_>, start_span: &CorpusSpan) -> Result<Vec<Expr>> {
    let params = parse_tele(pi, true)?;
    let body = match pi.peek_or_die()? {
        Lexeme {
            content: LexemeKind::IdentTag(_),
            ..
        } => parse_tag(pi)?,
        _ => parse_block(pi, None)?,
    };
    let params_ref = FastRef(params.len() - 1);
    let mut output = integrate_expr_vecs(params, body)?;
    let body_ref = FastRef(output.len() - 1);
    let body_span = body_ref.ref_or_die(&output)?.get_span();
    let fn_span = CorpusSpan {
        code_unit: start_span.code_unit,
        extent: (start_span.extent.0, body_span.extent.1),
    };
    let fn_expr = Expr::FnDecl(FnDeclExpr {
        span: fn_span,
        decl: params_ref,
        body: body_ref,
    });
    output.push(fn_expr);
    Ok(output)
}

fn parse_tuple_expr(pi: &mut PeekableLexemes<'_>) -> Result<Vec<Expr>> {
    // guard peek
    match pi
        .peek_or_die()
        .context("parse_tele_expr(): peek_or_die fail")?
    {
        Lexeme {
            content: LexemeKind::TupleDelimOpen,
            ..
        } => {}
        d => {
            return Err(anyhow!(
                "parse_tuple_expr(): expected tuple delim open at start; got {:?}",
                d
            ));
        }
    }
    // advance past opening tuple delim
    let start_span = pi
        .next()
        .ok_or(anyhow!(
            "parse_pulldown: expected consumed lexeme; isn't there; shouldn't happen"
        ))?
        .span;

    let mut inner_fast = parse_expr(pi)?;
    let inner_ref = FastRef(inner_fast.len() - 1);
    let end_span = match pi
        .peek_or_die()
        .context("parse_tuple_expr() expected closing delim, got None")?
    {
        Lexeme {
            content: LexemeKind::TupleDelimClose,
            span,
        } => *span,
        d => {
            return Err(anyhow!(
                "parse_tuple_expr: expected closing tuple delim, got {:?}",
                d
            ));
        }
    };
    // advance past closing delim
    let _ = pi.next();
    let tuple_expr = Expr::TupleScalar(StatementExpr(
        CorpusSpan {
            code_unit: start_span.code_unit,
            extent: (start_span.extent.0, end_span.extent.1),
        },
        inner_ref,
    ));
    inner_fast.push(tuple_expr);

    Ok(inner_fast)
}

fn parse_fn_invoke(pi: &mut PeekableLexemes<'_>, prior_fast: Vec<Expr>) -> Result<Vec<Expr>> {
    let outer_ref = FastRef(prior_fast.len() - 1);
    let start_span = *outer_ref.ref_or_die(&prior_fast)?.get_span();
    let fn_invoke_name_ref = FastRef(prior_fast.len() - 1);
    let mut output_fast = prior_fast;
    let mut params = Vec::new();
    if let Some(Lexeme {
        content: LexemeKind::TupleDelimOpen,
        ..
    }) = pi.peek()
    {
        let _ = pi.next();
        // if we are here we advanced past the opening delim
        // .. on to parsing the params
        let mut encountered_closing_invoke_delim = false;
        while !encountered_closing_invoke_delim {
            match pi.peek() {
                Some(Lexeme {
                    content: LexemeKind::DataCellDelim,
                    ..
                }) => {
                    // comma in param list, advance past it
                    let _ = pi.next();
                }
                Some(Lexeme {
                    content: LexemeKind::TupleDelimClose,
                    ..
                }) => {} // do nothing,
                // handle below
                Some(_) => {
                    let param_content = parse_expr(pi)?;
                    output_fast = integrate_expr_vecs(output_fast, param_content)?;
                    params.push(FastRef(output_fast.len() - 1));
                }
                None => {
                    return Err(anyhow!(
                        "parse_fn_invoke(): expected some next lexeme while parsing params, but got none"
                    ));
                }
            }
            if let Some(Lexeme {
                content: LexemeKind::TupleDelimClose,
                ..
            }) = pi.peek()
            {
                encountered_closing_invoke_delim = true;
            }
        }
    } // if we are here then we have hit the end of the fn invoke cleanly
    // grab end_span
    let end_span = pi
        .peek()
        .ok_or(anyhow!("after param parsing; expected lexeme content"))?
        .span;
    let _ = pi.next(); // advance past the tuple delim close
    let fn_invoke_expr = Expr::Invoke(InvokeExpr {
        span: CorpusSpan {
            code_unit: start_span.code_unit,
            extent: (start_span.extent.0, end_span.extent.1),
        },
        name: fn_invoke_name_ref,
        params,
    });
    output_fast.push(fn_invoke_expr);
    Ok(output_fast)
}

fn parse_vps(pi: &mut PeekableLexemes<'_>, prior_fast: Vec<Expr>) -> Result<Vec<Expr>> {
    let outer_ref = FastRef(prior_fast.len() - 1);
    let start_span = *outer_ref.ref_or_die(&prior_fast)?.get_span();
    if let Some(Lexeme {
        content: LexemeKind::ValuePropertySeparator,
        ..
    }) = pi.peek()
    {
        let _ = pi.next();
        // if we are here we are good and we've advanced past
        // the value prop separator
        let inner_exps = parse_expr(pi)?;
        let mut merged_fast = integrate_expr_vecs(prior_fast, inner_exps)?;
        let inner_ref = FastRef(merged_fast.len() - 1);
        let end_span = inner_ref.ref_or_die(&merged_fast)?.get_span();
        let vps_expr = Expr::ValuePropAccess(OuterInnerAccessExpr {
            outer: outer_ref,
            inner: inner_ref,
            span: CorpusSpan {
                code_unit: start_span.code_unit,
                extent: (start_span.extent.0, end_span.extent.1),
            },
        });
        merged_fast.push(vps_expr);
        Ok(merged_fast)
    } else {
        let lexeme = pi.peek();
        Err(anyhow!(
            "parse_vps(): expected next lexeme to be a value-prop-separate, but was {:?}",
            lexeme
        ))
    }
}

fn parse_block(pi: &mut PeekableLexemes<'_>, label_tag: Option<Expr>) -> Result<Vec<Expr>> {
    let mut out_vec = Vec::new();

    // advance past the opening block delim
    let block_open_span = match pi.next() {
        Some(Lexeme {
            content: LexemeKind::BlockDelimOpen,
            span,
        }) => *span,
        d => {
            return Err(anyhow!(
                "entered parse_block and next lexeme wasn't a Some(block-open delim) but was {:?}",
                d
            ));
        }
    };

    // assumed a well-formed block, we will try to pull a series of well-formed
    // statements until we hit a closing delim
    let mut block_complete = false;
    let mut block_close_span = block_open_span;
    while !block_complete {
        let next = pi.peek_or_die()?;
        match next {
            Lexeme {
                content: LexemeKind::BlockDelimClose,
                span: closing_span,
            } => {
                block_complete = true;
                block_close_span = *closing_span;
            }
            _ => {
                let stm = parse_statement(pi)?;
                out_vec = integrate_expr_vecs(out_vec, stm)?;
            }
        }
    }

    let block_children_indices = extract_statement_and_tail_indices_from(&out_vec)?;

    let block_span = CorpusSpan {
        code_unit: block_open_span.code_unit,
        extent: (block_open_span.extent.0, block_close_span.extent.1),
    };
    let label_str = match label_tag {
        Some(Expr::Tag(IdentLikeExpr(_, label_str))) => Some(label_str.clone()),
        Some(d) => {
            return Err(anyhow!(
                "parse_block(): expected an Expr::Tag(..) as label_tag params, but was {:?}",
                d
            ));
        }
        None => None,
    };
    let block_expr = Expr::Block(crate::BlockExpr {
        span: block_span,
        label: label_str,
        inner: block_children_indices,
    });
    out_vec.push(block_expr);

    // advance past the closing block delim, which was peeked above
    pi.next();

    Ok(out_vec)
}

fn extract_statement_and_tail_indices_from(all_output: &[Expr]) -> Result<Vec<FastRef>> {
    let mut child_refs = Vec::new();
    for (idx, expr) in all_output.iter().enumerate() {
        if let Expr::Statement(..) = expr {
            child_refs.push(FastRef(idx));
        }
    }
    Ok(child_refs)
}

pub fn integrate_expr_vecs(mut dest: Vec<Expr>, mut addition: Vec<Expr>) -> Result<Vec<Expr>> {
    let dest_offset = dest.len();
    for expr in addition.iter_mut() {
        match expr {
            Expr::Block(block_expr) => {
                for entry in block_expr.inner.iter_mut() {
                    *entry = FastRef(entry.0 + dest_offset);
                }
            }
            Expr::Statement(statement_expr) => {
                statement_expr.1 = FastRef(statement_expr.1.0 + dest_offset);
            }
            Expr::Invoke(fn_invoke_expr) => {
                fn_invoke_expr.name = FastRef(fn_invoke_expr.name.0 + dest_offset);
                for entry in fn_invoke_expr.params.iter_mut() {
                    *entry = FastRef(entry.0 + dest_offset);
                }
            }
            Expr::ValuePropAccess(outer_inner_access_expr) => {
                outer_inner_access_expr.outer =
                    FastRef(outer_inner_access_expr.outer.0 + dest_offset);
                outer_inner_access_expr.inner =
                    FastRef(outer_inner_access_expr.inner.0 + dest_offset);
            }
            Expr::TupleScalar(statement_expr) => {
                statement_expr.1 = FastRef(statement_expr.1.0 + dest_offset);
            }
            Expr::PulldownExpand(_)
            | Expr::BoundIdent(_)
            | Expr::TyAbs(_)
            | Expr::Tag(_)
            | Expr::FieldKey(_)
            | Expr::Literal(_) => {}
            Expr::Tele(tele_expr) => match tele_expr {
                crate::TeleExpr::Atom(_, _) => {}
                crate::TeleExpr::Tuple(_, fast_refs) => {
                    for f in fast_refs.iter_mut() {
                        f.0 += dest_offset
                    }
                }
                crate::TeleExpr::Set(_, fast_refs) => {
                    for f in fast_refs.iter_mut() {
                        f.0 += dest_offset
                    }
                }
                crate::TeleExpr::Struct(_, fast_refs) => {
                    for f in fast_refs.iter_mut() {
                        f.0 += dest_offset
                    }
                }
                crate::TeleExpr::Union(_, fast_refs) => {
                    for f in fast_refs.iter_mut() {
                        f.0 += dest_offset
                    }
                }
            },
            Expr::TeleCell(tele_cell_expr) => tele_cell_expr.v.0 += dest_offset,
            Expr::LetDecl(b) | Expr::LetRecBinding(b) | Expr::MatchArm(b) => {
                b.binding.0 += dest_offset;
                b.body.0 += dest_offset;
            }
            Expr::LetRecDecl(_let_rec_expr) => todo!("integrate_expr_vecs: handle LetRec not impl"),
            Expr::FnDecl(fn_decl_expr) => {
                fn_decl_expr.decl.0 += dest_offset;
                fn_decl_expr.body.0 += dest_offset;
            }
            Expr::DataDecl(dde) => match dde {
                crate::DataDeclExpr::Struct(_, fast_ref) => fast_ref.0 += dest_offset,
                crate::DataDeclExpr::Tuple(_, fast_ref) => fast_ref.0 += dest_offset,
                crate::DataDeclExpr::Set(_, fast_ref) => fast_ref.0 += dest_offset,
                crate::DataDeclExpr::Union(_, fast_ref) => fast_ref.0 += dest_offset,
            },
            Expr::Match(m) => {
                m.body.0 += dest_offset;
                for arm in m.arms.iter_mut() {
                    arm.0 += dest_offset;
                }
            }
            Expr::EffDecl(item) => {
                for op in item.operations.iter_mut() {
                    op.0 += dest_offset;
                }
            }
        }
        dest.push(expr.clone());
    }

    Ok(dest)
}

/// keep chewing through expressions to build up a complete statement, have it reference
/// enclosing expr
fn parse_statement(pi: &mut PeekableLexemes<'_>) -> Result<Vec<Expr>> {
    let mut out_vec = Vec::new();

    // pulling start-span off as the beginning of the statement
    let Lexeme {
        span: start_span, ..
    } = pi.peek_or_die()?;
    let start_span = *start_span;

    let end_span = loop {
        match pi
            .peek_or_die()
            .context("parse statement(); eof not expected")?
        {
            Lexeme {
                content: LexemeKind::StatementDelim,
                ..
            } => {
                let end_span = match pi.next() {
                    // advance past statement delim
                    Some(Lexeme {
                        content: LexemeKind::StatementDelim,
                        span,
                    }) => *span,
                    d @ Some(_) | d @ None => {
                        return Err(anyhow!(
                            "parse_statement: broke out of statement expr parse loop; expected statement delim but got {:?}",
                            d
                        ));
                    }
                };
                break end_span;
            }
            Lexeme {
                content: LexemeKind::BlockDelimClose,
                ..
            } => {
                // tail statement in a block
                if out_vec.is_empty() {
                    // non-statement/empty block just bail
                    return Ok(out_vec);
                } else {
                    // end span is span of tail-expr of statement fast
                    break *out_vec
                        .last()
                        .ok_or(anyhow!(
                            "parse_statement: expected last element
                            from no-stmt-delim tail statement"
                        ))?
                        .get_span();
                }
            }
            _ => {
                let new_expr = parse_expr(pi)?;
                out_vec = integrate_expr_vecs(out_vec, new_expr)?;
            }
        }
    };
    if out_vec.is_empty() {
        return Err(anyhow!(
            "parse_statement at span {:?}; statement delim found; empty statement with no-expr encountered; malformed",
            end_span
        ));
    }
    let statement_expr = Expr::Statement(StatementExpr(
        CorpusSpan {
            code_unit: start_span.code_unit,
            extent: (start_span.extent.0, end_span.extent.1),
        },
        FastRef(out_vec.len() - 1),
    ));
    out_vec.push(statement_expr);
    Ok(out_vec)
}

fn parse_pulldown(pi: &mut PeekableLexemes<'_>) -> Result<Vec<Expr>> {
    // guard peek
    pi.peek_or_die()
        .context("parse_pulldown(): peek_or_die fail")?;
    match pi.next().ok_or(anyhow!(
        "parse_pulldown: expected consumed lexeme; isn't there; shouldn't happen"
    ))? {
        Lexeme {
            content: LexemeKind::IdentPulldown(v),
            span,
        } => Ok(vec![Expr::PulldownExpand(IdentLikeExpr(*span, v.clone()))]),
        d => Err(anyhow!("expected an ident; got {:?}", d)),
    }
}

fn parse_tyabs(pi: &mut PeekableLexemes<'_>) -> Result<Vec<Expr>> {
    // guard peek
    pi.peek_or_die()
        .context("parse_tyabs(): peek_or_die fail")?;
    match pi.next().ok_or(anyhow!(
        "parse_tyabs: expected consumed lexeme; isn't there; shouldn't happen"
    ))? {
        Lexeme {
            content: LexemeKind::IdentTyAbs(v),
            span,
        } => Ok(vec![Expr::TyAbs(IdentLikeExpr(*span, v.clone()))]),
        d => Err(anyhow!("expected an ident; got {:?}", d)),
    }
}

fn parse_field_key(pi: &mut PeekableLexemes<'_>) -> Result<Vec<Expr>> {
    // guard peek
    pi.peek_or_die()
        .context("parse_field_key(): peek_or_die fail")?;
    match pi.next().ok_or(anyhow!(
        "parse_field_key: expected consumed lexeme; isn't there; shouldn't happen"
    ))? {
        Lexeme {
            content: LexemeKind::IdentFieldKey(v),
            span,
        } => Ok(vec![Expr::FieldKey(IdentLikeExpr(*span, v.clone()))]),
        d => Err(anyhow!("expected an ident; got {:?}", d)),
    }
}

fn parse_tag(pi: &mut PeekableLexemes<'_>) -> Result<Vec<Expr>> {
    // guard peek
    pi.peek_or_die().context("parse_tag(): peek_or_die fail")?;
    match pi.next().ok_or(anyhow!(
        "parse_tag: expected consumed lexeme; isn't there; shouldn't happen"
    ))? {
        Lexeme {
            content: LexemeKind::IdentTag(v),
            span,
        } => {
            let tag = Expr::Tag(IdentLikeExpr(*span, v.clone()));
            // we want to peak at what's next.. if it's a block open delim then this is
            // actually a tagged block!
            match pi.peek() {
                Some(Lexeme {
                    content: LexemeKind::BlockDelimOpen,
                    ..
                }) => parse_block(pi, Some(tag)),
                // if we got here then the next lexeme wasn't the start of a block
                _ => Ok(vec![tag]),
            }
        }

        d => Err(anyhow!("expected an ident; got {:?}", d)),
    }
}

fn parse_ident(pi: &mut PeekableLexemes<'_>) -> Result<Vec<Expr>> {
    // guard peek
    pi.peek_or_die()
        .context("parse_ident(): peek_or_die fail")?;
    match pi.next().ok_or(anyhow!(
        "parse_ident: expected consumed lexeme; isn't there; shouldn't happen"
    ))? {
        Lexeme {
            content: LexemeKind::Ident(v),
            span,
        } => Ok(vec![Expr::BoundIdent(IdentLikeExpr(*span, v.clone()))]),
        d => Err(anyhow!("expected an ident; got {:?}", d)),
    }
}

fn parse_char(pi: &mut PeekableLexemes<'_>) -> Result<Vec<Expr>> {
    // guard peek
    pi.peek_or_die().context("parse_char(): peek_or_die fail")?;
    match pi.next().ok_or(anyhow!(
        "parse_char: expected consumed lexeme; isn't there; shouldn't happen"
    ))? {
        Lexeme {
            content: LexemeKind::CharLiteral(v),
            span,
        } => Ok(vec![Expr::Literal(LiteralExpr::Char(*span, *v))]),
        d => Err(anyhow!("expected a string literal; got {:?}", d)),
    }
}

fn parse_string(pi: &mut PeekableLexemes<'_>) -> Result<Vec<Expr>> {
    // guard peek
    pi.peek_or_die()
        .context("parse_numeric(): peek_or_die fail")?;
    match pi.next().ok_or(anyhow!(
        "parse_boolean: expected consumed lexeme; isn't there; shouldn't happen"
    ))? {
        Lexeme {
            content: LexemeKind::StringLiteral(v),
            span,
        } => Ok(vec![Expr::Literal(LiteralExpr::String(*span, v.clone()))]),
        d => Err(anyhow!("expected a string literal; got {:?}", d)),
    }
}

fn parse_boolean(pi: &mut PeekableLexemes<'_>) -> Result<Vec<Expr>> {
    // guard peek
    pi.peek_or_die()
        .context("parse_numeric(): peek_or_die fail")?;
    match pi.next().ok_or(anyhow!(
        "parse_boolean: expected consumed lexeme; isn't there; shouldn't happen"
    ))? {
        Lexeme {
            content: LexemeKind::BooleanLiteral(v),
            span,
        } => Ok(vec![Expr::Literal(LiteralExpr::Boolean(*span, *v))]),
        d => Err(anyhow!("expected bool literal, but got {:?}", d)),
    }
}

fn parse_numeric(pi: &mut PeekableLexemes) -> Result<Vec<Expr>> {
    // guard peek
    pi.peek_or_die()
        .context("parse_numeric(): peek_or_die fail")?;
    match pi.next().ok_or(anyhow!(
        "parse_numeric: expected consumed lexeme; isn't there; shouldn't happen"
    ))? {
        Lexeme {
            content: LexemeKind::NumericLiteral(raw_repr, kind),
            span,
        } => {
            let (signed, is_int) = match kind {
                NumericKind::UnsignedInt => (false, true),
                NumericKind::SignedInt => (true, true),
                NumericKind::UnsignedDecimal => (false, false),
                NumericKind::SignedDecimal => (true, false),
            };
            match is_int {
                true => Ok(vec![Expr::Literal(LiteralExpr::NumericInt {
                    span: *span,
                    raw_repr: raw_repr.clone(),
                    signed,
                })]),
                false => Ok(vec![Expr::Literal(LiteralExpr::NumericDecimal {
                    span: *span,
                    raw_repr: raw_repr.clone(),
                    signed,
                })]),
            }
        }
        d => Err(anyhow!("expected a numeric kind lexeme, but got: {:?}", d)),
    }
}

/* just ideas for now
pub fn grab_dyads(_input: &[Lexeme]) -> Result<Vec<DyadDeclExpr>> {
    todo!("grab_dyads not impl")
}

pub fn grab_open_bindings(_input: &[Lexeme]) -> Result<Vec<BoundValueExpr>> {
    todo!("grab open bindings unimpl")
}
*/
