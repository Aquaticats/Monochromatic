//! What:
//! Places the prompt's segments into rows that fit the window.
//! Why:
//! A terminal hides or wraps text wider than its window,
//! and the layout keeps whole segments in order,
//! wraps any segment wider than the window at its edge,
//! and keeps the right-hand group at the right edge.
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
//!   and wraps styled text into rows without splitting a character or style.
//! - `laying_out_a_line.rs`:
//!   resolves segment names and places one configured line into rows.
//! - `laying_out_the_prompt.rs`:
//!   lays out every configured line without cutting any row.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // laying_out_the_lines/index.ts
//! export * from './what_the_layout_takes_and_gives';
//! export * from './visible_width_of_styled_text';
//! export * from './laying_out_a_line';
//! export * from './laying_out_the_prompt';
//! ```

/// The settings,
/// segment texts and answer a layout takes and gives.
pub mod what_the_layout_takes_and_gives;

/// Counts columns of styled text and wraps it without splitting style sequences.
pub mod visible_width_of_styled_text;

/// Resolves segment names and places one configured line into rows.
pub mod laying_out_a_line;

/// Lays out every configured line without cutting any row.
pub mod laying_out_the_prompt;
