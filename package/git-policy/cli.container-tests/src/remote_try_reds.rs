//! The list of tests red on a bare machine,
//! the refusals a try call makes before renting,
//! and the verdict of one log.

/// The list file's text,
/// embedded so the program reads it wherever it runs.
pub const RED_ONLY_ON_A_BARE_MACHINE: &str = include_str!("../red-only-on-a-bare-machine.txt");

/// The longest machine name a rented provider accepts,
/// from the scratch script's twenty characters.
pub const MACHINE_NAME_MAX_CHARACTERS: usize = 20;

/// How many failed lines of a message the short output shows.
pub const MESSAGE_LINES_IN_OUTPUT: usize = 4;

/// How many uncommitted paths a refusal names before saying how many more stand.
pub const UNCLEAN_PATHS_IN_REFUSAL: usize = 8;

/// One test always red on a bare machine and the need that machine lacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RedEntry = { name: string; need: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RedEntry {
    /// The test function name as nextest prints it.
    pub name: String,
    /// The need a bare rented machine lacks for that test.
    pub need: String,
}

/// Parse the red-list text:
/// one `name<TAB>need` line each,
/// `#` comments and blank lines skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entries = red_entries_of(text);
/// ```
pub fn red_entries_of(text: &str) -> Result<Vec<RedEntry>, String> {
    let mut entries: Vec<RedEntry> = Vec::new();
    for (index, raw_line) in text.lines().enumerate() {
        let line: &str = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((name, need)) = line.split_once('\t') else {
            return Err(format!(
                "red list line {} has no tab between the test name and its need: {line}",
                index + 1
            ));
        };
        if name.trim().is_empty() || need.trim().is_empty() {
            return Err(format!(
                "red list line {} holds an empty test name or need",
                index + 1
            ));
        }
        if entries.iter().any(|entry| return entry.name == name) {
            return Err(format!("red list names the test {name} more than once"));
        }
        entries.push(RedEntry {
            name: name.to_owned(),
            need: need.trim().to_owned(),
        });
    }
    return Ok(entries);
}

/// The refusal when the worktree has uncommitted files,
/// naming them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = uncommitted_refusal(uncommitted_names);
/// ```
pub fn uncommitted_refusal(names: &[String]) -> Option<String> {
    if names.is_empty() {
        return None;
    }
    let mut message: String = String::from(
        "unfinished files stand in this worktree, so this call refuses; commit them first:",
    );
    for name in names.iter().take(UNCLEAN_PATHS_IN_REFUSAL) {
        message.push_str("\n  ");
        message.push_str(name.as_str());
    }
    if names.len() > UNCLEAN_PATHS_IN_REFUSAL {
        message
            .push_str(format!("\n  and {} more", names.len() - UNCLEAN_PATHS_IN_REFUSAL).as_str());
    }
    return Some(message);
}

/// Read the uncommitted path names from `git status --porcelain` output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = uncommitted_names_of(statusText);
/// ```
pub fn uncommitted_names_of(status_text: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for line in status_text.lines() {
        if line.len() < 4 || line.starts_with("!!") {
            continue;
        }
        let path: &str = line[3..].trim();
        if path.is_empty() {
            continue;
        }
        names.push(path.to_owned());
    }
    return names;
}

/// The refusal when the machine name is longer than the provider allows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if ([...name].length > 20) throw new Error(...);
/// ```
pub fn name_refusal(name: &str) -> Option<String> {
    let length: usize = name.chars().count();
    if length <= MACHINE_NAME_MAX_CHARACTERS {
        return None;
    }
    return Some(format!(
        "the name '{name}' is longer than {MACHINE_NAME_MAX_CHARACTERS} characters; give a shorter machine name"
    ));
}

/// One test step's words,
/// or the refusal for a word that is none of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const step = try_step_of(words);
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TryStep {
    /// rustfmt and Clippy over all targets of the wrapper crate.
    Compile,
    /// Only nextest tests whose name holds one of the words.
    Tests(Vec<String>),
    /// Clippy of fuzz,
    /// bench and mutation and the fuzz package's tests.
    Siblings,
    /// All tests,
    /// every Clippy and the type checks.
    Whole,
}

/// Read the step word and its test filters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const step = parseTryStep(words);
/// ```
pub fn try_step_of(words: &[String]) -> Result<TryStep, String> {
    let Some(first) = words.first() else {
        return Err(String::from("compile, tests, siblings or whole?"));
    };
    match first.as_str() {
        "compile" => return Ok(TryStep::Compile),
        "siblings" => return Ok(TryStep::Siblings),
        "whole" => return Ok(TryStep::Whole),
        "tests" => {
            let filters: Vec<String> = words[1..].to_vec();
            if filters.is_empty() {
                return Err(String::from(
                    "tests needs at least one word of the test names to run",
                ));
            }
            return Ok(TryStep::Tests(filters));
        }
        _other => return Err(String::from("compile, tests, siblings or whole?")),
    }
}

/// Whether a failed test name is in the list.
pub fn entry_of<'a>(
    entries: &'a [RedEntry],
    name: &str,
) -> Option<&'a RedEntry> {
    return entries.iter().find(|entry| {
        return name == entry.name || name.ends_with(format!("::{}", entry.name).as_str());
    });
}

/// Whether one listed test matches the words a tests step gave.
pub fn matches_filter(
    name: &str,
    filters: &[String],
) -> bool {
    return filters
        .iter()
        .any(|word| return name.contains(word.as_str()));
}

/// Whether a step status record succeeded.
fn step_is_green(record: &crate::remote_try_log::StepRecord) -> bool {
    return record.status == 0;
}

/// Whether the log holds a step record of one name with a zero status.
fn has_green(
    report: &crate::remote_try_log::LogReport,
    name: &str,
) -> bool {
    return report
        .steps
        .iter()
        .any(|record| return record.name == name && step_is_green(record));
}

/// Whether the log holds a zero-status record of one name and detail.
fn has_green_with_detail(
    report: &crate::remote_try_log::LogReport,
    name: &str,
    detail: &str,
) -> bool {
    return report.steps.iter().any(|record| {
        return record.name == name && record.detail == detail && step_is_green(record);
    });
}

/// Whether a log holds at least `count` zero-status FETCH records.
fn fetches_green(
    report: &crate::remote_try_log::LogReport,
    count: usize,
) -> bool {
    let green: usize = report
        .steps
        .iter()
        .filter(|record| return record.name == "FETCH" && step_is_green(record))
        .count();
    let all: usize = report
        .steps
        .iter()
        .filter(|record| return record.name == "FETCH")
        .count();
    return green >= count && all == green;
}

/// What one parsed log means for the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TryVerdict = { ok: boolean; redsBeyond: string[]; listReds: RedEntry[]; listNowPassing: RedEntry[]; problems: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TryVerdict {
    /// Whether every expected step ran green and no red stood beyond the list.
    pub ok: bool,
    /// Failed tests not in the list.
    pub reds_beyond: Vec<String>,
    /// Failed tests in the list.
    pub list_reds: Vec<RedEntry>,
    /// Listed tests this run exercised and did not fail.
    pub list_now_passing: Vec<RedEntry>,
    /// What failed beyond reds:
    /// a missing step,
    /// a failed step or an unmatched test run.
    pub problems: Vec<String>,
}

/// Judge one log against the step and the red list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const verdict = try_verdict_of(step, report, entries);
/// ```
pub fn try_verdict_of(
    step: &TryStep,
    report: &crate::remote_try_log::LogReport,
    entries: &[RedEntry],
) -> TryVerdict {
    let mut problems: Vec<String> = Vec::new();
    if !report
        .steps
        .iter()
        .any(|record| return record.name == "END")
    {
        problems.push(String::from(
            "the guest never reached END, so this provider ended before every step",
        ));
    }
    if !has_green(report, "FMT") {
        problems.push(String::from("rustfmt did not run green"));
    }
    let needed_fetches: usize = match step {
        TryStep::Compile | TryStep::Tests(_) => 3,
        TryStep::Siblings | TryStep::Whole => 6,
    };
    if !fetches_green(report, needed_fetches) {
        problems.push(String::from(
            "cargo fetch did not run green for every crate of this step",
        ));
    }
    match step {
        TryStep::Compile => {
            if !has_green(report, "CLIPPY") {
                problems.push(String::from("Clippy of the wrapper crate was not green"));
            }
        }
        TryStep::Tests(_) => {
            judge_test_run(report, &mut problems);
        }
        TryStep::Siblings => {
            for sidecar in ["cli.fuzz", "cli.bench", "cli.mutation"] {
                if !has_green_with_detail(report, "CLIPPY", sidecar) {
                    problems.push(format!("Clippy of {sidecar} was not green"));
                }
            }
            if !has_green_with_detail(report, "TESTS", "cli.fuzz")
                && !report.steps.iter().any(|record| {
                    return record.name == "TESTS"
                        && record.detail.starts_with("cli.fuzz")
                        && record.status == 0;
                })
            {
                problems.push(String::from("the fuzz package tests were not green"));
            }
        }
        TryStep::Whole => {
            judge_test_run(report, &mut problems);
            if !has_green(report, "CLIPPY") {
                problems.push(String::from("Clippy of the wrapper crate was not green"));
            }
            for sidecar in ["cli.fuzz", "cli.bench", "cli.mutation"] {
                if !has_green_with_detail(report, "CLIPPY", sidecar) {
                    problems.push(format!("Clippy of {sidecar} was not green"));
                }
            }
            for crate_name in ["cli.container-tests", "cli.e2e"] {
                if !has_green_with_detail(report, "TYPES", crate_name) {
                    problems.push(format!("type check of {crate_name} was not green"));
                }
            }
            if !report.steps.iter().any(|record| {
                return record.name == "TESTS"
                    && record.detail.starts_with("cli.fuzz")
                    && record.status == 0;
            }) {
                problems.push(String::from("the fuzz package tests were not green"));
            }
        }
    }
    let mut reds_beyond: Vec<String> = Vec::new();
    let mut list_reds: Vec<RedEntry> = Vec::new();
    for red in &report.reds {
        match entry_of(entries, red.as_str()) {
            Some(entry) => list_reds.push(entry.clone()),
            None => reds_beyond.push(red.clone()),
        }
    }
    if !reds_beyond.is_empty() {
        problems.push(format!(
            "{} test(s) were red beyond the bare-machine list",
            reds_beyond.len()
        ));
    }
    let mut list_now_passing: Vec<RedEntry> = Vec::new();
    match step {
        TryStep::Whole | TryStep::Tests(_) => {
            let filters: Option<&[String]> = match step {
                TryStep::Tests(words) => Some(words.as_slice()),
                _other => None,
            };
            for entry in entries {
                let red: bool = report.reds.iter().any(|name| {
                    return entry_of(entries, name.as_str())
                        .is_some_and(|found| return found.name == entry.name);
                });
                let included: bool = match filters {
                    Some(words) => matches_filter(entry.name.as_str(), words),
                    None => true,
                };
                if included && !red && report.tests_run.is_some_and(|count| return count > 0) {
                    list_now_passing.push(entry.clone());
                }
            }
        }
        _other => {}
    }
    let ok: bool = problems.is_empty();
    return TryVerdict {
        ok,
        reds_beyond,
        list_reds,
        list_now_passing,
        problems,
    };
}

/// Add the test-run problems:
/// no tests matched,
/// or a run with failures none of which a red line named.
fn judge_test_run(
    report: &crate::remote_try_log::LogReport,
    problems: &mut Vec<String>,
) {
    match report.tests_run {
        None => problems.push(String::from(
            "the test run printed no Summary line, so no test is known to have run",
        )),
        Some(0) => problems.push(String::from(
            "the test run matched no test, which is an error and not a success",
        )),
        Some(_count) => {}
    }
    let tests_record: Option<&crate::remote_try_log::StepRecord> = report
        .steps
        .iter()
        .find(|record| return record.name == "TESTS");
    let Some(record) = tests_record else {
        problems.push(String::from("the test step did not run"));
        return;
    };
    if record.status != 0 && report.reds.is_empty() {
        problems.push(format!(
            "the test step exited {} and no nextest failure line named a test",
            record.status
        ));
    }
}
