//! What:
//!  How many paths one message names before it says how many more there are.
//! Why:
//!  A refusal or a notice names the paths a person acts on,
//!  and a worktree with thousands of entries would turn the line into a list nobody reads,
//!  so the wrapper's rejection texts and the root handler's slot report share one bound.
//!  It sits here rather than in one policy folder so neither caller has to reach into the other's rules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const SHARED_PATHS_NAMED = 5;
//! ```

/// What:
///  How many shared paths a rejection text names before it says how many more there are.
/// Why:
///   The text has to name the affected paths plainly (a person acts on them),
///  and a worktree that ignores thousands of entries would turn it into a list nobody reads;
///  five keeps the sentence within one screen.
pub const SHARED_PATHS_NAMED: usize = 5;
