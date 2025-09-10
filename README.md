# WeisLang — Starter Repository

![Rust](https://img.shields.io/badge/Rust-Stable-orange.svg)
![License](https://img.shields.io/badge/License-MIT-yellow.svg)

WeisLang is a new systems programming language with German-inspired keywords and syntax, aiming for safety, performance, and modern features like ownership, borrowing, and async support. This starter repository provides a complete, working MVP scaffold in Rust, including a compiler frontend (lexer, parser, AST, semantics), IR, LLVM JIT demo (via Inkwell), and fallback interpreter for CPU-only builds. It uses a Cargo workspace structure with member crates for compiler, runtime, and tools.

## Table of Contents
- [Overview](#overview)
- [Architecture](#architecture)
- [Installation](#installation)
- [Usage](#usage)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [License](#license)

## Overview
This repository scaffolds WeisLang's compiler and tools in Rust stable. Key features:
- **German Keywords**: `funktion`, `wenn`, `sonst`, `klasse`, `zurückgeben`, `versuchen`, `fangen`, `async`, `warten`.
- **Types**: `zahl` (i64), `text` (String), `bool`, `liste` (Vec), `option` (Option), `ergebnis` (Result).
- **MVP Functionality**: Lexer/parser for basic functions, conditionals, arithmetic; simple semantics/type-checking; IR scaffold; LLVM JIT or interpreter fallback.
- **Tools**: CLI (`weisc`), REPL stub, LSP skeleton, package manager stub (`weispm`), formatter stub.
- **Build Modes**: CPU-only (interpreter) by default; optional LLVM/JIT (enable via feature).

See `docs/language-spec.md` for syntax examples and keywords.

## Architecture
High-level data flow:
```
Lexer → Parser → AST → Semantics (type-check) → IR → Codegen (Interpreter or LLVM JIT/AOT)
```
Detailed diagram and notes in `docs/architecture.md`.

## Installation
### Prerequisites
- Rust stable (pinned via `rust-toolchain.toml`).
- For LLVM/JIT: LLVM/Clang dev packages (see commands below).
- No CUDA/GPU required.

Clone the repo:
```bash
git clone <repo-url>
cd weislang-starter
```

Build (CPU-only):
```bash
cargo build --workspace
```

## Usage
### Build & Test (CPU-only)
```bash
cargo build --workspace
cargo test --workspace
```

### Run Example with Interpreter
```bash
cargo run -p compiler -- run examples/factorial.weis
```
Expected output: Program result: 120

### Enable LLVM JIT and Run
Install LLVM (example for Ubuntu):
```bash
sudo apt-get install llvm clang libclang-dev
```
Build and run:
```bash
cargo run -p compiler --features llvm -- run examples/factorial.weis
```

### REPL
```bash
cargo run -p compiler -- repl
```
(Stub: evaluates simple expressions via interpreter.)

### LSP Server
```bash
cargo run -p weis-lsp
```
See `crates/tools/weis-lsp/README.md` for VSCode setup.

### Other Tools
- Formatter: `cargo run -p formatter -- <file>`
- Package Manager: `cargo run -p weispm -- init`

## Roadmap
- MVP: Working parser, semantics, interpreter/JIT for simple functions.
- v0.1: Borrow checker, async runtime.
- v0.5: Package manager, LSP diagnostics.
- v1.0: Full ownership, macros, FFI.
Detailed in `docs/roadmap.md`.

## Contributing
See `CONTRIBUTING.md` for guidelines. Contributions welcome!

## License
MIT License. See [LICENSE](LICENSE) for details.