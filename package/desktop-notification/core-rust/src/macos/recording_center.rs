//! A stand-in for the system's center that records each call,
//! for the tests.

/// Import the shared pointer.
/// What:
///     `Arc` ("atomically reference counted") comes with Rust's standard library.
/// It owns a value that
///     several owners share,
/// also across threads;
/// its sibling `Rc` is for one thread only.
/// Why:
///     The test and the board both hold the center.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object reference in TS is shared like this, so there is nothing to import.
/// ```
use std::sync::Arc;

/// Import the lock.
/// What:
///     `Mutex` is the standard library's lock:
/// it holds a value and lets one thread at a time reach it.
///     Its sibling `RwLock` lets many read at once.
/// Why:
///     `Center` must be usable from several threads,
/// so what it records sits behind a lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: one thread, so there is nothing to lock.
/// ```
use std::sync::Mutex;

/// What:
///     `Board` is what is up.
/// Why:
///     A test builds one on this center.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Board } from './board';
/// ```
use crate::macos::board::Board;

/// What:
///     `Category` is a set of buttons.
/// Why:
///     Registrations are recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Category } from './center';
/// ```
use crate::macos::center::Category;

/// What:
///     `Center` is the interface to the system.
/// Why:
///     This is its stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Center } from './center';
/// ```
use crate::macos::center::Center;

/// What:
///     `Request` is one notification.
/// Why:
///     Deliveries are recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Request } from './center';
/// ```
use crate::macos::center::Request;

/// What:
///     `Connect` is the way to the board.
/// Why:
///     The helper makes one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Connect } from './shared_board';
/// ```
use crate::macos::shared_board::Connect;

/// What:
///     `Permission` is one of the plain words of a notification,
///     the same on every system.
/// Why:
///     The test sets it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Permission } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Permission;

/// What:
///     `NotificationError` is this crate's closed set of reasons a notification could not be had.
/// Why:
///     The calls in this file fail with one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NotificationError } from '../what_every_system_shares/notification_error';
/// ```
use crate::what_every_system_shares::notification_error::NotificationError;

/// One call on the center.
///
/// What:
///     `#[derive(...)]` writes copying,
///     printing and `==`.
///     An `enum` case may carry a value in brackets.
/// Why:
///     Tests compare whole lists of calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Call = { kind: 'permission' } | { kind: 'add'; request: Request } | ...;
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Call {
    /// The permission was read.
    Permission,
    /// The person was asked.
    Ask,
    /// The sets of buttons were registered.
    Categories(
        /// The sets.
        Vec<Category>,
    ),
    /// A request was delivered.
    Add(
        /// The request.
        Request,
    ),
    /// A notification was removed.
    Remove(
        /// The identifier.
        String,
    ),
}

/// What the stand-in answers and what it was asked.
///
/// What:
///     `Mutex<T>` is a value behind a lock;
///     `Vec<T>` a growable list;
///     `Option<T>` a value or nothing.
/// Why:
///     The center is changed through a shared reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RecordingCenter { permission; refusal?; calls: Call[] }
/// ```
pub struct RecordingCenter {
    /// The permission it reports.
    pub permission: Mutex<Permission>,
    /// The failure of the next deliveries;
    /// `None` delivers.
    pub refusal: Mutex<Option<NotificationError>>,
    /// The calls in order.
    pub calls: Mutex<Vec<Call>>,
}

/// Methods of `RecordingCenter`.
///
/// What:
///     `impl` holds the methods of a type.
/// Why:
///     Data and methods are written apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the methods of the class
/// ```
impl RecordingCenter {
    /// A center reporting `permission`,
    /// and a board on it.
    pub fn with(permission: Permission) -> (Arc<RecordingCenter>, Arc<Board>) {
        // What:
        //     `Arc::new` makes the shared owner; `Mutex::new` wraps each value in a lock; `Vec::new()` is `[]`.
        // Why:
        //     Test and board share one center.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const center = { permission, refusal: undefined, calls: [] };
        // ```
        let center = Arc::new(RecordingCenter {
            permission: Mutex::new(permission),
            refusal: Mutex::new(None),
            calls: Mutex::new(Vec::new()),
        });
        // What:
        //     `as Arc<dyn Center>` views the center as "something that implements `Center`".
        // Why:
        //     The board knows only the interface.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const board = new Board(center);
        // ```
        let board = Arc::new(Board::new(Arc::clone(&center) as Arc<dyn Center>));
        return (center, board);
    }

    /// Record one call.
    fn record(
        &self,
        call: Call,
    ) {
        // What:
        //     `.lock()` opens the lock; `.expect("…")` takes the value and ends the test if a thread had panicked.
        //     In a test that is wanted.
        // Why:
        //     One call at a time is recorded.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.calls.push(call);
        // ```
        self.calls.lock().expect("not poisoned").push(call);
    }

    /// The calls so far,
    /// which are then forgotten.
    pub fn taken(&self) -> Vec<Call> {
        // What:
        //     `mem::take` moves the list out and leaves an empty one; `*` reaches through the guard and `&mut`
        //     lends it for changing.
        // Why:
        //     Each assertion sees only new calls.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.calls.splice(0);
        // ```
        return std::mem::take(&mut *self.calls.lock().expect("not poisoned"));
    }
}

/// A way to a board for a poster under test.
pub fn connect_to(board: &Arc<Board>) -> Connect {
    let shared = Arc::clone(board);
    // What:
    //     `Box::new` makes an owned function; `move ||` takes `shared` with it; `Ok` is success.
    // Why:
    //     A poster asks for its board each time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return () => shared;
    // ```
    return Box::new(move || return Ok(Arc::clone(&shared)));
}

/// Records instead of calling the system.
///
/// What:
///     `impl P for T` says `T` follows the trait `P`.
/// Why:
///     So the board takes it for the system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RecordingCenter implements Center
/// ```
impl Center for RecordingCenter {
    /// Records the reading and reports the set permission.
    fn permission(&self) -> Result<Permission, NotificationError> {
        self.record(Call::Permission);
        // What:
        //     `*` copies the value out from behind the lock.
        // Why:
        //     The guard closes at the end of the line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.permission;
        // ```
        return Ok(*self.permission.lock().expect("not poisoned"));
    }

    /// Records the question,
    /// and the person allows.
    fn request_authorization(&self) -> Result<(), NotificationError> {
        self.record(Call::Ask);
        *self.permission.lock().expect("not poisoned") = Permission::Allowed;
        return Ok(());
    }

    /// Records what was registered.
    fn set_categories(
        &self,
        categories: &[Category],
    ) {
        // `.to_vec()` copies the borrowed list into an owned one.
        self.record(Call::Categories(categories.to_vec()));
    }

    /// Records the request,
    /// then fails as set.
    fn add(
        &self,
        request: &Request,
    ) -> Result<(), NotificationError> {
        self.record(Call::Add(request.clone()));
        // What:
        //     `match` picks by case: `Some(error)` fails with it, `None` succeeds.
        // Why:
        //     A test makes a delivery fail.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.refusal) throw this.refusal;
        // ```
        return match self.refusal.lock().expect("not poisoned").clone() {
            Some(error) => Err(error),
            None => Ok(()),
        };
    }

    /// Records the removal.
    fn remove(
        &self,
        identifier: &str,
    ) {
        self.record(Call::Remove(identifier.to_string()));
    }
}
