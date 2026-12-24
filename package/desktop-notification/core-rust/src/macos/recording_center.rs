//! A stand-in for the system's center that records each call,
//! for the tests.

/// Imports the shared pointer and the lock.
use std::sync::{
    Arc,
    Mutex,
};

/// Imports the board a test builds on the center.
use crate::macos::board::Board;
/// Imports the seam and its values.
use crate::macos::center::{
    Category,
    Center,
    Request,
};
/// Imports the way a poster gets its board.
use crate::macos::shared_board::Connect;
/// Imports the permission.
use crate::what_every_system_shares::notice::Permission;
/// Imports the reason a call can fail with.
use crate::what_every_system_shares::notification_error::NotificationError;

/// One call on the center.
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
impl RecordingCenter {
    /// A center reporting `permission`,
    /// and a board on it.
    pub fn with(permission: Permission) -> (Arc<RecordingCenter>, Arc<Board>) {
        let center = Arc::new(RecordingCenter {
            permission: Mutex::new(permission),
            refusal: Mutex::new(None),
            calls: Mutex::new(Vec::new()),
        });
        let board = Arc::new(Board::new(Arc::clone(&center) as Arc<dyn Center>));
        return (center, board);
    }

    /// Record one call.
    fn record(
        &self,
        call: Call,
    ) {
        self.calls.lock().unwrap().push(call);
    }

    /// The calls so far,
    /// which are then forgotten.
    pub fn taken(&self) -> Vec<Call> {
        return std::mem::take(&mut *self.calls.lock().unwrap());
    }
}

/// A way to a board for a poster under test.
pub fn connect_to(board: &Arc<Board>) -> Connect {
    let shared = Arc::clone(board);
    return Box::new(move || return Ok(Arc::clone(&shared)));
}

/// Records instead of calling the system.
impl Center for RecordingCenter {
    /// Records the reading and reports the set permission.
    fn permission(&self) -> Result<Permission, NotificationError> {
        self.record(Call::Permission);
        return Ok(*self.permission.lock().unwrap());
    }

    /// Records the question,
    /// and the person allows.
    fn request_authorization(&self) -> Result<(), NotificationError> {
        self.record(Call::Ask);
        *self.permission.lock().unwrap() = Permission::Allowed;
        return Ok(());
    }

    /// Records what was registered.
    fn set_categories(
        &self,
        categories: &[Category],
    ) {
        self.record(Call::Categories(categories.to_vec()));
    }

    /// Records the request,
    /// then fails as set.
    fn add(
        &self,
        request: &Request,
    ) -> Result<(), NotificationError> {
        self.record(Call::Add(request.clone()));
        return match self.refusal.lock().unwrap().clone() {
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
