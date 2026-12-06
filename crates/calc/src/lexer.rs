use rust_decimal::Decimal;
use std::str::FromStr;

use crate::error::{CalcError, CalcErrorKind, Span};

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Tok {
    Number(Decimal),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    LParen,
    RParen,
    Comma,
    Equals,
    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Token {
    pub tok: Tok,
    pub span: Span,
}

pub(crate) fn lex(input: &str) -> Result<Vec<Token>, CalcError> {
    let bytes = input.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;

    while i < bytes.len() {
        let ch = bytes[i];
        if ch.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if ch.is_ascii_digit() || ch == b'.' {
            let start = i;
            let mut text = String::new();
            let mut seen_dot = false;
            while i < bytes.len() {
                let c = bytes[i];
                if c.is_ascii_digit() {
                    text.push(c as char);
                    i += 1;
                } else if c == b'_' {
                    i += 1;
                } else if c == b'.' && !seen_dot {
                    seen_dot = true;
                    text.push('.');
                    i += 1;
                } else {
                    break;
                }
            }
            if text.ends_with('.') {
                text.pop();
            }
            if text.is_empty() {
                return Err(CalcError::new(
                    CalcErrorKind::UnexpectedCharacter,
                    "expected a decimal number",
                    Span::new(start, i),
                ));
            }
            let value = Decimal::from_str(&text).map_err(|_| {
                CalcError::new(
                    CalcErrorKind::UnexpectedCharacter,
                    "number is not a valid decimal",
                    Span::new(start, i),
                )
            })?;
            out.push(Token {
                tok: Tok::Number(value),
                span: Span::new(start, i),
            });
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == b'_' {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let name = input[start..i].to_ascii_lowercase();
            out.push(Token {
                tok: Tok::Ident(name),
                span: Span::new(start, i),
            });
            continue;
        }

        let start = i;
        i += 1;
        let tok = match ch {
            b'+' => Tok::Plus,
            b'-' => Tok::Minus,
            b'*' => Tok::Star,
            b'/' => Tok::Slash,
            b'%' => Tok::Percent,
            b'^' => Tok::Caret,
            b'(' => Tok::LParen,
            b')' => Tok::RParen,
            b',' => Tok::Comma,
            b'=' => Tok::Equals,
            _ => {
                return Err(CalcError::new(
                    CalcErrorKind::UnexpectedCharacter,
                    format!("unexpected character '{}'", ch as char),
                    Span::new(start, i),
                ));
            }
        };
        out.push(Token {
            tok,
            span: Span::new(start, i),
        });
    }

    out.push(Token {
        tok: Tok::Eof,
        span: Span::new(bytes.len(), bytes.len()),
    });
    Ok(out)
}
