#![feature(test)]
#![deny(warnings, clippy::expect_used, clippy::unwrap_used)]

use anyhow::{Result, anyhow};
use rstrong_lib::{
    corpus_span::CorpusSpan,
    prim_data::{FaIdx, RstrongBool, RstrongChar, RstrongString},
};

mod pr_impl;
mod tele;

pub use pr_impl::do_parse;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Hash, Ord)]
pub struct FastRef(pub FaIdx);

impl<'a> FastRef {
    pub fn ref_or_die(&'a self, fast: &'a [Expr]) -> Result<&'a Expr> {
        fast.get(self.0).ok_or_else(|| {
            anyhow!(
                "expected to find an Expr at index {}, but got none; fast len: {}",
                self.0,
                fast.len()
            )
        })
    }
}

#[derive(Debug, Clone)]
pub enum Expr {
    // Atom expressions; they aren't composed of subordinate expressions
    Literal(LiteralExpr),
    Tag(IdentLikeExpr),
    TyAbs(IdentLikeExpr),
    BoundIdent(IdentLikeExpr),
    PulldownExpand(IdentLikeExpr),
    FieldKey(IdentLikeExpr),
    // complex exprs; composed of subordinate/inner expression content
    Block(BlockExpr),
    Statement(StatementExpr),
    TupleScalar(StatementExpr),
    ValuePropAccess(OuterInnerAccessExpr),
    Invoke(InvokeExpr),
    Match(MatchExpr),
    MatchArm(BindingExpr),
    // declrations
    Tele(TeleExpr),
    TeleCell(TeleCellExpr),
    FnDecl(FnDeclExpr),
    DataDecl(DataDeclExpr),
    LetDecl(BindingExpr),
    LetRecDecl(LetRecDeclExpr),
    LetRecBinding(BindingExpr),
    EffDecl(EffDeclExpr),
    // NO SPECS YET BELOW THIS LINE
    // HandlerDecl
    // Reg
    // FnSumDecl
    // HandlerMemoization
    // IfLet
    // Loop
    // For
    // DyadDecl
    // Return
    // Yield
}

impl Expr {
    pub fn get_span(&self) -> &CorpusSpan {
        match self {
            Expr::Literal(literal_expr) => match literal_expr {
                LiteralExpr::NumericInt { span, .. } => span,
                LiteralExpr::Boolean(corpus_span, _) => corpus_span,
                LiteralExpr::String(corpus_span, _) => corpus_span,
                LiteralExpr::Char(corpus_span, _) => corpus_span,
                LiteralExpr::NumericDecimal { span, .. } => span,
                LiteralExpr::Unit(span) => span,
            },
            Expr::Tag(ident_like_expr) => &ident_like_expr.0,
            Expr::FieldKey(ident_like_expr) => &ident_like_expr.0,
            Expr::TyAbs(ident_like_expr) => &ident_like_expr.0,
            Expr::BoundIdent(ident_like_expr) => &ident_like_expr.0,
            Expr::PulldownExpand(ident_like_expr) => &ident_like_expr.0,
            Expr::Block(block_expr) => &block_expr.span,
            Expr::Statement(statement_expr) => &statement_expr.0,
            Expr::TupleScalar(statement_expr) => &statement_expr.0,
            Expr::Invoke(fn_invoke_expr) => &fn_invoke_expr.span,
            Expr::ValuePropAccess(outer_inner_access_expr) => &outer_inner_access_expr.span,
            Expr::LetDecl(let_statement_expr) => &let_statement_expr.span,
            Expr::LetRecDecl(let_rec_expr) => &let_rec_expr.span,
            Expr::Tele(tele_expr) => match tele_expr {
                TeleExpr::Atom(corpus_span, _) => corpus_span,
                TeleExpr::Tuple(corpus_span, _) => corpus_span,
                TeleExpr::Set(corpus_span, _) => corpus_span,
                TeleExpr::Struct(corpus_span, _) => corpus_span,
                TeleExpr::Union(corpus_span, _) => corpus_span,
            },
            Expr::TeleCell(e) => &e.span,
            Expr::FnDecl(fn_decl_expr) => &fn_decl_expr.span,
            Expr::DataDecl(dde) => match dde {
                DataDeclExpr::Struct(c, _) => c,
                DataDeclExpr::Tuple(c, _) => c,
                DataDeclExpr::Set(c, _) => c,
                DataDeclExpr::Union(c, _) => c,
            },
            Expr::LetRecBinding(lrbe) => &lrbe.span,
            Expr::Match(m) => &m.span,
            Expr::MatchArm(b) => &b.span,
            Expr::EffDecl(EffDeclExpr { span, .. }) => span,
        }
    }

    pub fn get_child_fast_refs(&self) -> Result<Vec<FastRef>> {
        match self {
            Expr::Literal(..) => Err(anyhow!("Expr variant {:?} has no children", self)),
            Expr::Tag(..) => Err(anyhow!("Expr variant {:?} has no children", self)),
            Expr::FieldKey(..) => Err(anyhow!("Expr variant {:?} has no children", self)),
            Expr::TyAbs(..) => Err(anyhow!("Expr variant {:?} has no children", self)),
            Expr::BoundIdent(..) => Err(anyhow!("Expr variant {:?} has no children", self)),
            Expr::PulldownExpand(..) => Err(anyhow!("Expr variant {:?} has no children", self)),
            Expr::Block(block_expr) => Ok(block_expr.inner.clone()),
            Expr::Statement(statement_expr) => Ok(vec![statement_expr.1]),
            Expr::TupleScalar(statement_expr) => Ok(vec![statement_expr.1]),
            Expr::Invoke(fn_invoke_expr) => {
                let mut output = fn_invoke_expr.params.clone();
                output.insert(0, fn_invoke_expr.name);
                Ok(output)
            }
            Expr::ValuePropAccess(outer_inner_access_expr) => Ok(vec![
                outer_inner_access_expr.outer,
                outer_inner_access_expr.inner,
            ]),
            Expr::LetDecl(b) => Ok(vec![b.binding, b.body]),
            Expr::LetRecDecl(let_rec_expr) => {
                let mut out_vec = Vec::new();
                for binding in let_rec_expr.bindings.iter() {
                    out_vec.push(*binding);
                }
                if let Some(m) = let_rec_expr.meta {
                    out_vec.push(m);
                }
                out_vec.push(let_rec_expr.tail);

                Ok(out_vec)
            }
            Expr::Match(m) => {
                let mut output = vec![m.body];
                for arm in m.arms.iter() {
                    output.push(*arm);
                }
                Ok(output)
            }
            Expr::MatchArm(b) => Ok(vec![b.binding, b.body]),
            Expr::LetRecBinding(b) => Ok(vec![b.binding, b.body]),
            Expr::Tele(te) => match te {
                TeleExpr::Atom(_, _) => Ok(Vec::new()),
                TeleExpr::Tuple(_, fast_refs) => Ok(fast_refs.clone()),
                TeleExpr::Set(_, fast_refs) => Ok(fast_refs.clone()),
                TeleExpr::Struct(_, fast_refs) => Ok(fast_refs.clone()),
                TeleExpr::Union(_, fast_refs) => Ok(fast_refs.clone()),
            },
            Expr::TeleCell(tele_cell_expr) => Ok(vec![tele_cell_expr.v]),
            Expr::FnDecl(fn_decl_expr) => Ok(vec![fn_decl_expr.decl, fn_decl_expr.body]),
            Expr::DataDecl(dde) => match dde {
                DataDeclExpr::Struct(_, fast_ref) => Ok(vec![*fast_ref]),
                DataDeclExpr::Tuple(_, fast_ref) => Ok(vec![*fast_ref]),
                DataDeclExpr::Set(_, fast_ref) => Ok(vec![*fast_ref]),
                DataDeclExpr::Union(_, fast_ref) => Ok(vec![*fast_ref]),
            },
            Expr::EffDecl(EffDeclExpr { operations, .. }) => Ok(operations.clone()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub struct EffDeclExpr {
    span: CorpusSpan,
    operations: Vec<FastRef>,
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub struct BindingExpr {
    span: CorpusSpan,
    binding: FastRef,
    body: FastRef,
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub struct MatchExpr {
    span: CorpusSpan,
    body: FastRef,
    arms: Vec<FastRef>,
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub struct LetRecDeclExpr {
    span: CorpusSpan,
    bindings: Vec<FastRef>,
    meta: Option<FastRef>,
    tail: FastRef,
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum DataDeclExpr {
    Struct(CorpusSpan, FastRef),
    Tuple(CorpusSpan, FastRef),
    Set(CorpusSpan, FastRef),
    Union(CorpusSpan, FastRef),
}

#[derive(Debug, Clone, PartialEq)]
pub enum DataInstantiateExpr {
    Struct(CorpusSpan, Vec<(IdentLikeExpr, FastRef)>),
    Tuple(CorpusSpan, Vec<FastRef>),
    UnionVariant(CorpusSpan, OuterInnerAccessExpr, Option<FastRef>),
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Hash, Eq, Ord)]
pub struct IdentLikeExpr(pub CorpusSpan, pub String);

#[derive(Debug, Clone, Default)]
pub struct StatementExpr(pub CorpusSpan, pub FastRef);

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub struct BlockExpr {
    pub span: CorpusSpan,
    pub label: Option<String>,
    pub inner: Vec<FastRef>,
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub struct InvokeExpr {
    pub span: CorpusSpan,
    pub name: FastRef,
    pub params: Vec<FastRef>,
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub struct OuterInnerAccessExpr {
    pub span: CorpusSpan,
    pub outer: FastRef,
    pub inner: FastRef,
}

#[derive(PartialOrd, PartialEq, Debug, Clone, Eq, Ord, Hash)]
pub enum LiteralExpr {
    NumericInt {
        span: CorpusSpan,
        raw_repr: String,
        signed: bool,
    },
    NumericDecimal {
        span: CorpusSpan,
        raw_repr: String,
        signed: bool,
    },
    Boolean(CorpusSpan, RstrongBool),
    String(CorpusSpan, RstrongString),
    Char(CorpusSpan, RstrongChar),
    Unit(CorpusSpan),
}

#[derive(PartialEq, PartialOrd, Debug, Clone)]
pub struct FnDeclExpr {
    pub span: CorpusSpan,
    pub decl: FastRef,
    pub body: FastRef,
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Eq, Ord, Hash)]
pub enum TeleExpr {
    Atom(CorpusSpan, TeleAtomExpr),
    Tuple(CorpusSpan, Vec<FastRef>),
    Set(CorpusSpan, Vec<FastRef>),
    Struct(CorpusSpan, Vec<FastRef>),
    Union(CorpusSpan, Vec<FastRef>),
}

impl TeleExpr {
    pub fn get_span(&self) -> &CorpusSpan {
        match self {
            TeleExpr::Atom(corpus_span, ..) => corpus_span,
            TeleExpr::Tuple(corpus_span, _) => corpus_span,
            TeleExpr::Set(corpus_span, _) => corpus_span,
            TeleExpr::Struct(corpus_span, _) => corpus_span,
            TeleExpr::Union(corpus_span, _) => corpus_span,
        }
    }
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub struct TeleCellExpr {
    span: CorpusSpan,
    tags: Option<Vec<IdentLikeExpr>>,
    k: TeleAtomExpr,
    v: FastRef,
}

#[derive(PartialOrd, PartialEq, Debug, Clone, Ord, Eq, Hash, Default)]
pub enum TeleAtomExpr {
    #[default]
    Unit,
    Ident(IdentLikeExpr),
    FieldKey(IdentLikeExpr),
    Tag(IdentLikeExpr),
    Pulldown(IdentLikeExpr),
    TyAbs(IdentLikeExpr),
    TeleLiteral(LiteralExpr),
    Splat,
}
