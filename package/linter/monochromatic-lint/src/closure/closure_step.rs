//! What:
//!  The closure check as a step of a lint run:
//!  run the Dylint library once per selected Cargo package and turn its reports into findings.
//! Why:
//!  `avoidable_closure` needs the types and captures that only the compiler knows,
//!  so the linter asks the compiler through `cargo dylint` after the per-file rules have run.
//!  A package whose prerequisites are missing on the machine is skipped with a warning finding that names the package
//!  and the command that fixes it,
//!  so a skip is counted like any warning and never hides behind a green run,
//!  and a package that cannot be checked for any other reason fails the run with status 2.
//!  A check that exited `0` without printing one record of a compile is one of those:
//!  the package was never seen by the compiler.
//!  Every skip and failure carries the rule's closing line,
//!  so the end of the run names the rule,
//!  the plain cause and what to do even when a finding is hidden.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ClosureOutcome = { findings: Diagnostic[]; skips: Diagnostic[]; notes: string[] };
//! function runClosureStep(plans: FilePlan[], cwd: Path, fix: boolean): ClosureOutcome;
//! ```

/// Re-export the outcome a step collects,
///  so the caller of the step asks this module for it.
pub use crate::closure::closure_step_package::ClosureOutcome;
/// Import the per-package steps the step runs and merges.
use crate::closure::closure_step_package::{
    SkipCause,
    absorb,
    check_package,
    closure_processing_failure,
    skip_packages,
};
/// Import the processes,
///  the grouping and the failure finding of the check.
use crate::{
    closure::closure_cargo::{
        CompilerCheck,
        ProbeFailure,
        cargo_program,
        compiler_check,
        compiler_program_for,
        dylint_probe,
    },
    closure::closure_driver::{
        DriverGaps,
        DriverSite,
        driver_site_from_environment,
        gaps_hold_library,
        unknown_reason,
    },
    closure::closure_driver_gaps::driver_gaps,
    closure::closure_findings::{
        RULE,
        Targets,
        targets_of,
    },
    closure::closure_packages::{
        ClosurePackage,
        group_packages,
    },
    closure::closure_shared::shared_cache_root,
    diagnostic::Diagnostic,
    run_plan::FilePlan,
};
/// Import the borrowed operating-system string and native paths.
use std::{
    ffi::OsString,
    path::{
        Path,
        PathBuf,
    },
};

/// What:
///  The packages that are checked with one Dylint library.
/// Why:
///  A missing driver belongs to a library,
///  and a named loop is the selection that `filter` would make with a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packagesOfLibrary(packages: ClosurePackage[], library: Path): ClosurePackage[];
/// ```
fn packages_of_library<'packages>(
    packages: &'packages [ClosurePackage],
    library: &Path,
) -> Vec<&'packages ClosurePackage> {
    let mut chosen: Vec<&ClosurePackage> = Vec::<&ClosurePackage>::new();
    for package in packages {
        if package.library.as_path() == library {
            chosen.push(package);
        }
    }
    return chosen;
}

/// What:
///  Report libraries named in configuration that do not exist.
/// Why:
///  A missing library directory is a configuration error of the repository,
/// not a missing prerequisite of the machine,
///  so it fails the run once per library instead of skipping silently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function missingLibraries(packages: ClosurePackage[]): Diagnostic[];
/// ```
fn missing_libraries(packages: &[ClosurePackage]) -> Vec<Diagnostic> {
    let mut reported: Vec<PathBuf> = Vec::<PathBuf>::new();
    let mut findings: Vec<Diagnostic> = Vec::<Diagnostic>::new();
    for package in packages {
        if package.library.join("Cargo.toml").is_file() || reported.contains(&package.library) {
            continue;
        }
        reported.push(package.library.clone());
        // What: the missing-library configuration error, with the rule's closing line naming the bad option.
        // Why: a configured rule whose library directory has no manifest did not run at all.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // findings.push(closureProcessingFailure(
        //   configuration,
        //   `${RULE} option library names ${library}, which holds no Cargo.toml of a Dylint library; ...`,
        //   `the configured library directory ${library} has no Cargo.toml of a Dylint library; fix the \`library\` option`,
        // ));
        // ```
        findings.push(closure_processing_failure(
            package.configuration.as_str(),
            format!(
                "{RULE} option library names {}, which holds no Cargo.toml of a Dylint library; no package was checked with it. Fix the path, which is resolved against this configuration's base folder: the working directory for `--config`, and the file's own folder for a discovered configuration.",
                package.library.display()
            ),
            format!("the configured library directory {} has no Cargo.toml of a Dylint library; fix the `library` option", package.library.display()),
        ));
    }
    return findings;
}

/// What:
///  Turn one unknown driver reason into the sentence a silent package reports.
/// Why:
///  A package that prints no record must name the cause already known,
///  and a named function keeps the optional mapping free of a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function uncheckedSentence(reason: string): string { return `The Dylint driver check could not be made: ${reason}. `; }
/// ```
fn unchecked_sentence(reason: &str) -> String {
    // What: the sentence itself, built from the reason string.
    // Why: the unchecked message quotes it when the compiler never saw the package.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `The Dylint driver check could not be made: ${reason}. `;
    // ```
    return format!("The Dylint driver check could not be made: {reason}. ");
}

/// What:
///  Run the closure check for the packages that the plans select.
/// Why:
///  The step is skipped under `--fix`,
///  because the lint has no machine fix and a rewritten file would make the compiler's positions stale.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runClosureStep(plans: FilePlan[], cwd: Path, fix: boolean): ClosureOutcome;
/// ```
pub fn run_closure_step(
    plans: &[FilePlan],
    cwd: &Path,
    fix: bool,
) -> ClosureOutcome {
    return run_closure_step_with(plans, cwd, fix, &cargo_program());
}

/// What:
///  Run the closure check with a given `cargo` program.
/// Why:
///  The program is chosen by the machine through an environment variable;
///  taking it as an argument lets tests run the whole step against a stub without changing the process environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runClosureStepWith(plans: FilePlan[], cwd: Path, fix: boolean, cargo: Path): ClosureOutcome;
/// ```
pub fn run_closure_step_with(
    plans: &[FilePlan],
    cwd: &Path,
    fix: bool,
    cargo: &Path,
) -> ClosureOutcome {
    return run_closure_step_at(plans, cwd, fix, cargo, &driver_site_from_environment());
}

/// What:
///  Run the closure check with a given `cargo` program and the machine facts of the driver check.
/// Why:
///  The driver cache and the program that names the active toolchain come from the environment in production;
///  tests pass them explicitly so no test changes process-wide variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runClosureStepAt(plans: FilePlan[], cwd: Path, fix: boolean, cargo: Path, site: DriverSite): ClosureOutcome;
/// ```
pub fn run_closure_step_at(
    plans: &[FilePlan],
    cwd: &Path,
    fix: bool,
    cargo: &Path,
    site: &DriverSite,
) -> ClosureOutcome {
    return run_closure_step_at_with(plans, cwd, fix, cargo, site, compiler_program_for(cargo));
}

/// What:
///  Run the closure check with a given `cargo`,
///  driver facts and compiler program.
/// Why:
///  The compiler is its own parameter so a control can pass a stand-in
///  and reach the arm that reads a compiler which exists and cannot answer,
///  which the machine's own name for `cargo` otherwise decides.
///  Nothing means the machine's compiler is not the one to ask,
///  which is the case when a replacement `cargo` stands for the whole toolchain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runClosureStepAtWith(plans: FilePlan[], cwd: Path, fix: boolean, cargo: Path, site: DriverSite, compiler: Path | undefined): ClosureOutcome;
/// ```
pub fn run_closure_step_at_with(
    plans: &[FilePlan],
    cwd: &Path,
    fix: bool,
    cargo: &Path,
    site: &DriverSite,
    compiler: Option<&Path>,
) -> ClosureOutcome {
    let mut outcome: ClosureOutcome = ClosureOutcome::default();
    if fix {
        outcome.notes.push(format!("{RULE} is not run under --fix"));
        return outcome;
    }
    let grouping = group_packages(plans, cwd);
    outcome.notes.extend(grouping.notes);
    if grouping.packages.is_empty() {
        return outcome;
    }
    let library_failures: Vec<Diagnostic> = missing_libraries(grouping.packages.as_slice());
    if !library_failures.is_empty() {
        outcome.findings.extend(library_failures);
        return outcome;
    }
    let probe: Result<String, ProbeFailure> = dylint_probe(cargo);
    if let Err(ProbeFailure::Broken(reason)) = &probe {
        // What: the broken-probe failure, with a plain closing line telling the reader to reinstall the tools.
        // Why: a cargo that cannot answer `cargo dylint --version` means the rule did not run for any package.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // outcome.findings.push(closureProcessingFailure(
        //   configuration,
        //   `${RULE} could not check any package, and fails instead of skipping because nothing was checked: ${reason}`,
        //   '`cargo dylint --version` could not run because cargo or cargo-dylint is broken or older than the lock; run `pants --no-pantsd run //:chromapm.install` to reinstall the locked tools',
        // ));
        // ```
        outcome.findings.push(closure_processing_failure(
            grouping.packages[0].configuration.as_str(),
            format!(
                "{RULE} could not check any package, and fails instead of skipping because nothing was checked: {reason}"
            ),
            String::from("`cargo dylint --version` could not run because cargo or cargo-dylint is broken or older than the lock; run `pants --no-pantsd run //:chromapm.install` to reinstall the locked tools"),
        ));
        return outcome;
    }
    // What: the compiler check, whose answer can be a gap, a check that could not be made, or nothing at all.
    // Why: a missing component is a machine gap that skips every package;
    // a compiler that could not be read says nothing is absent,
    // so its cause is kept as a note and as the sentence a package that printed no record reports.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let compilerSentence: string | undefined;
    // let machineGap = probe.kind === 'absent' ? probe.reason : undefined;
    // ```
    let mut compiler_sentence: Option<String> = None;
    let machine_gap: Option<String> = match &probe {
        Err(failure) => Some(failure.reason().to_string()),
        Ok(_) => match compiler {
            None => None,
            Some(program) => match compiler_check(program) {
                CompilerCheck::Ready => None,
                CompilerCheck::Missing(reason) => Some(reason),
                CompilerCheck::Unreadable(reason) => {
                    outcome
                        .notes
                        .push(format!("the compiler check did not run: {reason}"));
                    compiler_sentence =
                        Some(format!("The compiler check could not be made: {reason}. "));
                    None
                }
            },
        },
    };
    if let Some(reason) = machine_gap {
        let everything: Vec<&ClosurePackage> =
            grouping.packages.iter().collect::<Vec<&ClosurePackage>>();
        // What: a machine-wide gap is a cause the record of 2026-11-29 names on neither side,
        //  so its packages keep the status a skip had.
        // Why: the decision gives the missing driver a status of its own and leaves every other cause as it was,
        // and a machine without `cargo-dylint` is not a driver gap.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // outcome.skips.push(...skipPackages(everything, reason, cwd, 'package-prerequisite', reason));
        // ```
        outcome.skips.extend(skip_packages(
            everything.as_slice(),
            reason.as_str(),
            cwd,
            SkipCause::PackagePrerequisite,
            reason.as_str(),
        ));
        return outcome;
    }
    let gaps: DriverGaps = driver_gaps(
        grouping.packages.as_slice(),
        cargo,
        site,
        probe.unwrap_or_default().as_str(),
        cwd,
    );
    outcome.notes.extend(gaps.notes.iter().cloned());
    for gap in &gaps.gaps {
        let affected: Vec<&ClosurePackage> =
            packages_of_library(grouping.packages.as_slice(), &gap.library);
        // What: every `DriverState::Missing` is a driver gap, and it is the cause the owner gave a status on 2026-11-29.
        // Why: the cause is known here, where the finding is built,
        //  and carrying it on the finding is what the status reads;
        //  the message keeps its words, so nothing a consumer parses changes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // outcome.skips.push(...skipPackages(affected, gap.reason, cwd, 'missing-driver', gap.reason));
        // ```
        outcome.skips.extend(skip_packages(
            affected.as_slice(),
            gap.reason.as_str(),
            cwd,
            SkipCause::MissingDriver,
            gap.reason.as_str(),
        ));
    }
    let targets: Targets = targets_of(plans);
    let search: OsString = std::env::var_os("PATH").unwrap_or_default();
    let shared_root: Option<PathBuf> = match site.scratch.as_ref() {
        Some(scratch) => Some(shared_cache_root(scratch)),
        None => None,
    };
    let mut shared_noted: bool = false;
    for package in &grouping.packages {
        if gaps_hold_library(gaps.gaps.as_slice(), &package.library) {
            continue;
        }
        // What: the driver check's unknown reason turned into an optional sentence for a silent run.
        // Why: a package that prints no record must name the cause already known, and the named function keeps the mapping closure-free.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const unchecked = unknownReason(...)?.map(uncheckedSentence);
        // ```
        let unchecked: Option<String> =
            unknown_reason(gaps.unknown.as_slice(), &package.library).map(unchecked_sentence);
        absorb(
            &mut outcome,
            check_package(
                package,
                cargo,
                &search,
                &targets,
                cwd,
                compiler_sentence.as_deref(),
                unchecked.as_deref(),
                gaps.toolchain_for(&package.library),
                shared_root.as_deref(),
                &mut shared_noted,
            ),
        );
    }
    return outcome;
}

/// Step controls stay outside release artifacts.
#[cfg(test)]
#[path = "closure_step_tests.rs"]
mod tests;
