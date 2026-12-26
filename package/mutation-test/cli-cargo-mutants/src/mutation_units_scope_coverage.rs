//! What:
//!  Host-side mutant listing and the proof that a product's scopes hold every mutant.
//! Why:
//!  `cargo mutants --list` names every mutant once,
//!  and each scope's listing plus the unscoped listing are kept as evidence under one
//!  disposable coverage directory.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { checkScopeCoverage, listMutants } from './scope-tools.ts';
//! ```

/// Import the ordered JSON evidence writer and pretty renderer.
use crate::campaign_record_json_write::{
    evidence_json,
    stringify_pretty,
};
/// Import the one-pass character check for scope option names.
use crate::mutation_arguments_character_sets::uses_only;
/// Import the typed command call and runner seam.
use crate::mutation_units_command::{
    CommandCall,
    CommandRunner,
    SharedCommandRunner,
};
/// Import the failure carrier returned by listing and evidence writes.
use crate::mutation_units_failure::MutationUnitsError;
/// Import the pure scope option helpers and coverage summary.
use crate::mutation_units_scope_options::{
    CoverageSummary,
    EVIDENCE_NAME_CHARACTERS,
    ScopeListing,
    coverage_summary,
    coverage_summary_js_value,
    quoted_scope_option,
};
/// Import the shared repository-wide mutant exclusions.
use crate::rust_module_excluded_mutants::exclusion_arguments;
/// Import the ordered set used to catch duplicate scope options.
use std::collections::HashSet;
/// Import filesystem directory and file writers for evidence.
use std::fs;
/// Import path types for evidence files.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `ScopeCoverageRequest` carries every input of one coverage proof.
///  `String` and `Vec` own the paths and options because the async check writes evidence after
///  several awaited listings.
/// Why:
///  Passing one typed request keeps evidence root,
///  exclusions,
///  unscoped selection and scopes from drifting apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Request = {
///   scopes: readonly (readonly [string, readonly string[]])[];
///   unscopedSelect: readonly string[];
///   additionalExclusions: readonly string[];
///   evidenceRoot: string;
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopeCoverageRequest {
    /// Scope option names and their cargo-mutants selection options.
    pub scopes: Vec<ScopeListing>,
    /// Options of the unscoped listing.
    pub unscoped_select: Vec<String>,
    /// Product exclusions added after the repository-wide kinds.
    pub additional_exclusions: Vec<String>,
    /// Directory that keeps the evidence directory of this run.
    pub evidence_root: String,
}

/// What:
///  `ScopeCoverageResult` holds the written summary and evidence directory of a successful proof.
/// Why:
///  Callers can inspect or print the kept evidence without rereading files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { summary: CoverageSummary; evidenceDirectory: string }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopeCoverageResult {
    /// Counts and differences of the listings.
    pub summary: CoverageSummary,
    /// Disposable directory holding the evidence files.
    pub evidence_directory: PathBuf,
}

/// What:
///  List one scope's mutant names with `cargo mutants --list`.
///  `select` and `additional_exclusions` are borrowed slices because the caller keeps them.
/// Why:
///  The command line is built in the same order as TypeScript,
///  including repository-wide exclusions before product exclusions and selection options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = await runCaptured({
///   program: 'cargo',
///   args: ['mutants','--list','--no-config', ...exclusionArguments(additionalExclusions), ...select],
///   capture: true,
/// });
/// ```
pub async fn list_mutants(
    select: &[String],
    additional_exclusions: &[String],
    runner: &mut dyn CommandRunner,
) -> Result<Vec<String>, MutationUnitsError> {
    // What: Start the argument list with the fixed listing flags.
    // Why: Every scoped task lists the same way cargo-mutants documents.
    let mut args: Vec<String> = vec![
        String::from("mutants"),
        String::from("--list"),
        String::from("--no-config"),
    ];
    // What: Append repository-wide then product exclusions.
    // Why: Excluded mutant kinds stay identical to every other campaign command.
    args.extend(exclusion_arguments(additional_exclusions));
    // What: Append the scope's own selection options unchanged.
    // Why: The caller decides whether it scopes by file, expression or nothing.
    args.extend(select.to_vec());
    // What: Build the captured cargo call with the inherited environment.
    // Why: The caller's PATH and cargo configuration select the toolchain.
    let call: CommandCall = CommandCall {
        program: String::from("cargo"),
        args,
        capture: true,
        environment: None,
    };
    // What: Await the listing result through the injected runner.
    // Why: Tests replay inert listings while production runs the shared runner.
    let result = runner.run(call).await?;
    // What: Refuse a nonzero cargo exit with its raw stderr.
    // Why: The captured failure sentence includes the status and stderr unchanged.
    if result.status != 0 {
        return Err(MutationUnitsError::tooling(format!(
            "cargo mutants --list failed (status {}): {}",
            result.status, result.stderr
        )));
    }
    // What: Split the listing on newlines and keep non-empty lines.
    // Why: A trailing newline does not name a mutant.
    let mut names: Vec<String> = Vec::<String>::new();
    for line in result.stdout.split('\n') {
        if !line.is_empty() {
            names.push(String::from(line));
        }
    }
    return Ok(names);
}

/// What:
///  List one scope's mutants through the shared command runner.
/// Why:
///  This is the production integration point for actual execution later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await listMutants({ select, additionalExclusions });
/// ```
pub async fn list_mutants_with_shared_runner(
    select: &[String],
    additional_exclusions: &[String],
) -> Result<Vec<String>, MutationUnitsError> {
    // What: Build the stateless shared command runner.
    // Why: Production listings start cargo through the shared program-watching library.
    let mut runner: SharedCommandRunner = SharedCommandRunner;
    // What: Delegate to the injectable listing function.
    // Why: One implementation covers stand-in and production calls.
    return list_mutants(select, additional_exclusions, &mut runner).await;
}

/// What:
///  Write one evidence text file and turn an operating-system write failure into an unexpected error.
/// Why:
///  Evidence files are small local writes whose failure is a host problem,
///  not a person's option.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(path, text);
/// ```
fn write_evidence(
    path: &Path,
    text: &str,
) -> Result<(), MutationUnitsError> {
    // What: Match the filesystem write result.
    // Why: A failure keeps its operating-system text in an unexpected error.
    return match fs::write(path, text) {
        Ok(_) => Ok(()),
        Err(error) => Err(MutationUnitsError::unexpected("Error", error.to_string())),
    };
}

/// What:
///  Prove that the scopes together hold every mutant of the unscoped listing,
///  keep every listing as evidence and report the summary.
/// Why:
///  The scope option names are checked before anything is listed or written,
///  every listing is kept as a text file,
///  and the summary decides whether the scopes are exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await checkScopeCoverage({ scopes, unscopedSelect, additionalExclusions, evidenceRoot });
/// ```
pub async fn check_scope_coverage(
    request: &ScopeCoverageRequest,
    runner: &mut dyn CommandRunner,
    report: &mut dyn FnMut(&str),
) -> Result<ScopeCoverageResult, MutationUnitsError> {
    // What: Remember scope names already seen for duplicate rejection.
    // Why: Two scopes with one name would overwrite the same evidence file.
    let mut seen_names: HashSet<String> = HashSet::<String>::new();
    // What: Validate every scope option before creating or writing anything.
    // Why: An invalid name must not leave evidence behind or run cargo.
    for scope in &request.scopes {
        // What: Check the two leading hyphens of a long flag.
        // Why: The option name is what follows them.
        let named: bool = scope.option.starts_with("--");
        // What: Take the name after the two hyphens when present.
        // Why: Only a named option has a safe evidence file stem.
        let name: &str = scope.option.strip_prefix("--").unwrap_or_default();
        // What: Check that the name is non-empty and uses safe file-name characters.
        // Why: A slash or dot would escape the evidence directory.
        let safe_name: bool = !name.is_empty() && uses_only(name, EVIDENCE_NAME_CHARACTERS);
        if !named || !safe_name {
            // What: Quote the rejected option the way the captured message did.
            // Why: The message shows the exact option text.
            let shown: String = quoted_scope_option(scope.option.as_str());
            return Err(MutationUnitsError::tooling(format!(
                "A scope option name must be -- followed by letters, digits, hyphens or underscores, got {shown}."
            )));
        }
        // What: Reject a scope option listed more than once.
        // Why: The second scope would overwrite the first evidence file.
        if seen_names.contains(name) {
            return Err(MutationUnitsError::tooling(format!(
                "Scope option {} is listed more than once; both would write {name}.txt.",
                scope.option
            )));
        }
        seen_names.insert(String::from(name));
    }
    // What: Create the evidence root recursively.
    // Why: The disposable coverage directory lives under it.
    if let Err(error) = fs::create_dir_all(Path::new(request.evidence_root.as_str())) {
        return Err(MutationUnitsError::unexpected("Error", error.to_string()));
    }
    // What: Make one random coverage directory under the evidence root.
    // Why: Each check keeps its listing files outside any previous run.
    let evidence_directory: PathBuf = match tempfile::Builder::new()
        .prefix("coverage-")
        .tempdir_in(request.evidence_root.as_str())
    {
        Ok(directory) => directory.keep(),
        Err(error) => {
            return Err(MutationUnitsError::unexpected("Error", error.to_string()));
        }
    };
    // What: List the unscoped mutants first.
    // Why: Every scope listing is compared with this oracle.
    let all: Vec<String> = list_mutants(
        request.unscoped_select.as_slice(),
        request.additional_exclusions.as_slice(),
        runner,
    )
    .await?;
    // What: Write the unscoped names one per line with a final newline.
    // Why: The evidence keeps the exact listing text.
    let unscoped_text: String = format!("{}\n", all.join("\n"));
    write_evidence(
        evidence_directory.join("unscoped.txt").as_path(),
        unscoped_text.as_str(),
    )?;
    // What: List each scope in order and write its evidence file.
    // Why: The summaries and comparison use these names in scope order.
    let mut listings: Vec<(String, Vec<String>)> = Vec::<(String, Vec<String>)>::new();
    for scope in &request.scopes {
        // What: List this scope's mutants through the injected runner.
        // Why: A failed listing stops before summary writing.
        let names: Vec<String> = list_mutants(
            scope.select.as_slice(),
            request.additional_exclusions.as_slice(),
            runner,
        )
        .await?;
        // What: Take the scope's evidence stem from its option without leading hyphens.
        // Why: The validated name is safe as a file name.
        let stem: &str = scope
            .option
            .strip_prefix("--")
            .unwrap_or(scope.option.as_str());
        // What: Write the scope names one per line with a final newline.
        // Why: Each scope has its own text evidence file.
        let names_text: String = format!("{}\n", names.join("\n"));
        let file_name: String = format!("{stem}.txt");
        write_evidence(
            evidence_directory.join(file_name.as_str()).as_path(),
            names_text.as_str(),
        )?;
        listings.push((scope.option.clone(), names));
    }
    // What: Compare the union of all scopes with the unscoped listing.
    // Why: Outside, unknown or repeated unscoped names mean the scopes are not exact.
    let summary: CoverageSummary = coverage_summary(all.as_slice(), listings.as_slice());
    // What: Render the summary once as ordered JSON.
    // Why: The same value feeds the evidence file and the printed report.
    let summary_value = coverage_summary_js_value(&summary);
    // What: Write the pretty JSON summary with its final newline.
    // Why: Evidence readers expect the exact two-space layout.
    let summary_text: String = evidence_json(&summary_value);
    write_evidence(
        evidence_directory.join("summary.json").as_path(),
        summary_text.as_str(),
    )?;
    // What: Report the summary and evidence location before judging coverage.
    // Why: The TypeScript function printed both before throwing on a mismatch.
    report(stringify_pretty(&summary_value).as_str());
    report(format!("Coverage evidence: {}", evidence_directory.display()).as_str());
    // What: Check for any coverage disagreement.
    // Why: Any outside name, unknown name or repeated unscoped name refuses the proof.
    let exact: bool = summary.outside.is_empty()
        && summary.unknown.is_empty()
        && summary.unscoped_distinct == summary.unscoped;
    if !exact {
        return Err(MutationUnitsError::tooling(format!(
            "The scopes do not hold exactly the unscoped mutants: {} outside every scope, {} not in the unscoped listing; inspect {}.",
            summary.outside.len(),
            summary.unknown.len(),
            evidence_directory.display()
        )));
    }
    // What: Return the written summary and kept evidence directory.
    // Why: The caller can name the evidence it just checked.
    return Ok(ScopeCoverageResult {
        summary,
        evidence_directory,
    });
}

/// What:
///  Run a coverage proof through the shared cargo command runner and a caller-supplied reporter.
/// Why:
///  This is the production integration point for actual execution later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await checkScopeCoverage({ scopes, unscopedSelect, additionalExclusions, evidenceRoot });
/// ```
pub async fn check_scope_coverage_with_shared_runner(
    request: &ScopeCoverageRequest,
    report: &mut dyn FnMut(&str),
) -> Result<ScopeCoverageResult, MutationUnitsError> {
    // What: Build the stateless shared command runner.
    // Why: Production listings start cargo through the shared program-watching library.
    let mut runner: SharedCommandRunner = SharedCommandRunner;
    // What: Delegate to the injectable coverage check.
    // Why: One implementation covers stand-in and production calls.
    return check_scope_coverage(request, &mut runner, report).await;
}
