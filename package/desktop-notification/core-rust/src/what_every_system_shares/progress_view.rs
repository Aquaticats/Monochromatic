//! What the progress of a running job shows,
//! the same on every system.

/// Imports the identity that names the app to the desktop.
use crate::what_every_system_shares::notice::AppIdentity;

/// What:
///     `ProgressView` is everything a progress indicator shows at one moment.
///     `u32` is an unsigned 32 bit number (not `usize`,
///     which differs between machines,
///     while the bus message has a fixed width).
/// Why:
///     Two views compare equal when nothing changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProgressView = { percent: number; text: string; paused: boolean };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgressView {
    /// Whole percent from 0 to 100.
    pub percent: u32,
    /// The count line,
    /// for example `412 of 1,218`.
    pub text: String,
    /// True while the person has paused the job.
    pub paused: bool,
}

/// How a job ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProgressEnd {
    /// The job did all of its work.
    Finished,
    /// The app stopped the indicator before the job ended;
    /// nothing is reported to the person.
    Stopped,
    /// The job failed;
    /// the message is shown where the system shows failed jobs.
    Failed(
        /// What the person reads.
        String,
    ),
}

/// The words of the Pause button.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PauseWords {
    /// The button while the job runs.
    pub pause: String,
    /// The button while the job is paused.
    pub resume: String,
}

/// What stays the same for every job of one kind.
/// `Option<PauseWords>` is "words or nothing",
/// TypeScript's `PauseWords | undefined`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgressLook {
    /// The app's identity for the desktop.
    pub identity: AppIdentity,
    /// The title of the indicator.
    pub title: String,
    /// The Pause button's words;
    /// `None` for a job that cannot be paused.
    pub pause: Option<PauseWords>,
}

/// What the person did with a progress indicator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgressAction {
    /// Pause was pressed.
    PauseAsked,
    /// Resume was pressed.
    ResumeAsked,
    /// The indicator was dismissed.
    Dismissed,
}
