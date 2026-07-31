use crate::core::source::{Span, Spanning};
use std::{io, write};

/// Implemented by `DiagKind` variants (`Error` and `Warning`) to match variants to their name and codes.
pub trait DiagKindInfo {
    /// Returns the name of the `DiagKind` variant.
    fn name(&self) -> &'static str;

    /// Returns the diagnostic code of the `DiagKind` variant.
    fn code(&self) -> &'static str;
}

#[derive(Debug)]
/// Variants of a diagnostic's kind and severity. This enum bundles the severity and the specific issue together. These
/// are not visible outside of this module, callees are expected to use `error` and `warning` free functions instead.
enum DiagKind {
    Error(Error),
    Warning(Warning),
    Help,
    Info,
}

#[derive(Debug)]
/// Formatting and location data for a diagnostic for either emission to a console/terminal, or for serialization in a
/// language server.
struct DiagReport {
    span: Span,
    is_underlined: bool,
    msg: String,
}

impl Spanning for DiagReport {
    fn span(&self) -> Span {
        self.span
    }
}

/// Creates a new `DiagBuilder` around a diagnostic error.
pub fn error(kind: Error, at: impl Spanning) -> DiagBuilder {
    DiagBuilder {
        kind: DiagKind::Error(kind),
        span: at.span(),
        is_underlined: true,
        related: None,
        msg: String::new(),
    }
}

/// Creates a new `DiagBuilder` around a diagnostic warning.
pub fn warning(kind: Warning, at: impl Spanning) -> DiagBuilder {
    DiagBuilder {
        kind: DiagKind::Warning(kind),
        span: at.span(),
        is_underlined: true,
        related: None,
        msg: String::new(),
    }
}

/// Creates a new `DiagBuilder` around a diagnostic help message.
pub fn help(at: impl Spanning) -> DiagBuilder {
    DiagBuilder {
        kind: DiagKind::Help,
        span: at.span(),
        is_underlined: true,
        related: None,
        msg: String::new(),
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// MARK: Diagnostic
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(Debug)]
/// Contains information about a problem in some source code. Includes a location and formatting data (`report`), as
/// well as severity and issue data (`kind`) and an optional related diagnostic to emitted beside this one (`related`).
///
/// Multiple diagnostics can be chained together like a linked list using the `related` field.
pub struct Diagnostic {
    kind: DiagKind,
    report: DiagReport,
    related: Option<Box<Diagnostic>>,
}

impl Diagnostic {
    /// Emits the diagnostic by writing into the provided buffer.
    pub fn emit<W: io::Write>(&self, writer: &mut W) -> io::Result<()> {
        write!(writer, "{:#?}", self)
    }
}

#[cfg(test)]
impl Diagnostic {
    pub fn error_kind(&self) -> &Error {
        match &self.kind {
            DiagKind::Error(e) => e,
            _ => panic!("tried to get error kind of diagnostic but it was not an error."),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// MARK: DiagBuilder
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

/// Interface for building diagnostics. Callees use `error` or `warning` free functions to produce a `DiagBuilder` that
/// wraps a `DiagKind` and has default initialized fields.
///
/// Use `::build` to convert the builder into a valid `Diagnostic`.
pub struct DiagBuilder {
    /* Diagnostic fields */
    kind: DiagKind,
    related: Option<Box<Diagnostic>>,
    /* DiagReport fields */
    span: Span,
    msg: String,
    is_underlined: bool,
}

impl DiagBuilder {
    /// Sets the message of the `DiagReport` of the diagnostic.
    pub fn msg(mut self, msg: impl Into<String>) -> Self {
        self.msg = msg.into();
        self
    }

    /// Removes the underline from the formatting of the diagnostic.
    pub fn no_underline(mut self) -> Self {
        self.is_underlined = false;
        self
    }

    /// Attaches another diagnostic to this diagnostic via the `related` field.
    pub fn attach(mut self, other: Diagnostic) -> Self {
        self.related = Some(Box::new(other));
        self
    }

    /// Converts this builder into a `Diagnostic`, consuming the builder in the process.
    pub fn build(mut self) -> Diagnostic {
        Diagnostic {
            kind: self.kind,
            report: DiagReport {
                span: self.span,
                is_underlined: self.is_underlined,
                msg: self.msg,
            },
            related: self.related,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// MARK: Errors
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(Debug, PartialEq, Eq)]
/// All diagnostic error issue variants. All `Error` are capable of aborting compilation.
pub enum Error {
    /* Scanner */
    InvalidCharacter,
    UnterminatedString,
    UnterminatedComment,
    EmbeddedNUL,

    /* Parser */
    ExpectedPrimary,
    ExpectedSemicolon,
    InvalidExpressionStatement,
    UnexpectedToken,
}

impl Error {
    pub fn at(self, span: impl Spanning) -> DiagBuilder {
        DiagBuilder {
            kind: DiagKind::Error(self),
            span: span.span(),
            is_underlined: true,
            related: None,
            msg: String::new(),
        }
    }

    fn info(&self) -> (&'static str, &'static str) {
        match self {
            Self::InvalidCharacter => ("Invalid Character", "E1001"),
            Self::UnterminatedString => ("Unterminated String", "E1002"),
            Self::UnterminatedComment => ("Unterminated Comment", "E1003"),
            Self::EmbeddedNUL => ("Found embedded NUL", "E1004"),
            Self::ExpectedPrimary => ("Expected Primary", "E2001"),
            Self::InvalidExpressionStatement => ("Invalid Expression Statement", "E2002"),
            Self::ExpectedSemicolon => ("Expected Semicolon", "E2003"),
            Self::UnexpectedToken => ("Unexpected Token", "E2004"),
        }
    }
}

impl DiagKindInfo for Error {
    fn name(&self) -> &'static str {
        self.info().0
    }

    fn code(&self) -> &'static str {
        self.info().1
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// MARK: Warnings
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[derive(Debug)]
/// All diagnostic warning issue variants.
pub enum Warning {
    LossyCast,
}

impl Warning {
    fn info(&self) -> (&'static str, &'static str) {
        match self {
            Self::LossyCast => ("Lossy Cast", "W4003"),
        }
    }
}

impl DiagKindInfo for Warning {
    fn name(&self) -> &'static str {
        self.info().0
    }

    fn code(&self) -> &'static str {
        self.info().1
    }
}
