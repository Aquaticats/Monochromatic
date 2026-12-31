//! What:
//!  The `native:install` flow:
//!  parse the release,
//!  run the update,
//!  install and commit steps,
//!  check the installed release,
//!  repair the machine-global lock when its row is older,
//!  and print the sample commit evidence.
//! Why:
//!  The install moves one wrapper release and samples one commit,
//!  and every refusal must leave the checkout and an unowned lock write as it found them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-install.ts
//! ```

/// Import the command runner seam and real bounded runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // runGateCommandOrThrow, runGateCommand
/// ```
use crate::install_execution_command::{
    InstallCommandRunner,
    RealInstallCommandRunner,
};
/// Import the dry-run line builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // native-install.ts dry-run branch
/// ```
use crate::install_execution_dry_run::dry_run_lines;
/// Import the lock diff query.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // lockDiffFromCommit
/// ```
use crate::install_execution_git_query::lock_diff_from_commit_with;
/// Import the command-line parser and deadline option reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateOptions, deadlineMillisecondsOption } from './native-gate-arguments.ts';
/// ```
use crate::install_execution_options::{
    DEADLINE_OPTION,
    InstallWrapperOptions,
    USAGE,
    deadline_milliseconds_option,
    parse_install_options,
};
/// Import the checkout lookup,
/// captured deadline default and lock environment builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateRepositoryOf } from './native-gate-paths.ts';
/// ```
use crate::install_execution_paths::{
    DEFAULT_TOOLCHAIN_STEP_DEADLINE_SECONDS,
    checkout_repository_of,
    machine_global_environment_from,
};
/// Import the installed release check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // native-install.ts release checks
/// ```
use crate::install_execution_release_checks::check_installed_release_with;
/// Import the sample evidence printer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // printSampleEvidence
/// ```
use crate::install_execution_sample_evidence::print_sample_evidence_with;
/// Import the step runner seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runStep } from './native-install-step-runner.ts';
/// ```
use crate::install_execution_step_runner::run_step_with;
/// Import the refusal type the command prints and exits one for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // new NativeGateError(message)
/// ```
use crate::installation_gate_error::InstallationGateError;
/// Import the machine-global lock repair planner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { machineGlobalLockRepair } from './native-install-global-lock.ts';
/// ```
use crate::installation_global_lock::machine_global_lock_repair;
/// Import the release floor check for the asked version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { releaseAnswersTheRootModes } from './native-install-steps.ts';
/// ```
use crate::installation_release_version::release_answers_the_root_modes;
/// Import the lockfile name and wrapper tool id used in messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LOCK_FILE_NAME, WRAPPER_TOOL_NAME } from './native-install-steps.ts';
/// ```
use crate::installation_release_version::{
    LOCK_FILE_NAME,
    WRAPPER_TOOL_NAME,
};
/// Import the step plan,
/// step naming,
/// file reader and JavaScript trimming.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { installSteps, readOrEmpty, stepNameOf } from './native-install-steps.ts';
/// ```
use crate::installation_steps::{
    install_steps,
    read_or_empty,
    step_name_of,
};
/// Import the JavaScript trimming rule and end trim helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // text.trim() and text.trimEnd()
/// ```
use monochromatic_javascript_text::trim_javascript as javascript_trimmed;
/// Import the end trim helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // text.trimEnd()
/// ```
use monochromatic_javascript_text::trim_javascript_end as javascript_trim_end;
/// Import the path and clock types for one install run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import `Duration` for the step deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // deadlineMilliseconds
/// ```
use std::time::Duration;

/// What:
///  `system_time_milliseconds` reads the wall clock as milliseconds since the Unix epoch.
/// Why:
///  The captured install reads `Date.now()` for the sample commit duration and journal start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Date.now()
/// ```
pub fn system_time_milliseconds() -> i64 {
    // What: `SystemTime::now()` reads the operating system wall clock.
    // Why:
    //  The install's journal timestamp and duration use the same clock as the
    //  captured `Date.now`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now = new Date();
    // ```
    match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(duration) => {
            // What: `i64::try_from` clamps a too large millisecond count.
            // Why:  The journal formatter takes a signed millisecond value.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return Math.min(Number(durationMs), Number.MAX_SAFE_INTEGER);
            // ```
            return i64::try_from(duration.as_millis()).unwrap_or(i64::MAX);
        }
        Err(error) => {
            // What: `error.duration()` is how far the clock is before the epoch.
            // Why:  A pre-epoch clock reads as a negative millisecond value.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return -error.duration().asMilliseconds();
            // ```
            let before: u128 = error.duration().as_millis();
            // What: `i64::try_from` clamps the negative value's magnitude.
            // Why:  A huge magnitude cannot be negated within `i64`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return -Math.min(Number(before), Number.MAX_SAFE_INTEGER);
            // ```
            return -i64::try_from(before).unwrap_or(i64::MAX);
        }
    }
}

/// What:
///  `lock_file_path` joins the checkout and the lockfile name.
/// Why:
///  The install reads and compares the same lockfile path several times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(repository, lockFileName)
/// ```
fn lock_file_path(repository: &str) -> PathBuf {
    // What: `join` appends the fixed lockfile name to the checkout path.
    // Why:
    //  Both reads of the resolved lock and the installed lock name this path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(repository, lockFileName);
    // ```
    return Path::new(repository).join(LOCK_FILE_NAME);
}

/// What:
///  `needs_release_refusal` builds the captured refusal for a command line with no release.
/// Why:
///  The install cannot choose a version to install without one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new NativeGateError(`native:install needs the release to install, such as 0.6.1-alpha.10. ${usage}`)
/// ```
fn needs_release_refusal() -> InstallationGateError {
    // What: `format!` joins the captured sentence and usage line.
    // Why:  The refusal tells a person which release argument to add.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new NativeGateError(`native:install needs the release to install, such as 0.6.1-alpha.10. ${USAGE}`);
    // ```
    return InstallationGateError::new(format!(
        "native:install needs the release to install, such as 0.6.1-alpha.10. {USAGE}"
    ));
}

/// What:
///  `release_words_of` checks that the command line names exactly one release.
///  Its sibling would accept the first positional and ignore later words.
/// Why:
///  No release or two releases leave which one to install unknown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [version, ...rest] = options.positionals;
/// if (version === undefined || version === '') throw ...;
/// if (rest.length > 0) throw ...;
/// ```
fn release_words_of(options: &InstallWrapperOptions) -> Result<String, InstallationGateError> {
    // What: `first` borrows the optional first positional word.
    // Why:  An absent or empty first word names no release.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const version = options.positionals[0];
    // ```
    let Some(first) = options.positionals.first() else {
        // What: `Err` returns the captured missing-release refusal.
        // Why:  No release was named.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeGateError(...);
        // ```
        return Err(needs_release_refusal());
    };
    if first.is_empty() {
        // What: `Err` returns the captured missing-release refusal.
        // Why:  An empty positional names no release.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeGateError(...);
        // ```
        return Err(needs_release_refusal());
    }
    // What: `rest` borrows every positional after the first.
    // Why:  Any extra word is refused as a second release.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rest = options.positionals.slice(1);
    // ```
    let rest: &[String] = &options.positionals[1..];
    if !rest.is_empty() {
        // What: `format!` names the joined extra words in the refusal.
        // Why:  The captured sentence quotes the second release.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeGateError(`native:install takes one release and "${rest.join(' ')}" is a second, so which one to install is unknown. ${USAGE}`);
        // ```
        return Err(InstallationGateError::new(format!(
            "native:install takes one release and \"{}\" is a second, so which one to install is unknown. {USAGE}",
            rest.join(" ")
        )));
    }
    // What: `first.clone()` returns the one release word owned.
    // Why:  The flow keeps it after the options are borrowed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return version;
    // ```
    return Ok(first.clone());
}

/// What:
///  `run_install_with` runs the install flow against explicit environment,
///  working directory,
///  runner and clock.
///  Its sibling `run_install` uses the process's own environment,
///  directory and clock and prints to standard output.
/// Why:
///  One flow serves both the binary and tests with a scripted command runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function main(): Promise<number>
/// ```
pub fn run_install_with(
    runner: &mut dyn InstallCommandRunner,
    arguments: &[String],
    environment: &[(String, String)],
    working_directory: &Path,
    now_unix_milliseconds: &mut dyn FnMut() -> i64,
    print_line: &mut dyn FnMut(&str),
) -> Result<i32, InstallationGateError> {
    // What: `options` is the parsed command line.
    // Why:  Every option check runs before any step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options = gateOptions({ argv: process.argv.slice(2), knownOptions: [repositoryOption, deadlineOption], flagOptions: [dryRunOption] });
    // ```
    let options: InstallWrapperOptions = parse_install_options(arguments)?;
    // What: `version` is the checked release word.
    // Why:  The install plan and release checks name this release.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const version = releaseWordsOf(options);
    // ```
    let version: String = release_words_of(&options)?;
    // What: `asks_root_modes` tells whether the release can answer root-mode words.
    // Why:
    //  Invalid versions refuse here,
    //  and older releases skip the check they cannot pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const asksTheRootModes = releaseAnswersTheRootModes({ version });
    // ```
    let asks_root_modes: bool = release_answers_the_root_modes(version.as_str())?;
    // What: `repository_path` is the checkout the install writes in.
    // Why:
    //  The plan and every step run in this checkout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const repository = await gateRepositoryOf({ environment: {}, ...(namedRepository === undefined ? {} : { named: namedRepository }) });
    // ```
    let repository_path: PathBuf =
        checkout_repository_of(options.repository.as_deref(), working_directory)?;
    // What: `repository` owns the checkout path as text for messages and arguments.
    // Why:
    //  The captured steps and messages carry the path as a string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const repositoryText = String(repository);
    // ```
    let repository: String = repository_path.to_string_lossy().into_owned();
    // What: `deadline_milliseconds` is the step bound converted from the option.
    // Why:
    //  Zero and oversized deadlines refuse before the first step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadlineMilliseconds = deadlineMillisecondsOption({ options, name: deadlineOption, fallbackSeconds: defaultToolchainStepDeadlineSeconds });
    // ```
    let deadline_milliseconds: u64 = deadline_milliseconds_option(
        options.deadline_seconds.as_deref(),
        DEADLINE_OPTION,
        DEFAULT_TOOLCHAIN_STEP_DEADLINE_SECONDS,
    )?;
    // What: `deadline` is that bound as the duration supervisor waits take.
    // Why:
    //  Every step runner call receives this bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = Duration.fromMillis(deadlineMilliseconds);
    // ```
    let deadline: Duration = Duration::from_millis(deadline_milliseconds);
    // What: `plan` holds the update,
    //  install and lock commit steps.
    // Why:
    //  The dry run prints them and the real install runs them in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [updateStep, installStep, commitStep] = installSteps({ repository, version });
    // ```
    let [update_step, install_step, commit_step] =
        install_steps(repository.as_str(), version.as_str());
    if options.dry_run {
        // What: `for` prints every planned dry-run line.
        // Why:
        //  A dry run changes nothing and returns zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const line of dryRunLines(...)) printLine(line);
        // ```
        for line in dry_run_lines(repository.as_str(), version.as_str(), asks_root_modes) {
            // What: `print_line` writes one plan line.
            // Why:  The plan is the command's product output.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // printLine(line);
            // ```
            print_line(line.as_str());
        }
        // What: `Ok(0)` returns the dry run's success status.
        // Why:
        //  No step ran and no file changed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 0;
        // ```
        return Ok(0);
    }
    // What: `updated` is both streams of the update step.
    // Why:
    //  An update that printed nothing is reported after its exit line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const updated = await runStep({ step: updateStep, deadlineMilliseconds });
    // ```
    let updated: String = run_step_with(runner, &update_step, deadline, environment, print_line)?;
    if javascript_trimmed(updated.as_str()).is_empty() {
        // What: `notice` is the captured printed-nothing sentence.
        // Why:
        //  A silent update is visible in the install log.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const notice = `== ${stepNameOf({ step: updateStep })} printed nothing`;
        // ```
        let notice: String = format!("== {} printed nothing", step_name_of(&update_step));
        // What: `print_line` writes the notice.
        // Why:  The person sees the step printed nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // printLine(notice);
        // ```
        print_line(notice.as_str());
    }
    // What: `resolved_lock` is the lockfile text this install resolved.
    // Why:
    //  A later writer is caught by comparing the installed lock with this text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolvedLock = await readOrEmpty({ path: lockFile });
    // ```
    let resolved_lock: String = read_or_empty(lock_file_path(repository.as_str()).as_path())?;
    // What: `diff` is the lockfile's difference from the last commit.
    // Why:
    //  A person reviews the moved lock before the tools are installed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const diff = await lockDiffFromCommit({ repository });
    // ```
    let diff: String =
        lock_diff_from_commit_with(runner, repository.as_str(), environment, working_directory)?;
    if javascript_trimmed(diff.as_str()).is_empty() {
        // What: `line` is the captured unchanged-lock sentence.
        // Why:
        //  An unchanged lock says so instead of printing an empty diff.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // printLine(`${lockFileName} did not change`);
        // ```
        print_line(format!("{LOCK_FILE_NAME} did not change").as_str());
    } else {
        // What: `print_line` writes the diff without trailing whitespace.
        // Why:
        //  The diff is printed whole as the review surface.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // printLine(diff.trimEnd());
        // ```
        print_line(javascript_trim_end(diff.as_str()));
    }
    // What: `installed` is both streams of the install step.
    // Why:
    //  The step runner prints its status and summary lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runStep({ step: installStep, deadlineMilliseconds });
    // ```
    let _installed: String =
        run_step_with(runner, &install_step, deadline, environment, print_line)?;
    // What: `check_installed_release_with` checks and prints the release lines.
    // Why:
    //  A wrong release or lost root modes refuses before any lock repair or commit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await checkInstalledRelease({ repository, version, asksTheRootModes });
    // ```
    check_installed_release_with(
        runner,
        repository.as_str(),
        version.as_str(),
        asks_root_modes,
        environment,
        print_line,
    )?;
    // What: `global_environment` names the fixture or account lock folders.
    // Why:
    //  The machine-global repair reads only this environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const globalEnvironment = machineGlobalEnvironment();
    // ```
    let global_environment = machine_global_environment_from(environment);
    // What: `global_repair` is the optional planned one-row chromapm update.
    // Why:
    //  An older row is moved and an equal or newer row is left alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const globalRepair = await machineGlobalLockRepair({ repository, version });
    // ```
    let global_repair =
        machine_global_lock_repair(&global_environment, repository.as_str(), version.as_str())?;
    if let Some(repair) = global_repair {
        // What: `repair.step` is the planned one-row chromapm update.
        // Why:
        //  The install runs the older-lock repair before committing the lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await runStep({ step: globalRepair.step, deadlineMilliseconds });
        // ```
        let _repaired: String =
            run_step_with(runner, &repair.step, deadline, environment, print_line)?;
        // What: `moved_line` is the captured moved-lock sentence.
        // Why:
        //  The install names the old and new release it recorded.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const movedLine = `== moved ${wrapperToolName} in the machine-global lock from ${globalRepair.lockedVersion} to ${version}`;
        // ```
        let moved_line: String = format!(
            "== moved {WRAPPER_TOOL_NAME} in the machine-global lock from {} to {version}",
            repair.locked_version
        );
        // What: `print_line` writes the moved-lock sentence.
        // Why:  A person sees the repair happened.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // printLine(movedLine);
        // ```
        print_line(moved_line.as_str());
    }
    // What: `installed_lock` is the lockfile text after the steps ran.
    // Why:
    //  A write another process made during the install is caught here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const installedLock = await readOrEmpty({ path: lockFile });
    // ```
    let installed_lock: String = read_or_empty(lock_file_path(repository.as_str()).as_path())?;
    if installed_lock != resolved_lock {
        // What: `changed` is the lockfile's diff against the last commit now.
        // Why:
        //  The refusal prints the write this install did not make.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const changed = await lockDiffFromCommit({ repository });
        // ```
        let changed: String = lock_diff_from_commit_with(
            runner,
            repository.as_str(),
            environment,
            working_directory,
        )?;
        if javascript_trimmed(changed.as_str()).is_empty() {
            // What: `line` is the captured now-matches sentence.
            // Why:
            //  A write that returned the lock to HEAD is explained.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // printLine(`${lockFileName} now matches the last commit, where this install left a change`);
            // ```
            print_line(
                format!(
                    "{LOCK_FILE_NAME} now matches the last commit, where this install left a change"
                )
                .as_str(),
            );
        } else {
            // What: `print_line` writes the current diff without trailing whitespace.
            // Why:
            //  A person reads what holds the lock now.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // printLine(changed.trimEnd());
            // ```
            print_line(javascript_trim_end(changed.as_str()));
        }
        // What: `Err` wraps the captured concurrent-write refusal.
        // Why:
        //  Nothing is committed and the other write is left where it is.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeGateError(`${lockFileName} was written by something else while ${version} was installed, ...`);
        // ```
        return Err(InstallationGateError::new(format!(
            "{LOCK_FILE_NAME} was written by something else while {version} was installed, so it no longer holds what this install resolved; nothing was committed and that write is left as it is. Run the install again once nothing else is writing the lock, so the release it records is the one the diff shows."
        )));
    }
    // What: `lock_moved` tells whether the lockfile differs from HEAD now.
    // Why:
    //  Another install may have committed this release already,
    //  leaving nothing to record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lockMoved = (await lockDiffFromCommit({ repository })).trim() !== '';
    // ```
    let lock_diff_now: String =
        lock_diff_from_commit_with(runner, repository.as_str(), environment, working_directory)?;
    // What: `lock_moved` is true when the latest diff holds non-whitespace text.
    // Why:  A commit with no change would fail where the requested state holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lockMoved = lockDiffNow.trim() !== '';
    // ```
    let lock_moved: bool = !javascript_trimmed(lock_diff_now.as_str()).is_empty();
    if lock_moved {
        // What: `started` is the moment the sample commit began in milliseconds.
        // Why:
        //  The service journal is read from before this moment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const started = new Date();
        // ```
        let started: i64 = now_unix_milliseconds();
        // What: `started_milliseconds` is the clock read before the commit step.
        // Why:
        //  The difference gives the sample commit's duration.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const startedMilliseconds = Date.now();
        // ```
        let started_milliseconds: i64 = now_unix_milliseconds();
        // What: `committed` is both streams of the commit step.
        // Why:
        //  The step runner prints the commit status line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await runStep({ step: commitStep, deadlineMilliseconds });
        // ```
        let _committed: String =
            run_step_with(runner, &commit_step, deadline, environment, print_line)?;
        // What: `duration` is the sample commit's elapsed milliseconds.
        // Why:
        //  The install prints it as the sample.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const duration = Date.now() - startedMilliseconds;
        // ```
        let duration: i64 = now_unix_milliseconds().saturating_sub(started_milliseconds);
        // What: `duration_line` is the captured sample-commit sentence.
        // Why:  A person reads how long the commit took.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const durationLine = `== the sample commit took ${duration} ms`;
        // ```
        let duration_line: String = format!("== the sample commit took {duration} ms");
        // What: `print_line` writes the duration line.
        // Why:  The sample duration is part of the install's output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // printLine(durationLine);
        // ```
        print_line(duration_line.as_str());
        // What: `print_sample_evidence_with` prints the timing line and journal.
        // Why:
        //  The commit's evidence follows its duration.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await printSampleEvidence({ repository, started });
        // ```
        print_sample_evidence_with(
            runner,
            repository.as_str(),
            started,
            environment,
            working_directory,
            print_line,
        )?;
    }
    // What: `final_line` is the captured success sentence for either outcome.
    // Why:
    //  The install says whether it committed the lock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const finalLine = lockMoved ? `installed ${version} and committed the lock` : `installed ${version}; ${lockFileName} already named it, so nothing was committed`;
    // ```
    let final_line: String = if lock_moved {
        // What: `format!` writes the committed-lock success sentence.
        // Why:  The lock moved and was committed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // `installed ${version} and committed the lock`
        // ```
        format!("installed {version} and committed the lock")
    } else {
        // What: `format!` writes the already-named success sentence.
        // Why:  Nothing was committed because the lock already named the release.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // `installed ${version}; ${lockFileName} already named it, so nothing was committed`
        // ```
        format!("installed {version}; {LOCK_FILE_NAME} already named it, so nothing was committed")
    };
    // What: `print_line` writes the final success sentence.
    // Why:  A person reads the install's verdict.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // printLine(finalLine);
    // ```
    print_line(final_line.as_str());
    // What: `Ok(0)` returns the install's success status.
    // Why:
    //  The release is installed and the sample taken or already recorded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 0;
    // ```
    return Ok(0);
}

/// What:
///  `run_install` runs the install flow with this process's environment,
///  working directory,
///  real command runner and wall clock,
///  printing each line to standard output.
/// Why:
///  The runnable `install_wrapper` binary is one call to this function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = await runGateMain({ main });
/// ```
pub fn run_install(arguments: &[String]) -> Result<i32, InstallationGateError> {
    // What: `runner` is the real bounded command runner value.
    // Why:
    //  The binary runs the actual inert stand-ins or tools on PATH.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runner = realRunner;
    // ```
    let mut runner: RealInstallCommandRunner = RealInstallCommandRunner;
    // What: `environment` owns this process's variables as explicit pairs.
    // Why:
    //  The flow never reads process environment directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = Object.entries(process.env);
    // ```
    let environment: Vec<(String, String)> = std::env::vars().collect();
    // What: `working_directory` is the process's own folder.
    // Why:
    //  Checkout resolution starts here and Git queries inherit it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workingDirectory = process.cwd();
    // ```
    let working_directory: PathBuf = std::env::current_dir().map_err(|error| {
        // What: `InstallationGateError::new` wraps the directory read failure.
        // Why:  A caller sees a refusal rather than an unhandled panic.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeGateError(`the working directory could not be read: ${String(error)}`);
        // ```
        return InstallationGateError::new(format!(
            "the working directory could not be read: {error}"
        ));
    })?;
    // What: `now` is the wall-clock function handed to the flow.
    // Why:
    //  The captured command reads `Date.now` before and after the commit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now = () => Date.now();
    // ```
    let mut now: fn() -> i64 = system_time_milliseconds;
    // What: `print_line` writes one line to standard output.
    // Why:  The captured `printLine` uses `console.log`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const printLine = (line) => console.log(line);
    // ```
    let mut print_line = |line: &str| {
        // What: `println!` writes the line followed by a newline.
        // Why:  Every printed plan or step line ends with a newline.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.log(line);
        // ```
        println!("{line}");
    };
    // What: `run_install_with` returns the install's status or refusal.
    // Why:
    //  The binary maps a refusal to exit code one and prints its sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await main();
    // ```
    return run_install_with(
        &mut runner,
        arguments,
        environment.as_slice(),
        working_directory.as_path(),
        &mut now,
        &mut print_line,
    );
}
