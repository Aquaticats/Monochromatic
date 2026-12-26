//! What:
//!     The notifications a caller may still withdraw,
//!     each with the poster that showed it,
//!     by the number the caller was given.
//! Why:
//!     A post and its withdrawal are two calls from the other language,
//!     each on a thread of its own,
//!     and what the crate needs for the second is made by the first.
//!     Keeping the crate's own values,
//!     and not the number the notification server gave,
//!     lets every system withdraw the way the crate does it there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const kept = new Map<number, { poster: Poster; shown: Shown }>();
//! ```

/// What:
///     `BTreeMap` is a map with its keys in order.
///     Its sibling `HashMap` has no order.
/// Why:
///     Unlike `HashMap`,
///     an empty one can be made while the program is built,
///     which the one map of this file needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Map`.
/// ```
use std::collections::BTreeMap;
/// What:
///     `Mutex` lets one thread at a time reach what it holds,
///     `MutexGuard` is that reach while it lasts,
///     and `PoisonError` says that a thread panicked while it had it.
/// Why:
///     Two posts may end at the same moment on two threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing: one thread runs all the code of a program.
/// ```
use std::sync::{
    Mutex,
    MutexGuard,
    PoisonError,
};

/// What:
///     `Poster` is the crate's line to the notification server,
///     and `Shown` a notification that is up.
/// Why:
///     Withdrawing takes both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Poster, type Shown } from 'monochromatic-desktop-notification';
/// ```
use monochromatic_desktop_notification::{
    Poster,
    Shown,
};

/// What:
///     The words of an answer,
///     from this library's own file.
/// Why:
///     A withdrawal ends in one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WITHDRAWN, failed, notificationFailed } from './answer_text.ts';
/// ```
use crate::answer_text::{
    WITHDRAWN,
    failed,
    notification_failed,
};

/// What:
///     What this file remembers.
/// Why:
///     The number and the map change together,
///     so one lock covers both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Kept = { lastNumber: number; notifications: Map<number, [Poster, Shown]> };
/// ```
struct Kept {
    /// The number given last;
    /// none is given twice,
    /// so an old one never means a newer notification.
    last_number: u32,
    /// The notifications not withdrawn yet.
    notifications: BTreeMap<u32, (Poster, Shown)>,
}

/// What:
///     The one `Kept` of the program.
///     `static` is a value that lives as long as the program,
///     and `Mutex::new` puts the lock around it.
/// Why:
///     The caller holds a number and no address,
///     so a number it made up can do no harm.
///     The lock is held for looking into the map alone,
///     never while the notification server is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEPT: Kept = { lastNumber: 0, notifications: new Map() };
/// ```
static KEPT: Mutex<Kept> = Mutex::new(Kept {
    last_number: 0,
    notifications: BTreeMap::new(),
});

/// What:
///     Reaches the one `Kept`,
///     waiting for another thread to let go of it.
///     `MutexGuard<'static, Kept>` lets go by itself when the caller is done with it;
///     `'static` says that what it reaches lives as long as the program.
/// Why:
///     Nothing between taking and letting go can leave the map half changed,
///     so a panic of another thread is no reason to stop here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reach = (): Kept => KEPT;
/// ```
fn reach() -> MutexGuard<'static, Kept> {
    // `.unwrap_or_else(PoisonError::into_inner)` takes the reach also after such a panic.
    return KEPT.lock().unwrap_or_else(PoisonError::into_inner);
}

/// What:
///     Keeps a notification that is up,
///     and gives the number to withdraw it by.
///     Taking `Poster` and `Shown` without `&` means the caller hands both over.
/// Why:
///     The thread that posted ends,
///     and with it everything it still owned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keep(poster: Poster, shown: Shown): number
/// ```
pub(crate) fn keep(
    poster: Poster,
    shown: Shown,
) -> u32 {
    // `mut` allows changing what is reached.
    let mut kept: MutexGuard<'static, Kept> = reach();
    kept.last_number += 1;
    // The number is copied, because `insert` borrows `kept` for changing.
    let number: u32 = kept.last_number;
    kept.notifications.insert(number, (poster, shown));
    return number;
}

/// What:
///     Withdraws the notification of a number,
///     and says what came of it.
///     The number is used up,
///     also when the withdrawal fails.
/// Why:
///     A person may have closed the notification already,
///     which the notification server takes as well.
///     A server that is gone took its notifications with it,
///     so there is nothing to try again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withdraw(number: number): string
/// ```
pub(crate) fn withdraw(number: u32) -> String {
    // What:     `.remove(&number)` takes the entry out of the map and gives `Some` with it, or `None`.
    //           The reach ends with this line, because nothing keeps it.
    // Why:      Another post must not wait while the notification server is asked below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = KEPT.notifications.get(number); KEPT.notifications.delete(number);
    // ```
    let found: Option<(Poster, Shown)> = reach().notifications.remove(&number);
    // `let Some((..)) = .. else` takes the pair apart, or leaves when there is none.
    let Some((mut poster, shown)) = found else {
        return failed(
            "bad-request",
            &format!("no notification that can be withdrawn has the number {number}"),
        );
    };
    // `match` takes the outcome apart: `Ok(())` is success without a value.
    return match poster.withdraw(&shown) {
        // `.to_string()` makes an owned copy of the built-in word.
        Ok(()) => WITHDRAWN.to_string(),
        Err(error) => notification_failed(&error),
    };
}
