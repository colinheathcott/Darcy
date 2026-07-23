use crate::{
    arena::Handle,
    core::{
        diagnostic::{Diagnostic, Error, error},
        source::{Source, Sources, Span},
    },
    parse::token::{Token, TokenKind},
};
use std::str;
use std::todo;
use unicode_ident::{is_xid_continue, is_xid_start};

// TokenKind alias
use TokenKind as Tk;

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// MARK: Scanner
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

pub struct Scanner<'src> {
    src: Handle<Source>,
    bytes: &'src [u8],
    offset: usize,
}

impl<'src> Scanner<'src> {
    /// Creates a new scanner for the given source.
    pub fn new(src: Handle<Source>, sources: &'src Sources) -> Self {
        let bytes = sources[src].bytes();
        Self {
            src,
            bytes,
            offset: 0,
        }
    }

    /// Scans until a token is found while accumulating diagnostics in the `diags` buffer.
    pub fn next(&mut self, diags: &mut Vec<Diagnostic>) -> Token {
        loop {
            match self.scan() {
                Ok(token) => return token,
                Err(diag) => {
                    diags.push(diag);
                    continue;
                }
            }
        }
    }

    /// Returns `true` of the current byte is `0`.
    /// 
    /// Note that embedded NULs are checked for prior to source creation.
    fn is_at_end(&mut self) -> bool {
        self.byte_at(0) == 0
    }
}

impl Scanner<'_> {
    /// Returns `true` if the next byte(s) are valid unicode XID start.
    fn is_ident_start(&self) -> Option<char> {
        if self.byte_at(0).is_ascii_alphabetic() {
            Some(self.byte_at(0) as char)
        } else if is_xid_start(self.current_char()) {
            Some(self.current_char())
        } else {
            None
        }
    }

    /// Returns `true` if the next byte(s) are valid unicode XID contrinue.
    fn is_ident_continue(&self) -> Option<char> {
        if self.byte_at(0).is_ascii_alphanumeric() {
            Some(self.byte_at(0) as char)
        } else if is_xid_continue(self.current_char()) {
            Some(self.current_char())
        } else {
            None
        }
    }

    /// Returns the byte `lookahead` bytes ahead of the current offset.
    ///
    /// Returns `0` when the requested position is at or beyond the end of the input. Embedded NUL bytes (`0x00`) are
    /// not permitted in source text and are rejected at time of source creation.
    fn byte_at(&self, lookahead: usize) -> u8 {
        if self.offset + lookahead >= self.bytes.len() {
            return 0;
        }
        self.bytes[self.offset + lookahead]
    }

    /// Returns the Unicode scalar value at `offset`.
    fn current_char(&self) -> char {
        str::from_utf8(&self.bytes[self.offset..])
            .expect("Source should be valid UTF-8!")
            .chars()
            .next()
            .unwrap_or('\0')
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// MARK: Scanning
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

impl Scanner<'_> {
    /// Attempts to scan the next token and returns it if successful. Returns a diagnostic if the scanner ran into
    /// problem in the source code.
    fn scan(&mut self) -> Result<Token, Diagnostic> {
        self.skip_unused()?;

        // Return EOF token when at end of stream.
        if self.is_at_end() {
            return Ok(Token {
                kind: Tk::Eof,
                span: Span::new(self.src, self.offset, self.offset),
            });
        }

        // Scan for identifiers and keywords
        if let Some(char) = self.is_ident_start() {
            return Ok(self.scan_ident_or_keyword(char));
        }

        // Scan for numeric (integer or float)
        if self.byte_at(0).is_ascii_digit() {
            return Ok(self.scan_numeric());
        }

        // Scan for string literals
        if self.byte_at(0) == b'"' {
            return self.scan_string();
        }

        // Scan operators and return if valid
        if let Some(token) = self.scan_operator() {
            self.offset += token.span.len();
            return Ok(token);
        }

        // ERROR: InvalidCharacter
        // This character is invalid/unrecognized
        let ch = self.current_char();
        let span = Span::new(self.src, self.offset, self.offset + 1);

        // Advance for next pass
        self.offset += ch.len_utf8();

        Err(error(Error::InvalidCharacter, span)
            .msg(format!("Unrecognized character in source code: `{}`", ch))
            .build())
    }

    /// Returns an operator `Token` if it finds one, otherwise returns `None`.
    fn scan_operator(&mut self) -> Option<Token> {
        let start = self.offset;
        let mut len = 1;

        let c0 = self.byte_at(0);
        let c1 = self.byte_at(1);

        let mut kind: Option<Tk>;

        // Look for triples first
        kind = match (c0, c1, self.byte_at(2)) {
            (b'>', b'>', b'=') => {
                len = 3;
                Some(Tk::GtGtEq)
            }
            (b'<', b'<', b'=') => {
                len = 3;
                Some(Tk::LtLtEq)
            }
            _ => None,
        };

        // Early return if we found a triple
        if let Some(k) = kind {
            return Some(Token {
                kind: k,
                span: Span::from_len(self.src, start, len),
            });
        }

        // Look for doubles and singles
        kind = match (c0, c1) {
            // Doubles
            (b'+', b'=') => {
                len = 2;
                Some(Tk::PlusEq)
            }
            (b'-', b'=') => {
                len = 2;
                Some(Tk::MinusEq)
            }
            (b'*', b'=') => {
                len = 2;
                Some(Tk::StarEq)
            }
            (b'/', b'=') => {
                len = 2;
                Some(Tk::SlashEq)
            }
            (b'%', b'=') => {
                len = 2;
                Some(Tk::ModEq)
            }
            (b'-', b'>') => {
                len = 2;
                Some(Tk::Arrow)
            }
            (b'&', b'&') => {
                len = 2;
                Some(Tk::AndAnd)
            }
            (b'|', b'|') => {
                len = 2;
                Some(Tk::BarBar)
            }
            (b'=', b'=') => {
                len = 2;
                Some(Tk::EqEq)
            }
            (b'!', b'=') => {
                len = 2;
                Some(Tk::BangEq)
            }
            (b'<', b'=') => {
                len = 2;
                Some(Tk::LtEq)
            }
            (b'>', b'=') => {
                len = 2;
                Some(Tk::GtEq)
            }
            // Singles
            (b'+', _) => Some(Tk::Plus),
            (b'-', _) => Some(Tk::Minus),
            (b'*', _) => Some(Tk::Star),
            (b'/', _) => Some(Tk::Slash),
            (b'%', _) => Some(Tk::Mod),
            (b'<', _) => Some(Tk::Lt),
            (b'>', _) => Some(Tk::Gt),
            (b'!', _) => Some(Tk::Bang),
            (b'=', _) => Some(Tk::Eq),
            (b'&', _) => Some(Tk::And),
            (b'|', _) => Some(Tk::Bar),
            (b'.', _) => Some(Tk::Dot),
            (b',', _) => Some(Tk::Comma),
            (b':', _) => Some(Tk::Colon),
            (b';', _) => Some(Tk::Semicolon),
            (b'?', _) => Some(Tk::QMark),
            (b'(', _) => Some(Tk::LPar),
            (b')', _) => Some(Tk::RPar),
            (b'[', _) => Some(Tk::LBrac),
            (b']', _) => Some(Tk::RBrac),
            (b'{', _) => Some(Tk::LCurl),
            (b'}', _) => Some(Tk::RCurl),
            _ => None,
        };

        // Construct a token IF we found a valid kind, otherwise it will remain `None`
        kind.map(|k| Token {
            kind: k,
            span: Span::from_len(self.src, start, len),
        })
    }

    /// Scans a series of identifier-valid bytes. Will match the lexeme to a keyword and if no keyword is found, will
    /// return an identifier.
    fn scan_ident_or_keyword(&mut self, initial_char: char) -> Token {
        let start = self.offset;
        self.offset += initial_char.len_utf8();

        // Consume entire identifier
        while let Some(char) = self.is_ident_continue() {
            self.offset += char.len_utf8();
        }

        let span = Span::new(self.src, start, self.offset);
        let bytes = &self.bytes[span.as_range()];

        // Match bytes to keywords
        let kind = match bytes {
            b"if" => Tk::If,
            b"else" => Tk::Else,
            b"for" => Tk::For,
            b"while" => Tk::While,
            b"return" => Tk::Return,
            b"break" => Tk::Break,
            b"continue" => Tk::Continue,
            _ => Tk::Ident,
        };

        Token { kind, span }
    }

    /// Scans a numeric token, either float or integer.
    /// TODO: implement hex, binary, octal, and scientific notation numeric literals.
    fn scan_numeric(&mut self) -> Token {
        let start = self.offset;
        let mut kind = Tk::Integer;

        // Consume entire numeric token
        loop {
            let next_byte = self.byte_at(1);

            if next_byte == b'.' && kind == Tk::Float {
                // This dot should be its own token -- break here
                break;
            }

            if next_byte == b'.' {
                // Change type to float
                kind = Tk::Float;
            } else if !next_byte.is_ascii_digit() {
                // No longer scanning a numeric
                break;
            }

            self.offset += 1;
        }

        self.offset += 1;
        let span = Span::new(self.src, start, self.offset);

        Token { kind, span }
    }

    /// Attempts to scan a string literal. Will error if the string literal has no closing `"`.
    /// TODO: implement string literal interpolation?
    fn scan_string(&mut self) -> Result<Token, Diagnostic> {
        let start = self.offset;

        // Consume initial `"`
        self.offset += 1;

        loop {
            let byte = self.byte_at(0);

            if byte == b'"' {
                break;
            }

            if byte == 0 {
                // ERROR: UnterminatedString
                // Emit a diagnostic if this string is missing a delimiter.
                let span = Span::new(self.src, start, start);
                return Err(error(Error::UnterminatedString, span)
                    .msg("This string is missing a closing `\"`.")
                    .build());
            }

            self.offset += 1;
        }

        self.offset += 1;
        let span = Span::new(self.src, start, self.offset);

        Ok(Token {
            kind: Tk::String,
            span,
        })
    }

    /// Skips whitespace characters, including newlines, tabs, carriage returns, and spaces.
    fn skip_whitespace(&mut self) {
        loop {
            match self.byte_at(0) {
                b' ' | b'\r' | b'\n' | b'\t' => self.offset += 1,
                _ => break,
            }
        }
    }

    /// Skips comments that start on this line.
    fn skip_comments(&mut self) -> Result<(), Diagnostic> {
        match (self.byte_at(0), self.byte_at(1)) {
            // Consume line comments through end of this line
            (b'/', b'/') => {
                while !matches!(self.byte_at(0), b'\n' | 0) {
                    self.offset += 1;
                }
            }
            // Consume block comments
            (b'/', b'*') => {
                let comment_start = self.offset;

                loop {
                    match (self.byte_at(0), self.byte_at(1)) {
                        (b'*', b'/') => {
                            // Consume the closing characters and then exit
                            self.offset += 2;
                            break;
                        }
                        (0, _) => {
                            let span = Span::new(self.src, comment_start, comment_start);
                            return Err(error(Error::UnterminatedComment, span)
                                .msg("This comment is missing a closing `*/`.")
                                .build());
                        }
                        _ => self.offset += 1,
                    }
                }
            }
            _ => {}
        }

        Ok(())
    }

    /// Skips all comments and whitespace until an actual character is reached.
    fn skip_unused(&mut self) -> Result<(), Diagnostic> {
        loop {
            self.skip_whitespace();

            match (self.byte_at(0), self.byte_at(1)) {
                (b'/', b'/') | (b'/', b'*') => self.skip_comments()?,
                _ => break,
            }
        }

        Ok(())
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////
// MARK: Tests
////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

#[cfg(test)]
mod tests {
    use super::*;
    use std::{assert_eq, path::Path};

    /// Takes a source code string and the `Sources` struct and produces a list of tokens and list of diagnostics.
    fn scan(sources: &mut Sources, str: &'static str) -> (Vec<Token>, Vec<Diagnostic>) {
        let src = sources.new_source_from_data(str, Path::new("test"));
        let mut scanner = Scanner::new(src, sources);

        let mut tokens = vec![];
        let mut diags = vec![];

        let mut is_at_end = false;
        while !is_at_end {
            match scanner.scan() {
                Ok(token) => {
                    is_at_end = token.kind == Tk::Eof;
                    tokens.push(token);
                }
                Err(diag) => diags.push(diag),
            }
        }

        (tokens, diags)
    }

    #[test]
    fn scans_single_character_operators() {
        let mut sources = Sources::default();
        let (tokens, diags) = scan(&mut sources, "+-*/%<>=!&|.,:;()[]{}");

        let kinds: Vec<_> = tokens.iter().map(|t| t.kind).collect();

        assert_eq!(
            kinds,
            vec![
                Tk::Plus,
                Tk::Minus,
                Tk::Star,
                Tk::Slash,
                Tk::Mod,
                Tk::Lt,
                Tk::GtEq,
                Tk::Bang,
                Tk::And,
                Tk::Bar,
                Tk::Dot,
                Tk::Comma,
                Tk::Colon,
                Tk::Semicolon,
                Tk::LPar,
                Tk::RPar,
                Tk::LBrac,
                Tk::RBrac,
                Tk::LCurl,
                Tk::RCurl,
                Tk::Eof,
            ]
        );

        assert!(diags.is_empty());
    }

    #[test]
    fn scans_multi_character_operators() {
        let mut sources = Sources::default();
        let (tokens, diags) = scan(&mut sources, "+= -= *= /= %= == != <= >= && || -> <<= >>=");

        let kinds: Vec<_> = tokens.iter().map(|t| t.kind).collect();

        assert_eq!(
            kinds,
            vec![
                Tk::PlusEq,
                Tk::MinusEq,
                Tk::StarEq,
                Tk::SlashEq,
                Tk::ModEq,
                Tk::EqEq,
                Tk::BangEq,
                Tk::LtEq,
                Tk::GtEq,
                Tk::AndAnd,
                Tk::BarBar,
                Tk::Arrow,
                Tk::LtLtEq,
                Tk::GtGtEq,
                Tk::Eof,
            ]
        );

        eprintln!("{:#?}", diags);
        assert!(diags.is_empty());
    }

    #[test]
    fn scans_identifiers() {
        let mut sources = Sources::default();
        let (tokens, _) = scan(&mut sources, "foo bar baz123");

        let kinds: Vec<_> = tokens.iter().map(|t| t.kind).collect();

        assert_eq!(kinds, vec![Tk::Ident, Tk::Ident, Tk::Ident, Tk::Eof]);
    }

    #[test]
    fn scans_keywords() {
        let mut sources = Sources::default();
        let (tokens, _) = scan(&mut sources, "if else for while return break continue");

        let kinds: Vec<_> = tokens.iter().map(|t| t.kind).collect();

        assert_eq!(
            kinds,
            vec![
                Tk::If,
                Tk::Else,
                Tk::For,
                Tk::While,
                Tk::Return,
                Tk::Break,
                Tk::Continue,
                Tk::Eof,
            ]
        );
    }

    #[test]
    fn keywords_do_not_match_prefixes() {
        let mut sources = Sources::default();
        let (tokens, _) = scan(&mut sources, "ifx else_ returnValue");

        let kinds: Vec<_> = tokens.iter().map(|t| t.kind).collect();

        assert_eq!(kinds, vec![Tk::Ident, Tk::Ident, Tk::Ident, Tk::Eof,]);
    }

    #[test]
    fn scans_numbers() {
        let mut sources = Sources::default();
        let (tokens, _) = scan(&mut sources, "0 42 3.14");

        let kinds: Vec<_> = tokens.iter().map(|t| t.kind).collect();

        assert_eq!(kinds, vec![Tk::Integer, Tk::Integer, Tk::Float, Tk::Eof,]);
    }

    #[test]
    fn float_followed_by_dot() {
        let mut sources = Sources::default();
        let (tokens, _) = scan(&mut sources, "1.2.");

        let kinds: Vec<_> = tokens.iter().map(|t| t.kind).collect();

        assert_eq!(kinds, vec![Tk::Float, Tk::Dot, Tk::Eof,]);
    }

    #[test]
    fn scans_string() {
        let mut sources = Sources::default();
        let (tokens, diags) = scan(&mut sources, "\"hello\"");

        assert_eq!(tokens[0].kind, Tk::String);
        assert_eq!(tokens[1].kind, Tk::Eof);
        assert!(diags.is_empty());
    }

    #[test]
    fn unterminated_string_reports_error() {
        let mut sources = Sources::default();
        let (tokens, diags) = scan(&mut sources, "\"hello");

        assert_eq!(tokens.last().unwrap().kind, Tk::Eof);
        assert_eq!(diags.len(), 1);
        assert_eq!(*diags[0].error_kind(), Error::UnterminatedString);
    }

    #[test]
    fn invalid_character_reports_error() {
        let mut sources = Sources::default();
        let (tokens, diags) = scan(&mut sources, "@");

        assert_eq!(tokens.last().unwrap().kind, Tk::Eof);
        assert_eq!(diags.len(), 1);
        assert_eq!(*diags[0].error_kind(), Error::InvalidCharacter);
    }

    #[test]
    fn scans_unicode_identifier() {
        let mut sources = Sources::default();
        let (tokens, diags) = scan(&mut sources, "π");

        assert_eq!(tokens[0].kind, Tk::Ident);
        assert_eq!(tokens[1].kind, Tk::Eof);
        assert!(diags.is_empty());
    }

    #[test]
    fn adjacent_tokens() {
        let mut sources = Sources::default();
        let (tokens, _) = scan(&mut sources, "foo=42+bar");

        let kinds: Vec<_> = tokens.iter().map(|t| t.kind).collect();

        assert_eq!(
            kinds,
            vec![Tk::Ident, Tk::Eq, Tk::Integer, Tk::Plus, Tk::Ident, Tk::Eof,]
        );
    }

    #[test]
    fn empty_source() {
        let mut sources = Sources::default();
        let (tokens, diags) = scan(&mut sources, "");

        assert_eq!(tokens.len(), 1);
        assert_eq!(tokens[0].kind, Tk::Eof);
        assert!(diags.is_empty());
    }
}
