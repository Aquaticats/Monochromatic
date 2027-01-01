//! What:
//!  The package-manager repair of a new worktree through the built executable:
//! after `git worktree add` the commit service starts pnpm and Cargo in the new worktree (fixture tools,
//! then the real ones),
//! never for `--no-checkout` or the opt-out,
//! and a tool that fails or is missing leaves the add successful,
//! with the add naming what it handed over and a missing tool's line naming the command to run.
//! Why:
//!  The owner's rule is that a new worktree works under every configuration of every package manager the repository uses.
//!  pnpm's links and Cargo's build state are wrong at a new location,
//! so the controls check the effect a person sees:
//! a `node_modules` entry that resolves,
//! a build that names the worktree's own paths,
//! and the source left as it was.
//!  Where no commit service answers,
//! the add runs the tools itself;
//! the lib controls of `repairs_the_service_runs_for_a_new_worktree` cover that arm,
//! because the fixture of these controls starts a service for every worktree it holds.
//!  Controls that need a real tool say so and stop with a loud line when it is missing,
//! as the btrfs controls do.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // run(wrappedGit, ['worktree', 'add', ...]); expect(existsSync('../topic/node_modules/leaf/package.json')).toBe(true);
//! ```

/// Import the shared fixtures and bounded process helpers.
use super::commit::remove_settled;
use super::support::{
    bounded,
    link_real_git,
    wrapped,
};
use super::worktree_snapshot::{
    commit_all,
    subvolume_repository,
};
use crate::support_btrfs_controls::on_btrfs_or_acknowledged;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use crate::support_fixture_directories::{
    fixture,
    record_chromapm_leaves_out,
    remove,
};
use crate::support_fixture_service::Fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_alive::while_test_lives;
use crate::support_observation::{
    Observed,
    observe,
    observe_without_waiting_for_the_after_commit_work,
};
use crate::support_observation_waiting_for_the_after_commit_work::SERVICE_WORK_PATIENCE;
use crate::support_observation_waiting_for_the_after_commit_work::settle_service_work;
use crate::support_package_filling::{
    a_filling_that_did_not_run_to_its_end,
    end_the_fills_clean,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_wrapped,
    stderr_of,
};
/// The crate's command wait that keeps a ceiling.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::ffi::{
    OsStr,
    OsString,
};
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};
use std::time::Duration;

/// The environment variable that acknowledges a real tool is absent on this machine,
/// so its controls may be skipped.
const ABSENT_ACKNOWLEDGED: &str = "CLI_GIT_REAL_TOOLS_ABSENT_ACKNOWLEDGED";

/// What:
///  The bound one command this file runs through the wrapper is given,
///  read as a span from the text its own line states.
/// Why:
///  `bounded` and `wrapped` give every command they build the crate's own `timeout`,
///  `TIME_BOUND_SECONDS`,
///  which is the supervisor's shared ten-minute backstop,
///  so a wait on such a command names that same bound instead of a number of its own;
///  the supervisor also ends a command whose process tree shows no progress for five seconds,
///  so a hung wrapper answers in seconds and this backstop is never reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aWrappedCommandBound(): number { return Number(TIME_BOUND_SECONDS) * 1000; }   // throws when it is no number
/// ```
fn a_wrapped_command_bound() -> Duration {
    // What: the bound as a count of seconds, parsed from the text the command line takes.
    // Why:  a text and a span are not one type, and this is the one place the conversion happens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seconds = Number(TIME_BOUND_SECONDS);
    // ```
    let seconds: u64 = super::support_program_names_and_time_bound::TIME_BOUND_SECONDS
        .parse()
        .expect("the wrapped command's bound is a count of seconds");
    // What: the span those seconds name.
    // Why:  the waits below take a span.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return seconds * 1000;
    // ```
    return Duration::from_secs(seconds);
}

/// How long one tool this file runs is given:
/// the crate's ceiling for one quick command.
/// Why this value:
///  `PLUMBING_STEP_CEILING` is the crate's own ceiling for one quick command of a worktree repair
///  (`git_policy_cli::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits`),
///  measured at twelve times the slowest read step of the service's 1,651 landings (9,663 ms),
///  and `pnpm --version`,
/// `rustc --print sysroot`,
/// `tar` and `cp` are each one such command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_TOOL_QUERY_CEILING: Duration = PLUMBING_STEP_CEILING;
/// ```
const A_TOOL_QUERY_CEILING: Duration =
    git_policy_cli::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::PLUMBING_STEP_CEILING;

/// Whether a real tool is available;
/// where it is not,
/// the run must have said so,
/// and one loud line names the control.
fn available_or_acknowledged(
    found: Option<&Path>,
    tool: &str,
    control: &str,
) -> bool {
    if found.is_some() {
        return true;
    }
    let acknowledged: bool = std::env::var_os(ABSENT_ACKNOWLEDGED).is_some_and(|value| {
        return !value.is_empty();
    });
    assert!(
        acknowledged,
        "the control {control} needs a real {tool}, which is not on PATH; install it, or set {ABSENT_ACKNOWLEDGED}=1"
    );
    eprintln!(
        "REAL {} CONTROL NOT RUN: {control} (no {tool} on PATH)",
        tool.to_uppercase()
    );
    return false;
}

/// Both a receipt and a completed repair name the destination.
const REPORT_WORDS: &str = "package-manager state of";

/// Only a completed repair can make this claim.
const REPAIRED_WORDS: &str = "work at its new location";

/// Words of the line that reports a repair that could not finish.
const PENDING_WORDS: &str = "still needs one step";

/// Where the fixture's tools are linked or written:
/// the first directory of the wrapped PATH.
fn bin(fixture: &Fixture) -> PathBuf {
    return fixture.root.join("bin");
}

/// A fixture `pnpm` that appends `arguments | directory` to a record and exits with `status`.
fn fake_pnpm(
    fixture: &Fixture,
    status: i32,
) -> PathBuf {
    let record: PathBuf = fixture.root.join("pnpm-record");
    executable(
        bin(fixture).join("pnpm").as_path(),
        format!(
            "#!/bin/sh\necho \"$* | $(pwd -P)\" >> '{}'\nexit {status}\n",
            record.display()
        )
        .as_bytes(),
    );
    return record;
}

/// A repository whose tracked files hold a lockfile and whose ignored directory holds a `node_modules` to copy.
fn repository_with_node_modules(fixture: &Fixture) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    std::fs::write(repo.join(".gitignore"), b"node_modules/\n").expect("gitignore");
    std::fs::write(repo.join("pnpm-lock.yaml"), b"lockfileVersion: '9.0'\n").expect("lockfile");
    git(
        fixture,
        repo.as_path(),
        &["add", "--", ".gitignore", "pnpm-lock.yaml"],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=lockfile"],
    );
    std::fs::create_dir_all(repo.join("node_modules/dep")).expect("node_modules");
    std::fs::write(
        repo.join("node_modules/dep/index.js"),
        b"module.exports = 1;\n",
    )
    .expect("dependency");
    return repo;
}

/// What:
///  A repository whose ignored `.cache/chromapm-launchers` holds two records naming this checkout's lock:
///  one for a launcher name the repository's lock declares,
///  and one for a name it declares nowhere,
///  which is what the 0.6.0 rename left in this repository's own checkout.
/// Why:
///  The copy takes the ignored `.cache` of the source,
///  and `chromapm install` rewrites a record only for a bin the worktree's own lock declares,
///  so the second record is the one no install of this release can ever answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repo = repository(fixture, 'repo'); writeFile('.gitignore', '.cache/\n'); writeFile('chromapm.lock.json', declaring('own')); writeRecords('.cache/chromapm-launchers', ['own', 'legacy']);
/// ```
fn repository_with_launcher_records(fixture: &Fixture) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    std::fs::write(repo.join(".gitignore"), b".cache/\n").expect("gitignore");
    std::fs::write(
        repo.join("chromapm.lock.json"),
        b"{\"schemaVersion\":1,\"tools\":{\"cargo:own\":{\"bins\":[\"own\"]}}}\n",
    )
    .expect("lock");
    git(
        fixture,
        repo.as_path(),
        &["add", "--", ".gitignore", "chromapm.lock.json"],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=lock"],
    );
    let launchers: PathBuf = repo.join(".cache/chromapm-launchers");
    std::fs::create_dir_all(launchers.as_path()).expect("launchers");
    for name in ["own", "legacy"] {
        std::fs::write(launchers.join(name), b"#!/bin/sh\nexit 0\n").expect("launcher");
        let record: String = format!(
            "{{\"toolId\":\"cargo:{name}\",\"lockFile\":\"{}\",\"real\":\"/tools/{name}\",\"scope\":\"repo\"}}\n",
            repo.join("chromapm.lock.json").display()
        );
        std::fs::write(launchers.join(format!("{name}.launch")), record).expect("record");
    }
    return repo;
}

/// A fixture `chromapm` that rewrites the record of the one launcher name the fixture's lock declares,
/// which is all a real install does,
/// and prints the summary of what it installed.
fn fake_chromapm(fixture: &Fixture) {
    let answer: PathBuf = fixture.root.join("chromapm-leaves-out-answer");
    let script: String = format!(
        "#!/bin/sh\n\
         if [ \"$1\" = \"leaves-out\" ]; then exec cat '{}'; fi\n\
         printf '{{\"toolId\":\"cargo:own\",\"lockFile\":\"%s/chromapm.lock.json\",\"real\":\"/tools/own\",\"scope\":\"repo\"}}' \"$MONOCHROMATIC_WORKTREE_ROOT\" > \"$MONOCHROMATIC_WORKTREE_ROOT/.cache/chromapm-launchers/own.launch\"\n\
         echo 'chromapm install: 1 installed, 0 unchanged, 0 failed'\n\
         exit 0\n",
        answer.display()
    );
    executable(bin(fixture).join("chromapm").as_path(), script.as_bytes());
}

/// What:
///  A launcher record the new worktree's lock declares nowhere is a copy of an earlier release's layout:
///  the service removes it and the record,
///  instead of reporting a package state that was never relinked.
/// Why:
///  Every install of this release answers only for the names the worktree's own lock declares,
///  so such a record stayed stale on every try:
///  the relink was retried,
///  given up on,
///  and left a notice telling the person to run an install that answers the same way.
///  The record the lock declares is the one the install rewrote,
///  which this control reads to show the copy was not simply the only record there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const created = add(fixture, repo, [], 'one', '../one'); assertInvalid: !existsSync(one + '/.cache/chromapm-launchers/legacy.launch');
/// ```
#[test]
fn a_launcher_record_the_lock_declares_nowhere_is_removed_and_never_fails_the_relink() {
    let fixture: Fixture = fixture("repair-toolchain-copy");
    let repo: PathBuf = repository_with_launcher_records(&fixture);
    fake_chromapm(&fixture);
    let created: Observed = add(&fixture, repo.as_path(), &[], "one", "../one");
    assert_eq!(created.code, Some(0), "{}", stderr_of(&created));
    settle_service_work(repo.as_path());
    let launchers: PathBuf = fixture.root.join("one/.cache/chromapm-launchers");
    assert!(
        !launchers.join("legacy.launch").exists(),
        "the record no install rewrites is left in the new worktree"
    );
    assert!(
        !launchers.join("legacy").exists(),
        "the launcher beside that record is left in the new worktree"
    );
    let rewritten: String = std::fs::read_to_string(launchers.join("own.launch"))
        .expect("the record the install rewrote");
    assert!(
        rewritten.contains(fixture.root.join("one").to_str().expect("utf8")),
        "the install did not rewrite its own record: {rewritten}"
    );
    assert!(
        repo.join(".cache/chromapm-launchers/legacy.launch")
            .exists(),
        "the source keeps its own records"
    );
    remove(&fixture);
}

/// The lines of a record file,
/// empty when nothing was recorded.
/// The commit service runs the tools of a new worktree,
/// so a record read here is read after every observed wrapped command waited for the service's after-commit work to settle
/// (`supervised_wait`),
/// or after the bounded wait a control of one attempt takes (`wait_for_pnpm_runs`):
/// an add returns after the record and the wake,
/// and the line the tool wrote is there once that wait ends.
fn recorded(record: &Path) -> Vec<String> {
    return std::fs::read_to_string(record)
        .map(|text: String| {
            return text.lines().map(str::to_owned).collect();
        })
        .unwrap_or_default();
}

/// How long a control waits for the commit service's first attempt at a repair to have run the tool.
/// Why:
///  The add hands the work over and returns,
/// the wake reaches the lane at once,
/// and pnpm's own record is what the control reads;
/// a record nothing writes is the defect the wait names,
/// so the wait is bounded.
const PNPM_ATTEMPT_PATIENCE: Duration = Duration::from_secs(30);

/// What:
///  Wait until the tool's record holds `count` lines.
/// Why:
///  A repair whose tool failed is answered with a retry,
/// and the service tries it again only when the record's claim lease ends (`CLAIM_LEASE`,
///  120 seconds),
/// for up to `MAX_TRIES` tries.
/// A control about the hand-over reads the first attempt,
/// so it waits for that attempt's record and not for the repair to settle.
///
/// # Panics
///
/// When the tool ran fewer times than `count` within `PNPM_ATTEMPT_PATIENCE`.
fn wait_for_pnpm_runs(
    record: &Path,
    count: usize,
) {
    let began: std::time::Instant = std::time::Instant::now();
    while recorded(record).len() < count {
        assert!(
            began.elapsed() < PNPM_ATTEMPT_PATIENCE,
            "the commit service ran pnpm {} times within {PNPM_ATTEMPT_PATIENCE:?} and not {count}: {:?}",
            recorded(record).len(),
            recorded(record)
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Every state a work record is filed in.
/// Why the states `service_handoff` and `promote` move records between are listed too:
///  a control that reads a queue at one moment names every state,
///  or a record it means could sit in a state the listing never asked about.
/// Why this order:
///  it is the order a claim moves a record through:
///  `take_entry` writes `pending` into `recovering` and then into `claimed`,
///  and a settlement writes `claimed` into `done` or `failed`;
///  a record the service moves forward while the reader walks them is counted once
///  under the first of these folders the reader met it in (`queued_records_holding`).
const WORK_STATES: &[&str] = &[
    git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PENDING,
    git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::RECOVERING,
    git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::CLAIMED,
    git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::HELD,
    git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_holding_the_verdicts_and_the_promotion::BLOCKED,
    git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::DONE,
    git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::FAILED,
];

/// Every state a take leads a record of this queue through,
/// its settlement's two included.
/// Why:
///  A control that reads an add's record names the state folder the reading met it in,
///  and a state outside these is a record no take of this queue made:
///  `held` and `blocked` are states a promotion puts a record in,
///  and an add's record is never promoted before the commit service drains it.
/// Why `failed` is listed:
///  a settlement of the claim names it as well as `done`.
const STATES_A_TAKE_LEADS_THE_ITEM_THROUGH: &[&str] = &[
    git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PENDING,
    git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::RECOVERING,
    git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::CLAIMED,
    git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::DONE,
    git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::FAILED,
];

/// What:
///  A step a control runs before a record's line is read,
///  given the path the queue listed the record at.
/// Why:
///  A reader of the queue takes a record's line after it has listed the record,
///  so a record can move between the two,
///  and this is the only point between them where a control can move one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BeforeARecordIsRead = (path: string) => void
/// ```
type BeforeARecordIsRead = fn(&Path);

thread_local! {
    /// The step the running control installed,
    /// and nothing in an ordinary run.
    static BEFORE_A_RECORD_IS_READ: std::cell::Cell<Option<BeforeARecordIsRead>> = const { std::cell::Cell::new(None) };
}

/// What:
///  Install the step a reader of the queue runs before it reads each record's line,
///  or take the step away with `None`.
/// Why:
///  A control that means to take a record away between the moment the queue listed it
///  and the moment the queue reads it takes it here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// beforeEachRecordIsRead(step);
/// ```
fn run_before_each_record_is_read(step: Option<BeforeARecordIsRead>) {
    BEFORE_A_RECORD_IS_READ.with(|installed| {
        installed.set(step);
    });
}

/// What:
///  What one reading of a repository's work directory found:
///  the records whose line holds the text the reading was asked for,
///  each with the state that listed it and the line itself,
///  and the records whose line was gone when the reading opened them,
///  each with the state that listed it.
/// Why:
///  A red of a control that reads the queue names the state each record it counted sat in
///  and names every record that moved away under it,
///  so a person reading the log knows what the queue held and what left it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type QueueLook = { counted: {state, path, line}[]; moved: {state, path}[] };
/// ```
struct QueueLook {
    /// The records whose line holds the wanted text.
    counted: Vec<(String, PathBuf, String)>,
    /// The records a folder listed and a read then found gone.
    moved: Vec<(String, PathBuf)>,
}

/// What:
///  The name of the queue entry a path names:
///  the path's last part,
///  and the empty name for a path that has none.
/// Why:
///   The file name is what says which record an entry is:
///   a state folder holds records and nothing else,
///   and the name carries the record's id in front of the claim's generation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// entryNameAt('/w/claimed/relink-abc~t~s') // 'relink-abc~t~s'
/// ```
fn entry_name_at(path: &Path) -> String {
    // What: `file_name` answers the last part of the path as an `OsStr`, the type a name has before it is known to
    // be text; `let ... else` returns at once for a path whose last part names no file (`..`, `/`).
    // Why: the record's id is read out of this name, and a path with no name has no record to count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileName = path.basename(p);
    // ```
    let Some(file_name) = path.file_name() else {
        // What: `String::new()` is an empty owned `String` (not `&str`, which owns nothing).
        // Why: the caller compares names, and an empty name matches no record's name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return '';
        // ```
        return String::new();
    };
    // What: `to_string_lossy()` reads the name's bytes as text, borrowing them where they are UTF-8 and replacing the
    // bytes that are not with a replacement character; `into_owned()` copies that text into a `String` this function
    // can hand back (its siblings `to_str()` fails on such bytes and `to_string()` cannot be spelled on an `OsStr`).
    // Why: the crate's `id_of_entry` reads a name as a `&str`, so the name has to be text here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return fileName.toString();
    // ```
    return file_name.to_string_lossy().into_owned();
}

/// What:
///  The id of the record the queue files at `path`:
///  the part of the entry's file name before the first `~` (`id_of_entry`).
/// Why:
///   The id is the one part of a record's name a move does not change,
///   so it is what says two names of the queue are one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordIdAt('claimed/relink-abc~t~s') // 'relink-abc'
/// ```
fn record_id_at(path: &Path) -> String {
    // What: `String::from` copies the borrowed id text into an owned `String`, because the name it was read out of is
    // a temporary this function made. The sibling `&str` would borrow that temporary and could not be returned.
    // Why: the caller compares ids of entries it keeps past the loop's body.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return idOfEntry(entryNameAt(path));
    // ```
    return String::from(
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::id_of_entry(
            entry_name_at(path).as_str(),
        ),
    );
}

/// What:
///  `counted` as one entry for each record the queue holds,
///  each the first entry the reading met of that record.
/// Why:
///   A record's name is not its identity:
///   `take_entry` renames `pending/<id>` to `recovering/<id>~<generation>~<reading>`
///   and then to the `claimed` folder's `<id>~<generation>~<reading>`,
///   and a settlement renames that back to `<state>/<id>`.
///   A reading that walks the folders one at a time meets one record under two or three names,
///   and a reading that counted each name would answer one record of one worktree as two or three.
///   The id is the part of a file name before the first `~` (`id_of_entry`),
///   and it is the one part a record keeps through every move:
///   the generation and the reading a claim's name carries change with every renewal and every holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function oneEntryForEachRecord(counted) {
///   const records = [];
///   for (const entry of counted) {
///     const id = idOfEntry(entryNameAt(entry[1]));
///     const known = records.some(([, path]) => idOfEntry(entryNameAt(path)) === id);
///     if (!known) records.push(entry);
///   }
///   return records;
/// }
/// ```
fn one_entry_for_each_record(
    counted: Vec<(String, PathBuf, String)>
) -> Vec<(String, PathBuf, String)> {
    // What: an empty `Vec` of the entries, one per record, in the order the reading met them (its siblings a `HashMap`,
    // which would lose that order, and `&[...]`, which cannot grow).
    // Why: the first entry met carries the state the reading listed the record in, and a reader of a red reads that.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const records = [];
    // ```
    let mut records: Vec<(String, PathBuf, String)> = Vec::new();
    for entry in counted {
        // What: the id the entry's file name carries, the part before the first `~`.
        // Why: two names of one record differ after that part and nowhere before it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const id = recordIdAt(entry[1]);
        // ```
        let id: String = record_id_at(entry.1.as_path());
        // What: `any` answers whether a closure holds for one entry of the `Vec`; the closure takes one entry apart into
        // its state, path and line (the `_`-named two are the parts it does not read).
        // Why: an entry already counted for this id is this record under another name the queue gave it, and it is not
        // counted again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const known = records.some(([, path]) => recordIdAt(path) === id);
        // ```
        let known: bool = records
            .iter()
            .any(|(_state, path, _line)| return record_id_at(path.as_path()) == id);
        if !known {
            // What: `push` adds the entry at the end of the `Vec`.
            // Why: the record was met for the first time here, so this is the entry that stands for it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // records.push(entry);
            // ```
            records.push(entry);
        }
    }
    // What: the entries of the records, the first met of each. A trailing expression with no `;`, so it is the return.
    // Why: the caller reads which records the queue held and the state each was first met in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return records;
    // ```
    return records;
}

/// What:
///  Every record of a repository's work directory whose line holds `wanted`.
/// Why:
///   A control that reads what an add handed over reads the queue itself,
///   and a queue read by one state's folder would miss a record the service has already claimed.
///   The service takes a record with two renames (`take_entry`),
///   from `pending` through `recovering` into `claimed`,
///   and it can make them between the moment a reader lists a record and the moment the reader opens
///   that record.
///   A reader that listed every folder before opening any record opened a path the claim had already renamed away,
///   and it counted none of a record that was there:
///   `a_record_a_claim_takes_while_the_queue_is_read_is_still_counted` stages that take,
///   and the whole run of 2026-12-06 failed this way.
///   Reading a folder's records at the moment that folder is listed puts a record taken
///   while the reading runs into a folder the reading has not opened yet,
///   which is why the folders are read in the order a record moves through them.
///   A record taken forward while the reading runs therefore appears again,
///  under the name that take gave it,
///   in a folder the reading has not listed yet;
///   the reading counts one entry for each id (`one_entry_for_each_record`),
///   so the record is counted once,
///  in the first folder the reading met it in.
/// Gotcha:
///  A record that moves back into a folder the reading has already opened is not counted.
///  The moves back are a record a claim could not publish,
///  a claim recovered once `CLAIM_LEASE` ran out,
///  and the promotion of a held record,
///  and no record of the queue this reader reads meets one.
///  A record the reading lists and then finds gone is named in `moved`,
///  and its next name is counted where the reading meets it.
fn queued_records_holding(
    work: &Path,
    wanted: &str,
) -> QueueLook {
    let mut counted: Vec<(String, PathBuf, String)> = Vec::new();
    let mut moved: Vec<(String, PathBuf)> = Vec::new();
    for &state in WORK_STATES {
        let Ok(listing) = std::fs::read_dir(work.join(state)) else {
            continue;
        };
        for entry in listing.flatten() {
            let path: PathBuf = entry.path();
            let installed = BEFORE_A_RECORD_IS_READ.with(std::cell::Cell::get);
            if let Some(step) = installed {
                step(path.as_path());
            }
            match std::fs::read_to_string(path.as_path()) {
                Ok(line) if line.contains(wanted) => {
                    counted.push((String::from(state), path, line));
                }
                Ok(_line) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    moved.push((String::from(state), path));
                }
                Err(error) => {
                    panic!("the record {} cannot be read: {error}", path.display());
                }
            }
        }
    }
    return QueueLook {
        // What: the entries counted above, one for each record the reading met, in the order the reading met them.
        // Why: the service moves a record between folders while the reading runs, so the names it was met under are
        // not records of their own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // counted: oneEntryForEachRecord(counted),
        // ```
        counted: one_entry_for_each_record(counted),
        moved,
    };
}

/// What:
///  The add has written the record of the work it hands over before it returns,
///  and the record is the one for this worktree.
/// Why:
///   A control that read the service's work right after an add found none of it,
///  and the question was whether the add answers before its record exists:
///  that would be a window every command after the add shares,
///  because a command asking then whether the work is done would be told yes with nothing written down.
///  The record,
///  the wake and the return are one path in that order
///  (`the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink::hand_over_with` writes the record and then wakes the service).
///  This control reads the queue at the moment the add returns,
///  waiting for nothing,
///  and it is what makes a wait on that queue
///  (`settle_service_work`) a reading of work that exists.
///  A record's modification time is no measure of when it was written:
///  a claim stamps it again,
///  so what this control reads is the record's presence and not its time.
///  The record can also be claimed between the moment the reading lists it
///  and the moment the reading opens it,
///  so the reading reads a folder's records at the moment it lists that folder (`queued_records_holding`),
///  and the commit service can move the record on into the next folders while the reading walks them,
///  so the reading counts one record once and names the state folder it met it in (`one_entry_for_each_record`).
/// What it proves:
///  a command cannot be told that work the add handed over is done while no record of it exists,
///  and the record it reads is one record in one of the states a take leads it through.
#[test]
fn the_add_writes_the_record_it_hands_over_before_it_returns() {
    let fixture: Fixture = fixture("repair-record-at-return");
    let repo: PathBuf = repository_with_node_modules(&fixture);
    let record: PathBuf = fake_pnpm(&fixture, 0);
    let work: PathBuf = repo
        .join(".git")
        .join(git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::WORK_DIRECTORY);
    add_without_waiting_for_the_after_commit_work(&fixture, repo.as_path(), &[], "one", "../one");
    let one: PathBuf = fixture.root.join("one");
    // No wait of any kind stands between the add's answer and this reading.
    let look: QueueLook = queued_records_holding(work.as_path(), one.to_str().expect("utf8"));
    assert_eq!(
        look.counted.len(),
        1,
        "the add answered with no record of the relink it handed over for {} in {}: counted {:?} moved {:?}",
        one.display(),
        work.display(),
        look.counted,
        look.moved
    );
    // What: the state folder the reading met the record in, at the moment it listed that folder.
    // Why: the count above is a count of records, and this says which folder the one record sat in:
    // a state a take never leads the record through would be a record this queue did not make.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = look.counted[0][0];
    // assert(STATES_A_TAKE_LEADS_THE_ITEM_THROUGH.includes(state));
    // ```
    let state: &str = look.counted[0].0.as_str();
    assert!(
        STATES_A_TAKE_LEADS_THE_ITEM_THROUGH.contains(&state),
        "the record of the relink handed over for {} was in {state:?}, and a take leads a record of this queue through {STATES_A_TAKE_LEADS_THE_ITEM_THROUGH:?}",
        one.display()
    );
    // The work is the service's from here, so the fixture goes only once the tool has run.
    wait_for_pnpm_runs(record.as_path(), 1);
    remove(&fixture);
}

/// What:
///  A record a claim takes while a reader of the queue reads it is still counted.
/// Why:
///   `the_add_writes_the_record_it_hands_over_before_it_returns` failed once in a whole run of this target
///   on 2026-12-06,
///   and the queue that failure printed held the record in `pending`:
///   the reader had listed the record and had then opened a path the claim had already renamed away.
///   This control stages that take with the claim step the service itself makes (`claim_next`),
///   and reads the queue with the same reader the add-record control reads with.
///   The record is the producer's own (`item_of`),
///   and no service runs here,
///   because a service takes a real add's record before any take can be staged on it,
///   so a control that waited for that moment would be red only now and then.
/// What it proves:
///  the reader counts a record that moves while it reads,
///  so a red of the add-record control is the add's own answer and never the reader's timing.
#[test]
fn a_record_a_claim_takes_while_the_queue_is_read_is_still_counted() {
    let fixture: Fixture = fixture("repair-record-taken-while-read");
    let common: PathBuf = fixture.root.join("repo/.git");
    std::fs::create_dir_all(common.as_path()).expect("the repository's Git directory");
    let one: PathBuf = fixture.root.join("one");
    let work: PathBuf = common.join(git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::WORK_DIRECTORY);
    let entry: git_policy_cli::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::RelinkEntry =
        git_policy_cli::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::RelinkEntry {
            root: one.clone(),
            search_path:
                git_policy_cli::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::SearchPathOfTheAdd::Unset,
            tools: vec![monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_relink_here::RelinkTool::Pnpm],
            proof: git_policy_cli::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::RelinkProof::LinkedWorktree,
        };
    let item: git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem =
        git_policy_cli::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_work_item::item_of(
            common.as_path(),
            one.as_path(),
            &entry,
            &Err(String::from(
                "the caller named no directory the command starts in",
            )),
        )
        .expect("the record an add of this worktree writes");
    assert_eq!(
        git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue(work.as_path(), &item),
        Ok(git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::Enqueued::Added)
    );
    run_before_each_record_is_read(Some(claim_the_record_the_queue_listed));
    let look: QueueLook = queued_records_holding(work.as_path(), one.to_str().expect("utf8"));
    run_before_each_record_is_read(None);
    assert_eq!(
        look.counted.len(),
        1,
        "the reader lost the record a claim took for {} in {}: counted {:?} moved {:?}",
        one.display(),
        work.display(),
        look.counted,
        look.moved
    );
    remove(&fixture);
}

/// What:
///  Two names of one record are counted once,
///  and two names whose ids differ are two records.
/// Why:
///   The reading of the queue walks the state folders one at a time,
///   and the commit service moves a record between them while the reading runs:
///   `take_entry` renames it into `recovering` and then into `claimed`,
///   and a settlement renames it into `done` or `failed`.
///   So one record can be met under a claim's name and under the id its settlement gave it,
///   and a reading that counted names would answer one record as two.
///   This control holds the rule that decides it,
///   without a queue,
///  a service or a clock:
///   what it feeds `one_entry_for_each_record` is the names a reading holds.
/// What it proves:
///  a record the service moves while the reading runs is counted once,
///  so the add-record control's count is a count of records and never of names.
#[test]
fn two_names_of_one_record_are_counted_once() {
    // What: a reading of the clock a claim's file name carries, as `take_entry` writes one.
    // Why: the claim names below are made by the crate's own `claim_file_name`, so the separator and the reading are
    // the producer's own and not a spelling this control made up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stamp = ClaimTime.read();
    // ```
    let stamp: git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime =
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime::read();
    // What: the id of a relink record of this queue: a kind and a hexadecimal object name.
    // Why: the three cases below are relations between ids, and this is the one the first case is about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const id = 'relink-60e346e9436ce51757fc493aefb6538edd7976a1';
    // ```
    let id: &str = "relink-60e346e9436ce51757fc493aefb6538edd7976a1";
    // What: the name the claim of that id carries in `recovering` and in `claimed`.
    // Why: it is the first case's other name of the same record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const claim = claimFileName(id, 'a generation', stamp);
    // ```
    let claim: String =
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::claim_file_name(
            id,
            "a generation of a claim",
            &stamp,
        );
    // What: one record met in `claimed` under the claim's name and then in `done` under its id.
    // Why: the first case: the two names are one record, so the reading counts one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const oneRecord = [countedEntryIn('claimed', claim), countedEntryIn('done', id)];
    // ```
    let one_record: Vec<(String, PathBuf, String)> = vec![
        counted_entry_in("claimed", claim.as_str()),
        counted_entry_in("done", id),
    ];
    // What: how many records the reading answers for those two names.
    // Why: one record, because the two names carry the same id.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recordsOfOne = oneEntryForEachRecord(oneRecord);
    // ```
    let records_of_one: Vec<(String, PathBuf, String)> = one_entry_for_each_record(one_record);
    assert_eq!(
        records_of_one.len(),
        1,
        "a claim's name and the id its settlement gave the record are one record: {records_of_one:?}"
    );
    // What: the id of another relink record of this queue.
    // Why: the second case is about two ids that differ, and this is the second one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const otherId = 'relink-13425d4fb3c34cf2b0bc97f78c7138462230aef9';
    // ```
    let other_id: &str = "relink-13425d4fb3c34cf2b0bc97f78c7138462230aef9";
    // What: two records, each in `pending` under its own id.
    // Why: the second case: no name of one is a name of the other, so the reading counts two.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const twoRecords = [countedEntryIn('pending', id), countedEntryIn('pending', otherId)];
    // ```
    let two_records: Vec<(String, PathBuf, String)> = vec![
        counted_entry_in("pending", id),
        counted_entry_in("pending", other_id),
    ];
    // What: the name of a record whose id begins with the first id's text and is not it, made up: no record of this
    // queue has a 41st hexadecimal character, and only the shape of the name is this case's subject.
    // Why: the third case is about a comparison that looked at a prefix instead of the whole id.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const aPrefixedId = 'relink-60e346e9436ce51757fc493aefb6538edd7976a1b';
    // ```
    let a_prefixed_id: &str = "relink-60e346e9436ce51757fc493aefb6538edd7976a1b";
    // What: the name that id's claim carries.
    // Why: it is the third case's other name, and its part before the first `~` is that longer id.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefixedClaim = claimFileName(aPrefixedId, 'a generation', stamp);
    // ```
    let prefixed_claim: String =
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::claim_file_name(
            a_prefixed_id,
            "a generation of a claim",
            &stamp,
        );
    // What: two records whose names begin alike: one under `id` and one under the longer id's claim name.
    // Why: the third case: their ids differ although one id's text is the start of the other's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefixRecords = [countedEntryIn('pending', id), countedEntryIn('claimed', prefixedClaim)];
    // ```
    let prefix_records: Vec<(String, PathBuf, String)> = vec![
        counted_entry_in("pending", id),
        counted_entry_in("claimed", prefixed_claim.as_str()),
    ];
    assert_eq!(
        one_entry_for_each_record(two_records).len(),
        2,
        "two ids that differ are two records"
    );
    assert_eq!(
        one_entry_for_each_record(prefix_records).len(),
        2,
        "a name whose part before the first `~` is a longer id is a second record"
    );
}

/// What:
///  One entry of the shape `queued_records_holding` counts,
///  filed in the state folder `state` under the file name `name`.
/// Why:
///  The control that holds the count of records feeds the deciding function names and nothing else,
///  and this is the smallest entry that carries a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// countedEntryIn('claimed', 'relink-abc~t~s') // ['claimed', Path('claimed/relink-abc~t~s'), 'the record named relink-abc~t~s']
/// ```
fn counted_entry_in(
    state: &str,
    name: &str,
) -> (String, PathBuf, String) {
    // What: the entry: the state folder's name, the path the reading listed the record at, and the record's line. The
    // three are owned values (`String`, `PathBuf`, `String`) because the reading hands them on after this function ends.
    // Why: the deciding function reads the file name out of the path and nothing else, so the line only has to say
    // which name it stands for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [state, join(state, name), `the record named ${name}`];
    // ```
    return (
        String::from(state),
        PathBuf::from(state).join(name),
        format!("the record named {name}"),
    );
}

/// What:
///  Take the queue's oldest pending record:
///  that take is the move the commit service makes between the moment a reader lists a record
///  and the moment the reader opens it.
/// Why:
///  The control above installs this step for one reading and takes it away after,
///  so the one record it queued is the record this takes;
///  the reading opens no record still in `pending` to be taken twice.
fn claim_the_record_the_queue_listed(record: &Path) {
    let Some(state_folder) = record.parent() else {
        return;
    };
    let Some(work) = state_folder.parent() else {
        return;
    };
    let taken: Result<Option<git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::Claimed>, String> =
        git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::claim_next(
            work,
            &git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime::read(),
        );
    if let Err(reason) = taken {
        panic!("the claim of the record {record:?} failed: {reason}");
    }
}

/// Add a worktree from the repository and require success.
fn add(
    fixture: &Fixture,
    repo: &Path,
    options: &[&str],
    branch: &str,
    destination: &str,
) -> Observed {
    let mut arguments: Vec<&str> = vec!["worktree", "add"];
    arguments.extend_from_slice(options);
    arguments.extend_from_slice(&["-b", branch, destination]);
    let created: Observed = run_wrapped(fixture, repo, arguments.as_slice());
    assert_eq!(created.code, Some(0), "{}", stderr_of(&created));
    return created;
}

/// What:
///  Add a worktree and require success,
/// without waiting for the after-commit work the add hands over.
/// Why:
///  `add` waits for that work to settle,
/// which is the reading of every control whose point is the state the service left.
/// A repair whose tool failed is not that state:
/// a retryable failure keeps the record's claim,
/// so the service tries it again only when that claim's lease ends (120 seconds),
/// up to `MAX_TRIES` tries,
/// and a control about the add's own hand-over would read the retries instead.
fn add_without_waiting_for_the_after_commit_work(
    fixture: &Fixture,
    repo: &Path,
    options: &[&str],
    branch: &str,
    destination: &str,
) -> Observed {
    let mut arguments: Vec<&str> = vec!["worktree", "add"];
    arguments.extend_from_slice(options);
    arguments.extend_from_slice(&["-b", branch, destination]);
    let created: Observed = observe_without_waiting_for_the_after_commit_work(
        wrapped(fixture)
            .current_dir(repo)
            .args(arguments.as_slice()),
        b"",
    );
    assert_eq!(created.code, Some(0), "{}", stderr_of(&created));
    return created;
}

/// pnpm is started in the new worktree,
/// and only there,
/// with the offline and frozen-lockfile switches;
/// the source is not a directory it runs in.
/// The commit service starts it once the add has returned,
/// so the record below is read after this harness waited for that work to settle.
#[test]
fn pnpm_runs_in_the_new_worktree_only() {
    let fixture: Fixture = fixture("repair-pnpm-runs");
    let repo: PathBuf = repository_with_node_modules(&fixture);
    let record: PathBuf = fake_pnpm(&fixture, 0);
    let created: Observed = add(&fixture, repo.as_path(), &[], "one", "../one");
    let lines: Vec<String> = recorded(record.as_path());
    assert_eq!(lines.len(), 1, "{lines:?} {}", stderr_of(&created));
    let one: PathBuf = fixture.root.join("one");
    assert!(
        lines[0].ends_with(format!("| {}", one.display()).as_str()),
        "{lines:?}"
    );
    assert!(
        lines[0].contains("--offline") && lines[0].contains("--frozen-lockfile"),
        "{lines:?}"
    );
    assert!(
        stderr_of(&created).contains(REPORT_WORDS),
        "{}",
        stderr_of(&created)
    );
    remove(&fixture);
}

/// What:
///  A linked worktree whose merge brings a new `pnpm-lock.yaml` has its packages relinked by the commit service.
/// Why:
///  Issue 7043:
///  a worktree made before the daily update merged `main` and kept its old `node_modules`,
///  so checks there ran against packages older than the lock.
///  The merge hands a relink record to the commit service the way an add does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const one = add(...); clearPnpmRecord(); commitIn(one, 'topic.txt'); commitLockChange(repo); merge(one, 'main'); expect(pnpmRuns()).toHaveLength(1)
/// ```
#[test]
fn a_merge_that_changes_the_lock_relinks_the_worktree_packages() {
    let fixture: Fixture = fixture("merge-relink-lock");
    let repo: PathBuf = repository_with_node_modules(&fixture);
    let record: PathBuf = fake_pnpm(&fixture, 0);
    add(&fixture, repo.as_path(), &[], "topic", "../one");
    std::fs::write(record.as_path(), b"").expect("the add's relink record is cleared");
    let one: PathBuf = fixture.root.join("one");
    std::fs::write(one.join("topic.txt"), b"topic\n").expect("the worktree's own file");
    git(&fixture, one.as_path(), &["add", "--", "topic.txt"]);
    git(
        &fixture,
        one.as_path(),
        &["commit", "--quiet", "--message=topic"],
    );
    std::fs::write(
        repo.join("pnpm-lock.yaml"),
        b"lockfileVersion: '9.0'\n# a lock change merged into the worktree\n",
    )
    .expect("the changed lockfile");
    git(&fixture, repo.as_path(), &["add", "--", "pnpm-lock.yaml"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=lock"],
    );
    let merged: Observed = run_wrapped(&fixture, one.as_path(), &["merge", "--no-edit", "main"]);
    assert_eq!(merged.code, Some(0), "{}", stderr_of(&merged));
    wait_for_pnpm_runs(record.as_path(), 1);
    let lines: Vec<String> = recorded(record.as_path());
    assert_eq!(
        lines.len(),
        1,
        "the merge relinks the worktree's packages once: {lines:?}\n{}",
        stderr_of(&merged)
    );
    assert!(
        lines[0].ends_with(format!("| {}", one.display()).as_str()),
        "the relink ran in the merged worktree: {lines:?}"
    );
    assert!(
        lines[0].contains("--offline") && lines[0].contains("--frozen-lockfile"),
        "the relink is the frozen offline install: {lines:?}"
    );
    assert!(
        stderr_of(&merged).contains("pnpm-lock.yaml"),
        "the merge says why it relinked: {}",
        stderr_of(&merged)
    );
    remove_settled(&fixture);
}

/// What:
///  A repository with a linked worktree whose branch holds its own commit and whose main holds a changed lockfile.
/// Why:
///  The two merge controls below need the exact merge that moves `pnpm-lock.yaml` in a linked worktree,
///  without running a wrapper command that would start a commit service first.
///  The worktree's own `node_modules` is made here because native Git copies no ignored files.
///
fn a_repository_whose_linked_worktree_merges_a_lock_change(
    fixture: &Fixture
) -> (PathBuf, PathBuf, PathBuf) {
    let repo: PathBuf = repository_with_node_modules(fixture);
    let record: PathBuf = fake_pnpm(fixture, 0);
    git(
        fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../one"],
    );
    let one: PathBuf = fixture.root.join("one");
    std::fs::create_dir_all(one.join("node_modules/dep")).expect("node_modules");
    std::fs::write(
        one.join("node_modules/dep/index.js"),
        b"module.exports = 1;\n",
    )
    .expect("dependency");
    std::fs::write(one.join("topic.txt"), b"topic\n").expect("the worktree's file");
    git(fixture, one.as_path(), &["add", "--", "topic.txt"]);
    git(
        fixture,
        one.as_path(),
        &["commit", "--quiet", "--message=topic"],
    );
    std::fs::write(
        repo.join("pnpm-lock.yaml"),
        b"lockfileVersion: '9.0'\n# a lock change merged into the worktree\n",
    )
    .expect("the changed lockfile");
    git(fixture, repo.as_path(), &["add", "--", "pnpm-lock.yaml"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=lock"],
    );
    return (repo, one, record);
}

/// What:
///  A merge whose service read the wake and stayed busy past the greeting wait leaves the record queued for the service
///  and still prints the command to have the packages at once.
/// Why:
///  Issue 7050 kept the manual command off the merge's line while the service held the record;
///  issue 7315 showed the service can be minutes behind housekeeping,
///  so the line says both that the packages follow and how to have them at once.
///  While the record stays queued for the service,
///  the merge says the service will bring the packages up to the lock,
///  where the record shows that it has,
///  and names `pnpm --dir <worktree> install` for the person who wants them now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const busy = serviceThatReadsTheWakeAndNeverClaims(); const merged = merge(one, 'main');
/// expect(merged.stderr).toContain('pnpm --dir'); expect(pendingRelink()).toHaveLength(1);
/// ```
#[test]
fn a_merge_whose_service_is_busy_past_the_greeting_wait_prints_the_manual_install_command_too() {
    let fixture: Fixture = fixture("merge-relink-service-busy");
    let (repo, one, record) = a_repository_whose_linked_worktree_merges_a_lock_change(&fixture);
    let runtime: PathBuf = crate::support_fixture_service_start::short_runtime_directory(&fixture);
    let stand_in: StandIn = stand_in_at(
        runtime.as_path(),
        repo.as_path(),
        StandInBehavior::LeavesTheRecordQueued,
    );
    let mut command: Command = wrapped(&fixture);
    command
        .env("XDG_RUNTIME_DIR", runtime.as_path())
        .current_dir(one.as_path())
        .args(["merge", "--no-edit", "main"]);
    let merged: Observed = observe_without_waiting_for_the_after_commit_work(&mut command, b"");
    stand_in.finish();
    let printed: String = stderr_of(&merged);
    assert_eq!(merged.code, Some(0), "{printed}");
    let work: PathBuf =
        git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(
            repo.join(".git").as_path(),
        );
    let pending: PathBuf =
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::state_directory(
            work.as_path(),
            git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PENDING,
        );
    let queued: Vec<String> = std::fs::read_dir(pending.as_path())
        .map(|listing| {
            return listing
                .flatten()
                .map(|entry| return entry.file_name().to_string_lossy().into_owned())
                .filter(|name| return name.starts_with("relink-"))
                .collect();
        })
        .unwrap_or_default();
    assert_eq!(
        queued.len(),
        1,
        "the busy service's relink record stays queued for the service: {queued:?}\n{printed}"
    );
    assert!(
        printed.contains("pnpm --dir") && printed.contains("install --offline --frozen-lockfile"),
        "the merge names the command to have the packages at once while the service will bring them: {printed}"
    );
    assert!(
        printed.contains("pnpm-lock.yaml") && printed.contains(queued[0].as_str()),
        "the merge names the lock it moved and the queued record: {printed}"
    );
    let queue: String = format!("{}/{{pending,claimed,done,failed}}", work.display());
    assert!(
        printed.contains("up to the lock") && printed.contains(queue.as_str()),
        "the merge says the service will bring the packages up to the lock and where the record shows it has: {printed}"
    );
    assert!(
        recorded(record.as_path()).is_empty(),
        "the merge itself starts no pnpm: {:?}",
        recorded(record.as_path())
    );
    remove(&fixture);
}

/// What:
///  A merge with no service route still prints the manual pnpm command and leaves no record for a later service.
/// Why:
///  The manual command is the truthful answer only where no service can take the record;
///  a later service must not find a queued record and start a second install beside the person's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const merged = merge(one, 'main') /* no HOME, no runtime directory */;
/// expect(merged.stderr).toContain('pnpm --dir'); expect(pendingRelink()).toHaveLength(0);
/// ```
#[test]
fn a_merge_with_no_service_prints_the_manual_install_command() {
    let fixture: Fixture = fixture("merge-relink-no-service");
    let (repo, one, _record) = a_repository_whose_linked_worktree_merges_a_lock_change(&fixture);
    let mut command: Command = wrapped(&fixture);
    command
        .env_remove("XDG_RUNTIME_DIR")
        .env_remove("HOME")
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .current_dir(one.as_path())
        .args(["merge", "--no-edit", "main"]);
    let merged: Observed = observe_without_waiting_for_the_after_commit_work(&mut command, b"");
    let printed: String = stderr_of(&merged);
    assert_eq!(merged.code, Some(0), "{printed}");
    assert!(
        printed.contains("pnpm --dir"),
        "a merge no service can relink names the manual command: {printed}"
    );
    let work: PathBuf =
        git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(
            repo.join(".git").as_path(),
        );
    let pending: PathBuf =
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::state_directory(
            work.as_path(),
            git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PENDING,
        );
    let queued: Vec<String> = std::fs::read_dir(pending.as_path())
        .map(|listing| {
            return listing
                .flatten()
                .map(|entry| return entry.file_name().to_string_lossy().into_owned())
                .filter(|name| return name.starts_with("relink-"))
                .collect();
        })
        .unwrap_or_default();
    assert!(
        queued.is_empty(),
        "no relink record waits for a later service beside the person's manual install: {queued:?}\n{printed}"
    );
    remove(&fixture);
}

/// What:
///  A main checkout whose branch `lock-change` changes `pnpm-lock.yaml` while `main` holds its own commit.
/// Why:
///  The merge controls below need one main checkout merge that moves the lock without a wrapper command
///  starting a commit service first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mainCheckout = repositoryWithNodeModules(fixture); const record = fakePnpm(fixture, 0);
/// commitLockOnBranch(mainCheckout, 'lock-change'); commitMain(mainCheckout, 'main.txt'); return [mainCheckout, record];
/// ```
fn a_main_checkout_whose_branch_merges_a_lock_change(fixture: &Fixture) -> (PathBuf, PathBuf) {
    let repo: PathBuf = repository_with_node_modules(fixture);
    let record: PathBuf = fake_pnpm(fixture, 0);
    git(
        fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "lock-change"],
    );
    std::fs::write(
        repo.join("pnpm-lock.yaml"),
        b"lockfileVersion: '9.0'\n# a lock change merged into the main checkout\n",
    )
    .expect("the changed lockfile");
    git(fixture, repo.as_path(), &["add", "--", "pnpm-lock.yaml"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=lock"],
    );
    git(fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(repo.join("main.txt"), b"main\n").expect("main's own file");
    git(fixture, repo.as_path(), &["add", "--", "main.txt"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=main"],
    );
    return (repo, record);
}

/// What:
///  The names of the relink records still waiting in `repo`'s pending queue.
/// Why:
///  A merge that must queue nothing is proved by the queue holding no relink record,
///  and a merge whose service took the record leaves none waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pendingRelinkNames = (repo) => readDirNames(pendingDir(repo)).filter((name) => name.startsWith('relink-'));
/// ```
fn pending_relink_names(repo: &Path) -> Vec<String> {
    let work: PathBuf =
        git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(
            repo.join(".git").as_path(),
        );
    let pending: PathBuf =
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::state_directory(
            work.as_path(),
            git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PENDING,
        );
    return std::fs::read_dir(pending.as_path())
        .map(|listing| {
            return listing
                .flatten()
                .map(|entry| return entry.file_name().to_string_lossy().into_owned())
                .filter(|name| return name.starts_with("relink-"))
                .collect();
        })
        .unwrap_or_default();
}

/// What:
///  A merge that changes `pnpm-lock.yaml` in the main checkout hands its relink to the commit service,
///  and the service brings its packages up to the lock.
/// Why:
///  Issue 7376:
///  a main checkout left stale links after a lock change in a merge,
///  and the same merge in a linked worktree already handed the relink to the service.
///  The main checkout has a `.git` folder rather than a pointer,
///  so its record carries the proof that fits it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [repo, record] = mainCheckoutMergingLockChange(fixture); const merged = merge(repo, 'lock-change');
/// expect(merged.code).toBe(0); await waitForPnpmRuns(record, 1); expect(recorded(record)).toHaveLength(1);
/// ```
#[test]
fn a_merge_that_changes_the_lock_in_the_main_checkout_relinks_its_packages() {
    let fixture: Fixture = fixture("merge-relink-main-checkout");
    let (repo, record): (PathBuf, PathBuf) =
        a_main_checkout_whose_branch_merges_a_lock_change(&fixture);
    let merged: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["merge", "--no-edit", "lock-change"],
    );
    assert_eq!(merged.code, Some(0), "{}", stderr_of(&merged));
    wait_for_pnpm_runs(record.as_path(), 1);
    let lines: Vec<String> = recorded(record.as_path());
    assert_eq!(
        lines.len(),
        1,
        "the merge relinks the main checkout's packages once: {lines:?}\n{}",
        stderr_of(&merged)
    );
    assert!(
        lines[0].ends_with(format!("| {}", repo.display()).as_str()),
        "the relink ran in the merged main checkout: {lines:?}"
    );
    assert!(
        lines[0].contains("--offline") && lines[0].contains("--frozen-lockfile"),
        "the relink is the frozen offline install: {lines:?}"
    );
    let printed: String = stderr_of(&merged);
    assert!(
        printed.contains("pnpm-lock.yaml") && printed.contains("up to the lock"),
        "the merge says the service brings the main checkout's packages up to the lock: {printed}"
    );
    remove_settled(&fixture);
}

/// What:
///  A merge in the main checkout that moved no lock queues no relink record and prints no packages line.
/// Why:
///  A merge of unrelated work must not start an install in the main checkout
///  or hand the service a record of nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const merged = mergeNoLockChange(repo); expect(merged.stderr).not.toContain('pnpm-lock.yaml'); expect(pendingRelinkNames(repo)).toEqual([]); expect(recorded(record)).toEqual([]);
/// ```
#[test]
fn a_merge_in_the_main_checkout_that_moved_no_lock_queues_nothing() {
    let fixture: Fixture = fixture("merge-relink-main-no-lock");
    let repo: PathBuf = repository_with_node_modules(&fixture);
    let record: PathBuf = fake_pnpm(&fixture, 0);
    git(
        &fixture,
        repo.as_path(),
        &["switch", "--quiet", "--create", "topic"],
    );
    std::fs::write(repo.join("topic.txt"), b"topic\n").expect("the topic's file");
    git(&fixture, repo.as_path(), &["add", "--", "topic.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=topic"],
    );
    git(&fixture, repo.as_path(), &["switch", "--quiet", "main"]);
    std::fs::write(repo.join("main.txt"), b"main\n").expect("main's own file");
    git(&fixture, repo.as_path(), &["add", "--", "main.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=main"],
    );
    let merged: Observed = run_wrapped(&fixture, repo.as_path(), &["merge", "--no-edit", "topic"]);
    assert_eq!(merged.code, Some(0), "{}", stderr_of(&merged));
    let printed: String = stderr_of(&merged);
    assert!(
        !printed.contains("pnpm-lock.yaml")
            && !printed.contains("up to the lock")
            && !printed.contains("no commit service can take the relink"),
        "a merge that moved no lock says nothing of packages: {printed}"
    );
    let queued: Vec<String> = pending_relink_names(repo.as_path());
    assert!(
        queued.is_empty(),
        "a merge that moved no lock queued a relink record: {queued:?}"
    );
    assert!(
        recorded(record.as_path()).is_empty(),
        "a merge that moved no lock started a relink tool: {:?}",
        recorded(record.as_path())
    );
    remove_settled(&fixture);
}

/// What:
///  A main-checkout merge with no service route prints today's stale-packages line and names the manual command.
/// Why:
///  The record is withdrawn when no service can take it,
///  and the person is told plainly that the installed packages are stale and which command updates them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [repo, record] = mainCheckoutMergingLockChange(fixture); const merged = mergeWithoutService(repo, 'lock-change');
/// expect(merged.stderr).toContain('no commit service can take the relink'); expect(merged.stderr).toContain('pnpm --dir'); expect(pendingRelinkNames(repo)).toEqual([]); expect(recorded(record)).toEqual([]);
/// ```
#[test]
fn a_merge_in_the_main_checkout_with_no_service_prints_the_manual_command() {
    let fixture: Fixture = fixture("merge-relink-main-no-service");
    let (repo, record): (PathBuf, PathBuf) =
        a_main_checkout_whose_branch_merges_a_lock_change(&fixture);
    let mut command: Command = wrapped(&fixture);
    command
        .env_remove("XDG_RUNTIME_DIR")
        .env_remove("HOME")
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .current_dir(repo.as_path())
        .args(["merge", "--no-edit", "lock-change"]);
    let merged: Observed = observe_without_waiting_for_the_after_commit_work(&mut command, b"");
    let printed: String = stderr_of(&merged);
    assert_eq!(merged.code, Some(0), "{printed}");
    assert!(
        printed.contains("pnpm-lock.yaml")
            && printed.contains("no commit service can take the relink")
            && printed.contains("pnpm --dir")
            && printed.contains("install --offline --frozen-lockfile"),
        "the merge names why no service took the record and the manual command: {printed}"
    );
    let queued: Vec<String> = pending_relink_names(repo.as_path());
    assert!(
        queued.is_empty(),
        "no relink record waits for a later service beside the manual command: {queued:?}\n{printed}"
    );
    assert!(
        recorded(record.as_path()).is_empty(),
        "the merge itself starts no relink tool: {:?}",
        recorded(record.as_path())
    );
    remove(&fixture);
}

/// The same add through the snapshot rung,
/// which carries the ignored state itself,
/// still starts pnpm in the new worktree.
#[test]
fn pnpm_runs_after_the_snapshot_rung() {
    let fixture: Fixture = fixture("repair-pnpm-snapshot");
    if !on_btrfs_or_acknowledged(&fixture, "pnpm_runs_after_the_snapshot_rung") {
        remove(&fixture);
        return;
    }
    let repo: PathBuf = subvolume_repository(&fixture);
    std::fs::write(repo.join(".gitignore"), b"ignored/\nnode_modules/\n").expect("gitignore");
    std::fs::write(repo.join("pnpm-lock.yaml"), b"lockfileVersion: '9.0'\n").expect("lockfile");
    commit_all(&fixture, repo.as_path(), "lockfile");
    std::fs::create_dir_all(repo.join("node_modules/dep")).expect("node_modules");
    std::fs::write(
        repo.join("node_modules/dep/index.js"),
        b"module.exports = 1;\n",
    )
    .expect("dependency");
    let record: PathBuf = fake_pnpm(&fixture, 0);
    add(&fixture, repo.as_path(), &[], "one", "../one");
    let lines: Vec<String> = recorded(record.as_path());
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].ends_with(format!("| {}", fixture.root.join("one").display()).as_str()),
        "{lines:?}"
    );
    assert!(
        fixture.root.join("one/node_modules/dep/index.js").exists(),
        "the snapshot carried the dependency"
    );
    remove(&fixture);
}

/// `--no-checkout` and the copy opt-out start nothing and print nothing about a repair.
#[test]
fn no_checkout_and_the_opt_out_start_nothing() {
    let fixture: Fixture = fixture("repair-pnpm-skipped");
    let repo: PathBuf = repository_with_node_modules(&fixture);
    let record: PathBuf = fake_pnpm(&fixture, 0);
    let bare: Observed = add(
        &fixture,
        repo.as_path(),
        &["--no-checkout"],
        "one",
        "../one",
    );
    let opted_out: Observed = add(
        &fixture,
        repo.as_path(),
        &["--no-worktree-copy"],
        "two",
        "../two",
    );
    assert!(
        recorded(record.as_path()).is_empty(),
        "a tool was started: {:?}",
        recorded(record.as_path())
    );
    for printed in [stderr_of(&bare), stderr_of(&opted_out)] {
        assert!(
            !printed.contains(REPORT_WORDS) && !printed.contains(PENDING_WORDS),
            "{printed}"
        );
    }
    remove(&fixture);
}

/// The words the ask for the worktree's tracked manifests carries.
/// Why a copy and not a reference to the ask:
///  the record is text a stand-in wrote,
///  and this control reads it as text.
const THE_MANIFEST_ASK: &str = "ls-files -z --full-name -- *Cargo.toml";

/// The words the ask for the repository's common Git directory carries.
/// Why a copy and not a reference to the ask,
///  as `THE_MANIFEST_ASK` says:
///  the control reads a record,
///  not the request's own arguments.
const THE_COMMON_DIRECTORY_ASK: &str = "rev-parse --path-format=absolute --git-common-dir";

/// What:
///  A `git` that records every start and then runs the real Git,
///  as a stand-in for the real Git program the wrapper takes off the search path.
/// Why:
///  The Git processes the wrapper starts are the cost this control measures,
///  and a program between the wrapper and the real Git is what counts them:
///  the wrapper passes over the `git` that leads back to itself and takes this one.
///  The stand-in is written by this control and is no program's own output;
///  what it does is `exec` the real Git with the same arguments,
///  so the add it serves is the real add.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = join(fixture.root, 'git-starts');
/// writeExecutable(join(fixture.root, 'standin/git'), `#!/bin/sh\nprintf '%s\\n' "$*" >> '${record}'\nexec /usr/bin/git "$@"\n`);
/// return record;
/// ```
fn record_every_git_start(fixture: &Fixture) -> PathBuf {
    let record: PathBuf = fixture.root.join("git-starts");
    let folder: PathBuf = fixture.root.join("standin");
    std::fs::create_dir_all(folder.as_path()).expect("the stand-in's folder");
    executable(
        folder.join("git").as_path(),
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexec /usr/bin/git \"$@\"\n",
            record.display()
        )
        .as_bytes(),
    );
    return record;
}

/// What:
///  The search path an add runs on with the stand-in between the wrapper and the real Git.
/// Why:
///  The wrapper takes the first `git` of this path that does not lead back to itself,
///  so the stand-in is the second entry.
///  The path names those two folders and nothing else,
///  because a conventional install location that PATH exposes
///  is promoted to the front of the wrapper's candidates (`asking_the_commit_service_to_save_a_commit/choosing_which_git_each_start_runs/real_git.rs`,
///  `candidate_sequence`):
///  a path holding `/usr/bin` would hand the wrapper the machine's own Git first and this control would read no start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = `${join(fixture.root, 'bin')}:${join(fixture.root, 'standin')}`;
/// ```
fn path_with_the_stand_in(fixture: &Fixture) -> OsString {
    let mut path: OsString = fixture.root.join("bin").into_os_string();
    path.push(":");
    path.push(fixture.root.join("standin"));
    return path;
}

/// What:
///  One `git worktree add` through the wrapper,
///  on the search path whose real Git records its starts.
/// Why:
///  `add` runs the fixture's own search path,
///  so a control that counts the starts states the path itself,
///  and a failed add is read here rather than in every control that adds with a counted Git.
///  The run turns the wrapper's in-process answers off (`CLI_GIT_IN_PROCESS_READS`),
///  so an ask that the readers could answer today is still a start this record shows:
///  what the control counts is the process each ask costs,
///  and not which reader answers it on the day it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const args = ['worktree', 'add', ...options, '-b', branch, destination];
/// const observed = observe(bounded(fixture, join(fixture.root, 'bin/git'), pathWithTheStandIn(fixture)).env('CLI_GIT_IN_PROCESS_READS', 'off').currentDir(repo).args(args), b'');
/// expect(observed.code).toBe(0);
/// ```
fn add_with_a_counted_git(
    fixture: &Fixture,
    repo: &Path,
    options: &[&str],
    branch: &str,
    destination: &str,
) -> Observed {
    let mut arguments: Vec<&str> = vec!["worktree", "add"];
    arguments.extend_from_slice(options);
    arguments.extend_from_slice(&["-b", branch, destination]);
    let path: OsString = path_with_the_stand_in(fixture);
    let mut command: Command = bounded(
        fixture,
        fixture.root.join("bin/git").as_path(),
        path.as_os_str(),
    );
    command
        .env("CLI_GIT_IN_PROCESS_READS", "off")
        .current_dir(repo)
        .args(arguments.as_slice());
    let created: Observed = observe(&mut command, b"");
    assert_eq!(created.code, Some(0), "{}", stderr_of(&created));
    return created;
}

/// What:
///  The recorded Git starts that ask for one of the package repair's two facts.
/// Why:
///  A fact a repair never reads costs a process,
///  so a control reads the record for the two asks and for nothing else;
///  a record that is not there yet holds no start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asked = readFileSync(record, 'utf8').split('\n').filter((line) => line.includes(MANIFEST_ASK) || line.includes(COMMON_ASK));
/// ```
fn the_repair_facts_asked(record: &Path) -> Vec<String> {
    return std::fs::read_to_string(record)
        .map(|text: String| {
            return text
                .lines()
                .filter(|line: &&str| {
                    return line.contains(THE_MANIFEST_ASK)
                        || line.contains(THE_COMMON_DIRECTORY_ASK);
                })
                .map(str::to_owned)
                .collect();
        })
        .unwrap_or_default();
}

/// What:
///  A `--no-checkout` add asks Git for neither of the package repair's facts.
/// Why:
///  The repair of a `--no-checkout` add returns before it reads either fact,
///  so a caller that asks Git for either before it calls starts a process nothing reads an answer from;
///  the arm that is checked out is the proof that this reading sees an ask at all,
///  and the common directory's own ask is held by two controls:
///  `an_add_that_needs_no_repair_fact_asks_no_common_directory`
///  and `a_repair_that_reads_the_common_directory_asks_it_once`,
///  because only a reader of the repair asks it now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// add({}); expect(asked(record)).toContain(MANIFEST_ASK);
/// writeFileSync(record, '');
/// add({ '--no-checkout': true }); expect(asked(record)).toEqual([]);
/// ```
#[test]
fn a_no_checkout_add_asks_git_for_no_repair_fact() {
    let fixture: Fixture = fixture("repair-facts-not-asked");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    let record: PathBuf = record_every_git_start(&fixture);
    // What: the arm that is checked out, whose repair reads the worktree's manifests.
    // Why:  it shows this reading sees an ask, so the arm below that finds none has a probe behind it.
    add_with_a_counted_git(&fixture, repo.as_path(), &[], "one", "../one");
    let asked_by_the_repair: Vec<String> = the_repair_facts_asked(record.as_path());
    let the_manifests_were_asked: bool = asked_by_the_repair
        .iter()
        .any(|line: &String| return line.contains(THE_MANIFEST_ASK));
    assert!(
        the_manifests_were_asked,
        "an add that is checked out asks Git for the worktree's manifests, so this reading can see an ask: {asked_by_the_repair:?}"
    );
    std::fs::write(record.as_path(), b"").expect("the record of the checked-out add is cleared");
    add_with_a_counted_git(
        &fixture,
        repo.as_path(),
        &["--no-checkout"],
        "two",
        "../two",
    );
    let asked_by_the_bare_add: Vec<String> = the_repair_facts_asked(record.as_path());
    assert!(
        asked_by_the_bare_add.is_empty(),
        "a --no-checkout add's repair returns before it reads a fact, and this add asked Git for {asked_by_the_bare_add:?}"
    );
    remove(&fixture);
}

/// What:
///  Every Git start the stand-in recorded,
///  in the order the add ran them.
/// Why:
///  A control's failure prints the whole record,
///  so a reader learns what the add started,
///  and not only what the control looked for,
///  and the count a report gives is the length of this list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const everyStart = (record: string): string[] => readFileSync(record, 'utf8').split('\n').filter(Boolean);
/// ```
fn every_git_start(record: &Path) -> Vec<String> {
    return std::fs::read_to_string(record)
        .map(|text: String| {
            return text.lines().map(str::to_owned).collect::<Vec<String>>();
        })
        .unwrap_or_default();
}

/// What:
///  An ordinary add in a repository with no `Cargo.toml` and no relink need asks Git for no common directory.
/// Why:
///  The package repair reads that fact in two places only:
///  the Cargo lane,
///  once the worktree has a manifest and `cargo` is on the search path,
///  and the relink hand-over,
///  once a tool is needed.
///  Until this round every checked-out add asked for it before the repair started,
///  one Git process in series that nothing read
///  (`5e5ac9f2ce` and `72a175c61b`,
///  and the release read's Case 2:
///  `doc/second-pass-read-of-0.6.1-alpha.63-of-2026-12-06-commits-pushes-merges-and-the-rest.md`).
///  The failure prints every start,
///  so the red of this control is also the record of what the add ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// add(repo); expect(everyStart(record).filter((line) => line.includes(COMMON_ASK))).toEqual([]);
/// ```
#[test]
fn an_add_that_needs_no_repair_fact_asks_no_common_directory() {
    let fixture: Fixture = fixture("repair-common-directory-not-asked");
    let repo: PathBuf = repository(&fixture, OsStr::new("repo"));
    let record: PathBuf = record_every_git_start(&fixture);
    add_with_a_counted_git(&fixture, repo.as_path(), &[], "one", "../one");
    let asked: Vec<String> = every_git_start(record.as_path())
        .into_iter()
        .filter(|line: &String| return line.contains(THE_COMMON_DIRECTORY_ASK))
        .collect();
    assert!(
        asked.is_empty(),
        "a repository with no Cargo.toml and no relink need reads no common directory, and this add asked Git for it:\n{}\n\nthe whole record of this add's Git starts:\n{}",
        asked.join("\n"),
        every_git_start(record.as_path()).join("\n")
    );
    remove(&fixture);
}

/// What:
///  A repository that needs both readers of the common directory:
///  a tracked `Cargo.toml`,
///  so the Cargo lane is past its manifest check,
///  and a tracked `pnpm-lock.yaml` with a `node_modules`,
///  so the relink hand-over is reached too.
/// Why:
///  The control below counts the asks the two lanes make of one value,
///  and one lane alone cannot show that the second reads the first's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repo = repositoryWithNodeModules(fixture); writeFileSync(`${repo}/Cargo.toml`, MANIFEST); git(repo, ['add', '--', 'Cargo.toml']); git(repo, ['commit', '--quiet', '--message=manifest']);
/// ```
fn repository_with_a_manifest_and_node_modules(fixture: &Fixture) -> PathBuf {
    let repo: PathBuf = repository_with_node_modules(fixture);
    std::fs::write(
        repo.join("Cargo.toml"),
        b"[package]\nname = \"fixture\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
    )
    .expect("manifest");
    git(fixture, repo.as_path(), &["add", "--", "Cargo.toml"]);
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=manifest"],
    );
    return repo;
}

/// What:
///  An add whose repair does read the common directory asks Git for it exactly once.
/// Why:
///  Two lanes of one repair read the fact:
///  the Cargo lane,
///  here past its manifest check because a `cargo` stands on the add's search path,
///  and the relink hand-over,
///  which the lockfile and the copied `node_modules` ask for.
///  The value both are given answers the second lane from the first lane's ask,
///  so a second `git rev-parse` here is the defect this control exists for.
///  The stand-in records one line per ask,
///  and the failure prints every line it wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// add(repo); expect(everyStart(record).filter((line) => line.includes(COMMON_ASK))).toHaveLength(1);
/// ```
#[test]
fn a_repair_that_reads_the_common_directory_asks_it_once() {
    let fixture: Fixture = fixture("repair-common-directory-asked-once");
    let repo: PathBuf = repository_with_a_manifest_and_node_modules(&fixture);
    // What: a `cargo` on the add's search path, which answers nothing: the Cargo lane reads the common directory once the
    //       program is found, and the workspace's own line is this stand-in's failure.
    // Why:  the machine's own Cargo would run for real, and this control measures Git starts rather than a build.
    executable(
        bin(&fixture).join("cargo").as_path(),
        b"#!/bin/sh\nexit 1\n",
    );
    let _pnpm: PathBuf = fake_pnpm(&fixture, 0);
    let record: PathBuf = record_every_git_start(&fixture);
    add_with_a_counted_git(&fixture, repo.as_path(), &[], "one", "../one");
    let asked: Vec<String> = every_git_start(record.as_path())
        .into_iter()
        .filter(|line: &String| return line.contains(THE_COMMON_DIRECTORY_ASK))
        .collect();
    assert_eq!(
        asked.len(),
        1,
        "the Cargo lane and the relink hand-over read one value, so the add asks Git for the common directory once:\n{}\n\nthe whole record of this add's Git starts:\n{}",
        asked.join("\n"),
        every_git_start(record.as_path()).join("\n")
    );
    remove(&fixture);
}

/// `--quiet` silences the report of a repair that worked and still runs it.
#[test]
fn quiet_runs_the_repair_and_says_nothing_about_success() {
    let fixture: Fixture = fixture("repair-pnpm-quiet");
    let repo: PathBuf = repository_with_node_modules(&fixture);
    let record: PathBuf = fake_pnpm(&fixture, 0);
    let created: Observed = add(&fixture, repo.as_path(), &["--quiet"], "one", "../one");
    assert_eq!(recorded(record.as_path()).len(), 1);
    assert!(
        !stderr_of(&created).contains(REPORT_WORDS),
        "{}",
        stderr_of(&created)
    );
    remove(&fixture);
}

/// A pnpm that fails leaves the add successful,
/// and the add names the tool it handed over rather than the tool's end:
/// the add returns after the record and the wake,
/// and the commit service runs pnpm there
/// (`doc/planning/cli-git-worktree-add-package-repair.md`,
/// "The pnpm relink and the toolchain install are the service's work"),
/// so the switches and the worktree are read from the run the service made,
/// and a tool that fails is the service's line,
/// not the add's.
/// What this control reads is that first run:
/// a failed tool is answered with a retry the code bounds at the record's claim lease (`CLAIM_LEASE`,
/// 120 seconds) for up to `MAX_TRIES` tries,
/// so waiting for the repair to settle would read the retries,
/// and the control waits for the first attempt's record instead (`wait_for_pnpm_runs`).
#[test]
fn a_failing_pnpm_never_fails_the_add() {
    let fixture: Fixture = fixture("repair-pnpm-fails");
    let repo: PathBuf = repository_with_node_modules(&fixture);
    let record: PathBuf = fake_pnpm(&fixture, 1);
    let created: Observed = add_without_waiting_for_the_after_commit_work(
        &fixture,
        repo.as_path(),
        &[],
        "one",
        "../one",
    );
    let printed: String = stderr_of(&created);
    let line: &str = printed
        .lines()
        .find(|line: &&str| return line.contains(REPORT_WORDS))
        .expect("one line about the repair");
    assert!(
        !line.contains(REPAIRED_WORDS),
        "the add handed over a relink that fails, so it cannot report working packages: {line}"
    );
    assert!(
        line.contains("queued") && line.contains("relink-") && line.contains("claimed"),
        "the add names the record and where to check what became of it: {line}"
    );
    assert!(line.contains("pnpm"), "{line}");
    assert!(
        line.contains(fixture.root.join("one").to_str().expect("utf8")),
        "{line}"
    );
    assert!(
        fixture.root.join("one/node_modules/dep/index.js").exists(),
        "the copy is kept"
    );
    wait_for_pnpm_runs(record.as_path(), 1);
    let ran: Vec<String> = recorded(record.as_path());
    assert_eq!(ran.len(), 1, "pnpm ran once, in the new worktree: {ran:?}");
    assert!(
        ran[0].contains("--offline") && ran[0].contains("--frozen-lockfile"),
        "{ran:?}"
    );
    assert!(
        ran[0].ends_with(format!("| {}", fixture.root.join("one").display()).as_str()),
        "{ran:?}"
    );
    remove_settled(&fixture);
}

/// A missing pnpm is the same:
/// the add succeeds and the line says what to run.
///  The run's PATH holds the wrapper's directory and a directory with only real Git,
/// never the system directories,
/// because an image whose package manager installed a real pnpm into `/usr/bin` would otherwise not lack one.
#[test]
fn a_missing_pnpm_never_fails_the_add() {
    let fixture: Fixture = fixture("repair-pnpm-missing");
    let repo: PathBuf = repository_with_node_modules(&fixture);
    link_real_git(&fixture);
    let path: String = format!(
        "{}:{}",
        bin(&fixture).display(),
        fixture.root.join("real").display()
    );
    let created: Observed = observe(
        bounded(
            &fixture,
            bin(&fixture).join("git").as_path(),
            OsStr::new(path.as_str()),
        )
        .current_dir(&repo)
        .args(["worktree", "add", "-b", "one", "../one"]),
        b"",
    );
    assert_eq!(created.code, Some(0), "{}", stderr_of(&created));
    let printed: String = stderr_of(&created);
    assert!(
        printed.contains("pnpm was not found") && printed.contains("--frozen-lockfile"),
        "{printed}"
    );
    remove(&fixture);
}

/// How long the held repair of the first add looks between two glances at its release,
/// in milliseconds;
/// the loop that waits ends at the release,
/// at the end of the fixture or of this control process,
/// never at a count of its own.
const HOLD_PAUSE_MILLISECONDS: u32 = 50;

/// How long the control waits between two glances at whether the held repair has started.
const START_PAUSE: std::time::Duration = std::time::Duration::from_millis(100);

/// While the commit service runs one add's repair,
/// another add in the same repository is not held by it:
/// the add returns after the record and the wake,
/// the tools run in the service,
/// and they touch only their own new worktree.
/// Both adds are waited for here rather than through `run_wrapped`,
/// because that wait is for the service's after-commit work to settle,
/// and the held repair is exactly the work that has not settled yet.
/// The wait for the held repair to start ends at that start,
/// at the end of the fixture or at this process,
/// and it is bounded by the wait every control gives the service's after-commit work,
/// so a repair that never starts fails with its own words instead of hanging the run.
/// The held repair itself ends when this control writes its release file,
/// at the end of its fixture,
/// or with this process,
/// so a loaded host cannot end the hold before the second add returns and make the control report a lock
///  that is not there;
/// every wait of the control ends at an event of the programs it started.
#[test]
fn a_running_repair_does_not_hold_another_add() {
    let fixture: Fixture = fixture("repair-lock-free");
    let repo: PathBuf = repository_with_node_modules(&fixture);
    let record: PathBuf = fixture.root.join("pnpm-record");
    let started: PathBuf = fixture.root.join("held-started");
    let release: PathBuf = fixture.root.join("held-release");
    let pause: String = format!("0.{HOLD_PAUSE_MILLISECONDS:03}");
    executable(
        bin(&fixture).join("pnpm").as_path(),
        format!(
            "#!/bin/sh\necho \"$* | $(pwd -P)\" >> '{record}'\ncase \"$(pwd -P)\" in\n  */one) : > '{started}'; while [ ! -e '{release}' ] && {lives}; do sleep {pause}; done;;\nesac\nexit 0\n",
            record = record.display(),
            started = started.display(),
            release = release.display(),
            lives = while_test_lives(fixture.root.as_path()),
            pause = pause.as_str(),
        )
        .as_bytes(),
    );
    // What: the first add as a command this file's wait can take.
    // Why:  `output_of_within_bound` waits for the command it is handed, and `.output()` waits with no end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = outputOfWithinBound(wrapped(fixture).cwd(repo).args(['worktree', 'add', '--quiet', '-b', 'one', '../one']), bound);
    // ```
    let mut first_command: Command = wrapped(&fixture);
    first_command
        .current_dir(&repo)
        .args(["worktree", "add", "--quiet", "-b", "one", "../one"]);
    let bound: Duration = a_wrapped_command_bound();
    let first: Output = output_of_within_bound(&mut first_command, bound)
        .expect("the first add runs and ends within the bound its own line carries");
    assert_eq!(
        first.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(first.stderr.as_slice())
    );
    let began: std::time::Instant = std::time::Instant::now();
    while !started.exists() {
        assert!(
            began.elapsed() < SERVICE_WORK_PATIENCE,
            "the service has not started the relink of the first add after {} s; the tools it ran wrote {:?}",
            SERVICE_WORK_PATIENCE.as_secs(),
            recorded(record.as_path())
        );
        std::thread::sleep(START_PAUSE);
    }
    assert!(!release.exists());
    let mut second_command: Command = wrapped(&fixture);
    second_command
        .current_dir(&repo)
        .args(["worktree", "add", "--quiet", "-b", "two", "../two"]);
    let second: Output = output_of_within_bound(&mut second_command, bound)
        .expect("the second add runs and ends within the bound its own line carries");
    assert_eq!(
        second.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(second.stderr.as_slice())
    );
    assert!(
        !release.exists(),
        "the first repair ended while the second add ran, so the control held nothing"
    );
    assert!(
        fixture.root.join("two/node_modules/dep/index.js").exists(),
        "the second worktree is whole"
    );
    std::fs::write(&release, b"go").expect("release the first repair");
    settle_service_work(repo.as_path());
    assert_eq!(
        recorded(record.as_path()).len(),
        2,
        "each add was repaired in its own worktree: {:?}",
        recorded(record.as_path())
    );
    remove_settled(&fixture);
}

/// A real `pnpm` found by the test process,
/// linked into the fixture's PATH directory.
fn link_real(
    fixture: &Fixture,
    name: &str,
    target: &Path,
) {
    std::os::unix::fs::symlink(target, bin(fixture).join(name)).expect("link a real tool");
}

/// The first executable named `name` on the test process's PATH.
fn on_path(name: &str) -> Option<PathBuf> {
    let search: std::ffi::OsString = std::env::var_os("PATH")?;
    return std::env::split_paths(&search)
        .map(|directory: PathBuf| {
            return directory.join(name);
        })
        .find(|candidate: &PathBuf| {
            return candidate.is_file();
        });
}

/// The first `pnpm` on the test process's PATH that is pnpm itself and not the repository's shadow of it,
/// which looks for a real pnpm further along the PATH and finds none in the fixture's.
fn real_pnpm() -> Option<PathBuf> {
    let search: std::ffi::OsString = std::env::var_os("PATH")?;
    return std::env::split_paths(&search)
        .map(|directory: PathBuf| {
            return directory.join("pnpm");
        })
        .filter(|candidate: &PathBuf| {
            return candidate.is_file();
        })
        .find(|candidate: &PathBuf| {
            let mut query: Command = Command::new(candidate);
            query.arg("--version").stdin(std::process::Stdio::null());
            let version: std::io::Result<Output> =
                output_of_within_bound(&mut query, A_TOOL_QUERY_CEILING);
            return version.is_ok_and(|output: std::process::Output| {
                return output.status.success()
                    && !String::from_utf8_lossy(&output.stdout).contains("shadow");
            });
        });
}

/// Run a linked tool in a directory with the hermetic environment the wrapped runs use,
/// and require success.
fn run_tool(
    fixture: &Fixture,
    program: &str,
    directory: &Path,
    arguments: &[&str],
) -> String {
    // What: the tool as a command this file's wait can take.
    // Why:  `.output()` waits with no end, and a stand-in tool that never answers must fail this control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = outputOfWithinBound(commandOf(bin(fixture).join(program)).env(...).args(arguments), aToolQueryBound());
    // ```
    let mut command: Command = Command::new(bin(fixture).join(program));
    command
        .env_clear()
        .env("PATH", format!("{}:/usr/bin:/bin", bin(fixture).display()))
        .env("HOME", fixture.root.join("home"))
        .current_dir(directory)
        .args(arguments);
    let output: Output = output_of_within_bound(&mut command, A_TOOL_QUERY_CEILING)
        .expect("the tool runs and ends within the crate's ceiling for one command");
    assert!(
        output.status.success(),
        "{program} {arguments:?} failed in {}: {}",
        directory.display(),
        String::from_utf8_lossy(&output.stderr)
    );
    return String::from_utf8_lossy(&output.stdout).into_owned();
}

/// A workspace whose one dependency is a local tarball,
/// installed with the global virtual store outside the tree:
/// the layout whose links climb out of the tree by a fixed number of levels.
fn pnpm_repository(fixture: &Fixture) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    std::fs::create_dir_all(fixture.root.join("home")).expect("home");
    let packed: PathBuf = fixture.root.join("leaf-source");
    std::fs::create_dir_all(packed.join("package")).expect("package directory");
    std::fs::write(
        packed.join("package/package.json"),
        b"{\"name\":\"leaf\",\"version\":\"1.0.0\"}\n",
    )
    .expect("leaf manifest");
    std::fs::create_dir_all(repo.join("vendor")).expect("vendor");
    let mut tar_command: Command = Command::new("/usr/bin/tar");
    tar_command
        .arg("--create")
        .arg("--gzip")
        .arg("--file")
        .arg(repo.join("vendor/leaf.tgz"))
        .arg("--directory")
        .arg(&packed)
        .arg("package");
    // What: `output_of_within_bound` waits for `tar` and ends it at this file's tool ceiling.
    // Why:  `.status()` waits with no end, and a `tar` that never answers must fail this control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tar = outputOfWithinBound(tarCommand, aToolQueryBound()).status;
    // ```
    let tar: std::process::ExitStatus =
        output_of_within_bound(&mut tar_command, A_TOOL_QUERY_CEILING)
            .expect("tar runs and ends within the crate's ceiling for one command")
            .status;
    assert!(tar.success());
    std::fs::write(repo.join("package.json"), b"{\"name\":\"root\",\"private\":true,\"dependencies\":{\"leaf\":\"file:./vendor/leaf.tgz\"}}\n").expect("manifest");
    std::fs::write(
        repo.join("pnpm-workspace.yaml"),
        format!(
            "storeDir: {}\nvirtualStoreType: global\n",
            fixture.root.join("store").display()
        ),
    )
    .expect("workspace");
    std::fs::write(repo.join(".gitignore"), b"node_modules/\n.claude/\n").expect("gitignore");
    run_tool(fixture, "pnpm", repo.as_path(), &["install"]);
    git(
        fixture,
        repo.as_path(),
        &[
            "add",
            "--",
            ".gitignore",
            "package.json",
            "pnpm-workspace.yaml",
            "pnpm-lock.yaml",
            "vendor/leaf.tgz",
        ],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=workspace"],
    );
    return repo;
}

/// With real pnpm:
/// a copy of the install at another depth has a dead entry,
/// and after the add the entry resolves,
/// both in a worktree under the source and in one outside it,
/// with the source left as it was.
#[test]
fn real_pnpm_relinks_a_global_virtual_store_install() {
    let fixture: Fixture = fixture("repair-real-pnpm");
    let real: Option<PathBuf> = real_pnpm();
    if !available_or_acknowledged(
        real.as_deref(),
        "pnpm",
        "real_pnpm_relinks_a_global_virtual_store_install",
    ) {
        remove(&fixture);
        return;
    }
    link_real(&fixture, "pnpm", real.as_deref().expect("checked above"));
    let repo: PathBuf = pnpm_repository(&fixture);
    let entry = |root: &Path| -> PathBuf {
        return root.join("node_modules/leaf/package.json");
    };
    assert!(entry(repo.as_path()).exists(), "the source install works");
    let before: Vec<PathBuf> = std::fs::read_dir(repo.join("node_modules"))
        .expect("source modules")
        .flatten()
        .map(|item| {
            return item.path();
        })
        .collect();
    // Positive control: the same tree copied verbatim to another depth has a dead entry, so the fixture reproduces the hazard.
    std::fs::create_dir_all(fixture.root.join("deeper/more")).expect("deeper");
    let control: PathBuf = fixture.root.join("deeper/more/control");
    std::fs::create_dir_all(&control).expect("control");
    let mut copy_command: Command = Command::new("/usr/bin/cp");
    copy_command
        .arg("--archive")
        .arg(repo.join("node_modules"))
        .arg(&control);
    // What: `output_of_within_bound` waits for `cp` and ends it at this file's tool ceiling.
    // Why:  `.status()` waits with no end, and the positive control of this file is exactly the copy that
    //  must answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const copied = outputOfWithinBound(copyCommand, aToolQueryBound()).status;
    // ```
    let copied: std::process::ExitStatus =
        output_of_within_bound(&mut copy_command, A_TOOL_QUERY_CEILING)
            .expect("cp runs and ends within the crate's ceiling for one command")
            .status;
    assert!(copied.success());
    assert!(
        !entry(control.as_path()).exists(),
        "the verbatim copy should hold a dead link"
    );
    let outside: Observed = add(
        &fixture,
        repo.as_path(),
        &["--quiet"],
        "outside",
        "../deeper/more/outside",
    );
    let nested: Observed = add(
        &fixture,
        repo.as_path(),
        &["--quiet"],
        "nested",
        ".claude/worktrees/nested",
    );
    for (label, root) in [
        ("outside", fixture.root.join("deeper/more/outside")),
        ("nested", repo.join(".claude/worktrees/nested")),
    ] {
        assert!(
            entry(root.as_path()).exists(),
            "{label}: the entry is dead after the add: {} {}",
            stderr_of(&outside),
            stderr_of(&nested)
        );
        let resolved: PathBuf = std::fs::canonicalize(entry(root.as_path())).expect("resolved");
        assert!(
            !resolved.starts_with(repo.join("node_modules")),
            "{label}: resolves into the source's modules: {}",
            resolved.display()
        );
    }
    let after: Vec<PathBuf> = std::fs::read_dir(repo.join("node_modules"))
        .expect("source modules")
        .flatten()
        .map(|item| {
            return item.path();
        })
        .collect();
    assert_eq!(
        before.len(),
        after.len(),
        "the source's node_modules changed"
    );
    assert!(
        entry(repo.as_path()).exists(),
        "the source install still works"
    );
    remove(&fixture);
}

/// The registry crate the Cargo fixture depends on,
/// so a build shows what is reused.
const REGISTRY_CRATE: &str = "itoa-1.0.18";

/// The person's Cargo home when its offline cache holds `REGISTRY_CRATE`,
/// which lets a fixture depend on a registry crate without the network.
fn cargo_home_with_registry_crate() -> Option<PathBuf> {
    let home: PathBuf = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            return std::env::var_os("HOME").map(|home: std::ffi::OsString| {
                return PathBuf::from(home).join(".cargo");
            });
        })?;
    let indexes = std::fs::read_dir(home.join("registry/cache")).ok()?;
    let found: bool = indexes.flatten().any(|index| {
        return index
            .path()
            .join(format!("{REGISTRY_CRATE}.crate"))
            .is_file();
    });
    return found.then_some(home);
}

/// A Cargo workspace of two path-dependent crates,
/// built once in the source.
/// `external` keys the build directory by workspace path outside the tree,
/// as the person's `~/.cargo/config.toml` does;
/// otherwise Cargo's default layout applies.
fn cargo_repository(
    fixture: &Fixture,
    external: bool,
) -> PathBuf {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    std::fs::create_dir_all(fixture.root.join("home")).expect("home");
    for directory in ["lib/src", "app/src", ".cargo"] {
        std::fs::create_dir_all(repo.join(directory)).expect("directory");
    }
    std::fs::write(
        repo.join("Cargo.toml"),
        b"[workspace]\nmembers = [\"app\", \"lib\"]\nresolver = \"3\"\n",
    )
    .expect("workspace");
    let registry: bool = cargo_home_with_registry_crate().is_some();
    let dependency: &str = if registry {
        "\n[dependencies]\nitoa = \"=1.0.18\"\n"
    } else {
        ""
    };
    std::fs::write(
        repo.join("lib/Cargo.toml"),
        format!("[package]\nname = \"lib\"\nversion = \"0.1.0\"\nedition = \"2024\"\n{dependency}"),
    )
    .expect("lib manifest");
    let uses: &str = if registry {
        "pub fn render(number: u32) -> String { return itoa::Buffer::new().format(number).to_owned(); }\n"
    } else {
        ""
    };
    std::fs::write(
        repo.join("lib/src/lib.rs"),
        format!("pub const MANIFEST: &str = env!(\"CARGO_MANIFEST_DIR\");\n{uses}"),
    )
    .expect("lib source");
    std::fs::write(repo.join("app/Cargo.toml"), b"[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nlib = { path = \"../lib\" }\n").expect("app manifest");
    std::fs::write(
        repo.join("app/src/main.rs"),
        b"fn main() { println!(\"{}\", lib::MANIFEST); }\n",
    )
    .expect("app source");
    let layout: String = if external {
        format!(
            "{}/{{workspace-path-hash}}",
            fixture.root.join("cargo-build").display()
        )
    } else {
        String::from("{workspace-root}/target")
    };
    crate::support::write_cargo_config(repo.as_path(), layout.as_str());
    std::fs::write(repo.join(".gitignore"), b"target/\n.claude/\n").expect("gitignore");
    run_tool(fixture, "cargo", repo.as_path(), &["build", "--offline"]);
    git(
        fixture,
        repo.as_path(),
        &[
            "add",
            "--",
            ".gitignore",
            ".cargo/config.toml",
            "Cargo.toml",
            "Cargo.lock",
            "lib",
            "app",
        ],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=workspace"],
    );
    return repo;
}

/// The crates Cargo compiled (not found fresh) in one build of a workspace.
fn compiled(
    fixture: &Fixture,
    root: &Path,
) -> Vec<String> {
    let output: String = run_tool(
        fixture,
        "cargo",
        root,
        &["build", "--offline", "--message-format=json"],
    );
    let mut names: Vec<String> = output
        .lines()
        .filter(|line: &&str| {
            return line.starts_with("{\"reason\":\"compiler-artifact\"");
        })
        .filter_map(|line: &str| {
            return serde_json::from_str::<serde_json::Value>(line).ok();
        })
        .filter(|artifact: &serde_json::Value| {
            return artifact["fresh"] == false;
        })
        .filter_map(|artifact: serde_json::Value| {
            return artifact["target"]["name"].as_str().map(str::to_owned);
        })
        .collect();
    names.sort();
    return names;
}

/// Link the person's Rust toolchain into the fixture's PATH directory and share only the registry of their Cargo home,
/// or say loudly why the controls cannot run.
fn prepare_cargo(
    fixture: &Fixture,
    name: &str,
) -> bool {
    let compiler: Option<PathBuf> = on_path("rustc");
    if !available_or_acknowledged(compiler.as_deref(), "cargo", name) {
        return false;
    }
    let mut sysroot_command: Command = Command::new("rustc");
    sysroot_command.arg("--print").arg("sysroot");
    // What: `output_of_within_bound` waits for `rustc` and ends it at this file's tool ceiling.
    // Why:  `.output()` waits with no end, and a compiler that never answers must fail this control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const asked = outputOfWithinBound(sysrootCommand, aToolQueryBound());
    // ```
    let asked: Output = output_of_within_bound(&mut sysroot_command, A_TOOL_QUERY_CEILING)
        .expect("rustc answers within the crate's ceiling for one command");
    let sysroot: String = String::from_utf8_lossy(asked.stdout.as_slice())
        .trim()
        .to_owned();
    for tool in ["cargo", "rustc", "rustdoc"] {
        link_real(
            fixture,
            tool,
            Path::new(sysroot.as_str()).join("bin").join(tool).as_path(),
        );
    }
    // The registry crate comes from the person's offline cache, reached through the fixture's home.
    if let Some(home) = cargo_home_with_registry_crate() {
        // Only the registry is shared: the person's Cargo configuration (which keys the build directory) must not apply.
        std::fs::create_dir_all(fixture.root.join("home/.cargo")).expect("fixture cargo home");
        std::os::unix::fs::symlink(
            home.join("registry"),
            fixture.root.join("home/.cargo/registry"),
        )
        .expect("link the registry");
    } else {
        eprintln!(
            "REGISTRY REUSE NOT EXERCISED: {name} (no {REGISTRY_CRATE} in the offline Cargo cache)"
        );
    }
    return true;
}

/// With real Cargo,
/// in each layout and in a worktree under the source and one outside it:
/// the worktree's crates rebuild with the worktree's own paths,
/// a second build compiles nothing,
/// an edit in the worktree rebuilds,
/// and the source is untouched.
fn cargo_control(
    name: &str,
    external: bool,
) {
    let fixture: Fixture = fixture(name);
    if !prepare_cargo(&fixture, name) {
        remove(&fixture);
        return;
    }
    let repo: PathBuf = cargo_repository(&fixture, external);
    let source_output: String = run_tool(
        &fixture,
        "cargo",
        repo.as_path(),
        &["run", "--offline", "--quiet"],
    );
    assert_eq!(
        source_output.trim(),
        repo.join("lib").to_str().expect("utf8")
    );
    std::fs::create_dir_all(fixture.root.join("deeper")).expect("deeper");
    let outside: Observed = add(
        &fixture,
        repo.as_path(),
        &["--quiet"],
        "outside",
        "../deeper/outside",
    );
    let nested: Observed = add(
        &fixture,
        repo.as_path(),
        &["--quiet"],
        "nested",
        ".claude/worktrees/nested",
    );
    if !external {
        // Under the default layout the add answers before the filling cleans the state the copy carried, and a build that
        //  starts in that window compiles everything itself. This control is about what the repair leaves: once the filling
        //  has run, the dependency builds are reused and the worktree's own crates were cleaned out of them.
        settle_service_work(repo.as_path());
    }
    for (label, root) in [
        ("outside", fixture.root.join("deeper/outside")),
        ("nested", repo.join(".claude/worktrees/nested")),
    ] {
        let reported: String = format!("{} {}", stderr_of(&outside), stderr_of(&nested));
        assert!(!reported.contains(PENDING_WORDS), "{label}: {reported}");
        // Dependencies from the registry are reused (not compiled again); the worktree's own crates rebuild.
        let first: Vec<String> = compiled(&fixture, root.as_path());
        assert_eq!(
            first,
            vec![String::from("app"), String::from("lib")],
            "{label}: only the worktree's own crates rebuild: {reported}"
        );
        let ran: String = run_tool(
            &fixture,
            "cargo",
            root.as_path(),
            &["run", "--offline", "--quiet"],
        );
        assert_eq!(
            ran.trim(),
            root.join("lib").to_str().expect("utf8"),
            "{label}: the build names the worktree's own paths"
        );
        assert!(
            compiled(&fixture, root.as_path()).is_empty(),
            "{label}: a second build compiles nothing"
        );
        std::fs::write(root.join("lib/src/lib.rs"), b"pub const MANIFEST: &str = env!(\"CARGO_MANIFEST_DIR\");\npub const EDITED: u8 = 1;\n").expect("edit in the worktree");
        assert!(
            compiled(&fixture, root.as_path()).contains(&String::from("lib")),
            "{label}: an edit in the worktree rebuilds"
        );
    }
    assert!(
        compiled(&fixture, repo.as_path()).is_empty(),
        "the source build is still fresh"
    );
    let still: String = run_tool(
        &fixture,
        "cargo",
        repo.as_path(),
        &["run", "--offline", "--quiet"],
    );
    assert_eq!(
        still.trim(),
        repo.join("lib").to_str().expect("utf8"),
        "the source still names its own paths"
    );
    remove(&fixture);
}

/// Cargo with the build directory keyed by workspace path outside the tree,
/// as the person's configuration has it.
#[test]
fn real_cargo_rebuilds_own_crates_with_an_external_build_directory() {
    cargo_control("repair-real-cargo-external", true);
}

/// What:
///  A build started at once in a new worktree is correct,
/// and the add starts no `cargo clean` for a workspace whose build directory the worktree does not have.
/// Why:
///   The copy carries each workspace's `target/`,
/// so the plan used to clean every workspace whose source checkout had never been built:
/// 34 of 35 workspaces on 2026-11-12,
/// 32.8 to 47.7 s of workspace resolutions that deleted nothing
/// (`doc/planning/cli-git-worktree-add-package-repair-off-the-waiting-path.md`).
/// Cargo keeps the fingerprints that make an artifact fresh inside the build directory,
/// so a worktree that starts without one rebuilds its own crates by itself,
/// which this control checks by building right after the add returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const created = add(fixture, repo, ['--quiet'], 'at-once', '../deeper/at-once'); expect(record).not.toContain('clean'); expect(compiled(outside)).toEqual(['app', 'lib'])
/// ```
#[test]
fn a_build_started_at_once_is_correct_and_the_add_starts_no_clean() {
    let name: &str = "a_build_started_at_once_is_correct_and_the_add_starts_no_clean";
    let fixture: Fixture = fixture("repair-at-once");
    record_chromapm_leaves_out(&fixture, &["other/target"]);
    if !prepare_cargo(&fixture, name) {
        remove(&fixture);
        return;
    }
    // Every run of Cargo the add starts is recorded; the real one runs behind the record.
    let record: PathBuf = fixture.root.join("cargo-record");
    let real: PathBuf = bin(&fixture).join("cargo-real");
    std::fs::rename(bin(&fixture).join("cargo"), real.as_path()).expect("the real Cargo aside");
    executable(
        bin(&fixture).join("cargo").as_path(),
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$* | $(pwd -P)\" >> '{}'\nexec '{}' \"$@\"\n",
            record.display(),
            real.display()
        )
        .as_bytes(),
    );
    let repo: PathBuf = cargo_repository(&fixture, true);
    // A second workspace of the repository that nothing has ever built, whose `target/` a developer's copy carries:
    //  the workspace the add used to clean for nothing.
    let other: PathBuf = repo.join("other");
    std::fs::create_dir_all(other.join("src")).expect("the second workspace's source directory");
    std::fs::write(
        other.join("Cargo.toml"),
        b"[package]\nname = \"other\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n",
    )
    .expect("the second manifest");
    std::fs::write(
        other.join("src/main.rs"),
        b"fn main() { println!(\"{}\", env!(\"CARGO_MANIFEST_DIR\")); }\n",
    )
    .expect("the second crate");
    std::fs::create_dir_all(other.join("target/debug")).expect("a leftover of the developer's");
    std::fs::write(other.join("target/debug/leftover"), b"not a build\n").expect("the leftover");
    git(
        &fixture,
        repo.as_path(),
        &["add", "--", "other/Cargo.toml", "other/src/main.rs"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=the second workspace"],
    );
    std::fs::create_dir_all(fixture.root.join("deeper")).expect("deeper");
    let created: Observed = add(
        &fixture,
        repo.as_path(),
        &["--quiet"],
        "at-once",
        "../deeper/at-once",
    );
    let worktree: PathBuf = fixture.root.join("deeper/at-once");
    assert!(
        !stderr_of(&created).contains(PENDING_WORDS),
        "{}",
        stderr_of(&created)
    );
    let recorded: String = std::fs::read_to_string(record.as_path()).unwrap_or_default();
    // The add's own clean never passes `--locked` (the worktree was just made and nobody has it); the filling's clean of its
    //  staging copy always does, so a locked line is the service's work and not the add's wait.
    let cleaned: Vec<&str> = recorded
        .lines()
        .filter(|line: &&str| return line.starts_with("clean ") && !line.contains("--locked"))
        .collect();
    assert!(
        cleaned.is_empty(),
        "the add starts no clean for a workspace whose build directory the worktree does not have; it ran:\n{recorded}"
    );
    // The build the person starts at once: the worktree's own crates rebuild and name the worktree's own paths.
    let first: Vec<String> = compiled(&fixture, worktree.as_path());
    assert!(
        first.contains(&String::from("app")) && first.contains(&String::from("lib")),
        "the worktree's own crates are compiled by the first build, whether or not the filling got there before it: {first:?}"
    );
    let ran: String = run_tool(
        &fixture,
        "cargo",
        worktree.as_path(),
        &["run", "--offline", "--quiet"],
    );
    assert_eq!(
        ran.trim(),
        worktree.join("lib").to_str().expect("utf8"),
        "the build at once names the worktree's own paths"
    );
    let copy: PathBuf = worktree.join("other/target/debug/leftover");
    assert!(
        !copy.exists(),
        "a Cargo build folder is not copied into the new worktree: {}",
        copy.display()
    );
    remove(&fixture);
}

/// What:
///  How many build folders of workspaces stand in a shared build place.
/// Why:
///  Cargo names such a folder by a hash in two levels,
///  the first two characters and then the rest,
///  so two workspaces can share the first level
///  and a count of that level alone misses one of them now and then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const buildFoldersIn = (place) => readdirSync(place).flatMap((start) => readdirSync(join(place, start))).length;
/// ```
fn build_folders_in(place: &Path) -> usize {
    let mut count: usize = 0;
    // A place that does not stand yet holds no build folder.
    let Ok(starts) = std::fs::read_dir(place) else {
        return count;
    };
    for start in starts.flatten() {
        if let Ok(rests) = std::fs::read_dir(start.path()) {
            count += rests.flatten().count();
        }
    }
    return count;
}

/// An add on a file-by-file route copies nothing of a Cargo build folder,
/// the folder is filled from the source by the commit service,
/// a build started at once is still right,
/// and copies a `target` folder that no Cargo manifest stands beside,
/// in both Cargo layouts.
/// Why:
///   A copied `target` beside a `Cargo.toml` was either moved aside and filled back from its staging copy,
///  or left where Cargo keeps its build directory outside the worktree;
///  the add no longer copies it and the commit service fills the absent build directory from the source.
///  A `target` folder of another tool is ordinary ignored state and stays copied.
#[test]
fn an_add_copies_no_cargo_build_folder_and_keeps_another_target_folder() {
    let name: &str = "an_add_copies_no_cargo_build_folder_and_keeps_another_target_folder";
    for (layout, external) in [("default", false), ("external", true)] {
        let fixture: Fixture = fixture(&format!("repair-copy-build-folder-{layout}"));
        record_chromapm_leaves_out(&fixture, &["target"]);
        if !prepare_cargo(&fixture, name) {
            remove(&fixture);
            continue;
        }
        let repo: PathBuf = cargo_repository(&fixture, external);
        assert!(
            repo.join("target").is_dir(),
            "{layout}: the source has a Cargo target folder before the add"
        );
        // A target folder with no Cargo.toml beside it is ignored state of another tool.
        std::fs::create_dir_all(repo.join("tools/target")).expect("the other tool's target folder");
        std::fs::write(repo.join("tools/target/keep.txt"), b"keep\n").expect("the kept file");
        std::fs::write(repo.join("tools/note.txt"), b"note\n").expect("a tracked file beside it");
        git(&fixture, repo.as_path(), &["add", "--", "tools/note.txt"]);
        git(
            &fixture,
            repo.as_path(),
            &["commit", "--quiet", "--message=the other tool's target"],
        );
        std::fs::create_dir_all(fixture.root.join("deeper")).expect("deeper");
        let created: Observed = add_without_waiting_for_the_after_commit_work(
            &fixture,
            repo.as_path(),
            &["--quiet"],
            "no-build-copy",
            "../deeper/no-build-copy",
        );
        let worktree: PathBuf = fixture.root.join("deeper/no-build-copy");
        assert!(
            !stderr_of(&created).contains(PENDING_WORDS),
            "{layout}: {}",
            stderr_of(&created)
        );
        assert!(
            !worktree.join("target").exists(),
            "{layout}: the add copied the Cargo build folder into the new worktree"
        );
        assert!(
            !worktree
                .join("target.monochromatic-prewarm.target")
                .exists(),
            "{layout}: the add copied the Cargo build folder into its staging name"
        );
        assert!(
            worktree.join("tools/target/keep.txt").exists(),
            "{layout}: a target folder no Cargo manifest stands beside is copied"
        );
        // A build started before the service fills the folder is still right: it compiles the worktree's own paths.
        let at_once: String = run_tool(
            &fixture,
            "cargo",
            worktree.as_path(),
            &["run", "--offline", "--quiet"],
        );
        assert_eq!(
            at_once.trim(),
            worktree.join("lib").to_str().expect("utf8"),
            "{layout}: a build started at once names the worktree's own paths"
        );
        settle_service_work(repo.as_path());
        let build_folders_before: usize =
            build_folders_in(fixture.root.join("cargo-build").as_path());
        // A second worktree waits for the commit service's filling before any build.
        let waiting: Observed = add_without_waiting_for_the_after_commit_work(
            &fixture,
            repo.as_path(),
            &["--quiet"],
            "filled",
            "../deeper/filled",
        );
        assert!(
            !stderr_of(&waiting).contains(PENDING_WORDS),
            "{layout}: {}",
            stderr_of(&waiting)
        );
        let filled: PathBuf = fixture.root.join("deeper/filled");
        assert!(
            !filled.join("target").exists(),
            "{layout}: the second add copied the Cargo build folder"
        );
        settle_service_work(repo.as_path());
        let filled_in_the_end: bool = if external {
            build_folders_in(fixture.root.join("cargo-build").as_path()) > build_folders_before
        } else {
            filled.join("target/debug").is_dir()
        };
        assert!(
            filled_in_the_end,
            "{layout}: the commit service filled the worktree's Cargo build folder in the end"
        );
        let ran_after_fill: String = run_tool(
            &fixture,
            "cargo",
            filled.as_path(),
            &["run", "--offline", "--quiet"],
        );
        assert_eq!(
            ran_after_fill.trim(),
            filled.join("lib").to_str().expect("utf8"),
            "{layout}: the worktree builds with its own paths after the filling"
        );
        remove(&fixture);
    }
}

/// The line an add answers for the filling it leaves to the commit service names where its progress shows.
/// Why:
///   A line saying that work happens after the command returns,
/// and not where to look for what became of it,
/// is not a line a person can act on (`SPEC.md`,
/// "Package-manager repair of a new worktree").
#[test]
fn the_line_for_work_left_behind_names_the_queue_and_the_journal() {
    let name: &str = "the_line_for_work_left_behind_names_the_queue_and_the_journal";
    let fixture: Fixture = fixture("repair-line");
    if !prepare_cargo(&fixture, name) {
        remove(&fixture);
        return;
    }
    let repo: PathBuf = cargo_repository(&fixture, true);
    // The source's build directory exists once the source is built, so what the add leaves behind is a `prewarm` record it
    //  hands over instead of doing that work itself.
    let built: String = run_tool(
        &fixture,
        "cargo",
        repo.as_path(),
        &["run", "--offline", "--quiet"],
    );
    assert_eq!(built.trim(), repo.join("lib").to_str().expect("utf8"));
    std::fs::create_dir_all(fixture.root.join("deeper")).expect("deeper");
    // Not `--quiet`: the line this control is about is the one `--quiet` suppresses.
    let created: Observed = add(&fixture, repo.as_path(), &[], "named", "../deeper/named");
    let line: String = stderr_of(&created);
    assert!(
        line.contains("work/{pending,claimed,done,failed}")
            && line.contains("the service's journal")
            && line.contains("queued")
            && !line.contains(REPAIRED_WORDS),
        "the line for work left behind names where its progress shows: {line}"
    );
    remove(&fixture);
}

/// What:
///  An add queues the relink record alone and no `prewarm` record.
/// Why:
///  The commit service copies no Cargo build folder for a new worktree,
///  so the work an add hands to its queue is the relink of the copied package state and nothing else.
///  The fixture's cargo answers `cargo metadata` with a build directory outside the worktree,
///  which is the state the old Cargo look record named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// add(repo); expect(kindsOfQueuedItemsFor(one)).toEqual(['relink']);
/// ```
#[test]
fn an_add_queues_only_the_relink_work_item() {
    let holder: Fixture = fixture("repair-add-queue-holder");
    let directory: PathBuf =
        crate::support_fixture_service_start::short_runtime_directory(&holder).join("fixture-root");
    std::fs::create_dir_all(directory.as_path()).expect("the fixture root parent");
    let fixture: Fixture = crate::support_fixture_directories::fixture_in(
        directory.as_path(),
        crate::support_fixture_directories::run_fixture_root().as_path(),
        "repair-add-queue",
    );
    let repo: PathBuf = repository_with_node_modules(&fixture);
    std::fs::write(
        repo.join("Cargo.toml"),
        b"[package]\nname = \"fixture\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
    )
    .expect("manifest");
    std::fs::create_dir_all(repo.join(".cargo").as_path()).expect("cargo config folder");
    let outside: PathBuf = fixture.root.join("outside-build");
    std::fs::write(
        repo.join(".cargo/config.toml"),
        format!("[build]\nbuild-dir = {:?}\n", outside.display().to_string()),
    )
    .expect("cargo config");
    git(
        &fixture,
        repo.as_path(),
        &["add", "--", ".cargo/config.toml", "Cargo.toml"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=manifest"],
    );
    let _pnpm: PathBuf = fake_pnpm(&fixture, 0);
    let outside_text: String = outside.display().to_string();
    executable(
        bin(&fixture).join("cargo").as_path(),
        format!(
            "#!/bin/sh\nif [ \"$1\" = \"metadata\" ]; then\n  here=$(pwd -P)\n  printf '{{\"packages\":[{{\"name\":\"tiny\"}}],\"workspace_root\":\"%s\",\"build_directory\":\"{outside_text}\",\"target_directory\":\"{outside_text}/target\"}}\\n' \"$here\"\nfi\nexit 0\n"
        )
        .as_bytes(),
    );
    add(&fixture, repo.as_path(), &[], "one", "../one");
    let worktree: PathBuf = fixture.root.join("one");
    let work: PathBuf =
        git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(
            repo.join(".git").as_path(),
        );
    let mut kinds: Vec<git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind> =
        Vec::new();
    for state in [
        "pending",
        "recovering",
        "claimed",
        "held",
        "blocked",
        "done",
        "failed",
    ] {
        let Ok(entries) = std::fs::read_dir(work.join(state)) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(text) = std::fs::read_to_string(entry.path()) else {
                continue;
            };
            let Ok(item) = git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem::decode(text.as_str()) else {
                continue;
            };
            if item.repository == worktree {
                kinds.push(item.kind);
            }
        }
    }
    assert_eq!(
        kinds,
        vec![git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::Relink],
        "the add queues the relink record and no prewarm record"
    );
    remove_settled(&fixture);
    remove(&holder);
}

/// The package whose build artifact the shared-target control builds,
/// and which a clean through the copied link would delete.
const SHARED_TARGET_PACKAGE: &str = "shared-target-demo";

/// The manifest of the fixture's one crate,
/// which is a workspace of its own.
/// Why:
///   The fixture root is the build folder's `tmp` directory,
///  which a container gate keeps inside the wrapper crate's own folder,
/// so a lone package manifest there has the wrapper crate above it;
///  Cargo then treats that crate as the fixture's workspace and refuses to build the fixture,
///  so the crate must be a workspace root wherever it is placed
///  (`doc/troubleshooting/cargo-fixture-crate-joins-the-wrapper-workspace.md`).
fn shared_target_manifest() -> String {
    return format!(
        "[package]\nname = \"{SHARED_TARGET_PACKAGE}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n"
    );
}

/// What:
///  A repository whose ignored `target` is a link to a directory elsewhere,
/// already built there.
/// Why:
///   That is a person's ordinary setup for sharing one build directory between checkouts,
///  and the copy of the ignored state copies the link rather than what it names.
///  The crate carries `shared_target_manifest`,
/// which makes it a workspace root of its own,
///  so the ambient folder it is created in never becomes its workspace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { repo, shared, artifact } = sharedTargetRepository(fixture);
/// ```
fn shared_target_repository(fixture: &Fixture) -> (PathBuf, PathBuf, PathBuf) {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    let shared: PathBuf = fixture.root.join("shared-target");
    std::fs::create_dir_all(shared.as_path()).expect("the shared build directory");
    std::fs::create_dir_all(repo.join("src")).expect("the crate's source directory");
    std::fs::write(repo.join(".gitignore"), b"/target\n").expect("gitignore");
    std::fs::write(repo.join("Cargo.toml"), shared_target_manifest()).expect("the manifest");
    std::fs::write(repo.join("src/main.rs"), b"fn main() {}\n").expect("the crate");
    crate::support::write_cargo_config(repo.as_path(), "{workspace-root}/target");
    git(
        fixture,
        repo.as_path(),
        &[
            "add",
            "--",
            ".gitignore",
            ".cargo/config.toml",
            "Cargo.toml",
            "src/main.rs",
        ],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=the shared target"],
    );
    std::os::unix::fs::symlink(shared.as_path(), repo.join("target"))
        .expect("the person's link to one build directory");
    // `run_tool` ends the control when the build fails, so the artifact below is the only thing checked here.
    let _built: String = run_tool(
        fixture,
        "cargo",
        repo.as_path(),
        &["build", "--offline", "--quiet"],
    );
    let artifact: PathBuf = shared.join("debug").join(SHARED_TARGET_PACKAGE);
    assert!(
        artifact.exists(),
        "the source's build artifact is there before the add: {}",
        artifact.display()
    );
    return (repo, shared, artifact);
}

/// What:
///  A copied `target` that is a link leaving the worktree is never cleaned,
///  so the checkout the link names keeps its build output.
/// Why:
///   The worktree's `cargo clean --package` would run through the link and delete the source's built artifacts,
/// which is a directory outside the worktree the repair serves.
/// The add still succeeds:
/// the worktree's own crates are cleaned only where a clean reaches nothing else.
#[test]
fn a_shared_target_a_link_carries_out_of_the_worktree_is_left_built() {
    let fixture: Fixture = fixture("repair-shared-target");
    if !prepare_cargo(
        &fixture,
        "a_shared_target_a_link_carries_out_of_the_worktree_is_left_built",
    ) {
        remove(&fixture);
        return;
    }
    let (repo, shared, artifact): (PathBuf, PathBuf, PathBuf) = shared_target_repository(&fixture);
    std::fs::create_dir_all(fixture.root.join("deeper")).expect("deeper");
    let created: Observed = add(
        &fixture,
        repo.as_path(),
        &["--quiet"],
        "linked",
        "../deeper/linked",
    );
    let worktree: PathBuf = fixture.root.join("deeper/linked");
    assert!(
        !stderr_of(&created).contains(PENDING_WORDS),
        "{}",
        stderr_of(&created)
    );
    assert!(
        std::fs::symlink_metadata(worktree.join("target"))
            .expect("the copied link")
            .file_type()
            .is_symlink(),
        "the copy carried the person's link"
    );
    assert!(
        artifact.exists(),
        "the source's build artifact was deleted through the copied link: {}",
        artifact.display()
    );
    // The control that proves this fixture is the hazard: the very clean the repair would have run, by hand in the
    //  worktree, deletes the source's artifact through the link.
    let _cleaned: String = run_tool(
        &fixture,
        "cargo",
        worktree.as_path(),
        &["clean", "--offline", "--package", SHARED_TARGET_PACKAGE],
    );
    assert!(
        !artifact.exists(),
        "a clean in the worktree reaches the source's build output through the copied link: {}",
        artifact.display()
    );
    assert!(
        shared.join("debug").is_dir(),
        "the shared build directory is the one the clean deleted from"
    );
}

/// What:
///  A copied `target` that is a link into somebody else's directory is left alone,
/// and its artifact survives an add whose source has no external build directory yet.
/// Why:
///   The audit of 2026-11-11 (`kimi-audit-alpha-12-package-repair-on-add-and-commit`) reproduced the opposite with the
/// real executable:
/// a crate built through a `target` symlink into a shared directory,
/// an external `build-dir` configured without building again,
/// and a wrapped add that deleted the shared artifact through the copied link.
/// `SPEC.md` ("Package-manager repair of a new worktree") and `README.md` promise such a target is left alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { artifact } = sharedTargetRepository(fixture); add(fixture, repo, ['--quiet'], 'linked', '../deeper/linked'); expect(existsSync(artifact)).toBe(true)
/// ```
#[test]
fn an_external_build_directory_never_cleans_through_a_linked_target() {
    let fixture: Fixture = fixture("repair-external-build-linked-target");
    if !prepare_cargo(
        &fixture,
        "an_external_build_directory_never_cleans_through_a_linked_target",
    ) {
        remove(&fixture);
        return;
    }
    let (repo, _shared, artifact): (PathBuf, PathBuf, PathBuf) = shared_target_repository(&fixture);
    // Build the shared target before enabling external intermediates: the source's external build directory is absent
    //  while its copied target link still holds a real artifact.
    let layout: String = format!(
        "{}/{{workspace-path-hash}}",
        fixture.root.join("cargo-build").display()
    );
    crate::support::write_cargo_config(repo.as_path(), layout.as_str());
    git(
        &fixture,
        repo.as_path(),
        &["add", "--", ".cargo/config.toml"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=external build dir"],
    );
    assert!(
        artifact.exists(),
        "positive control: the source artifact exists before the add"
    );
    std::fs::create_dir_all(fixture.root.join("deeper")).expect("deeper");
    let created: Observed = add(
        &fixture,
        repo.as_path(),
        &["--quiet"],
        "linked",
        "../deeper/linked",
    );
    let survived: bool = artifact.exists();
    let reported: String = stderr_of(&created);
    assert!(!reported.contains(PENDING_WORDS), "{reported}");
    remove(&fixture);
    assert!(
        survived,
        "the add's Cargo repair deleted the source artifact through the copied target link: {reported}"
    );
}

/// Cargo's default layout,
/// where the build state lives in `target/` and arrives with the copy.
#[test]
fn real_cargo_rebuilds_own_crates_with_the_default_layout() {
    cargo_control("repair-real-cargo-default", false);
}

/// The workspace member the committed lock lacks,
/// which Cargo's rewrite of that lock adds.
const LATE_MEMBER: &str = "extra";

/// What:
///  The bytes kept for each `Cargo.lock` a repair's clean displaced,
/// under the repository's Git directory.
/// Why:
///   The copies sit under a directory named by the lock's own path in hexadecimal,
/// whose names are split to fit a file system,
///  so the control reads them by walking rather than by rebuilding that name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keptLockCopies = (repo) => walk(join(repo, '.git', DISPLACED_DIRECTORY)).map(readFile);
/// ```
fn kept_lock_copies(repo: &Path) -> Vec<Vec<u8>> {
    let mut found: Vec<Vec<u8>> = Vec::new();
    let mut pending: Vec<PathBuf> = vec![
        repo.join(".git")
            .join(monochromatic_cargo_build_folder_copy::copying_a_build_folder::cargo_lock_names::DISPLACED_DIRECTORY),
    ];
    while let Some(directory) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(directory) else {
            continue;
        };
        for entry in entries.flatten() {
            let path: PathBuf = entry.path();
            if path.is_dir() {
                pending.push(path);
            } else if let Ok(bytes) = std::fs::read(path.as_path()) {
                found.push(bytes);
            }
        }
    }
    return found;
}

/// With real Cargo and a committed `Cargo.lock` that no longer matches a manifest (the state of several workspaces of this
///  repository),
/// the clean needs Cargo to resolve and Cargo would rewrite the lock;
/// the add must leave the tracked file as checked out,
/// so `git status` of the new worktree stays clean,
/// must keep the bytes that rewrite displaced,
/// and must not report a failure.
#[test]
fn real_cargo_leaves_a_stale_lockfile_as_checked_out() {
    let fixture: Fixture = fixture("repair-real-cargo-stale-lock");
    if !prepare_cargo(
        &fixture,
        "real_cargo_leaves_a_stale_lockfile_as_checked_out",
    ) {
        remove(&fixture);
        return;
    }
    let repo: PathBuf = cargo_repository(&fixture, false);
    // A new member that `app` now depends on, committed without regenerating the lock.
    std::fs::create_dir_all(repo.join(LATE_MEMBER).join("src")).expect("the late member");
    std::fs::write(
        repo.join(LATE_MEMBER).join("Cargo.toml"),
        format!("[package]\nname = \"{LATE_MEMBER}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n"),
    )
    .expect("the late member's manifest");
    std::fs::write(
        repo.join(LATE_MEMBER).join("src/lib.rs"),
        format!("pub const {}: u8 = 1;\n", LATE_MEMBER.to_uppercase()),
    )
    .expect("the late member's source");
    std::fs::write(
        repo.join("Cargo.toml"),
        format!("[workspace]\nmembers = [\"app\", \"lib\", \"{LATE_MEMBER}\"]\nresolver = \"3\"\n"),
    )
    .expect("workspace");
    let app: String = std::fs::read_to_string(repo.join("app/Cargo.toml")).expect("app manifest");
    std::fs::write(
        repo.join("app/Cargo.toml"),
        format!("{app}{LATE_MEMBER} = {{ path = \"../{LATE_MEMBER}\" }}\n"),
    )
    .expect("app manifest with the late member");
    git(
        &fixture,
        repo.as_path(),
        &["add", "--", "Cargo.toml", "app/Cargo.toml", LATE_MEMBER],
    );
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=a member the lock lacks"],
    );
    let before: Vec<u8> = std::fs::read(repo.join("Cargo.lock")).expect("lock");
    std::fs::create_dir_all(fixture.root.join("deeper")).expect("deeper");
    // A run may ask for the ending the gate of 2026-11-15T06:00-05:00 met: the filling's own clean ended by a signal from
    //  outside the runner's ceiling and quiet window, and the resolution after it refused.
    end_the_fills_clean(&fixture);
    let created: Observed = add(
        &fixture,
        repo.as_path(),
        &["--quiet"],
        "stale",
        "../deeper/stale",
    );
    let worktree: PathBuf = fixture.root.join("deeper/stale");
    assert!(
        !stderr_of(&created).contains(PENDING_WORDS),
        "{}",
        stderr_of(&created)
    );
    assert_eq!(
        std::fs::read(worktree.join("Cargo.lock")).expect("worktree lock"),
        before,
        "the worktree's lock was rewritten"
    );
    let status = git(&fixture, worktree.as_path(), &["status", "--porcelain"]);
    assert!(
        status.stdout.is_empty(),
        "the new worktree is dirty: {}",
        String::from_utf8_lossy(&status.stdout)
    );
    assert_eq!(
        std::fs::read(repo.join("Cargo.lock")).expect("source lock"),
        before,
        "the source's lock changed"
    );
    // A filling that did not run to its end displaced nothing, so a failure names the filling's own reason rather than an
    //  empty folder: at the gate of 2026-11-15T06:00-05:00 the machine ended this filling's clean and the control reported
    //  only that the bytes were not kept, which sent a reader after a clean that never took a byte.
    if let Some(said) = a_filling_that_did_not_run_to_its_end(
        &fixture,
        repo.join(".git").as_path(),
        worktree.as_path(),
    ) {
        panic!("{said}");
    }
    // The bytes the clean displaced are kept rather than dropped: they are the only record of what stood in the worktree,
    // and nothing read after a clean can tell Cargo's rewrite from a newer write of the person's
    // (`package_repair_cargo_lock.rs`).
    let kept: Vec<Vec<u8>> = kept_lock_copies(repo.as_path());
    assert_eq!(
        kept.len(),
        1,
        "the bytes the clean displaced were not kept: {kept:?}"
    );
    let written: &[u8] = kept[0].as_slice();
    assert_ne!(
        written,
        before.as_slice(),
        "the kept copy is the checked-out lock itself, so no rewrite was kept"
    );
    let late_member_line: String = format!("name = \"{LATE_MEMBER}\"");
    assert!(
        String::from_utf8_lossy(written).contains(late_member_line.as_str()),
        "the kept copy is not the lock the clean wrote: {}",
        String::from_utf8_lossy(written)
    );
    remove(&fixture);
}

/// The words of the line an add prints for work it handed over and did not do itself.
const HANDED_OVER_WORDS: &str = "because the commit service runs it after this command returns";

/// The words of the line an add prints for a relink it made at the new location itself.
const RELINKED_HERE_WORDS: &str = "work at its new location";

/// What a stand-in commit service does after it greets a connection.
#[derive(Clone, Copy)]
enum StandInBehavior {
    /// It greets and reads nothing of the wake.
    GreetsOnly,
    /// It reads the wake line,
    /// claims the record,
    /// closes the connection and stops answering.
    ClaimsThenEnds,
    /// It reads the wake line and closes without claiming the record,
    /// as a service busy with earlier work does past the greeting wait.
    LeavesTheRecordQueued,
}

/// A stand-in service that greets every connection at `address`,
/// in a thread of its own so the control can run the add while it holds the connection.
struct StandIn {
    /// Raised to end the accept loop.
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// The accept loop.
    thread: std::thread::JoinHandle<()>,
}

impl StandIn {
    /// Stop the stand-in and wait,
    /// bounded,
    /// for its thread.
    fn finish(self) {
        self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
        let until: std::time::Instant = std::time::Instant::now() + Duration::from_secs(5);
        while !self.thread.is_finished() && std::time::Instant::now() < until {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(
            self.thread.is_finished(),
            "the stand-in service did not end within its bound"
        );
    }
}

/// What:
///  A stand-in service at the wrapper's own address for `repo` under `runtime`.
/// Why:
///   A control must make the wrapper meet a service that greets and then reads nothing,
///  or reads the line and ends without relinking,
///  without needing a loaded host to make a real service do either.
fn stand_in_at(
    runtime: &Path,
    repo: &Path,
    behavior: StandInBehavior,
) -> StandIn {
    use std::io::{
        BufRead,
        Write,
    };
    use std::os::linux::net::SocketAddrExt;
    use std::os::unix::net::{
        SocketAddr,
        UnixListener,
    };
    let instance: String = git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of(repo.join(".git").as_path());
    let address: git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind =
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_of_a_worktree::socket_address_of(runtime, instance.as_str());
    let listener: UnixListener = match &address {
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind::Path(path) => {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).expect("the socket's folder");
            }
            UnixListener::bind(path).expect("the stand-in binds the wrapper's address")
        }
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind::Abstract(name) => {
            let socket: SocketAddr = SocketAddr::from_abstract_name(name.as_bytes()).expect("a name");
            UnixListener::bind_addr(&socket).expect("the stand-in binds the wrapper's address")
        }
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind::Inherited => panic!("the wrapper's address has a name"),
    };
    listener
        .set_nonblocking(true)
        .expect("a non-blocking listener");
    let stop: std::sync::Arc<std::sync::atomic::AtomicBool> =
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let flag: std::sync::Arc<std::sync::atomic::AtomicBool> = std::sync::Arc::clone(&stop);
    let thread: std::thread::JoinHandle<()> = std::thread::spawn(move || {
        use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_service_messages::encode_service;
        use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
            PROTOCOL_VERSION,
            RELEASE,
            ServiceMessage,
        };
        let mut welcome: String = encode_service(&ServiceMessage::Welcome {
            version: PROTOCOL_VERSION,
            release: Some(String::from(RELEASE)),
        });
        welcome.push('\n');
        let ended: std::sync::Arc<std::sync::atomic::AtomicBool> =
            std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let dropped: std::sync::Arc<std::sync::atomic::AtomicBool> =
            std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let handlers: std::sync::Arc<std::sync::Mutex<Vec<std::thread::JoinHandle<()>>>> =
            std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut bound_listener: Option<UnixListener> = Some(listener);
        while !flag.load(std::sync::atomic::Ordering::SeqCst)
            && !ended.load(std::sync::atomic::Ordering::SeqCst)
        {
            let Ok((accepted, _)) = bound_listener
                .as_ref()
                .expect("the stand-in's listener")
                .accept()
            else {
                std::thread::sleep(Duration::from_millis(5));
                continue;
            };
            let greeting_of_connection: String = welcome.clone();
            let stop_for_handler: std::sync::Arc<std::sync::atomic::AtomicBool> =
                std::sync::Arc::clone(&flag);
            let ended_at_handler: std::sync::Arc<std::sync::atomic::AtomicBool> =
                std::sync::Arc::clone(&ended);
            let dropped_from_handler: std::sync::Arc<std::sync::atomic::AtomicBool> =
                std::sync::Arc::clone(&dropped);
            let handler: std::thread::JoinHandle<()> = std::thread::spawn(move || {
                let mut stream = accepted;
                stream.set_nonblocking(false).expect("blocking");
                stream.set_read_timeout(Some(Duration::from_secs(20))).ok();
                let _sent = Write::write_all(&mut stream, greeting_of_connection.as_bytes());
                match behavior {
                    StandInBehavior::GreetsOnly => {
                        // Held open and never read, which is what a service inside a stopped read leaves the client to find.
                        let until: std::time::Instant =
                            std::time::Instant::now() + Duration::from_secs(30);
                        while !stop_for_handler.load(std::sync::atomic::Ordering::SeqCst)
                            && std::time::Instant::now() < until
                        {
                            std::thread::sleep(Duration::from_millis(5));
                        }
                        let _ = stream.shutdown(std::net::Shutdown::Both);
                    }
                    StandInBehavior::ClaimsThenEnds => {
                        let mut raw: String = String::new();
                        let _read = std::io::BufReader::new(&mut stream).read_line(&mut raw);
                        let line: String = raw.trim_end().to_string();
                        if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(line.as_str())
                            && let Some(git_dir) =
                                parsed.get("gitDir").and_then(serde_json::Value::as_str)
                        {
                            let work: PathBuf = git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(Path::new(git_dir));
                            let _claimed = git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::claim_next_of(
                                work.as_path(),
                                &git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime::read(),
                                &[git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::Relink],
                            );
                        }
                        // The service ends: its listener is gone before the connection closes, so a client that asks
                        // whether the service still holds the address sees it gone.
                        ended_at_handler.store(true, std::sync::atomic::Ordering::SeqCst);
                        let until: std::time::Instant =
                            std::time::Instant::now() + Duration::from_secs(5);
                        while !dropped_from_handler.load(std::sync::atomic::Ordering::SeqCst)
                            && std::time::Instant::now() < until
                        {
                            std::thread::sleep(Duration::from_millis(1));
                        }
                        let _ = stream.shutdown(std::net::Shutdown::Both);
                    }
                    StandInBehavior::LeavesTheRecordQueued => {
                        let mut raw: String = String::new();
                        let _read = std::io::BufReader::new(&mut stream).read_line(&mut raw);
                    }
                }
            });
            handlers
                .lock()
                .expect("the stand-in's handlers")
                .push(handler);
        }
        drop(bound_listener.take());
        dropped.store(true, std::sync::atomic::Ordering::SeqCst);
        let taken: Vec<std::thread::JoinHandle<()>> = handlers
            .lock()
            .expect("the stand-in's handlers")
            .drain(..)
            .collect();
        for handler in taken {
            let _joined = handler.join();
        }
    });
    return StandIn {
        stop,
        thread,
    };
}

/// What:
///  Add a worktree through the built wrapper with a stand-in service at its address that greets and reads nothing,
///  and ask what the add did with the relink it had to hand over.
fn add_while_the_service_does(
    name: &str,
    behavior: StandInBehavior,
) -> (Observed, Vec<String>, Fixture) {
    let fixture: Fixture = fixture(name);
    let repo: PathBuf = repository_with_node_modules(&fixture);
    let record: PathBuf = fake_pnpm(&fixture, 0);
    let runtime: PathBuf = crate::support_fixture_service_start::short_runtime_directory(&fixture);
    let stand_in: StandIn = stand_in_at(runtime.as_path(), repo.as_path(), behavior);
    let mut command: Command = wrapped(&fixture);
    command
        .env("XDG_RUNTIME_DIR", runtime.as_path())
        .current_dir(repo.as_path())
        .args(["worktree", "add", "-b", "one", "../one"]);
    let created: Observed = observe_without_waiting_for_the_after_commit_work(&mut command, b"");
    stand_in.finish();
    return (created, recorded(record.as_path()), fixture);
}

/// What:
///  A wake the service never read leaves the relink to the add,
///  which relinks the worktree itself and says so.
/// Why:
///   The record is durable,
///  so nothing is lost either way;
///  what the person was promised is that the links work at the new location before their next command there,
///  and a wake the service did not read is no promise of that.
#[test]
fn a_wake_the_service_never_read_answers_with_the_add_relinking_the_worktree_itself() {
    let (created, ran, fixture) =
        add_while_the_service_does("wake-not-read-relink", StandInBehavior::GreetsOnly);
    let printed: String = stderr_of(&created);
    assert_eq!(created.code, Some(0), "{printed}");
    assert!(
        !printed.contains(HANDED_OVER_WORDS),
        "the add may not say the commit service relinks a worktree no service was told about:\n{printed}"
    );
    assert!(
        printed.contains("so this command relinks it here"),
        "the add says in one line what it is doing:\n{printed}"
    );
    assert_eq!(
        ran.len(),
        1,
        "the add relinked the worktree itself, so pnpm ran once here: {ran:?}\n{printed}"
    );
    assert!(
        ran[0].ends_with(format!("| {}", fixture.root.join("one").display()).as_str()),
        "and it ran in the new worktree: {ran:?}"
    );
    assert!(
        printed.contains(RELINKED_HERE_WORDS),
        "the add says the relink was made at its new location:\n{printed}"
    );
    remove_settled(&fixture);
}

/// What:
///  A service that reads the wake line and ends without relinking took nothing,
///  so the add relinks the worktree itself.
/// Why:
///   The same fault for the person as a wake nothing read:
///  the add returned with links naming the source and a record no service will run.
#[test]
fn a_service_that_reads_the_wake_and_ends_without_relinking_answers_with_the_add_relinking_the_worktree_itself()
 {
    let (created, ran, fixture) =
        add_while_the_service_does("wake-read-then-ended", StandInBehavior::ClaimsThenEnds);
    let printed: String = stderr_of(&created);
    assert_eq!(created.code, Some(0), "{printed}");
    assert!(
        !printed.contains(HANDED_OVER_WORDS),
        "the add may not promise a relink the service did not take:\n{printed}"
    );
    assert!(
        printed.contains("so this command relinks it here"),
        "the add says in one line what it is doing:\n{printed}"
    );
    assert_eq!(
        ran.len(),
        1,
        "the add relinked the worktree itself, so pnpm ran once here: {ran:?}\n{printed}"
    );
    assert!(
        ran[0].ends_with(format!("| {}", fixture.root.join("one").display()).as_str()),
        "and it ran in the new worktree: {ran:?}"
    );
    assert!(
        printed.contains(RELINKED_HERE_WORDS),
        "the add says the relink was made at its new location:\n{printed}"
    );
    remove_settled(&fixture);
}

/// What:
///  A worktree whose relink is running in the real commit service
///  and whose Cargo workspaces build outside it,
///  has its look handed over at once and is filled when the relink ends.
/// Why:
///  This is the shape measured on 2026-12-29:
///  the service holds the relink claim,
///  the look record cannot be claimed until the relink ends,
///  and the add must say handed over without making the look itself.
///  The pnpm stand-in holds the relink open until the control lets it go,
///  so the order is the control's and not a duration's.
#[test]
fn cargo_look_behind_a_live_service_relink_is_handed_over_and_filled_after_it() {
    // What: a fixture root outside the wrapper's own package folder.
    // Why: the release gate keeps its fixtures under the package target, where a Cargo.toml stands above every
    //  worktree and the add settles every group before the answer instead of handing the look over.
    let holder: Fixture = fixture("cargo-look-behind-live-service-relink-holder");
    let directory: PathBuf =
        crate::support_fixture_service_start::short_runtime_directory(&holder).join("fixture-root");
    std::fs::create_dir_all(directory.as_path()).expect("the fixture root parent");
    let fixture: Fixture = crate::support_fixture_directories::fixture_in(
        directory.as_path(),
        crate::support_fixture_directories::run_fixture_root().as_path(),
        "cargo-look-behind-live-service-relink",
    );
    let repo: PathBuf = repository_with_node_modules(&fixture);
    for name in ["pkg-a", "pkg-b"] {
        let package: PathBuf = repo.join(name);
        std::fs::create_dir_all(package.as_path()).expect("a package directory");
        std::fs::write(
            package.join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n"),
        )
        .expect("a manifest");
        let built: PathBuf = fixture.root.join("source-build").join(name);
        std::fs::create_dir_all(built.join("debug").as_path()).expect("the source build state");
        std::fs::write(built.join("debug/artifact"), b"built\n").expect("the source artifact");
    }
    std::fs::create_dir_all(fixture.root.join("outside-build").as_path())
        .expect("the outside build parent");
    std::fs::create_dir_all(repo.join(".cargo").as_path()).expect("the Cargo configuration");
    std::fs::write(
        repo.join(".cargo/config.toml"),
        format!(
            "[build]\nbuild-dir = {:?}\n",
            fixture.root.join("outside-build").display().to_string()
        ),
    )
    .expect("the Cargo configuration");
    git(
        &fixture,
        repo.as_path(),
        &[
            "add",
            "--",
            ".cargo/config.toml",
            "pkg-a/Cargo.toml",
            "pkg-b/Cargo.toml",
        ],
    );
    git(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=two workspaces with an outside build",
        ],
    );
    let started: PathBuf = fixture.root.join("pnpm-started");
    let release: PathBuf = fixture.root.join("pnpm-release");
    let pnpm_record: PathBuf = fixture.root.join("pnpm-record");
    executable(
        bin(&fixture).join("pnpm").as_path(),
        format!(
            "#!/bin/sh\nprintf '%s | %s\\n' \"$*\" \"$(pwd -P)\" >> '{}'\n: > '{}'\nn=0\nwhile [ ! -e '{}' ] && [ $n -lt 1200 ]; do sleep 0.05; n=$((n+1)); done\nexit 0\n",
            pnpm_record.display(),
            started.display(),
            release.display(),
        )
        .as_bytes(),
    );
    let cargo_calls: PathBuf = fixture.root.join("cargo-calls");
    let source_build: PathBuf = fixture.root.join("source-build");
    let outside_build: PathBuf = fixture.root.join("outside-build");
    executable(
        bin(&fixture).join("cargo").as_path(),
        format!(
            "#!/bin/sh\nprintf '%s | %s\\n' \"$*\" \"$(pwd -P)\" >> '{}'\ncase \"$1\" in\n  metadata)\n    here=$(pwd -P)\n    case \"$here\" in\n      '{repo}'/*) base='{source_build}' ;;\n      *) base='{outside_build}' ;;\n    esac\n    build=\"$base/$(basename \"$here\")\"\n    printf '{{\"packages\":[{{\"name\":\"tiny\"}}],\"workspace_root\":\"%s\",\"build_directory\":\"%s\",\"target_directory\":\"%s/target\"}}\\n' \"$here\" \"$build\" \"$here\"\n    ;;\nesac\nexit 0\n",
            cargo_calls.display(),
            repo = repo.display(),
            source_build = source_build.display(),
            outside_build = outside_build.display(),
        )
        .as_bytes(),
    );
    let created: Observed = add_without_waiting_for_the_after_commit_work(
        &fixture,
        repo.as_path(),
        &[],
        "one",
        "../one",
    );
    let printed: String = stderr_of(&created);
    assert_eq!(created.code, Some(0), "{printed}");
    let work: PathBuf =
        git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(
            repo.join(".git").as_path(),
        );
    let look_id: String = std::fs::read_dir(work.join("pending").as_path())
        .expect("the pending folder")
        .flatten()
        .map(|entry| {
            return entry.file_name().to_string_lossy().into_owned();
        })
        .find(|name| return name.starts_with("prewarm-"))
        .expect("the look record stays pending while the relink is claimed");
    assert!(
        printed.contains("Cargo handed the look"),
        "the add says the look was handed over:\n{printed}"
    );
    assert!(
        printed.contains(look_id.as_str()),
        "the add's line names the look record {look_id}:\n{printed}"
    );
    let claimed: Vec<String> = std::fs::read_dir(work.join("claimed").as_path())
        .expect("the claimed folder")
        .flatten()
        .map(|entry| {
            return entry.file_name().to_string_lossy().into_owned();
        })
        .collect();
    assert!(
        claimed
            .iter()
            .any(|name| return name.starts_with("relink-")),
        "the real service holds the relink claim while the look stays pending: {claimed:?}"
    );
    let recorded: String = std::fs::read_to_string(cargo_calls.as_path()).unwrap_or_default();
    let before: usize = recorded
        .lines()
        .filter(|line| return line.starts_with("metadata "))
        .count();
    assert_eq!(
        before, 1,
        "the add makes only the probe question and no look of its own: {recorded}"
    );
    let until: std::time::Instant = std::time::Instant::now() + SERVICE_WORK_PATIENCE;
    while !started.exists() && std::time::Instant::now() < until {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(
        started.exists(),
        "the service claimed the relink and its pnpm runs while the add answers"
    );
    std::fs::write(release.as_path(), b"go").expect("release the relink");
    settle_service_work(repo.as_path());
    for name in ["pkg-a", "pkg-b"] {
        assert!(
            fixture
                .root
                .join("outside-build")
                .join(name)
                .join("debug/artifact")
                .exists(),
            "the service filled the build directory of {name}"
        );
    }
    let settled: Vec<String> = std::fs::read_dir(work.join("done").as_path())
        .expect("the done folder")
        .flatten()
        .map(|entry| {
            return entry.file_name().to_string_lossy().into_owned();
        })
        .collect();
    assert!(
        settled.iter().any(|name| return name == look_id.as_str()),
        "the look record settles done after the relink: {settled:?}"
    );
    remove_settled(&fixture);
    remove(&holder);
}
