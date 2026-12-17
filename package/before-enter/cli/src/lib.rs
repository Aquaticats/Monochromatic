//! What:
//! The crate root of the `before-enter` library.
//! Why:
//! Keeping the logic in a library lets tests call it without starting a process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * from './cli.ts';
//! export * from './engine.ts';
//! ```

pub mod cli;
pub mod engine;
pub mod environment;
pub mod notify;
pub mod rule_ast;
pub mod rule_compile;
pub mod rule_parse;
pub mod rule_source;
pub mod shell;
pub mod shell_grammar;
pub mod state;
pub mod template;

pub use cli::run_cli;
