use crate::ast::*;
use anyhow::{Result, bail};
#[derive(Debug, Clone)]
pub enum Value { Zahl(i64) }
impl std::fmt::Display for Value { fn fmt(&self, f:&mut std::fmt::Formatter) -> std::fmt::Result { match self { Value::Zahl(n) => write!(f, "{}", n) } } }
pub struct Interpreter;
impl Interpreter {
    pub fn new() -> Self { Interpreter }
    pub fn eval_program(&mut self, prog: &Program) -> Result<Value> {
        let main = prog.functions.iter().find(|f| f.name == "main").ok_or_else(|| anyhow::anyhow!("no main"))?;
        // naive: look for a return statement with a numeric literal
        for s in &main.body {
            if let Stmt::Return(Expr::Number(n)) = s { return Ok(Value::Zahl(*n)); }
        }
        Ok(Value::Zahl(0))
    }
    pub fn eval_expr(&mut self, _e: &Expr) -> Result<Value> { bail!("expr eval not implemented in stub") }
}
