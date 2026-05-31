mod ast;
mod error;
mod lexer;
mod parser;
mod type_checker;

fn main() {
    let path = std::env::args().nth(1).expect("usage: bmtl <file.btml>");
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
            if errs.is_empty() {
                println!("{program:#?}");
            } else {
                for err in errs {
                    eprintln!("{:?}", miette::Report::new(err));
                }
            }
        }
    }
}
