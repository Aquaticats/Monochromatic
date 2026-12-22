//! What:
//!  Replay the captured test base command cases through the live layers.
//! Why:
//!  `LiveBase` implements `TestBaseLayers::run_command` over the existing base image runner,
//!  and each captured success,
//!  rejection,
//!  signal,
//!  environment and deadline case must keep its outcome.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const case of cases) await live.runCommand(case.input);
//! ```

/// Import the typed fixture records and reader.
///
/// What:
///     `FixtureOutcome`,
///     `LayerValue` and `TestBaseLayersFixture` are the corpus shapes;
///     their sibling JSON values would hide which fields each branch reads.
/// Why:
///     the replay compares every captured field explicitly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type TestBaseLayersFixture = { cases: ... }
/// ```
use crate::gate_live_base_corpus::{
    FixtureOutcome,
    LayerValue,
    TestBaseLayersFixture,
    read_fixture_json,
};
/// Import the stand-in construction and text helpers.
///
/// What:
///     `make_standin`,
///     `resolve_program`,
///     `resolve_environment`,
///     `normalize_text` and `assert_message_matches` map fixture tokens to real stand-in paths and comparisons;
///     their sibling raw paths would vary between runs.
/// Why:
///     the cases run real processes against the native recording helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const standin = makeStandin('test-base-layers');
/// ```
use crate::gate_live_base_standin::{
    StandinFixture,
    assert_message_matches,
    make_standin,
    normalize_text,
    resolve_environment,
    resolve_program,
};
/// Import the live layer and base command layer helpers.
///
/// What:
///     `LiveBase`,
///     `TestBaseCommandRequest`,
///     `TestBaseCommandOutcome` and `run_command_checked`
///     are the public seam and refusal helper under test;
///     their sibling the real runner directly would bypass the layer implementation.
/// Why:
///     the captured cases exercise the layer the wrapper will bind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LiveBase } from 'git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::gate_checks_test_base_layers::{
    TestBaseCommandOutcome,
    TestBaseCommandRequest,
    TestBaseLayers,
    run_command_checked,
};
use git_policy_cli_container_tests::gate_live_base::LiveBase;

/// Build one captured value record from the layer outcome.
///
/// What:
///     `layer_value_of` copies status,
///     signal and normalized streams into a `LayerValue`;
///     its sibling comparing raw streams would keep disposable absolute paths.
/// Why:
///     the fixture records normalized streams and optional exit details.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function layerValueOf(outcome, standin) {
///   return { status: outcome.status ?? null, signal: outcome.signal ?? null,
///            stdout: normalizeText(outcome.stdout, standin), stderr: normalizeText(outcome.stderr, standin) };
/// }
/// ```
fn layer_value_of(
    outcome: &TestBaseCommandOutcome,
    standin: &StandinFixture,
) -> LayerValue {
    // What: returns the normalized outcome record.
    // Why:  The test compares it with the captured value directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { status, signal, stdout, stderr };
    // ```
    return LayerValue {
        // What: copies the optional exit status.
        // Why:  A signal-ended or unstarted command has none.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // status: outcome.status
        // ```
        status: outcome.status,
        // What: copies the optional signal name.
        // Why:  A signaled child reports its signal name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // signal: outcome.signal
        // ```
        signal: outcome.signal.clone(),
        // What: normalizes captured standard output text.
        // Why:  Disposable inherited paths become `<inherited-cwd>`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // stdout: normalizeText(outcome.stdout, standin)
        // ```
        stdout: normalize_text(outcome.stdout.as_str(), standin, None),
        // What: normalizes captured standard error text.
        // Why:  The captured error sentences contain no disposable path here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // stderr: normalizeText(outcome.stderr, standin)
        // ```
        stderr: normalize_text(outcome.stderr.as_str(), standin, None),
    };
}

/// Replay every captured test base command case through `LiveBase`.
///
/// What:
///     `test_base_layer_cases_match_the_fixture` builds the live layer over a disposable base,
///     runs each case through the allowed or refused path,
///     and compares the outcome or error with the captured record;
///     its sibling an injected scripted layer would not prove the real runner wiring.
/// Why:
///     the TypeScript `runCommand` behavior is the oracle for the layer's real implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const fixtureCase of cases) {
///   const request = { program: resolveProgram(case.input.programKind), ... };
///   // run and compare outcome or refusal
/// }
/// ```
#[test]
fn test_base_layer_cases_match_the_fixture() {
    // What: reads the typed test base cases from the committed corpus.
    // Why:  The corpus is the durable oracle for this layer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = readFixtureJson('cases/test-base-layers.json');
    // ```
    let fixture: TestBaseLayersFixture = read_fixture_json("cases/test-base-layers.json");
    // What: makes the isolated stand-in folder and node symlink for this test.
    // Why:  Each child runs the native recording helper without Node.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const standin = makeStandin('test-base-layers');
    // ```
    let standin: StandinFixture = make_standin("test-base-layers");
    // What: builds the live layer with a disposable context base.
    // Why:  No test run creates contexts inside the checkout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const live = new LiveBase(join(standin.root, 'contexts'));
    // ```
    let live: LiveBase = LiveBase::with_context_base(standin.root.path().join("contexts"));
    // What: visits every captured case in fixture order.
    // Why:  Every success and rejection branch must be replayed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const caseRecord of fixture.cases) { ... }
    // ```
    for case_record in &fixture.cases {
        // What: `program` resolves the fixture's program role to a real program string.
        // Why:  The request holds an owned program name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const program = resolveProgram(caseRecord.input.programKind, standin);
        // ```
        let program: String = resolve_program(case_record.input.program_kind.as_str(), &standin);
        // What: `environment` resolves explicit environment tokens for the request.
        // Why:  Nothing means the child inherits the test process environment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const environment = resolveEnvironment(caseRecord.input.environment, standin);
        // ```
        let environment = resolve_environment(case_record.input.environment.as_ref(), &standin);
        // What: `request` is the captured test base command request.
        // Why:  The live layer takes this exact public request record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const request = { program, args, capture, environment, deadlineMilliseconds };
        // ```
        let request = TestBaseCommandRequest {
            // What: stores the resolved program name.
            // Why:  The command start uses this exact word or absolute path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // program
            // ```
            program,
            // What: clones the complete argument array.
            // Why:  The fixture record stays available after the run.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // args: [...caseRecord.input.args]
            // ```
            args: case_record.input.args.clone(),
            // What: copies the capture switch.
            // Why:  Captured streams are read only when capture is true.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // capture: caseRecord.input.capture
            // ```
            capture: case_record.input.capture,
            // What: moves the resolved explicit environment into the request.
            // Why:  The child receives exactly these pairs when present.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // environment
            // ```
            environment,
            // What: copies the optional deadline in milliseconds.
            // Why:  The shared runner turns it into a duration.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // deadlineMilliseconds: caseRecord.input.deadlineMilliseconds
            // ```
            deadline_milliseconds: case_record.input.deadline_milliseconds,
        };
        // What: matches the captured expected value or refusal.
        // Why:  Both branches assert one typed corpus answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (caseRecord.outcome.kind === 'value') { ... } else { ... }
        // ```
        match &case_record.outcome {
            FixtureOutcome::Value {
                value: expected,
            } => {
                // What: `outcome` is the value from the allowed or refused path.
                // Why:  `allowFailure` chooses whether the helper refuses a nonzero exit.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const outcome = caseRecord.input.allowFailure ? await live.runCommand(request)
                //   : await runCommandChecked(live, request, false);
                // ```
                let outcome: TestBaseCommandOutcome = if case_record.input.allow_failure {
                    match live.run_command(&request) {
                        Ok(answered) => answered,
                        Err(error) => panic!(
                            "{}: expected a value, got {}: {}",
                            case_record.name,
                            error.name(),
                            error.message()
                        ),
                    }
                } else {
                    match run_command_checked(&live, &request, false) {
                        Ok(answered) => answered,
                        Err(error) => panic!(
                            "{}: expected a value, got {}: {}",
                            case_record.name,
                            error.name(),
                            error.message()
                        ),
                    }
                };
                // What: `actual` is the normalized outcome record.
                // Why:  It compares with the captured value record.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const actual = layerValueOf(outcome, standin);
                // ```
                let actual: LayerValue = layer_value_of(&outcome, &standin);
                // What: compares the full captured outcome.
                // Why:  Status, signal and both streams must match.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // expect(actual).toEqual(expected);
                // ```
                assert_eq!(&actual, expected, "{}", case_record.name);
            }
            FixtureOutcome::Error {
                name: expected_name,
                message: expected_message,
            } => {
                // What: `actual_error` is the named error and normalized sentence.
                // Why:  The refused path must keep both its class name and sentence.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const { name, message } = caughtError;
                // ```
                let (actual_name, actual_message): (String, String) =
                    if case_record.input.allow_failure {
                        match live.run_command(&request) {
                            Ok(_) => panic!("{}: expected a refusal", case_record.name),
                            Err(error) => (
                                String::from(error.name()),
                                normalize_text(error.message(), &standin, None),
                            ),
                        }
                    } else {
                        match run_command_checked(&live, &request, false) {
                            Ok(_) => panic!("{}: expected a refusal", case_record.name),
                            Err(error) => {
                                // What: `message` owns the test base error's sentence.
                                // Why:  Normalization borrows it before the error is dropped.
                                //
                                // In TS you'd write (pseudocode):
                                // ```ts
                                // const message = error.message;
                                // ```
                                let message: String = error.message();
                                (
                                    String::from(error.name()),
                                    normalize_text(message.as_str(), &standin, None),
                                )
                            }
                        }
                    };
                // What: `trait_name` is the name the trait boundary can expose.
                // Why:  The test base trait returns NativeVerificationError, which cannot carry
                //       the TypeScript deadline subclass name; the message stays exact.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const traitName = expectedName === 'CommandStoppedAtItsDeadlineError'
                //   ? 'NativeVerificationError' : expectedName;
                // ```
                let trait_name: &str = if expected_name == "CommandStoppedAtItsDeadlineError" {
                    "NativeVerificationError"
                } else {
                    expected_name.as_str()
                };
                // What: compares the error class name at the trait boundary.
                // Why:  Only the documented deadline subclass name maps to the trait error.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // expect(actualName).toBe(traitName);
                // ```
                assert_eq!(
                    actual_name, trait_name,
                    "{}: error class name",
                    case_record.name
                );
                // What: checks the refusal sentence with the spawn-error token.
                // Why:  Every deterministic sentence must match exactly.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // assertMessageMatches(actualMessage, expectedMessage);
                // ```
                assert_message_matches(
                    actual_message.as_str(),
                    expected_message.as_str(),
                    case_record.name.as_str(),
                );
            }
        }
    }
}
