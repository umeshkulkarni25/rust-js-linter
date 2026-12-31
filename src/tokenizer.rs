#[derive(Debug, PartialEq, Copy, Clone)]
pub enum TokenKind {
    Identifier,
    Keyword,
    Punctuator,
    Number,
    String,
    TemplateLiteral,
    Regexe,
    Skip,
}

#[derive(Debug, PartialEq)]
pub struct Token<'a> {
    pub value: &'a str,
    pub kind: TokenKind,
}
#[derive(Debug, PartialEq)]
enum State {
    Empty,
    Accumulating { start: usize, kind: TokenKind },
    Complete { start: usize, kind: TokenKind },
    Escape { start: usize },
}

#[derive(Debug, PartialEq)]
pub enum TokenizeError {
    UnexpectedChar { character: char, offset: usize },
    UnterminatedString { offset: usize },
}

pub fn tokenize<'a>(content: &'a str) -> Result<Vec<Token<'a>>, TokenizeError> {
    let mut tokens: Vec<Token<'a>> = vec![];
    let mut state = State::Empty;

    for (i, ch) in content.char_indices() {
        match state {
            State::Escape { start } => {
                state = State::Accumulating {
                    start,
                    kind: TokenKind::String,
                };
            }

            State::Accumulating { start, kind } => {
                if ch == '\\' && kind == TokenKind::String {
                    state = State::Escape { start }
                } else if !can_continue(&ch, &kind) {
                    tokens.push(Token {
                        value: &content[start..i],
                        kind,
                    });

                    state = State::Empty;
                } else if ch == '"' && kind == TokenKind::String {
                    state = State::Complete { start, kind }
                }
            }

            State::Complete { start, kind } => {
                tokens.push(Token {
                    value: &content[start..i],
                    kind,
                });

                state = State::Empty;
            }

            _ => {}
        }

        if State::Empty == state {
            match find_token_kind(&ch) {
                Some(tk) => match tk {
                    TokenKind::Skip => {}
                    _ => state = State::Accumulating { start: i, kind: tk },
                },
                None => {
                    return Err(TokenizeError::UnexpectedChar {
                        character: ch,
                        offset: i,
                    });
                }
            }
        }
    }

    match state {
        State::Accumulating { start, kind } => {
            if kind == TokenKind::String {
                return Err(TokenizeError::UnterminatedString { offset: start });
            } else {
                tokens.push(Token {
                    value: &content[start..],
                    kind,
                });
            }
        }

        State::Complete { start, kind } => {
            tokens.push(Token {
                value: &content[start..],
                kind,
            });
        }

        State::Escape { start } => {
            return Err(TokenizeError::UnterminatedString { offset: start });
        }

        _ => {}
    };
    Ok(tokens)
}

fn find_token_kind(&c: &char) -> Option<TokenKind> {
    if c == '_' || c == '$' || c.is_alphabetic() {
        return Some(TokenKind::Identifier);
    } else if c.is_whitespace() {
        return Some(TokenKind::Skip);
    } else if matches!(c, '.' | '(' | ')' | '{' | '}' | '[' | ']' | ';' | ',') {
        return Some(TokenKind::Punctuator);
    } else if c == '"' {
        return Some(TokenKind::String);
    }
    None
}

fn can_continue(&c: &char, token_kind: &TokenKind) -> bool {
    match token_kind {
        TokenKind::Identifier => c == '_' || c == '$' || c.is_alphanumeric(),
        TokenKind::String => true,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizes_identifers_correctly() {
        let content = "console";
        let tokens = tokenize(content).unwrap();

        let expected_tokens: Vec<Token> = vec![Token {
            value: "console",
            kind: TokenKind::Identifier,
        }];

        assert_eq!(tokens, expected_tokens)
    }

    #[test]
    fn skips_spaces_and_continues() {
        let content = "a b";
        let tokens = tokenize(content).unwrap();

        let expected_tokens: Vec<Token> = vec![
            Token {
                value: "a",
                kind: TokenKind::Identifier,
            },
            Token {
                value: "b",
                kind: TokenKind::Identifier,
            },
        ];

        assert_eq!(tokens, expected_tokens)
    }
    #[test]
    fn throws_error_on_invalid_token() {
        let content = "a # b";
        let err = tokenize(content).unwrap_err();

        assert_eq!(
            err,
            TokenizeError::UnexpectedChar {
                character: '#',
                offset: 2
            }
        )
    }

    #[test]
    fn skips_all_whitespace() {
        let content = "a \n\r\t b";
        let tokens = tokenize(content).unwrap();

        let expected_tokens: Vec<Token> = vec![
            Token {
                value: "a",
                kind: TokenKind::Identifier,
            },
            Token {
                value: "b",
                kind: TokenKind::Identifier,
            },
        ];

        assert_eq!(tokens, expected_tokens);
    }

    #[test]
    fn tokenizes_punctuators_correctly() {
        let content = "console.log()";
        let tokens = tokenize(content).unwrap();

        let expected_tokens: Vec<Token> = vec![
            Token {
                value: "console",
                kind: TokenKind::Identifier,
            },
            Token {
                value: ".",
                kind: TokenKind::Punctuator,
            },
            Token {
                value: "log",
                kind: TokenKind::Identifier,
            },
            Token {
                value: "(",
                kind: TokenKind::Punctuator,
            },
            Token {
                value: ")",
                kind: TokenKind::Punctuator,
            },
        ];

        assert_eq!(tokens, expected_tokens);
    }

    #[test]
    fn tokenizes_separators_and_brackets() {
        let content = "{}[];,";
        let tokens = tokenize(content).unwrap();

        let expected_tokens: Vec<Token> = ["{", "}", "[", "]", ";", ","]
            .into_iter()
            .map(|value| Token {
                value,
                kind: TokenKind::Punctuator,
            })
            .collect();

        assert_eq!(tokens, expected_tokens);
    }

    #[test]
    fn tokenizes_strings_correctly() {
        let content = r#""hi""#;
        let tokens = tokenize(content).unwrap();

        let expected_tokens: Vec<Token> = vec![Token {
            value: r#""hi""#,
            kind: TokenKind::String,
        }];

        assert_eq!(tokens, expected_tokens)
    }

    #[test]
    fn tokenizes_strings_with_spaces() {
        let content = r#""a( b""#;
        let tokens = tokenize(content).unwrap();

        let expected_tokens: Vec<Token> = vec![Token {
            value: r#""a( b""#,
            kind: TokenKind::String,
        }];

        assert_eq!(tokens, expected_tokens)
    }

    #[test]
    fn escaped_quote_does_not_end_string() {
        let content = r#""a\"b""#;
        let tokens = tokenize(content).unwrap();

        let expected_tokens: Vec<Token> = vec![Token {
            value: r#""a\"b""#,
            kind: TokenKind::String,
        }];

        assert_eq!(tokens, expected_tokens);
    }

    #[test]
    fn quote_after_escaped_backslash_ends_string() {
        let content = r#""a\\""#;
        let tokens = tokenize(content).unwrap();

        let expected_tokens: Vec<Token> = vec![Token {
            value: r#""a\\""#,
            kind: TokenKind::String,
        }];

        assert_eq!(tokens, expected_tokens);
    }

    #[test]
    fn throws_error_when_only_closing_quote_is_escaped() {
        let content = r#""a\""#;
        let err = tokenize(content).unwrap_err();

        assert_eq!(err, TokenizeError::UnterminatedString { offset: 0 });
    }

    #[test]
    fn throws_error_when_input_ends_after_backslash() {
        let content = r#""a\"#;
        let err = tokenize(content).unwrap_err();

        assert_eq!(err, TokenizeError::UnterminatedString { offset: 0 });
    }

    #[test]
    fn tokenizes_console_log_correctly() {
        let content = "console.log(\"hi\")";
        let tokens = tokenize(content).unwrap();

        let expected_tokens: Vec<Token> = vec![
            Token {
                value: "console",
                kind: TokenKind::Identifier,
            },
            Token {
                value: ".",
                kind: TokenKind::Punctuator,
            },
            Token {
                value: "log",
                kind: TokenKind::Identifier,
            },
            Token {
                value: "(",
                kind: TokenKind::Punctuator,
            },
            Token {
                value: r#""hi""#,
                kind: TokenKind::String,
            },
            Token {
                value: ")",
                kind: TokenKind::Punctuator,
            },
        ];

        assert_eq!(tokens, expected_tokens);
    }

    #[test]
    fn throws_error_on_unclosed_string() {
        let content = r#""hi"#;

        let err = tokenize(content).unwrap_err();

        assert_eq!(err, TokenizeError::UnterminatedString { offset: 0 });
    }
}
