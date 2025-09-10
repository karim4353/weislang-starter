use std::env;
use std::fs;
fn main() {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("init") => { let tpl = "[package]\nname = \"mycrate\"\nversion = \"0.1.0\"\n"; let _ = fs::write("weis.toml", tpl); println!("created weis.toml"); }
        _ => println!("weispm <init|build|publish>"),
    }
}
