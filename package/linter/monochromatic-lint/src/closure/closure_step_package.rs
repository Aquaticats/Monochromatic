//! What:
//!  One package's part of the closure check:
//!  the outcome a step collects,
//!  the warning finding of a package that was not checked,
//!  and the words of a run that could not be trusted.
//! Why:
//!  A package is skipped for a reason the machine or its manifest gives,
//!  or checked by running the Dylint library over it,
//!  and each of those exits leaves a finding the run must report;
//!  keeping them together lets the step itself hold only which packages run
//!  and in what order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ClosureOutcome = { findings: Diagnostic[]; skips: Diagnostic[]; notes: string[] };
//! type SkipCause = 'missing-driver' | 'package-prerequisite';
//! function skipFinding(manifest: string, subject: string, reason: string, cause: SkipCause, gap: string): Diagnostic;
//! function checkPackage(pkg: ClosurePackage, context): ClosureOutcome;
//! ```

/// Import the processes,
///  the mapping and the failure finding of the check.
use crate::{
    closure::closure_cargo::{
        Dependencies,
        DylintRun,
        dependencies_missing,
        run_dylint_with,
    },
    closure::closure_driver::LibraryToolchain,
    closure::closure_findings::{
        RULE,
        Targets,
        findings_from,
    },
    closure::closure_manifest::{
        Prerequisite,
        read_prerequisites,
    },
    closure::closure_packages::ClosurePackage,
    closure::closure_probe::{
        PackageSetup,
        Readiness,
        prepare,
    },
    closure::closure_report::{
        Parsed,
        parse_records,
    },
    closure::closure_step_shared::prepare_package_shared,
    diagnostic::{
        Diagnostic,
        RuleGap,
        Severity,
    },
    run_failure::{
        file_start,
        processing_failure,
    },
    run_paths::display_name,
};
/// Import the borrowed operating-system string and a native path.
use std::{
    ffi::OsString,
    path::Path,
};

/// What:
///  What the step adds to a run.
/// Why:
///  Findings and skips both join the run's JSONL,
///  notes join the `--debug` notes;
///  skips are kept apart from findings so that a caller can tell a package that was not checked
///  from a package that was checked and reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClosureOutcome = { findings: Diagnostic[]; skips: Diagnostic[]; notes: string[] };
/// ```
#[derive(Debug, Default)]
pub struct ClosureOutcome {
    /// Findings of the check,
    ///  including processing failures.
    pub findings: Vec<Diagnostic>,
    /// One warning finding per package that was not checked,
    ///  each naming the package and the command that fixes the gap.
    pub skips: Vec<Diagnostic>,
    /// Execution notes for `--debug`.
    pub notes: Vec<String>,
}

/// What:
///  Why the closure rule was left out of a package.
/// Why:
///  The two causes print the same kind of record and end the run differently since 2026-11-29:
///  a driver gap has a status of its own,
///  and a package's own missing prerequisite keeps `0`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SkipCause = 'missing-driver' | 'package-prerequisite';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SkipCause {
    /// The Dylint driver the rule loads is missing on this machine,
    ///  so no package of that library could be checked.
    MissingDriver,
    /// The package's own prerequisite is missing,
    ///  which its own directory or cache fills.
    PackagePrerequisite,
}

/// What:
///  Build the warning finding of a package that was not checked.
/// Why:
///  The owner decided on 2026-11-07 that a skip is a warning and never a silent message,
///  because a cold-cache skip once hid five packages' findings behind a green run;
///  the finding sits at the start of the package's `Cargo.toml`,
///  one wording keeps the findings searchable by the rule name,
///  and the severity is fixed because the configured severity belongs to the closure reports.
///  The cause is carried on the finding and never in its words,
///  and the owner's answer of 2026-11-29 gives the missing driver a status of its own
///  while the run prints exactly the record it printed before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function skipFinding(manifest: string, subject: string, reason: string, cause: SkipCause): Diagnostic;
/// ```
fn skip_finding(
    manifest: &str,
    subject: &str,
    reason: &str,
    cause: SkipCause,
    gap: &str,
) -> Diagnostic {
    // What: the record itself, with the driver gap and closing line marked internally and no other key added.
    // Why: the status and closing line are read from the marks, and the printed record keeps its code, severity and keys.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const finding = Diagnostic.new(RULE, Severity.Warn, message, manifest, fileStart());
    // finding.closureDriverGap = cause === 'missing-driver';
    // finding.ruleGap = { rule: RULE, detail: gap };
    // return finding;
    // ```
    let mut finding: Diagnostic = Diagnostic::new(
        RULE,
        Severity::Warn,
        format!(
            "{RULE} skipped {subject}: {reason}. Nothing in this package was checked by this rule, so a run without findings says nothing about its closures."
        ),
        String::from(manifest),
        file_start(),
    );
    finding.closure_driver_gap = cause == SkipCause::MissingDriver;
    finding.rule_gap = Some(RuleGap {
        rule: String::from(RULE),
        detail: String::from(gap),
    });
    return finding;
}

/// What:
///  Skip each of several packages for one reason.
/// Why:
///  A machine-wide gap or a missing driver costs every package of a group,
///  and the warning must name each package so that the report shows how much went unchecked.
///  The cause travels with the reason,
///  because the run's status counts the packages a missing driver left out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function skipPackages(packages: ClosurePackage[], reason: string, cwd: Path, cause: SkipCause, gap: string): Diagnostic[];
/// ```
pub(crate) fn skip_packages(
    packages: &[&ClosurePackage],
    reason: &str,
    cwd: &Path,
    cause: SkipCause,
    gap: &str,
) -> Vec<Diagnostic> {
    let mut skips: Vec<Diagnostic> = Vec::<Diagnostic>::new();
    for package in packages {
        let Some(directory) = package.manifest.parent() else {
            continue;
        };
        skips.push(skip_finding(
            display_name(&package.manifest, cwd).as_str(),
            display_name(directory, cwd).as_str(),
            reason,
            cause,
            gap,
        ));
    }
    return skips;
}

/// What:
///  Build an error finding that also carries the closing-line words for the rule that could not run.
/// Why:
///  A processing failure names its package in the JSONL record,
///  and the closing line must name the configured rule,
///  the plain cause and the remedy on standard error where a person seeing the end of the run cannot miss it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function closureProcessingFailure(filename: string, message: string, detail: string): Diagnostic;
/// ```
pub(crate) fn closure_processing_failure(
    filename: &str,
    message: String,
    detail: String,
) -> Diagnostic {
    // What: the existing processing-failure finding, with the rule gap attached internally.
    // Why: the finding keeps its JSONL shape and status 2, and the closing line has its own words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const finding = processingFailure(filename, fileStart(), message);
    // finding.ruleGap = { rule: RULE, detail };
    // return finding;
    // ```
    let mut finding: Diagnostic = processing_failure(filename, file_start(), message);
    finding.rule_gap = Some(RuleGap {
        rule: String::from(RULE),
        detail,
    });
    return finding;
}

/// What:
///  The last lines of a tool's standard error.
/// Why:
///  Cargo prints build progress first and its explanation last.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tail(text: string, count: number): string;
/// ```
fn tail(
    text: &str,
    count: usize,
) -> String {
    let lines: Vec<&str> = text.lines().collect::<Vec<&str>>();
    let start: usize = lines.len().saturating_sub(count);
    return lines[start..].join("\n");
}

/// What:
///  Explain a `cargo dylint` run that exited unsuccessfully.
/// Why:
///  The explanation names the first compiler error when the records hold one,
///  and the end of cargo's own messages otherwise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function failureMessage(run: DylintRun, parsed: Parsed): string;
/// ```
fn failure_message(
    run: &DylintRun,
    parsed: &Parsed,
) -> String {
    let detail: String = match &parsed.compiler_error {
        Some(error) => format!("The first compiler error was:\n{error}"),
        None => format!(
            "The end of cargo's messages was:\n{}",
            tail(&run.stderr, 12)
        ),
    };
    return format!(
        "{RULE} could not check this package: `cargo dylint` exited with {}. The result is incomplete, so the run cannot be trusted. {detail}",
        run.status
    );
}

/// What:
///  Explain a `cargo dylint` run that exited successfully but printed none of cargo's records.
/// Why:
///  `cargo dylint` exits `0` without checking anything when it finds no library package to load,
///  which is what a library whose toolchain is absent ends in,
///  so a package that the compiler never saw would otherwise be reported as a package without closures.
///  The message names the causes the caller already knew,
///  as the sentences it built,
///  and quotes the end of cargo's own messages,
///  which is where a cause it did not know is said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function uncheckedMessage(run: DylintRun, subject: string, compilerSentence?: string, driverSentence?: string): string;
/// ```
fn unchecked_message(
    run: &DylintRun,
    subject: &str,
    compiler_sentence: Option<&str>,
    driver_sentence: Option<&str>,
) -> String {
    let known: String = format!(
        "{}{}",
        compiler_sentence.unwrap_or(""),
        driver_sentence.unwrap_or("")
    );
    let said: String = tail(&run.stderr, 12);
    let messages: &str = if said.is_empty() {
        "none"
    } else {
        said.as_str()
    };
    return format!(
        "{RULE} could not check {subject}: `cargo dylint` exited with {} and printed none of cargo's records, so nothing in this package was checked by this rule and a run without findings says nothing about its closures. The result is incomplete, so the run cannot be trusted. {known}The end of cargo's messages was:\n{messages}",
        run.status
    );
}

/// What:
///  Check one package that passed the machine-wide checks.
/// Why:
///  The order is manifest,
/// offline dependencies,
/// prerequisites,
/// then the run itself;
///  each can end the package early with a skip or a failure.
///  A run that exits successfully without printing one record is a failure too:
///  the compiler never saw the package,
///  and the sentences the caller built from the compiler check and the driver check name the causes when they
///  recorded one.
///  The `--debug` note is written only after both tests,
///  because a package that a failed run or a silent run left unchecked must not be reported as checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkPackage(package: ClosurePackage, context, compilerSentence?: string, driverSentence?: string, toolchain?: LibraryToolchain, sharedRoot?: Path, sharedNoted?: { value: boolean }): ClosureOutcome;
/// ```
pub(crate) fn check_package(
    package: &ClosurePackage,
    cargo: &Path,
    search: &OsString,
    targets: &Targets,
    cwd: &Path,
    compiler_sentence: Option<&str>,
    driver_sentence: Option<&str>,
    toolchain: Option<&LibraryToolchain>,
    shared_root: Option<&Path>,
    shared_noted: &mut bool,
) -> ClosureOutcome {
    let mut outcome: ClosureOutcome = ClosureOutcome::default();
    let Some(directory) = package.manifest.parent() else {
        return outcome;
    };
    let subject: String = display_name(directory, cwd);
    let manifest_name: String = display_name(&package.manifest, cwd);
    let prerequisites: Vec<Prerequisite> = match read_prerequisites(directory) {
        Ok(found) => found,
        Err(reason) => {
            // What: the prerequisite manifest failure, with the rule's closing line explaining the remedy.
            // Why: a malformed manifest stops this package before the compiler runs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // outcome.findings.push(closureProcessingFailure(
            //   manifestName,
            //   `${RULE} could not read the prerequisites of ${subject}: ${reason}`,
            //   `the prerequisite manifest of ${subject} cannot be read; fix or remove that file: ${reason}`,
            // ));
            // ```
            outcome.findings.push(closure_processing_failure(
                manifest_name.as_str(),
                format!("{RULE} could not read the prerequisites of {subject}: {reason}"),
                format!("the prerequisite manifest of {subject} cannot be read; fix or remove that file: {reason}"),
            ));
            return outcome;
        }
    };
    // What: the offline dependency probe, whose three answers are a warm cache, a cold one and a failure.
    // Why: only a cold cache is a prerequisite the package's own directory fills;
    // every other failure names nothing this machine can fetch and fails the run instead of skipping it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dependencies = dependenciesMissing(cargo, package.manifest);
    // ```
    match dependencies_missing(cargo, &package.manifest) {
        Dependencies::Warm => {}
        Dependencies::Cold(reason) => {
            // What: the cold-cache skip, whose closing line names the package and the fetch command.
            // Why: a cache the package directory fills is a skip a reader can act on without parsing JSONL.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // outcome.skips.push(skipFinding(
            //   manifestName, subject, reason, 'package-prerequisite',
            //   `the dependencies of ${subject} are not all in the cargo cache; run \`cargo fetch --locked\` in its directory with network access`,
            // ));
            // ```
            outcome.skips.push(skip_finding(
                manifest_name.as_str(),
                &subject,
                &reason,
                SkipCause::PackagePrerequisite,
                format!("the dependencies of {subject} are not all in the cargo cache; run `cargo fetch --locked` in its directory with network access").as_str(),
            ));
            return outcome;
        }
        Dependencies::Unreadable(reason) => {
            // What: the unreadable dependency answer, whose closing line names cargo's message as the place to look.
            // Why: this failure is not a missing prerequisite, so it is a processing failure a person must fix.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // outcome.findings.push(closureProcessingFailure(
            //   manifestName,
            //   `${RULE} could not check this package: ${reason}\nThe result is incomplete, so the run cannot be trusted.`,
            //   `cargo could not read or resolve the lockfile or manifest of ${subject}; fix what cargo's message in the finding above names`,
            // ));
            // ```
            outcome.findings.push(closure_processing_failure(
                manifest_name.as_str(),
                format!(
                    "{RULE} could not check this package: {reason}\nThe result is incomplete, so the run cannot be trusted."
                ),
                format!("cargo could not read or resolve the lockfile or manifest of {subject}; fix what cargo's message in the finding above names"),
            ));
            return outcome;
        }
    }
    let setup: PackageSetup = match prepare(
        prerequisites.as_slice(),
        directory,
        cargo,
        search.as_os_str(),
    ) {
        Readiness::Ready(ready) => ready,
        Readiness::Skipped(reason) => {
            // What: the missing-prerequisite skip, whose reason already states the cause and the remedy.
            // Why: the closing line reuses those plain words instead of inventing a second wording.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // outcome.skips.push(skipFinding(manifestName, subject, reason, 'package-prerequisite', reason));
            // ```
            outcome.skips.push(skip_finding(
                manifest_name.as_str(),
                &subject,
                &reason,
                SkipCause::PackagePrerequisite,
                &reason,
            ));
            return outcome;
        }
    };
    // What: the shared folder and built library for this run, or nothing when the shared place cannot be used.
    // Why: the shared folder lets later runs and other worktrees reuse the compiled dependencies and the rule's library,
    // while an unavailable cache falls back to the old `--path` way with one note.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prepared = preparePackageShared(cargo, package.library, package.manifest, search, toolchain, sharedRoot, sharedNoted);
    // outcome.notes.push(...prepared.notes);
    // const shared = prepared.run;
    // ```
    let prepared = prepare_package_shared(
        cargo,
        &package.library,
        &package.manifest,
        search,
        toolchain,
        shared_root,
        shared_noted,
    );
    outcome.notes.extend(prepared.notes);
    let shared = prepared.run;
    let run_result = run_dylint_with(
        cargo,
        &package.library,
        &package.manifest,
        &setup,
        search.as_os_str(),
        shared.as_ref(),
    );
    drop(shared);
    let run: DylintRun = match run_result {
        Ok(done) => done,
        Err(reason) => {
            // What: a cargo that would not start the closure check, with its remedy in the closing line.
            // Why: no compiler ran for this package, so the rule did not run at all.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // outcome.findings.push(closureProcessingFailure(
            //   manifestName,
            //   `${RULE} could not check this package: ${reason}`,
            //   `\`cargo dylint\` could not start for ${subject}; check that cargo and cargo-dylint are installed with \`pants --no-pantsd run //:chromapm.install\``,
            // ));
            // ```
            outcome.findings.push(closure_processing_failure(
                manifest_name.as_str(),
                format!("{RULE} could not check this package: {reason}"),
                format!("`cargo dylint` could not start for {subject}; check that cargo and cargo-dylint are installed with `pants --no-pantsd run //:chromapm.install`"),
            ));
            return outcome;
        }
    };
    let parsed: Parsed = parse_records(run.stdout.as_slice());
    outcome
        .findings
        .extend(findings_from(parsed.reports.as_slice(), directory, targets));
    if !run.success {
        // What: the compiler or cargo failure, with its closing line naming the rule and the remedy.
        // Why: this is the state a broken Dylint library leaves, where nobody saw the findings for days.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // outcome.findings.push(closureProcessingFailure(
        //   manifestName,
        //   failureMessage(run, parsed),
        //   `\`cargo dylint\` exited with ${run.status}, so the Dylint library or the package it checks could not be built; read the core/processing-failure finding above for the compiler's or cargo's messages, fix that cause, then rerun the linter`,
        // ));
        // ```
        outcome.findings.push(closure_processing_failure(
            manifest_name.as_str(),
            failure_message(&run, &parsed),
            format!("`cargo dylint` exited with {}, so the Dylint library or the package it checks could not be built; read the core/processing-failure finding above for the compiler's or cargo's messages, fix that cause, then rerun the linter", run.status),
        ));
        return outcome;
    }
    if parsed.records == 0 {
        // What: the silent-run failure, with a closing line saying nothing was checked and what to do.
        // Why: a run that printed no cargo record never reached the compiler and is not a pass.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // outcome.findings.push(closureProcessingFailure(
        //   manifestName,
        //   uncheckedMessage(run, subject, compilerSentence, driverSentence),
        //   `\`cargo dylint\` exited with ${run.status} and printed none of cargo's records, so nothing in the package was checked; read the core/processing-failure finding above for cargo's messages, fix that cause, then rerun the linter`,
        // ));
        // ```
        outcome.findings.push(closure_processing_failure(
            manifest_name.as_str(),
            unchecked_message(&run, subject.as_str(), compiler_sentence, driver_sentence),
            format!("`cargo dylint` exited with {} and printed none of cargo's records, so nothing in the package was checked; read the core/processing-failure finding above for cargo's messages, fix that cause, then rerun the linter", run.status),
        ));
        return outcome;
    }
    outcome.notes.push(format!(
        "{RULE} checked {subject}: {} report(s) from the compiler",
        parsed.reports.len()
    ));
    return outcome;
}

/// What:
///  Merge one package's outcome into the step's outcome.
/// Why:
///  A package outcome has the same three parts as the step's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function absorb(total: ClosureOutcome, part: ClosureOutcome): void;
/// ```
pub(crate) fn absorb(
    total: &mut ClosureOutcome,
    part: ClosureOutcome,
) {
    total.findings.extend(part.findings);
    total.skips.extend(part.skips);
    total.notes.extend(part.notes);
}
