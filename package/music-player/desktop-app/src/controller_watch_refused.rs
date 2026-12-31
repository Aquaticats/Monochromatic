//! What the player does when the system refuses to watch the open folder.

/// The least time between two looks at the folder when the system refused its watch.
/// Why:
/// a walk of 1,000,000 files costs 10.6 s warm and 55 s cold (README,
/// "The window projection"),
/// so a focus change must not walk the folder again sooner than a minute.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOOK_AGAIN_AFTER_A_REFUSED_WATCH = 60_000; // ms
/// ```
pub(crate) const LOOK_AGAIN_AFTER_A_REFUSED_WATCH: std::time::Duration =
    std::time::Duration::from_secs(60);

/// Tests of a refused watch and the look that follows a focus change.
#[cfg(test)]
#[path = "controller_watch_refused_tests.rs"]
mod tests;
