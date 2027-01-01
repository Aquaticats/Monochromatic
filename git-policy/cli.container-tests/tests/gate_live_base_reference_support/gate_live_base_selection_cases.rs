//! What:
//!  Replay the captured test selection and pass-one cases through the live layer.
//! Why:
//!  `LiveBase` implements `TestSelectionArguments`,
//!  and it must delegate to the canonical shared mutation engine helper,
//!  covering command insertion,
//!  whitespace distinctions,
//!  scope results and every refusal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await passOneFor({ crateDirectory, scopes, command });
//! ```

/// Import path types for the materialized crate directory.
///
/// What:
///     `PathBuf` owns the disposable crate path;
///     its sibling `Path` would borrow a temporary.
/// Why:
///     the crate is materialized under the stand-in root before pass one runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const crateDirectory = join(standin.root, 'crate');
/// ```
use std::path::PathBuf;

/// Import the typed selection fixture records and reader.
///
/// What:
///     `FixtureOutcome` and `SelectionFixture` are the corpus shapes;
///     their sibling JSON values would defer branch checks to assertions.
/// Why:
///     one reader parses direct selection,
///     constants and pass-one cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type SelectionFixture = { constants; crateInputs; directCases; passOneCases };
/// ```
use crate::gate_live_base_corpus::{
    FixtureOutcome,
    SelectionFixture,
    read_fixture_json,
};
/// Import the stand-in and crate materialization helper.
///
/// What:
///     `make_standin` owns the disposable root and `materialize_crate` writes the sample crate bytes;
///     their sibling a checkout crate would make tests depend on live source files.
/// Why:
///     pass one scans the same synthetic crate the TypeScript capture scanned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // materializeCrate(fixture, crateDirectory);
/// ```
use crate::gate_live_base_standin::{
    StandinFixture,
    make_standin,
    materialize_crate,
};
/// Import the live layer and test selection seam.
///
/// What:
///     `LiveBase` is the reusable layer and `TestSelectionArguments` is the trait whose method is called;
///     their sibling the canonical helper directly would skip the layer under test.
/// Why:
///     the captured cases must prove `LiveBase` implements the selection seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LiveBase } from 'git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::gate_checks_pass_one::{
    PassOneInput,
    SLOW_TEST_TARGETS,
    TestSelectionArguments,
    pass_one_for,
};
use git_policy_cli_container_tests::gate_live_base::LiveBase;

/// Replay every captured selection and pass-one case through `LiveBase`.
///
/// What:
///     `selection_cases_match_the_fixture` compares the slow-target constant,
///     runs each direct selection case and materializes the synthetic crate for pass-one cases;
///     its sibling a scripted selection fake would not prove the canonical helper is used.
/// Why:
///     the TypeScript `selectTestsArguments` and `passOneFor` behavior is the oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const direct of fixture.directCases) selectTestsArguments(direct.input);
/// for (const passOne of fixture.passOneCases) await passOneFor(passOne.input);
/// ```
#[test]
fn selection_cases_match_the_fixture() {
    // What: reads the typed selection cases from the committed corpus.
    // Why:  The corpus is the durable oracle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = readFixtureJson('cases/selection.json');
    // ```
    let fixture: SelectionFixture = read_fixture_json("cases/selection.json");
    // What: builds the live layer without any test base contexts needed here.
    // Why:  Its selection implementation is the subject under test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const live = new LiveBase('/unused');
    // ```
    let live: LiveBase = LiveBase::with_context_base(PathBuf::from("/unused"));
    // What: copies the ported slow-target constant into owned words.
    // Why:  The fixture records the captured TypeScript constant as a word list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const slow = [...slowTestTargets];
    // ```
    let slow_targets: Vec<String> = SLOW_TEST_TARGETS
        .iter()
        .map(|word| return (*word).to_owned())
        .collect();
    // What: compares the ported slow-target constant.
    // Why:  Pass one must exclude the same slow binary target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(slowTargets).toEqual(fixture.constants.slowTestTargets);
    // ```
    assert_eq!(
        slow_targets, fixture.constants.slow_test_targets,
        "slowTestTargets"
    );
    // What: visits each direct selection case.
    // Why:  Command insertion and every rejection must match.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const caseRecord of fixture.directCases) { ... }
    // ```
    for case_record in &fixture.direct_cases {
        // What: runs the selection through the live layer.
        // Why:  The test proves the trait method delegates to the canonical helper.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const result = live.selectTestsArguments(caseRecord.input);
        // ```
        let result = live.select_tests_arguments(
            case_record.input.command.as_slice(),
            case_record.input.filterset.as_str(),
        );
        // What: matches the captured value or refusal.
        // Why:  Both branches pin the shared error class and sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (caseRecord.outcome.kind === 'value') expect(result).toEqual(caseRecord.outcome.value.command);
        // else expect(caught).toMatchObject(caseRecord.outcome);
        // ```
        match (&case_record.outcome, result) {
            (
                FixtureOutcome::Value {
                    value: expected,
                },
                Ok(actual_command),
            ) => {
                // What: compares the rewritten command array.
                // Why:  The filterset and no-tests options must land before the first `--`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // expect(actualCommand).toEqual(expected.command);
                // ```
                assert_eq!(
                    actual_command, expected.command,
                    "{}: command",
                    case_record.name
                );
            }
            (
                FixtureOutcome::Error {
                    name: expected_name,
                    message: expected_message,
                },
                Err(error),
            ) => {
                // What: compares the refusal class name.
                // Why:  Selection refusals stay `CargoMutantsToolingError`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // expect(error.name).toBe(expectedName);
                // ```
                assert_eq!(
                    error.name(),
                    expected_name.as_str(),
                    "{}: error name",
                    case_record.name
                );
                // What: compares the exact refusal sentence.
                // Why:  The shared helper owns the blank-filterset sentence.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // expect(error.message).toBe(expectedMessage);
                // ```
                assert_eq!(
                    error.message(),
                    expected_message.as_str(),
                    "{}: error message",
                    case_record.name
                );
            }
            (expected, actual) => panic!(
                "{}: outcome mismatch: expected {expected:?}, got {actual:?}",
                case_record.name
            ),
        }
    }
    // What: makes the isolated stand-in folder for the synthetic crate.
    // Why:  The materialized crate must live in a disposable directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const standin = makeStandin('selection');
    // ```
    let standin: StandinFixture = make_standin("selection");
    // What: `crate_directory` is the disposable crate folder path.
    // Why:  The scanner reads `Cargo.toml` and sources from here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const crateDirectory = join(standin.root, 'crate');
    // ```
    let crate_directory: PathBuf = standin.root.path().join("crate");
    // What: writes the committed crate fixtures under the disposable folder.
    // Why:  Source and manifest bytes stay unchanged for the scan.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // materializeCrate(fixture, crateDirectory);
    // ```
    materialize_crate(&fixture, crate_directory.as_path());
    // What: `crate_text` is the crate directory path as text.
    // Why:  The pass-one input borrows a string path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const crateText = String(crateDirectory);
    // ```
    let crate_text: String = crate_directory.to_string_lossy().into_owned();
    // What: visits each pass-one case.
    // Why:  Scope, filterset, command and refusals all need replaying.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const caseRecord of fixture.passOneCases) { ... }
    // ```
    for case_record in &fixture.pass_one_cases {
        // What: builds the pass-one input from captured scopes and command.
        // Why:  The ported pass-one function takes this borrowed record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const input = { crateDirectory: crateText, scopes: caseRecord.input.scopes, command: caseRecord.input.command };
        // ```
        let input = PassOneInput {
            // What: borrows the disposable crate directory text.
            // Why:  The scanner resolves scopes from this directory.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // crateDirectory: crateText
            // ```
            crate_directory: crate_text.as_str(),
            // What: borrows the captured `--file` scope words.
            // Why:  The pass-one validation and scan read these scopes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // scopes: caseRecord.input.scopes
            // ```
            scopes: case_record.input.scopes.as_slice(),
            // What: borrows the captured campaign command words.
            // Why:  The selection options are inserted into this command.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // command: caseRecord.input.command
            // ```
            command: case_record.input.command.as_slice(),
        };
        // What: runs pass one through the live selection layer.
        // Why:  The live layer supplies the shared selection helper.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const result = passOneFor(input, live);
        // ```
        let result = pass_one_for(&input, &live);
        // What: matches the captured pass-one answer or refusal.
        // Why:  Every scanned scope field and command word is compared.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (caseRecord.outcome.kind === 'value') compare fields; else compare error;
        // ```
        match (&case_record.outcome, result) {
            (
                FixtureOutcome::Value {
                    value: expected,
                },
                Ok(answer),
            ) => {
                // What: compares the rewritten campaign command.
                // Why:  The selection options must sit before the first bare `--`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // expect(answer.command).toEqual(expected.command);
                // ```
                assert_eq!(
                    answer.command, expected.command,
                    "{}: command",
                    case_record.name
                );
                // What: compares the nextest filterset text.
                // Why:  Scope selection depends on the exact filterset.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // expect(answer.filterset).toBe(expected.filterset);
                // ```
                assert_eq!(
                    answer.filterset, expected.filterset,
                    "{}: filterset",
                    case_record.name
                );
                // What: compares the library modules in scope.
                // Why:  The importer closure must match the captured scan.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // expect(answer.scope.libraryModules).toEqual(expected.scope.libraryModules);
                // ```
                assert_eq!(
                    answer.scope.library_modules, expected.scope.library_modules,
                    "{}: libraryModules",
                    case_record.name
                );
                // What: compares the total library module count.
                // Why:  The scan must see the complete module set.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // expect(answer.scope.libraryModuleCount).toBe(expected.scope.libraryModuleCount);
                // ```
                assert_eq!(
                    answer.scope.library_module_count as u64, expected.scope.library_module_count,
                    "{}: libraryModuleCount",
                    case_record.name
                );
                // What: compares the reaching test targets.
                // Why:  The slow target must stay excluded.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // expect(answer.scope.testTargets).toEqual(expected.scope.testTargets);
                // ```
                assert_eq!(
                    answer.scope.test_targets, expected.scope.test_targets,
                    "{}: testTargets",
                    case_record.name
                );
                // What: compares the mutated top-level modules.
                // Why:  Each mutated file maps to its top-level module.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // expect(answer.scope.mutatedModules).toEqual(expected.scope.mutatedModules);
                // ```
                assert_eq!(
                    answer.scope.mutated_modules, expected.scope.mutated_modules,
                    "{}: mutatedModules",
                    case_record.name
                );
            }
            (
                FixtureOutcome::Error {
                    name: expected_name,
                    message: expected_message,
                },
                Err(error),
            ) => {
                // What: compares the pass-one refusal class name.
                // Why:  Every refusal stays `CargoMutantsToolingError`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // expect(error.name).toBe(expectedName);
                // ```
                assert_eq!(
                    error.name(),
                    expected_name.as_str(),
                    "{}: error name",
                    case_record.name
                );
                // What: compares the exact pass-one refusal sentence.
                // Why:  Scope, glob and missing-module sentences are captured.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // expect(error.message).toBe(expectedMessage);
                // ```
                assert_eq!(
                    error.message(),
                    expected_message.as_str(),
                    "{}: error message",
                    case_record.name
                );
            }
            (expected, actual) => panic!(
                "{}: outcome mismatch: expected {expected:?}, got {actual:?}",
                case_record.name
            ),
        }
    }
}
