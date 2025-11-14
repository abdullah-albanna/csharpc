use std::{
    env::args,
    fs,
    io::{BufRead, BufReader},
    ops::Index,
};

use inkwell::context::Context;

use crate::llvm::Codegen;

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

    let mut lexi = lexi::Lexier::new(source_content);

    let tokens = lexi.tokenize();

    let ast = ast::Ast::from_tokens(tokens);
    let mut parser = parse::Parser::default();

    parser.analyze(&ast)?;
    let parsed_ast = parser.parse(&ast)?;

    llvm::run_from_parsed_ast(parsed_ast, src).unwrap();

    //
    // let mut assembled_lines = Vec::<Assembled>::new();
    //
    // for (line_number, line) in source_content.lines().enumerate() {
    //     let line = line.expect("was not able to read the line");
    //     let trimmed_line = line.trim();
    //
    //     if trimmed_line.is_empty() {
    //         continue;
    //     }
    //
    //     let cs_line = parse::parse(&line, line_number + 1)?;
    //
    //     let assembly_part = convert::assembly(cs_line);
    //
    //     assembled_lines.push(assembly_part);
    // }
    //
    // convert::collect_to_assembly_file(&assembled_lines);

    Ok(())
}
