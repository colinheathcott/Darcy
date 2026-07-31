use crate::{
    arena::Handle,
    ast::{AstNode, expr::Expr},
    core::{
        source::{Span, Spanning},
        symbol::Symbol,
    },
};

#[derive(Debug, Default)]
pub struct AstBlock {
    stmts: Vec<Handle<Stmt>>,
}

impl AstBlock {
    pub fn push(&mut self, stmt: Handle<Stmt>) {
        self.stmts.push(stmt);
    }
}

#[derive(Debug)]
pub struct StmtBinding {
    pub symbol: Symbol,
    pub ty_name: Option<Handle<Expr>>,
    pub init_value: Option<Handle<Expr>>,
    pub is_mutable: bool,
}

#[derive(Debug)]
pub struct IfBlock {
    pub cond: Handle<Expr>,
    pub if_br: AstBlock,
    pub el_br: Option<AstBlock>,
}

#[derive(Debug)]
pub struct ForLoop {
    pub init: Option<Handle<Expr>>,
    pub cond: Option<Handle<Expr>>,
    pub update: Option<Handle<Expr>>,
    pub body: AstBlock,
}

#[derive(Debug)]
pub struct ForInLoop {
    pub elt: Handle<Expr>,
    pub iter: Handle<Expr>,
    pub body: AstBlock,
}

#[derive(Debug)]
pub enum StmtKind {
    Binding(StmtBinding),
    Expr(Handle<Expr>),
}

#[derive(Debug)]
pub struct Stmt {
    pub kind: StmtKind,
    pub span: Span,
}

impl Spanning for Stmt {
    fn span(&self) -> Span {
        self.span
    }
}

impl AstNode for Stmt {}
