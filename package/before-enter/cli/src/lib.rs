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

/// The text `check` prints for a hook.
pub mod answer;
/// The cli module.
pub mod cli;
/// The engine module.
pub mod engine;
/// The engine_condition module.
pub mod engine_condition;
/// The engine_parallel module.
pub mod engine_parallel;
/// The engine_rules module.
pub mod engine_rules;
/// The environment module.
pub mod environment;
/// The fish here-document masking module.
pub mod fish_heredoc;
/// The hook module.
pub mod hook;
/// The notify module.
pub mod notify;
/// The rule_ast module.
pub mod rule_ast;
/// The rule_ast_condition module.
pub mod rule_ast_condition;
/// The rule_ast_parse module.
pub mod rule_ast_parse;
/// The rule_ast_rule module.
pub mod rule_ast_rule;
/// The rule_compile module.
pub mod rule_compile;
/// The rule_compile_condition module.
pub mod rule_compile_condition;
/// The rule_compile_cycles module.
pub mod rule_compile_cycles;
/// The rule_compile_register module.
pub mod rule_compile_register;
/// The rule_compile_report module.
pub mod rule_compile_report;
/// The rule_compile_rules module.
pub mod rule_compile_rules;
/// The rule_compile_strings module.
pub mod rule_compile_strings;
/// The rule_parse module.
pub mod rule_parse;
/// The rule_source module.
pub mod rule_source;
/// The shell module.
pub mod shell;
/// The shell_grammar module.
pub mod shell_grammar;
/// The shell_quoting module.
pub mod shell_quoting;
/// The state module.
pub mod state;
/// The template module.
pub mod template;

/// Imports a dependency this module uses.
pub use cli::run_cli;
