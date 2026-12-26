//! The board:
//! what this app has up in Notification Center,
//! the sets of buttons it registered,
//! and what a press on each notification does.

/// Import the sorted map.
/// What:
///     `BTreeMap` is the standard library's map that keeps its keys in order;
/// its sibling `HashMap` has none.
/// Why:
///     The registered categories are handed to macOS in the same order each time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS's Map keeps insertion order; a sorted one would be: const sorted = [...map].sort();
/// ```
use std::collections::BTreeMap;

/// Import the map.
/// What:
///     `HashMap` is the standard library's unordered map from a key to a value.
/// Why:
///     A press names a notification by its identifier,
/// and the record has to be found by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const up = new Map<string, Up>(); // built in
/// ```
use std::collections::HashMap;

/// Import the shared pointer.
/// What:
///     `Arc` ("atomically reference counted") comes with Rust's standard library.
/// It owns a value that
///     several owners share,
/// also across threads;
/// its sibling `Rc` is for one thread only.
/// Why:
///     A hearer is held by the board and called after the lock is let go,
/// so both hold it.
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
///     The notifier thread and the thread that hears presses both change what is up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: one thread, so there is nothing to lock.
/// ```
use std::sync::Mutex;

/// Import the type of an opened lock.
/// What:
///     `MutexGuard` is what `lock()` hands out:
/// the way to the value inside,
/// which closes the lock again
///     when the guard goes out of use.
/// There is no `unlock` call.
/// Why:
///     One method returns the guard and has to name its type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No counterpart: a `using guard = await mutex.acquire();` comes closest.
/// ```
use std::sync::MutexGuard;

/// What:
///     `Arrival` says whether a request is quiet.
/// Why:
///     A notification put back after a press is quiet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Arrival } from './center';
/// ```
use crate::macos::center::Arrival;

/// What:
///     `Category` is a registered set of buttons.
/// Why:
///     The board collects them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Category } from './center';
/// ```
use crate::macos::center::Category;

/// What:
///     `Center` is the interface to the system.
/// Why:
///     The board is the only caller of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Center } from './center';
/// ```
use crate::macos::center::Center;

/// What:
///     `Request` is one notification as the center is given it.
/// Why:
///     The board delivers it and keeps it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Request } from './center';
/// ```
use crate::macos::center::Request;

/// What:
///     `AfterPress` is one of the plain words of a notification,
///     the same on every system.
/// Why:
///     It says whether a pressed notification stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AfterPress } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::AfterPress;

/// What:
///     `Button` is one of the plain words of a notification,
///     the same on every system.
/// Why:
///     The record lists the buttons offered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Button } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Button;

/// What:
///     `Permission` is one of the plain words of a notification,
///     the same on every system.
/// Why:
///     Asking and posting depend on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Permission } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Permission;

/// What:
///     `Sound` is one of the plain words of a notification,
///     the same on every system.
/// Why:
///     A notification put back makes none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Sound } from '../what_every_system_shares/notice';
/// ```
use crate::what_every_system_shares::notice::Sound;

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

/// What the person did with one notification.
///
/// What:
///     `#[derive(...)]` has the compiler write copying (`Clone`),
///     printing (`Debug`) and `==` (`PartialEq`,
///     `Eq`).
///     An `enum` case may carry a value:
///     `Button(String)` is the case "Button" together with a key.
/// Why:
///     A press and a dismissal are the two things a person can do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Heard = { kind: 'button'; key: string } | { kind: 'dismissed' };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Heard {
    /// The button with this key was pressed.
    Button(
        /// The key.
        String,
    ),
    /// The notification was dismissed.
    Dismissed,
}

/// Who is told what the person did:
/// a shared function that any thread may call.
///
/// What:
///     `Arc<dyn Fn(Heard) ...>` is a shared pointer to "some function that takes a `Heard`";
///     `Send + Sync` lets threads share it,
///     `'static` says it borrows nothing that could go away.
/// Why:
///     The board keeps it after the post returned and calls it from the thread that hears presses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Hearer = (heard: Heard) => void;
/// ```
pub type Hearer = Arc<dyn Fn(Heard) + Send + Sync + 'static>;

/// The buttons of one notification and who hears them.
///
/// What:
///     A `struct` is a record with named fields;
///     `pub` makes a name visible outside this file.
///     `Vec<Button>` is a growable owned list.
/// Why:
///     A post hands all of this over in one piece.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Buttons = { offered: Button[]; afterPress: AfterPress; reportsDismissal: boolean; hearer: Hearer };
/// ```
pub struct Buttons {
    /// The buttons to offer.
    pub offered: Vec<Button>,
    /// What a press does to the notification.
    pub after_press: AfterPress,
    /// Whether a dismissal is reported too.
    pub reports_dismissal: bool,
    /// Who is told.
    pub hearer: Hearer,
}

/// A notification that is up.
struct Up {
    /// The request as last delivered.
    request: Request,
    /// Its buttons.
    buttons: Buttons,
}

/// What the lock guards.
///
/// What:
///     `Default` has the compiler write `Contents::default()`,
///     the value with every field empty.
///     `HashMap<String, Up>` maps owned texts (`String`,
///     not the borrowed `&str`) to records.
/// Why:
///     A new board starts with nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const empty = (): Contents => ({ up: new Map(), categories: new Map() });
/// ```
#[derive(Default)]
struct Contents {
    /// The notifications that are up,
    /// by identifier.
    up: HashMap<String, Up>,
    /// Every set of buttons registered so far,
    /// by name.
    categories: BTreeMap<String, Category>,
}

/// The center and what is up in it.
///
/// What:
///     `Arc<dyn Center>` is a shared pointer to "something that implements `Center`",
///     decided while running.
///     `Mutex<Contents>` is the contents with a lock around them.
/// Why:
///     A test puts its recording center where the system's goes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Board { center: Center; contents: Contents }
/// ```
pub struct Board {
    /// The system,
    /// or a test's stand-in.
    center: Arc<dyn Center>,
    /// One lock over the contents,
    /// held across the center's calls:
    /// a press that puts a notification back must not run between a withdrawal's two halves
    /// and bring back what was just taken down.
    /// Every call under it is bounded in time.
    contents: Mutex<Contents>,
}

/// Methods of `Board`.
///
/// What:
///     `impl` holds the methods of a type,
///     apart from its fields.
/// Why:
///     Rust writes data and behavior separately.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the methods of `class Board`
/// ```
impl Board {
    /// A board with nothing up.
    pub fn new(center: Arc<dyn Center>) -> Board {
        return Board {
            center,
            // `default()` is the empty contents.
            // What:
            //     `Mutex::new(value)` wraps the value in a lock. `::` reaches a function of the type itself.
            // Why:
            //     Nothing can reach the contents without locking.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // contents: { up: new Map(), categories: new Map() },
            // ```
            contents: Mutex::new(Contents::default()),
        };
    }

    /// The contents,
    /// also after a thread panicked while holding the lock:
    /// the maps are whole after every single insert and removal.
    ///
    /// What:
    ///     `MutexGuard<'_, Contents>` is the opened lock.
    ///     `'_` is a lifetime:
    ///     the guard may not outlive the board
    ///     it came from.
    ///     `&self` lends the board for reading.
    /// Why:
    ///     Every method opens the lock in one way.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// #contents(): Contents
    /// ```
    fn contents(&self) -> MutexGuard<'_, Contents> {
        return self
            .contents
            .lock()
            // What:
            //     `lock()` returns a `Result`: it is `Err` when a thread panicked while holding the lock.
            //     `.unwrap_or_else(f)` takes the `Ok` value, else calls `f`; `|poisoned| ...` is an arrow function.
            //     `.into_inner()` takes the guard out of the error.
            // Why:
            //     The maps stay usable, so one crashed thread does not silence all notifications.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { return lock(); } catch (poisoned) { return poisoned.guard; }
            // ```
            .unwrap_or_else(|poisoned| return poisoned.into_inner());
    }

    /// The permission as the system says it;
    /// asks nothing.
    ///
    /// # Errors
    /// No answer in time.
    pub fn permission(&self) -> Result<Permission, NotificationError> {
        return self.center.permission();
    }

    /// Ask the person,
    /// but only one who was not asked yet.
    ///
    /// # Errors
    /// As the center's two calls.
    pub fn ask_permission(&self) -> Result<Permission, NotificationError> {
        // `?` returns a failure to the caller at once.
        // What:
        //     `?` after a `Result`: on `Err` leave this function with that error, on `Ok` go on with the value.
        // Why:
        //     Each step that fails ends the call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const permission = center.permission(); // a throw travels up by itself
        // ```
        if self.center.permission()? == Permission::NotAsked {
            self.center.request_authorization()?;
        }
        return self.center.permission();
    }

    /// Whether a new notification may be put up.
    ///
    /// # Errors
    /// `NotAskedYet` or `Refused` without the permission,
    /// or no answer in time.
    pub fn allowed(&self) -> Result<(), NotificationError> {
        // `match` picks the answer for each permission.
        // What:
        //     `match` picks one arm by the case of a value and has to cover every case. `Err(...)` and `Ok(())`
        //     build the failure and the success of `Result`.
        // Why:
        //     A new kind of permission would not compile until an arm says what it means.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (permission) { case 'notAsked': throw ...; case 'allowed': return; }
        // ```
        return match self.center.permission()? {
            Permission::NotAsked => Err(NotificationError::NotAskedYet),
            // `.to_string()` copies the built-in text into an owned `String`.
            Permission::Refused => Err(NotificationError::Refused(
                "turned off in System Settings, Notifications".to_string(),
            )),
            Permission::Allowed | Permission::NothingToAsk => Ok(()),
        };
    }

    /// Deliver `request`,
    /// registering its buttons first.
    /// The record is made before the delivery,
    /// so a quick press finds it.
    /// `request.category` is filled in here.
    ///
    /// # Errors
    /// The system's refusal,
    /// or no answer in time;
    /// the record then stays as it was before.
    pub fn put(
        &self,
        // What:
        //     `mut` allows the function to change its own copy; `Option<Buttons>` is `Buttons` or nothing (`Some` or `None`).
        // Why:
        //     The category's name is written into the request here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // request: Request, buttons?: Buttons
        // ```
        mut request: Request,
        buttons: Option<Buttons>,
    ) -> Result<(), NotificationError> {
        let mut contents = self.contents();
        // `mut` on the guard above lets the maps change; the lock opens when it goes out of use.
        // `.as_ref()` looks into the `Option` without taking it.
        // What:
        //     `if let Some(x) = ...` runs only when there is a value, and names it. `.as_ref()` looks into the
        //     `Option` without taking the value out of it.
        // Why:
        //     The buttons are still needed afterwards.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (buttons !== undefined) { const wanted = buttons; }
        // ```
        if let Some(wanted) = buttons.as_ref() {
            // The name spells out what the set offers, so two equal sets share one.
            // What:
            //     `format!` builds a `String` from a template; `!` marks a macro. `{:?}` prints a value in its debug form.
            // Why:
            //     The name stands for what the set offers.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const name = `${wanted.reportsDismissal}${JSON.stringify(wanted.offered)}`;
            // ```
            let name = format!("{}{:?}", wanted.reports_dismissal, wanted.offered);
            // What:
            //     `Some(x)` is the "there is one" case. `.clone()` makes a second copy, because a `String` has one owner
            //     and `name` is used again. `&name` only lends it.
            // Why:
            //     The request and the map each keep the name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // request.category = name;
            // ```
            request.category = Some(name.clone());
            if !contents.categories.contains_key(&name) {
                contents.categories.insert(
                    name.clone(),
                    Category {
                        identifier: name,
                        buttons: wanted.offered.clone(),
                        reports_dismissal: wanted.reports_dismissal,
                    },
                );
                // What:
                //     `.values()` walks the map's values, `.cloned()` copies each, `.collect()` gathers them into a `Vec`.
                // Why:
                //     The center takes the whole list at once.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const registered = [...contents.categories.values()];
                // ```
                let registered: Vec<Category> = contents.categories.values().cloned().collect();
                // `&` lends the list for the call.
                self.center.set_categories(&registered);
            }
        }
        let identifier = request.identifier.clone();
        // A notification without buttons is never heard of again, so it is not kept:
        // a run posts such one-time reports without end.
        let before = match buttons {
            Some(offered) => contents.up.insert(
                identifier.clone(),
                Up {
                    request: request.clone(),
                    buttons: offered,
                },
            ),
            None => contents.up.remove(&identifier),
        };
        // What:
        //     `&request` lends the request: the center reads it and the board keeps it.
        // Why:
        //     The record was made before this call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const delivered = tryAdd(request);
        // ```
        let delivered = self.center.add(&request);
        if delivered.is_err() {
            match before {
                Some(earlier) => contents.up.insert(identifier, earlier),
                None => contents.up.remove(&identifier),
            };
        }
        return delivered;
    }

    /// Take a notification down and forget it.
    pub fn withdraw(
        &self,
        identifier: &str,
    ) {
        let mut contents = self.contents();
        contents.up.remove(identifier);
        self.center.remove(identifier);
    }

    /// Forget a notification without a call.
    pub fn forget(
        &self,
        identifier: &str,
    ) {
        self.contents().up.remove(identifier);
    }

    /// The person did something with the notification of `identifier`.
    /// macOS takes a notification down when one of its buttons is pressed,
    /// so one that stays is delivered again,
    /// quietly.
    /// The hearer is called after the lock is let go,
    /// so it may post.
    pub fn heard(
        &self,
        identifier: &str,
        heard: Heard,
    ) {
        // A block in braces is a value: its last line, without `;`, is what `hearer` gets. The lock closes with the block.
        let hearer: Hearer = {
            let mut contents = self.contents();
            // `let ... else` returns early when there is nothing to take out.
            // What:
            //     `let Some(x) = ... else { return }`: take the value out, or leave the function.
            // Why:
            //     Everything below needs a record.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const up = contents.up.get(identifier); if (!up) return;
            // ```
            let Some(up) = contents.up.get(identifier) else {
                tracing::debug!(
                    identifier,
                    "answer ignored: no such notification is up in this run"
                );
                return;
            };
            // `&` lends the buttons for the checks.
            let buttons = &up.buttons;
            // What:
            //     Takes the key out of the `Button` case, and only then tests the rest after `&&`. `.iter().any(...)`
            //     is `some(...)`; `*key` reads the text behind the borrowed `key`.
            // Why:
            //     A key the notification never offered calls nobody.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (heard.kind === 'button' && !buttons.offered.some((b) => b.key === heard.key)) return;
            // ```
            if let Heard::Button(key) = &heard
                && !buttons
                    .offered
                    .iter()
                    .any(|button| return button.key == *key)
            {
                tracing::debug!(identifier, key = %key, "answer ignored: not one of its buttons");
                return;
            }
            // What:
            //     `Arc::clone` makes a second handle to the same function, not a copy of the function.
            // Why:
            //     The hearer has to live after the lock and the record are gone.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const hearer = buttons.hearer;
            // ```
            let hearer = Arc::clone(&buttons.hearer);
            // What:
            //     `matches!` asks whether a value is of a case; `_` ignores what the case carries.
            // Why:
            //     A dismissal never puts a notification back.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // heard.kind === 'button'
            // ```
            if matches!(heard, Heard::Button(_)) && buttons.after_press == AfterPress::Stays {
                let again = Request {
                    arrival: Arrival::Quiet,
                    sound: Sound::Silent,
                    // What:
                    //     `..other` fills the fields not named from `other`.
                    // Why:
                    //     The same notification, quiet.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // { ...up.request, arrival: 'quiet', sound: 'silent' }
                    // ```
                    ..up.request.clone()
                };
                // `if let Err(e)`: only when it failed; `%error` in the log line writes it as readable text.
                if let Err(error) = self.center.add(&again) {
                    tracing::debug!(identifier, error = %error, "the pressed notification could not be put back");
                }
            } else {
                contents.up.remove(identifier);
                self.center.remove(identifier);
            }
            hearer
        };
        // Called with the lock closed.
        hearer(heard);
    }
}

/// Tests of the calls,
/// the errors and the presses.
///
/// What:
///     `#[cfg(test)]` compiles the next item only for tests;
///     `#[path]` names the file of the module;
///     `mod`
///     declares a module (a file's namespace).
/// Why:
///     The tests sit beside the code and see its private names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // board.test.ts imports from './board'
/// ```
#[cfg(test)]
#[path = "board_tests.rs"]
mod tests;
