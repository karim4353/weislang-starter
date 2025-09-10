use std::path::Path;
use anyhow::{Result, Context};
use crate::{lexer::Lexer, parser::Parser, semantics::TypeChecker, interp::Interpreter};
use std::env;

pub struct Cli;
impl Cli {
    pub fn from_args(_args: &[String]) -> Self { Cli }
    pub fn run(&self) -> Result<()> {
        let args: Vec<String> = env::args().collect();
        if args.len() < 2 {
            println!("weisc <command> [file]"); return Ok(());
        }
        match args[1].as_str() {
            "run" => {
                let path = args.get(2).context("missing file")?;
                self.run_file(Path::new(path))
            }
            "repl" => self.repl(),
            _ => { println!("unknown"); Ok(()) }
        }
    }
    fn run_file(&self, path: &Path) -> Result<()> {
        let src = std::fs::read_to_string(path)?;
        let mut lex = Lexer::new(&src);
        let tokens = lex.tokenize()?;
        let mut parser = Parser::new(&tokens);
        let prog = parser.parse_program()?;
        let mut checker = TypeChecker::new();
        checker.check(&prog)?;
        // interpreter fallback
        let mut interp = Interpreter::new();
        let res = interp.eval_program(&prog)?;
        println!("Program result: {}", res);
        Ok(())
    }
    fn repl(&self) -> Result<()> {
        println!("REPL not fully implemented in this stub"); Ok(())
    }
}
