//! What:
//! Makes the text that reaches a shell prompt safe for the terminal and for that shell.
//! Why:
//! Untrusted text with control characters or shell prompt escapes must show as itself,
//! and each shell needs its own escaping at the point the text is written into its prompt.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `visible_text_for_a_terminal.rs`:
//!   replaces characters a terminal would obey or hide with visible names.
//! - `style_sequence_in_prompt_text.rs`:
//!   finds one ANSI SGR style sequence at the start of text.
//! - `shell_whose_prompt_receives_text.rs`:
//!   names the shells whose prompts can receive the text.
//! - `text_written_into_a_prompt.rs`:
//!   escapes the characters each shell reads as prompt syntax
//!   and marks style sequences as non-printing where the shell needs it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // making_text_safe_for_a_shell_and_a_terminal/index.ts
//! export * from './visible_text_for_a_terminal';
//! export * from './style_sequence_in_prompt_text';
//! export * from './shell_whose_prompt_receives_text';
//! export * from './text_written_into_a_prompt';
//! ```

/// Replaces characters a terminal would obey or hide with visible names.
pub mod visible_text_for_a_terminal;

/// Finds one ANSI SGR style sequence at the start of prompt text.
pub mod style_sequence_in_prompt_text;

/// Names the shells whose prompt can receive the text.
pub mod shell_whose_prompt_receives_text;

/// Encodes text for the prompt of one of those shells.
pub mod text_written_into_a_prompt;
