use std::{env::args, fs};

mod ast;
mod functions;
mod lexi;
mod llvm;
mod parse;

fn main() -> Result<(), String> {
    let Some(src) = args().nth(1) else {
        return Err("pass in the c sharapa source file".into());
    };

    let source_content = match fs::File::open(&src) {
        Ok(s) => s,
        Err(e) => {
            return Err(format!(
                "something went wrong while reading the file, here's why: {e}"
            ));
        }
    };

    let lexi = lexi::Lexier::new(source_content);

    let tokens = lexi.tokenize();

    let ast = ast::Ast::from_tokens(tokens);
    let mut parser = parse::Parser::default();

    parser.analyze(&ast)?;
    let parsed_ast = parser.parse(&ast)?;

    llvm::run_from_parsed_ast(parsed_ast, src).unwrap();

    Ok(())
}
