use crate::{
    functions::ConsoleFunction,
    lexi::{DataType, Symbol, Token},
};

// #[derive(Debug)]
// pub struct Ident {
//     name: String,
//     value: Box<Expr>,
// }

#[derive(Debug, Clone, PartialEq, Hash, Eq)]
pub enum Operation {
    Add,
    Sub,
    Mult,
    Div,
}

impl TryFrom<Symbol> for Operation {
    type Error = String;
    fn try_from(value: Symbol) -> Result<Self, Self::Error> {
        match value {
            Symbol::Add => Ok(Self::Add),
            Symbol::Sub => Ok(Self::Sub),
            Symbol::Mult => Ok(Self::Mult),
            Symbol::Div => Ok(Self::Div),
            unknown => Err(format!("unknown operation `{unknown:?}`")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Hash, Eq)]
pub enum Expr {
    Number(i64),
    Ident(String),
    String(String),
    Binary {
        left: Box<Expr>,
        op: Operation,
        right: Box<Expr>,
    },
}

impl Expr {
    fn from_tokens(tokens: Vec<Token>) -> Expr {
        if tokens.is_empty() {
            panic!("you must provide at least one value for the variable");
        }

        let mut tokens_iter = tokens.into_iter().peekable();

        let first = tokens_iter.next().expect("we already checked");

        if tokens_iter.peek().is_some() {
            let first = Self::from_tokens(vec![first]);
            let Token::Symbol(operate_token) = tokens_iter
                .next()
                .expect("we already checked that there's more")
            else {
                panic!("it must be a symbol")
            };

            let op = Operation::try_from(operate_token).expect("a not supported symbol is used");

            let right = Self::from_tokens(tokens_iter.collect());
            Self::Binary {
                left: Box::new(first),
                op,
                right: Box::new(right),
            }
        } else {
            match first {
                Token::Value { data_type, value } => match data_type {
                    DataType::Int => Expr::Number(value.parse().expect("should be a number")),
                    DataType::String => Expr::String(value),
                },
                Token::Ident(variable) => Expr::Ident(variable),
                _ => panic!("you can only put a value in the function call, or a variable"),
            }
            // let Token::Value { value, data_type } = first else {
            //     panic!("should be a value")
            // };
            //
            // match data_type {
            //     DataType::Int => Expr::Number(value.parse().expect("should be a number")),
            //     DataType::String => Expr::String(value),
            // }
        }
    }
}

#[derive(Debug, Clone)]
pub enum Item {
    Local {
        name: String,
        data_type: DataType,
        value: Expr,
    },
    Print {
        newline: bool,
        msg: Expr,
    },
}

#[derive(Debug, Clone)]
pub struct Ast {
    pub items: Vec<Item>,
}

impl Ast {
    fn from_line_tokens(tokens: Vec<Token>) -> Item {
        if tokens.is_empty() {
            panic!("the tokens is empty")
        }

        let mut tokens_iter = tokens.into_iter();

        let first = tokens_iter.next().expect("shouldn't panic");

        match first {
            Token::DataType(data_type) => {
                let Token::Ident(name) = tokens_iter
                    .next()
                    .expect("you must specify a name for the variable")
                else {
                    panic!("you must specify a variable name after the data type");
                };

                assert_eq!(
                    tokens_iter
                        .next()
                        .expect("there's no equal sign after the variable name"),
                    Token::Symbol(Symbol::Equal),
                    "expected an equal sign after the variable name"
                );

                let value =
                    tokens_iter.take_while(|t| !matches!(t, Token::Symbol(Symbol::Semicolon)));

                Item::Local {
                    name,
                    data_type,
                    value: Expr::from_tokens(value.collect()),
                }
            }
            Token::Module(modules_name) => {
                if modules_name != "Console" {
                    panic!("`{modules_name}` is not supported yet");
                }

                assert_eq!(
                    tokens_iter.next().expect("expected a dot after the module"),
                    Token::Symbol(Symbol::Dot),
                    "expected a dot after the module"
                );

                let Token::Function(function_name) = tokens_iter
                    .next()
                    .expect("expected something after the `.`")
                else {
                    panic!("expected a function after the dot")
                };
                let console_function = ConsoleFunction::try_from(function_name.as_str())
                    .expect("unsupported console function");

                assert_eq!(
                    tokens_iter
                        .next()
                        .expect("expected an open paranthesis after the function name"),
                    Token::Symbol(Symbol::OpenParanthisis),
                    "expected an open paranthesis after the function name"
                );

                let value_expr = tokens_iter
                    .take_while(|t| !matches!(t, Token::Symbol(Symbol::CloseParanthisis)))
                    .collect::<Vec<_>>();

                let value = Expr::from_tokens(value_expr);

                let newline = matches!(console_function, ConsoleFunction::WriteLine);

                Item::Print {
                    newline,
                    msg: value,
                }
            }
            unknown_token => {
                panic!(
                    "`{unknown_token:?}` is not yet supported, this functionality is not implemented "
                )
            }
        }
    }
    pub fn from_tokens(source_tokens: Vec<Vec<Token>>) -> Ast {
        let mut items = Vec::new();

        for tokens in source_tokens {
            items.push(Self::from_line_tokens(tokens));
        }

        Self { items }
    }
}
