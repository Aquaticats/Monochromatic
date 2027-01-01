//! What:
//!  How many programs one message names before it says how many more there are.
//! Why:
//!  A refusal or a notice names the programs a person acts on,
//!  and a process table that holds a hundred of them would turn the line into a list nobody reads,
//!  so every message that lists programs which may work in a worktree shares one bound.
//!  It sits beside the bound on paths so the two lists a person reads are bounded alike.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const SHARED_PROGRAMS_NAMED = 5;
//! ```

/// What:
///  How many programs a message names before it says how many more there are.
/// Why:
///   The text has to name the programs plainly (a person acts on them),
///  and a process table holding a hundred hidden ones would turn it into a list nobody reads;
///  five keeps the sentence within one screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHARED_PROGRAMS_NAMED = 5;
/// ```
pub(crate) const SHARED_PROGRAMS_NAMED: usize = 5;
