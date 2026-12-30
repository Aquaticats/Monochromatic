//! What:
//!  Times a clean scan of many files with the built `forbidden-strings` program
//!  against the same program's `--version` answer,
//!  in turns of processor time,
//!  and fails when the scan takes more processor time than the bound allows.
//! Why:
//!  `forbidden-strings` scans the changed files of every commit.
//!  A change that makes the scan several times slower still passes every correctness test
//!  and still reports linear growth with input size,
//!  and only the person committing meets it.
//!  Processor time keeps a busy computer's waits out of the ratio,
//!  and the turns compare the scan with a control in the same run instead of a fixed number of seconds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how-fast-a-scan-is.test.ts
//! ```

// The `wait4` call and the layout of its `rusage` record are Linux's, so this file is empty elsewhere.
#![cfg(target_os = "linux")]

/// What:
///     The whole comparison of two programs:
///     the subject takes one turn in each round and the control two.
/// Why:
///     One call takes the warm-up rounds,
///     the counted rounds and the verdict.
///     `#[allow(dead_code)]` lets parts of the included file this test does not use stand unused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as comparing from '../../../speed-comparison-in-turns/core-rust/src/comparing_two_programs.ts';
/// ```
#[path = "../../../speed-comparison-in-turns/core-rust/src/comparing_two_programs.rs"]
#[allow(dead_code)]
mod comparing_two_programs;
/// What:
///     The judge of counted turns:
///     whether the subject is within its bound,
///     over it,
///     or that the run says nothing.
/// Why:
///     The comparison reads a verdict from counted turns with it.
///     `#[allow(dead_code)]` lets parts of the included file this test does not use stand unused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as judging from '../../../speed-comparison-in-turns/core-rust/src/judging_the_turns.ts';
/// ```
#[path = "../../../speed-comparison-in-turns/core-rust/src/judging_the_turns.rs"]
#[allow(dead_code)]
mod judging_the_turns;
/// What:
///     `#[path = "..."] mod ...;` compiles the named file as a module of this test program,
///     as if its text stood here.
///     These three files are the whole library of `package/speed-comparison-in-turns/core-rust`.
/// Why:
///     This crate goes to crates.io and cannot list that unpublished package among its development dependencies,
///     the same reason `tests/time_grows_linearly.rs` reads the growth package this way.
///     `#[allow(dead_code)]` lets parts of the included file this test does not use stand unused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as speedComparison from '../../../speed-comparison-in-turns/core-rust/src/index.ts';
/// ```
#[path = "../../../speed-comparison-in-turns/core-rust/src/taking_turns.rs"]
#[allow(dead_code)]
mod taking_turns;

/// Import the comparison of the scan and its control.
/// What:
///     `compare_two_programs` takes the warm-up and counted turns in changing order and judges the ratio;
///     `Rounds` gives how many uncounted rounds,
/// how many counted rounds before the first verdict and how many at most;
///     `Side` names whether a turn is the subject or the control;
///     `TimeASide` is the interface a caller implements to time one side.
/// Why:
///     The scan is the subject and the same program's `--version` is the control,
///     run twice each round so the run can tell a busy moment from a slow scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compareTwoPrograms, Rounds, Side, TimeASide } from '../../../speed-comparison-in-turns/core-rust/src/comparing_two_programs.ts';
/// ```
use crate::comparing_two_programs::{
    Rounds,
    Side,
    TimeASide,
    compare_two_programs,
};

/// Import what the subject is held to.
/// What:
///     `Bounds` holds the figure compared,
///     the most times the subject may take the control
///     and how far the control's two arms may differ;
///     `Figure` picks the fastest tenth or the middle turn.
/// Why:
///     The limits of this guard belong here,
///     and the fastest tenth is close to what the program itself costs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Bounds, Figure } from '../../../speed-comparison-in-turns/core-rust/src/judging_the_turns.ts';
/// ```
use crate::judging_the_turns::{
    Bounds,
    Figure,
};

/// Import the thread's processor clock.
/// What:
///     `ClockId::ThreadCPUTime` picks the clock that counts only this thread's processor time,
///     `clock_gettime` reads it,
///     and `Timespec` is its seconds-and-nanoseconds record.
/// Why:
///     The byte-passing control runs in this test's own thread,
///     and its time must leave out waiting for a free processor on a busy computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.threadCpuUsage()
/// ```
use rustix::time::{
    ClockId,
    Timespec,
    clock_gettime,
};
/// Import the file functions.
/// What:
///     `fs` is the part of the standard library that reads,
///     writes,
///     creates and removes files and folders.
/// Why:
///     The test writes its rules and corpus files into a disposable folder
///     and removes them when it is done,
///     and the byte-passing control reads the same corpus files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// Import the hiding of a value from the optimiser.
/// What:
///     `black_box(x)` returns `x` while telling the compiler to assume it is used.
/// Why:
///     The control's byte computation must not be removed as dead code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: TypeScript has no such compiler hint.
/// ```
use std::hint::black_box;
/// Import the owned path type.
/// What:
///     `PathBuf` owns a path's text and may be appended to;
///     its sibling `Path` only lends a path someone else owns.
/// Why:
///     The fixture keeps owned paths to its rules file,
///     its cache folder and every corpus file,
///     and the command builder lends them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::PathBuf;
/// Import the program starter and the stream choices.
/// What:
///     `Command` describes a program and its words before it starts;
///     `Stdio::null` sends a stream to nowhere.
/// Why:
///     Each turn starts the built scanner as another program,
///     and the timed scan's output is thrown away so a pipe cannot fill and block it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Command as ProcessCommand,
    Stdio,
};
/// Import a length of time.
/// What:
///     `Duration` is a span of time with its unit in the type,
///     unlike a plain number of milliseconds.
/// Why:
///     The comparison asks each turn for a `Duration`,
///     and the processor time read from the operating system is converted into one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;

/// What:
///     The built scanner program this test runs.
///     `env!("CARGO_BIN_EXE_forbidden-strings")` reads the absolute path Cargo sets at compile time.
/// Why:
///     Every turn runs the same release binary a person runs,
///     so a slowdown in the program path is what the guard sees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BIN = process.env.FORBIDDEN_STRINGS_BIN!;
/// ```
const BIN: &str = env!("CARGO_BIN_EXE_forbidden-strings");
/// What:
///     One made-up literal rule,
///     long enough to match anywhere without the short-literal word-boundary gate.
/// Why:
///     The literal matcher is one of the two scan paths the timed work reaches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MADE_UP_LITERAL = 'mq7v-TimeGuardMadeUpLiteral-9k2p';
/// ```
const MADE_UP_LITERAL: &str = "mq7v-TimeGuardMadeUpLiteral-9k2p";
/// What:
///     One made-up restricted-regex rule with a literal seed and a bounded repeat.
/// Why:
///     The regex engine is the other scan path,
///     and its seed lets the batch prefilter reject clean lines while still scanning the whole text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MADE_UP_REGEX_RULE = '/qk7v-time-[0-9]{4}-madeup/';
/// ```
const MADE_UP_REGEX_RULE: &str = "/qk7v-time-[0-9]{4}-madeup/";
/// What:
///     The input text that satisfies the made-up regex rule.
/// Why:
///     The planted positive control proves the regex rule really matches before timing begins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MADE_UP_REGEX_TEXT = 'qk7v-time-1234-madeup';
/// ```
const MADE_UP_REGEX_TEXT: &str = "qk7v-time-1234-madeup";
/// What:
///     One ordinary short line without either made-up rule.
/// Why:
///     Repeating it makes the scanned corpus large and mostly clean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ORDINARY_LINE = 'an ordinary line of text with no made-up needle in it\n';
/// ```
const ORDINARY_LINE: &str = "an ordinary line of text with no made-up needle in it\n";
/// What:
///     One clean line that holds the regex rule's literal seed but not its digits and suffix.
/// Why:
///     Such a line passes the cheap literal gate and reaches the regex verification path,
///     so a slowdown there shows too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEAR_MISS_LINE = 'a line mentioning qk7v-time-abcdef-madeup but no digits\n';
/// ```
const NEAR_MISS_LINE: &str = "a line mentioning qk7v-time-abcdef-madeup but no digits\n";
/// What:
///     Every how many lines is the near-miss line.
/// Why:
///     One near-miss out of five keeps the regex path busy without making the fixture only near misses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEAR_MISS_EVERY = 5;
/// ```
const NEAR_MISS_EVERY: usize = 5;
/// What:
///     How many corpus files one scan reads.
/// Why:
///     Many files exercise the per-file work the pre-commit scan does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CORPUS_FILES = 32;
/// ```
const CORPUS_FILES: usize = 32;
/// What:
///     How many lines each corpus file holds.
/// Why:
///     Together with the file count this sets the bytes one turn scans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LINES_PER_FILE = 4096;
/// ```
const LINES_PER_FILE: usize = 4096;
/// What:
///     Rounds thrown away before the counted ones,
///     while the cache and the files get into the file cache.
/// Why:
///     The first run also writes the compiled rules cache.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WARM_UP_ROUNDS = 1;
/// ```
const WARM_UP_ROUNDS: usize = 1;
/// What:
///     Counted rounds of the comparison before the first verdict.
/// Why:
///     Five settled turns show a clear slowdown while keeping the test short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COUNTED_ROUNDS = 5;
/// ```
const COUNTED_ROUNDS: usize = 5;
/// What:
///     Counted rounds at most.
/// Why:
///     A run disturbed by another program takes more rounds instead of failing on one bad turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COUNTED_ROUNDS_AT_MOST = 15;
/// ```
const COUNTED_ROUNDS_AT_MOST: usize = 15;
/// What:
///     How far the control's two arms may differ before the run says nothing.
/// Why:
///     A quarter is the bound the other speed tests in the repository use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_SPREAD_OF_VERSION = 1.25;
/// ```
const MOST_SPREAD_OF_VERSION: f64 = 1.25;
/// What:
///     Most processor time one scan may take,
///     as a multiple of what the same program's `--version` takes.
/// Why:
///     Set from the measured unchanged ratios;
///     one and a half times their highest
///     leaves room for another machine while still catching a scan made clearly slower.
///     Measured on a rented 4-vCPU Beam machine on 2026-12-30:
///     ratios 19.914 to 21.103 over six runs of unchanged code.
///     One and a half times 21.103 is 31.655,
///     rounded up to 32.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_TIMES_THE_VERSION = 32.0;
/// ```
const MOST_TIMES_THE_VERSION: f64 = 32.0;

/// What:
///     The fixture one test owns:
///     its folder,
///     the rules file,
///     the disposable cache folder
///     and the corpus files a scan reads.
/// Why:
///     Every turn points the scanner at the same prepared files,
///     and the planted positive control lives in the same folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Fixture = { root: string; rules: string; cache: string; files: string[]; planted: string };
/// ```
struct Fixture {
    /// The fixture's own folder,
    /// which is also the working folder of each scan.
    root: PathBuf,
    /// The legacy rules file holding the two made-up rules.
    rules: PathBuf,
    /// The process-owned cache directory,
    /// never the user's real cache.
    cache: PathBuf,
    /// Every corpus file passed to a scan,
    /// in one fixed order.
    files: Vec<PathBuf>,
    /// One small file holding both made-up matches and never passed to a timed scan.
    planted: PathBuf,
}

/// What:
///     Writes the rules and corpus files into a fresh folder under Cargo's target temporary folder.
/// Why:
///     The timed scan needs real files and loaded rules,
///     and a removable folder keeps the test's state away from the person's own home and cache.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeFixture(label: string): Fixture
/// ```
fn write_fixture(label: &str) -> Fixture {
    // What:     `PathBuf::from(x)` makes an owning path from the build temporary folder,
    //           `.join(y)` appends one path part,
    //           and `format!(...)` builds that part with the process number and label.
    // Why:      Every test run gets its own folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = join(env.CARGO_TARGET_TMPDIR, `forbidden-strings-scan-speed-${process.pid}-${label}`);
    // ```
    let root: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "forbidden-strings-scan-speed-{}-{label}",
        std::process::id()
    ));
    // What:     `.exists()` asks whether an earlier run left the folder;
    //           `fs::remove_dir_all(&root)` removes it with its contents.
    // Why:      A stale folder must not change what the test loads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rmSync(root, { recursive: true, force: true });
    // ```
    if root.exists() {
        fs::remove_dir_all(&root).expect("an earlier run's fixture folder can be removed");
    }
    // `create_dir_all` makes the folder and its missing parents.
    fs::create_dir_all(&root).expect("a fixture folder can be made");
    // A `.git` directory stops the scanner's repository-root search at the fixture.
    fs::create_dir_all(root.join(".git")).expect("a repository marker can be made");
    // What:     `format!(...)` builds the legacy rules text with one made-up rule per line.
    // Why:      The public loader reads a rules file, and its contents are invented here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rulesText = `${MADE_UP_LITERAL}\n${MADE_UP_REGEX_RULE}\n`;
    // ```
    let rules_text: String = format!("{MADE_UP_LITERAL}\n{MADE_UP_REGEX_RULE}\n");
    // The path of the rules file inside the fixture folder.
    let rules: PathBuf = root.join("made-up-rules.txt");
    // Write the rules text to that file.
    fs::write(&rules, &rules_text).expect("the made-up rules file can be written");
    // The disposable cache directory; the scanner creates its contents itself.
    let cache: PathBuf = root.join("cache");
    // Make the cache directory before the planted control run.
    fs::create_dir_all(&cache).expect("the fixture cache folder can be made");
    // What:     `String::with_capacity(n)` makes an owning text with room for `n` bytes.
    // Why:      Building one corpus file's whole text first avoids repeated reallocation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let content = '';
    // ```
    let mut content: String = String::with_capacity(LINES_PER_FILE * ORDINARY_LINE.len());
    for line in 0..LINES_PER_FILE {
        if line % NEAR_MISS_EVERY == 0 {
            content.push_str(NEAR_MISS_LINE);
        } else {
            content.push_str(ORDINARY_LINE);
        }
    }
    // What:     `Vec::new()` makes an empty growable list.
    // Why:      The fixture collects the paths of its corpus files for the command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files: string[] = [];
    // ```
    let mut files: Vec<PathBuf> = Vec::new();
    for index in 0..CORPUS_FILES {
        // The corpus file's path inside the fixture folder.
        let file: PathBuf = root.join(format!("corpus-{index:02}.txt"));
        // Write the same clean text to every corpus file.
        fs::write(&file, &content).expect("a corpus file can be written");
        files.push(file);
    }
    // What:     `format!(...)` builds one planted line holding both made-up matches.
    // Why:      A single line matching both rules proves both scan paths are reached.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plantedText = `ordinary line\n${MADE_UP_LITERAL} and ${MADE_UP_REGEX_TEXT}\n`;
    // ```
    let planted_text: String =
        format!("ordinary line\n{MADE_UP_LITERAL} and {MADE_UP_REGEX_TEXT}\n");
    // The path of the planted file.
    let planted: PathBuf = root.join("planted.txt");
    // Write the planted file.
    fs::write(&planted, &planted_text).expect("the planted file can be written");
    // The owned fixture record.
    return Fixture {
        root,
        rules,
        cache,
        files,
        planted,
    };
}

/// What:
///     Reads the processor time the process `pid` used,
///     every thread included,
///     by waiting for it to end with `wait4`.
/// `&mut ProcessCommand` lends the command description so this function may add the null streams.
/// Why:
///     Time spent waiting for a free processor is not added to that clock,
///     so another program on a busy computer does not fail this guard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processorTimeOfTurn(command: ProcessCommand): number
/// ```
fn processor_time_of_a_turn(command: &mut ProcessCommand) -> Duration {
    // What:     `.stdout(Stdio::null())`, `.stderr(Stdio::null())` throw both streams away,
    //           `.spawn()` starts the program and returns a handle.
    // Why:      The scan's findings and cache warnings must not fill a pipe and block the timed program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = command.stdout('ignore').stderr('ignore').spawn();
    // ```
    let mut child = command
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start the forbidden-strings program");
    // What:     `i32::try_from(child.id())` converts the operating system's process number to `i32`,
    //           and `.expect(...)` takes it out of the `Ok` value.
    // Why:      `wait4` takes the process number in C's `i32` type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pid = child.pid;
    // ```
    let pid: i32 = i32::try_from(child.id()).expect("process id fits");
    // What:     `libc::c_int` is C's `int`, and `0` is the empty exit status `wait4` fills in.
    // Why:      `wait4` reports how the program ended through this pointer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let status = 0;
    // ```
    let mut status: libc::c_int = 0;
    // What:     `std::mem::zeroed()` builds zeroed bytes for a C record,
    //           wrapped in `unsafe` because reading uninitialized memory would be undefined.
    // Why:      `wait4` fills in the processor-time record it is handed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const usage = { utime: { sec: 0, usec: 0 }, stime: { sec: 0, usec: 0 } };
    // ```
    let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
    // What:     `libc::wait4(pid, &mut status, 0, &mut usage)` waits for that process to end,
    //           collects its exit status and the processor time of it and its children,
    //           and answers the process number it reaped.
    // Why:      The returned `usage` measures what the scanner itself cost without another program's waits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waited = wait4(pid, status, 0, usage);
    // ```
    let waited: libc::pid_t = unsafe { libc::wait4(pid, &mut status, 0, &mut usage) };
    // What:     `assert_eq!(a, b, "...")` stops the test unless both numbers match.
    // Why:      A failed wait would otherwise make an empty time look fast.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(waited === pid);
    // ```
    assert_eq!(
        waited,
        pid,
        "wait4 failed: {}",
        std::io::Error::last_os_error()
    );
    // What:     `child.wait()` asks the standard library to collect the process status as well.
    // Why:      It finds the process already reaped and its answer is discarded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // void child.wait();
    // ```
    let _ = child.wait();
    // What:     `libc::WIFEXITED(status)` asks whether the program ended with an exit code,
    //           `libc::WEXITSTATUS(status)` reads that code,
    //           and the `assert!` requires zero.
    // Why:      A scan that failed at once would look fast and prove nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(exitedNormally(status) && exitCode(status) === 0);
    // ```
    assert!(
        libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0,
        "the program ended with status {status}"
    );
    // What:     `usage.ru_utime.tv_sec` and `usage.ru_stime.tv_sec` are the whole seconds of user and system processor time,
    //           summed and converted to `u64`.
    // Why:      `Duration` takes unsigned seconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seconds = usage.utime.sec + usage.stime.sec;
    // ```
    let seconds: u64 = (usage.ru_utime.tv_sec + usage.ru_stime.tv_sec) as u64;
    // What:     The two microsecond fields summed.
    // Why:      Both parts of the time belong to the same turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const microseconds = usage.utime.usec + usage.stime.usec;
    // ```
    let microseconds: i64 = usage.ru_utime.tv_usec + usage.ru_stime.tv_usec;
    // What:     `u32::try_from(microseconds * 1_000)` converts microseconds to nanoseconds and checks the range.
    // Why:      `Duration::new` takes unsigned nanoseconds below one whole second's worth,
    //           and it carries any overflow into seconds itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nanoseconds = microseconds * 1000;
    // ```
    let nanoseconds: u32 =
        u32::try_from(microseconds * 1_000).expect("microseconds fit as nanoseconds");
    // The turn's processor time as a `Duration`.
    return Duration::new(seconds, nanoseconds);
}

/// What:
///     The control one measurement compares the scan against.
/// Why:
///     One fixture measures the version control and both byte-passing controls in the same run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ControlKind = 'version' | 'byteSum' | 'byteScalar';
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ControlKind {
    /// The same binary's `--version` answer.
    Version,
    /// Reading the corpus files and summing each file's bytes with one `black_box` at the end.
    ByteSum,
    /// Reading the corpus files and summing each byte through `black_box` on every byte.
    ByteScalar,
}

/// What:
///     The two arms that take turns:
///     a clean scan of the corpus and one of the controls.
/// Why:
///     Both arms use the same fixture,
///     so a candidate control is judged against the same scan in the same run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AScanAndControl = Fixture;
/// ```
struct AScanAndControl {
    /// The fixture whose rules and corpus the scan reads.
    fixture: Fixture,
    /// Which control takes the control turns.
    control: ControlKind,
}

/// What:
///     `impl TimeASide for AScanAndControl` gives the comparison the one method it asks for.
/// Why:
///     The comparison lets each side take turns through this method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // AScanAndControl implements TimeASide
/// ```
impl TimeASide for AScanAndControl {
    /// What:
    ///     Runs one turn of the subject scan or the control's `--version` answer and answers its processor time.
    /// Why:
    ///     The comparison asks for a turn of each arm until its verdict is settled.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// time(side: Side): Duration { ... }
    /// ```
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        // What:     `ProcessCommand::new(BIN)` describes the built scanner program,
        //           and `mut` lets this function add its arguments and environment.
        // Why:      Each turn starts a fresh process for the same program.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const command = spawnCommand(BIN);
        // ```
        let mut command: ProcessCommand = ProcessCommand::new(BIN);
        // What:     `.env_clear()` removes the caller's environment,
        //           `.env(name, value)` sets one variable for the child.
        // Why:      The child never reads ambient rules or logging settings,
        //           and every turn uses the same disposable cache and one worker thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.env = { FORBIDDEN_STRINGS_CACHE_DIR: fixture.cache, RAYON_NUM_THREADS: '1' };
        // ```
        command
            .env_clear()
            .env("FORBIDDEN_STRINGS_CACHE_DIR", &self.fixture.cache)
            .env("RAYON_NUM_THREADS", "1")
            .current_dir(&self.fixture.root);
        if side == Side::Subject {
            // What:     `.arg("--rules")` and `.arg(&self.fixture.rules)` add the explicit rules file to scan with,
            //           and the loop adds every corpus file as a positional operand.
            // Why:      The positional files are the scan the pre-commit budget pays for.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // command.args(['--rules', fixture.rules, ...fixture.files]);
            // ```
            command.arg("--rules").arg(&self.fixture.rules);
            for file in &self.fixture.files {
                command.arg(file);
            }
        } else {
            return match self.control {
                ControlKind::Version => {
                    // What:     `.arg("--version")` asks the same program to print its version and exit before loading rules.
                    // Why:      This is the old control: the same program's start and argument parsing, without scanning.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // command.arg('--version');
                    // ```
                    command.arg("--version");
                    processor_time_of_a_turn(&mut command)
                }
                ControlKind::ByteSum => read_and_sum_each_file(&self.fixture.files),
                ControlKind::ByteScalar => read_and_sum_each_byte(&self.fixture.files),
            };
        }
        // The subject turn's processor time.
        return processor_time_of_a_turn(&mut command);
    }
}

/// What:
///     Reads the thread's processor time as a duration.
/// Why:
///     The in-process controls are timed on the measuring thread's own processor time,
///     so waiting for a processor is not counted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function threadProcessorTime(): number
/// ```
fn thread_processor_time() -> Duration {
    let now: Timespec = clock_gettime(ClockId::ThreadCPUTime);
    let nanoseconds: u32 = u32::try_from(now.tv_nsec)
        .expect("a clock reading holds less than a thousand million nanoseconds");
    return Duration::new(now.tv_sec.unsigned_abs(), nanoseconds);
}

/// What:
///     Reads every corpus file and sums its bytes,
///     hiding one sum from the optimiser,
///     and answers the thread processor time that took.
/// Why:
///     This is a candidate control that does work of the scan's own kind without calling any scanner code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAndSumEachFile(files: string[]): Duration
/// ```
fn read_and_sum_each_file(files: &[PathBuf]) -> Duration {
    let started: Duration = thread_processor_time();
    let mut total: u64 = u64::default();
    for file in files {
        let bytes: Vec<u8> = fs::read(file).expect("read a corpus file for the byte control");
        let mut sum: u64 = u64::default();
        for byte in &bytes {
            sum = sum.wrapping_add(u64::from(*byte));
        }
        total = total.wrapping_add(black_box(sum));
    }
    black_box(total);
    return thread_processor_time().saturating_sub(started);
}

/// What:
///     Reads every corpus file and adds each byte through `black_box`,
///     and answers the thread processor time that took.
/// Why:
///     This candidate control keeps every byte addition opaque so the loop cannot vectorise,
///     showing whether that follows the machine better than the end-only `black_box`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAndSumEachByte(files: string[]): Duration
/// ```
fn read_and_sum_each_byte(files: &[PathBuf]) -> Duration {
    let started: Duration = thread_processor_time();
    let mut total: u64 = u64::default();
    for file in files {
        let bytes: Vec<u8> = fs::read(file).expect("read a corpus file for the byte control");
        let mut sum: u64 = u64::default();
        for byte in &bytes {
            sum = black_box(sum.wrapping_add(u64::from(*byte)));
        }
        total = total.wrapping_add(sum);
    }
    black_box(total);
    return thread_processor_time().saturating_sub(started);
}

/// What:
///     `#[test]` marks a test case.
///     It writes the fixture,
///     checks both made-up rules match a planted file,
///     then compares a clean scan against the same program's `--version` in turns.
/// Why:
///     A scan made several times slower must turn this test red even on a busy computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('a clean scan stays within the bound beside the same program version', () => { ... });
/// ```
#[test]
fn a_clean_scan_stays_within_the_bound_beside_the_same_binarys_version() {
    // The fresh fixture this test owns.
    let fixture: Fixture = write_fixture("scan-against-version");
    // What:     `ProcessCommand::new(BIN)` starts the built program once on the planted file,
    //           `.args(["--rules"])` with `.arg(&fixture.rules)` and `.arg(&fixture.planted)` names the rule file and target,
    //           `.output()` waits for the end and captures both output streams.
    // Why:      A scan that matched nothing would be fast and prove nothing,
    //           so this positive control must report both made-up rules before timing starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const planted = spawnSync(BIN, ['--rules', fixture.rules, fixture.planted], { env });
    // ```
    let planted = ProcessCommand::new(BIN)
        .env_clear()
        .env("FORBIDDEN_STRINGS_CACHE_DIR", &fixture.cache)
        .env("RAYON_NUM_THREADS", "1")
        .current_dir(&fixture.root)
        .arg("--rules")
        .arg(&fixture.rules)
        .arg(&fixture.planted)
        .output()
        .expect("run the planted control");
    assert_eq!(
        planted.status.code(),
        Some(1),
        "the planted file must report the made-up findings"
    );
    // What:     `String::from_utf8_lossy(&planted.stderr)` reads the captured error stream as text,
    //           replacing invalid bytes instead of failing.
    // Why:      The finding lines are on standard error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stderr = planted.stderr.toString();
    // ```
    let stderr: std::borrow::Cow<'_, str> = String::from_utf8_lossy(&planted.stderr);
    assert!(
        stderr.contains("planted.txt:2 rule=0"),
        "the literal rule did not match the planted line: {stderr}"
    );
    assert!(
        stderr.contains("planted.txt:2 rule=1"),
        "the regex rule did not match the planted line: {stderr}"
    );
    // The value the comparison asks for turns.
    let mut programs: AScanAndControl = AScanAndControl {
        fixture,
        control: ControlKind::Version,
    };
    // What:     `compare_two_programs` takes the warm-up and counted turns in changing order,
    //           then answers a judgement whose `.expect_within` prints every number
    //           and stops the test when the scan is over its bound or the run says nothing.
    // Why:      The ratio to the control in turns is what makes the bound meaningful on another machine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // compareTwoPrograms(programs, rounds, bounds).expectWithin('a clean scan against the same binary version, processor time');
    // ```
    compare_two_programs(
        &mut programs,
        Rounds {
            warm_up: WARM_UP_ROUNDS,
            at_least: COUNTED_ROUNDS,
            at_most: COUNTED_ROUNDS_AT_MOST,
        },
        Bounds {
            figure: Figure::NearFastest,
            most_times: MOST_TIMES_THE_VERSION,
            most_control_spread: MOST_SPREAD_OF_VERSION,
        },
    )
    .expect_within("a clean scan against the same binary's --version, processor time");
}

/// What:
///     A bound above every measured candidate ratio,
///     so a candidate measurement never fails on its bound.
/// Why:
///     Temporary probe measurements only read the ratio;
///     the final test uses its chosen bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROBE_BOUND = 1000.0;
/// ```
const PROBE_BOUND: f64 = 1_000.0;

/// What:
///     Measures every candidate control against the scan in the same run and prints each ratio.
/// Why:
///     The candidate whose ratios lie closest together across machines is the one to keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('measures the control candidates', () => { ... });
/// ```
#[test]
fn measure_control_candidates() {
    for (label, control) in [
        ("candidate_a_version", ControlKind::Version),
        ("candidate_b_byte_sum", ControlKind::ByteSum),
        ("candidate_c_byte_scalar", ControlKind::ByteScalar),
    ] {
        let fixture: Fixture = write_fixture(label);
        let mut programs: AScanAndControl = AScanAndControl {
            fixture,
            control,
        };
        let judged = compare_two_programs(
            &mut programs,
            Rounds {
                warm_up: WARM_UP_ROUNDS,
                at_least: COUNTED_ROUNDS,
                at_most: COUNTED_ROUNDS_AT_MOST,
            },
            Bounds {
                figure: Figure::NearFastest,
                most_times: PROBE_BOUND,
                most_control_spread: MOST_SPREAD_OF_VERSION,
            },
        );
        judged.expect_within(label);
    }
}
