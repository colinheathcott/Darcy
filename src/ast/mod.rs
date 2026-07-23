use crate::{
    arena::{Arena, Handle},
    ast::expr::{Expr, ExprKind},
    core::source::Spanning,
};
use std::{collections::HashMap, ops::Index};

pub mod expr;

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
}

impl Ast {
    const EXPR_CAPACITY: usize = 512;

    pub fn new() -> Self {
        Self {
            exprs: AstArena::with_capacity(Self::EXPR_CAPACITY),
        }
    }

    /// Takes the components of an `Expr`, produces one, pushes it to the arena, and then returns its handle.
    pub fn expr(&mut self, kind: ExprKind, at: impl Spanning) -> Handle<Expr> {
        self.exprs.push(Expr {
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
