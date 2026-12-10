//! What:
//!  What a fresh commit service's first commit costs beside the later commits of that same service,
//!  read from the two records the wrapper and the service already write,
//!  and the two index-lock markers the service makes ahead:
//!  where they stand after a commit,
//!  who removes them when the service ends,
//!  and who removes the ones a killed service left.
//! Why:
//!  Issue 6438's entry 5 records two observations about the commit service,
//!  and no run measured either:
//!  a fresh service's first commit took 283 to 1,829 ms where later commits take 40 to 70 ms,
//!  and two prestaged marker files stand in a repository after a commit until the next service start.
//!  The figures are the service's own `answered` line and the wrapper's timing record,
//!  joined on the request identity,
//!  so nothing here is a stopwatch over a person's command.
//!  Every service this file starts is the fixture's own,
//!  started by the fixture's first wrapped command as the user manager starts one at a first connection
//!  (`binary_support_fixture_service.rs`),
//!  never this account's manager.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const service = fixtureService(fixture); await commit(); const line = answeredLine(fixture.serviceLog);
//! ```

use super::service_landing_selection::base_repository;
use super::support::{
    bounded_for,
    wrapper_first_path,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::{
    Fixture,
    ServiceEnd,
    settle_the_service_log,
    wait_for_the_service_to_end,
};
use crate::support_fixture_service_log::SERVICE_LOG_FILE;
use crate::support_fixture_service_start::restart_ended_services;
use crate::support_observation::observe;
use git_policy_cli::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::commit_timing::TIMING_FILE;
use git_policy_cli::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::finding_and_reading_the_settings_file::CONFIG_FILE_NAME;
use git_policy_cli::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::marker_of_the_next_batch::MARKERS_MADE_AHEAD;
use git_policy_cli::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::staging_files_of_the_lock::STAGED_INFIX;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;
use std::time::{
    Duration,
    Instant,
};

/// What:
///  How many services one measurement starts,
///  and so how many first commits it compares against later ones,
///  and how many commits each of them lands:
///  the first is the measured arm and the two after it are the control arm.
/// Why:
///  A ratio here is the first commit of one service against that service's own later commits,
///  so the two arms share the round's host load,
///  its repository and its fixture home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROUNDS = 5; const COMMITS_IN_A_ROUND = 3;
/// ```
const ROUNDS: usize = 5;
const COMMITS_IN_A_ROUND: usize = 3;

/// The wall-clock bound of one wrapped commit,
/// in seconds,
/// far above the 120 a control of an ordinary commit uses:
/// this host's disk is under other sessions' load while a measurement runs,
/// and the first commit of a fixture pays a cold page cache on top of it.
/// It is not the shared backstop,
/// because a commit's work happens in the service,
/// outside the command's process tree,
/// which that backstop's monitor reads as a tree that waits.
const COMMIT_BOUND_SECONDS: &str = "900";

/// How long a control waits for something the service or the wrapper does before it fails,
/// so a host that wakes a thread late spends this window and not the control's meaning.
const PATIENCE: Duration = Duration::from_secs(300);

/// The pause between two looks at a file the service writes from another thread.
const LOOK_PAUSE: Duration = Duration::from_millis(10);

/// What:
///  The figures this measurement reads from the service's `answered` line,
///  each a whole number of milliseconds the line states under that name.
/// Why:
///  The line is the service's own record of a landing (`service_timing_records.rs`),
///  and these are the phases a first commit could spend its difference in:
///  the arrival and the queue,
///  the lock wait and its parts,
///  the landing's own phases,
///  the reads it names one by one,
///  the answer and the whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_FIGURES = ['read_ms', 'queued_ms', 'settle_ms', 'lock_wait_ms', ...];
/// ```
const SERVICE_FIGURES: &[&str] = &[
    "read_ms",
    "queued_ms",
    "settle_ms",
    "lock_wait_ms",
    "lock_stage_ms",
    "lock_place_ms",
    "lock_setup_ms",
    "lock_after_ms",
    "lock_hold_ms",
    "reads_ms",
    "objects_ms",
    "journal_ms",
    "ref_ms",
    "index_update_ms",
    "landing_ms",
    "answer_ms",
    "total_ms",
    "reads_config_ms",
    "reads_branch_ms",
    "reads_parents_ms",
    "reads_changed_ms",
    "reads_content_ms",
    "reads_witness_ms",
    "reads_conclusion_ms",
    "reads_owed_ms",
    "reads_follow_ms",
    "syncs_waited",
    "syncs_queued",
    "sync_held_ms",
];

/// What:
///  The figures this measurement reads from the wrapper's timing record,
///  each a whole number of milliseconds the record states under that name.
/// Why:
///  The record is the command's own account of itself (`commit_timing_record_line.rs`),
///  and these are the steps around a first answer that the service's line cannot see:
///  reaching a service,
///  the tries and the wait for a manager to start one,
///  the wait for the answer,
///  and the closing work after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WRAPPER_FIGURES = ['totalMs', 'routeMs', 'prepareMs', 'buildMs', 'submitMs', 'reachMs', ...];
/// ```
const WRAPPER_FIGURES: &[&str] = &[
    "totalMs",
    "routeMs",
    "prepareMs",
    "buildMs",
    "provisionMs",
    "submitMs",
    "reachMs",
    "connectTries",
    "refusedConnects",
    "startWaitMs",
    "answerWaitMs",
    "afterLandingMs",
    "gateMs",
    "handoffMs",
    "closingMs",
    "otherMs",
    "scratchRemovalMs",
    "stderrMs",
];

/// What:
///  One commit as the two records state it,
///  with the time the fixture spent starting the service before the command ran.
/// Why:
///  The two records join on the request identity,
///  and the time the fixture spent before the command is the whole of what a person's first commit
///  waits for the user manager to start the program,
///  which neither record holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Measured = { round: number; place: number; serviceStartMs: number; line: string; record: object };
/// ```
struct Measured {
    /// Which fresh service landed it,
    /// from one.
    round: usize,
    /// Its place among that service's commits,
    /// from one.
    place: usize,
    /// The whole milliseconds the fixture spent before this command ran,
    /// which holds its start of the service.
    service_start_ms: u128,
    /// The service's `answered` line for it.
    line: String,
    /// The wrapper's timing record for it.
    record: serde_json::Value,
}

/// The whole milliseconds a ` key=<digits>` word of a service line states.
fn ms_of(
    line: &str,
    key: &str,
) -> u64 {
    let marker: String = format!(" {key}=");
    let from: usize = line
        .find(marker.as_str())
        .unwrap_or_else(|| panic!("no {key} in {line}"))
        + marker.len();
    let digits: String = line[from..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    return digits
        .parse::<u64>()
        .unwrap_or_else(|_| panic!("no number for {key} in {line}"));
}

/// The words a ` key=<word>` word of a service line states.
fn word_of(
    line: &str,
    key: &str,
) -> String {
    let marker: String = format!(" {key}=");
    let from: usize = line
        .find(marker.as_str())
        .unwrap_or_else(|| panic!("no {key} in {line}"))
        + marker.len();
    return line[from..]
        .chars()
        .take_while(|character| {
            return !character.is_whitespace();
        })
        .collect();
}

/// The request identity a service line names,
/// without the quotes the line writes it in.
fn request_of(line: &str) -> String {
    return word_of(line, "request").trim_matches('"').to_string();
}

/// A number field of a wrapper timing record.
fn number(
    record: &serde_json::Value,
    name: &str,
) -> u64 {
    return record[name]
        .as_u64()
        .unwrap_or_else(|| panic!("no number {name} in {record}"));
}

/// The answered lines of the fixture's service log,
/// in the order the services wrote them.
fn answered_lines(log: &Path) -> Vec<String> {
    let text: String = std::fs::read_to_string(log).unwrap_or_default();
    let prefix: String = format!(
        "{}answered ",
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_line_text::LOG_PREFIX
    );
    return text
        .lines()
        .filter(|line| {
            return line.starts_with(prefix.as_str());
        })
        .map(str::to_string)
        .collect();
}

/// Waits,
/// bounded,
/// for the service log to hold `wanted` answered lines,
/// and answers them all.
/// Why a wait and not a read:
///  the log is a file a copy thread of the fixture writes,
///  so the line a commit produced arrives a moment after the commit's own answer.
fn wait_for_answered_lines(
    log: &Path,
    wanted: usize,
    bound: Duration,
) -> Vec<String> {
    let began: Instant = Instant::now();
    loop {
        let found: Vec<String> = answered_lines(log);
        if found.len() >= wanted {
            return found;
        }
        assert!(
            began.elapsed() < bound,
            "the service wrote {} of {wanted} answered lines within {bound:?}: {found:?}",
            found.len()
        );
        std::thread::sleep(LOOK_PAUSE);
    }
}

/// The records of the repository's timing file,
/// parsed,
/// in the order the wrapper wrote them.
fn timing_records(repo: &Path) -> Vec<serde_json::Value> {
    let text: String =
        std::fs::read_to_string(repo.join(".git").join(TIMING_FILE)).unwrap_or_default();
    return text
        .lines()
        .filter(|line| {
            return !line.trim().is_empty();
        })
        .map(|line| {
            return serde_json::from_str(line).expect("a JSON line");
        })
        .collect();
}

/// What:
///  The names of the markers a service has made ahead and left in the Git directory.
/// Why:
///   A marker's file is the lock's own name with `STAGED_INFIX` and this process,
///  the batch and a token after it (`staged_path_for`),
///  so a name that begins with the lock's name and that infix is one of them,
///  and the count of them is the whole of what the design bounds at `MARKERS_MADE_AHEAD`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const markers = (gitDir: string) => readdir(gitDir).filter(n => n.startsWith(`index.lock${STAGED_INFIX}`)).sort();
/// ```
fn markers(repo: &Path) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    let prefix: String = format!("index.lock{STAGED_INFIX}");
    let Ok(entries) = std::fs::read_dir(repo.join(".git")) else {
        return names;
    };
    for entry in entries.flatten() {
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with(prefix.as_str()) {
            names.push(name);
        }
    }
    names.sort();
    return names;
}

/// Waits,
/// bounded,
/// for `wanted` markers to stand in the Git directory,
/// and answers them.
/// Why a wait and not a read:
///  the landing starts a marker's making on the service's background pool while it moves the branch,
///  so the file appears a moment after the commit's own answer.
fn wait_for_markers(
    repo: &Path,
    wanted: usize,
    bound: Duration,
) -> Vec<String> {
    let began: Instant = Instant::now();
    loop {
        let found: Vec<String> = markers(repo);
        if found.len() >= wanted {
            return found;
        }
        assert!(
            began.elapsed() < bound,
            "{} of {wanted} markers stand in {} within {bound:?}: {found:?}",
            found.len(),
            repo.display()
        );
        std::thread::sleep(LOOK_PAUSE);
    }
}

/// Waits,
/// bounded,
/// until none of `gone` stands in the Git directory any more,
/// and answers every marker that does.
/// Why it names the markers and not the count:
///  the service that lands the next commit makes markers of its own,
///  so a count of zero is not what the removal of a killed service's markers leaves.
fn wait_until_markers_are_gone(
    repo: &Path,
    gone: &[String],
    bound: Duration,
) -> Vec<String> {
    let began: Instant = Instant::now();
    loop {
        let found: Vec<String> = markers(repo);
        let left: Vec<String> = found
            .iter()
            .filter(|name| {
                return gone.contains(name);
            })
            .cloned()
            .collect();
        if left.is_empty() {
            return found;
        }
        assert!(
            began.elapsed() < bound,
            "{} of a killed service's markers still stand in {} within {bound:?}: {left:?}",
            left.len(),
            repo.display()
        );
        std::thread::sleep(LOOK_PAUSE);
    }
}

/// What:
///  Ends the fixture's service and waits for the copies of its stream to end,
///  so the round that follows meets a service that has served nothing.
/// Why:
///   The fixture has no manager,
///  so nothing starts a service but the fixture's own `serve`,
///  which starts none while it holds a child for that worktree (`forget_ended` is the restart).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const endTheService = (f: Fixture) => { f.service.stopAll(); await f.serviceLogCopiesEnded(); };
/// ```
fn end_the_service(fixture: &Fixture) {
    {
        let service = fixture.service.lock().expect("the fixture's service lock");
        if let Some(services) = service.as_ref() {
            services.stop_all();
        }
    }
    assert!(
        settle_the_service_log(fixture, PATIENCE),
        "the copies of the service's stream did not end within {PATIENCE:?}"
    );
}

/// What:
///  The wrapped commit of `a.txt` that this measurement runs,
///  its message the same in every arm so nothing the person writes decides a figure.
/// Why:
///  A commit of one named path is the shape every control of this target commits,
///  and it is what a person's own commit is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const command = boundedCommit(fixture, repo, ['commit', '--quiet', '--message=measurement', '--', 'a.txt']);
/// ```
fn commit_command(
    fixture: &Fixture,
    repo: &Path,
    round: usize,
    place: usize,
) -> Command {
    std::fs::write(
        repo.join("a.txt"),
        format!("round {round} commit {place} by {}\n", std::process::id()),
    )
    .expect("a.txt");
    let mut command: Command = bounded_for(
        fixture,
        fixture.root.join("bin/git").as_path(),
        wrapper_first_path(fixture).as_os_str(),
        COMMIT_BOUND_SECONDS,
    );
    command
        .current_dir(repo)
        .args(["commit", "--quiet", "--message=measurement", "--", "a.txt"]);
    return command;
}

/// The middle of a list of figures,
/// the mean of the two middle ones when the list holds an even number.
fn median(figures: &[u64]) -> f64 {
    let mut sorted: Vec<u64> = figures.to_vec();
    sorted.sort_unstable();
    let middle: usize = sorted.len() / 2;
    if sorted.len() % 2 == 0 {
        return (sorted[middle - 1] as f64 + sorted[middle] as f64) / 2.0;
    }
    return sorted[middle] as f64;
}

/// What the host was under while a measurement ran,
/// so a reader can tell a figure this host's disk made from one the service made.
fn host_pressure() -> String {
    let load: String = std::fs::read_to_string("/proc/loadavg")
        .unwrap_or_default()
        .trim()
        .to_string();
    let io: String = std::fs::read_to_string("/proc/pressure/io")
        .unwrap_or_default()
        .trim()
        .replace('\n', " ");
    return format!("loadavg={load} io={io}");
}

/// What:
///  The service's own figure for starting:
///  the milliseconds between the `started` line and the `ready` line of the `nth` service this fixture's log holds,
///  or `None` when the log holds fewer than `nth` of each.
/// Why:
///   The fixture starts the service before a command runs,
///  so the wrapper's record cannot hold the program's own start,
///  and the service writes those two edges itself (`service_timing_life_lines.rs`).
///  What stays outside every figure is the unit and the manager's own start of it,
///  which a fixture has no manager to make.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const programStartMs = (log: string, nth: number) => { const s = stamped('started'); const r = stamped('ready'); return r[nth-1] - s[nth-1]; };
/// ```
fn program_start_ms(
    log: &Path,
    nth: usize,
) -> Option<u128> {
    let text: String = std::fs::read_to_string(log).unwrap_or_default();
    let stamps = |word: &str| -> Vec<u128> {
        let prefix: String = format!(
            "{}{word}",
            git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_line_text::LOG_PREFIX
        );
        return text
            .lines()
            .filter(|line| {
                return line.starts_with(prefix.as_str());
            })
            .filter_map(|line| {
                let at: usize = line.find(" at_ms=")? + " at_ms=".len();
                return line[at..].trim().parse::<u128>().ok();
            })
            .collect();
    };
    let started: Vec<u128> = stamps("started");
    let ready: Vec<u128> = stamps("ready");
    let begun: Option<&u128> = started.get(nth.checked_sub(1)?);
    let serving: Option<&u128> = ready.get(nth.checked_sub(1)?);
    return serving?.checked_sub(*begun?);
}

/// What:
///  Writes the whole ledger of one measurement,
///  every figure of both records,
///  the phases of each arm,
///  and the ratio of a first commit to the later commits of its own service,
///  to `ledger.md` in the fixture root,
///  and prints the same lines.
/// Why the file as well as the output:
///  a run's captured standard output can be cut short,
///  and a figure a report quotes has to be one a reader can check,
///  so the ledger is a file this control's own fixture holds and the report's figures are copied from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ledger = (rows) => { writeFileSync(join(fixture.root, 'ledger.md'), rows.join('\n')); rows.forEach(l => console.log(l)); };
/// ```
fn write_the_ledger(
    fixture: &Fixture,
    log: &Path,
    measured: &[Measured],
) {
    let mut lines: Vec<String> = Vec::new();
    lines.push(format!(
        "# A fresh service's commits\n\nhost before: {}",
        host_pressure()
    ));
    for round in 1..=ROUNDS {
        // A round whose two lines the log does not hold is said to be unreadable rather than left out.
        let started_to_ready: String = match program_start_ms(log, round) {
            Some(found) => found.to_string(),
            None => String::from("an unreadable"),
        };
        lines.push(format!(
            "- round {round}: the program started and was ready {started_to_ready} ms after its own `started` line"
        ));
    }
    for one in measured {
        lines.push(format!(
            "- round {} commit {}: service start {} ms, wrapper total {} ms (prepare {}, build {}, submit {}), reach {}, connect tries {}, start wait {}, answer wait {}",
            one.round,
            one.place,
            one.service_start_ms,
            number(&one.record, "totalMs"),
            number(&one.record, "prepareMs"),
            number(&one.record, "buildMs"),
            number(&one.record, "submitMs"),
            number(&one.record, "reachMs"),
            number(&one.record, "connectTries"),
            number(&one.record, "startWaitMs"),
            number(&one.record, "answerWaitMs"),
        ));
        lines.push(format!(
            "  - service line: `{}`",
            one.line.replace('`', "'")
        ));
    }
    for name in SERVICE_FIGURES {
        let first: Vec<u64> = measured
            .iter()
            .filter(|one| {
                return one.place == 1;
            })
            .map(|one| {
                return ms_of(&one.line, name);
            })
            .collect();
        let later: Vec<u64> = measured
            .iter()
            .filter(|one| {
                return one.place > 1;
            })
            .map(|one| {
                return ms_of(&one.line, name);
            })
            .collect();
        lines.push(format!(
            "- SERVICE {name}: first {first:?}, later {later:?}"
        ));
    }
    for name in WRAPPER_FIGURES {
        let first: Vec<u64> = measured
            .iter()
            .filter(|one| {
                return one.place == 1;
            })
            .map(|one| {
                return number(&one.record, name);
            })
            .collect();
        let later: Vec<u64> = measured
            .iter()
            .filter(|one| {
                return one.place > 1;
            })
            .map(|one| {
                return number(&one.record, name);
            })
            .collect();
        lines.push(format!(
            "- WRAPPER {name}: first {first:?}, later {later:?}"
        ));
    }
    let mut total_ratios: Vec<u64> = Vec::new();
    let mut landing_ratios: Vec<u64> = Vec::new();
    for round in 1..=ROUNDS {
        let first: &Measured = measured
            .iter()
            .find(|one| {
                return one.round == round && one.place == 1;
            })
            .expect("a first commit for the round");
        let later: Vec<&Measured> = measured
            .iter()
            .filter(|one| {
                return one.round == round && one.place > 1;
            })
            .collect();
        let later_totals: Vec<u64> = later
            .iter()
            .map(|one| {
                return ms_of(&one.line, "total_ms");
            })
            .collect();
        let later_landings: Vec<u64> = later
            .iter()
            .map(|one| {
                return ms_of(&one.line, "landing_ms");
            })
            .collect();
        let later_total: f64 = median(later_totals.as_slice());
        let later_landing: f64 = median(later_landings.as_slice());
        let first_total: u64 = ms_of(&first.line, "total_ms");
        let first_landing: u64 = ms_of(&first.line, "landing_ms");
        // The ratio in whole per-mille of the control arm's median, so a ratio here is an integer a report can quote.
        let total_per_mille: u64 = (first_total as f64 * 1000.0 / later_total).round() as u64;
        let landing_per_mille: u64 = (first_landing as f64 * 1000.0 / later_landing).round() as u64;
        total_ratios.push(total_per_mille);
        landing_ratios.push(landing_per_mille);
        lines.push(format!(
            "- RATIO round {round}: first total {first_total} ms against {later_total} ms of the later commits ({total_per_mille} per-mille), first landing {first_landing} ms against {later_landing} ms ({landing_per_mille} per-mille)"
        ));
    }
    lines.push(format!(
        "- RATIO of the whole request: per-mille {total_ratios:?}, median {}, range {}..{}",
        median(total_ratios.as_slice()),
        total_ratios.iter().min().expect("a ratio"),
        total_ratios.iter().max().expect("a ratio")
    ));
    lines.push(format!(
        "- RATIO of the service's own landing: per-mille {landing_ratios:?}, median {}, range {}..{}",
        median(landing_ratios.as_slice()),
        landing_ratios.iter().min().expect("a ratio"),
        landing_ratios.iter().max().expect("a ratio")
    ));
    lines.push(format!("\nhost after: {}", host_pressure()));
    let text: String = format!("{}\n", lines.join("\n"));
    std::fs::write(fixture.root.join("ledger.md"), text.as_str()).expect("the ledger");
    for line in &lines {
        println!("{line}");
    }
}

/// What:
///  Runs `ROUNDS` fresh services over one fixture repository,
///  each landing `COMMITS_IN_A_ROUND` commits,
///  kills the last service and shows who removes the markers it left,
///  and writes every figure to the fixture's ledger.
/// Why:
///  The arms are interleaved in the same round,
///  which is the only way a ratio here means anything:
///  the host's load,
///  the repository and the fixture's home are the same for both.
///  One round is the fixture's first commit ever,
///  so it pays a cold page cache and a rules cache the rounds after it find warm;
///  its figures are the row a report may name apart.
#[test]
fn the_first_commit_of_a_fresh_service_is_measured_against_the_later_commits_of_that_service() {
    let fixture: Fixture = fixture("fresh-service-timing");
    let repo: PathBuf = base_repository(&fixture);
    // A policy the repository's configuration names, so the compiled rules are part of the measurement:
    // a fresh home has none of them, and the first commit that needs them compiles them.
    std::fs::write(
        repo.join(CONFIG_FILE_NAME),
        "{ \"policies\": { \"security/forbidden-strings\": \"error\" } }\n",
    )
    .expect("the configuration naming the policy");
    let log: PathBuf = fixture.root.join(SERVICE_LOG_FILE);
    let mut seen: usize = 0;
    let mut measured: Vec<Measured> = Vec::new();
    for round in 1..=ROUNDS {
        end_the_service(&fixture);
        assert!(
            markers(repo.as_path()).is_empty(),
            "round {round} met markers a service that ended left behind: {:?}",
            markers(repo.as_path())
        );
        let mut started_ms: Vec<u128> = Vec::new();
        for place in 1..=COMMITS_IN_A_ROUND {
            // The fixture starts the service here, as the user manager starts one at a first connection,
            // so the time this call spends is what a person's first commit waits for the start.
            let began: Instant = Instant::now();
            let mut command: Command = commit_command(&fixture, repo.as_path(), round, place);
            let start_ms: u128 = began.elapsed().as_millis();
            let served = observe(&mut command, b"");
            assert_eq!(
                served.code,
                Some(0),
                "round {round} commit {place}: {}",
                String::from_utf8_lossy(served.stderr.as_slice())
            );
            started_ms.push(start_ms);
        }
        let answered: Vec<String> =
            wait_for_answered_lines(log.as_path(), seen + COMMITS_IN_A_ROUND, PATIENCE);
        let mine: Vec<String> = answered[seen..seen + COMMITS_IN_A_ROUND].to_vec();
        seen += COMMITS_IN_A_ROUND;
        let records: Vec<serde_json::Value> = timing_records(repo.as_path());
        for (at, line) in mine.iter().enumerate() {
            let request: String = request_of(line);
            let record: &serde_json::Value = records
                .iter()
                .find(|record| {
                    return record["requestId"].as_str() == Some(request.as_str());
                })
                .unwrap_or_else(|| {
                    panic!("no wrapper record for request {request} in {records:?}");
                });
            measured.push(Measured {
                round,
                place: at + 1,
                service_start_ms: started_ms[at],
                line: line.clone(),
                record: record.clone(),
            });
        }
        // The design's own bound: the service keeps two markers made ahead, and no more.
        let standing: Vec<String> = wait_for_markers(repo.as_path(), MARKERS_MADE_AHEAD, PATIENCE);
        assert_eq!(
            standing.len(),
            MARKERS_MADE_AHEAD,
            "round {round} left a count of markers the design does not state: {standing:?}"
        );
        if round == ROUNDS {
            // A service killed outright leaves its markers, and the next landing that takes the lock removes them.
            let pids: Vec<u32> = {
                let service = fixture.service.lock().expect("the fixture's service lock");
                service
                    .as_ref()
                    .expect("the fixture's service")
                    .process_ids()
            };
            for pid in &pids {
                // SAFETY: `kill` takes two integers and touches no memory of this process;
                // the number is one this control's own fixture started.
                unsafe {
                    libc::kill(
                        i32::try_from(*pid).expect("a process ID fits"),
                        libc::SIGKILL,
                    )
                };
            }
            match wait_for_the_service_to_end(&fixture, repo.as_path(), PATIENCE) {
                ServiceEnd::Ended(status) => {
                    use std::os::unix::process::ExitStatusExt as _;
                    assert_eq!(
                        status.signal(),
                        Some(libc::SIGKILL),
                        "the service ended by the signal this control sent: {status:?}"
                    );
                }
                ServiceEnd::StillRunning => {
                    panic!("the service outlasted {PATIENCE:?} after a kill")
                }
                ServiceEnd::NotServed => panic!("the fixture held no service to kill"),
            }
            let killed: Vec<String> = markers(repo.as_path());
            println!("MARKERS after the kill: {killed:?}");
            assert_eq!(
                killed, standing,
                "a killed service's markers stand until something removes them"
            );
            restart_ended_services(&fixture);
            let mut again: Command =
                commit_command(&fixture, repo.as_path(), round, COMMITS_IN_A_ROUND + 1);
            let served = observe(&mut again, b"");
            assert_eq!(
                served.code,
                Some(0),
                "the commit after the kill: {}",
                String::from_utf8_lossy(served.stderr.as_slice())
            );
            let after_the_kill: Vec<String> =
                wait_for_answered_lines(log.as_path(), seen + 1, PATIENCE);
            seen += 1;
            println!("ANSWER after the kill: {}", after_the_kill[seen - 1]);
            let after: Vec<String> =
                wait_until_markers_are_gone(repo.as_path(), killed.as_slice(), PATIENCE);
            let left: Vec<String> = wait_for_markers(repo.as_path(), MARKERS_MADE_AHEAD, PATIENCE);
            println!(
                "MARKERS after the next landing: {left:?} (the killed service's were {after:?})"
            );
            assert!(
                left.iter().all(|name| {
                    return !killed.contains(name);
                }),
                "the killed service's markers went and the new service's stand: {left:?} against {killed:?}"
            );
            assert_eq!(
                left.len(),
                MARKERS_MADE_AHEAD,
                "the landing after the kill made the next two batches' markers: {left:?}"
            );
        }
    }
    end_the_service(&fixture);
    let left: Vec<String> = markers(repo.as_path());
    println!("MARKERS after the service ended: {left:?}");
    assert!(
        left.is_empty(),
        "a service that ended left its markers behind: {left:?}"
    );
    write_the_ledger(&fixture, log.as_path(), measured.as_slice());
    // The fixture goes with the control as every control's does;
    // a run that sets `CLI_GIT_KEEP_FIXTURES` keeps the ledger this one wrote.
}
