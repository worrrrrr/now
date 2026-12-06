use rust_decimal::Decimal;

use crate::error::{CalcError, CalcErrorKind, Span};
use crate::lexer::{Tok, Token};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
}

#[derive(Debug, Clone)]
pub(crate) enum Expr {
    Number(Decimal),
    Variable(String),
    Unary {
        neg: bool,
        expr: Box<Expr>,
    },
    Binary {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
        span: Span,
    },
    Percent(Box<Expr>),
    Call {
        name: String,
        span: Span,
        args: Vec<Expr>,
    },
}

pub(crate) fn parse_statement(tokens: Vec<Token>) -> Result<(Option<String>, Expr), CalcError> {
    if tokens.len() >= 3
        && let (Tok::Ident(name), Tok::Equals) = (&tokens[0].tok, &tokens[1].tok)
    {
        let expr = parse_tokens(tokens[2..].to_vec())?;
        return Ok((Some(name.clone()), expr));
    }
    Ok((None, parse_tokens(tokens)?))
}

pub(crate) fn parse_tokens(tokens: Vec<Token>) -> Result<Expr, CalcError> {
    let mut parser = Parser { tokens, pos: 0 };
    let expr = parser.parse_add()?;
    if !matches!(parser.peek().tok, Tok::Eof) {
        let span = parser.peek().span;
        return Err(CalcError::new(
            CalcErrorKind::UnexpectedToken,
            "unexpected token after the expression",
            span,
        ));
    }
    Ok(expr)
}

pub(crate) fn parse_equation(tokens: Vec<Token>) -> Result<(Expr, Expr), CalcError> {
    let mut parser = Parser { tokens, pos: 0 };
    let left = parser.parse_add()?;
    if !matches!(parser.peek().tok, Tok::Equals) {
        let span = parser.peek().span;
        return Err(CalcError::new(
            CalcErrorKind::UnexpectedToken,
            "expected '=' between the two sides",
            span,
        ));
    }
    parser.advance();
    let right = parser.parse_add()?;
    if !matches!(parser.peek().tok, Tok::Eof) {
        let span = parser.peek().span;
        return Err(CalcError::new(
            CalcErrorKind::UnexpectedToken,
            "unexpected token after the equation",
            span,
        ));
    }
    Ok((left, right))
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> &Token {
        &self.tokens[self.pos]
    }

    fn advance(&mut self) -> Token {
        let token = self.tokens[self.pos].clone();
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        token
    }

    fn parse_add(&mut self) -> Result<Expr, CalcError> {
        let mut left = self.parse_mul()?;
        loop {
            let (op, span) = match self.peek().tok {
                Tok::Plus => (BinOp::Add, self.peek().span),
                Tok::Minus => (BinOp::Sub, self.peek().span),
                _ => break,
            };
            self.advance();
            let right = self.parse_mul()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
                span,
            };
        }
        Ok(left)
    }

    fn parse_mul(&mut self) -> Result<Expr, CalcError> {
        let mut left = self.parse_unary()?;
        loop {
            match self.peek().tok {
                Tok::Star | Tok::Slash => {
                    let op = if matches!(self.peek().tok, Tok::Star) {
                        BinOp::Mul
                    } else {
                        BinOp::Div
                    };
                    let span = self.advance().span;
                    let right = self.parse_unary()?;
                    left = Expr::Binary {
                        op,
                        left: Box::new(left),
                        right: Box::new(right),
                        span,
                    };
                }
                Tok::Percent => {
                    let next_starts_primary = self
                        .tokens
                        .get(self.pos + 1)
                        .is_some_and(|t| Self::starts_primary(&t.tok));
                    let span = self.peek().span;
                    self.advance();
                    if next_starts_primary {
                        let right = self.parse_unary()?;
                        left = Expr::Binary {
                            op: BinOp::Mod,
                            left: Box::new(left),
                            right: Box::new(right),
                            span,
                        };
                    } else {
                        left = Expr::Percent(Box::new(left));
                    }
                }
                _ => {
                    if Self::starts_primary(&self.peek().tok) {
                        let span = self.peek().span;
                        let right = self.parse_unary()?;
                        left = Expr::Binary {
                            op: BinOp::Mul,
                            left: Box::new(left),
                            right: Box::new(right),
                            span,
                        };
                    } else {
                        break;
                    }
                }
            }
        }
        Ok(left)
    }

    fn starts_primary(tok: &Tok) -> bool {
        matches!(tok, Tok::Number(_) | Tok::Ident(_) | Tok::LParen)
    }

    fn parse_unary(&mut self) -> Result<Expr, CalcError> {
        match self.peek().tok {
            Tok::Plus => {
                self.advance();
                self.parse_unary()
            }
            Tok::Minus => {
                self.advance();
                Ok(Expr::Unary {
                    neg: true,
                    expr: Box::new(self.parse_unary()?),
                })
            }
            _ => self.parse_power(),
        }
    }

    fn parse_power(&mut self) -> Result<Expr, CalcError> {
        let left = self.parse_primary()?;
        if matches!(self.peek().tok, Tok::Caret) {
            let span = self.advance().span;
            let right = self.parse_unary()?;
            Ok(Expr::Binary {
                op: BinOp::Pow,
                left: Box::new(left),
                right: Box::new(right),
                span,
            })
        } else {
            Ok(left)
        }
    }

    fn parse_primary(&mut self) -> Result<Expr, CalcError> {
        let token = self.peek().clone();
        match token.tok {
            Tok::Number(value) => {
                self.advance();
                Ok(Expr::Number(value))
            }
            Tok::Ident(name) => {
                self.advance();
                if matches!(self.peek().tok, Tok::LParen) {
                    self.advance();
                    let mut args = Vec::new();
                    if !matches!(self.peek().tok, Tok::RParen) {
                        loop {
                            args.push(self.parse_add()?);
                            if matches!(self.peek().tok, Tok::Comma) {
                                self.advance();
                                continue;
                            }
                            break;
                        }
                    }
                    if !matches!(self.peek().tok, Tok::RParen) {
                        return Err(CalcError::new(
                            CalcErrorKind::UnclosedParenthesis,
                            format!("unclosed parenthesis after {name}("),
                            token.span,
                        ));
                    }
                    self.advance();
                    Ok(Expr::Call {
                        name,
                        span: token.span,
                        args,
                    })
                } else {
                    Ok(Expr::Variable(name))
                }
            }
            Tok::LParen => {
                let open = token.span;
                self.advance();
                let inner = self.parse_add()?;
                if !matches!(self.peek().tok, Tok::RParen) {
                    return Err(CalcError::new(
                        CalcErrorKind::UnclosedParenthesis,
                        "unclosed parenthesis",
                        open,
                    ));
                }
                self.advance();
                Ok(inner)
            }
            Tok::Eof => Err(CalcError::new(
                CalcErrorKind::UnexpectedEnd,
                "expression ended early",
                token.span,
            )),
            _ => Err(CalcError::new(
                CalcErrorKind::UnexpectedToken,
                "expected a number, name or parenthesis",
                token.span,
            )),
        }
    }
}
