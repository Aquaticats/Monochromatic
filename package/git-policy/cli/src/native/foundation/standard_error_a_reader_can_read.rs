//! What:
//!  Whether the stream a command says its words on can carry them to a reader at all:
//!  the null device takes every byte and leaves nobody who reads them,
//!  and a record of a failed push whose words went there must stay for the next command.
//! Why:
//!  A record of a failed push is taken only once its words are out
//! (`push_failure_notice_shown_then_removed.rs`),
//! and the write answers that the bytes are out whenever the kernel took them.
//!  A write to the null device is answered so,
//! with every byte discarded,
//! so a command whose standard error is the null device takes a record whose words nobody read.
//!  A prompt,
//!  an editor or a person's own `2>/dev/null` is the shape that does it:
//!  on 2026-11-29 a read of `0.6.1-alpha.57` found a `status --short --branch 2>/dev/null` taking the refusal of a push,
//! and the plain status after it printing nothing
//! (`doc/release-pass-findings-2026-11-27.md`,
//! "The alpha.57 read's Medium 1").
//!  A pipe nobody drains is not this file's subject:
//!  the thread that writes the line answers that the line did not reach the stream
//! (rule `WARNING_WRITE_CEILING`,
//! `standard_error_off_the_calling_thread.rs`),
//! and the record stays already.
//!  A stream that cannot be read at all,
//!  and a machine whose `/dev/null` cannot be looked at,
//!  are answered as able to carry the words,
//!  because a record kept on a guess would wait for a command that may never come.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const carriesItsWords = (descriptor) => !isTheNullDevice(fstat(descriptor));
//! ```

/// The device number and the type of an open stream,
/// which `fstat` answers.
use rustix::fs::FileType;
/// The borrowed descriptor a caller asks about,
/// which every open stream is.
use std::os::fd::AsFd;

/// What:
///  Whether this process's standard error can carry a line to a reader.
/// Why:
///   Every record a command shows and then takes is written there,
///  so a command whose words go nowhere shows none and takes none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wordsReachAPerson = carriesItsWords(stderr);
/// ```
pub(crate) fn standard_error_carries_its_words() -> bool {
    return carries_its_words(&std::io::stderr());
}

/// What:
///  Whether the open stream `file` can carry a line to a reader:
///  every stream but the null device can,
///  and a descriptor whose kind cannot be read is taken as able to.
/// Why:
///   The null device is the one stream a write to which is answered as delivered while every byte is thrown away,
///  so it is the one case a command can tell apart from a reader that keeps up.
///  A stream that cannot be asked keeps today's answer,
///  which shows the words and takes the record:
///  a command that keeps every record on a guess leaves them for a command that may never run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const carriesItsWords = (file) => !isTheNullDevice(fstat(file));
/// ```
pub(crate) fn carries_its_words(file: &impl AsFd) -> bool {
    let Ok(opened) = rustix::fs::fstat(file) else {
        return true;
    };
    return !is_the_null_device(&opened);
}

/// What:
///  Whether an open stream is the null device.
/// Why:
///   The null device is a character device,
///  and the name `/dev/null` may be any node the machine made it,
///  so the answer is the device number the kernel reports for both,
///  never the name alone.
///  A machine without `/dev/null` answers no,
///  which leaves such a stream read as one that carries its words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isTheNullDevice = (opened) => kindOf(opened) === 'character' && opened.rdev === stat('/dev/null').rdev;
/// ```
fn is_the_null_device(opened: &rustix::fs::Stat) -> bool {
    if FileType::from_raw_mode(opened.st_mode) != FileType::CharacterDevice {
        return false;
    }
    let Ok(null_device) = rustix::fs::stat("/dev/null") else {
        return false;
    };
    return opened.st_rdev == null_device.st_rdev;
}

/// The stream's own behaviour is a control in the test module.
#[cfg(test)]
#[path = "standard_error_a_reader_can_read_tests.rs"]
mod tests;
