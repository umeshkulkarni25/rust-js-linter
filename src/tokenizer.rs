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
}

#[derive(Debug, PartialEq)]
pub enum TokenizeError {
    UnexpectedChar { character: char, offset: usize },
}

pub fn tokenize<'a>(content: &'a str) -> Result<Vec<Token<'a>>, TokenizeError> {
    let mut tokens: Vec<Token<'a>> = vec![];
    let mut state = State::Empty;

    for (i, ch) in content.char_indices() {
        if let State::Accumulating { start, kind } = state
            && !can_continue(&ch, &kind)
        {
            tokens.push(Token {
                value: &content[start..i],
                kind,
            });

            state = State::Empty;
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

    if let State::Accumulating { start, kind } = state {
        tokens.push(Token {
            value: &content[start..],
            kind,
        });
    }

    Ok(tokens)
}

fn find_token_kind(&c: &char) -> Option<TokenKind> {
    if c == '_' || c == '$' || c.is_alphabetic() {
        return Some(TokenKind::Identifier);
    } else if c.is_whitespace() {
        return Some(TokenKind::Skip);
    } else if matches!(c, '.' | '(' | ')') {
        return Some(TokenKind::Punctuator);
    }
    None
}

fn can_continue(&c: &char, token_kind: &TokenKind) -> bool {
    match token_kind {
        TokenKind::Identifier => c == '_' || c == '$' || c.is_alphanumeric(),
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
}
