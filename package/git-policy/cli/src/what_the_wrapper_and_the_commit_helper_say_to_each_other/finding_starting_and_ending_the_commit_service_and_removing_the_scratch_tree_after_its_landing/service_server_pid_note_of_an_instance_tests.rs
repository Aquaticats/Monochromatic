//! Controls of the note that names an instance's service:
//! its text,
//! its reading,
//! the birth identity that tells a reused number apart from the process that wrote it,
//! the two writes of one note that meet at once,
//! and the note's own life beside the address a service bound.

use super::*;
/// What:
///  A boot identifier this machine is not in:
///  thirty-two lowercase hexadecimal digits,
///  the spelling a boot ID is written in.
/// Why:
///  The boot part of a note's identity is what tells a note an ended boot wrote from this boot's,
///  and a control of that part needs one boot that is certainly another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANOTHER_BOOT = '00000000000000000000000000000001';
/// ```
const ANOTHER_BOOT: &str = "00000000000000000000000000000001";

/// What:
///  `Duration` is a length of time,
///  kept as a count of nanoseconds and a count of seconds;
///  the siblings a reader might expect are `Instant` (a moment) and `SystemTime` (a wall clock).
/// Why:
///  The control's own waits are stated as spans,
///  which a channel's `recv_timeout` takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // milliseconds, as `node` reads them
/// ```
use std::time::Duration;

/// The instance these controls write a note for:
/// a worktree's own name,
/// as `service_instance.rs` makes one,
/// here one the controls make up because no worktree of the run is named.
const INSTANCE: &str = "3f9a";

/// The longest a socket's path may be on this kernel:
/// one byte under the 108 bytes a `sockaddr_un` holds for `sun_path`.
const LONGEST_SOCKET_PATH: usize = 107;

/// The room a socket's own name takes below the folder it stands in:
/// its one character and the slash before it.
const SOCKET_NAME_ROOM: usize = 2;

/// The name of the socket inside its folder:
/// one byte,
/// so the path one socket address carries keeps that byte and the separator before it for the socket itself.
const SOCKET_NAME: &str = "s";

/// How many writers meet at one note in a round of `two_writes_of_one_note_at_once_both_succeed`:
/// the two services of one instance a worktree made again can have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WRITERS = 2;
/// ```
const WRITERS: usize = 2;

/// What:
///  How long a writer waits for its go message,
///  and the control for both ready messages.
/// Why:
///   Far past the few microseconds this needs,
///  so only a control that lost a message reaches it,
///  and it is the control's own bound and no promise of the code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_MEETING = 30_000;
/// ```
const A_MEETING: Duration = Duration::from_secs(30);

/// How many pairs of writes meet in `two_writes_of_one_note_at_once_both_succeed`:
/// a few rounds,
/// so the meeting is the state of the test and not a run of load.
const WRITE_ROUNDS: usize = 8;

/// What:
///  A folder of this control's own whose socket path fits a socket address,
///  made and removed by this thread's fixtures.
/// Why:
///   One socket address carries `LONGEST_SOCKET_PATH` bytes of path,
///  and a fixture folder under the build directory is far longer than that,
///  so the folder stands in a place this account offers for short names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = runtimeDirectoryParent('pn-', LONGEST_SOCKET_PATH - SOCKET_NAME_ROOM);
/// ```
fn socket_folder() -> PathBuf {
    return crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::runtime_directory_folders::runtime_directory_parent(
        "pn-",
        LONGEST_SOCKET_PATH - SOCKET_NAME_ROOM,
    );
}

/// What this process's own number is,
/// as a note holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ownPid = process.pid;
/// ```
fn own_pid() -> i32 {
    return i32::try_from(std::process::id()).expect("this process's number fits a note");
}

/// The birth identity this process's own record holds,
/// which is what a note of this process must name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const birth = processBirthIdentity(process.pid); // 'linux:8423337'
/// ```
fn own_birth() -> Option<String> {
    return monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity(i64::from(own_pid()))
        .expect("this process's record is readable");
}

/// What:
///  What the note of this process names is this process.
/// Why:
///   The note is the only record of which process serves a worktree,
///  so the number it holds and the birth it holds must be the writer's own;
///  a note that named the number alone would be a note any later process could inherit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write(note, process.pid); const written = read(note); expect(written.pid).toBe(process.pid); expect(written.identity).toBe(birth);
/// ```
#[test]
fn the_note_names_the_process_that_wrote_it() {
    let root: PathBuf = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("pid-note-written");
    let note: PathBuf = path(root.as_path(), INSTANCE);
    write(note.as_path(), own_pid()).expect("the note is written");
    let written: ServerProcess = read(note.as_path()).expect("the note reads back");
    assert_eq!(
        written.pid,
        own_pid(),
        "the note names the process whose number wrote it"
    );
    // What: `split_identity` cuts the note's identity into its birth, its boot, its PID namespace and its machine.
    // Why: the birth is the first part and the one the kernel's record of a process is compared with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = splitIdentity(written.identity);
    // ```
    let named: HolderParts<'_> = split_identity(written.identity.as_str());
    assert_eq!(
        own_birth().as_deref(),
        Some(named.birth),
        "the birth at the front of the note's identity is this process's own, which is what makes the number safe to signal"
    );
    // What: the boot part is this host's own boot, written the way a lock's record writes it.
    // Why: a note that named no boot could not be told from one a reboot left, so the ending would end nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(named.boot).toBe(currentBootId());
    // ```
    assert_eq!(
        named.boot,
        Some(current_boot_id()),
        "the identity the note holds names the boot it was written in"
    );
    remove(note.as_path());
    assert!(
        read(note.as_path()).is_none(),
        "a removed note names nothing"
    );
}

/// What:
///  A note whose identity is another birth names a process that is gone,
///  although its number is this one's.
/// Why:
///   The kernel gives a number back after the process that held it ended,
///  so a note a killed service left names whatever holds the number now unless the birth is compared.
///  This is the comparison the ending makes,
///  and the two facts it compares are the note's own text and the kernel's record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write(note, `${process.pid} linux:000000\n`); expect(read(note).identity).not.toBe(birth);
/// ```
#[test]
fn a_note_with_another_birth_names_nothing() {
    let root: PathBuf = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("pid-note-reused");
    let note: PathBuf = path(root.as_path(), INSTANCE);
    let note_of_another_birth: String = format!("{} linux:000000\n", own_pid());
    std::fs::write(note.as_path(), note_of_another_birth).expect("a note of another birth");
    let written: ServerProcess = read(note.as_path()).expect("the note reads back");
    // What: the birth part of that note's identity, which is the fact the kernel's record is compared with.
    // Why: the identity goes on with this boot, the PID namespace and the machine, so the birth is the part to compare.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = splitIdentity(written.identity);
    // ```
    let named: HolderParts<'_> = split_identity(written.identity.as_str());
    assert_ne!(
        own_birth().as_deref(),
        Some(named.birth),
        "the same number with another birth is another process, so this note names nothing that is there"
    );
}

/// What:
///  A text that is not a note names nothing,
///  so a file someone else put there is never a reason to signal a process.
/// Why:
///   The folder of the address is this account's and any program of it may leave a file there;
///  a reader that guessed a number out of one would end a program the person did not ask it to end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(parse('')).toBeUndefined(); expect(parse('nonsense\n')).toBeUndefined(); expect(parse('12 linux:99\n')).toEqual({ pid: 12, identity: 'linux:99' });
/// ```
#[test]
fn text_that_is_not_a_note_names_nothing() {
    assert!(parse("").is_none(), "an empty file is no note");
    assert!(
        parse("nonsense\n").is_none(),
        "text with no number and no birth is no note"
    );
    assert!(
        parse("12 linux:99\n").is_some(),
        "a number, a space and a birth are the whole of a note"
    );
}

/// What:
///  Two writes of one note at once both succeed,
///  and the note names one of the two processes.
/// Why:
///  The review of `567ae37198` (finding 2),
///  measured here through the pruning control of two services started at once:
///  every write took the same `<instance>.pid.writing` before its rename,
///  so one write renamed the other's file away and the other's rename failed with `ENOENT`,
///  which the service then reported as an address it could not keep.
///  Both writers reach their write before either is let go,
///  so the meeting is the state of the test and not a chance this host's scheduler gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await Promise.all([write(note, pid), write(note, pid)]); expect(read(note)).toBeDefined();
/// ```
#[test]
fn two_writes_of_one_note_at_once_both_succeed() {
    let root: PathBuf = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("pid-note-two-writers");
    let note: PathBuf = path(root.as_path(), INSTANCE);
    // What: `0..WRITE_ROUNDS` is a counted loop over the rounds, and `WRITE_ROUNDS` says how many pairs of writes meet.
    // Why: one pair can meet by chance in an order where both succeed; several rounds make the meeting the state of the test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let round = 0; round < WRITE_ROUNDS; round++) { … }
    // ```
    for round in 0..WRITE_ROUNDS {
        // What:
        //  `mpsc::channel::<()>()` is a one-way queue of messages, here of a message that carries nothing;
        //  `Sender` is the writing end and `Receiver` the reading one.
        // Why:
        //  A message is how this control says "I am at the write" and "go",
        //  and both of those are waits with a bound of their own, which a gate of threads does not give.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [readySender, readyReader] = new Channel<void>();
        // ```
        let (ready, said_ready): (std::sync::mpsc::Sender<()>, std::sync::mpsc::Receiver<()>) =
            std::sync::mpsc::channel();
        // What: `Vec` is an owned growable list, here of one "go" message's writing end for each writer.
        // Why: each writer reads its own queue, so neither can take the other's message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const letsGo: Sender<void>[] = [];
        // ```
        let mut lets_go: Vec<std::sync::mpsc::Sender<()>> = Vec::new();
        // What: `Vec<JoinHandle<std::io::Result<()>>>` is the list of the writers' handles, each answering what its write answered.
        // Why: the control reads both writes' own answers, so a write that failed is the control's failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const writers: Promise<Result>[] = [];
        // ```
        let mut threads: Vec<std::thread::JoinHandle<std::io::Result<()>>> = Vec::new();
        for _writer in 0..WRITERS {
            // What: `channel::<()>()` makes this writer's own "go" queue, and `let_go` is its writing end.
            // Why: the test thread releases each writer on its own queue, so one message cannot wake both.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [letGo, going] = new Channel<void>();
            // ```
            let (let_go, going): (std::sync::mpsc::Sender<()>, std::sync::mpsc::Receiver<()>) =
                std::sync::mpsc::channel();
            lets_go.push(let_go);
            // What: `clone()` gives this writer its own handle to the one "ready" queue, and `note.clone()` its own path.
            // Why: both writers say they are ready on one queue, which is what the test thread counts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const said = ready; const written = note;
            // ```
            let said: std::sync::mpsc::Sender<()> = ready.clone();
            let written: PathBuf = note.clone();
            // What:
            //  `thread::spawn` starts one thread, `move` takes the three handles into it,
            //  `send(())` offers the ready message and `recv_timeout` waits for the go message at most `A_MEETING`.
            // Why:
            //  The writer stands at its write when it sends, so both are at the write before either goes on.
            //  A bound on the wait means a go message that never comes fails this control instead of holding it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // writers.push(async () => { said.send(); await going.receive(A_MEETING); return write(written, process.pid); });
            // ```
            threads.push(std::thread::spawn(move || {
                said.send(()).expect("the ready message");
                let _go: Result<(), std::sync::mpsc::RecvTimeoutError> =
                    going.recv_timeout(A_MEETING);
                return write(written.as_path(), own_pid());
            }));
        }
        for _writer in 0..WRITERS {
            // What: `recv_timeout` reads one ready message, or gives up at `A_MEETING`.
            // Why: the releases below are what makes the two writes meet, so both must be standing first.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await saidReady.receive(A_MEETING);
            // ```
            said_ready
                .recv_timeout(A_MEETING)
                .expect("a writer says it is at the write inside the bound");
        }
        for let_go in lets_go {
            // What: `send(())` releases that writer; `let _sent = ...` drops its answer on purpose.
            // Why: a writer that already gave up needs no release, and the control's own failures are read from the joins.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // letGo.send();
            // ```
            let _sent: Result<(), std::sync::mpsc::SendError<()>> = let_go.send(());
        }
        for thread in threads {
            // What: `join()` waits for the thread, `expect` gives its answer or ends the control, and `result` is what its write answered.
            // Why: a write that lost its own temporary file answered `ENOENT`, which is the defect this control exists for.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const result = await thread;
            // ```
            let result: std::io::Result<()> = thread.join().expect("the writing thread");
            assert!(
                result.is_ok(),
                "round {round}: a write of the note must not lose its own file: {result:?}"
            );
        }
        assert!(
            read(note.as_path()).is_some(),
            "round {round}: the note names a process after both writes"
        );
    }
}

/// What:
///  The note stands beside the address the service bound and goes when the run's own guard is dropped.
/// Why:
///   The serving loop writes it once it has the address and drops its guard on every ending of the loop,
///  so a worktree whose service exited leaves no note to look at,
///  and a run that serves no instance (a development run) writes none at all.
///  The address is the listener's own,
///  not a path the writer guessed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listener = listen(socket); const note = TheNoteOfThisRun.written(listener, instance); expect(note).toBeDefined();
/// drop(keptUntilTheServiceEnds(note)); expect(read(notePath)).toBeUndefined();
/// ```
#[test]
fn the_note_stands_beside_the_address_and_goes_when_the_run_ends() {
    let folder: PathBuf = socket_folder();
    let socket: PathBuf = folder.join(SOCKET_NAME);
    let listener: UnixListener = UnixListener::bind(&socket).expect("the address of this control");
    let note: PathBuf = path(folder.as_path(), INSTANCE);
    assert!(
        TheNoteOfThisRun::written(&listener, None).is_none(),
        "a run that serves any worktree names no instance and writes no note"
    );
    assert!(
        read(note.as_path()).is_none(),
        "no note stands where a run that names no instance served"
    );
    let written: TheNoteOfThisRun =
        TheNoteOfThisRun::written(&listener, Some(INSTANCE)).expect("the note of this instance");
    let standing: ServerProcess =
        read(note.as_path()).expect("the note stands beside the address the listener bound");
    assert_eq!(
        standing.pid,
        own_pid(),
        "the note beside the address names the process that wrote it"
    );
    // What: `drop(...)` ends the guard the serving loop holds, which is what its own return does.
    // Why: the removal on the ordinary endings of the loop is the guard's `Drop`, and nothing else runs there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // drop(keptUntilTheServiceEnds(written));
    // ```
    drop(kept_until_the_service_ends(written));
    assert!(
        read(note.as_path()).is_none(),
        "the note goes when the run's own guard is dropped"
    );
}

/// What:
///  What a reader makes of the boot part of a note's identity:
///  this boot,
///  another boot,
///  and no boot it can compare,
///  which is the shape every release before this one wrote.
/// Why:
///  The ending proves that part before it makes any handle,
///  so this is the one place the three answers a note can give are stated:
///  a note of this boot lets its birth decide the process,
///  a note of another boot names no process here,
///  and a note with no boot part proves nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const named = splitIdentity(text(process.pid)); expect(theBootANoteNames(named.identity)).toBe('here'); expect(theBootANoteNames(`${named.birth}#${ANOTHER_BOOT}`)).toBe('elsewhere'); expect(theBootANoteNames(named.birth)).toBe('unreadable');
/// ```
#[test]
fn the_boot_a_note_names_is_this_boots_anothers_or_none_it_can_compare() {
    // `text` is the note this process writes about itself, which names the boot it runs in.
    let written: String = text(own_pid()).expect("this process has an identity to name");
    // What: the process the note names, and the parts of its identity.
    // Why:  the answers below differ only in the boot part, so the parts are read once from the note itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = parse(written); const parts = splitIdentity(named.identity);
    // ```
    let named: ServerProcess = parse(written.as_str()).expect("the note is one this program wrote");
    let parts: HolderParts<'_> = split_identity(named.identity.as_str());
    assert!(
        matches!(
            the_boot_a_note_names(named.identity.as_str()),
            TheBootANoteNames::Here
        ),
        "the note this process writes names this boot: {}",
        named.identity
    );
    // What: the same birth in a boot this machine is not in.
    // Why:  that is the note a reboot leaves behind, and its number can be a live process of this boot's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const elsewhere = `${parts.birth}#${ANOTHER_BOOT}`;
    // ```
    let elsewhere: String = format!("{}#{ANOTHER_BOOT}", parts.birth);
    assert!(
        matches!(
            the_boot_a_note_names(elsewhere.as_str()),
            TheBootANoteNames::Elsewhere
        ),
        "a note of another boot names a boot this machine is not in"
    );
    // What: the birth alone, which is the whole text of a note from an earlier release.
    // Why:  it names no boot, so nothing about this boot can be proved from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(theBootANoteNames(parts.birth)).toBe('unreadable');
    // ```
    assert!(
        matches!(
            the_boot_a_note_names(parts.birth),
            TheBootANoteNames::Unreadable
        ),
        "a note with no boot part proves nothing"
    );
    // What: a boot part that is not thirty-two hexadecimal digits.
    // Why:  a part written another way is no boot this reader can compare, and reading it as another boot would refuse a live one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(theBootANoteNames(`${parts.birth}#not-a-boot`)).toBe('unreadable');
    // ```
    let misspelled: String = format!("{}#{ANOTHER_BOOT}0", parts.birth);
    assert!(
        matches!(
            the_boot_a_note_names(misspelled.as_str()),
            TheBootANoteNames::Unreadable
        ),
        "a boot part of thirty-three digits is no boot this reader can compare"
    );
}
