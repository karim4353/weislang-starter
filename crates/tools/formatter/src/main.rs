use std::env; use std::fs;
fn main() {
    let path = env::args().nth(1).unwrap_or("-".into());
    if path == "-" { println!("// no input"); } else { let s = fs::read_to_string(path).unwrap_or_default(); println!("// formatted\n{}", s); }
}
