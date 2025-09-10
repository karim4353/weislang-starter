use crate::lexer::Token;
use crate::ast::*;
use anyhow::{Result, bail};
pub struct Parser<'a> { tokens: &'a [Token], pos: usize }
impl<'a> Parser<'a> {
    pub fn new(tokens: &'a [Token]) -> Self { Self{ tokens, pos:0 } }
    fn peek(&self) -> &Token { &self.tokens[self.pos] }
    fn bump(&mut self) { if self.pos < self.tokens.len()-1 { self.pos += 1; } }
    pub fn parse_program(&mut self) -> Result<Program> {
        let mut funcs = Vec::new();
        while self.peek() != &Token::EOF {
            funcs.push(self.parse_function()?);
        }
        Ok(Program{ functions: funcs })
    }
    fn parse_function(&mut self) -> Result<Function> {
        match self.peek() { Token::Funktion => self.bump(), _ => bail!("expected funktion") }
        let name = match self.peek() { Token::Ident(s) => { let n = s.clone(); self.bump(); n } _ => bail!("expected name") };
        // skip params & body for brevity
        Ok(Function{name, params:Vec::new(), ret:Type::Zahl, body:Vec::new()})
    }
    pub fn parse_expr(&mut self) -> Result<Expr> { bail!("not implemented in stub") }
}
