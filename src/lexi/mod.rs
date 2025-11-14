use std::{
    fs::File,
    io::{BufRead, BufReader},
};

pub mod token;
pub use token::DataType;
pub use token::Symbol;
pub use token::Token;

pub struct Lexier {
    buf: BufReader<File>,
}

impl Lexier {
    pub fn new(src: File) -> Lexier {
        Lexier {
            buf: BufReader::new(src),
        }
    }

    fn tokenize_line(line: &str) -> Vec<Token> {
        let mut chars = line.chars().peekable();

        let mut current = String::new();

        let mut line_tokens = Vec::new();

        while let Some(&c) = chars.peek() {
            match c {
                ' ' | '\t' | '\n' => {
                    chars.next();
                }

                // the start of a string
                '"' => {
                    chars.next();

                    current.clear();

                    while let Some(&c) = chars.peek() {
                        // the end of a string
                        if c == '"' {
                            // to skip the '"'
                            chars.next();
                            break;
                        } else {
                            current.push(c);
                            chars.next();
                        }
                    }

                    line_tokens.push(Token::Value {
                        data_type: DataType::String,
                        value: current.clone(),
                    });
                }

                'a'..='z' | 'A'..='Z' | '_' => {
                    current.clear();

                    while let Some(&c) = chars.peek() {
                        if c.is_alphabetic() || c == '_' {
                            current.push(c);
                            chars.next();
                        } else {
                            break;
                        }
                    }

                    let token = {
                        if let Ok(d) = DataType::try_from(current.as_str()) {
                            Token::DataType(d)
                        } else {
                            let c = chars.peek().expect("expected a symbol");

                            // match on the next thing, if it's a ., then it's probably a module,
                            // if it's a '(' then it's probably a function,
                            // if nothing, or just spaces then maybe it's a variable
                            match &c {
                                '.' => Token::Module(current.clone()),
                                '(' => Token::Function(current.clone()),
                                ' ' | '\t' | '\n' | ')' | ',' => Token::Ident(current.clone()),
                                _ => panic!("not sure what's going on"),
                            }
                        }
                    };

                    line_tokens.push(token);
                }

                '0'..='9' => {
                    current.clear();

                    while let Some(&c) = chars.peek() {
                        if c.is_ascii_digit() {
                            current.push(c);
                            chars.next();
                        } else {
                            break;
                        }
                    }

                    line_tokens.push(Token::Value {
                        data_type: DataType::Int,
                        value: current.clone(),
                    });
                }

                '(' | ')' | '.' | ';' | ',' | '=' | '+' | '-' | '*' | '/' => {
                    line_tokens.push(Token::Symbol(
                        Symbol::try_from(c).expect("you didn't handle the rest of the symbols"),
                    ));
                    chars.next();
                }

                _ => {
                    eprintln!("Warning: Unknown character '{c}'");
                    chars.next();
                }
            }
        }

        line_tokens
    }

    pub fn tokenize(self) -> Vec<Vec<Token>> {
        let source_lines = self.buf.lines();

        let mut tokens = Vec::new();

        for line in source_lines {
            let line = line.expect("unable to read the line");

            let lines_tokens = Self::tokenize_line(&line);

            if !lines_tokens.is_empty() {
                tokens.push(lines_tokens);
            }
        }

        tokens
    }
}
