use std::{fmt::Display, write};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Operator {
    Add,
    Sub,
    Mul,
    Div,
    Mod,

    Deref,
    Not,

    Nullable,

    Gt,
    Ge,
    Lt,
    Le,
    Eq,
    Neq,

    And,
    Or,
}

impl Display for Operator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let op = match self {
            Self::Add => "+",
            Self::Sub => "-",
            Self::Mul => "*",
            Self::Div => "/",
            Self::Mod => "%",

            Self::Deref => "*",
            Self::Not => "!",

            Self::Nullable => "?",

            Self::Gt => ">",
            Self::Ge => ">=",
            Self::Lt => "<",
            Self::Le => "<=",
            Self::Eq => "==",
            Self::Neq => "!=",
            Self::And => "&&",
            Self::Or => "||",
        };

        write!(f, "{}", op)
    }
}
