use std::fs;

use crate::parse::CSLine;

#[derive(Debug)]
pub struct Assembled {
    data_section: String,
    start_section: String,
}

pub fn assembly(cs_line: CSLine) -> Assembled {
    let newline = if cs_line.newline { ", 0x0A" } else { "" };

    let data_section = format!(
        r#"
msg{n} db "{m}"{newline}
len{n} equ $ - msg{n}
"#,
        n = cs_line.line_number,
        m = cs_line.msg
    );

    let start_section = format!(
        r#"
mov rax, 1          ; syscall: sys_write
mov rdi, 1          ; file descriptor: stdout
mov rsi, msg{n}        ; pointer to message
mov rdx, len{n}      ; message length
syscall             ; make kernel call
        "#,
        n = cs_line.line_number,
    );

    Assembled {
        data_section,
        start_section,
    }
}

fn push_indented(target: &mut String, content: &str) {
    let prefix = "    ";
    target.push_str(prefix);

    let indented_content: String = content
        .lines()
        .map(|line| format!("{prefix}{}\n", line))
        .collect();

    target.push_str(&indented_content);
}

pub fn collect_to_assembly_file(assembled_lines: &[Assembled]) {
    let mut header = String::from("section .data");
    let mut body = String::from(
        r"
section .text
    global _start

_start:",
    );

    for assembled_line in assembled_lines {
        push_indented(&mut header, &assembled_line.data_section);
        push_indented(&mut body, &assembled_line.start_section);
    }

    body.push_str(
        r"

    mov rax, 60         ; syscall: sys_exit
    xor rdi, rdi        ; status = 0
    syscall
        ",
    );

    println!("{header}");
    println!("{body}");
}
