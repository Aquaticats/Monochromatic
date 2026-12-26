//! What:
//!  The one turn of each worktree that the service's two slow lanes share:
//!  a prewarm of one worktree and its relink,
//!  trash,
//!  snapshot ahead,
//!  landed sweep or subvolume delete never run beside each other,
//!  while different worktrees run beside each other.
//! Why:
//!  Two lanes of one service run beside each other and the queue is keyed by worktree in one drain
//!  but not across lanes;
//!  the landed sweep's item names the main checkout and takes the candidate worktree's turn here.
//!  The map keeps a weak entry for each active worktree and removes it when its last holder or waiter lets go,
//!  so a long-running service does not keep one entry for every worktree it ever saw.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const turn = await holdTheWorktreesTurn(worktree); // async lane
//! const blocking = holdTheWorktreesTurnBlocking(worktree); // sweep's own thread
//! ```

use std::collections::HashMap;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::{
    Arc,
    Weak,
};

/// The turn map:
/// a weak entry per active worktree,
/// so the last holder's drop removes its entry.
static WORKTREE_TURNS: std::sync::OnceLock<
    std::sync::Mutex<HashMap<PathBuf, Weak<tokio::sync::Mutex<()>>>>,
> = std::sync::OnceLock::new();

/// What:
///  An empty map for the worktree turns.
/// Why:
///  `OnceLock::get_or_init` takes a named function to build the empty map once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theTurnsMap() { return new Mutex(new Map()); }
/// ```
fn the_turns_map() -> std::sync::Mutex<HashMap<PathBuf, Weak<tokio::sync::Mutex<()>>>> {
    return std::sync::Mutex::new(HashMap::new());
}

/// What:
///  Whether an entry of the turns map still has a live holder or waiter.
/// Why:
///  `HashMap::retain` takes a named test for a live weak reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function turnIsLive(_repository, weak) { return weak.strong_count() > 0; }
/// ```
fn turn_is_live(
    _repository: &PathBuf,
    weak: &mut Weak<tokio::sync::Mutex<()>>,
) -> bool {
    return weak.strong_count() > 0;
}

/// The worktree's turn while it is held:
/// the guard of its mutex and the weak map entry it removes when the last holder lets go.
pub(crate) struct WorktreeTurn {
    /// The worktree path the map is keyed by.
    repository: PathBuf,
    /// The map entry this guard's mutex came from.
    turn: Weak<tokio::sync::Mutex<()>>,
    /// The mutex guard itself,
    /// held for the whole turn.
    _held: tokio::sync::OwnedMutexGuard<()>,
}

impl Drop for WorktreeTurn {
    fn drop(&mut self) {
        let turns = WORKTREE_TURNS.get_or_init(the_turns_map);
        let Ok(mut map) = turns.lock() else {
            return;
        };
        let only_this_holder: bool = self.turn.strong_count() == 1;
        if !only_this_holder {
            return;
        }
        let same: bool = match map.get(&self.repository) {
            Some(weak) => weak.ptr_eq(&self.turn),
            None => false,
        };
        if same {
            let _removed = map.remove(&self.repository);
        }
    }
}

/// What:
///  The mutex of `repository` from the map,
///  creating it when no live holder or waiter has one.
/// Why:
///   A weak entry lets a finished worktree's turn go when its holder drops;
///   dead entries are dropped on the next look as well.
fn worktree_turn_of(repository: &Path) -> Arc<tokio::sync::Mutex<()>> {
    let turns = WORKTREE_TURNS.get_or_init(the_turns_map);
    let mut map = match turns.lock() {
        Ok(guard) => guard,
        Err(poison) => poison.into_inner(),
    };
    map.retain(turn_is_live);
    if let Some(turn) = map.get(repository).and_then(Weak::upgrade) {
        return turn;
    }
    let turn: Arc<tokio::sync::Mutex<()>> = Arc::new(tokio::sync::Mutex::new(()));
    let _inserted: Option<Weak<tokio::sync::Mutex<()>>> =
        map.insert(repository.to_path_buf(), Arc::downgrade(&turn));
    return turn;
}

/// What:
///  Hold the worktree's turn for as long as the guard lives.
/// Why:
///   Two lanes of one service run beside each other;
///  the queue is keyed by worktree in one drain but not across lanes.
pub(crate) async fn hold_the_worktrees_turn(repository: &Path) -> WorktreeTurn {
    let turn: Arc<tokio::sync::Mutex<()>> = worktree_turn_of(repository);
    let weak: Weak<tokio::sync::Mutex<()>> = Arc::downgrade(&turn);
    let held: tokio::sync::OwnedMutexGuard<()> = turn.lock_owned().await;
    return WorktreeTurn {
        repository: repository.to_path_buf(),
        turn: weak,
        _held: held,
    };
}

/// What:
///  `hold_the_worktrees_turn` for a thread that no runtime owns,
/// such as the landed sweep's own thread.
/// Why:
///   The sweep examines and removes candidate worktrees synchronously,
/// and it must not look at or remove a worktree while the filling lane writes its build folder.
pub(crate) fn hold_the_worktrees_turn_blocking(repository: &Path) -> WorktreeTurn {
    let turn: Arc<tokio::sync::Mutex<()>> = worktree_turn_of(repository);
    let weak: Weak<tokio::sync::Mutex<()>> = Arc::downgrade(&turn);
    let held: tokio::sync::OwnedMutexGuard<()> = turn.blocking_lock_owned();
    return WorktreeTurn {
        repository: repository.to_path_buf(),
        turn: weak,
        _held: held,
    };
}

/// What:
///  Whether the map still holds a turn for `repository`.
/// Why:
///   A control checks that the last holder's drop lets the entry go.
#[cfg(test)]
pub(crate) fn worktree_turn_is_tracked(repository: &Path) -> bool {
    let turns = WORKTREE_TURNS.get_or_init(the_turns_map);
    let map = match turns.lock() {
        Ok(guard) => guard,
        Err(poison) => poison.into_inner(),
    };
    return match map.get(repository) {
        Some(weak) => weak.strong_count() > 0,
        None => false,
    };
}
