//! What:
//!  The plans one process is already watching for an owed clone's holders.
//! Why:
//!  Every commit while a holder runs would otherwise start another waiter on the same plan,
//!  so one waiter stands for one plan at a time.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (claimTheWatch(key)) forgetTheWatch(key);
//! ```

/// The plans one process is already watching.
/// Why:
///  Every commit while a holder runs would otherwise start another waiter on the same plan,
/// so one waiter stands for one plan at a time.
pub(super) fn watched_plans(
) -> &'static std::sync::Mutex<std::collections::HashSet<std::path::PathBuf>> {
    static WATCHED: std::sync::OnceLock<
        std::sync::Mutex<std::collections::HashSet<std::path::PathBuf>>,
    > = std::sync::OnceLock::new();
    return WATCHED.get_or_init(the_watched_plans_lock);
}

/// The lock an empty set of watched plans starts in.
fn the_watched_plans_lock() -> std::sync::Mutex<std::collections::HashSet<std::path::PathBuf>> {
    return std::sync::Mutex::new(std::collections::HashSet::new());
}

/// Claim the one waiter for a plan,
/// or say one already watches it.
pub(super) fn claim_the_watch(key: &std::path::Path) -> bool {
    let Ok(mut held) = watched_plans().lock() else {
        return false;
    };
    return held.insert(key.to_path_buf());
}

/// Forget the plan a waiter watched.
pub(super) fn forget_the_watch(key: &std::path::Path) {
    if let Ok(mut held) = watched_plans().lock() {
        held.remove(key);
    }
}
