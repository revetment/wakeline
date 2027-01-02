// Copyright (C) 2026 Revetment
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use super::*;

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub(crate) kind: TokenKind,
    pub(crate) pos: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    LParen,
    RParen,
    LBracket,
    RBracket,
    Colon,
    Ge,
    Le,
    Gt,
    Lt,
    Eq,
    Word(String),
    Phrase(String),
}

pub fn tokenize(input: &str) -> Result<Vec<Token>> {
    let mut tokens = Vec::new();
    let bytes = input.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        let head = input[i..].chars().next().expect("i is within input");
        if head.is_whitespace() {
            i += head.len_utf8();
            continue;
        }
        let ch = bytes[i] as char;
        let start = i;
        match ch {
            '(' => {
                tokens.push(Token {
                    kind: TokenKind::LParen,
                    pos: start,
                });
                i += 1;
            }
            ')' => {
                tokens.push(Token {
                    kind: TokenKind::RParen,
                    pos: start,
                });
                i += 1;
            }
            '[' => {
                tokens.push(Token {
                    kind: TokenKind::LBracket,
                    pos: start,
                });
                i += 1;
            }
            ']' => {
                tokens.push(Token {
                    kind: TokenKind::RBracket,
                    pos: start,
                });
                i += 1;
            }
            ':' => {
                tokens.push(Token {
                    kind: TokenKind::Colon,
                    pos: start,
                });
                i += 1;
            }
            '>' => {
                if i + 1 < bytes.len() && bytes[i + 1] == b'=' {
                    tokens.push(Token {
                        kind: TokenKind::Ge,
                        pos: start,
                    });
                    i += 2;
                } else {
                    tokens.push(Token {
                        kind: TokenKind::Gt,
                        pos: start,
                    });
                    i += 1;
                }
            }
            '<' => {
                if i + 1 < bytes.len() && bytes[i + 1] == b'=' {
                    tokens.push(Token {
                        kind: TokenKind::Le,
                        pos: start,
                    });
                    i += 2;
                } else {
                    tokens.push(Token {
                        kind: TokenKind::Lt,
                        pos: start,
                    });
                    i += 1;
                }
            }
            '=' => {
                tokens.push(Token {
                    kind: TokenKind::Eq,
                    pos: start,
                });
                i += 1;
            }
            '"' => {
                i += 1;
                let mut buf = String::new();
                let mut closed = false;
                while i < input.len() {
                    let rest = &input[i..];
                    let Some(c) = rest.chars().next() else {
                        break;
                    };
                    i += c.len_utf8();
                    if c == '\\' {
                        if let Some(escaped) = input[i..].chars().next() {
                            i += escaped.len_utf8();
                            buf.push(escaped);
                        } else {
                            return Err(WakelineError::QuerySyntax {
                                position: start,
                                reason: "unterminated escape sequence in quoted phrase".to_string(),
                                fix: "Close the quoted string with '\"'.".to_string(),
                            });
                        }
                    } else if c == '"' {
                        closed = true;
                        break;
                    } else {
                        buf.push(c);
                    }
                }
                if !closed {
                    return Err(WakelineError::QuerySyntax {
                        position: start,
                        reason: "unterminated quoted string".to_string(),
                        fix: "Add a closing '\"' quote.".to_string(),
                    });
                }
                tokens.push(Token {
                    kind: TokenKind::Phrase(buf),
                    pos: start,
                });
            }
            _ => {
                let mut buf = String::new();
                while i < input.len() {
                    let Some(c) = input[i..].chars().next() else {
                        break;
                    };
                    if c.is_whitespace()
                        || matches!(c, '(' | ')' | '[' | ']' | ':' | '>' | '<' | '=' | '"')
                    {
                        break;
                    }
                    buf.push(c);
                    i += c.len_utf8();
                    if i < input.len()
                        && input.as_bytes()[i] == b':'
                        && looks_like_timestamp_prefix(&buf)
                    {
                        buf.push(':');
                        i += 1;
                    }
                }
                if buf.is_empty() {
                    return Err(WakelineError::QuerySyntax {
                        position: start,
                        reason: "unexpected character".to_string(),
                        fix: "Remove the character or replace it with a letter.".to_string(),
                    });
                }
                tokens.push(Token {
                    kind: TokenKind::Word(buf),
                    pos: start,
                });
            }
        }
    }
    Ok(tokens)
}

fn looks_like_timestamp_prefix(s: &str) -> bool {
    s.len() >= 11
        && s.as_bytes()[4] == b'-'
        && s.as_bytes()[7] == b'-'
        && (s.contains('T') || s.contains('t'))
}
