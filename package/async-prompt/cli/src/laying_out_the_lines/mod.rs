//! What:
//! Places the prompt's segments into rows that fit the window.
//! Why:
//! A terminal hides or wraps text wider than its window,
//! and the layout keeps whole segments in order and the right-hand group at the right edge.
//! Everything here can be tested without a terminal.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `what_the_layout_takes_and_gives.rs`:
//!   the settings,
//!   segment texts and answer a layout takes and gives.
//! - `visible_width_of_styled_text.rs`:
//!   counts screen columns while skipping style sequences,
//!   and keeps a prefix or suffix whole around them.
//! - `cutting_a_segment.rs`:
//!   cuts a segment or a row wider than the window and marks the cut with `…`.
//! - `laying_out_a_line.rs`:
//!   resolves segment names and places one configured line into rows.
//! - `laying_out_the_prompt.rs`:
//!   lays out every line and cuts the result to a reserved row count.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // laying_out_the_lines/index.ts
//! export * from './what_the_layout_takes_and_gives';
//! export * from './visible_width_of_styled_text';
//! export * from './cutting_a_segment';
//! export * from './laying_out_a_line';
//! export * from './laying_out_the_prompt';
//! ```

/// The settings,
/// segment texts and answer a layout takes and gives.
pub mod what_the_layout_takes_and_gives;

/// Counts columns of styled text and keeps cuts from splitting style sequences.
pub mod visible_width_of_styled_text;

/// Cuts a segment or a row that is wider than the window and marks the cut with `…`.
pub mod cutting_a_segment;

/// Resolves segment names and places one configured line into rows.
pub mod laying_out_a_line;

/// Lays out every configured line and cuts the result to a reserved row count.
pub mod laying_out_the_prompt;
