//! What:
//!  Controls for the progress file:
//!  its first stage and counter are published before the act reads anything,
//!  each stage advances the counter,
//!  the heartbeat moves it on its own and stops when the act ends,
//!  a write the act's end overtakes never lands after the last word,
//!  the count a reader sees never goes back (issue 6850),
//!  the last word's counter is taken after the heartbeat is joined (issue 6864),
//!  a file that answers another request,
//!  another mode or another owner is refused,
//!  and the give-up window is whole heartbeat periods.
//! Why:
//!  The wrapper's liveness answer rests on this file alone,
//!  and every rule it reads is a rule of the design
//!  ("The act's liveness"),
//!  so each is shown here with a heartbeat of milliseconds,
//!  which is a control's own value and never a shipped one.
//!  A control that only hoped to meet the crossing of issue 6850,
//!  would pass whenever it missed it,
//!  so the file's own hold stops one publish between its staging write and its rename,
//!  and lets it go after the act's end ran.
//!  Issue 6864's crossing is a number the heartbeat takes,
//!  after the act's end took the last word's,
//!  which a hold inside a publish cannot make,
//!  so the file holds a second seam over the heartbeat before that number and a
//!  third over the act's end before its join,
//!  and the last control below makes that crossing every run.
//!
//! Measured 2026-12-01T18:04:59-05:00 on one rented `c3-16-flex` machine:
//! the module's nine controls answered `9 tests run: 9 passed`
//! in seven separate calls of this package's rented test task,
//! five of them on the tree before the last merge of `main`
//! and two on the tree after it.
//! On the tree before the mend,
//! the same nine answered `9 tests run: 7 passed, 2 failed`,
//! and the two that failed are the crossing's own:
//! the last word read `Unmount`,
//! and a read of the file read a counter below one read before it.
//! The crossing's two controls spend the watch this file states,
//! 3.118 to 3.146 seconds each in those runs of the mended tree,
//! because the last word cannot land while a held write waits there.
//!
//! Measured 2026-12-01T21:12:00-05:00 on one rented `c3-16-flex` machine:
//! the module's ten controls answered `10 tests run: 10 passed`,
//! in one call of this package's rented test task,
//! and the control added for issue 6864 took 0.058 seconds of that run.
//! With the last word's number taken just before the join instead,
//! the same ten answered `10 tests run: 9 passed, 1 failed`,
//! in the next call,
//! whose own clock read 2026-12-01T21:22:53-05:00,
//! and the one that failed is the control added for issue 6864:
//! the last word's counter read 3 while the heartbeat wrote 4.
//! The two crossings of issue 6850 spend the watch this file states there,
//! in the green run too,
//! 3.120 and 3.122 seconds of it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const writing = file.begin(); await until(() => file.read().counter > first); writing.finish();
//! ```

use super::{
    APublishAControlHolds,
    ProgressFile,
    ProgressRefusal,
    parse_progress,
    progress_text,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_arm_numbers::GIVE_UP_HEARTBEATS;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::Stage;
// What: `ProgressReading` is what one read of the progress file answers, and this
//       import names the file that defines it rather than this module.
// Why:  a use that names the defining file leaves the two files not using each
//       other, which is what this folder's order of files rests on
//       (`AGENTS.md` rules `LYF` and `LYD`).
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_progress_file_reads::ProgressReading;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
// What: the four descriptors a control's own pipes are held in, which close themselves, beside the plain
//       descriptor numbers the held publish reads.
// Why:  the control makes the pipes and must keep both ends of each alive while a publish reads them, and the
//       publish names only the numbers, so nothing closes what the other side still holds.
// Gotcha:
//  `OwnedFd` is the standard library's owned file descriptor, the sibling of `RawFd` (a bare number nobody owns)
//  and of `std::fs::File` (a descriptor bound to a path), and its `Drop` closes what it holds.
//
// In TS you'd write (pseudocode):
// ```ts
// import { type OwnedFd, type RawFd, type AsRawFd, type FromRawFd } from './descriptors.js';
// ```
use std::os::fd::{
    AsRawFd,
    FromRawFd,
    OwnedFd,
};
use std::time::{
    Duration,
    Instant,
};

/// The heartbeat a control gives its file,
/// which is short enough to watch move and is not the shipped period
/// (`forced_arm_numbers.rs`).
const A_CONTROLS_HEARTBEAT: Duration = Duration::from_millis(20);

/// How long a control waits for the counter to move,
/// which is far longer than one period and still bounded.
const A_CONTROLS_DEADLINE: Duration = Duration::from_secs(10);

/// The dataset a control files its progress under.
fn a_dataset() -> DatasetGuid {
    return DatasetGuid::parse("18446744073709551615").expect("a canonical GUID");
}

/// The request's nonce,
/// as the intent writes it.
fn a_nonce() -> RequestNonce {
    return RequestNonce::parse("00112233445566778899aabbccddeeff").expect("a canonical nonce");
}

/// What:
///  Wait for one period without holding a thread's clock or spinning.
/// Why:
///  A control that busy-waited would be synthetic load,
///  and this is the same wait the heartbeat makes:
///  a channel with a timeout.
fn pause(period: Duration) {
    let (_sender, receiver) = std::sync::mpsc::channel::<()>();
    let _timed_out: Result<(), std::sync::mpsc::RecvTimeoutError> = receiver.recv_timeout(period);
}

/// What:
///  One file in a fixture folder this account owns,
/// which is the shape the live handler has with root.
fn a_file(folder: std::path::PathBuf) -> ProgressFile {
    use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder_refusals::DIRECTORY_MODE;
    use std::os::unix::fs::PermissionsExt as _;
    // The real results directory has an exact mode. A new fixture may inherit setgid or a private creation mask.
    std::fs::set_permissions(
        folder.as_path(),
        std::fs::Permissions::from_mode(DIRECTORY_MODE),
    )
    .expect("the fixture uses the results directory mode");
    use std::os::unix::fs::MetadataExt;
    let owner: u32 = std::fs::metadata(folder.as_path())
        .expect("the fixture folder's own facts")
        .uid();
    return ProgressFile::at(folder, owner, a_dataset(), a_nonce(), A_CONTROLS_HEARTBEAT);
}

/// The longest a control watches the file for the act's last word,
/// before it lets the held write go.
/// Why:
///  In the crossing the watch ends as soon as the last word lands,
///  which is a few calls of one publish.
///  In a build where no write can be overtaken,
///  the last word cannot land while the hold is held,
///  so the watch spends this whole bound.
///  It decides nothing,
///  because the verdict is read after the hold is let go,
///  and that verdict is the stage and the counter the file then holds,
///  while this bound only stops a control that never sees that word.
const HOW_LONG_THE_END_IS_WATCHED: Duration = Duration::from_secs(3);

/// The longest one held publish waits for a control to let it go.
/// Why:
///  Nothing waits forever,
///  and a control that panicked before it let the write go,
///  must still leave the heartbeat a way out of the hold.
const HOW_LONG_THE_HOLD_MAY_LAST: Duration = Duration::from_secs(30);

/// What:
///  One pipe,
///  as the two ends a held publish and its control talk through:
///  the end that reads and the end that writes.
/// Why:
///  The hold is two facts,
///  which are "a publish is under way" and "go on",
///  so the control needs two pipes of its own,
///  rather than one it shares with anything else.
/// Gotcha:
///  `pipe2` makes both ends close-on-exec,
///  so no child a control starts keeps a copy of either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [readEnd, writeEnd] = makePipe();
/// ```
fn a_pipe() -> (OwnedFd, OwnedFd) {
    let mut ends: [libc::c_int; 2] = [0, 0];
    // SAFETY: `ends` holds the two numbers `pipe2` writes, and nothing else owns the descriptors it answers.
    let made: libc::c_int = unsafe { libc::pipe2(ends.as_mut_ptr(), libc::O_CLOEXEC) };
    assert_eq!(made, 0, "a control makes the pipe its hold talks through");
    // SAFETY: `pipe2` answered two descriptors here, and each is owned exactly once by the value returned.
    let read_end: OwnedFd = unsafe { OwnedFd::from_raw_fd(ends[0]) };
    // SAFETY: the second descriptor `pipe2` answered, owned exactly once by the value returned.
    let write_end: OwnedFd = unsafe { OwnedFd::from_raw_fd(ends[1]) };
    // What: the two ends, the reading one first.
    // Why:  a caller that names them once each cannot swap them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [readEnd, writeEnd];
    // ```
    return (read_end, write_end);
}

/// What:
///  Whether one byte reaches `end` within `within`.
/// Why:
///  A control waits on the file's own news,
///  never on a clock that guesses how long a publish takes,
///  because the held publish writes this byte as soon as it is under way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aByteArrivesWithin(end: OwnedFd, within: Duration): boolean
/// ```
fn a_byte_arrives_within(
    end: &OwnedFd,
    within: Duration,
) -> bool {
    let mut watched: libc::pollfd = libc::pollfd {
        fd: end.as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    let milliseconds: libc::c_int =
        libc::c_int::try_from(within.as_millis()).unwrap_or(libc::c_int::MAX);
    // SAFETY: `watched` is one live entry naming a descriptor this control holds open for the call.
    let ready: libc::c_int = unsafe { libc::poll(&raw mut watched, 1, milliseconds) };
    return ready > 0;
}

/// What:
///  The control's end that lets one held publish go,
///  and that lets it go when this value is dropped.
/// Why:
///  A control that failed an assertion before it let the write go,
///  would leave the heartbeat's publish held,
///  and a thread of the run would then wait out the hold's whole span,
///  so dropping this value releases the publish however the control ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheHeldPublishesGo { release: OwnedFd | undefined; drop() { this.letGo() } }
/// ```
struct TheHeldPublishesGo {
    /// The end one byte is written into,
    /// or nothing once this value has let the publish go.
    release: Option<OwnedFd>,
}

impl TheHeldPublishesGo {
    /// What:
    ///  Write the one byte a held publish waits for,
    ///  once.
    /// Why:
    ///  The held publish goes on with its rename,
    ///  and the file lands at the moment the control's verdict is read after.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// letGo(): void { const end = this.release; this.release = undefined; if (end !== undefined) write(end, [1]); }
    /// ```
    fn let_go(&mut self) {
        // What: the end this value still holds, taken out so a second call writes nothing.
        // Why:  the drop below calls this same method, and one publish meets one byte.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const end = this.release; this.release = undefined;
        // ```
        let Some(release) = self.release.take() else {
            return;
        };
        // What: the one byte, which is all the held publish reads.
        // Why:  the publish waits for a byte rather than for the pipe's end, so a control that wrote nothing could not
        //       be told from one that did.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // write(release, new Uint8Array([1]));
        // ```
        let one: [u8; 1] = [1];
        // SAFETY: `one` is one byte this call reads, and `release` is a descriptor this value owned until here.
        let _wrote: isize =
            unsafe { libc::write(release.as_raw_fd(), one.as_ptr().cast(), one.len()) };
    }
}

impl Drop for TheHeldPublishesGo {
    /// Let the held publish go when the control ends,
    /// however it ends.
    fn drop(&mut self) {
        self.let_go();
    }
}

/// What:
///  One crossing's whole record,
///  made once for the two controls below.
/// Why:
///  Issue 6850's two sentences are two claims about the same crossing,
///  so one helper makes the crossing once,
///  and hands a control each fact it reads,
///  while the watch's own time is printed to a reader and decides nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatTheCrossingLeft = { after: ProgressReading; aReadWentBack: boolean; aLaterWriteLanded: boolean; saidDoneWhileHeld: boolean; watched: Duration };
/// ```
struct WhatTheCrossingLeft {
    /// The file's reading once the act's end returned,
    /// and the hold was let go.
    after: ProgressReading,
    /// Whether any read of the crossing read a counter below one read before it.
    a_read_went_back: bool,
    /// Whether the file said something else again after a reading.
    a_later_write_landed: bool,
    /// Whether the file said the act was done while the hold was still held.
    said_done_while_held: bool,
    /// How long the watch for that word took,
    /// printed for a reader.
    watched: Duration,
}

/// What:
///  Make one crossing on purpose:
///  hold a publish of this file between its staging write and its rename,
///  run the act's end beside it,
///  and let the held write go after.
/// Why:
///  The crossing issue 6850 names is one publish landing after the last word,
///  which the heartbeat had already begun,
///  and a control that only hoped to meet it,
///  would be one that passes when it misses,
///  so the hold makes it happen every run.
/// Gotcha:
///  The hold is planted while the act publishes nothing,
///  so the publish that meets it is the heartbeat's,
///  and the act's own last word is never held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatOneCrossingLeaves(folderName: string): WhatTheCrossingLeft
/// ```
fn what_one_crossing_leaves(folder_name: &str) -> WhatTheCrossingLeft {
    let folder: std::path::PathBuf = fixture(folder_name);
    let file: ProgressFile = a_file(folder);
    let writing = file
        .begin()
        .expect("the fixture folder is the designed one");
    writing.stage(Stage::Unmount).expect("a stage is published");
    // What: the two pipes the hold talks through: the first tells the control a publish is under way, and the second
    //       lets that publish go on.
    // Why:  the control needs both facts to make the crossing its own, and neither pipe is shared with anything else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [saidRead, saidWrite] = makePipe(); const [letGoRead, letGoWrite] = makePipe();
    // ```
    let (said_read, said_write) = a_pipe();
    let (let_go_read, let_go_write) = a_pipe();
    // What: the end this control lets the held publish go through, which the guard writes one byte into.
    // Why:  it is made before the hold is planted, so a control that fails any line below still lets the held publish go
    //       when this value is dropped rather than leaving a thread of the run waiting out the hold's whole span.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = { release: letGoWrite };
    // ```
    let mut held: TheHeldPublishesGo = TheHeldPublishesGo {
        // What: the end one byte is written into, which is the pipe end the held publish reads.
        // Why:  the publish waits for that byte, and nothing else of this control writes into it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // release: Some(letGoWrite),
        // ```
        release: Some(let_go_write),
    };
    // What: the hold planted over this file's next publish, which is the heartbeat's because the act publishes nothing
    //       until its end.
    // Why:  the heartbeat's write is the one that must not land after the last word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // file.holdTheNextPublish({ said: saidWrite, release: letGoRead, span: HOW_LONG_THE_HOLD_MAY_LAST });
    // ```
    file.hold_the_next_publish(APublishAControlHolds {
        said: said_write.as_raw_fd(),
        release: let_go_read.as_raw_fd(),
        span: HOW_LONG_THE_HOLD_MAY_LAST,
    });
    assert!(
        a_byte_arrives_within(&said_read, A_CONTROLS_DEADLINE),
        "a publish met the hold within {A_CONTROLS_DEADLINE:?}"
    );
    // What: the act's end on a thread of its own, because it ends by joining the write this control holds.
    // Why:  the control has to watch the file while the act's end runs, and a call made in place would hold the
    //       control's own thread until the hold was let go.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = spawnNamed('the-acts-end', () => writing.finish());
    // ```
    let ended = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::starting_a_job_on_a_helper_thread::spawn_named("the-acts-end", move || {
        return writing.finish();
    })
    .expect("the act's end runs on a thread of its own");
    let watched_from: Instant = Instant::now();
    let deadline: Instant = watched_from + HOW_LONG_THE_END_IS_WATCHED;
    // What: the counter the last read before the hold returned, which is what "never goes back" is measured against.
    // Why:  a fold from any made-up start would call the first real reading of the crossing a climb.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let highest = file.read().counter;
    // ```
    let mut highest: u64 = file
        .read()
        .expect("the file is read before the act's end runs")
        .counter;
    let mut a_read_went_back: bool = false;
    let mut said_done_while_held: bool = false;
    loop {
        let reading: ProgressReading = file.read().expect("the file is read while the act ends");
        if reading.counter < highest {
            a_read_went_back = true;
        }
        highest = highest.max(reading.counter);
        if reading.stage == Stage::Done {
            said_done_while_held = true;
            break;
        }
        if Instant::now() >= deadline {
            break;
        }
        pause(A_CONTROLS_HEARTBEAT);
    }
    let watched: Duration = watched_from.elapsed();
    held.let_go();
    let the_end: Result<(), ProgressRefusal> = ended
        .join()
        .expect("the act's end's thread answered rather than panicked");
    the_end.expect("the act's end published its last word");
    let after: ProgressReading = file.read().expect("the file is read once the act ended");
    if after.counter < highest {
        a_read_went_back = true;
    }
    pause(A_CONTROLS_HEARTBEAT * 3);
    let later: ProgressReading = file.read().expect("the file is read once more");
    let a_later_write_landed: bool = later.stage != after.stage || later.counter != after.counter;
    // What: the four facts this crossing left, as one value.
    // Why:  two controls read different sentences of issue 6850 out of the same crossing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { after, aReadWentBack, aLaterWriteLanded, saidDoneWhileHeld, watched };
    // ```
    return WhatTheCrossingLeft {
        after,
        a_read_went_back,
        a_later_write_landed,
        said_done_while_held,
        watched,
    };
}

/// What:
///  One crossing of issue 6864's window,
///  made on purpose:
///  the heartbeat stopped before it takes its next number,
///  the act's end stopped just before it joins the heartbeat,
///  and the two let go in the order that window needs.
/// Why:
///  A control that waited for a heartbeat publish to cross the act's end by
///  itself would pass whenever it missed the crossing,
///  so both sides are held and this control decides the order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatTheCrossingBeforeTheJoinLeft = { after: ProgressReading; theHeartbeatsNumber: number; aReadWentBack: boolean };
/// ```
struct WhatTheCrossingBeforeTheJoinLeft {
    /// The file's reading once the act's end returned.
    after: ProgressReading,
    /// The counter the heartbeat's held publish carried,
    /// once it landed.
    the_heartbeats_number: u64,
    /// Whether a read of the crossing read a counter below one read before it.
    a_read_went_back: bool,
}

/// What:
///  Make issue 6864's crossing on purpose:
///  hold the heartbeat before its next number,
///  hold the act's end before its join,
///  let the heartbeat publish while the end waits there,
///  and read the file between that publish and the last word.
/// Why:
///  The number the last word carries sits either above a number the heartbeat
///  took after the end had passed its own line or below it,
///  and which way it lies is what the guard on that line decides.
/// Gotcha:
///  The heartbeat's number is read from the file rather than from the counter,
///  because the counter belongs to the act's own value,
///  and this control has no copy of it;
///  the wait for that number is bounded,
///  and its absence fails the control rather than passing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatOneCrossingBeforeTheJoinLeaves(folderName: string): WhatTheCrossingBeforeTheJoinLeft
/// ```
fn what_one_crossing_before_the_join_leaves(folder_name: &str) -> WhatTheCrossingBeforeTheJoinLeft {
    let folder: std::path::PathBuf = fixture(folder_name);
    let file: ProgressFile = a_file(folder);
    let writing = file
        .begin()
        .expect("the fixture folder is the designed one");
    writing.stage(Stage::Unmount).expect("a stage is published");
    // What: the four pipes the two holds talk through: the heartbeat's said and release, and the end's said and
    //       release.
    // Why:  each held moment needs a control that sees it arrive and a control that lets it go, and no pipe is shared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [heartbeatSaidRead, heartbeatSaidWrite] = makePipe(); const [heartbeatLetGoRead, heartbeatLetGoWrite] = makePipe();
    // const [endSaidRead, endSaidWrite] = makePipe(); const [endLetGoRead, endLetGoWrite] = makePipe();
    // ```
    let (heartbeat_said_read, heartbeat_said_write) = a_pipe();
    let (heartbeat_let_go_read, heartbeat_let_go_write) = a_pipe();
    let (end_said_read, end_said_write) = a_pipe();
    let (end_let_go_read, end_let_go_write) = a_pipe();
    // What: the end this control lets the held heartbeat go through, and the end it lets the held act's end go through.
    // Why:  a control that panicked before either let go would leave a thread of the run waiting out its whole span.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const heartbeatLetGo = { release: heartbeatLetGoWrite }; const endLetGo = { release: endLetGoWrite };
    // ```
    let mut heartbeat_let_go: TheHeldPublishesGo = TheHeldPublishesGo {
        release: Some(heartbeat_let_go_write),
    };
    let mut end_let_go: TheHeldPublishesGo = TheHeldPublishesGo {
        release: Some(end_let_go_write),
    };
    // What: the hold planted over the heartbeat's next number, which it meets before it takes that number.
    // Why:  the crossing needs a heartbeat number taken after the act's end took its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // file.holdTheHeartbeatsNextNumber({ said: heartbeatSaidWrite, release: heartbeatLetGoRead, span: HOW_LONG_THE_HOLD_MAY_LAST });
    // ```
    file.hold_the_heartbeats_next_number(APublishAControlHolds {
        said: heartbeat_said_write.as_raw_fd(),
        release: heartbeat_let_go_read.as_raw_fd(),
        span: HOW_LONG_THE_HOLD_MAY_LAST,
    });
    assert!(
        a_byte_arrives_within(&heartbeat_said_read, A_CONTROLS_DEADLINE),
        "the heartbeat met the hold before its next number within {A_CONTROLS_DEADLINE:?}"
    );
    // What: the hold planted over the act's end just before it joins the heartbeat.
    // Why:  the control reads the file while the end waits there, and the end cannot publish its last word until then.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // file.holdTheEndBeforeItJoins({ said: endSaidWrite, release: endLetGoRead, span: HOW_LONG_THE_HOLD_MAY_LAST });
    // ```
    file.hold_the_end_before_it_joins(APublishAControlHolds {
        said: end_said_write.as_raw_fd(),
        release: end_let_go_read.as_raw_fd(),
        span: HOW_LONG_THE_HOLD_MAY_LAST,
    });
    // What: the act's end on a thread of its own, which stops at the hold above.
    // Why:  the control has to read the file while the end waits, and a call made in place would hold its own thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = spawnNamed('the-acts-end-before-its-join', () => writing.finish());
    // ```
    let ended =
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::starting_a_job_on_a_helper_thread::spawn_named("the-acts-end-before-its-join", move || {
            return writing.finish();
        })
        .expect("the act's end runs on a thread of its own");
    assert!(
        a_byte_arrives_within(&end_said_read, A_CONTROLS_DEADLINE),
        "the act's end met the hold before it joined the heartbeat within {A_CONTROLS_DEADLINE:?}"
    );
    // What: the counter the file holds while the end waits, which is the highest one the file has shown so far.
    // Why:  the held heartbeat's number has to be measured against it, and a made-up start would call the first real
    //       reading a climb.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = file.read().counter;
    // ```
    let before: u64 = file
        .read()
        .expect("the file is read while the end waits")
        .counter;
    heartbeat_let_go.let_go();
    // What: the moment this control stops watching for the heartbeat's publish, which is a bound and not a guess.
    // Why:  a released heartbeat must publish, so the file changes within it, and a control that saw nothing fails.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = Instant.now() + A_CONTROLS_DEADLINE;
    // ```
    let deadline: Instant = Instant::now() + A_CONTROLS_DEADLINE;
    let mut the_heartbeats_number: u64 = before;
    while the_heartbeats_number == before && Instant::now() < deadline {
        pause(A_CONTROLS_HEARTBEAT);
        the_heartbeats_number = file
            .read()
            .expect("the file is read while the end waits")
            .counter;
    }
    assert!(
        the_heartbeats_number > before,
        "the heartbeat's held publish landed within {A_CONTROLS_DEADLINE:?}, and the file read {before} then \
         {the_heartbeats_number}"
    );
    end_let_go.let_go();
    let the_end: Result<(), ProgressRefusal> = ended
        .join()
        .expect("the act's end's thread answered rather than panicked");
    the_end.expect("the act's end published its last word");
    let after: ProgressReading = file.read().expect("the file is read once the act ended");
    let a_read_went_back: bool = after.counter < the_heartbeats_number;
    // What: the three facts this crossing left, as one value.
    // Why:  the control below reads the number's order and the reader's view out of the same crossing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { after, theHeartbeatsNumber, aReadWentBack };
    // ```
    return WhatTheCrossingBeforeTheJoinLeft {
        after,
        the_heartbeats_number,
        a_read_went_back,
    };
}

#[test]
fn the_last_words_counter_is_taken_after_the_heartbeat_is_joined() {
    let left: WhatTheCrossingBeforeTheJoinLeft =
        what_one_crossing_before_the_join_leaves("removal_progress_crossing_before_the_join");
    assert_eq!(
        left.after.stage,
        Stage::Done,
        "the file's last word is the act's end and it read {:?}",
        left.after.stage
    );
    assert!(
        left.after.counter > left.the_heartbeats_number,
        "the last word's counter sits above the one the heartbeat published while the act's end waited: it read \
         {after} and the heartbeat wrote {heartbeat}",
        after = left.after.counter,
        heartbeat = left.the_heartbeats_number
    );
    assert!(
        !left.a_read_went_back,
        "a read of the file read a counter below one read before it: the last word read {after} and the heartbeat \
         wrote {heartbeat}",
        after = left.after.counter,
        heartbeat = left.the_heartbeats_number
    );
}

#[test]
fn the_first_stage_and_its_counter_are_published_before_anything_is_read() {
    // Reproduce a service with a private creation mask in its own process.
    // The route promises a readable record even when creation stripped the group and other read bits.
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::umask_child_test_support::run_the_body_under_umask(
        module_path!(),
        "the_first_stage_and_its_counter_are_published_before_anything_is_read",
        0o077,
        || {
            let folder: std::path::PathBuf = fixture("removal_progress_first");
            let file: ProgressFile = a_file(folder);
            let writing = file
                .begin()
                .expect("the fixture folder is the designed one");
            let first: ProgressReading = file
                .read()
                .expect("the file is there as soon as the act began");
            assert_eq!(first.stage, Stage::Preflight);
            assert_eq!(first.nonce, a_nonce().as_str());
            assert!(
                first.counter >= 1,
                "the first publish carries a counter, and it read {}",
                first.counter
            );
            assert_eq!(
                file.entry_name(),
                format!("{}{}", a_dataset().file_name(), ".removal-progress")
            );
            writing.finish().expect("the last stage is published");
        },
    );
}

#[test]
fn each_stage_advances_the_counter_and_is_read_back() {
    let folder: std::path::PathBuf = fixture("removal_progress_stages");
    let file: ProgressFile = a_file(folder);
    let writing = file
        .begin()
        .expect("the fixture folder is the designed one");
    let before: u64 = file.read().expect("the file is there").counter;
    writing
        .stage(Stage::Structural)
        .expect("a stage is published");
    let after: ProgressReading = file.read().expect("the file is still there");
    assert_eq!(after.stage, Stage::Structural);
    assert!(
        after.counter > before,
        "a stage advances the counter, and it read {} then {}",
        before,
        after.counter
    );
    writing.stage(Stage::Signals).expect("a stage is published");
    writing.stage(Stage::Unmount).expect("a stage is published");
    writing.finish().expect("the last stage is published");
    let ended: ProgressReading = file.read().expect("the file is still there after the act");
    assert_eq!(
        ended.stage,
        Stage::Done,
        "the act's end is its own stage word"
    );
}

#[test]
fn no_write_of_the_act_lands_after_the_one_that_says_the_removal_is_done() {
    let left: WhatTheCrossingLeft = what_one_crossing_leaves("removal_progress_crossing_word");
    assert_eq!(
        left.after.stage,
        Stage::Done,
        "the file's last word is the act's end and it read {:?}; the watch took {watch:?}; the file said the act was \
         done while the hold was held: {said}",
        left.after.stage,
        watch = left.watched,
        said = left.said_done_while_held
    );
    assert!(
        !left.a_later_write_landed,
        "a write of the act landed after the one that says the removal is done"
    );
}

#[test]
fn the_count_a_reader_of_the_progress_file_sees_never_goes_back() {
    let left: WhatTheCrossingLeft = what_one_crossing_leaves("removal_progress_crossing_count");
    assert!(
        !left.a_read_went_back,
        "a read of the file read a counter below one read before it; the file said the act was done while the hold \
         was held: {said}",
        said = left.said_done_while_held
    );
}

#[test]
fn the_heartbeat_moves_the_counter_on_its_own_and_stops_when_the_act_ends() {
    let folder: std::path::PathBuf = fixture("removal_progress_heartbeat");
    let file: ProgressFile = a_file(folder);
    let writing = file
        .begin()
        .expect("the fixture folder is the designed one");
    let first: u64 = file.read().expect("the file is there").counter;
    let deadline: Instant = Instant::now() + A_CONTROLS_DEADLINE;
    let mut moved: u64 = first;
    while moved == first && Instant::now() < deadline {
        pause(A_CONTROLS_HEARTBEAT);
        moved = file.read().expect("the file is read again").counter;
    }
    assert!(
        moved > first,
        "the heartbeat advanced the counter within {A_CONTROLS_DEADLINE:?}, and it read {first} then {moved}"
    );
    writing.finish().expect("the last stage is published");
    let ended: ProgressReading = file.read().expect("the file after the act");
    assert_eq!(ended.stage, Stage::Done);
    pause(A_CONTROLS_HEARTBEAT * 5);
    let later: ProgressReading = file.read().expect("the file is read once more");
    assert_eq!(
        later.counter, ended.counter,
        "a counter that kept moving after the act ended would read as a live handler"
    );
}

#[test]
fn a_file_that_answers_another_request_is_refused() {
    let folder: std::path::PathBuf = fixture("removal_progress_other_nonce");
    let file: ProgressFile = a_file(folder.clone());
    let writing = file
        .begin()
        .expect("the fixture folder is the designed one");
    writing.finish().expect("the last stage is published");
    let other: RequestNonce =
        RequestNonce::parse("ffeeddccbbaa99887766554433221100").expect("a canonical nonce");
    use std::os::unix::fs::MetadataExt;
    let owner: u32 = std::fs::metadata(folder.as_path())
        .expect("the fixture folder's own facts")
        .uid();
    let stranger: ProgressFile =
        ProgressFile::at(folder, owner, a_dataset(), other, A_CONTROLS_HEARTBEAT);
    let refused: ProgressRefusal = stranger
        .read()
        .expect_err("a file for another request is never read as this one's");
    assert_eq!(refused.calling, "another-request");
    assert!(
        refused.said.contains("nonce"),
        "the refusal names the nonce, and it read {}",
        refused.said
    );
}

#[test]
fn a_mode_or_an_owner_a_person_changed_is_refused() {
    let folder: std::path::PathBuf = fixture("removal_progress_mode");
    let file: ProgressFile = a_file(folder.clone());
    let writing = file
        .begin()
        .expect("the fixture folder is the designed one");
    writing.finish().expect("the last stage is published");
    let entry: std::path::PathBuf = folder.join(file.entry_name());
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(entry.as_path(), std::fs::Permissions::from_mode(0o666))
        .expect("the control changes the mode");
    let refused: ProgressRefusal = file
        .read()
        .expect_err("a mode the route does not write is refused");
    assert_eq!(refused.calling, "read");
    assert!(
        refused.said.contains("mode"),
        "the refusal names the mode, and it read {}",
        refused.said
    );
}

#[test]
fn the_give_up_window_is_whole_heartbeat_periods() {
    let folder: std::path::PathBuf = fixture("removal_progress_window");
    let file: ProgressFile = a_file(folder);
    let give_up: Duration = A_CONTROLS_HEARTBEAT * GIVE_UP_HEARTBEATS;
    assert!(
        !file.gives_up(give_up - A_CONTROLS_HEARTBEAT),
        "one period fewer than the window is a live handler"
    );
    assert!(
        !file.gives_up(give_up - Duration::from_nanos(1)),
        "one nanosecond before the window is a live handler"
    );
    assert!(file.gives_up(give_up), "the whole window is a dead handler");
    assert!(file.gives_up(give_up + A_CONTROLS_HEARTBEAT));
}

#[test]
fn a_text_line_this_build_does_not_write_is_refused() {
    let text: String = progress_text(a_dataset(), &a_nonce(), Stage::Unmount, 7);
    assert_eq!(
        parse_progress(text.as_str()).expect("a file this build wrote is one it reads"),
        (String::from(a_nonce().as_str()), Stage::Unmount, 7)
    );
    let broken: String = text.replace("stage unmount", "stage perhaps");
    assert!(
        parse_progress(broken.as_str()).is_err(),
        "a stage word this build does not write is refused"
    );
    let missing: String = text
        .lines()
        .filter(|line| return !line.starts_with("counter "))
        .collect::<Vec<&str>>()
        .join("\n");
    assert!(
        parse_progress(missing.as_str()).is_err(),
        "a file without its counter is refused"
    );
    assert!(
        parse_progress(
            text.replace("kind removal-progress", "kind something")
                .as_str()
        )
        .is_err(),
        "a kind this build does not write is refused"
    );
}
