//! What:
//!  Replay and unit controls for mutant listing and coverage evidence proof.
//! Why:
//!  The captured rows pin cargo arguments,
//!  evidence files,
//!  printed lines and exact mismatch refusals without starting a campaign.

use std::fs;
use std::future::Future;
use std::path::{
    Path,
    PathBuf,
};
use std::pin::Pin;

#[path = "mutation_units_support/fixture_basics.rs"]
mod fixture_basics;
#[path = "mutation_units_support/string_reader.rs"]
mod string_reader;
#[path = "mutation_units_support/scripted_command_runner.rs"]
mod scripted_command_runner;

use fixture_basics::{
    load_fixture,
    text_field,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_command::{
    CapturedResult,
    CommandCall,
    CommandRunner,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_failure::MutationUnitsError;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_scope_coverage::{
    ScopeCoverageRequest,
    check_scope_coverage,
    list_mutants,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_scope_options::ScopeListing;
use scripted_command_runner::ScriptedCommandRunner;
use serde_json::{
    Map,
    Value,
};
use string_reader::string_list;

/// Inert cargo-mutants lister that answers from the argument text.
struct FakeCargoRunner {
    /// Recorded argument arrays in call order.
    calls: Vec<Vec<String>>,
}

impl CommandRunner for FakeCargoRunner {
    fn run<'call>(
        &'call mut self,
        call: CommandCall,
    ) -> Pin<Box<dyn Future<Output = Result<CapturedResult, MutationUnitsError>> + Send + 'call>> {
        return Box::pin(async move {
            // What: Record the complete cargo argument array.
            // Why: The corpus pins exclusions and selection order.
            self.calls.push(call.args.clone());
            // What: Join the arguments like the capture shell's `$*`.
            // Why: The captured stand-in chose output by the argument text.
            let joined: String = call.args.join(" ");
            // What: Answer according to the same branches as the capture stand-in.
            // Why: Successful,
            //  outside,
            //  unknown and duplicate cases need different listings.
            let stdout: &str = if joined.contains("src/dup.rs") {
                "a\na\nb\n"
            } else if joined.contains("src/rules.rs") {
                "b\n"
            } else if joined.contains("src/core.rs") {
                "a\n"
            } else {
                "a\nb\n"
            };
            return Ok(CapturedResult {
                status: 0,
                signal: String::new(),
                stdout: String::from(stdout),
                stderr: String::new(),
            });
        });
    }
}

/// Read one evidence directory's files into a JSON object.
fn evidence_files_json(directory: &Path) -> (Vec<String>, Value) {
    // What: Collect file names in sorted order.
    // Why: Directory iteration order is not deterministic.
    let mut names: Vec<String> = Vec::<String>::new();
    for entry in fs::read_dir(directory).expect("evidence directory readable") {
        let readable = entry.expect("evidence entry readable");
        names.push(
            readable
                .file_name()
                .into_string()
                .expect("evidence name is UTF-8"),
        );
    }
    names.sort();
    // What: Read each sorted file into a JSON object.
    // Why: Captured evidence compares exact file text.
    let mut object = Map::new();
    for name in &names {
        let text: String = fs::read_to_string(directory.join(name))
            .expect("evidence file readable");
        object.insert(name.clone(), Value::String(text));
    }
    return (names, Value::Object(object));
}

/// Replace the random evidence path in one text with the fixture placeholder.
fn normalized_text(
    text: &str,
    evidence_path: Option<&Path>,
) -> String {
    return match evidence_path {
        Some(path) => text.replace(
            path.to_string_lossy().as_ref(),
            "<EVIDENCE>",
        ),
        None => String::from(text),
    };
}

/// Every captured coverage proof case matches the Rust implementation.
#[tokio::test]
async fn captured_coverage_cases_match_the_fixture() {
    // What: Create a disposable fixture parent under the package build directory.
    // Why: Tests never write evidence into the workspace or home directory.
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("test-fixtures");
    fs::create_dir_all(base.as_path()).expect("fixture base directory");
    // What: Load the committed scope-tools corpus.
    // Why: Coverage rows name every input and expected evidence.
    let root: Value = load_fixture("scope-tools.json");
    // What: Read every coverage case row.
    // Why: Only checkScopeCoverage rows belong to this proof.
    let cases = root
        .get("cases")
        .and_then(Value::as_array)
        .expect("scope fixture cases");
    let mut row_index: usize = 0;
    for row in cases {
        if text_field(row, "function") != "checkScopeCoverage" {
            continue;
        }
        // What: Read the row identity and inputs.
        // Why: Ids identify failures while inputs become the typed request.
        let id: &str = text_field(row, "id");
        let input: &Value = row.get("input").expect("coverage row input");
        let expected: &Value = row
            .get("expected")
            .expect("coverage row expected");
        // What: Parse each scope pair into the typed listing.
        // Why: The request API takes typed scope records.
        let mut scopes: Vec<ScopeListing> = Vec::<ScopeListing>::new();
        for pair in input
            .get("scopes")
            .and_then(Value::as_array)
            .expect("coverage scopes array")
        {
            let fields = pair.as_array().expect("scope pair array");
            scopes.push(ScopeListing {
                option: String::from(
                    fields[0].as_str().expect("scope option text"),
                ),
                select: string_list(&fields[1]),
            });
        }
        // What: Build a disposable directory for this row's evidence root.
        // Why: Each row starts without an existing evidence directory.
        let row_dir = tempfile::Builder::new()
            .prefix("mutation-units-coverage-")
            .tempdir_in(base.as_path())
            .expect("coverage row directory");
        let evidence_root_path: PathBuf = row_dir.path().join("evidence");
        let request = ScopeCoverageRequest {
            scopes,
            unscoped_select: string_list(
                input
                    .get("unscopedSelect")
                    .expect("unscoped select"),
            ),
            additional_exclusions: string_list(
                input
                    .get("additionalExclusions")
                    .expect("additional exclusions"),
            ),
            evidence_root: evidence_root_path.to_string_lossy().into_owned(),
        };
        // What: Create the inert cargo runner and report recorder for this row.
        // Why: No real cargo process runs and printed lines are compared.
        let mut runner = FakeCargoRunner {
            calls: Vec::new(),
        };
        let mut report_lines: Vec<String> = Vec::<String>::new();
        let outcome = {
            let mut report = |line: &str| {
                report_lines.push(String::from(line));
            };
            check_scope_coverage(&request, &mut runner, &mut report).await
        };
        // What: Check whether the evidence root was created.
        // Why: Invalid scope names must be rejected before any directory is made.
        let evidence_root_exists: bool = evidence_root_path.exists();
        assert_eq!(
            evidence_root_exists,
            expected["evidenceRootExists"]
                .as_bool()
                .expect("evidenceRootExists is a boolean"),
            "{id}: evidence root existence differs"
        );
        // What: Locate the one random coverage directory when the root exists.
        // Why: Printed lines and error text name that directory.
        let mut evidence_path: Option<PathBuf> = None;
        if evidence_root_exists {
            let mut directories: Vec<PathBuf> = Vec::<PathBuf>::new();
            for entry in fs::read_dir(evidence_root_path.as_path())
                .expect("evidence root readable")
            {
                let readable = entry.expect("evidence entry readable");
                if readable
                    .file_type()
                    .expect("entry type readable")
                    .is_dir()
                {
                    directories.push(readable.path());
                }
            }
            assert_eq!(directories.len(), 1, "{id}: one coverage directory");
            evidence_path = Some(directories[0].clone());
        }
        // What: Compare normalized report lines in order.
        // Why: The summary and evidence line are printed before any refusal.
        let normalized_report: Value = Value::Array(
            report_lines
                .iter()
                .map(|line| {
                    return Value::String(normalized_text(
                        line.as_str(),
                        evidence_path.as_deref(),
                    ));
                })
                .collect::<Vec<Value>>(),
        );
        assert_eq!(normalized_report, expected["report"], "{id}: report lines differ");
        // What: Compare the outcome or the normalized rejection.
        // Why: The error names the evidence directory after checking coverage.
        match outcome {
            Ok(result) => {
                assert_eq!(expected["ok"], Value::Bool(true), "{id}: expected rejection");
                assert_eq!(
                    Some(result.evidence_directory.as_path()),
                    evidence_path.as_deref(),
                    "{id}: returned evidence directory differs"
                );
            }
            Err(error) => {
                assert_eq!(expected["ok"], Value::Bool(false), "{id}: expected success");
                let expected_error = expected
                    .get("error")
                    .expect("coverage rejection has an error");
                assert_eq!(
                    error.name(),
                    text_field(expected_error, "name"),
                    "{id}: error name differs"
                );
                assert_eq!(
                    normalized_text(error.message(), evidence_path.as_deref()),
                    text_field(expected_error, "message"),
                    "{id}: error message differs"
                );
            }
        }
        // What: Compare evidence files when the row wrote any.
        // Why: File names and text are part of the captured artifact contract.
        if let Some(expected_files) = expected.get("files") {
            let directory = evidence_path.expect("files imply an evidence directory");
            let (_names, actual_files) = evidence_files_json(directory.as_path());
            assert_eq!(&actual_files, expected_files, "{id}: evidence files differ");
        }
        // What: Compare recorded cargo calls with the captured calls.
        // Why: Exclusions and scope options must appear in the same order.
        let actual_calls: Value = Value::Array(
            runner
                .calls
                .iter()
                .map(|args| {
                    return Value::Array(
                        args.iter()
                            .cloned()
                            .map(Value::String)
                            .collect::<Vec<Value>>(),
                    );
                })
                .collect::<Vec<Value>>(),
        );
        assert_eq!(actual_calls, expected["calls"], "{id}: cargo calls differ");
        row_index += 1;
    }
    assert!(row_index > 0, "the corpus holds coverage rows");
}

/// A nonzero listing reports the exact tooling failure text.
#[tokio::test]
async fn list_mutants_reports_a_failed_listing() {
    // What: Script cargo to fail with status two and stderr text.
    // Why: The failure branch must include status and raw stderr.
    let mut runner = ScriptedCommandRunner {
        calls: Vec::new(),
        responses: vec![CapturedResult {
            status: 2,
            signal: String::new(),
            stdout: String::new(),
            stderr: String::from("cargo broke\n"),
        }],
        start_failure: None,
    };
    // What: List one scope and inspect the refusal.
    // Why: The exact sentence is compared byte for byte.
    let failure = list_mutants(
        &[String::from("--file"), String::from("src/a.rs")],
        &[String::from("replace foo with bar")],
        &mut runner,
    )
    .await
    .expect_err("failed listing rejects");
    assert_eq!(
        failure.message(),
        "cargo mutants --list failed (status 2): cargo broke\n"
    );
    // What: Check the call carried the repository-wide and product exclusions.
    // Why: Listing order is part of the captured contract.
    assert_eq!(
        runner.calls[0].args,
        vec![
            String::from("mutants"),
            String::from("--list"),
            String::from("--no-config"),
            String::from("--exclude-re"),
            String::from(r"replace \+= with \*="),
            String::from("--exclude-re"),
            String::from("replace -= with /="),
            String::from("--exclude-re"),
            String::from("replace foo with bar"),
            String::from("--file"),
            String::from("src/a.rs"),
        ]
    );
}
