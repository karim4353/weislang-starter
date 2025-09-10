use crate::ast::*; use anyhow::{Result, bail};
use std::collections::HashMap;
pub struct TypeChecker { funcs: HashMap<String, Function> }
impl TypeChecker {
    pub fn new() -> Self { Self { funcs: HashMap::new() } }
    pub fn check(&mut self, prog: &Program) -> Result<()> {
        for f in &prog.functions { self.funcs.insert(f.name.clone(), f.clone()); }
        Ok(())
    }
}
