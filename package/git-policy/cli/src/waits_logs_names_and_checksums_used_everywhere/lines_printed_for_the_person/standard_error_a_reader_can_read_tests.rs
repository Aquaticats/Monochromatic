//! Controls for the stream a command says its words on:
//! the null device carries them to nobody,
//! and a pipe,
//! a plain file and a terminal carry them to a reader.

use super::{
    carries_its_words,
    is_the_null_device,
};
use std::os::fd::FromRawFd;

/// What:
///  The null device is a stream no line reaches a reader from,
/// and every other stream a command writes its standard error to is one a reader can read.
/// Why:
///   A record is taken only once its words are out,
///  and a write to the null device is answered as delivered while every byte is discarded:
///  a command that read the null device as a stream with a reader takes a record whose words nobody read.
///  The other three are the shapes a command's standard error really takes:
///  a pipe a harness reads,
///  a file a person redirected it into,
///  and a terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('streams', () => { expect(carriesItsWords(nullDevice)).toBe(false); expect(carriesItsWords(pipe)).toBe(true); expect(carriesItsWords(file)).toBe(true); expect(carriesItsWords(terminal)).toBe(true) })
/// ```
#[test]
fn the_null_device_carries_no_word_and_every_other_stream_carries_them() {
    let root: std::path::PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("standard-error-a-reader-can-read");
    let null_device: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/null")
        .expect("the null device opens for writing");
    assert!(
        !carries_its_words(&null_device),
        "the null device takes every byte and leaves no reader"
    );
    let (pipe_writer, _pipe_reader) = std::io::pipe().expect("a pipe");
    assert!(
        carries_its_words(&pipe_writer),
        "a pipe carries a line to whoever reads it"
    );
    let file: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(root.join("standard-error.txt"))
        .expect("a plain file");
    assert!(
        carries_its_words(&file),
        "a file a person redirected standard error into is read afterwards"
    );
    let terminal: std::fs::File = a_terminal();
    assert!(
        carries_its_words(&terminal),
        "a terminal is where a person reads the words"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// What:
///  The answer is the device the kernel reports and not the name:
/// the null device is the null device,
/// and the zero device beside it,
/// which is a character device that keeps no line either,
/// is not.
/// Why:
///   A machine whose null device stands behind a name of its own is answered the same,
///  and the zero device proves the answer is not "every character device",
///  which would keep every record on a terminal and on the zero device alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('devices', () => { expect(isTheNullDevice(fstat(null))).toBe(true); expect(isTheNullDevice(fstat(zero))).toBe(false) })
/// ```
#[test]
fn the_answer_is_the_device_the_kernel_reports_and_not_the_name() {
    let null_device: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/null")
        .expect("the null device opens for writing");
    let described: rustix::fs::Stat =
        rustix::fs::fstat(&null_device).expect("the null device's own facts");
    assert!(
        is_the_null_device(&described),
        "the null device is the null device"
    );
    let zero_device: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/zero")
        .expect("the zero device opens for writing");
    let the_zero_device: rustix::fs::Stat =
        rustix::fs::fstat(&zero_device).expect("the zero device's own facts");
    assert!(
        !is_the_null_device(&the_zero_device),
        "another character device is not the null device"
    );
}

/// What:
///  A terminal of this control's own,
/// as a person's standard error is.
/// Why:
///   A terminal is the one stream a person reads the words on,
///  and it is a character device as the null device is,
///  so a control without one would leave that branch of the answer unproven.
///  The descriptors come from a pseudo-terminal of the control's own,
///  which belongs to this control and to no session of the machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aTerminal = () => { const pair = openpty(); return pair.slave }
/// ```
fn a_terminal() -> std::fs::File {
    let mut master: libc::c_int = 0;
    let mut slave: libc::c_int = 0;
    // SAFETY: `openpty` writes one descriptor per out-pointer, and the null name, termios and window pointers are
    //  the values its own manual allows.
    let opened: libc::c_int = unsafe {
        libc::openpty(
            &raw mut master,
            &raw mut slave,
            std::ptr::null_mut(),
            std::ptr::null(),
            std::ptr::null(),
        )
    };
    assert_eq!(opened, 0, "a pseudo-terminal for this control");
    // SAFETY: both descriptors were just returned by `openpty` and nothing else owns them, so each `File` takes one
    //  over.
    let _master: std::fs::File = unsafe { std::fs::File::from_raw_fd(master) };
    return unsafe { std::fs::File::from_raw_fd(slave) };
}
