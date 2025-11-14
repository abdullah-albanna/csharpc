#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    DataType(DataType),
    Ident(String),
    Value { data_type: DataType, value: String },
    Module(String),
    Function(String),
    Symbol(Symbol),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Symbol {
    Semicolon,
    Dot,
    OpenParanthisis,
    CloseParanthisis,
    Comma,
    Equal,
    Add,
    Sub,
    Mult,
    Div,
}

impl TryFrom<char> for Symbol {
    type Error = String;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Self::Dot),
            '(' => Ok(Self::OpenParanthisis),
            ')' => Ok(Self::CloseParanthisis),
            ';' => Ok(Self::Semicolon),
            ',' => Ok(Self::Comma),
            '=' => Ok(Self::Equal),
            '*' => Ok(Self::Mult),
            '+' => Ok(Self::Add),
            '-' => Ok(Self::Sub),
            '/' => Ok(Self::Div),
            unknown => Err(format!("`{unknown}` symbol is not yet supported")),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DataType {
    Int,
    String,
}

impl TryFrom<&str> for DataType {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "int" => Ok(Self::Int),
            "string" => Ok(Self::String),
            unknown => Err(format!("`{unknown}` datatype is not yet supported")),
        }
    }
}
