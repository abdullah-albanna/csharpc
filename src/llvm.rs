use std::process::{Command, Stdio};
use std::{collections::HashMap, io::Stdout};

use inkwell::{
    OptimizationLevel,
    builder::Builder,
    context::Context,
    module::Module,
    values::{IntValue, PointerValue},
};

use crate::ast::Ast;
use crate::parse::LLVMAction;

pub struct Codegen<'ctx> {
    pub context: &'ctx Context,
    pub module: Module<'ctx>,
    pub builder: Builder<'ctx>,
    pub variables: HashMap<String, PointerValue<'ctx>>,
}

impl<'ctx> Codegen<'ctx> {
    pub fn new(context: &'ctx Context) -> Self {
        let module = context.create_module("main");
        let builder = context.create_builder();

        Self {
            context,
            module,
            builder,
            variables: HashMap::new(),
        }
    }
}

impl<'ctx> Codegen<'ctx> {
    pub fn build_string_literal(&self, value: &str) -> PointerValue<'ctx> {
        let str_val = self.context.const_string(value.as_bytes(), true);
        let global = self.module.add_global(str_val.get_type(), None, "strlit");

        global.set_initializer(&str_val);
        global.set_constant(true);

        // cast [n x i8]* to i8*
        self.builder
            .build_pointer_cast(
                global.as_pointer_value(),
                self.context.ptr_type(Default::default()),
                "strptr",
            )
            .unwrap()
    }

    pub fn insert_var(&mut self, name: &str, value: &str) {
        let str_ptr = self.build_string_literal(value);
        self.variables.insert(name.into(), str_ptr);
    }

    pub fn load(&self, name: &str) -> &PointerValue<'ctx> {
        self.variables.get(name).expect("variable doesn't exist")
    }

    pub fn emit_syscall_write(&self, buf: PointerValue<'ctx>, len: u64) {
        let i64_ty = self.context.i64_type();
        let void_ty = self.context.void_type();

        let fn_type = void_ty.fn_type(
            &[
                i64_ty.into(), // syscall number
                i64_ty.into(), // fd
                i64_ty.into(), // buf ptr
                i64_ty.into(), // len
            ],
            false,
        );

        let asm_code = "
            syscall
        "
        .to_string();

        let constraints = "{rax},{rdi},{rsi},{rdx}".to_string(); // input registers for the write syscall

        let inline_asm = self.context.create_inline_asm(
            fn_type,
            asm_code,
            constraints,
            true,
            false,
            None,  // dialect: default Intel
            false, // cannot throw
        );

        let params = &[
            i64_ty.const_int(1, false).into(),   // SYS_write
            i64_ty.const_int(1, false).into(),   // stdout
            buf.into(),                          // buffer pointer
            i64_ty.const_int(len, false).into(), // length
        ];

        self.builder
            .build_indirect_call(fn_type, inline_asm, params, "sys_write")
            .unwrap();
    }

    pub fn emit_syscall_exit(&self, exit_code: u64) {
        let i64_ty = self.context.i64_type();
        let void_ty = self.context.void_type();

        let fn_type = void_ty.fn_type(
            &[
                i64_ty.into(), // syscall number
                i64_ty.into(), // exit code number
            ],
            false,
        );

        let asm_code = "
            syscall
        "
        .to_string();

        let constraints = "{rax},{rdi}".to_string(); // input registers for the syscall

        let inline_asm = self.context.create_inline_asm(
            fn_type,
            asm_code,
            constraints,
            true,
            false,
            None,  // dialect: default Intel
            false, // cannot throw
        );

        let params = &[
            i64_ty.const_int(60, false).into(),        // SYS_exit
            i64_ty.const_int(exit_code, false).into(), // exit code
        ];

        self.builder
            .build_indirect_call(fn_type, inline_asm, params, "sys_exit")
            .unwrap();
    }
}

pub fn run_from_parsed_ast(parsed_asts: Vec<LLVMAction>, filename: String) -> Result<(), String> {
    let context = Context::create();
    let mut codegen = Codegen::new(&context);

    let i64_ty = context.i64_type();

    let main_fn_type = i64_ty.fn_type(&[], false);
    let main_fn = codegen.module.add_function("_start", main_fn_type, None);
    let entry = codegen.context.append_basic_block(main_fn, "entry");
    codegen.builder.position_at_end(entry);

    for (i, action) in parsed_asts.iter().enumerate() {
        match action {
            LLVMAction::DefineVar { name, value } => {
                codegen.insert_var(&name, &value);
            }

            LLVMAction::Print { msg, length } => {
                let i = i.to_string();
                codegen.insert_var(&i, &msg);
                let buf = codegen.load(&i);

                // one for the newline
                codegen.emit_syscall_write(*buf, *length + 1);
            }
        }
    }

    // codegen.insert_int("x", 9);

    codegen.emit_syscall_exit(0);

    // 5️⃣ Return 0
    codegen.builder.build_return(Some(&i64_ty.const_zero()));

    compile_asm_and_run(codegen, filename).unwrap();

    Ok(())
}

fn compile_asm_and_run(codegen: Codegen, filename: String) -> Result<(), String> {
    let input_file_base = filename.split('.').next().unwrap();
    let llvm_ir_filename = format!("{input_file_base}.ll");

    codegen.module.print_to_file(&llvm_ir_filename).unwrap();
    // output the assembly
    Command::new("llc")
        .arg("-filetype=asm")
        .arg(&llvm_ir_filename)
        .arg("-o")
        .arg(format!("{}.s", input_file_base))
        .spawn()
        .unwrap()
        .wait()
        .unwrap();

    // compile the assembly
    Command::new("as")
        .arg("-o")
        .arg(format!("{input_file_base}.o"))
        .arg(format!("{input_file_base}.s"))
        .stderr(Stdio::null())
        .spawn()
        .unwrap()
        .wait()
        .unwrap();

    // link it
    Command::new("ld")
        .arg("-o")
        .arg(input_file_base)
        .arg(format!("{input_file_base}.o"))
        .stderr(Stdio::null())
        .spawn()
        .unwrap()
        .wait()
        .unwrap();

    println!();

    // run it
    Command::new(format!("./{input_file_base}"))
        .spawn()
        .unwrap()
        .wait()
        .unwrap();

    Ok(())
}
