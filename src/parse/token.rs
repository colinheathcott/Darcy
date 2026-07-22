use crate::core::source::{Span, Spanning};

pub enum TokenKind {
    Eof,

    /* Grouping */
    LPar,
    RPar,
    LBrac,
    RBrac,
    LCurl,
    RCurl,

    /* Arithmetic */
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

    /* Compare */
    Lt,
    LtEq,
    Gt,
    GtEq,

    /* Equality */
    Eq,
    EqEq,
    Bang,
    BangEq,

    /* Logical */
    And,
    AndAnd,
    Bar,
    BarBar,

    /* Misc */
    Dot,
    Comma,
    Colon,
    Semicolon,
    Arrow,

    /* Literals */
    Integer,
    Float,
    String,
    Identifier,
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
}

/// A lexical unit produced by `Lexer` and consumed by `Parser`.
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

impl Spanning for Token {
    fn span(&self) -> Span {
        self.span
    }
}
