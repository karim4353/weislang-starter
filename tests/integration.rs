use compiler::lexer::Lexer;
use compiler::parser::Parser;
#[test]
fn parse_sample() {
    let src = "funktion main() -> zahl { zurückgeben 1; }";
    let mut l = Lexer::new(src);
    let tokens = l.tokenize().unwrap();
    let mut p = Parser::new(&tokens);
    let prog = p.parse_program().unwrap();
    assert_eq!(prog.functions.len(), 1);
}
