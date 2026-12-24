//! The board:
//! what this app has up in Notification Center,
//! the sets of buttons it registered,
//! and what a press on each notification does.

/// Imports the maps that find a notification by identifier and a category by name.
/// `BTreeMap` keeps its keys in order,
/// so the registered list is the same each time.
use std::collections::{
    BTreeMap,
    HashMap,
};
/// Imports the shared pointer and the lock.
use std::sync::{
    Arc,
    Mutex,
    MutexGuard,
};

/// Imports the seam and its values.
use crate::macos::center::{
    Arrival,
    Category,
    Center,
    Request,
};
/// Imports the button,
/// the sound choice and what a press leaves.
use crate::what_every_system_shares::notice::{
    AfterPress,
    Button,
    Permission,
    Sound,
};
/// Imports the reason a call can fail with.
use crate::what_every_system_shares::notification_error::NotificationError;

/// What the person did with one notification.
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
impl Board {
    /// A board with nothing up.
    pub fn new(center: Arc<dyn Center>) -> Board {
        return Board {
            center,
            // `default()` is the empty contents.
            contents: Mutex::new(Contents::default()),
        };
    }

    /// The contents,
    /// also after a thread panicked while holding the lock:
    /// the maps are whole after every single insert and removal.
    fn contents(&self) -> MutexGuard<'_, Contents> {
        return self
            .contents
            .lock()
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
        return match self.center.permission()? {
            Permission::NotAsked => Err(NotificationError::NotAskedYet),
            Permission::Refused => Err(NotificationError::Refused("turned off in System Settings, Notifications".to_string())),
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
        mut request: Request,
        buttons: Option<Buttons>,
    ) -> Result<(), NotificationError> {
        let mut contents = self.contents();
        // `mut` on the guard above lets the maps change; the lock opens when it goes out of use.
        // `.as_ref()` looks into the `Option` without taking it.
        if let Some(wanted) = buttons.as_ref() {
            // The name spells out what the set offers, so two equal sets share one.
            let name = format!("{}{:?}", wanted.reports_dismissal, wanted.offered);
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
                let registered: Vec<Category> = contents.categories.values().cloned().collect();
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
        let hearer: Hearer = {
            let mut contents = self.contents();
            // `let ... else` returns early when there is nothing to take out.
            let Some(up) = contents.up.get(identifier) else {
                tracing::debug!(identifier, "answer ignored: no such notification is up in this run");
                return;
            };
            // `&` lends the buttons for the checks.
            let buttons = &up.buttons;
            if let Heard::Button(key) = &heard
                && !buttons.offered.iter().any(|button| return button.key == *key)
            {
                tracing::debug!(identifier, key = %key, "answer ignored: not one of its buttons");
                return;
            }
            let hearer = Arc::clone(&buttons.hearer);
            if matches!(heard, Heard::Button(_)) && buttons.after_press == AfterPress::Stays {
                let again = Request {
                    arrival: Arrival::Quiet,
                    sound: Sound::Silent,
                    ..up.request.clone()
                };
                if let Err(error) = self.center.add(&again) {
                    tracing::debug!(identifier, error = %error, "the pressed notification could not be put back");
                }
            } else {
                contents.up.remove(identifier);
                self.center.remove(identifier);
            }
            hearer
        };
        hearer(heard);
    }
}

/// Tests of the calls,
/// the errors and the presses.
#[cfg(test)]
#[path = "board_tests.rs"]
mod tests;
