mod ast;
mod codegen;
mod error;
mod lexer;
mod parser;
mod type_checker;

use inkwell::context::Context;
use inkwell::targets::{
    CodeModel, FileType, InitializationConfig, RelocMode, Target, TargetMachine,
};
use inkwell::OptimizationLevel;
use std::path::Path;
use std::process::Command;

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            eprintln!("usage: bmtl <file.bmtl>");
            std::process::exit(1);
        }
    };
    let src = std::fs::read_to_string(&path).expect("could not read file");
    let tokens = lexer::lex(&src);

    match parser::parse(&path, &src, tokens) {
        Err(errs) => {
            for err in errs {
                eprintln!("{:?}", miette::Report::new(err));
            }
        }
        Ok(program) => {
            let errs = type_checker::validate(&program, &path, &src);
            if !errs.is_empty() {
                for err in errs {
                    eprintln!("{:?}", miette::Report::new(err));
                }
                return;
            }

            let context = Context::create();
            let mut cg = codegen::Codegen::new(&context, "bmtl");
            cg.emit_program(&program);

            eprintln!("IR:\n{}", cg.module.print_to_string().to_string());

            let obj_path = "/tmp/bmtl_out.o";
            let bin_path = Path::new(&path).with_extension("");

            emit_object(&cg.module, obj_path);
            link(obj_path, bin_path.to_str().unwrap());
        }
    }
}

fn emit_object(module: &inkwell::module::Module, out: &str) {
    Target::initialize_native(&InitializationConfig::default()).unwrap();
    let triple = TargetMachine::get_default_triple();
    let target = Target::from_triple(&triple).unwrap();
    let machine = target
        .create_target_machine(
            &triple,
            "generic",
            "",
            OptimizationLevel::Default,
            RelocMode::Default,
            CodeModel::Default,
        )
        .unwrap();
    machine
        .write_to_file(module, FileType::Object, Path::new(out))
        .unwrap();
}

fn link(obj: &str, out: &str) {
    let lib_path = env!("BMTL_STDLIB_LIB");

    let status = Command::new("cc")
        .args([obj, lib_path, "-o", out, "-nostdlib", "-static"])
        .status()
        .expect("linker failed");

    assert!(status.success(), "linking failed");
}
