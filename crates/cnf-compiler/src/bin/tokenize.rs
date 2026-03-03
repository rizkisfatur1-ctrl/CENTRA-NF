// Debug util to print tokens from a file
use std::env;
use std::fs;
use cnf_compiler::lexer::Lexer;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <source.cnf>", args[0]);
        std::process::exit(1);
    }
    let src = fs::read_to_string(&args[1]).expect("failed to read source file");
    let lexer = Lexer::new(&src);
    let tokens = lexer.tokenize();
    for (i, tok) in tokens.iter().enumerate() {
        println!("{}: {:?}", i, tok);
    }
}
