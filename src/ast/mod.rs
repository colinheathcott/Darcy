use crate::{
    arena::{Arena, Handle}, ast::{expr::{Expr, ExprKind}, stmt::{Stmt, StmtKind}}, core::source::Spanning,
};
use std::{collections::HashMap, ops::Index};

pub mod expr;
pub mod stmt;

trait AstNode: Spanning {}

#[derive(Debug)]
struct AstArena<T: AstNode> {
    nodes: Arena<T>,
    parents: HashMap<Handle<T>, Handle<T>>,
}

impl<T: AstNode> AstArena<T> {
    /// Creates a new AstArena with the specified capacity for both the arena and the map.
    fn with_capacity(count: usize) -> Self {
        Self {
            nodes: Arena::with_capacity(count),
            parents: HashMap::with_capacity(count),
        }
    }

    /// Pushes the node to the arena and returns a handle to it.
    pub fn push(&mut self, node: T) -> Handle<T> {
        self.nodes.push(node)
    }

    /// Sets the parent of `child` to `parent`.
    pub fn set_parent(&mut self, child: Handle<T>, parent: Handle<T>) {
        self.parents.insert(child, parent);
    }

    /// Gets the parent node of `child` if it exists.
    pub fn get_parent(&mut self, child: Handle<T>) -> Option<Handle<T>> {
        self.parents.get(&child).map(|x| *x)
    }
}

#[derive(Debug)]
pub struct Ast {
    exprs: AstArena<Expr>,
    stmts: AstArena<Stmt>,
}

impl Ast {
    const EXPR_CAPACITY: usize = 512;
    const STMT_CAPACITY: usize = 64;

    pub fn new() -> Self {
        Self {
            exprs: AstArena::with_capacity(Self::EXPR_CAPACITY),
            stmts: AstArena::with_capacity(Self::STMT_CAPACITY),
        }
    }

    /// Takes the components of an `Expr`, produces one, pushes it to the arena, and then returns its handle.
    pub fn expr(&mut self, kind: ExprKind, at: impl Spanning) -> Handle<Expr> {
        self.exprs.push(Expr {
            kind,
            span: at.span(),
        })
    }

    /// Takes the components of an `Stmt`, produces one, pushes it to the arena, and then returns its handle.
    pub fn stmt(&mut self, kind: StmtKind, at: impl Spanning) -> Handle<Stmt> {
        self.stmts.push(Stmt {
            kind,
            span: at.span(),
        })
    }
}

// Index into the Ast with a `Handle<Expr>`
impl Index<Handle<Expr>> for Ast {
    type Output = Expr;
    fn index(&self, index: Handle<Expr>) -> &Self::Output {
        &self.exprs.nodes[index]
    }
}

// Index into the Ast with a `Handle<Stmt>`
impl Index<Handle<Stmt>> for Ast {
    type Output = Stmt;
    fn index(&self, index: Handle<Stmt>) -> &Self::Output {
        &self.stmts.nodes[index]
    }
}
