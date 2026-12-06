//! What:
//! One stand-in process of a test's own whose record this account may not read,
//! the ignored case that process runs,
//! and the reads a case places it by and checks it with.
//! Why:
//! The cleanup pass keeps every copy a process that hides what it runs may have opened,
//! and only the process itself can put itself into that state:
//! `PR_SET_DUMPABLE` set to 0 stops every other reader of its `/proc` entries,
//! and `execve` puts the flag back,
//! so the stand-in is this test binary running one case of its own rather than a second program.
//! A case of any file under `toolchain` starts one here,
//! which is why the file is a test sidecar of the whole module rather than of one test file,
//! named as every file of this crate that holds a `#[test]` is named,
//! and a shipped build holds none of it.
//! Each case that starts one ends it on every path out of its body,
//! so no stand-in outlives the case beside the next one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // an-unreadable-process-of-the-account-tests.ts
//! export class AStandInThatHidesItsRecord {
//!   static startedAfter(copy: string): AStandInThatHidesItsRecord;
//!   get pid(): number;
//!   [Symbol.dispose](): void;
//! }
//! export function theProgramIsRefused(pid: number): boolean;
//! // the case the stand-in runs, ignored so the suite's own run starts none
//! test.ignore('a stand-in that hides its record waits to be ended');
//! ```

/// Imports the whole second the pass's two readings are truncated to.
/// Why:
/// A start that far past the copy's own second is certainly not in that second,
/// which is what makes a stand-in's start a state the pass must keep the copy for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { THE_SECOND_THE_BOOT_MOMENT_IS_COUNTED_IN } from '../prune-cargo.ts';
/// ```
use super::prune_cargo::THE_SECOND_THE_BOOT_MOMENT_IS_COUNTED_IN;
/// Imports the `statx(2)` call that reads a directory's birth,
/// with the flags it is given.
/// Why:
/// The birth is the one fact about a copy that no other read of it gives,
/// and the copy the stand-in is placed after is judged by that time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statxSync } from 'rustix/fs'; // stands for the Rust call; TS has no such module
/// ```
use rustix::fs::{
    AtFlags,
    StatxFlags,
    statx,
};
/// Imports the kernel's answer numbers,
/// so the refusal this file waits for is compared with `EACCES` itself.
/// Why:
/// `EPERM` and `ENOENT` are different answers,
/// and only `EACCES` is a record hidden from this account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EACCES = 13; // errno.h; here it is read from the library instead
/// ```
use rustix::io::Errno;
/// Imports the three process settings the stand-in's own case makes:
/// the state that hides its record,
/// the signal its parent's end sends it,
/// and the value that signal is set to.
/// Why:
/// A stand-in that outlived a killed test process would keep copies in every later pass,
/// so its own case arms a parent-death signal as well as hiding its record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { setDumpable, setParentDeathSignal, Signal } from 'rustix/process';
/// ```
use rustix::process::{
    DumpableBehavior,
    Signal,
    set_dumpable_behavior,
    set_parent_process_death_signal,
};
/// Imports the borrowed version directory a stand-in's start is placed after,
/// the owned path of the program this account's read is refused on,
/// and the three constants this file reads.
/// Why:
/// Both reads a case makes are of a path on disk,
/// and the stand-in's own case name and waits are text and numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Imports what starting and ending one program needs:
/// the child handle,
/// the call that starts a program,
/// the status its end answers,
/// and the three streams a started program's output is sent to.
/// Why:
/// The stand-in is a second process of the test's own,
/// so the test holds its handle and its end from one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn, type ChildProcess } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    ExitStatus,
    Stdio,
};
/// Imports the wall clock,
/// the length of a wait,
/// and the moment a wait began,
/// which are the three readings every wait here is made of.
/// Why:
/// The comparison the pass makes is of two times,
/// so the stand-in's start is placed by this machine's clock and not by a guess,
/// and each wait is bounded by a length instead of lasting forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { now, monotonicNow } = performance; // Date.now() for the wall clock
/// ```
use std::time::{
    Duration,
    Instant,
    SystemTime,
    UNIX_EPOCH,
};

/// The variable that tells this test binary it was started as the stand-in a case ends.
/// Why:
/// A run of the whole binary must start no stand-in,
/// and a stand-in that started by accident would hide a process of this account and wait forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_STAND_IN_THAT_HIDES_ITS_RECORD = 'MPM_SHADOW_TEST_STAND_IN_THAT_HIDES_ITS_RECORD';
/// ```
const A_STAND_IN_THAT_HIDES_ITS_RECORD: &str = "MPM_SHADOW_TEST_STAND_IN_THAT_HIDES_ITS_RECORD";

/// The name of the stand-in's own case in this binary,
/// which is the one case a started stand-in runs.
/// Why:
/// This binary is the only program a test may start without another dependency,
/// and `--exact` beside `--ignored` runs that one case and nothing else of the suite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_STAND_INS_OWN_CASE = 'toolchain::an_unreadable_process_of_the_account_tests::a_stand_in_that_hides_its_record_waits_to_be_ended';
/// ```
const THE_STAND_INS_OWN_CASE: &str = "toolchain::an_unreadable_process_of_the_account_tests::a_stand_in_that_hides_its_record_waits_to_be_ended";

/// The wait between two reads of the clock or of the stand-in's own record.
/// Why:
/// Every wait here is on a fact the clock or another process states,
/// so this is how often the test asks again,
/// and the bound each wait has is what ends it.
const THE_WAIT_BETWEEN_TWO_READS: Duration = Duration::from_millis(100);

/// The longest this test waits for a stand-in to hide its own record.
/// Why:
/// A stand-in that never hid its record would prove nothing,
/// so this bound makes the test fail instead of waiting forever.
const THE_STAND_INS_PATIENCE: Duration = Duration::from_secs(30);

/// What:
/// The stand-in a case starts:
/// a process of this test's own whose record this account may not read,
/// waiting to be ended.
/// Why:
/// A process hides its own record only after its own start,
/// because `execve` puts `PR_SET_DUMPABLE` back,
/// so the stand-in is this binary running one case of its own rather than a second program.
/// Gotcha:
/// `std::thread::park()` may return spuriously,
/// so the wait is a loop and not a single call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!process.env[A_STAND_IN_THAT_HIDES_ITS_RECORD]) return;
/// setParentDeathSignal('SIGKILL');
/// setDumpable(false);
/// while (true) park();
/// ```
#[test]
#[ignore = "a fixture a control starts: it hides its own record and waits to be ended"]
fn a_stand_in_that_hides_its_record_waits_to_be_ended() {
    // What: whether this process was started as the stand-in at all, which only a case's own start states.
    // Why: the suite's own run of this binary must leave no process parked behind it.
    if std::env::var(A_STAND_IN_THAT_HIDES_ITS_RECORD).is_err() {
        return;
    }
    // What: `SIGKILL` from the kernel when the process that started this stand-in ends.
    // Why: a test process killed before its own drop would otherwise leave the stand-in waiting,
    //  and such a process keeps every copy born at or before its own start second in every later pass of the suite.
    set_parent_process_death_signal(Some(Signal::KILL))
        .expect("the stand-in takes a parent-death signal");
    // What: the process stops every other reader of its `/proc` entries, which is the state the pass judges by two
    //  times.
    // Why: this is the state a case is about, and only the process itself can put itself into it.
    set_dumpable_behavior(DumpableBehavior::NotDumpable)
        .expect("the stand-in hides its own record");
    loop {
        std::thread::park();
    }
}

/// What:
/// One stand-in process of the test's own whose record this account may not read,
/// ended when this value drops.
/// Why:
/// The pass a case drives keeps every copy a process that hides its record may have opened,
/// so the case needs such a process alive while the pass answers,
/// and a value that ends it on every path keeps the case from leaving a process behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AStandInThatHidesItsRecord {
///   static startedAfter(versionDirectory: string): AStandInThatHidesItsRecord;
///   get pid(): number;
///   [Symbol.dispose](): void;
/// }
/// ```
pub(in crate::toolchain) struct AStandInThatHidesItsRecord {
    /// What:
    /// the process this test started,
    /// which the drop below ends.
    /// Why:
    /// the process number and the end both come from this one record.
    child: Child,
}

/// The methods of `AStandInThatHidesItsRecord`.
impl AStandInThatHidesItsRecord {
    /// What:
    /// Starts one stand-in of `version_directory`,
    /// two whole seconds or more after the second that directory was born in,
    /// and answers once this account's own read of the stand-in's program is refused with `EACCES`.
    /// Why:
    /// Both readings the pass compares are truncated to a whole second
    /// (`THE_SECOND_THE_BOOT_MOMENT_IS_COUNTED_IN`),
    /// so a process that started in the copy's own second keeps the copy,
    /// and a start two whole seconds later places the stand-in certainly after the copy
    /// whatever second a truncated reading lands in.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static startedAfter(versionDirectory: string) {
    ///   const born = birthSecondOf(versionDirectory);
    ///   while (wallClockSecond() < born + 2 * THE_SECOND) sleep(THE_WAIT_BETWEEN_TWO_READS);
    ///   const child = spawn(process.execPath, ['--exact', THE_STAND_INS_OWN_CASE, '--ignored', '--test-threads=1'], {
    ///     env: { ...process.env, [A_STAND_IN_THAT_HIDES_ITS_RECORD]: 'yes' }, stdio: 'ignore',
    ///   });
    ///   waitUntil(() => theProgramIsRefused(child.pid));
    ///   return new AStandInThatHidesItsRecord(child);
    /// }
    /// ```
    pub(in crate::toolchain) fn started_after(
        version_directory: &Path
    ) -> AStandInThatHidesItsRecord {
        // What: the whole second the copy was born in, read from the file system's own record of the copy.
        // Why: it is the second the stand-in's own start is placed after.
        let born: i64 = the_birth_second_of(version_directory);
        // What: two whole seconds, one for each of the comparison's two truncated readings.
        // Why: a start that far past the birth's second is certainly not in the birth's own second.
        let apart: i64 = 2 * THE_SECOND_THE_BOOT_MOMENT_IS_COUNTED_IN;
        while the_wall_clock_second() < born + apart {
            std::thread::sleep(THE_WAIT_BETWEEN_TWO_READS);
        }
        // What: this test binary again, running the stand-in's own case, with both of its streams thrown away.
        // Why: the stand-in states nothing this test reads, and a captured harness report of it would only wait.
        let child: Child =
            Command::new(std::env::current_exe().expect("the test binary's own path"))
                .arg("--exact")
                .arg(THE_STAND_INS_OWN_CASE)
                .arg("--ignored")
                .arg("--test-threads=1")
                .env(A_STAND_IN_THAT_HIDES_ITS_RECORD, "yes")
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .expect("start the stand-in that hides its record");
        // What: the process number the kernel gave this start, which is the entry the read is made on.
        // Why: a process number the test took from anywhere else would be no process of its own.
        let pid: i32 = i32::try_from(child.id()).expect("a process number fits one");
        let began: Instant = Instant::now();
        while !the_program_is_refused(pid) {
            assert!(
                began.elapsed() < THE_STAND_INS_PATIENCE,
                "the stand-in hid its own record within {THE_STAND_INS_PATIENCE:?}: {pid}"
            );
            std::thread::sleep(THE_WAIT_BETWEEN_TWO_READS);
        }
        // What: the stand-in, whose drop ends the process.
        // Why: every path out of the case, an assertion's panic included, then ends the stand-in.
        return AStandInThatHidesItsRecord {
            child,
        };
    }

    /// What:
    /// the process number of the stand-in,
    /// which the read of its record is made on.
    /// Why:
    /// the case asks the read about this process and about no other.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get pid(): number
    /// ```
    pub(in crate::toolchain) fn pid(&self) -> i32 {
        return i32::try_from(self.child.id()).expect("a process number fits one");
    }
}

/// What:
/// what the drop of a stand-in does.
/// Why:
/// the process ends on every path out of the case,
/// and never outlives the test that started it.
impl Drop for AStandInThatHidesItsRecord {
    /// What:
    /// ends the stand-in and waits for it,
    /// so the process is gone when the test returns.
    /// Why:
    /// a signal that is sent and not waited for leaves the process alive beside the next case.
    fn drop(&mut self) {
        // What: `kill` asks the kernel for `SIGKILL`, and its refusal means the process had already ended.
        // Why: the drop must not fail on a stand-in whose own start failed after it was forked.
        let _ended: std::io::Result<()> = self.child.kill();
        // What: `wait` reaps the ended process, so no entry of it is left in this test's own table.
        // Why: an unreaped process stays beside the case that started it.
        let _waited: std::io::Result<ExitStatus> = self.child.wait();
    }
}

/// What:
/// The whole second the wall clock stands in now.
/// Why:
/// It is the unit the copy's own birth is read in,
/// so the wait for the stand-in's start is counted in the same unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wallClockSecond(): number
/// ```
fn the_wall_clock_second() -> i64 {
    // What: the moment this line reads, as a count of whole seconds and nanoseconds since 1970 UTC.
    // Why: the file system reports a birth as that same wall-clock time.
    let now: Duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock stands after 1970");
    return i64::try_from(now.as_secs()).expect("a wall-clock second fits one");
}

/// What:
/// The whole second the directory at `directory` was born in.
/// Why:
/// It is the moment the pass compares a process's start with,
/// so the case places the stand-in's start past the same reading rather than past a guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function birthSecondOf(directory: string): number  // throws when the file system reports no birth
/// ```
fn the_birth_second_of(directory: &Path) -> i64 {
    // What: the facts `statx(2)` reports about the directory, asked for its birth alone.
    // Why: the birth is one field of that record and no other call reports it.
    let found: rustix::fs::Statx = statx(
        rustix::fs::CWD,
        directory,
        AtFlags::empty(),
        StatxFlags::BTIME,
    )
    .expect("the copy's birth is read");
    // What: whether the file system filled the birth field, which its own mask says.
    // Why: a file system without birth times answers the rest of the record and leaves this field empty.
    assert!(
        found.stx_mask & StatxFlags::BTIME.bits() != 0,
        "the file system reports the birth of {}",
        directory.display()
    );
    return found.stx_btime.tv_sec;
}

/// What:
/// Whether this account's own read of the program the process `pid` runs is refused with `EACCES`.
/// Why:
/// That refusal is what makes the pass judge the process by its start,
/// and a case's claim is only its own state when the process really is in that state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theProgramIsRefused(pid: number): boolean
/// ```
pub(in crate::toolchain) fn the_program_is_refused(pid: i32) -> bool {
    // What: the link the kernel keeps to the program this process runs.
    // Why: it is the first of the four reads the pass makes of a process's record.
    let program: PathBuf = PathBuf::from(format!("/proc/{pid}/exe"));
    return match std::fs::read_link(&program) {
        // What: the program, which this account may read, so the process hides nothing.
        // Why: a readable record leaves the stand-in no different from every other process.
        Ok(_target) => false,
        // What: the kernel's own refusal, compared with the number `EACCES` names.
        // Why: `EPERM` and `ENOENT` are different answers, and only `EACCES` is a hidden record.
        Err(error) => error.raw_os_error() == Some(Errno::ACCESS.raw_os_error()),
    };
}
