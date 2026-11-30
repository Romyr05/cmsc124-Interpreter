// Framyr as a library. The CLI (main.rs) uses these modules, and the
// playground calls run() through WebAssembly (built with wasm-pack).
mod ast;
mod code_generator;
mod components;
pub mod environment;
pub mod errors;
mod evaluator;
pub mod keyword_list;
mod natives;
pub mod parser;
mod render;
pub mod repl;
pub mod runner;
pub mod scanner;
pub mod token_types;
pub mod tree_printer;

use crate::environment::Environment;
use crate::runner::run_source;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::wasm_bindgen;

// Everything one playground run produced. In JavaScript these are the
// properties result.html, result.output, and result.error (undefined if absent).
#[cfg_attr(target_arch = "wasm32", wasm_bindgen(getter_with_clone))]
pub struct RunResult {
    // the page render() built; None if the program never called render
    pub html: Option<String>,
    // print() lines and top-level element HTML, one per line
    pub output: String,
    // the same message the CLI prints on failure; None if the run succeeded
    pub error: Option<String>,
}

// Run a whole Framyr program with no files and no terminal: output is
// collected and returned instead. Output printed before an error is kept.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub fn run(source: &str) -> RunResult {
    let mut env = Environment::capturing();
    let result = run_source(source, &mut env, 1, false);
    let capture = env.take_capture();
    RunResult {
        html: capture.html,
        output: capture.output,
        error: result.err().map(|error| error.to_string()),
    }
}
