//! One case at a time on the process-wide texture side:
//!  every case in this test binary either reads the side or replaces it,
//!  and a replacement is restored even when a case panics.

/// What:
///  `Mutex<()>` is a lock whose holder owns the process-wide texture side;
///  `MutexGuard<'static, ()>` is the token that releases it when dropped.
/// Why:
///  Cargo runs the cases of one test binary as parallel threads of one process,
///  and they share the process-wide texture side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mutex, type MutexGuard } from './mutex';
/// ```
use std::sync::{
    Mutex,
    MutexGuard,
};

/// The setter and reader of the process-wide texture side.
use ide_app::shaped_text::{
    set_texture_dimension,
    texture_dimension,
};

/// The lock that serializes every case in this test binary.
static TEXTURE_SIDE: Mutex<()> = Mutex::new(());

/// Lock the shared side,
/// recovering the lock if an earlier case panicked while holding it.
fn lock_side() -> MutexGuard<'static, ()> {
    // What: `lock` returns `Result<MutexGuard, PoisonError>`; `unwrap_or_else` takes the guard from a poisoned lock.
    // Why: A panicking case still drops its guard and restores the side,
    // and the next case must run rather than fail on poison.
    return TEXTURE_SIDE
        .lock()
        .unwrap_or_else(|poisoned| return poisoned.into_inner());
}

/// What:
///  A held lock for one case and the texture side to put back when the case ends.
/// Why:
///  A writer that panics before its last statement would otherwise leave the process-wide side changed
///  for the next case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TextureSideCase { readonly previous: number | undefined; }
/// ```
pub(crate) struct TextureSideCase {
    /// The held lock;
    /// dropping it lets the next case run.
    _lock: MutexGuard<'static, ()>,
    /// The side to restore when this case ends,
    /// or nothing for a reader.
    previous: Option<u32>,
}

impl TextureSideCase {
    /// Hold the side for a case that only reads it.
    pub(crate) fn reading() -> Self {
        return Self {
            _lock: lock_side(),
            previous: None,
        };
    }

    /// Hold the side and set `limit`,
    /// restoring the earlier side when the case ends.
    pub(crate) fn setting(limit: u32) -> Self {
        // Keep the lock before reading the earlier side, so no other case can change it in between.
        let lock = lock_side();
        let previous = texture_dimension();
        set_texture_dimension(limit);
        return Self {
            _lock: lock,
            previous: Some(previous),
        };
    }
}

impl Drop for TextureSideCase {
    fn drop(&mut self) {
        // What: `if let Some` runs only when this case changed the side.
        // Why: Restore before the lock field drops, so the next case sees the earlier side.
        if let Some(previous) = self.previous {
            set_texture_dimension(previous);
        }
    }
}
