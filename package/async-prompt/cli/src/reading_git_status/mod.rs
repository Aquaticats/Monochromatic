//! What:
//! Runs the one `git status --porcelain=v2 --branch --show-stash` child for the `git-status` segment
//! and parses its answer into the values the segment needs.
//! Why:
//! The owner chose running plain `git` for this segment,
//! with optional locks off,
//! and left the segment's text undecided,
//! so this folder returns branch,
//! upstream,
//! stash and entry counts and writes no prompt text.
//! It uses no other source folder,
//! so it needs no `uses` folder.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `git_status_of_a_folder.rs`:
//!   the parsed values:
//!   branch head,
//!   upstream with ahead and behind counts,
//!   stash count and entry counts.
//! - `parsing_porcelain_v2.rs`:
//!   turns one complete porcelain v2 output into those values.
//! - `running_the_git_status_child.rs`:
//!   starts the child,
//!   lets its caller end it,
//!   and parses output only on a zero exit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_git_status/index.ts
//! export * from './git_status_of_a_folder';
//! export * from './parsing_porcelain_v2';
//! export * from './running_the_git_status_child';
//! ```

/// What:
/// The values the `git-status` segment takes from one completed status call.
/// Why:
/// The parser builds this record and later layout code reads it without parsing Git's format again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './git_status_of_a_folder.ts';
/// ```
pub mod git_status_of_a_folder;

/// What:
/// Reads one complete porcelain v2 output into the segment values.
/// Why:
/// The worker parses only after Git exits zero,
/// because a cut-off output can look complete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './parsing_porcelain_v2.ts';
/// ```
pub mod parsing_porcelain_v2;

/// What:
/// Starts the one Git status child in a folder and lets its caller end it.
/// Why:
/// The worker ends its child when the prompt ends and accepts a result only on a zero exit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './running_the_git_status_child.ts';
/// ```
pub mod running_the_git_status_child;
