use std::fmt::Display;

pub enum ConsoleFunction {
    WriteLine,
    Write,
}

impl ConsoleFunction {
    #[allow(dead_code)]
    pub fn function_name(&self) -> String {
        self.to_string()
    }
}

impl TryFrom<&str> for ConsoleFunction {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "WriteLine" => Ok(Self::WriteLine),
            "Write" => Ok(Self::Write),
            unknown => Err(format!("`{unknown}` function is not yet supported")),
        }
    }
}

impl Display for ConsoleFunction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::WriteLine => write!(f, "WriteLine"),
            Self::Write => write!(f, "Write"),
        }
    }
}
