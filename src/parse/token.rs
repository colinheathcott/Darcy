use std::{fmt::Display, write};

use crate::core::source::{Span, Spanning};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum TokenKind {
    Eof,

    LPar,
    RPar,
    LBrac,
    RBrac,
    LCurl,
    RCurl,

    /* Operators */
    Plus,
    PlusEq,
    Minus,
    MinusEq,
    Star,
    StarEq,
    Slash,
    SlashEq,
    Mod,
    ModEq,

    Lt,
    LtEq,
    LtLtEq,
    Gt,
    GtEq,
    GtGtEq,

    Eq,
    EqEq,
    Bang,
    BangEq,

    And,
    AndAnd,
    Bar,
    BarBar,

    Dot,
    Comma,
    Colon,
    Semicolon,
    Arrow,
    QMark,

    /* Literals */
    Integer,
    Float,
    String,
    Ident,
    True,
    False,
    Null,

    /* Keywords */
    If,
    Else,
    While,
    For,
    Return,
    Break,
    Continue,
    Mut,
}

impl Display for TokenKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[derive(Debug, Clone, Copy)]
/// A lexical unit produced by `Scanner` and consumed by `Parser`.
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

impl Spanning for Token {
    fn span(&self) -> Span {
        self.span
    }
}
