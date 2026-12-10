//! What:
//!  A measurement,
//!  not a control:
//!  what one companion run costs inside a guest while this crate's own build of
//!  the arm's target compiles beside it in that same guest,
//!  as a ratio to the same probe on that guest with the build idle,
//!  every arm interleaved in the same round.
//! Why:
//!  Issue 6661 reports the tenth of eleven step 22 runs in one guest,
//!  after a 67 minute build with the host's load average above 80,
//!  failing because the account companion answered past its 100 ms deadline
//!  and the add took the ordinary Git route.
//!  The shipped bound cites five interleaved rounds measured on this workstation on 2026-11-24
//!  (`doc/planning/cli-git-zfs-account-companion-cost.md`),
//!  and that page's own limits say the guest arm reported no second timing,
//!  so the margin rested on this host's samples alone
//!  (`AGENTS.md`,
//!  rule `LQM`).
//!  This arm takes the same probe in a guest:
//!  the preflight the add makes,
//!  `run_under` with no switch,
//!  timed around the call alone,
//!  once while this crate builds beside it and once while that guest's build is idle,
//!  and it reports the two as a ratio with its range rather than as an absolute time
//!  (`AGENTS.md`,
//!  rule `TVC`).
//!  The load the round's own build makes is the subject,
//!  and no loop of this arm adds load of its own.
//!
//! Run,
//!  in a guest that holds the crate's build folder,
//!  the whole library's test targets already built there:
//! `mise run //package/git-policy/cli:native:rented:test -- <machine> --run-ignored only --no-capture companion_guest_cost_measurement`
//! and,
//!  first,
//!  the spread on unchanged input before any ratio
//!  (`AGENTS.md`,
//!  rule `QNB`):
//! `... --run-ignored only --no-capture companion_guest_cost_measurement_spread`.
//!  `CLI_GIT_ACCOUNT_COMPANION_GUEST_MEASUREMENT_ROOT` names a scratch folder outside the pushed tree,
//!  and where it names none the folder is
//!  `companion-guest-measurement` under the build directory the guest's own call exported.
//!  What one sample is:
//!  one whole companion run,
//!  timed with the monotonic clock around the probe alone.
//!  What the build beside it is:
//!  `cargo build --locked --offline --tests --features test-only-switches` in the pushed tree,
//!  at the guest's own default job count unless `CLI_GIT_ACCOUNT_COMPANION_GUEST_BUILD_JOBS` names another,
//!  after this crate's root source has been given a new modification time so the
//!  build really compiles the arm's own target rather than finding it up to date.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const round of rounds) {
//!   touch(libRs);
//!   const build = startBuild();
//!   while (!ended(build) && beside.length < SAMPLES) { sleep(SPACING); beside.push(sample()); }
//!   await build;
//!   for (let i = 0; i < beside.length; i += 1) { sleep(SPACING); idle.push(sample()); }
//!   print(ratio(median(beside), median(idle)));
//! }
//! ```

use super::run_under;
use crate::making_and_mounting_a_worktree_clone::the_account_companion_of_the_zfs_add::companion_deadline::COMPANION_DEADLINE;
use crate::making_and_mounting_a_worktree_clone::the_account_companion_of_the_zfs_add::companion_scratch::RuntimeFolder;
use crate::making_and_mounting_a_worktree_clone::the_account_companion_of_the_zfs_add::companion_test_switch::Switch;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use std::fs::{
    File,
    OpenOptions,
};
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
    SystemTime,
};

/// Where the measurement's logs and its runtime folder live,
/// which the run may name rather than this arm guessing a place inside the pushed tree.
const ROOT_VARIABLE: &str = "CLI_GIT_ACCOUNT_COMPANION_GUEST_MEASUREMENT_ROOT";

/// The job count the build beside the probe runs at,
/// which the run names only to ask for another;
/// unset,
/// `cargo` uses the guest's own count,
/// which is what the rented machine's driver already builds with.
const BUILD_JOBS_VARIABLE: &str = "CLI_GIT_ACCOUNT_COMPANION_GUEST_BUILD_JOBS";

/// The name of this measurement's own runtime folder under the resolved root,
/// so the sampling never reads or writes the session's runtime directory.
const RUNTIME_FOLDER_NAME: &str = "runtime";

/// The folder this measurement keeps its logs and its runtime folder in,
/// under the build directory the guest's own call exported.
/// Why:
///  A rented machine's call exports `CARGO_TARGET_DIR` into the step it runs,
///  so this folder is outside the pushed tree,
///  which the next call replaces whole,
///  and inside the build folder,
///  which the machine keeps.
const MEASUREMENT_FOLDER_NAME: &str = "companion-guest-measurement";

/// The source whose modification time a round moves before it builds,
/// which is this crate's whole library:
/// a new time on it makes `cargo` recompile the crate and the test targets that link it,
/// so the build beside the probe is the build of the arm's own target rather
///  than a build that found everything up to date.
const THE_SOURCE_A_ROUND_REBUILDS: &str = "src/lib.rs";

/// How many samples the spread is measured over on unchanged input,
/// before any ratio is reported.
const SPREAD_SAMPLES: usize = 40;

/// How many rounds the two arms are interleaved over.
const ROUNDS: usize = 5;

/// The most samples one arm of one round is made of.
const SAMPLES: usize = 40;

/// The pause before each sample,
/// which places the samples across the round's window rather than inside its first few milliseconds:
/// samples taken back to back meet one instant of the build,
/// so the arm would report one moment of the load instead of the load.
/// It is no wait for a condition and asserts nothing;
/// the round's own wait is the build's,
/// below.
const SAMPLE_SPACING: Duration = Duration::from_millis(500);

/// The longest one round waits for its build.
/// Why:
///  A build this arm cannot finish must cost one round rather than the whole run,
///  and a compiler still running in a guest bills for it and loads the next arm.
const THE_BUILD_IS_GIVEN_UP_AT: Duration = Duration::from_secs(3_600);

/// The words every line of this arm's output begins with,
/// which the record quotes and the control below requires of it.
const THE_RATIO_LINE: &str = "COMPANION GUEST COST";

/// What:
///  The folder this measurement writes in,
///  from the variable the run names or from the build directory the guest's own call exported.
/// Why:
///  A measurement that guessed a place would write inside the pushed tree on a rented machine,
///  where the next call replaces it,
///  and a person reading the log would not know where the build's own log went.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function measurementRoot(): string {
///   return process.env[ROOT_VARIABLE]
///     ?? join(env('CARGO_TARGET_DIR'), MEASUREMENT_FOLDER_NAME);
/// }
/// ```
fn measurement_root() -> PathBuf {
    // What:     the folder the run named, where it named one.
    // Why:      a person who wants the logs somewhere else says so once, and no code here decides for them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = process.env[ROOT_VARIABLE];
    // ```
    if let Some(named) = std::env::var_os(ROOT_VARIABLE) {
        return PathBuf::from(named);
    }
    // What:     the build directory a rented machine's call exported into its step.
    // Why:      the folder of the run's own belongs beside the build's artifacts, which the machine keeps,
    //           and never inside the tree the next call replaces whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const buildDirectory = process.env.CARGO_TARGET_DIR;
    // ```
    let Ok(build_directory) = std::env::var("CARGO_TARGET_DIR") else {
        panic!(
            "set {ROOT_VARIABLE} to a scratch folder outside the pushed tree, or run where CARGO_TARGET_DIR names a build directory, which is where this measurement writes its build's logs"
        );
    };
    // What:     this measurement's own folder inside that build directory.
    // Why:      its name is this arm's, so nothing else of the crate's build shares it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(buildDirectory, MEASUREMENT_FOLDER_NAME);
    // ```
    return PathBuf::from(build_directory).join(MEASUREMENT_FOLDER_NAME);
}

/// What:
///  The runtime folder every sample's companion run keeps its scratch under,
///  made under the root this measurement resolved.
/// Why:
///  The companion takes its runtime folder as an input,
///  so a measurement names a folder of its own and never the process's `XDG_RUNTIME_DIR`,
///  which a guest's non-interactive session may not have at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runtimeFolder(root: string): RuntimeFolder {
///   const folder = join(root, RUNTIME_FOLDER_NAME);
///   mkdirSync(folder, { recursive: true });
///   return RuntimeFolder.at(folder);
/// }
/// ```
fn runtime_folder(root: &Path) -> RuntimeFolder {
    // What:     the runtime folder's own path under the root the run named.
    // Why:      one place holds it, so the samples and the logs stay apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = join(root, RUNTIME_FOLDER_NAME);
    // ```
    let folder: PathBuf = root.join(RUNTIME_FOLDER_NAME);
    // What:     `create_dir_all` makes the folder and the root above it where neither exists.
    // Why:      a rented machine's build directory holds neither before the first round.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(folder, { recursive: true });
    // ```
    std::fs::create_dir_all(folder.as_path())
        .expect("the measurement's runtime folder is creatable");
    // What:     the folder as a runtime folder the companion accepts.
    // Why:      `RuntimeFolder::at` answers the refusal a folder that is no directory earns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return RuntimeFolder.at(folder);
    // ```
    return RuntimeFolder::at(folder.as_path())
        .expect("the measurement's runtime folder is a directory");
}

/// What:
///  One round's build log opened for appending,
///  so both of the build's streams land in one file.
/// Why:
///  Two handles on one log write at the ends their own offsets name,
///  and an appending handle never overwrites what the other wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openTheLog(log: string): FileHandle { return openSync(log, 'a'); }
/// ```
fn open_the_log(log: &Path) -> File {
    return OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)
        .expect("the round's own build log is creatable in the scratch folder");
}

/// What:
///  One companion run,
///  timed with the monotonic clock around the probe alone,
///  which is the call the add makes before its first write.
/// Why:
///  The deadline bounds exactly this call,
///  so a sample that timed anything else would size a different bound;
///  the run must also pass,
///  because a guest that skips the companion (a profile that denies the
///  namespace) would otherwise report the cost of a run that did no work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function timeTheCompanion(runtime: RuntimeFolder): Duration {
///   const began = performance.now();
///   const verdict = runUnder(runtime, Switch.None, COMPANION_DEADLINE);
///   const taken = performance.now() - began;
///   if (!verdict.goesAhead) throw new Error(verdict.lines());
///   return taken;
/// }
/// ```
fn time_the_companion(runtime: &RuntimeFolder) -> Duration {
    // What:     `Instant::now()` is the monotonic clock's reading, which no wall-clock correction moves backwards.
    // Why:      a sample is a difference of two readings, so the clock must not step between them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const began = performance.now();
    // ```
    let began: Instant = Instant::now();
    // What:     `Switch::None` is the arm a shipped run takes: no test-only switch at all, so the companion runs every
    //           step.
    // Why:      the deadline bounds the shipped preflight, and a run a switch disabled costs nothing to time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const verdict = runUnder(runtime, { kind: 'none' }, COMPANION_DEADLINE);
    // ```
    let verdict = run_under(runtime, Switch::None, COMPANION_DEADLINE);
    // What:     `elapsed()` is the monotonic clock's difference from that reading to now.
    // Why:      it is the span the deadline is compared against, and nothing else is timed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const taken = performance.now() - began;
    // ```
    let taken: Duration = began.elapsed();
    // What:     `the_managed_attach_goes_ahead()` answers whether the companion passed or skipped rather than refused.
    // Why:      a refused sample is one the shipped add would not have waited for at all, so it cannot size the
    //           deadline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!verdict.theManagedAttachGoesAhead) throw new Error(verdict.lines().join('\n'));
    // ```
    assert!(
        verdict.the_managed_attach_goes_ahead(),
        "the companion refused in this guest, so no sample was taken: {:?}",
        verdict.lines()
    );
    // What:     the sample, handed back as this function's own answer.
    // Why:      the caller puts it in the arm it is measuring.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return taken;
    // ```
    return taken;
}

/// What:
///  The middle sample of one arm,
///  taken as the upper middle where the count is even.
/// Why:
///  The middle is what a round's ratio is built from,
///  so one cold sample moves the range and not the ratio.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function median(samples: Duration[]): Duration {
///   const sorted = [...samples].sort();
///   return sorted[Math.floor(sorted.length / 2)];
/// }
/// ```
fn median(samples: &[Duration]) -> Duration {
    // What:     a sorted copy of the arm's samples, so the reading never reorders what the caller holds.
    // Why:      the range is asked of the same arm afterwards, and a middle that sorted in place would hide the order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sorted = [...samples].sort((a, b) => a - b);
    // ```
    let mut sorted: Vec<Duration> = samples.to_vec();
    // What:     `sort_unstable` orders the durations in place; no two readings need keep their arrival order.
    // Why:      the middle is a value, and stability would cost memory for nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // sorted.sort((a, b) => a - b);
    // ```
    sorted.sort_unstable();
    // What:     the sample at the middle index, or nothing when the arm holds none.
    // Why:      an arm that took no sample must not read as a fast one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return sorted[Math.floor(sorted.length / 2)] ?? 0;
    // ```
    return sorted.get(sorted.len() / 2).copied().unwrap_or_default();
}

/// What:
///  The shortest and the longest sample of one arm.
/// Why:
///  a ratio whose arms' ranges overlap is not a finding,
///  and no reader can tell that from two middles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function range(samples: Duration[]): [Duration, Duration] {
///   const sorted = [...samples].sort();
///   return [sorted[0], sorted[sorted.length - 1]];
/// }
/// ```
fn range(samples: &[Duration]) -> (Duration, Duration) {
    // What:     the sorted copy the two ends are read from.
    // Why:      sorted once here rather than twice in the caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sorted = [...samples].sort((a, b) => a - b);
    // ```
    let mut sorted: Vec<Duration> = samples.to_vec();
    sorted.sort_unstable();
    // What:     the first and the last reading of the sorted arm, or zero for an arm that holds none.
    // Why:      those two are the arm's range, and an empty arm answers zero so a caller's line still prints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [sorted[0] ?? 0, sorted[sorted.length - 1] ?? 0];
    // ```
    return (
        sorted.first().copied().unwrap_or_default(),
        sorted.last().copied().unwrap_or_default(),
    );
}

/// What:
///  One duration in milliseconds,
///  as a floating point number so a ratio of two of them reads.
/// Why:
///  the record prints milliseconds and ratios,
///  and a whole number of milliseconds would round a 1.7 ms sample to 2.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function millis(within: Duration): number { return within.asSeconds() * 1000; }
/// ```
fn millis(within: Duration) -> f64 {
    return within.as_secs_f64() * 1_000.0;
}

/// What:
///  The ratio of one round's beside arm to its idle arm,
///  both measured in that round.
/// Why:
///  the record reports a ratio and never an absolute time
///  (`AGENTS.md`,
///  rule `TVC`),
///  and the denominator is that round's own idle reading,
///  so the ratio cannot be built from a figure another machine gave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ratioOf(beside: Duration, idle: Duration): number { return beside.asSeconds() / idle.asSeconds(); }
/// ```
fn ratio_of(
    beside: Duration,
    idle: Duration,
) -> f64 {
    if idle.is_zero() {
        return 0.0;
    }
    return beside.as_secs_f64() / idle.as_secs_f64();
}

/// What:
///  Give this crate's root source a modification time of now,
///  so the next build compiles the crate and the targets that link it.
/// Why:
///  the guest's build folder outlives its calls,
///  so a build started with nothing changed would find every unit up to date and load nothing,
///  and the arm's subject is the load a build makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function giveTheSourceANewTime(manifest: string): void {
///   utimesSync(join(manifest, THE_SOURCE_A_ROUND_REBUILDS), new Date(), new Date());
/// }
/// ```
fn give_the_source_a_new_time(manifest: &Path) {
    // What:     the crate's root source inside the pushed tree.
    // Why:      it is the one file whose new time invalidates every unit of the crate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = join(manifest, THE_SOURCE_A_ROUND_REBUILDS);
    // ```
    let source: PathBuf = manifest.join(THE_SOURCE_A_ROUND_REBUILDS);
    // What:     that source opened for reading, which is all the time is set through.
    // Why:      `File::set_modified` is the standard library's own answer for setting a modification time, so the arm
    //           adds no dependency for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle = openSync(source, 'r');
    // ```
    let handle: File = File::open(source.as_path())
        .expect("this crate's root source is readable in the pushed tree");
    // What:     the wall clock's reading now, in the modification-time type the call takes.
    // Why:      a time after the last build's is what makes the compiler treat the source as changed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now = new Date();
    // ```
    let now: SystemTime = SystemTime::now();
    handle
        .set_modified(now)
        .expect("the source's modification time is settable in the pushed tree");
}

/// What:
///  Start this crate's own build of its test targets in the pushed tree,
///  with its output going to the round's own log,
///  and answer the child that runs it.
/// Why:
///  the child is started through the fixtures' own start,
///  which leads a process group of its own and asks the kernel to end it with the test thread,
///  so no path of this arm leaves a compiler running in the guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startTheBuild(manifest: string, log: string): Child {
///   const build = ['build', '--locked', '--offline', '--tests', '--features', 'test-only-switches'];
///   const command = newCommand('cargo', build);
///   command.cwd = manifest;
///   command.stdout = openTheLog(log);
///   command.stderr = openTheLog(log);
///   command.stdin = 'ignore';
///   return spawnOwned(command);
/// }
/// ```
fn start_the_build(
    manifest: &Path,
    log: &Path,
) -> Child {
    // What:     `Command::new("cargo")` is the compiler's driver, found on this guest's own `PATH`, which the build ran
    //           under.
    // Why:      the arm runs on a machine whose `PATH` holds the toolchain the rented driver prepared, so the build
    //           beside the probe is the same compiler the guest's own build used.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = newCommand('cargo');
    // ```
    let mut command: Command = Command::new("cargo");
    command
        // What: it builds the crate's test targets, with the feature the arm's own build carries.
        // Why:  the arm is a test of this library, so its own build is the one that loads the guest, and the feature
        //       keeps the units the same as the ones nextest built.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.args(['build', '--locked', '--offline', '--tests', '--features', 'test-only-switches']);
        // ```
        .args([
            "build",
            "--locked",
            "--offline",
            "--tests",
            "--features",
            "test-only-switches",
        ])
        // What: the pushed tree, which cargo reads its manifest and sources from.
        // Why:  the build must compile the tree the arm runs from, not a copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.cwd = manifest;
        // ```
        .current_dir(manifest)
        // What: the build's standard output into the round's log.
        // Why:  the measurement's own output must stay the measurement's lines.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.stdout = openTheLog(log);
        // ```
        .stdout(Stdio::from(open_the_log(log)))
        // What: the build's standard error into that same log, through a handle that appends.
        // Why:  a failing build's words must be readable where the run's scratch folder keeps them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.stderr = openTheLog(log);
        // ```
        .stderr(Stdio::from(open_the_log(log)))
        // What: no input, so a build that asked a question would end rather than wait for one.
        // Why:  nothing here answers a compiler's prompt, and a wait would spend the round's bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.stdin = 'ignore';
        // ```
        .stdin(Stdio::null());
    // What:     the job count the run named, where it named one.
    // Why:      a round that wants the step 22 driver's single job states it in the environment rather than in this
    //           arm's code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const jobs = process.env[BUILD_JOBS_VARIABLE];
    // ```
    if let Some(jobs) = std::env::var_os(BUILD_JOBS_VARIABLE) {
        command.env("CARGO_BUILD_JOBS", jobs);
    }
    // What:     the child, started in a group of its own and ended with this test thread however the test ends.
    // Why:      a compiler left running in a guest bills for it and loads the next round.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return spawnOwned(command);
    // ```
    return monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command)
        .expect("the build beside the probe starts");
}

/// What:
///  The guest's own processor count.
/// Why:
///  the record states the machine's size,
///  and this count is what `cargo` uses for its own default job count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processors(): number { return os.availableParallelism(); }
/// ```
fn processors() -> usize {
    // What:     the parallelism this guest's kernel answers, or the error the call can raise.
    // Why:      the record needs the count and nothing here fails when a sandbox answers none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = os.availableParallelism();
    // ```
    let Ok(count) = std::thread::available_parallelism() else {
        return 0;
    };
    // What:     the count itself, which the error-free branch holds.
    // Why:      a reader compares this with the provider's size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return count;
    // ```
    return count.get();
}

/// What:
///  The guest's load average over the last minute,
///  as the kernel reports it.
/// Why:
///  the record states the load the figures were taken under,
///  and the beside arm's own load is its subject.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadAverage(): number { return Number(readFileSync('/proc/loadavg', 'utf8').split(' ')[0]); }
/// ```
fn load_average() -> f64 {
    // What:     the kernel's own summary line, whose first field is the one minute average.
    // Why:      it is the reading the record's load sentence quotes, and nothing of this arm adds load to move it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const summary = readFileSync('/proc/loadavg', 'utf8');
    // ```
    let Ok(summary) = std::fs::read_to_string("/proc/loadavg") else {
        return 0.0;
    };
    // What:     the line's first field, which is the average over the last minute.
    // Why:      the other two fields cover five and fifteen minutes, which no round of this arm spans.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = summary.split(/\s+/)[0];
    // ```
    let Some(first) = summary.split_whitespace().next() else {
        return 0.0;
    };
    // What:     that field as a number, or zero where the kernel's line is not a number.
    // Why:      a line the reading cannot parse must not stop a measurement that already ran.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Number(first);
    // ```
    return first.parse::<f64>().unwrap_or_default();
}

/// What:
///  The guest's whole memory in mebibytes,
///  from the kernel's own table.
/// Why:
///  the record states the machine's size beside the figures,
///  so a reader knows what the build had to fit in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function memoryInMebibytes(): number {
///   const line = readFileSync('/proc/meminfo', 'utf8').split('\n')[0];
///   return Math.round(Number(line.split(/\s+/)[1]) / 1024);
/// }
/// ```
fn memory_in_mebibytes() -> u64 {
    // What:     the kernel's memory table, whose first line states the whole machine.
    // Why:      no other file states the size the provider sold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = readFileSync('/proc/meminfo', 'utf8');
    // ```
    let Ok(table) = std::fs::read_to_string("/proc/meminfo") else {
        return 0;
    };
    // What:     that first line, `MemTotal:` and its count in kibibytes.
    // Why:      a machine's size is that count, and the lines below it are what is free and cached.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = table.split('\n')[0];
    // ```
    let Some(line) = table.lines().next() else {
        return 0;
    };
    // What:     the count, which is the line's second field.
    // Why:      the first is the field's name, and the count is what the division needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kibibytes = line.split(/\s+/)[1];
    // ```
    let Some(kibibytes) = line.split_whitespace().nth(1) else {
        return 0;
    };
    // What:     the count divided by the kibibytes in a mebibyte.
    // Why:      a reader compares the figure with the provider's size, and that size is sold in mebibytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.round(Number(kibibytes) / 1024);
    // ```
    return kibibytes.parse::<u64>().unwrap_or_default() / 1_024;
}

/// What:
///  The one line that says which machine the figures came from.
/// Why:
///  a ratio with no machine beside it cannot be compared with another round's,
///  and the record's own sentence states the machine's size and the load.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printTheMachine(): void {
///   const vCpus = processors();
///   const mib = memoryInMebibytes();
///   console.log(`${THE_RATIO_LINE} machine=vCPUs=${vCpus} mem_total_mib=${mib}`);
/// }
/// ```
fn print_the_machine() {
    println!(
        "{THE_RATIO_LINE} machine=vCPUs={} mem_total_mib={} loadavg_1m={:.2}",
        processors(),
        memory_in_mebibytes(),
        load_average()
    );
}

/// What:
///  The measurement of the two arms,
///  interleaved round by round on one guest and one build folder.
/// Why:
///  an arm measured in one hour and the other in another compares the weather,
///  where an idle arm that follows its own beside arm compares the build that ran between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('companion guest cost', () => {
///   for (const round of rounds) {
///     touch();
///     const build = startBuild();
///     const beside = sampleUntil(build.ends);
///     await build;
///     const idle = sample(beside.length);
///     print(ratio);
///   }
///   print(range);
/// });
/// ```
#[test]
#[ignore = "a measurement, not a control: it builds this crate beside the probe"]
fn companion_guest_cost_measurement() {
    // What:     the folder this measurement writes its build's logs in.
    // Why:      the guest's pushed tree is replaced by the next call, so nothing kept lives inside it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = measurementRoot();
    // ```
    let root: PathBuf = measurement_root();
    // What:     the pushed tree this crate is compiled in, which is where the arm runs from.
    // Why:      the build beside the probe must be this crate's own build of this tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const manifest = process.env.CARGO_MANIFEST_DIR;
    // ```
    let manifest: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    // What:     this measurement's own runtime folder under the resolved root.
    // Why:      every sample's companion run keeps its scratch there and nowhere else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtime = runtimeFolder(root);
    // ```
    let runtime: RuntimeFolder = runtime_folder(root.as_path());
    print_the_machine();
    println!(
        "{THE_RATIO_LINE} rounds={ROUNDS} at_most_samples_per_arm={SAMPLES} spacing_ms={:.0} jobs={}",
        millis(SAMPLE_SPACING),
        std::env::var(BUILD_JOBS_VARIABLE)
            .unwrap_or_else(|_error| return String::from("cargo's own"))
    );
    // What:     the ratio every round reported, so the run's own range is the set of them.
    // Why:      a range over every sample of both arms would hide which round was slow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ratios: number[] = [];
    // ```
    let mut ratios: Vec<f64> = Vec::new();
    for round in 1..=ROUNDS {
        // What:     a new modification time on this crate's root source, so this round's build compiles.
        // Why:      the build folder outlives the call, and a build with nothing changed loads nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // giveTheSourceANewTime(manifest);
        // ```
        give_the_source_a_new_time(manifest.as_path());
        // What:     the round's own build log, named after the round so no round's log is written over another's.
        // Why:      a failing build's words must be kept where the run can report them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const log = join(root, `build-round-${round}.log`);
        // ```
        let log: PathBuf = root.join(format!("build-round-{round}.log"));
        // What:     the guest's load before the build, which the round's line quotes beside the load it left.
        // Why:      a load already high before the build is not the build's.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const loadBefore = loadAverage();
        // ```
        let load_before: f64 = load_average();
        // What:     the build child, which this round keeps and ends.
        // Why:      the load the beside arm is measured under is this child's own work.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const build = startTheBuild(manifest, log);
        // ```
        let mut build: Child = start_the_build(manifest.as_path(), log.as_path());
        // What:     the moment the build started, so the round can state how long it ran beside the samples.
        // Why:      a reader needs to know the window the beside samples were taken inside.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const began = performance.now();
        // ```
        let began: Instant = Instant::now();
        // What:     the beside arm: one sample per spacing, taken while the build compiles.
        // Why:      these are the readings the deadline's margin is judged by under the build's own load.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const beside: Duration[] = [];
        // ```
        let mut beside: Vec<Duration> = Vec::new();
        // What:     the build's own exit, where it ended while the beside arm was sampling.
        // Why:      the samples stop when the load stops, and the wait below is skipped where this holds an answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let endedWhileSampling: ExitStatus | undefined;
        // ```
        let mut ended_while_sampling: Option<std::process::ExitStatus> = None;
        while beside.len() < SAMPLES {
            std::thread::sleep(SAMPLE_SPACING);
            beside.push(time_the_companion(&runtime));
            // What:     `try_wait` answers the build's exit where it has ended, and nothing while it compiles.
            // Why:      the beside arm must cover the build's life rather than a fixed window that may outlast it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const status = tryWait(build);
            // ```
            match build.try_wait() {
                Ok(Some(status)) => {
                    ended_while_sampling = Some(status);
                    break;
                }
                Ok(None) => {}
                Err(error) => panic!("the build beside the probe could not be read: {error}"),
            }
            if began.elapsed() >= THE_BUILD_IS_GIVEN_UP_AT {
                break;
            }
        }
        // What:     the load the build left, read before the build is waited for.
        // Why:      it is the load the beside samples met, and it is gone once the child is reaped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const loadAfter = loadAverage();
        // ```
        let load_after: f64 = load_average();
        // What:     the build's exit: the one the sampling read, or the one a bounded wait reads.
        // Why:      a build still running past the arm's samples must be waited for within a bound rather than left.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const status = endedWhileSampling ?? await waitWithin(build, THE_BUILD_IS_GIVEN_UP_AT);
        // ```
        let status = match ended_while_sampling {
            Some(build_exit) => Some(build_exit),
            None => wait_within(build, THE_BUILD_IS_GIVEN_UP_AT).ok(),
        };
        // What:     how long the build ran, which is the window the beside samples were spread over.
        // Why:      a window of two seconds and a window of twenty minutes both report a ratio, and only one of them
        //           is a build's load.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const buildSeconds = (performance.now() - began) / 1000;
        // ```
        let build_seconds: f64 = began.elapsed().as_secs_f64();
        assert!(
            status
                .map(|build_ended| return build_ended.success())
                .unwrap_or(false),
            "the build beside the probe failed or outlived {THE_BUILD_IS_GIVEN_UP_AT:?}, so round {round} took no beside arm; its log is {}",
            log.display()
        );
        // What:     the idle arm: one sample per spacing with that build gone, as many as the beside arm took.
        // Why:      the ratio's denominator is this guest's own quiet reading of the same probe, taken in this round,
        //           so the numerator measures the build and not the machine.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const idle: Duration[] = [];
        // ```
        let mut idle: Vec<Duration> = Vec::new();
        for _sample in 0..beside.len() {
            std::thread::sleep(SAMPLE_SPACING);
            idle.push(time_the_companion(&runtime));
        }
        // What:     the round's ratio: the beside arm's middle over the idle arm's middle.
        // Why:      it is the readable statement of what the build added to one companion run in this guest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ratio = ratioOf(median(beside), median(idle));
        // ```
        let ratio: f64 = ratio_of(median(beside.as_slice()), median(idle.as_slice()));
        ratios.push(ratio);
        println!(
            "{THE_RATIO_LINE} round={round} beside_ms={:.3} range={:.3}..{:.3} idle_ms={:.3} range={:.3}..{:.3} ratio={ratio:.4} beside_samples={} idle_samples={} build_s={build_seconds:.1} load_before={load_before:.2} load_after={load_after:.2}",
            millis(median(beside.as_slice())),
            millis(range(beside.as_slice()).0),
            millis(range(beside.as_slice()).1),
            millis(median(idle.as_slice())),
            millis(range(idle.as_slice()).0),
            millis(range(idle.as_slice()).1),
            beside.len(),
            idle.len()
        );
    }
    // What:     the shortest and the longest ratio any round of this run reported.
    // Why:      the record quotes the ratio with its range, and a range is what the rounds measured apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(`${THE_RATIO_LINE} ratio-range=${Math.min(...ratios)}..${Math.max(...ratios)}`);
    // ```
    let shortest: f64 = ratios.iter().copied().fold(f64::INFINITY, f64::min);
    let longest: f64 = ratios.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    println!("{THE_RATIO_LINE} ratio-range={shortest:.4}..{longest:.4} over={ROUNDS} rounds");
}

/// What:
///  The spread of the probe on unchanged input,
///  taken before any ratio is reported.
/// Why:
///  two arms whose ranges overlap are not a finding
///  (`AGENTS.md`,
///  rule `QNB`),
///  so a round must know this guest's own run-to-run spread before it reads a difference as the build's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('companion guest spread', () => {
///   for (let i = 0; i < SPREAD_SAMPLES; i += 1) { sleep(SPACING); samples.push(sample()); }
///   print(median(samples), range(samples));
/// });
/// ```
#[test]
#[ignore = "a measurement, not a control: it times the probe alone for the spread"]
fn companion_guest_cost_measurement_spread() {
    let root: PathBuf = measurement_root();
    let runtime: RuntimeFolder = runtime_folder(root.as_path());
    print_the_machine();
    // What:     the probe's samples on a guest where nothing else of this round runs.
    // Why:      the spread is measured on unchanged input before any ratio, and this is that input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const samples: Duration[] = [];
    // ```
    let mut samples: Vec<Duration> = Vec::new();
    for _sample in 0..SPREAD_SAMPLES {
        std::thread::sleep(SAMPLE_SPACING);
        samples.push(time_the_companion(&runtime));
    }
    // What:     one line holding the count, the middle, the two ends and the load the reading was taken under.
    // Why:      a reader of the record compares this spread with the ratio's range, and the load says what else ran.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(`${THE_RATIO_LINE} spread n=${samples.length} median_ms=${median(samples)} range=${range(samples)}`);
    // ```
    println!(
        "{THE_RATIO_LINE} spread n={} median_ms={:.3} range={:.3}..{:.3} loadavg_1m={:.2}",
        samples.len(),
        millis(median(samples.as_slice())),
        millis(range(samples.as_slice()).0),
        millis(range(samples.as_slice()).1),
        load_average()
    );
}

/// What:
///  The idle arm's own reading:
///  the shipped probe,
///  timed once on this machine with nothing built beside it,
///  must pass and must take a measurable time.
/// Why:
///  a ratio needs a denominator measured in the same round by the same probe,
///  so this control holds that the probe the arm's idle window calls exists and answers a pass,
///  which is what keeps a guest ratio from being reported over a missing denominator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the idle arm times the shipped probe', () => {
///   const taken = timeTheCompanion(runtimeFolder(scratch()));
///   expect(taken > 0).toBe(true);
/// });
/// ```
#[test]
fn the_idle_arm_times_the_shipped_probe_and_it_answers_a_pass() {
    // What:     a fixture root of this control's own, made under the test support's folder.
    // Why:      the denominator's reading must not read the measurement's own root, which a run names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = fixtureWithPrefix('account-companion', 'guest-idle-arm');
    // ```
    let root: PathBuf = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture_with_prefix(
        "account-companion",
        "guest-idle-arm",
    );
    // What:     the runtime folder that fixture holds this reading's scratch in.
    // Why:      the probe takes the folder as an input, as the add does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtime = runtimeFolder(root);
    // ```
    let runtime: RuntimeFolder = runtime_folder(root.as_path());
    // What:     the probe's own reading, taken with the same call the arm's idle window makes.
    // Why:      this is the denominator a ratio is built from, and a zero here would mean the ratio had none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const taken = timeTheCompanion(runtime);
    // ```
    let taken: Duration = time_the_companion(&runtime);
    println!("{THE_RATIO_LINE} idle-denominator_ms={:.3}", millis(taken));
    // What:     the reading must be a positive span of time.
    // Why:      a denominator of zero would make every ratio infinite or zero, which is no measurement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(taken).toBeGreaterThan(0);
    // ```
    assert!(
        !taken.is_zero(),
        "the probe took no time at all, so a guest ratio built on it would have no denominator"
    );
}
