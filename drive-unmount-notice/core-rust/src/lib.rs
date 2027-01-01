//! Tells a program when the drive holding a path is about to be unmounted or ejected,
//! and when it is mounted again or has gone without notice.
//! It never holds the drive:
//! no file,
//! folder or watch on it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `notice.rs`:
//!   what a caller is told,
//!   and the word it gives back.
//! - `state.rs`:
//!   what is known about the watched drive,
//!   and which notice each change produces.
//! - `linux_udisks_list.rs`:
//!   UDisks' names and its list of every object.
//! - `linux_sandbox.rs`:
//!   where the drive of a folder seen from a sandbox lies.
//! - `linux.rs`:
//!   UDisks on the system bus.
//! - `mac_frameworks.rs`:
//!   the system functions macOS needs.
//! - `mac.rs`:
//!   DiskArbitration.
//! - `windows_change.rs`:
//!   what a device message means.
//! - `windows_volume.rs`:
//!   the volume's names,
//!   handle and registrations.
//! - `windows.rs`:
//!   the hidden window.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { type Notice, Answer } from './notice.ts';
//! export function watchVolume(path: string, answerDeadlineMs: number): Watch
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///     `#[cfg(..)]` compiles the next item only when the condition holds.
/// Why:
///     Each system's code exists only in a build for it.
#[cfg(target_os = "linux")]
mod linux;
/// The drive of a folder seen from a sandbox.
#[cfg(target_os = "linux")]
mod linux_sandbox;
/// Its tests,
/// against a private bus.
#[cfg(all(test, target_os = "linux"))]
mod linux_sandbox_tests;
/// Tests of the Linux code against a private bus.
#[cfg(all(test, target_os = "linux"))]
mod linux_tests;
/// The list of every object UDisks knows.
#[cfg(target_os = "linux")]
mod linux_udisks_list;
/// DiskArbitration.
#[cfg(target_os = "macos")]
mod mac;
/// The declared macOS system functions.
#[cfg(target_os = "macos")]
mod mac_frameworks;
/// Tests of macOS against a disk image they make.
#[cfg(all(test, target_os = "macos"))]
mod mac_tests;
/// What a caller is told.
mod notice;
/// The record of the watched drive.
mod state;
/// Tests of the order of notices.
#[cfg(test)]
mod state_tests;
/// The hidden window.
#[cfg(windows)]
mod windows;
/// The meaning of device messages,
/// also compiled for its test on every system.
#[cfg(any(windows, test))]
mod windows_change;
/// Tests of that meaning.
#[cfg(test)]
mod windows_change_tests;
/// The volume behind the window.
#[cfg(windows)]
mod windows_volume;

/// What:
///     `pub use` passes names on to users of the crate,
///     like `export { } from`.
/// Why:
///     The two types are the whole vocabulary of a caller.
pub use notice::{
    Answer,
    Notice,
};

/// The system's code under one name.
#[cfg(target_os = "linux")]
use linux as platform;
/// The system's code under one name.
#[cfg(target_os = "macos")]
use mac as platform;
/// The system's code under one name.
#[cfg(windows)]
use windows as platform;
/// Any other system can tell nothing.
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
mod platform {
    /// There is never a session here.
    pub(crate) enum Session {}

    /// Say that this system is not one of the three.
    pub(crate) fn start(
        _path: &std::path::Path,
        _deadline: std::time::Duration,
        _notices: std::sync::mpsc::Sender<crate::Notice>,
    ) -> Result<Session, String> {
        return Err(String::from("this operating system is not supported"));
    }
}

/// Import paths.
/// What:
///     `Path` is a borrowed file path (owned sibling:
/// `PathBuf`).
/// Why:
///     The caller only lends the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::Path;
/// Import the queue between threads.
/// What:
///     `mpsc` is a channel;
/// `Receiver` its reading end.
/// Why:
///     A caller takes notices when it is ready for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new MessageChannel();
/// ```
use std::sync::mpsc::{
    self,
    Receiver,
};
/// Import lengths of time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number;
/// ```
use std::time::Duration;

/// One watched drive.
/// Dropping it ends the watch.
/// What:
///     `Option<platform::Session>` is the system's open connection,
/// or nothing when none could be had.
/// Why:
///     The session must live as long as the caller listens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Watch implements Disposable { nextNotice(): Notice | undefined }
/// ```
pub struct Watch {
    /// The notices not yet taken.
    notices: Receiver<Notice>,
    /// Held only for what dropping it does.
    _session: Option<platform::Session>,
}

/// Taking notices.
impl Watch {
    /// Wait for the next notice;
    /// `None` when no more can come.
    /// What:
    ///     `recv` blocks until a message arrives;
    /// `ok()` turns "the sender is gone" into `None`.
    /// Why:
    ///     A program usually gives this its own thread.
    pub fn next_notice(&self) -> Option<Notice> {
        return self.notices.recv().ok();
    }

    /// Wait at most `wait` for the next notice.
    pub fn next_notice_within(
        &self,
        wait: Duration,
    ) -> Option<Notice> {
        return self.notices.recv_timeout(wait).ok();
    }
}

/// Watch the drive that holds `path`.
///
/// `answer_deadline` is how long macOS and Windows are kept waiting for [`Answer::closed`].
/// A watch that cannot be had gives one [`Notice::CannotTell`] and nothing else.
///
/// What:
///     `#[must_use]` makes the compiler warn when the result is thrown away.
/// Why:
///     A dropped watch watches nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function watchVolume(path: string, answerDeadlineMs: number): Watch
/// ```
#[must_use]
pub fn watch_volume(
    path: &Path,
    answer_deadline: Duration,
) -> Watch {
    let (sender, notices) = mpsc::channel();
    // What: `clone` makes a second sending end of the same queue; `match` takes the success or the failure.
    // Why: this function keeps one end to report a failure with.
    match platform::start(path, answer_deadline, sender.clone()) {
        Ok(session) => {
            return Watch {
                notices,
                _session: Some(session),
            };
        }
        Err(reason) => {
            tracing::warn!(
                tag = "driveUnmountNotice",
                reason,
                "cannot tell when the drive goes"
            );
            // What: `is_err` checks the send, which cannot fail while `notices` lives.
            if sender
                .send(Notice::CannotTell {
                    reason,
                })
                .is_err()
            {
                tracing::error!(tag = "driveUnmountNotice", "the notice queue is closed");
            }
            return Watch {
                notices,
                _session: None,
            };
        }
    }
}
