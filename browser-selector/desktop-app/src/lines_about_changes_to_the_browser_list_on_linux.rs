//! The bounded log lines about changes to the browser list:
//! the fixed texts the tests and a log reader look for,
//! the counter that stops the log after a hundred change lines,
//! and the one line that says the browser list cannot be followed.

/// A shared flag and the memory ordering used to set it.
/// What:
///     `AtomicBool` is a bool one thread can change while others read it without a lock;
///     its siblings are `AtomicUsize`,
///     `AtomicU64` and `AtomicPtr`.
///     `Ordering::AcqRel` says that reads and writes before the change stay before it
///     and reads and writes after it stay after it.
/// Why:
///     `log_cannot_follow` sets one shared flag so the cannot-follow line is written once per server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Atomics and locks: `const logged = { value: false }; if (logged.value) return; logged.value = true;`
/// ```
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};

/// A program's own lines.
/// What:
///     `write_line` writes a line to standard error and never ends the program over it.
/// Why:
///     The server says in its log when it reads the list again or cannot follow it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeLine } from '@monochromatic-dev/browser-selector/lines';
/// ```
use browser_selector_shared_by_client_and_server::lines_written_to_standard_error::write_line;

/// What:
///     The line the server writes when it cannot follow a folder of the browser list.
///     `&str` is borrowed text built into the program.
/// Why:
///     Each test and a reader of the log look for the same words;
///     one constant keeps them the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CANNOT_FOLLOW = 'cannot be followed';
/// ```
const CANNOT_FOLLOW: &str = "cannot be followed";

/// What:
///     The line the server writes each time it reads the list again in the background.
///     The tests count it over idle seconds;
///     a reader of the log sees how often and how long a reading took.
/// Why:
///     One constant keeps the log and the tests from drifting apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const READ_AGAIN = 'browser list read again';
/// ```
pub(crate) const READ_AGAIN: &str = "browser list read again";

/// What:
///     The line the server writes when a burst of changes cannot alter the browser list.
///     The tests wait for it to see that a quiet change was handled;
///     a reader of the log sees that the server woke and read nothing.
/// Why:
///     One constant keeps the log and the tests from drifting apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHANGE_IGNORED = 'browser list change ignored';
/// ```
pub(crate) const CHANGE_IGNORED: &str = "browser list change ignored";

/// What:
///     How many lines about changes one server writes in its life.
/// Why:
///     A running browser writes its files for as long as it is used,
///     and the server's log stands in the runtime folder,
///     which is memory.
///     The first lines say that following works;
///     a hundred of them are a few kilobytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LINES_ABOUT_CHANGES = 100;
/// ```
pub(crate) const LINES_ABOUT_CHANGES: usize = 100;

/// What:
///     The lines about changes that may still be written.
///     `usize` is a whole number that is never negative,
///     the type Rust counts things with.
/// Why:
///     The reading thread owns it,
///     so no lock is needed for the count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LinesAboutChanges { left = LINES_ABOUT_CHANGES; }
/// ```
pub(crate) struct LinesAboutChanges {
    /// How many lines are left.
    pub(crate) left: usize,
}

/// Writing one of them.
impl LinesAboutChanges {
    /// What:
    ///     Writes `line` to the log while lines are left,
    ///     and says after the last one that no more follow.
    ///     `&mut self` lends the count for changing it.
    /// Why:
    ///     Someone who reads the log later must not take the silence for a server that stopped following.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// write(line: string): void
    /// ```
    pub(crate) fn write(
        &mut self,
        line: &str,
    ) {
        if self.left == 0 {
            return;
        }
        self.left -= 1;
        write_line(line);
        if self.left == 0 {
            write_line(
                "picker server: further changes to the browser list are followed and not written here",
            );
        }
    }
}

/// What:
///     Writes the one line that says the browser list cannot be followed and is read for each link.
///     `logged` is the shared flag that makes it one line per server;
///     `reason` is the text that says what could not be followed.
/// Why:
///     When something cannot be followed,
///     the server behaves as before and says so once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function logCannotFollow(logged: { value: boolean }, reason: string): void;
/// ```
pub(crate) fn log_cannot_follow(
    logged: &AtomicBool,
    reason: &str,
) {
    // `.swap(true, ...)` sets the flag and answers what it held.
    if logged.swap(true, Ordering::AcqRel) {
        return;
    }
    write_line(&format!(
        "picker server: the browser list {CANNOT_FOLLOW} ({reason}): reading it again for each link"
    ));
}
