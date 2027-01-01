//! What:
//!  Replays service startup,
//!  listening,
//!  socket limits and runtime removal fixtures.
//! Why:
//!  exact service arguments,
//!  error messages and runtime cleanup pin the reference behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of serviceFixture.cases) assert.deepEqual(await run(testCase), testCase.expected);
//! ```

/// Shared fixture reading and normalization.
use crate::measure_git_support::{
    JsonValue,
    array_items,
    case_id,
    cases_with_operation,
    expected_error,
    expected_value,
    field,
    fixture_directory,
    from_json,
    link_helper,
    load_fixture,
    normalize_list,
    normalize_text,
    read_text,
    short_directory_path,
    string_value,
};
/// The service factory and handle under replay.
use git_policy_cli_bench::measure_git_service::{
    PerfService,
    make_service,
};
/// The wrapper's own instance name function.
use git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
/// Local socket connection check.
use std::os::unix::net::UnixStream;
/// File-system paths for disposable fixtures.
use std::path::{
    Path,
    PathBuf,
};

/// The committed service document.
const SERVICE_FIXTURE: &str = include_str!("../../fixtures/service-measurement/service.json");

/// Check whether a string is thirty-two lowercase hexadecimal digits.
fn is_instance_name(text: &str) -> bool {
    if text.len() != 32 {
        return false;
    }
    return text.bytes().all(|byte| {
        return byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
    });
}

/// Normalize the service argument array with its instance and path placeholders.
fn normalize_service_args(
    recorded: &[String],
    instance: &str,
    token: &str,
    replacements: &[(&str, &str)],
) -> Vec<String> {
    // What: Append the instance replacement after the path replacements.
    // Why:  ordered replacement turns the disposable name into its captured token.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // recorded.map((value) => normalize(value, [[instance, token], ...replacements]));
    // ```
    let mut all_replacements: Vec<(&str, &str)> = vec![(instance, token)];
    all_replacements.extend_from_slice(replacements);
    return normalize_list(recorded, all_replacements.as_slice());
}

/// Run the `makeService` cases through disposable roots and native stand-ins.
#[tokio::test]
async fn make_service_matches_captured_cases() {
    let fixture: JsonValue = load_fixture(SERVICE_FIXTURE);
    for case in cases_with_operation(&fixture, "makeService") {
        // What: Read the service mode from the case input.
        // Why:  each mode exercises one captured service path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { mode } = input;
        // ```
        let mode: String = string_value(field(field(case, "input"), "mode")).to_string();
        let temp = fixture_directory("measure-git-service-");
        let expected = expected_value(case);
        if mode.as_str() == "serve-two" {
            // What: Prepare two worktrees, one fake service program and a short sockets parent.
            // Why:  serve starts one instance per worktree under the derived socket names.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const service = await makeService({ program: fake, root, scratchParent: sockets.path }); await service.serve(first); await service.serve(second);
            // ```
            let root = temp.path().join("root");
            std::fs::create_dir_all(root.join("home")).expect("home dir exists");
            std::fs::create_dir_all(root.join("tools")).expect("tools dir exists");
            std::fs::create_dir_all(root.join("bin")).expect("bin dir exists");
            let first = root.join("first").join(".git");
            let second = root.join("second").join(".git");
            std::fs::create_dir_all(first.as_path()).expect("first git dir exists");
            std::fs::create_dir_all(second.as_path()).expect("second git dir exists");
            let sockets = temp.path().join("sockets");
            std::fs::create_dir_all(sockets.as_path()).expect("sockets dir exists");
            let sockets_short = short_directory_path(sockets.as_path());
            let fake = link_helper(temp.path().join("programs").as_path(), "fake-service");
            let mut service = make_service(
                fake.as_path(),
                root.as_path(),
                Path::new(sockets_short.path.as_str()),
                None,
            )
            .expect("service factory succeeds");
            service
                .serve(first.as_path())
                .await
                .expect("first worktree serves");
            service
                .serve(second.as_path())
                .await
                .expect("second worktree serves");
            let first_name: String = instance_of(first.as_path());
            let second_name: String = instance_of(second.as_path());
            assert_ne!(first_name, second_name, "{}", case_id(case));
            assert!(is_instance_name(first_name.as_str()), "{}", case_id(case));
            assert!(is_instance_name(second_name.as_str()), "{}", case_id(case));
            let expected_served = array_items(field(expected, "served"));
            let names: [&str; 2] = [first_name.as_str(), second_name.as_str()];
            let tokens: [&str; 2] = ["<instance-first>", "<instance-second>"];
            let diff_expected: bool = match field(expected, "distinctInstances") {
                JsonValue::Bool(value) => *value,
                _ => panic!("distinctInstances is a boolean"),
            };
            assert_eq!(
                first_name != second_name,
                diff_expected,
                "{}",
                case_id(case)
            );
            let runtime_text: String = service.runtime.to_string_lossy().into_owned();
            let root_text: String = root.to_string_lossy().into_owned();
            for index in 0..2 {
                // What: Read one served worktree's socket arguments and acceptance.
                // Why:  the captured value pins the socket path, journal and instance options.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const socket = join(service.runtime, 'monochromatic-git-policy-cli', `${name}.sock`);
                // ```
                let socket: PathBuf = service
                    .runtime
                    .join("monochromatic-git-policy-cli")
                    .join(format!("{}.sock", names[index]));
                let accepted: bool = UnixStream::connect(socket.as_path()).is_ok();
                let recorded: Vec<String> = serde_json::from_str(
                    read_text(Path::new(
                        format!("{}.arguments", socket.to_string_lossy()).as_str(),
                    ))
                    .as_str(),
                )
                .expect("service arguments are JSON");
                let normalized = normalize_service_args(
                    recorded.as_slice(),
                    names[index],
                    tokens[index],
                    &[
                        (runtime_text.as_str(), "<runtime>"),
                        (root_text.as_str(), "<root>"),
                    ],
                );
                let expected_entry = &expected_served[index];
                let expected_accepted: bool = match field(expected_entry, "accepted") {
                    JsonValue::Bool(value) => *value,
                    _ => panic!("accepted is a boolean"),
                };
                let expected_arguments: Vec<String> = from_json(field(expected_entry, "arguments"));
                let expected_shape: bool = match field(expected_entry, "instanceShape") {
                    JsonValue::Bool(value) => *value,
                    _ => panic!("instanceShape is a boolean"),
                };
                assert_eq!(accepted, expected_accepted, "{}", case_id(case));
                assert_eq!(normalized, expected_arguments, "{}", case_id(case));
                assert_eq!(
                    is_instance_name(names[index]),
                    expected_shape,
                    "{}",
                    case_id(case)
                );
            }
            service.stop().await.expect("service stops");
            let removed_expected: bool = match field(expected, "runtimeRemoved") {
                JsonValue::Bool(value) => *value,
                _ => panic!("runtimeRemoved is a boolean"),
            };
            assert_eq!(
                !service.runtime.exists(),
                removed_expected,
                "{}",
                case_id(case)
            );
            continue;
        }
        // What: Build the failing and long-socket roots named by each mode.
        // Why:  both expect one serve refusal and a removed runtime after stop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = join(caseDir, 'root'); await mkdir(join(root, 'repo', '.git'), { recursive: true });
        // ```
        let root = temp.path().join("root");
        let git_dir = root.join("repo").join(".git");
        std::fs::create_dir_all(git_dir.as_path()).expect("git dir exists");
        std::fs::create_dir_all(root.join("home")).expect("home dir exists");
        let short_root = match mode.as_str() {
            "failing" => {
                let sockets = temp.path().join("sockets");
                std::fs::create_dir_all(sockets.as_path()).expect("sockets dir exists");
                short_directory_path(sockets.as_path())
            }
            "long-socket" => {
                let deep = root.join("x".repeat(100));
                std::fs::create_dir_all(deep.as_path()).expect("deep dir exists");
                short_directory_path(temp.path())
            }
            other => panic!("unknown service mode {other}"),
        };
        let scratch_parent: PathBuf = if mode.as_str() == "failing" {
            PathBuf::from(short_root.path.as_str())
        } else {
            root.join("x".repeat(100))
        };
        let program_name: &str = if mode.as_str() == "failing" {
            "failing-service"
        } else {
            "fake-service"
        };
        let program: PathBuf = link_helper(temp.path().join("programs").as_path(), program_name);
        // What: Keep the short-path handle alive until the service stops.
        // Why:  `/proc/<pid>/fd/<n>` resolves only while the directory descriptor stays open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await using sockets = await socketFolder();
        // ```
        let _short_handle = short_root;
        let mut service: PerfService = make_service(
            program.as_path(),
            root.as_path(),
            scratch_parent.as_path(),
            None,
        )
        .expect("service factory succeeds");
        let instance: String = instance_of(git_dir.as_path());
        let error = service
            .serve(git_dir.as_path())
            .await
            .expect_err("service serve fails");
        let runtime_text: String = service.runtime.to_string_lossy().into_owned();
        let root_text: String = root.to_string_lossy().into_owned();
        let message: String = normalize_text(
            error.to_string().as_str(),
            &[
                (runtime_text.as_str(), "<runtime>"),
                (root_text.as_str(), "<root>"),
                (instance.as_str(), "<instance>"),
            ],
        );
        let (expected_name, expected_message) = expected_error(case);
        assert_eq!(error.name(), expected_name, "{}", case_id(case));
        assert_eq!(message, expected_message, "{}", case_id(case));
        service.stop().await.expect("service stops");
        let removed_expected: bool = match field(expected, "runtimeRemoved") {
            JsonValue::Bool(value) => *value,
            _ => panic!("runtimeRemoved is a boolean"),
        };
        assert_eq!(
            !service.runtime.exists(),
            removed_expected,
            "{}",
            case_id(case)
        );
    }
}
