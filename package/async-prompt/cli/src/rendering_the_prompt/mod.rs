//! What:
//! Draws one prompt for `async-prompt render`:
//! chooses known values,
//! fresh results and kept last values,
//! styles each segment with Starship 1.28.0's default look,
//! the owner's no-nerd-font preset
//! and the owner's shell names,
//! clock and duration texts,
//! fits the rows to the window and reserved count,
//! and encodes them for the shell.
//! Why:
//! The shell hooks and the late-result painter call `render` for their rows;
//! keeping the work in one folder lets the command line wrapper stay thin and tests supply stand-in inputs.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `what_render_is_given_and_gives.rs`:
//!   the request and answer records and the shell-name parser.
//! - `styles_of_text_and_colours.rs`:
//!   parses Starship style words into ANSI SGR attributes and paints text,
//!   optionally dimmed.
//! - `segment_texts_of_git_clock_shell_and_exit_status.rs`:
//!   builds the git,
//!   clock,
//!   duration,
//!   shell and exit-status segment texts from Starship 1.28.0's default style.
//! - `starships_look_of_each_segment.rs`:
//!   builds each segment's visible text from Starship 1.28.0's default style,
//!   symbol and format,
//!   with the no-nerd-font preset changes and the owner's shell names,
//!   clock and duration texts.
//! - `drawing_the_rows_from_the_parts.rs`:
//!   lays out the segment texts and encodes the rows for the shell.
//! - `rendering_the_prompt_from_the_command_line.rs`:
//!   gathers the environment,
//!   configuration,
//!   results folder and state file,
//!   records the rows the prompt needed,
//!   and prints the rows.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // rendering_the_prompt/index.ts
//! export * from './what_render_is_given_and_gives';
//! export * from './styles_of_text_and_colours';
//! export * from './segment_texts_of_git_clock_shell_and_exit_status';
//! export * from './starships_look_of_each_segment';
//! export * from './drawing_the_rows_from_the_parts';
//! export * from './rendering_the_prompt_from_the_command_line';
//! ```

/// The inputs and answer of a render,
/// and the shell-name parser.
pub mod what_render_is_given_and_gives;

/// Starship style strings parsed into ANSI SGR attributes,
/// and painting.
pub mod styles_of_text_and_colours;

/// The git,
/// clock,
/// duration,
/// shell and exit-status segment texts.
pub mod segment_texts_of_git_clock_shell_and_exit_status;

/// Starship 1.28.0's default look for every segment,
/// with the no-nerd-font preset and the owner's shell names,
/// clock and duration texts.
pub mod starships_look_of_each_segment;

/// Lays out and encodes one prompt from known values,
/// results and kept last values.
pub mod drawing_the_rows_from_the_parts;

/// Gathers the environment,
/// files and state,
/// records the rows the prompt needed,
/// and prints the rows.
pub mod rendering_the_prompt_from_the_command_line;
