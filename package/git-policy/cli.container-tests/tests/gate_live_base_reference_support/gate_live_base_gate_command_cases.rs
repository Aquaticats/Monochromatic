//! What:
//!  Replay the captured gate command cases through the live command layer.
//! Why:
//!  `LiveBase` implements `GateCommandLayer::run` over the shared supervisor,
//!  and every environment,
//!  working directory,
//!  signal,
//!  timeout,
//!  missing-program and nonzero path must keep its outcome.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const caseRecord of cases) await runGateCommand(caseRecord.input);
//! ```

/// Import path types for an optional explicit working directory.
///
/// What:
///     `Path` and `PathBuf` hold the borrowed and owned working directory;
///     their sibling `String` would lose path semantics.
/// Why:
///     the explicit-directory case creates and passes one disposable folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // workingDirectory: string | undefined
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the typed gate command fixture records and reader.
///
/// What:
///     `FixtureOutcome`,
///     `GateCommandFixture` and `GateCommandValue` are the corpus shapes;
///     their sibling JSON values would defer field checks to assertions.
/// Why:
///     one reader parses every recorded command case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type GateCommandFixture = { cases: ... }
/// ```
use crate::gate_live_base_corpus::{
    FixtureOutcome,
    GateCommandFixture,
    GateCommandValue,
    read_fixture_json,
};
/// Import the stand-in construction and comparison helpers.
///
/// What:
///     `make_standin`,
///     `resolve_program`,
///     `resolve_environment`,
///     `make_working_directory`,
///     `normalize_text` and `assert_message_matches` map fixture tokens to real stand-in paths;
///     their sibling raw paths would vary between checkouts.
/// Why:
///     the cases run real processes against the native recording helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const standin = makeStandin('gate-command');
/// ```
use crate::gate_live_base_standin::{
    StandinFixture,
    assert_message_matches,
    make_standin,
    make_working_directory,
    normalize_text,
    resolve_environment,
    resolve_program,
};
/// Import the live layer,
/// command request and command layer helpers.
///
/// What:
///     `LiveBase`,
///     `GateCommandRequest`,
///     `GateCommandOutcome`,
///     `run_gate_command_with` and `run_gate_command_or_throw_with` are the public seam under test;
///     their sibling calling the default layer directly would skip `LiveBase`.
/// Why:
///     the captured cases must exercise the exact struct the wrapper will bind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LiveBase } from 'git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::gate_checks_command::{
    GateCommandOutcome,
    GateCommandRequest,
    run_gate_command_or_throw_with,
    run_gate_command_with,
};
use git_policy_cli_container_tests::gate_live_base::LiveBase;

/// Compare one captured gate command outcome with a real outcome.
///
/// What:
///     `assert_gate_value` checks status,
///     normalized streams,
///     timeout flag and problem;
///     its sibling comparing only status would miss forwarded paths and signal problems.
/// Why:
///     all five captured fields of `GateCommandOutcome` are part of the compatibility contract.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertGateValue(actual, expected, standin, working, label) { ... }
/// ```
fn assert_gate_value(
    actual: &GateCommandOutcome,
    expected: &GateCommandValue,
    standin: &StandinFixture,
    working_directory: Option<&Path>,
    label: &str,
) {
    // What: checks the exit status or minus-one signal marker.
    // Why:  The status distinguishes exit, signal, start failure and timeout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(actual.status).toBe(expected.status);
    // ```
    assert_eq!(actual.status, expected.status, "{label}: status");
    // What: normalizes the actual standard output text.
    // Why:  Disposable working directories become the recorded tokens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stdout = normalizeText(actual.stdout, standin, working);
    // ```
    let stdout: String = normalize_text(actual.stdout.as_str(), standin, working_directory);
    // What: compares standard output with the captured text.
    // Why:  Output capture is part of the gate command answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(stdout).toBe(expected.stdout);
    // ```
    assert_eq!(stdout, expected.stdout, "{label}: stdout");
    // What: normalizes the actual standard error text.
    // Why:  The captured refusal quotes stderr and stdout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stderr = normalizeText(actual.stderr, standin, working);
    // ```
    let stderr: String = normalize_text(actual.stderr.as_str(), standin, working_directory);
    // What: compares standard error with the captured text.
    // Why:  Both captured streams are part of the outcome.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(stderr).toBe(expected.stderr);
    // ```
    assert_eq!(stderr, expected.stderr, "{label}: stderr");
    // What: checks whether the deadline stopped the command.
    // Why:  Timeout is kept apart from a failed start or signal ending.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(actual.timedOut).toBe(expected.timedOut);
    // ```
    assert_eq!(actual.timed_out, expected.timed_out, "{label}: timedOut");
    // What: normalizes the optional problem sentence.
    // Why:  Signal and missing-program outcomes carry this field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const problem = actual.problem === undefined ? undefined : normalizeText(actual.problem, standin, working);
    // ```
    let problem: Option<String> = actual
        .problem
        .as_deref()
        .map(|text| return normalize_text(text, standin, working_directory));
    // What: compares the problem sentence or its spawn-error token.
    // Why:  A missing program's OS detail is the only normalized wording.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (expected.problem === '<spawn-error>') expect(problem).toBeTruthy();
    // else expect(problem ?? null).toBe(expected.problem);
    // ```
    match expected.problem.as_deref() {
        Some("<spawn-error>") => {
            // What: checks that some non-empty start problem was reported.
            // Why:  The exact OS spawn wording differs between Node and Rust.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(problem).toBeTruthy();
            // ```
            assert!(
                problem
                    .as_deref()
                    .is_some_and(|text| return !text.is_empty()),
                "{label}: start problem is non-empty"
            );
        }
        Some(expected_text) => {
            // What: compares the exact deterministic problem sentence.
            // Why:  Signal and timeout problem text is fixed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(problem).toBe(expectedText);
            // ```
            assert_eq!(problem.as_deref(), Some(expected_text), "{label}: problem");
        }
        None => {
            // What: checks that no problem sentence is present.
            // Why:  Success and plain nonzero outcomes carry none.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(problem).toBeUndefined();
            // ```
            assert_eq!(problem, None, "{label}: problem");
        }
    }
}

/// Replay every captured gate command case through `LiveBase`.
///
/// What:
///     `gate_command_cases_match_the_fixture` creates one stand-in per test,
///     builds each request with its token substitutions and explicit working directory,
///     and compares `run` or `runOrThrow` against the captured outcome;
///     its sibling an inert fake layer would not prove real process execution.
/// Why:
///     the TypeScript `runGateCommand` outcomes are the oracle for this layer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const caseRecord of cases) {
///   // build request and call runGateCommand or runGateCommandOrThrow
/// }
/// ```
#[test]
fn gate_command_cases_match_the_fixture() {
    // What: reads the typed gate command cases.
    // Why:  The committed corpus is the durable oracle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = readFixtureJson('cases/gate-command.json');
    // ```
    let fixture: GateCommandFixture = read_fixture_json("cases/gate-command.json");
    // What: makes the isolated stand-in folder and node symlink.
    // Why:  Children run the native helper under the recorded program roles.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const standin = makeStandin('gate-command');
    // ```
    let standin: StandinFixture = make_standin("gate-command");
    // What: builds the live layer with a disposable context base.
    // Why:  No context is ever created outside the disposable root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const live = new LiveBase(join(standin.root, 'contexts'));
    // ```
    let live: LiveBase = LiveBase::with_context_base(standin.root.path().join("contexts"));
    // What: visits each captured case in fixture order.
    // Why:  Every accepted and refused branch is verified.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const caseRecord of fixture.cases) { ... }
    // ```
    for case_record in &fixture.cases {
        // What: resolves the fixture's program role token.
        // Why:  The request needs a real program string.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const program = resolveProgram(caseRecord.input.programKind, standin);
        // ```
        let program: String = resolve_program(case_record.input.program_kind.as_str(), &standin);
        // What: resolves explicit environment tokens.
        // Why:  The child receives exactly the recorded pairs when present.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const environment = resolveEnvironment(caseRecord.input.environment, standin);
        // ```
        let environment = resolve_environment(case_record.input.environment.as_ref(), &standin);
        // What: builds the optional explicit working directory.
        // Why:  The directory token names one disposable folder per case.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let workingDirectory;
        // if (caseRecord.input.workingDirectory === '<working-directory>')
        //   workingDirectory = makeWorkingDirectory(standin, caseRecord.name);
        // ```
        let working_directory: Option<PathBuf> =
            match case_record.input.working_directory.as_deref() {
                Some("<working-directory>") => {
                    Some(make_working_directory(&standin, case_record.name.as_str()))
                }
                Some(other) => panic!(
                    "{}: unknown working directory token {other}",
                    case_record.name
                ),
                None => None,
            };
        // What: builds the gate command request from the captured input.
        // Why:  The live layer runs this exact public request.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const request = { program, args, deadlineMilliseconds, environment, workingDirectory };
        // ```
        let request = GateCommandRequest {
            // What: borrows the resolved program string.
            // Why:  The request only needs it during the run.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // program
            // ```
            program: program.as_str(),
            // What: borrows the complete argument array.
            // Why:  Each argument stays whole for the child.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // args: caseRecord.input.args
            // ```
            args: case_record.input.args.as_slice(),
            // What: copies the deadline in milliseconds.
            // Why:  The shared supervisor stops a runaway command at this bound.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // deadlineMilliseconds: caseRecord.input.deadlineMilliseconds
            // ```
            deadline_milliseconds: case_record.input.deadline_milliseconds,
            // What: borrows the optional explicit environment map.
            // Why:  Nothing means the child inherits this process's environment.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // environment
            // ```
            environment: environment.as_ref(),
            // What: borrows the optional explicit working directory.
            // Why:  Nothing means the child inherits this process's directory.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // workingDirectory
            // ```
            working_directory: working_directory.as_deref(),
        };
        // What: matches the recorded operation name.
        // Why:  `run` returns an outcome while `runOrThrow` refuses a bad one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (caseRecord.operation === 'run') { ... } else { ... }
        // ```
        match case_record.operation.as_str() {
            "run" => {
                // What: runs the request through the live layer without throwing.
                // Why:  The captured run cases compare every outcome field.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const outcome = runGateCommandWith(live, request);
                // ```
                let outcome: GateCommandOutcome = run_gate_command_with(&live, &request);
                // What: matches the expected outcome record.
                // Why:  `run` cases always capture a value in this corpus.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const expected = caseRecord.outcome.value;
                // ```
                match &case_record.outcome {
                    FixtureOutcome::Value {
                        value: expected,
                    } => {
                        // What: compares the actual outcome with the captured value.
                        // Why:  Status, streams, timeout and problem must match.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // assertGateValue(outcome, expected, standin, workingDirectory, caseRecord.name);
                        // ```
                        assert_gate_value(
                            &outcome,
                            expected,
                            &standin,
                            working_directory.as_deref(),
                            case_record.name.as_str(),
                        );
                    }
                    FixtureOutcome::Error {
                        ..
                    } => panic!("{}: run case recorded an error", case_record.name),
                }
            }
            "runOrThrow" => {
                // What: runs the request through the live or-throw layer.
                // Why:  Refusals keep `NativeGateError` and its exact sentence.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const result = runGateCommandOrThrowWith(live, request);
                // ```
                match run_gate_command_or_throw_with(&live, &request) {
                    Ok(outcome) => match &case_record.outcome {
                        FixtureOutcome::Value {
                            value: expected,
                        } => {
                            // What: compares a successful or-throw outcome.
                            // Why:  A recorded value still matches every field.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // assertGateValue(outcome, expected, standin, workingDirectory, caseRecord.name);
                            // ```
                            assert_gate_value(
                                &outcome,
                                expected,
                                &standin,
                                working_directory.as_deref(),
                                case_record.name.as_str(),
                            );
                        }
                        FixtureOutcome::Error {
                            ..
                        } => panic!("{}: expected a refusal", case_record.name),
                    },
                    Err(error) => match &case_record.outcome {
                        FixtureOutcome::Error {
                            name: expected_name,
                            message: expected_message,
                        } => {
                            // What: checks the refusal class name.
                            // Why:  The or-throw path must refuse with `NativeGateError`.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // expect(error.name).toBe(expectedName);
                            // ```
                            assert_eq!(
                                error.name(),
                                expected_name.as_str(),
                                "{}: error class name",
                                case_record.name
                            );
                            // What: normalizes the actual refusal sentence.
                            // Why:  Disposable working directories become tokens.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // const message = normalizeText(error.message, standin, workingDirectory);
                            // ```
                            let message: String = normalize_text(
                                error.message(),
                                &standin,
                                working_directory.as_deref(),
                            );
                            // What: compares the refusal sentence with spawn-error handling.
                            // Why:  The sentence names the step, cause and last lines.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // assertMessageMatches(message, expectedMessage);
                            // ```
                            assert_message_matches(
                                message.as_str(),
                                expected_message.as_str(),
                                case_record.name.as_str(),
                            );
                        }
                        FixtureOutcome::Value {
                            ..
                        } => panic!("{}: expected a value", case_record.name),
                    },
                }
            }
            other => panic!(
                "{}: unknown gate command operation {other}",
                case_record.name
            ),
        }
    }
}
