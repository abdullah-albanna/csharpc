
use crate::functions::ConsoleFunction;

const CONSOLE_STR_LEN: usize = "Console".len();

#[derive(Debug)]
pub struct CSLine<'a> {
    pub newline: bool,
    pub msg: &'a str,
    pub line_number: usize
}

pub fn parse(line: &str, line_number: usize) -> Result<CSLine<'_>, String> {
    if !line.ends_with(";") {
        return Err("line doesn't end with a `;`".into());
    }

    if !line.starts_with("Console") {
        return Err("only `Console` is supported for now".into());
    }

    if line.len() > CONSOLE_STR_LEN 
        // right after the `Console` should be a `.`
        &&  line.chars().nth(CONSOLE_STR_LEN).unwrap() != '.'
    {
        return Err("a `.` is needed after the `Console`".into());
    }

    let Some(open_bracket_idx) = line.find('(') else {
        return Err("an opening bracket `(` is missing".into());
    };

    let function_name = &line[CONSOLE_STR_LEN + 1..open_bracket_idx];
    let function = ConsoleFunction::from(function_name);

    match function {
        ConsoleFunction::WriteLine | ConsoleFunction::Write => {

            let function_len = function.function_name().len();

            // the `Console` + function name + both the `(` and the `"`
            let char_next_to_open_bracket = line.chars().nth(CONSOLE_STR_LEN + function_len + 2).unwrap();

            if char_next_to_open_bracket != '"' {
                return Err("a `\"` is required after the open bracket".into());
            }

            let first_quote_idx = line.find('"')
                .ok_or_else(|| "you must start with a '\"'".to_string())?;

            let next_quote_idx = line[first_quote_idx + 1..]
                .find('"')
                .map(|idx| idx + first_quote_idx + 1) 
                .ok_or_else(|| "you must end the '\"' with another one".to_string())?;

            // same as before, plus one to skip the `"` 
            let msg = &line[CONSOLE_STR_LEN + function_len + 3..next_quote_idx];

            Ok(CSLine {
                newline: matches!(function, ConsoleFunction::WriteLine),
                msg,
                line_number

            })

        }

        ConsoleFunction::Unknown(func) => Err(format!("`{func}` is not yet supported"))
    }

}
