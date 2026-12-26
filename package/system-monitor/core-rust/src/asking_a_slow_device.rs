//! What:
//!     Asks a device for its numbers on a thread of its own,
//!     and gives up waiting after a while.
//! Why:
//!     The kernel hands some reads on to the device and waits for it.
//!     For the temperature of an NVMe disk it sends a command each time
//!     (`nvme_hwmon_read` in `drivers/nvme/host/hwmon.c`),
//!     and Amazon's local disks answer only one of those every half second once a few came in a row
//!     (`doc/troubleshooting/amazon-local-disks-answer-one-temperature-read-every-half-second.md`).
//!     Read one after the other,
//!     one such device would hold up all other readings.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Question { ask(): void; takeLate(): Numbers | undefined; answerBy(until: number): Promise<Numbers | undefined> }
//! ```

/// The reader of a file with one number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { numberIn } from './folders_of_the_kernel.ts';
/// ```
use crate::folders_of_the_kernel::number_in;
/// What:
///     `PathBuf` is a path that belongs to its holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;
/// What:
///     `Arc` shares one value between threads,
///     and `channel` hands a value from one thread to another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { port1, port2 } = new MessageChannel();
/// ```
use std::sync::{
    Arc,
    mpsc::{
        Receiver,
        channel,
    },
};
/// What:
///     `Instant` is a moment on a clock that never goes back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `performance.now()`.
/// ```
use std::time::Instant;

/// The number of each file,
/// or `None` for one that has none,
/// in the order of the files.
pub type Numbers = Vec<Option<f64>>;

/// What:
///     The files of one device,
///     and the question that is still open.
/// Why:
///     A device that has not answered yet is not asked again,
///     so a device that never answers costs one waiting thread and not one more each second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Question { #files: string[]; #open?: Promise<Numbers>; }
/// ```
#[derive(Debug)]
pub struct Question {
    /// The files the device answers with.
    files: Arc<[PathBuf]>,
    /// Where the answer arrives,
    /// or `None` when nothing was asked.
    open: Option<Receiver<Numbers>>,
}

/// The methods of a question.
impl Question {
    /// A question about these files that nobody asked yet.
    pub fn about(files: Vec<PathBuf>) -> Self {
        return Self {
            files: Arc::from(files),
            open: None,
        };
    }

    /// What:
    ///     Asks,
    ///     unless the last question is still open.
    pub fn ask(&mut self) {
        if self.open.is_some() {
            return;
        }
        let (sender, receiver) = channel();
        // `Arc::clone` makes one more owner of the same list, for the thread.
        let files: Arc<[PathBuf]> = Arc::clone(&self.files);
        let started = std::thread::Builder::new()
            .name("ask-a-device".to_string())
            .spawn(move || {
                let mut numbers: Numbers = Vec::with_capacity(files.len());
                for file in files.iter() {
                    numbers.push(number_in(file));
                }
                // This fails only when nobody waits for the answer any more.
                let _ = sender.send(numbers);
            });
        match started {
            Ok(_thread) => self.open = Some(receiver),
            Err(error) => {
                tracing::debug!(%error, "a device could not be asked, because no thread could be started");
            }
        }
    }

    /// What:
    ///     The answer to a question of an earlier look,
    ///     when it has arrived.
    ///     It never waits.
    pub fn take_late(&mut self) -> Option<Numbers> {
        // `try_recv` answers at once, with an error when nothing is there.
        let numbers: Numbers = self.open.as_ref()?.try_recv().ok()?;
        self.open = None;
        return Some(numbers);
    }

    /// What:
    ///     The answer,
    ///     or `None` when the device has not given it by then.
    ///     The question stays open in that case.
    pub fn answer_by(
        &mut self,
        until: Instant,
    ) -> Option<Numbers> {
        // `saturating_duration_since` gives zero when the time is already past.
        let left = until.saturating_duration_since(Instant::now());
        let numbers: Numbers = self.open.as_ref()?.recv_timeout(left).ok()?;
        self.open = None;
        return Some(numbers);
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "asking_a_slow_device_tests.rs"]
mod tests;
