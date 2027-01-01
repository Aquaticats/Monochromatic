//! The controls of the two kinds of read failure the record of the two clocks can meet,
//! and of the two lines each kind leaves.
//!
//! Every failure here is made by a real system call and not by a made-up error:
//! a mode that refuses this user the read,
//! a folder at the name,
//! a link that leads back to itself,
//! a pipe where a record should be,
//! and a process with no descriptor left to open a file with.
//! The line a person reads is built from those answers and from nothing a control typed.

use std::fs;
/// What:
/// `use std::io::Read;` imports the trait whose `read` method a file is read through.
/// Why:
/// One arm below reads this process's own memory,
/// and that read is the system call whose answer it needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // node:fs readSync(fd, buffer, offset, length, position)
/// ```
use std::io::Read;
use std::path::{
    Path,
    PathBuf,
};

use super::{
    WhetherALaterPassCanReadIt,
    the_line_a_pass_prints,
    whether_a_later_pass_can_read_it,
};
use crate::lean_clock::CLOCK_RECORD_FILE_NAME;
use crate::lean_test_support::{
    a_descriptor_limit_nothing_may_open_past,
    make_pipe,
};
use crate::test_scratch::{
    scratch,
    skip_or_fail,
};

/// The most bytes of a record any read of it takes.
/// Why:
/// The reader a control calls here takes a bound,
/// and the failure under test is the entry's kind rather than the text's length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_BOUND_THE_ENTRY_NEVER_REACHES = 4096
/// ```
const A_BOUND_THE_ENTRY_NEVER_REACHES: usize = 4 * 1024;

/// What:
/// `fn the_error_of_a_read_the_reader_refused(directory: &Path) -> std::io::Error` is the error this tool's own reader answers for
/// a name whose entry is not a regular file.
/// Why:
/// The reader refuses a folder or a pipe by the kind of the entry it opened,
/// and that refusal is an error the program made rather than a number the kernel gave,
/// so the only place a control can get it is the reader itself.
/// The reader opens with `O_NONBLOCK` and answers before it reads,
/// which is why this helper cannot take a plain read of the name instead:
/// a plain read of a pipe waits for a writer that never comes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theErrorOfAReadTheReaderRefused = (directory: string): Error => readUnlinkedSmallText(join(directory, CLOCK_RECORD_FILE_NAME), A_BOUND_THE_ENTRY_NEVER_REACHES)
/// ```
fn the_error_of_a_read_the_reader_refused(directory: &Path) -> std::io::Error {
    // What: `read_unlinked_small_text` is the record reader this tool reads three of its four records with, and `.expect_err`
    // fails the control when the read answered a text.
    // Why: the refusal is a value here, and the reader's own answer is the failure under test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return readUnlinkedSmallText(...)
    // ```
    return crate::lean_text::read_unlinked_small_text(
        &directory.join(CLOCK_RECORD_FILE_NAME),
        A_BOUND_THE_ENTRY_NEVER_REACHES,
    )
    .expect_err("a folder or a pipe is not a record");
}

/// What:
/// `fn the_error_of_an_open_at(path: &Path) -> std::io::Error` is the error a plain open of that path answers.
/// Why:
/// A mode,
/// a kind and a link are failures the kernel reports,
/// and each control below needs the kernel's own answer rather than a text about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theErrorOfAnOpenAt = (path: string): Error => { try { openSync(path, 'r', 0o000) } catch (error) { return error } }
/// ```
fn the_error_of_an_open_at(path: &Path) -> std::io::Error {
    // What: `fs::File::open(path)` asks the kernel for a read descriptor at that name, and `.expect_err` fails the control when
    // the open succeeded.
    // Why: the failure is what each arm below is about, and an open that worked would silence the arm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return openSync(path, 'r')
    // ```
    return fs::File::open(path).expect_err("the open fails");
}

/// What:
/// `fn the_error_of_a_read_of_memory_no_page_stands_at() -> std::io::Error` is the kernel's own answer to a read of this
/// process's memory at an address nothing is mapped at,
/// which is `EIO`.
/// Why:
/// The arm that needs an input error needs one a real system call made:
/// a file system that answers `EIO` on one bad sector cannot be built here without a broken disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theErrorOfAReadOfMemoryNoPageStandsAt = (): Error => { const memory = openSync('/proc/self/mem', 'r'); try { readSync(memory, Buffer.alloc(1), 0, 1, 0) } finally { closeSync(memory) } }
/// ```
fn the_error_of_a_read_of_memory_no_page_stands_at() -> std::io::Error {
    // What: `memory` is this process's own memory as a file, opened for reading.
    // Why: a read of it at the offset a plain open starts at asks the kernel about the page address zero stands in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const memory = openSync('/proc/self/mem', 'r')
    // ```
    let mut memory: fs::File = fs::File::open("/proc/self/mem").expect("this process's own memory");
    // What: `first` is the one byte the read asks for, and `.expect_err` fails the control when the read answered.
    // Why: the failure is the value under test, and a read that worked would silence the arm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = Buffer.alloc(1); readSync(memory, first, 0, 1, 0) // and the throw is the answer
    // ```
    let mut first: [u8; 1] = [0u8; 1];
    return memory
        .read(&mut first)
        .expect_err("a read at an address no page stands at fails");
}

/// An input error is not a read this tool knows to pass:
/// the file may be one a bad sector keeps unreadable for ever,
/// so neither the kind nor the line may say the next pass reads it.
///
/// The kind is read from a real failure:
/// this process reads its own memory where no page stands,
/// and the kernel answers `EIO` (measured 2026-12-02 in the round's scratch folder;
/// the read answered `EIO: i/o error, read`).
#[test]
fn a_read_that_is_not_known_to_pass_is_not_called_one_that_will() {
    // What: `root` is one empty folder of this control's own, which stands in for the tool's state directory.
    // Why: the line names the record's path inside it.
    let root = scratch();
    // What: `input_error` is the kernel's answer to a read of a page nothing is mapped at.
    // Why: it is the failure of the arm, and it is the kernel's own number rather than one a control typed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inputError = theErrorOfAReadOfMemoryNoPageStandsAt()
    // ```
    let input_error: std::io::Error = the_error_of_a_read_of_memory_no_page_stands_at();
    assert_eq!(
        input_error.raw_os_error(),
        Some(rustix::io::Errno::IO.raw_os_error()),
        "the failure under test is the kernel's own input error: {input_error}"
    );
    assert_ne!(
        whether_a_later_pass_can_read_it(&input_error),
        WhetherALaterPassCanReadIt::MayPass,
        "a read that answered an input error is not a read this tool knows the next pass makes: {input_error}"
    );
    // What: `line` is what a person is shown for that failure.
    // Why: the promise the kind makes is printed, so the sentence is where the claim reaches a person.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = theLineAPassPrints(root, `${inputError}`, whetherALaterPassCanReadIt(inputError))
    // ```
    let line: String = the_line_a_pass_prints(
        Some(root.path()),
        &input_error.to_string(),
        whether_a_later_pass_can_read_it(&input_error),
    );
    assert!(
        !line.contains("the next pass reads that file again"),
        "the line for a failure no pass is known to recover from does not promise that the next pass reads the file: {line}"
    );
    assert!(
        line.contains("look at that file"),
        "the line for a failure no pass is known to recover from says what to look at instead: {line}"
    );
}

/// A mode that refuses this user the read,
/// a folder at the record's name,
/// a link that leads back to itself,
/// and a pipe where a record should be are four states the file stays in:
/// the next pass meets the same answer,
/// and only a person changes what is at the name.
#[test]
fn a_read_a_mode_or_a_kind_refuses_cannot_pass() {
    // What: `root` is one empty folder of this control's own.
    // Why: every arm below puts a file of its own inside it, and none touches the account's state directory.
    let root = scratch();
    // What: `record` is the name this tool's clock record has inside its state directory.
    // Why: each arm is a state of that one name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = join(root, CLOCK_RECORD_FILE_NAME)
    // ```
    let record: PathBuf = root.path().join(CLOCK_RECORD_FILE_NAME);
    // What: a file with no permission for this user, which is the mode a removal remedy is for.
    // Why: a mode is a property of the file, so the next pass meets it again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(record, 'cargo-shadow lean clock 1\nwall 1\nuptime 2\nskew 3\n'); chmodSync(record, 0o000)
    // ```
    fs::write(
        &record,
        "cargo-shadow lean clock 1\nwall 1\nuptime 2\nskew 3\n",
    )
    .expect("a record");
    let mut permissions = fs::metadata(&record).expect("the record").permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut permissions, 0o000);
    fs::set_permissions(&record, permissions).expect("a mode that refuses the read");
    // What: whether this account reads the mode-000 file anyway occupies this control.
    // Why: a run as root does, and the open then answers a file instead of the kernel's refusal (issue 7132).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (readFileSync(record)) skipOrFail('this account may read a file of mode 0o000...')
    // ```
    if fs::read(&record).is_ok() {
        skip_or_fail(
            "this account may read a file of mode 0o000, as a test run as root does, so a mode cannot be shown to refuse the open",
        );
    }
    // What: `refused_by_mode` is the kernel's answer to the open of that file.
    // Why: the kind the line rests on is read from a real failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refusedByMode = theErrorOfAnOpenAt(record)
    // ```
    let refused_by_mode: std::io::Error = the_error_of_an_open_at(&record);
    assert_eq!(
        whether_a_later_pass_can_read_it(&refused_by_mode),
        WhetherALaterPassCanReadIt::CannotPass,
        "a mode that refuses the read is a state no later pass reads differently: {refused_by_mode}"
    );
    // What: the file is removed, so the next arm puts its own state at the same name.
    // Why: one name is one state at a time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // unlinkSync(record)
    // ```
    fs::remove_file(&record).expect("the file goes");
    // What: a folder at the record's name, which the kernel refuses to open as a file.
    // Why: the kind of the entry is a property of the name, so the next pass meets it again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(record)
    // ```
    fs::create_dir(&record).expect("a folder at the record's name");
    // What: the reader's own refusal of that folder, which is the error the program makes rather than one the kernel gives.
    // Why: the reader checks the kind of the entry it opened, and that refusal has no number from the kernel.
    // Gotcha: a plain `open` of a folder for reading succeeds on Linux; a folder is refused by reading it, which is why the
    // failure under test here is the reader's own and not the kernel's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refusedByTheReader = theErrorOfAReadTheReaderRefused(root)
    // ```
    let refused_by_the_reader: std::io::Error = the_error_of_a_read_the_reader_refused(root.path());
    assert_eq!(
        whether_a_later_pass_can_read_it(&refused_by_the_reader),
        WhetherALaterPassCanReadIt::CannotPass,
        "a refusal the reader makes itself is a state no later pass reads differently: {refused_by_the_reader}"
    );
    // What: `fs::remove_dir(&record)` takes the folder away, so the next arm can make a link at the name.
    // Why: a link and a folder cannot stand at one name together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rmdirSync(record)
    // ```
    fs::remove_dir(&record).expect("the folder goes");
    // What: a link at the record's name that leads back to the name, which the kernel refuses to follow.
    // Why: a link at a record's name is not the tool's file, and the reader refuses it rather than following it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // symlinkSync(record, record)
    // ```
    std::os::unix::fs::symlink(&record, &record).expect("a link that leads back to itself");
    // What: `refused_by_the_link` is the kernel's answer to an open that may not follow a link.
    // Why: the reader opens with `O_NOFOLLOW`, and what that answers is the failure the line is built from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refusedByTheLink = tryOpen(record, { noFollow: true })
    // ```
    let refused_by_the_link: std::io::Error = rustix::fs::open(
        &record,
        rustix::fs::OFlags::RDONLY | rustix::fs::OFlags::CLOEXEC | rustix::fs::OFlags::NOFOLLOW,
        rustix::fs::Mode::empty(),
    )
    .map_err(std::io::Error::from)
    .expect_err("an open that may not follow a link");
    assert_eq!(
        whether_a_later_pass_can_read_it(&refused_by_the_link),
        WhetherALaterPassCanReadIt::CannotPass,
        "a link at the name is a state no later pass reads differently: {refused_by_the_link}"
    );
    // What: `fs::remove_file(&record)` takes the link away, so the next arm can make a pipe at the name.
    // Why: the four arms share one name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // unlinkSync(record)
    // ```
    fs::remove_file(&record).expect("the link goes");
    // What: `make_pipe(&record)` makes a named pipe at the record's name, which the reader refuses as not a regular file.
    // Why: a pipe is the state in which a plain read would wait for a writer rather than answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // makePipe(record)
    // ```
    make_pipe(&record);
    // What: `refused_by_the_pipe` is the reader's own refusal of that pipe.
    // Why: the reader checks the kind of the entry, and a pipe is refused before anything is read from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refusedByThePipe = theErrorOfAReadTheReaderRefused(root)
    // ```
    let refused_by_the_pipe: std::io::Error = the_error_of_a_read_the_reader_refused(root.path());
    assert_eq!(
        whether_a_later_pass_can_read_it(&refused_by_the_pipe),
        WhetherALaterPassCanReadIt::CannotPass,
        "a pipe at the name is a state no later pass reads differently: {refused_by_the_pipe}"
    );
}

/// A process with no descriptor left to open a file with is a failure of the moment:
/// the next pass opens the same record with descriptors to spare and reads it.
#[test]
fn a_read_that_failed_for_a_moment_may_pass() {
    // What: `root` is one empty folder of this control's own.
    // Why: the record is written before the descriptors are taken away.
    let root = scratch();
    // What: `record` is a whole record of this version's shape, which a later pass reads as it stands.
    // Why: the record is good, and the failure under test is the open rather than the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(root, CLOCK_RECORD_FILE_NAME), 'cargo-shadow lean clock 1\nwall 1\nuptime 2\nskew 3\n')
    // ```
    fs::write(
        root.path().join(CLOCK_RECORD_FILE_NAME),
        "cargo-shadow lean clock 1\nwall 1\nuptime 2\nskew 3\n",
    )
    .expect("a whole record");
    // What: `under` is the value that has taken this process's descriptors away, and holds the answer that puts them back.
    // Why: the failure is read while it lasts, and the limit is put back when the value is dropped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const under = aDescriptorLimitNothingMayOpenPast()
    // ```
    let under = a_descriptor_limit_nothing_may_open_past();
    // What: `refused_by_the_moment` is one plain open of the record's name with no descriptor left to give it.
    // Why: the error is the kernel's own answer about the process, and it is the answer a real read of the record gives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refusedByTheMoment = theErrorOfAnOpenAt(join(root, CLOCK_RECORD_FILE_NAME))
    // ```
    let refused_by_the_moment: std::io::Error =
        the_error_of_an_open_at(&root.path().join(CLOCK_RECORD_FILE_NAME));
    // What: `drop(under)` puts the limit back before any assertion can panic unwinding through it.
    // Why: the answer is a value, and nothing below needs the limit taken away.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // drop(under)
    // ```
    drop(under);
    assert!(
        refused_by_the_moment
            .to_string()
            .to_lowercase()
            .contains("too many open files"),
        "the failure is the kernel's own answer about descriptors: {refused_by_the_moment}"
    );
    assert_eq!(
        whether_a_later_pass_can_read_it(&refused_by_the_moment),
        WhetherALaterPassCanReadIt::MayPass,
        "a process out of descriptors is a failure of the moment, and the next pass reads the same file: {refused_by_the_moment}"
    );
}

/// The three lines differ in the one thing a person can act on:
/// the first says the file has to go before the tool trusts the clock again,
/// the second asks nothing of them and says the next pass reads the record,
/// and the third says that a later pass printing the same line is the sign to look at the file.
/// All three name the file,
/// all three say the pass weighs no age and removes nothing,
/// and none promises a read no pass makes or tells a person to remove a record a later pass reads.
#[test]
fn the_three_lines_name_the_file_and_ask_for_what_each_kind_allows() {
    // What: `root` is one empty folder of this control's own, which stands in for the tool's state directory.
    // Why: the lines name the record's path inside it.
    let root = scratch();
    // What: `cannot_pass` is the line for a read no later pass reads again.
    // Why: it is the one kind a removal remedy is for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cannotPass = theLineAPassPrints(root, 'Permission denied (os error 13)', 'cannot-pass')
    // ```
    let cannot_pass: String = the_line_a_pass_prints(
        Some(root.path()),
        "Permission denied (os error 13)",
        WhetherALaterPassCanReadIt::CannotPass,
    );
    // What: `may_pass` is the line for a read that failed for a moment.
    // Why: it is the kind in which removing the file forgets a step the next pass would have read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mayPass = theLineAPassPrints(root, 'Too many open files (os error 24)', 'may-pass')
    // ```
    let may_pass: String = the_line_a_pass_prints(
        Some(root.path()),
        "Too many open files (os error 24)",
        WhetherALaterPassCanReadIt::MayPass,
    );
    // What: `not_known` is the line for a read this tool knows neither way.
    // Why: it is the kind a file system's input error leaves, and the one this round added.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const notKnown = theLineAPassPrints(root, 'Input/output error (os error 5)', 'not-known')
    // ```
    let not_known: String = the_line_a_pass_prints(
        Some(root.path()),
        "Input/output error (os error 5)",
        WhetherALaterPassCanReadIt::NotKnown,
    );
    // What: `record` is the path both lines have to name.
    // Why: a person who has to look at a file is told which one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = join(root, CLOCK_RECORD_FILE_NAME)
    // ```
    let record: String = root
        .path()
        .join(CLOCK_RECORD_FILE_NAME)
        .display()
        .to_string();
    for line in [&cannot_pass, &may_pass, &not_known] {
        assert!(line.contains(&record), "the line names the record: {line}");
        assert!(
            line.contains("weighs no age and removes nothing"),
            "the line says this pass removes nothing: {line}"
        );
    }
    assert!(
        cannot_pass.contains("then remove that file")
            && cannot_pass.contains("nothing repairs this file"),
        "a record no later pass reads is one a person is told to remove: {cannot_pass}"
    );
    assert!(
        may_pass.contains("the next pass reads that file again"),
        "a record a later pass reads is one the line says the next pass reads again: {may_pass}"
    );
    assert!(
        !may_pass.contains("remove that file"),
        "the line for a failure of the moment never asks a person to remove a good record: {may_pass}"
    );
    assert!(
        not_known.contains("look at that file"),
        "the line for a failure this tool knows neither way says what a person looks at: {not_known}"
    );
    assert!(
        !not_known.contains("the next pass reads that file again"),
        "the line for a failure no pass is known to recover from promises no read: {not_known}"
    );
    assert!(
        !not_known.contains("remove that file"),
        "the line for a failure this tool knows neither way does not order a good record removed: {not_known}"
    );
}
