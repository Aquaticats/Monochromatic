//! What:
//!  Container entry logic of the concurrent-commit end-to-end suite.
//! Why:
//!  It parses the seed,
//!  filters scenarios and Git versions,
//!  runs each selected scenario through a concrete workload runtime,
//!  prints the report and reports a failing suite.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // concurrent-e2e-consumer.ts runSuite
//! ```

/// Import standard collections,
/// filesystem,
/// path,
/// process and output types.
/// What:
///     `BTreeMap` holds the complete environment,
///     `Path` and `PathBuf` name work and trace paths,
///     `Command` starts the installed Git,
///     and `Write` receives report lines.
/// Why:
///  The executable binding supplies environment and paths while the library writes lines to a caller sink.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile } from 'node:fs/promises';
/// import { join } from 'node:path';
/// import { execFile } from 'node:child_process';
/// ```
use std::{
    collections::BTreeMap,
    io::Write,
    path::Path,
    process::Command,
    time::Duration,
};

/// Import JavaScript-compatible number spelling and whitespace trimming.
/// What:
///     `javascript_number_to_string` mirrors `String(number)`,
///     and `trim_javascript_whitespace` mirrors `trim()`.
/// Why:
///  Seed lines,
///  version parsing and error messages must match the TypeScript output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(seed); text.trim(); String(Number(part));
/// ```
use crate::seeded_random_number_text::{
    javascript_number_to_string,
};
/// Import the trim of both ends as JavaScript does it.
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;
/// Import seeded random parsing.
/// What:
///     `parse_seed` parses decimal seed text or calls the fresh seed callback.
/// Why:
///  The consumer uses the existing captured seed parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseSeed } from './seeded-random-fixture.ts';
/// ```
use crate::seeded_random::parse_seed;
/// Import Git version parsing support.
/// What:
///     `javascript_number` parses one version part as JavaScript `Number`.
/// Why:
///  The installed Git release line keeps leading numeric parts only when they spell the same text Number prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(Number(part)) === part
/// ```
use crate::concurrent_catalog_git_version::javascript_number;
/// Import catalog selection and scenario types.
/// What:
///     `scenario_catalog` returns the real catalog,
///     and `select_scenarios` refuses missing or duplicate names.
/// Why:
///  The suite must not run an empty or ambiguous selection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// SCENARIO_CATALOG.filter(...)
/// ```
use crate::concurrent_catalog_scenario_catalog::{
    scenario_catalog,
    select_scenarios,
};
/// Import the scenario result model.
/// What:
///     `ScenarioResult` and `ScenarioStatus` form the returned suite results.
/// Why:
///  The outcome keeps every result for callers while report lines are printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioResult } from './scenario-model-fixture.ts';
/// ```
use crate::concurrent_report_model::{
    ScenarioResult,
    ScenarioStatus,
};
/// Import report formatting and verdict helpers.
/// What:
///     `format_result`,
///     `summarize` and `run_passed` produce the terminal report text and verdict.
/// Why:
///  The consumer prints the same lines the captured report fixtures pin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { formatResult, runPassed, summarize } from './report-fixture.ts';
/// ```
use crate::concurrent_report_report::{
    format_result,
    run_passed,
    summarize,
};
/// Import the lifecycle runtime and future type.
/// What:
///     `run_scenario`,
///     `ConcurrentCatalogFuture` and `ConcurrentCatalogScenarioRuntime` run selected scenarios.
/// Why:
///  The consumer accepts a concrete workload runner through the runtime trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runScenario } from './scenario-model-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_lifecycle::{
    ConcurrentCatalogFuture,
    ConcurrentCatalogScenarioRuntime,
    run_scenario,
};
/// Import the trace model and reader.
/// What:
///     `CommitShapeTrace` is passed to workloads and `parse_commit_shape_trace` validates a trace file.
/// Why:
///  The executable binding loads the committed trace once for every scenario.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assertCommitShapeTrace(JSON.parse(await readFile('commit-shape-trace.json', 'utf8')))
/// ```
use crate::commit_shape_trace::CommitShapeTrace;
/// Import the shared program runner for the installed Git version query.
/// What:
///     `output_of_within_bound` starts Git and captures output within a ceiling.
/// Why:
///  Program control stays in `starting-and-watching-programs/core-rust`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// execFile('/usr/bin/git', ['--version'])
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;

/// What:
///  Git executable the container image installs.
/// Why:
///  The TypeScript consumer reads the release from this one installed Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INSTALLED_GIT = '/usr/bin/git';
/// ```
pub const INSTALLED_GIT_PATH: &str = "/usr/bin/git";

/// What:
///  Container work root directory.
/// Why:
///  Scenario roots live under the work directory inside the end-to-end container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORK_ROOT = '/work';
/// ```
pub const CONTAINER_WORK_ROOT: &str = "/work";

/// What:
///  Upper bound for one installed Git version query.
/// Why:
///  It uses the recorded sixty-second control query bound named in the hook helper documentation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // sixty-second control query ceiling
/// ```
const GIT_VERSION_QUERY_CEILING: Duration = Duration::from_secs(60);

/// What:
///  A concrete runtime that also verifies the selected wrapper executable.
/// Why:
///  The consumer prints the wrapper verification line before the suite runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface SuiteRunner extends ScenarioRuntime { verifyWrapper(): Promise<string>; }
/// ```
pub trait ConcurrentCatalogSuiteRunner: ConcurrentCatalogScenarioRuntime {
    /// Verify the selected wrapper and return the report line describing it.
    fn verify_wrapper<'a>(&'a self) -> ConcurrentCatalogFuture<'a, Result<String, String>>;
}

/// What:
///  Seed and scenario results of one completed suite run.
/// Why:
///  Callers can inspect results while the printed lines stay terminal report text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { seed: number; generated: boolean; results: readonly ScenarioResult[] }
/// ```
#[derive(Clone, Debug)]
pub struct ConcurrentSuiteOutcome {
    /// Run seed that replayed the suite.
    pub seed: f64,
    /// Whether the seed was freshly generated.
    pub generated: bool,
    /// Scenario results in version and catalog order.
    pub results: Vec<ScenarioResult>,
}

/// What:
///  Split a comma-separated filter and trim JavaScript whitespace around entries.
/// Why:
///  Empty entries are dropped while entries with internal newlines stay intact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split(',').map(entry => entry.trim()).filter(entry => entry !== '')
/// ```
pub fn split_filter(text: &str) -> Vec<String> {
    let mut entries: Vec<String> = Vec::new();
    for raw_entry in text.split(',') {
        let trimmed: &str = trim_javascript_whitespace(raw_entry);
        if !trimmed.is_empty() {
            entries.push(trimmed.to_owned());
        }
    }
    return entries;
}

/// What:
///  Tell whether one dotted release part is a plain number spelling.
/// Why:
///  JavaScript compares `String(Number(part))` with the part,
///  which rejects empty,
///  padded and signed spellings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// part !== '' && String(Number(part)) === part
/// ```
fn is_number_part(part: &str) -> bool {
    if part.is_empty() {
        return false;
    }
    return javascript_number_to_string(javascript_number(part)) == part;
}

/// What:
///  Parse the installed Git release from its version output.
/// Why:
///  Only leading numeric dot-parts count,
///  and output without a release line is refused with the exact sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// installedGitVersion() parsing stdout from `${INSTALLED_GIT} --version`
/// ```
pub fn parse_installed_git_version(
    stdout: &str,
    git_path: &str,
) -> Result<String, String> {
    let first_line: &str = stdout.split('\n').next().unwrap_or("");
    let prefix: &str = "git version ";
    let words: Vec<&str> = match first_line.strip_prefix(prefix) {
        Some(rest) => rest.split(' ').collect(),
        None => Vec::new(),
    };
    let first_word: &str = words.first().copied().unwrap_or("");
    let parts: Vec<&str> = first_word.split('.').collect();
    let first_other: Option<usize> = parts.iter().position(|part| return !is_number_part(part));
    let numbers: &[&str] = match first_other {
        Some(index) => &parts[..index],
        None => parts.as_slice(),
    };
    if numbers.len() < 2 {
        return Err(format!(
            "{git_path} printed no release in its version line: {}",
            trim_javascript_whitespace(stdout)
        ));
    }
    return Ok(numbers.join("."));
}

/// What:
///  Read the installed Git release by running `git --version`.
/// Why:
///  The selective version filter names the installed Git release.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await execFileAsync('/usr/bin/git', ['--version'])).stdout
/// ```
pub async fn installed_git_version(git_path: &str) -> Result<String, String> {
    let owned_path: String = git_path.to_owned();
    let worker_path: String = owned_path.clone();
    let output = tokio::task::spawn_blocking(move || {
        let mut command: Command = Command::new(worker_path.as_str());
        let _added: &mut Command = command.arg("--version");
        return output_of_within_bound(&mut command, GIT_VERSION_QUERY_CEILING);
    })
    .await
    .map_err(|error| return format!("run {owned_path} --version task failed: {error}"))?
    .map_err(|error| return format!("run {owned_path} --version: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "{owned_path} --version exited with {}",
            output.status
        ));
    }
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    return parse_installed_git_version(stdout.as_str(), owned_path.as_str());
}

/// What:
///  Read and validate one committed commit-shape trace file.
/// Why:
///  The consumer needs the validated trace document for every selected scenario.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assertCommitShapeTrace(JSON.parse(await readFile(path, 'utf8')))
/// ```
pub fn load_commit_shape_trace(path: &Path) -> Result<CommitShapeTrace, String> {
    let text: String = std::fs::read_to_string(path)
        .map_err(|error| return format!("read trace {}: {error}", path.display()))?;
    return crate::commit_shape_trace_reader::parse_commit_shape_trace(text.as_str())
        .map_err(|error| return format!("{}: {}", error.name(), error.message()));
}

/// What:
///  Write one report line with a trailing newline.
/// Why:
///  Terminal report lines use one line per entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(line)
/// ```
fn write_line(
    output: &mut dyn Write,
    line: &str,
) -> Result<(), String> {
    return writeln!(output, "{line}")
        .map_err(|error| return format!("write report line failed: {error}"));
}

/// What:
///  Run the filtered catalog on one installed Git version and print the report.
/// Why:
///  The executable binding supplies a concrete wrapper line and workload runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runSuite()
/// ```
pub async fn run_concurrent_suite_with_git_version<R: ConcurrentCatalogSuiteRunner>(
    runner: &R,
    environment: &BTreeMap<String, String>,
    installed_version: &str,
    work_root: &Path,
    trace: &CommitShapeTrace,
    fresh_seed: impl FnOnce() -> f64,
    output: &mut dyn Write,
) -> Result<ConcurrentSuiteOutcome, String> {
    let seed_text: &str = environment
        .get("E2E_SEED")
        .map(String::as_str)
        .unwrap_or("");
    let parsed_seed =
        parse_seed(seed_text, fresh_seed).map_err(|error| return error.message().to_owned())?;
    let scenario_filter: Vec<String> = split_filter(
        environment
            .get("E2E_SCENARIOS")
            .map(String::as_str)
            .unwrap_or(""),
    );
    let version_filter: Vec<String> = split_filter(
        environment
            .get("E2E_GIT_VERSIONS")
            .map(String::as_str)
            .unwrap_or(""),
    );
    let catalog = scenario_catalog();
    crate::concurrent_catalog_scenario_catalog::verify_complete_catalog(&catalog)?;
    let scenarios = select_scenarios(catalog.as_slice(), scenario_filter.as_slice())?;
    let versions: Vec<String> = if version_filter.is_empty()
        || version_filter
            .iter()
            .any(|version| return version == installed_version)
    {
        vec![installed_version.to_owned()]
    } else {
        return Err(format!(
            "E2E_GIT_VERSIONS filter names no installed Git version: {installed_version}"
        ));
    };
    let wrapper_line: String = runner.verify_wrapper().await?;
    write_line(output, wrapper_line.as_str())?;
    let seed_word: String = javascript_number_to_string(parsed_seed.seed);
    let generated_suffix: &str = if parsed_seed.generated {
        " (generated)"
    } else {
        ""
    };
    write_line(
        output,
        format!("seed={seed_word}{generated_suffix}").as_str(),
    )?;
    write_line(
        output,
        format!(
            "replay: pants --no-pantsd run //package/git-policy/cli:test.e2e.concurrent.native -- --seed {seed_word}"
        )
        .as_str(),
    )?;
    let mut results: Vec<ScenarioResult> = Vec::new();
    for version in &versions {
        for definition in &scenarios {
            let result = run_scenario(
                runner,
                definition,
                version.as_str(),
                parsed_seed.seed,
                work_root,
                trace,
            )
            .await;
            for line in format_result(&result) {
                write_line(output, line.as_str())?;
            }
            results.push(result);
        }
    }
    for line in summarize(results.as_slice()) {
        write_line(output, line.as_str())?;
    }
    write_line(output, format!("seed={seed_word}").as_str())?;
    if !run_passed(results.as_slice()) {
        let failed: usize = results
            .iter()
            .filter(|result| {
                return result.status == ScenarioStatus::Fail
                    || result.status == ScenarioStatus::Error;
            })
            .count();
        return Err(format!(
            "{failed} of {} scenario runs failed; replay with --seed {seed_word}",
            results.len()
        ));
    }
    return Ok(ConcurrentSuiteOutcome {
        seed: parsed_seed.seed,
        generated: parsed_seed.generated,
        results,
    });
}

/// What:
///  Run the concurrent suite against the container's installed Git version.
/// Why:
///  This is the real callable entry ready for the executable binding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runSuite()
/// ```
pub async fn run_concurrent_suite<R: ConcurrentCatalogSuiteRunner>(
    runner: &R,
    environment: &BTreeMap<String, String>,
    work_root: &Path,
    trace: &CommitShapeTrace,
    fresh_seed: impl FnOnce() -> f64,
    output: &mut dyn Write,
) -> Result<ConcurrentSuiteOutcome, String> {
    let installed_version: String = installed_git_version(INSTALLED_GIT_PATH).await?;
    return run_concurrent_suite_with_git_version(
        runner,
        environment,
        installed_version.as_str(),
        work_root,
        trace,
        fresh_seed,
        output,
    )
    .await;
}

/// What:
///  Unit controls for the concurrent suite consumer.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_catalog_consumer_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_catalog_consumer_tests.rs"]
mod tests;
