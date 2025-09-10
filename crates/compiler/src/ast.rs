#[derive(Debug, Clone)]
pub enum Type { Zahl, Text, Bool, Void }
#[derive(Debug, Clone)]
pub enum Expr { Number(i64), Ident(String), BinaryOp{op:String,left:Box<Expr>,right:Box<Expr>}, Call{ name:String, args:Vec<Expr> } }
#[derive(Debug, Clone)]
pub enum Stmt { Expr(Expr), Return(Expr), If{cond:Expr, then_block:Vec<Stmt>, else_block:Vec<Stmt>} }
#[derive(Debug, Clone)]
pub struct Function { pub name:String, pub params:Vec<(String, Type)>, pub ret:Type, pub body:Vec<Stmt> }
#[derive(Debug, Clone)]
pub struct Program { pub functions: Vec<Function> }
