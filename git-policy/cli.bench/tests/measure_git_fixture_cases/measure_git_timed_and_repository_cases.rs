//! What:
//!  Replays timed samples,
//!  setup failures,
//!  repositories and signing configuration fixtures.
//! Why:
//!  fixed clocks and disposable repositories pin the captured outcomes and messages.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of gitFixture.cases) assert.deepEqual(run(testCase), testCase.expected);
//! ```

/// Shared fixture reading,
/// fixed clocks and normalization.
use crate::measure_git_support::{
    JsonValue,
    SequenceClock,
    array_items,
    case_id,
    cases_with_operation,
    expected_error,
    expected_value,
    field,
    fixture_directory,
    from_json,
    git_capture,
    load_fixture,
    normalize_list,
    normalize_text,
    read_text,
    string_value,
};
/// The Git environment and real-Git functions under replay.
use git_policy_cli_bench::measure_git_git::{
    TimedSetting,
    enable_ssh_signing,
    repository,
    setup,
    timed,
};
/// Standard collections for the repository file map.
use std::collections::BTreeMap;

/// The committed Git document.
const GIT_FIXTURE: &str = include_str!("../../fixtures/service-measurement/git.json");

/// Run one captured timed case on a disposable repository with a fixed clock.
#[tokio::test]
async fn timed_matches_captured_cases() {
    let fixture: JsonValue = load_fixture(GIT_FIXTURE);
    for case in cases_with_operation(&fixture, "timed") {
        // What: Read the case flags and arguments from the input object.
        // Why:  the timed runner receives those values unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await timed({ root, wrapped: input.wrapped, directory, arguments_: input.arguments, trace });
        // ```
        let input: &JsonValue = field(case, "input");
        let wrapped: bool = match field(input, "wrapped") {
            JsonValue::Bool(value) => *value,
            _ => panic!("wrapped input is a boolean"),
        };
        let arguments: Vec<String> = from_json(field(input, "arguments"));
        let traced: bool = match field(input, "trace") {
            JsonValue::Bool(value) => *value,
            _ => panic!("trace input is a boolean"),
        };
        // What: Create one disposable fixture tree with bin, home, tools and a repository.
        // Why:  timed runs a real Git fixture or the native stand-in inside that tree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = join(caseDir, 'root'); await mkdir(join(root, 'home'), ...);
        // ```
        let temp = fixture_directory("measure-git-timed-");
        let root = temp.path().join("root");
        std::fs::create_dir_all(root.join("home")).expect("home dir");
        std::fs::create_dir_all(root.join("tools")).expect("tools dir");
        std::fs::create_dir_all(root.join("bin")).expect("bin dir");
        // What: Link the native stand-in as the wrapped git and strace program.
        // Why:  wrapped samples and traced wrappers run the inert stand-in.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeProgram(join(root, 'bin', 'git'), ...); writeProgram(join(root, 'bin', 'strace'), ...);
        // ```
        if wrapped {
            crate::measure_git_support::link_helper(root.join("bin").as_path(), "git");
        }
        if traced {
            crate::measure_git_support::link_helper(root.join("bin").as_path(), "strace");
        }
        if wrapped && !traced {
            // What: Configure the wrapped stand-in to fail on its first call.
            // Why:  the captured failure case expects status seven and its stderr.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stderr.write('wrapped says no\n'); process.exit(7);
            // ```
            let failure_stderr: String =
                string_value(field(expected_value(case), "stderr")).to_string();
            let config: String = format!(
                "{{\"failOnCall\":1,\"failStatus\":7,\"failStderr\":{}}}",
                serde_json::to_string(&failure_stderr).expect("stderr serializes")
            );
            std::fs::write(root.join("home").join("git-stand-in-config.json"), config)
                .expect("stand-in config is written");
        }
        let repository_path = repository(root.as_path(), "repo")
            .await
            .expect("fixture repository is made");
        // What: Read the captured elapsed value into the fixed clock input.
        // Why:  the fixture supplies the expected duration because the input has no clock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const durations = [expected.elapsed];
        // ```
        let expected_elapsed: f64 = match field(expected_value(case), "elapsed") {
            JsonValue::Number(value) => *value,
            _ => panic!("expected elapsed is a number"),
        };
        let clock = SequenceClock::from_durations(&[expected_elapsed]);
        // What: Build the timed setting with the optional trace file under the root.
        // Why:  the traced case writes the stand-in argument array to that path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const trace = traced ? join(root, 'sample.strace') : undefined;
        // ```
        let trace_path = if traced {
            Some(root.join("sample.strace"))
        } else {
            None
        };
        let setting = TimedSetting {
            root: root.clone(),
            wrapped,
            runtime: None,
            directory: repository_path,
            arguments: arguments.clone(),
            trace: trace_path.clone(),
        };
        let result = timed(&setting, &clock).await.expect("timed sample runs");
        // What: Read the expected status and stderr from the captured value.
        // Why:  both fields are compared with the recorded outcome.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(result).toEqual(case.expected.value);
        // ```
        let expected_status: Option<i32> = match field(expected_value(case), "status") {
            JsonValue::Number(value) => Some(*value as i32),
            JsonValue::Null => None,
            _ => panic!("expected status is a number or null"),
        };
        let expected_stderr: String =
            string_value(field(expected_value(case), "stderr")).to_string();
        assert_eq!(result.elapsed, expected_elapsed, "{}", case_id(case));
        assert_eq!(result.status, expected_status, "{}", case_id(case));
        assert_eq!(result.stderr, expected_stderr, "{}", case_id(case));
        if let Some(trace_file) = trace_path.as_ref() {
            // What: Parse the stand-in's recorded trace arguments.
            // Why:  the argument order pins the strace invocation.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const recorded = JSON.parse(readFileSync(trace, 'utf8'));
            // ```
            let recorded_text: String = read_text(trace_file.as_path());
            let recorded: Vec<String> =
                serde_json::from_str(recorded_text.as_str()).expect("trace arguments are JSON");
            let root_text: String = root.to_string_lossy().into_owned();
            let normalized: Vec<String> =
                normalize_list(&recorded, &[(root_text.as_str(), "<root>")]);
            let expected_trace: Vec<String> =
                from_json(field(expected_value(case), "traceArguments"));
            assert_eq!(normalized, expected_trace, "{}", case_id(case));
        } else {
            // What: A failed wrapped run logs one event line in the sample home.
            // Why:  the stand-in receives the expected arguments and runtime state.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(log).toEqual(case.expected.log ?? []);
            // ```
            let log_path = root.join("home").join("git-stand-in.log");
            if wrapped && log_path.exists() {
                let logged: Vec<String> = crate::measure_git_support::log_lines(log_path.as_path());
                assert_eq!(logged.len(), 1, "{}", case_id(case));
                assert!(
                    logged[0].starts_with("git|") && logged[0].ends_with("|runtime=unset"),
                    "{}: {}",
                    case_id(case),
                    logged[0]
                );
            }
        }
    }
}

/// A failing setup command reports the captured message with its repository path.
#[tokio::test]
async fn setup_failure_matches_captured_case() {
    let fixture: JsonValue = load_fixture(GIT_FIXTURE);
    for case in cases_with_operation(&fixture, "setup") {
        // What: Create a disposable root and repository for the failing setup command.
        // Why:  setup runs real Git and reports the repository path in its message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await setup({ root, directory: repo, arguments_: input.arguments });
        // ```
        let temp = fixture_directory("measure-git-setup-");
        let root = temp.path().join("root");
        std::fs::create_dir_all(root.join("home")).expect("home dir");
        std::fs::create_dir_all(root.join("tools")).expect("tools dir");
        std::fs::create_dir_all(root.join("bin")).expect("bin dir");
        let repo = repository(root.as_path(), "repo")
            .await
            .expect("fixture repository is made");
        let arguments: Vec<String> = from_json(field(field(case, "input"), "arguments"));
        let error = setup(root.as_path(), repo.as_path(), arguments.as_slice())
            .await
            .expect_err("setup reports the failing Git command");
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

/// The thirty-file repository matches the captured files,
/// list and commit subject.
#[tokio::test]
async fn repository_matches_captured_case() {
    let fixture: JsonValue = load_fixture(GIT_FIXTURE);
    for case in cases_with_operation(&fixture, "repository") {
        // What: Make one repository through the production builder.
        // Why:  its tracked files and base commit are compared with the capture.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const created = await repository({ root, name: 'repo' });
        // ```
        let temp = fixture_directory("measure-git-repository-");
        let root = temp.path().join("root");
        std::fs::create_dir_all(root.join("home")).expect("home dir");
        std::fs::create_dir_all(root.join("tools")).expect("tools dir");
        std::fs::create_dir_all(root.join("bin")).expect("bin dir");
        let name: String = string_value(field(field(case, "input"), "name")).to_string();
        let created = repository(root.as_path(), name.as_str())
            .await
            .expect("repository is made");
        let expected = expected_value(case);
        let root_text: String = root.to_string_lossy().into_owned();
        let actual_directory: String = normalize_text(
            created.to_string_lossy().as_ref(),
            &[(root_text.as_str(), "<root>")],
        );
        assert_eq!(
            actual_directory,
            string_value(field(expected, "directory")),
            "{}",
            case_id(case)
        );
        // What: Ask Git for the tracked file list and latest commit subject.
        // Why:  both are stable parts of the captured repository value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const listed = (await runCommand({ command: REAL_GIT, args: ['-C', created, 'ls-files', '-z'], capture: true })).stdout;
        // ```
        let created_text: String = created.to_string_lossy().into_owned();
        let listed = git_capture(
            root.as_path(),
            &[
                String::from("-C"),
                created_text.clone(),
                String::from("ls-files"),
                String::from("-z"),
            ],
        )
        .await;
        let tracked_names: Vec<String> = listed
            .stdout
            .split('\0')
            .filter(|entry| {
                return !entry.is_empty();
            })
            .map(String::from)
            .collect::<Vec<String>>();
        let expected_names: Vec<String> = from_json(field(expected, "trackedNames"));
        assert_eq!(tracked_names, expected_names, "{}", case_id(case));
        let expected_contents: BTreeMap<String, String> =
            from_json(field(expected, "trackedContents"));
        // What: `actual_contents` reads every tracked file from the new repository.
        // Why:  the captured map pins each file's bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const contents = {};
        // ```
        let mut actual_contents: BTreeMap<String, String> = BTreeMap::new();
        for file_name in tracked_names.as_slice() {
            // `file_name` borrows one tracked path; the file is read below the repository root.
            actual_contents.insert(
                file_name.clone(),
                read_text(created.join(file_name).as_path()),
            );
        }
        assert_eq!(actual_contents, expected_contents, "{}", case_id(case));
        let subject = git_capture(
            root.as_path(),
            &[
                String::from("-C"),
                created_text,
                String::from("log"),
                String::from("-1"),
                String::from("--format=%s"),
            ],
        )
        .await;
        assert_eq!(
            subject.stdout,
            string_value(field(expected, "commitSubject")),
            "{}",
            case_id(case)
        );
    }
}

/// Enabling SSH signing sets the four captured configuration pairs in order.
#[tokio::test]
async fn enable_ssh_signing_matches_captured_case() {
    let fixture: JsonValue = load_fixture(GIT_FIXTURE);
    for case in cases_with_operation(&fixture, "enableSshSigning") {
        // What: Make one disposable repository configured with the throwaway key paths.
        // Why:  local Git configuration records those paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await enableSshSigning({ root, directory, key, allowedSigners });
        // ```
        let temp = fixture_directory("measure-git-signing-");
        let root = temp.path().join("root");
        std::fs::create_dir_all(root.join("home")).expect("home dir");
        std::fs::create_dir_all(root.join("tools")).expect("tools dir");
        std::fs::create_dir_all(root.join("bin")).expect("bin dir");
        let repository_path = root.join("repo");
        std::fs::create_dir_all(repository_path.as_path()).expect("repo dir");
        setup(
            root.as_path(),
            repository_path.as_path(),
            &[
                String::from("init"),
                String::from("--quiet"),
                String::from("--initial-branch=main"),
            ],
        )
        .await
        .expect("repository initializes");
        let key = root.join("signing-key");
        let allowed_signers = root.join("allowed-signers");
        enable_ssh_signing(
            root.as_path(),
            repository_path.as_path(),
            key.as_path(),
            allowed_signers.as_path(),
        )
        .await
        .expect("signing configuration succeeds");
        let repository_text: String = repository_path.to_string_lossy().into_owned();
        // What: `configs` reads each of the four settings back from local Git configuration.
        // Why:  the captured value pins the order and exact path values.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const configs = [];
        // ```
        let mut configs: Vec<Vec<String>> = Vec::new();
        for setting_name in [
            "gpg.format",
            "user.signingkey",
            "gpg.ssh.allowedsignersfile",
            "commit.gpgsign",
        ] {
            let outcome = git_capture(
                root.as_path(),
                &[
                    String::from("-C"),
                    repository_text.clone(),
                    String::from("config"),
                    String::from("--local"),
                    String::from("--get"),
                    String::from(setting_name),
                ],
            )
            .await;
            let root_text: String = root.to_string_lossy().into_owned();
            let normalized: String =
                normalize_text(outcome.stdout.trim(), &[(root_text.as_str(), "<root>")]);
            configs.push(vec![String::from(setting_name), normalized]);
        }
        let expected_items = array_items(expected_value(case));
        assert_eq!(configs.len(), expected_items.len(), "{}", case_id(case));
        for (index, expected_item) in expected_items.iter().enumerate() {
            let expected_pair: Vec<String> = from_json(expected_item);
            assert_eq!(configs[index], expected_pair, "{}", case_id(case));
        }
    }
}
