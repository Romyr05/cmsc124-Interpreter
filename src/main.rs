mod ast;
mod code_generator;
mod components;
mod environment;
mod errors;
mod evaluator;
pub mod keyword_list;
mod natives;
mod parser;
mod render;
mod repl;
mod runner;
mod scanner;
mod token_types;
mod tree_printer;

use crate::environment::Environment;
use crate::errors::CliError;
use crate::parser::Parser;
use crate::runner::run_source;
use crate::scanner::Tokenizer;
use crate::token_types::TokenType;
use crate::tree_printer::print_statement;
use std::{fs, process::ExitCode};

// Stack size of the interpreter thread. Every Framyr call uses several Rust
// stack frames (evaluate -> call -> execute -> evaluate ...), and the default
// 8 MB main-thread stack can run out before the call depth limit (1000) is
// reached. Running out of stack aborts the process with no catchable error,
// so the interpreter runs on a thread with room for the limit to trip first.
const INTERPRETER_STACK_BYTES: usize = 256 * 1024 * 1024;

fn main() -> ExitCode {
    let interpreter = std::thread::Builder::new()
        .stack_size(INTERPRETER_STACK_BYTES)
        .spawn(run_cli)
        .expect("failed to start the interpreter thread");
    // a panic inside the interpreter is a bug; Rust's own exit code for it is 101
    interpreter.join().unwrap_or(ExitCode::from(101))
}

fn run_cli() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();

    let result = match args.get(1).map(|s| s.as_str()) {
        // no command: drop into the interactive REPL
        None => repl::run().map_err(CliError::Io),
        Some("--parse") => match args.get(2) {
            Some(path) => parse_file(path),
            None => Err(CliError::Usage("--parse needs a file".to_string())),
        },
        Some("--eval") => match args.get(2) {
            Some(path) => eval_file(path),
            None => Err(CliError::Usage("--eval needs a file".to_string())),
        },
        Some("--tokenize") => match args.get(2) {
            Some(path) => tokenize_file(path),
            None => Err(CliError::Usage("--tokenize needs a file".to_string())),
        },
        // anything that doesn't start with -- is a file to run
        Some(path) if !path.starts_with("--") => run_file(path),
        Some(other) => Err(CliError::Usage(format!("Unknown command: {}", other))),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}", error);
            ExitCode::from(error.exit_code())
        }
    }
}

// --tokenize: print the scanned tokens
fn tokenize_file(path: &str) -> Result<(), CliError> {
    let source = fs::read_to_string(path)?;
    let (tokens, errors) = Tokenizer::new(&source).scan();

    // For newline token to hide them
    for token in &tokens {
        if token.token_type != TokenType::Newline {
            println!("{:?}", token);
        }
    }
    if !errors.is_empty() {
        let message = errors
            .iter()
            .map(|error| error.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        return Err(CliError::Compile(message));
    }
    Ok(())
}

// --eval: evaluate each expression in the file and print its value, one per line.
// scan, parse, and run are shared with the REPL (runner.rs)
fn eval_file(path: &str) -> Result<(), CliError> {
    let source = fs::read_to_string(path)?;
    // one environment for the whole file; the path is kept for render() output
    let mut env = Environment::for_source(path);
    //true print values since it prints the values
    run_source(&source, &mut env, 1, true)
}

// plain ./run <file>: run the program; only print() and top-level elements produce output,
// bare expression values are discarded
fn run_file(path: &str) -> Result<(), CliError> {
    let source = fs::read_to_string(path)?;
    let mut env = Environment::for_source(path);
    // false print_values since running a file needs a print() statement
    run_source(&source, &mut env, 1, false)
}

// --parse: print the AST tree
fn parse_file(path: &str) -> Result<(), CliError> {
    let source = fs::read_to_string(path)?;
    let (tokens, errors) = Tokenizer::new(&source).scan();

    // a scan error means the tokens are unreliable, so stop before parsing
    if !errors.is_empty() {
        let message = errors
            .iter()
            .map(|error| error.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        return Err(CliError::Compile(message));
    }

    let items = Parser::new(tokens).parse_program().map_err(|errors| {
        CliError::Compile(
            errors
                .iter()
                .map(|error| error.to_string())
                .collect::<Vec<_>>()
                .join("\n"),
        )
    })?;

    // each statement's --parse form lives in tree_printer::print_statement
    for item in &items {
        println!("{}", print_statement(item));
    }
    Ok(())
}
