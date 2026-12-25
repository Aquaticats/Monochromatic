//! What:
//!  Replays signing key generation and service answer check fixtures.
//! Why:
//!  exact messages,
//!  key outputs and wrapper status refusals pin the reference behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of serviceFixture.cases) assert.deepEqual(await run(testCase), testCase.expected);
//! ```

/// Shared fixture reading,
/// fixed clocks and stand-in helpers.
use crate::measure_git_support::{
    JsonValue,
    SequenceClock,
    case_id,
    cases_with_operation,
    expected_error,
    expected_value,
    field,
    fixture_directory,
    link_helper,
    load_fixture,
    maybe_field,
    normalize_text,
    read_text,
    string_value,
    write_wrapper_status,
};
/// The service check and signing functions under replay.
use git_policy_cli_bench::measure_git_service_checks::{
    assert_service_answers,
    make_signing_key_with_program,
};

/// The committed service document.
const SERVICE_FIXTURE: &str = include_str!("../../fixtures/service-measurement/service.json");

/// Run the `makeSigningKey` success and failure cases with the native stand-in.
#[tokio::test]
async fn make_signing_key_matches_captured_cases() {
    let fixture: JsonValue = load_fixture(SERVICE_FIXTURE);
    for case in cases_with_operation(&fixture, "makeSigningKey") {
        let temp = fixture_directory("measure-git-signing-key-");
        let bin = temp.path().join("bin");
        let success_program = link_helper(bin.as_path(), "ssh-keygen");
        let failing_program = link_helper(bin.as_path(), "ssh-keygen-fail");
        let root = temp.path().join("root");
        std::fs::create_dir_all(root.as_path()).expect("root exists");
        let input: &JsonValue = field(case, "input");
        let failing: bool = match input {
            JsonValue::Object(_) => match field(input, "failing") {
                JsonValue::Bool(value) => *value,
                _ => false,
            },
            _ => false,
        };
        if !failing {
            // What: Run the successful key generator and compare its returned paths and content.
            // Why:  the fixed public key makes the allowed-signers text deterministic.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const signing = await makeSigningKey({ root });
            // ```
            let signing = make_signing_key_with_program(
                root.as_path(),
                success_program.to_string_lossy().as_ref(),
            )
            .await
            .expect("signing key is made");
            let expected = expected_value(case);
            let root_text: String = root.to_string_lossy().into_owned();
            assert_eq!(
                normalize_text(
                    signing.key.to_string_lossy().as_ref(),
                    &[(root_text.as_str(), "<root>")],
                ),
                string_value(field(expected, "key")),
                "{}",
                case_id(case)
            );
            assert_eq!(
                normalize_text(
                    signing.allowed_signers.to_string_lossy().as_ref(),
                    &[(root_text.as_str(), "<root>")],
                ),
                string_value(field(expected, "allowedSigners")),
                "{}",
                case_id(case)
            );
            assert_eq!(
                read_text(signing.allowed_signers.as_path()),
                string_value(field(expected, "allowedSignersContent")),
                "{}",
                case_id(case)
            );
        } else {
            // What: Run the failing key generator and normalize its injected program path.
            // Why:  production passes the name ssh-keygen and reports the same sentence.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await makeSigningKey({ root });
            // ```
            let error = make_signing_key_with_program(
                root.as_path(),
                failing_program.to_string_lossy().as_ref(),
            )
            .await
            .expect_err("failing key generator rejects");
            let program_text: String = failing_program.to_string_lossy().into_owned();
            let message: String = normalize_text(
                error.to_string().as_str(),
                &[(program_text.as_str(), "ssh-keygen")],
            );
            let (expected_name, expected_message) = expected_error(case);
            assert_eq!(error.name(), expected_name, "{}", case_id(case));
            assert_eq!(message, expected_message, "{}", case_id(case));
        }
    }
}

/// Run the `assertServiceAnswers` pass and refusal cases with the stand-in wrapper.
#[tokio::test]
async fn assert_service_answers_matches_captured_cases() {
    let fixture: JsonValue = load_fixture(SERVICE_FIXTURE);
    for case in cases_with_operation(&fixture, "assertServiceAnswers") {
        // What: Build one fixture root with the wrapper stand-in and status files.
        // Why:  the helper answers the status question from the sample home.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await fakeWrapper({ root, status, stderr });
        // ```
        let temp = fixture_directory("measure-git-answer-");
        let root = temp.path().join("root");
        std::fs::create_dir_all(root.join("bin")).expect("bin dir exists");
        std::fs::create_dir_all(root.join("home")).expect("home dir exists");
        std::fs::create_dir_all(root.join("tools")).expect("tools dir exists");
        link_helper(root.join("bin").as_path(), "git");
        let input: &JsonValue = field(case, "input");
        let status_text: String = match field(input, "status") {
            JsonValue::Null => String::from("signal"),
            JsonValue::Number(value) => format!("{}", *value as i64),
            _ => panic!("status input is a number or null"),
        };
        let stderr_text: String = string_value(field(input, "stderr")).to_string();
        write_wrapper_status(
            root.join("home").as_path(),
            status_text.as_str(),
            stderr_text.as_str(),
        );
        let runtime = root.join("rt");
        let clock = SequenceClock::from_durations(&[1.0]);
        let result =
            assert_service_answers(root.as_path(), runtime.as_path(), root.as_path(), &clock).await;
        let expected_object: &JsonValue = field(case, "expected");
        let has_error = matches!(
            maybe_field(expected_object, "error"),
            Some(JsonValue::Object(_))
        );
        if !has_error {
            assert!(result.is_ok(), "{}", case_id(case));
            assert!(
                matches!(expected_value(case), JsonValue::Null),
                "{}",
                case_id(case)
            );
        } else {
            let error = result.expect_err("service answer check rejects");
            let root_text: String = root.to_string_lossy().into_owned();
            let message: String = normalize_text(
                error.to_string().as_str(),
                &[(root_text.as_str(), "<root>")],
            );
            let (expected_name, expected_message) = expected_error(case);
            assert_eq!(error.name(), expected_name, "{}", case_id(case));
            assert_eq!(message, expected_message, "{}", case_id(case));
        }
    }
}
