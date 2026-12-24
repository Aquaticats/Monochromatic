//! The one board of this process:
//! macOS has one notification center and one delegate for an app,
//! so every poster and indicator shares them.

/// Imports the number that names each notification.
use std::sync::atomic::{
    AtomicU32,
    Ordering,
};
/// Imports the channel that carries the delegate's answers.
use std::sync::mpsc;
/// Imports the shared pointer and the cell that is filled once.
use std::sync::{
    Arc,
    OnceLock,
};

/// Imports the board.
use crate::macos::board::Board;
/// Imports the system behind the seam.
use crate::macos::system_center::{
    Answer,
    SystemCenter,
    why_there_is_no_center,
};
/// Imports the reason there is no board.
use crate::what_every_system_shares::notification_error::NotificationError;

/// The way a poster gets its board;
/// a test hands in one on a recording center.
pub type Connect = Box<dyn Fn() -> Result<Arc<Board>, NotificationError> + Send + 'static>;

/// The number of the next notification;
/// every poster draws from it,
/// so no two share one.
static NEXT: AtomicU32 = AtomicU32::new(1);

/// A new number and the identifier spelled from it.
/// The process number keeps a new run from replacing what an earlier one left.
pub fn new_name() -> (u32, String) {
    let number = NEXT.fetch_add(1, Ordering::SeqCst);
    return (number, format!("desktop-notification-{}-{number}", std::process::id()));
}

/// The board on the system's center,
/// made on first use.
///
/// # Errors
/// `NoService` outside an app bundle,
/// and when the thread that hears presses cannot start.
pub fn shared_board() -> Result<Arc<Board>, NotificationError> {
    /// Filled by the first caller and kept.
    static BOARD: OnceLock<Result<Arc<Board>, NotificationError>> = OnceLock::new();
    return BOARD.get_or_init(connect).clone();
}

/// Build the board,
/// its delegate and the thread on which presses are heard.
fn connect() -> Result<Arc<Board>, NotificationError> {
    if let Some(why) = why_there_is_no_center() {
        return Err(NotificationError::NoService(why));
    }
    let (sender, receiver) = mpsc::channel::<Answer>();
    let board = Arc::new(Board::new(Arc::new(SystemCenter::connect(sender))));
    let hearing = Arc::clone(&board);
    std::thread::Builder::new()
        .name("notification-presses".to_string())
        .spawn(move || {
            // The loop ends when the delegate, which holds the sender, is gone.
            for (identifier, heard) in receiver {
                hearing.heard(&identifier, heard);
            }
        })
        .map_err(|error| return NotificationError::NoService(error.to_string()))?;
    return Ok(board);
}
