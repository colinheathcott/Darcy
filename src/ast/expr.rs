use crate::{arena::Handle, ast::AstNode, core::{
    operator::Operator, source::{Span, Spanning}, symbol::Symbol,
}};

#[derive(Debug)]
pub struct ExprUnary {
    pub operand: Handle<Expr>,
    pub op: Operator,
}

#[derive(Debug)]
pub struct ExprBinary {
    pub lhs: Handle<Expr>,
    pub rhs: Handle<Expr>,
    pub op: Operator,
}

#[derive(Debug)]
pub enum ExprKind {
    Integer(i64),
    Float(f64),
    Boolean(bool),
    String(String),
    Ident(Symbol),

    Prefix(ExprUnary),
    Postfix(ExprUnary),

    Binary(ExprBinary),
}

#[derive(Debug)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

impl Spanning for Expr {
    fn span(&self) -> Span {
        self.span
    }
}

impl AstNode for Expr {}
