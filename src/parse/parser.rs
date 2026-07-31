use core::str;
use std::todo;

use crate::{
    arena::Handle,
    ast::{
        Ast,
        expr::{self, Expr},
        stmt::{self, Stmt},
    },
    core::{
        diagnostic::{Diagnostic, Error, error, help},
        operator::Operator,
        source::{Source, Sources, Span},
        symbol::Symbols,
    },
    parse::{scanner::Scanner, token::Token},
};

// Aliases
use crate::parse::token::TokenKind as Tk;
use expr::ExprKind as Ek;
use stmt::StmtKind as Sk;

struct ParseResult {
    pub ast: Ast,
    pub symbols: Symbols,
    pub diags: Vec<Diagnostic>,
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// MARK: Parser
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

struct Parser<'src> {
    src: Handle<Source>,
    sources: &'src Sources,
    symbols: Symbols,
    ast: Ast,
    diags: Vec<Diagnostic>,
    scanner: Scanner<'src>,
    tk0: Token,
    tk1: Token,
}

impl<'src> Parser<'src> {
    // Creates a new parser for the given source and initializes all the fields.
    fn new(src: Handle<Source>, sources: &'src Sources) -> Self {
        let mut scanner = Scanner::new(src, sources);
        let mut diags = vec![];

        let tk0 = scanner.next(&mut diags);
        let tk1 = scanner.next(&mut diags);

        let symbols = Symbols::default();
        let ast = Ast::new();

        Self {
            src,
            sources,
            symbols,
            ast,
            diags,
            scanner,
            tk0,
            tk1,
        }
    }

    /// Consumes the parser and extracts all parser-created objects to return them, including the AST,
    /// the `Symbols` map, and a vector of diagnostics.
    fn result(self) -> ParseResult {
        ParseResult {
            ast: self.ast,
            symbols: self.symbols,
            diags: self.diags,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// MARK: Utilities
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

impl Parser<'_> {
    /// Returns the current token without advancing.
    fn current_tok(&self) -> Token {
        self.tk0
    }

    /// Returns the current token and advances by one.
    fn next_tok(&mut self) -> Token {
        let tok = self.tk0;
        self.tk0 = self.tk1;
        self.tk1 = self.scanner.next(&mut self.diags);
        tok
    }

    /// Returns the next token without advancing.
    fn peek_tok(&self) -> Token {
        self.tk1
    }

    /// Returns `true` if the parser's token(s) is/are EoF.
    fn is_at_end(&self) -> bool {
        self.tk0.kind == Tk::Eof
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// MARK: Expressions
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

impl Parser<'_> {
    fn prefix_op(&mut self) -> Option<Operator> {
        let op = match self.current_tok().kind {
            Tk::Star => Operator::Deref,
            Tk::Bang => Operator::Not,
            _ => return None,
        };

        self.next_tok();
        Some(op)
    }

    fn postfix_op(&mut self) -> Option<Operator> {
        let op = match self.current_tok().kind {
            Tk::QMark => Operator::Nullable,
            _ => return None,
        };

        self.next_tok();
        Some(op)
    }
}

impl Parser<'_> {
    /// Parses an expression by starting at the top of the recursive call stack.
    fn parse_expr(&mut self) -> Result<Handle<Expr>, Diagnostic> {
        self.parse_expr_assign()
    }

    // MARK: : Primary
    /// Parses a primary expression, e.g.
    /// - integer
    /// - float
    /// - string
    /// - identifier
    /// - boolean literal
    ///
    /// Will error if no primary expression is found.
    fn parse_expr_primary(&mut self) -> Result<Handle<Expr>, Diagnostic> {
        let tok = self.next_tok();

        match &tok.kind {
            Tk::Integer => {
                let bytes = tok
                    .span
                    .bytes(self.sources)
                    .expect("scanner produced invalid span!");
                let str = str::from_utf8(bytes)
                    .expect("scanner produces non-UTF8 byte span for integer!");
                let value: i64 = str
                    .parse()
                    .expect("scanner produced invalid integer literal!");

                // Allocate and return
                Ok(self.ast.expr(Ek::Integer(value), tok))
            }
            Tk::Float => {
                let bytes = tok
                    .span
                    .bytes(self.sources)
                    .expect("scanner produced invalid span!");
                let str =
                    str::from_utf8(bytes).expect("scanner produces non-UTF8 byte span for float!");
                let value: f64 = str
                    .parse()
                    .expect("scanner produced invalid float literal!");

                // Allocate and return
                Ok(self.ast.expr(Ek::Float(value), tok))
            }
            Tk::String => {
                // Remove the leading and trailing quotes
                let content_span = Span::new(self.src, tok.span.lo() + 1, tok.span.hi() - 1);

                // Convert to string
                let bytes = content_span
                    .bytes(self.sources)
                    .expect("scanner produced invalid span!");
                let string = str::from_utf8(bytes)
                    .expect("scanner produces non-UTF8 byte span for float!")
                    .to_string();

                // Allocate and return
                Ok(self.ast.expr(Ek::String(string), tok))
            }
            Tk::Ident => {
                let bytes = tok
                    .span
                    .bytes(self.sources)
                    .expect("scanner produced invalid span!");

                // Create new symbol
                let sym = self.symbols.insert(bytes);

                // Allocate and return
                Ok(self.ast.expr(Ek::Ident(sym), tok))
            }
            Tk::True => Ok(self.ast.expr(Ek::Boolean(true), tok)),
            Tk::False => Ok(self.ast.expr(Ek::Boolean(false), tok)),
            _ => {
                let bytes = tok
                    .span
                    .bytes(self.sources)
                    .expect("scanner produced invalid span!");
                let str =
                    str::from_utf8(bytes).expect("scanner produces non-UTF8 byte span for float!");

                // ERROR: ExpectedPrimary
                Err(error(Error::ExpectedPrimary, tok)
                    .msg(format!(
                        "Expected primary expression, got `{}` instead!",
                        str
                    ))
                    .build())
            }
        }
    }

    // MARK: : Postfix
    /// Parses a postfix expression, capable of parsing chained prostfix expressions.
    /// (e.g.) `x??` becomes `((x?)?)`
    fn parse_expr_postfix(&mut self) -> Result<Handle<Expr>, Diagnostic> {
        let mut expr = self.parse_expr_primary()?;

        loop {
            let start = self.current_tok();

            let op = match self.postfix_op() {
                Some(op) => op,
                None => break,
            };

            let span = start.span.union(self.ast[expr].span);

            // Allocate expr
            expr = self
                .ast
                .expr(Ek::Postfix(expr::ExprUnary { operand: expr, op }), span);
        }

        Ok(expr)
    }

    // MARK: : Prefix
    /// Parses a prefix expression, capable of parsing chained prefix expressions.
    /// (e.g.) `!*x` becomes `!(*x)`
    fn parse_expr_prefix(&mut self) -> Result<Handle<Expr>, Diagnostic> {
        let start = self.current_tok();

        let op = match self.prefix_op() {
            Some(op) => op,
            None => return self.parse_expr_postfix(),
        };

        let operand = self.parse_expr_prefix()?;
        let span = start.span.union(self.ast[operand].span);

        Ok(self
            .ast
            .expr(Ek::Prefix(expr::ExprUnary { operand, op }), span))
    }

    // MARK: : Factor
    /// Parses a multiplicative level operation `*`, `/`.
    fn parse_expr_factor(&mut self) -> Result<Handle<Expr>, Diagnostic> {
        let mut expr = self.parse_expr_prefix()?;

        loop {
            let op = match self.current_tok().kind {
                Tk::Star => Operator::Mul,
                Tk::Slash => Operator::Div,
                _ => break,
            };

            self.next_tok();
            let rhs = self.parse_expr_prefix()?;
            let span = self.ast[expr].span.union(self.ast[rhs].span);

            expr = self
                .ast
                .expr(Ek::Binary(expr::ExprBinary { lhs: expr, rhs, op }), span);
        }

        Ok(expr)
    }

    // MARK: : Term
    /// Parses an additive level operation `+`, `-`.
    fn parse_expr_term(&mut self) -> Result<Handle<Expr>, Diagnostic> {
        let mut expr = self.parse_expr_factor()?;

        loop {
            let op = match self.current_tok().kind {
                Tk::Plus => Operator::Add,
                Tk::Minus => Operator::Sub,
                _ => break,
            };

            self.next_tok();
            let rhs = self.parse_expr_factor()?;
            let span = self.ast[expr].span.union(self.ast[rhs].span);

            expr = self
                .ast
                .expr(Ek::Binary(expr::ExprBinary { lhs: expr, rhs, op }), span);
        }

        Ok(expr)
    }

    // MARK: : Cmp
    /// Parses a single comparison operation `<`, `<=`, `>`, `>=`.
    ///
    /// Chained comparisons are disallowed via this parser.
    /// - `a < b < c` is invalid syntax
    fn parse_expr_cmp(&mut self) -> Result<Handle<Expr>, Diagnostic> {
        let mut expr = self.parse_expr_term()?;

        // Match a comparison operator
        let op = match self.current_tok().kind {
            Tk::Lt => Operator::Lt,
            Tk::LtEq => Operator::Le,
            Tk::Gt => Operator::Gt,
            Tk::GtEq => Operator::Ge,
            _ => return Ok(expr),
        };

        self.next_tok();
        let rhs = self.parse_expr_term()?;
        let span = self.ast[expr].span.union(self.ast[rhs].span);

        expr = self
            .ast
            .expr(Ek::Binary(expr::ExprBinary { lhs: expr, rhs, op }), span);

        Ok(expr)
    }

    // MARK: : Eq
    /// Parses an equality level operation `==`, `!=`.
    ///
    /// Chained equality level operations are allowed.
    /// - `a == b == c` becomes `(a == b) == c`, so it's just comparison booleans. The type checker will
    /// catch cases where `c` (and any that come after `c`) are not booleans themselves. **From the parser's
    /// perspective, this is 100% valid syntax**.
    fn parse_expr_eq(&mut self) -> Result<Handle<Expr>, Diagnostic> {
        let mut expr = self.parse_expr_cmp()?;

        loop {
            let op = match self.current_tok().kind {
                Tk::BangEq => Operator::Neq,
                Tk::EqEq => Operator::Eq,
                _ => break,
            };

            self.next_tok();
            let rhs = self.parse_expr_cmp()?;
            let span = self.ast[expr].span.union(self.ast[rhs].span);

            expr = self
                .ast
                .expr(Ek::Binary(expr::ExprBinary { lhs: expr, rhs, op }), span);
        }

        Ok(expr)
    }

    // MARK: : And
    /// Parses logical and, including chained `&&`s.
    fn parse_expr_and(&mut self) -> Result<Handle<Expr>, Diagnostic> {
        let mut expr = self.parse_expr_eq()?;

        loop {
            // Escape if not `&&`
            if self.current_tok().kind != Tk::AndAnd {
                break;
            }

            self.next_tok();
            let rhs = self.parse_expr_eq()?;
            let span = self.ast[expr].span.union(self.ast[rhs].span);

            expr = self.ast.expr(
                Ek::Binary(expr::ExprBinary {
                    lhs: expr,
                    rhs,
                    op: Operator::And,
                }),
                span,
            );
        }

        Ok(expr)
    }

    // MARK: : Or
    /// Parses logical or, including chained `||`s.
    fn parse_expr_or(&mut self) -> Result<Handle<Expr>, Diagnostic> {
        let mut expr = self.parse_expr_and()?;

        loop {
            // Escape if not `||`
            if self.current_tok().kind != Tk::BarBar {
                break;
            }

            self.next_tok();
            let rhs = self.parse_expr_and()?;
            let span = self.ast[expr].span.union(self.ast[rhs].span);

            expr = self.ast.expr(
                Ek::Binary(expr::ExprBinary {
                    lhs: expr,
                    rhs,
                    op: Operator::Or,
                }),
                span,
            );
        }

        Ok(expr)
    }

    // MARK: : Assign
    /// Parses assignment operations as `ExprBinary`.
    fn parse_expr_assign(&mut self) -> Result<Handle<Expr>, Diagnostic> {
        let mut expr = self.parse_expr_or()?;

        // Match an assignment operator
        let op = match self.current_tok().kind {
            Tk::Eq => Operator::Assign,
            Tk::PlusEq => Operator::AddAssign,
            Tk::MinusEq => Operator::SubAssign,
            Tk::StarEq => Operator::MulAssign,
            Tk::SlashEq => Operator::DivAssign,
            Tk::ModEq => Operator::ModAssign,
            _ => return Ok(expr),
        };

        self.next_tok();
        let rhs = self.parse_expr_or()?;
        let span = self.ast[expr].span.union(self.ast[rhs].span);

        expr = self
            .ast
            .expr(Ek::Binary(expr::ExprBinary { lhs: expr, rhs, op }), span);

        Ok(expr)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// MARK: Statements
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

//
// Statement utility functions
//
impl Parser<'_> {
    /// Determines if the next few tokens code for a variable binding. Will consume and enforce syntax rules.
    /// If this returns `Ok(true)`, the parser will have `tk0` pointing to `Colon`.
    fn is_variable_binding(&mut self) -> Result<bool, Diagnostic> {
        match (self.current_tok().kind, self.peek_tok().kind) {
            (Tk::Mut, Tk::Ident) => {
                self.next_tok();
                self.next_tok();

                if self.current_tok().kind != Tk::Colon {
                    return Err(Error::UnexpectedToken
                        .at(self.current_tok().span)
                        .msg(format!(
                            "Expected `:` (or `:=`) after variable binding, got `{}` instead.",
                            self.current_tok().kind
                        ))
                        .build());
                }

                Ok(true)
            }
            (Tk::Mut, _) => {
                self.next_tok();
                let violating_tok = self.current_tok();
                Err(Error::UnexpectedToken
                    .at(violating_tok.span)
                    .msg(format!(
                        "Expected identifier after `mut` to create a variable binding, got `{}` instead.",
                        violating_tok.kind)
                    )
                    .build())
            }
            (Tk::Ident, Tk::Colon) => {
                self.next_tok();
                Ok(true)
            }
            _ => Ok(false),
        }
    }
}

impl Parser<'_> {
    fn parse_stmt(&mut self) -> Result<Handle<Stmt>, Diagnostic> {
        let current_tok = self.current_tok();

        let maybe_stmt = match current_tok.kind {
            _ => self.parse_stmt_expr(),
        };

        // Get the statement
        let stmt = match maybe_stmt {
            Ok(stmt) => stmt,
            Err(diag) => todo!(),
        };

        // Terminate statement with semicolon
        if self.current_tok().kind != Tk::Semicolon {
            let expected_span = self.current_tok().span;
            let stmt_span = self.ast[stmt].span;

            // ERROR: ExpectedSemicolon
            // Highlights both the missing semicolon and the statement it's missing from.
            return Err(error(Error::ExpectedSemicolon, expected_span)
                .msg("Expected a semicolon here.")
                .attach(
                    help(stmt_span)
                        .msg("Statement is missing a semicolon.")
                        .build(),
                )
                .build());
        }

        // Consume the semicolon
        self.next_tok();

        // Return the statement
        Ok(stmt)
    }

    fn parse_stmt_expr(&mut self) -> Result<Handle<Stmt>, Diagnostic> {
        let expr = self.parse_expr()?;
        let span = self.ast[expr].span;

        match &self.ast[expr].kind {
            Ek::Binary(binary_expr) => {
                if !binary_expr.op.is_assign() {
                    // ERROR: InvalidExpressionStatement
                    // Only effectful expressions can become statements on their own.
                    Err(Error::InvalidExpressionStatement
                        .at(span)
                        .msg("This expression cannot exist on its own outside of a statement.")
                        .build())
                } else {
                    Ok(self.ast.stmt(Sk::Expr(expr), span))
                }
            }
            // ERROR: InvalidExpressionStatement
            // Only effectful expressions can become statements on their own.
            _ => Err(error(Error::InvalidExpressionStatement, span)
                .msg("This expression cannot exist on its own outside of a statement.")
                .build()),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// MARK: Tests (Expr)
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[cfg(test)]
mod expr_tests {
    use super::*;
    use std::path::Path;

    fn parse(str: &'static str, sources: &mut Sources) -> (ParseResult, Vec<Handle<Expr>>) {
        let src = sources.new_source_from_data(str, Path::new("test"));
        let mut parser = Parser::new(src, sources);

        let mut diags = vec![];
        let mut exprs = vec![];

        while !parser.is_at_end() {
            match parser.parse_expr() {
                Ok(expr) => exprs.push(expr),
                Err(diag) => diags.push(diag),
            }
        }

        let mut result = parser.result();
        result.diags = diags;

        (result, exprs)
    }

    //
    // MARK: : (T) Primaries
    //

    #[test]
    fn parses_integer_literal() {
        let mut sources = Sources::default();
        let (result, exprs) = parse("123", &mut sources);

        assert!(result.diags.is_empty());
        assert_eq!(exprs.len(), 1);

        match &result.ast[exprs[0]].kind {
            Ek::Integer(123) => {}
            other => panic!("expected integer literal, got {:?}", other),
        }
    }

    #[test]
    fn parses_float_literal() {
        let mut sources = Sources::default();
        let (result, exprs) = parse("3.14", &mut sources);

        assert!(result.diags.is_empty());

        match &result.ast[exprs[0]].kind {
            Ek::Float(v) => assert_eq!(*v, 3.14),
            other => panic!("expected float, got {:?}", other),
        }
    }

    #[test]
    fn parses_boolean_literals() {
        let mut sources = Sources::default();
        let (result, exprs) = parse("true false", &mut sources);

        assert!(result.diags.is_empty());
        assert_eq!(exprs.len(), 2);

        matches!(&result.ast[exprs[0]].kind, Ek::Boolean(true));
        matches!(&result.ast[exprs[1]].kind, Ek::Boolean(false));
    }

    #[test]
    fn parses_string_literal() {
        let mut sources = Sources::default();
        let (result, exprs) = parse("\"hello\"", &mut sources);

        assert!(result.diags.is_empty());

        match &result.ast[exprs[0]].kind {
            Ek::String(s) => assert_eq!(s, "hello"),
            other => panic!("expected string, got {:?}", other),
        }
    }

    #[test]
    fn parses_identifier() {
        let mut sources = Sources::default();
        let (result, exprs) = parse("abc", &mut sources);

        assert!(result.diags.is_empty());

        match &result.ast[exprs[0]].kind {
            Ek::Ident(sym) => {
                let bytes = result.symbols.get(*sym);
                assert_eq!(bytes, b"abc");
            }
            other => panic!("expected identifier, got {:?}", other),
        }
    }

    //
    // MARK: : (T) Prefix
    //

    #[test]
    fn parses_prefix_chain() {
        let mut sources = Sources::default();
        let (result, exprs) = parse("!!x", &mut sources);

        assert!(result.diags.is_empty());

        let outer = exprs[0];

        let inner = match &result.ast[outer].kind {
            Ek::Prefix(u) => {
                assert_eq!(u.op, Operator::Not);
                u.operand
            }
            other => panic!("{:?}", other),
        };

        match &result.ast[inner].kind {
            Ek::Prefix(u) => assert_eq!(u.op, Operator::Not),
            other => panic!("{:?}", other),
        }
    }

    //
    // MARK: : (T) Postfix
    //

    #[test]
    fn parses_postfix_chain() {
        let mut sources = Sources::default();
        let (result, exprs) = parse("x???", &mut sources);

        assert!(result.diags.is_empty());

        let mut node = exprs[0];

        for _ in 0..3 {
            node = match &result.ast[node].kind {
                Ek::Postfix(u) => {
                    assert_eq!(u.op, Operator::Nullable);
                    u.operand
                }
                other => panic!("{:?}", other),
            };
        }

        matches!(&result.ast[node].kind, Ek::Ident(_));
    }

    //
    // MARK: : (T) Left Assoc
    //

    #[test]
    fn multiplication_is_left_associative() {
        let mut sources = Sources::default();
        let (result, exprs) = parse("a*b*c", &mut sources);

        let root = exprs[0];

        let lhs = match &result.ast[root].kind {
            Ek::Binary(b) => {
                assert_eq!(b.op, Operator::Mul);
                b.lhs
            }
            other => panic!("{:?}", other),
        };

        match &result.ast[lhs].kind {
            Ek::Binary(b) => assert_eq!(b.op, Operator::Mul),
            other => panic!("expected left-associated multiplication, got {:?}", other),
        }
    }

    #[test]
    fn addition_is_left_associative() {
        let mut sources = Sources::default();
        let (result, exprs) = parse("a+b+c", &mut sources);

        let root = exprs[0];

        let lhs = match &result.ast[root].kind {
            Ek::Binary(b) => {
                assert_eq!(b.op, Operator::Add);
                b.lhs
            }
            other => panic!("{:?}", other),
        };

        matches!(&result.ast[lhs].kind, Ek::Binary(_));
    }

    //
    // MARK: : (T) Precedence
    //

    #[test]
    fn multiplication_binds_tighter_than_addition() {
        let mut sources = Sources::default();
        let (result, exprs) = parse("a+b*c", &mut sources);

        match &result.ast[exprs[0]].kind {
            Ek::Binary(b) => {
                assert_eq!(b.op, Operator::Add);

                match &result.ast[b.rhs].kind {
                    Ek::Binary(rhs) => assert_eq!(rhs.op, Operator::Mul),
                    other => panic!("{:?}", other),
                }
            }
            other => panic!("{:?}", other),
        }
    }

    #[test]
    fn and_binds_tighter_than_or() {
        let mut sources = Sources::default();
        let (result, exprs) = parse("a || b && c", &mut sources);

        match &result.ast[exprs[0]].kind {
            Ek::Binary(or) => {
                assert_eq!(or.op, Operator::Or);

                match &result.ast[or.rhs].kind {
                    Ek::Binary(and) => assert_eq!(and.op, Operator::And),
                    other => panic!("{:?}", other),
                }
            }
            other => panic!("{:?}", other),
        }
    }

    #[test]
    fn prefix_binds_less_tightly_than_postfix() {
        let mut sources = Sources::default();
        let (result, exprs) = parse("!x?", &mut sources);

        match &result.ast[exprs[0]].kind {
            Ek::Prefix(p) => {
                assert_eq!(p.op, Operator::Not);

                match &result.ast[p.operand].kind {
                    Ek::Postfix(post) => {
                        assert_eq!(post.op, Operator::Nullable);
                    }
                    other => panic!("{:?}", other),
                }
            }
            other => panic!("{:?}", other),
        }
    }

    //
    // MARK: : (T) Comparisons
    //

    #[test]
    fn parses_single_comparison() {
        let mut sources = Sources::default();
        let (result, exprs) = parse("a < b", &mut sources);

        assert!(result.diags.is_empty());

        match &result.ast[exprs[0]].kind {
            Ek::Binary(b) => assert_eq!(b.op, Operator::Lt),
            other => panic!("{:?}", other),
        }
    }

    //
    // MARK: : (T) Assign
    //

    #[test]
    fn parses_assign() {
        let mut sources = Sources::default();
        let (result, exprs) = parse("x = 5", &mut sources);

        assert!(result.diags.is_empty());

        match &result.ast[exprs[0]].kind {
            Ek::Binary(b) => assert_eq!(b.op, Operator::Assign),
            other => panic!("{:?}", other),
        }
    }
}
