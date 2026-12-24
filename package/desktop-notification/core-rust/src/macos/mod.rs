//! macOS:
//! notifications through `UNUserNotificationCenter`.
//!
//! The files,
//! each using only those listed before it:
//! `center`,
//! `board`,
//! `system_center`,
//! `shared_board`,
//! `poster`,
//! `progress`,
//! and for the tests `recording_center`.

/// The seam to the system's center:
/// what is asked of it,
/// and in which words.
mod center;
/// What is up,
/// what is offered and what a press does.
mod board;
/// The real center and the delegate that hears presses.
mod system_center;
/// The one board of this process.
mod shared_board;
/// Post,
/// replace and withdraw.
mod poster;
/// The progress of a running job.
mod progress;

/// Offers what every system has.
pub use poster::{
    Poster,
    Shown,
};
/// Offers the progress of a job.
pub use progress::{
    ProgressNotification,
    ProgressSignal,
};

/// A center that records its calls,
/// for the tests.
#[cfg(test)]
mod recording_center;
