use thiserror::Error;
#[derive(Debug, Clone, PartialEq)]
pub enum Token { Funktion, Wenn, Sonst, Zurueckgeben, Numero(i64), Ident(String), LParen, RParen, LBrace, RBrace, Comma, Colon, Arrow, Semicolon, OpPlus, OpMinus, OpStar, OpSlash, OpLe, OpLt, OpEq, EOF }
#[derive(Error, Debug)]
pub enum LexError { #[error("Unexpected {0}")] Unexpected(char) }
pub struct Lexer<'a> { src: &'a str, chars: std::str::Chars<'a> }
impl<'a> Lexer<'a> {
    pub fn new(src: &'a str) -> Self { Self{ src, chars: src.chars() } }
    pub fn tokenize(&mut self) -> Result<Vec<Token>, LexError> {
        let mut out = Vec::new();
        while let Some(ch) = self.chars.next() {
            match ch {
                c if c.is_whitespace() => continue,
                '(' => out.push(Token::LParen),
                ')' => out.push(Token::RParen),
                '{' => out.push(Token::LBrace),
                '}' => out.push(Token::RBrace),
                ',' => out.push(Token::Comma),
                ':' => out.push(Token::Colon),
                ';' => out.push(Token::Semicolon),
                '+' => out.push(Token::OpPlus),
                '-' => out.push(Token::OpMinus),
                '*' => out.push(Token::OpStar),
                '/' => out.push(Token::OpSlash),
                '<' => out.push(Token::OpLt),
                '=' => out.push(Token::OpEq),
                c if c.is_ascii_digit() => {
                    let mut s = c.to_string();
                    while let Some(&n) = self.chars.as_str().chars().next() { break; }
                    out.push(Token::Numero(s.parse().unwrap_or(0)))
                }
                c if is_ident_start(c) => {
                    let mut s = c.to_string();
                    while let Some(&_) = self.chars.as_str().chars().next() { break; }
                    // naive: treat everything as Ident
                    if s == "funktion" { out.push(Token::Funktion) } else if s == "wenn" { out.push(Token::Wenn) } else if s == "sonst" { out.push(Token::Sonst) } else if s == "zurückgeben" || s == "zurueckgeben" { out.push(Token::Zurueckgeben) } else { out.push(Token::Ident(s)) }
                }
                other => return Err(LexError::Unexpected(other)),
            }
        }
        out.push(Token::EOF);
        Ok(out)
    }
}
fn is_ident_start(c: char) -> bool { c == '_' || c.is_alphabetic() }
