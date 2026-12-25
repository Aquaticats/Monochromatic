//! What:
//!  Replays page-cache eviction requests,
//!  remote refusal and shaped repository copies.
//! Why:
//!  exact dd arguments,
//!  refusal text,
//!  copied hooks and refreshed state pin the reference behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of shapeFixture.cases) assert.deepEqual(run(testCase), testCase.expected);
//! ```

/// Shared fixture reading and normalization.
use crate::measure_git_support::{
    JsonValue,
    case_id,
    cases_with_operation,
    expected_error,
    expected_value,
    field,
    fixture_directory,
    from_json,
    load_fixture,
    maybe_field,
    normalize_list,
    normalize_text,
    read_text,
    string_value,
};
/// The command runner used to read Git's configuration and status in checks.
use git_policy_cli_bench::measure_git_command::{
    RunRequest,
    run_command,
};
/// The real-Git environment used by fixture commands.
use git_policy_cli_bench::measure_git_git::{
    REAL_GIT,
    environment,
    repository,
    setup,
};
/// The shape,
/// eviction and copy functions under replay.
use git_policy_cli_bench::measure_git_shape::{
    ShapeCopy,
    copy_repository,
    eviction_requests,
    make_fixture,
    shaped_repository,
};
/// Standard map for copied hook contents.
use std::collections::BTreeMap;
/// File-system paths for disposable fixtures.
use std::path::Path;

/// The committed shape document.
const SHAPE_FIXTURE: &str = include_str!("../../fixtures/service-measurement/shape.json");

/// What:
///  A folder that every Linux system keeps in memory,
///  as a `tmpfs` file system.
/// Why:
///  `tmpfs` has no reflinks,
///  also where the build folder is on a file system that has them,
///  so the refusal is met on every machine that runs the tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILE_SYSTEM_WITHOUT_REFLINKS = '/dev/shm';
/// ```
const FILE_SYSTEM_WITHOUT_REFLINKS: &str = "/dev/shm";

/// Prepare the small root directory layout used by fixture repositories.
fn make_root_dirs(root: &Path) {
    // What: Create the three directories the sample environment names.
    // Why:  real-Git commands receive PATH and HOME under them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of ['bin', 'home', 'tools']) await mkdir(join(root, name));
    // ```
    std::fs::create_dir_all(root.join("home")).expect("home dir exists");
    std::fs::create_dir_all(root.join("tools")).expect("tools dir exists");
    std::fs::create_dir_all(root.join("bin")).expect("bin dir exists");
}

/// Run one real-Git read command for a fixture check.
async fn git_out(
    root: &Path,
    arguments: &[String],
) -> String {
    // What: Build a direct real-Git request with the fixture environment.
    // Why:  status and configuration values are read through production's runner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // (await runCommand({ command: REAL_GIT, args, capture: true, env: environment({ root, wrapped: false }) })).stdout;
    // ```
    let request = RunRequest {
        program: String::from(REAL_GIT),
        arguments: arguments.to_vec(),
        cwd: None,
        clear_environment: true,
        environment: environment(root, false, None).to_pairs(),
        allow_failure: false,
    };
    let outcome = run_command(&request)
        .await
        .expect("fixture Git command runs");
    return outcome.stdout;
}

/// The page-cache eviction requests match the captured `dd` argument lists in order.
#[tokio::test]
async fn eviction_requests_match_captured_case() {
    let fixture: JsonValue = load_fixture(SHAPE_FIXTURE);
    for case in cases_with_operation(&fixture, "evictRepositoryCache") {
        // What: Make one repository with a single pack file and ask for eviction requests.
        // Why:  the request list is the exact command sequence the reference runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await evictRepositoryCache(repo);
        // ```
        let temp = fixture_directory("measure-git-evict-");
        let root = temp.path().join("root");
        make_root_dirs(root.as_path());
        let repo = repository(root.as_path(), "dd-repo")
            .await
            .expect("fixture repository is made");
        let pack_file = repo
            .join(".git")
            .join("objects")
            .join("pack")
            .join("pack-test.pack");
        std::fs::write(pack_file, "").expect("pack file exists");
        let requests = eviction_requests(repo.as_path()).expect("eviction requests build");
        let root_text: String = root.to_string_lossy().into_owned();
        // What: `actual` normalizes each request's argument list.
        // Why:  the captured corpus stores placeholders for the disposable root path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = requests.map((request) => request.arguments);
        // ```
        let mut actual: Vec<Vec<String>> = Vec::new();
        for request in requests.as_slice() {
            assert_eq!(request.program, "dd", "{}", case_id(case));
            actual.push(normalize_list(
                request.arguments.as_slice(),
                &[(root_text.as_str(), "<root>")],
            ));
        }
        let expected: Vec<Vec<String>> = from_json(expected_value(case));
        assert_eq!(actual, expected, "{}", case_id(case));
    }
}

/// A shape repository with a remote is refused with the captured message.
#[tokio::test]
async fn shaped_repository_refuses_remotes_like_captured_case() {
    let fixture: JsonValue = load_fixture(SHAPE_FIXTURE);
    for case in cases_with_operation(&fixture, "shapedRepository") {
        // What: Only the remote-refusal case carries an expected error.
        // Why:  the successful copy case is checked by its own test below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await expect(shapedRepository(...)).rejects.toThrow(case.expected.error.message);
        // ```
        let expected_object: &JsonValue = field(case, "expected");
        let has_error: bool = matches!(
            maybe_field(expected_object, "error"),
            Some(JsonValue::Object(_))
        );
        if !has_error {
            continue;
        }
        let temp = fixture_directory("measure-git-shape-remote-");
        let root = temp.path().join("root");
        make_root_dirs(root.as_path());
        let shape_repo = root.join("shape-remote");
        std::fs::create_dir_all(shape_repo.as_path()).expect("shape dir exists");
        setup(
            root.as_path(),
            shape_repo.as_path(),
            &[
                String::from("init"),
                String::from("--quiet"),
                String::from("--initial-branch=main"),
            ],
        )
        .await
        .expect("shape initializes");
        setup(
            root.as_path(),
            shape_repo.as_path(),
            &[
                String::from("remote"),
                String::from("add"),
                String::from("origin"),
                String::from("https://example.invalid/repo.git"),
            ],
        )
        .await
        .expect("remote is added");
        let error = shaped_repository(
            root.as_path(),
            "copy-remote",
            shape_repo.as_path(),
            None,
            ShapeCopy::Plain,
        )
        .await
        .expect_err("shape with remote is refused");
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

/// What:
///  Make a disposable folder on the file system without reflinks,
///  removed when the returned `TempDir` goes out of scope.
/// Why:
///  both refusal tests need one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const temp = await mkdtemp(join(FILE_SYSTEM_WITHOUT_REFLINKS, prefix));
/// ```
fn folder_without_reflinks(prefix: &str) -> tempfile::TempDir {
    // `expect` ends the test with this sentence on a machine that has no such folder.
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(FILE_SYSTEM_WITHOUT_REFLINKS)
        .expect("folder on a file system without reflinks is created");
}

/// What:
///  Assert that `message` is the refusal of a reflink copy of `shape`.
/// Why:
///  `cp`'s own `failed to clone` shows that it was asked to clone and could not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(message).toContain(...);
/// ```
fn assert_reflink_refusal(
    message: &str,
    shape: &Path,
) {
    let refusal: String = format!(
        "did not take a reflink copy of the shape repository {};",
        shape.to_string_lossy()
    );
    assert!(message.contains(refusal.as_str()), "{message}");
    assert!(message.contains("failed to clone"), "{message}");
}

/// A reflink copy on a file system without reflinks is refused by a sentence naming the shape.
#[tokio::test]
async fn reflink_copy_is_refused_on_a_file_system_without_reflinks() {
    let temp = folder_without_reflinks("measure-git-shape-no-reflink-");
    // What: A folder with one file that is not empty.
    // Why:  `cp` clones a file's blocks, so an empty one would show nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(shape); await writeFile(join(shape, 'file'), 'shape\n');
    // ```
    let shape = temp.path().join("shape");
    std::fs::create_dir(shape.as_path()).expect("shape folder exists");
    std::fs::write(shape.join("file"), "shape\n").expect("file exists");
    // What: Ask for a reflink copy; `expect_err` takes the error and ends the test on success.
    // Why:  this is the copy a measurement asks for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await expect(copyRepository(shape, directory, 'reflink')).rejects.toThrow();
    // ```
    let error = copy_repository(
        shape.as_path(),
        temp.path().join("copy").as_path(),
        ShapeCopy::Reflink,
    )
    .await
    .expect_err("a reflink copy is refused where no reflink can be made");
    assert_reflink_refusal(error.to_string().as_str(), shape.as_path());
}

/// The fixture a measurement asks for is refused where its shape cannot be reflink copied,
/// never copied byte by byte.
/// The shape stands in the build folder,
/// where Git may write on every machine,
/// and the fixture's root on another file system.
#[tokio::test]
async fn measurement_fixture_is_never_copied_byte_by_byte() {
    let shape_temp = fixture_directory("measure-git-shape-source-");
    let shape_root = shape_temp.path().join("root");
    make_root_dirs(shape_root.as_path());
    let shape = repository(shape_root.as_path(), "shape")
        .await
        .expect("shape repository is made");
    let temp = folder_without_reflinks("measure-git-shape-other-file-system-");
    let root = temp.path().join("root");
    make_root_dirs(root.as_path());
    // What: Ask through `make_fixture`, the entry every measurement uses.
    // Why:  the way of copying a real run hands in is what is under test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await expect(makeFixture({ root, name: 'copy', shape })).rejects.toThrow();
    // ```
    let error = make_fixture(root.as_path(), "copy", Some(shape.as_path()), None)
        .await
        .expect_err("a measurement fixture is refused where no reflink can be made");
    assert_reflink_refusal(error.to_string().as_str(), shape.as_path());
}

/// The shaped copy has the captured hooks,
/// untracked cache and clean status.
#[tokio::test]
async fn shaped_repository_matches_captured_copy_case() {
    let fixture: JsonValue = load_fixture(SHAPE_FIXTURE);
    for case in cases_with_operation(&fixture, "shapedRepository") {
        let expected_object: &JsonValue = field(case, "expected");
        let has_value: bool = matches!(
            maybe_field(expected_object, "value"),
            Some(JsonValue::Object(_))
        );
        if !has_value {
            continue;
        }
        // What: Build a clean shape repository with one tracked file.
        // Why:  the copy test observes copied hooks, config and clean status.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const shaped = await shapedRepository({ root, name: 'shaped-copy', shape: shapeClean, hooksFrom });
        // ```
        let temp = fixture_directory("measure-git-shape-copy-");
        let root = temp.path().join("root");
        make_root_dirs(root.as_path());
        let shape_clean = root.join("shape-clean");
        std::fs::create_dir_all(shape_clean.as_path()).expect("shape clean dir exists");
        setup(
            root.as_path(),
            shape_clean.as_path(),
            &[
                String::from("init"),
                String::from("--quiet"),
                String::from("--initial-branch=main"),
            ],
        )
        .await
        .expect("shape initializes");
        std::fs::write(shape_clean.join("README.md"), "shape\n").expect("README exists");
        setup(
            root.as_path(),
            shape_clean.as_path(),
            &[String::from("add"), String::from("--"), String::from(".")],
        )
        .await
        .expect("shape adds files");
        setup(
            root.as_path(),
            shape_clean.as_path(),
            &[
                String::from("commit"),
                String::from("--quiet"),
                String::from("--message=shape"),
            ],
        )
        .await
        .expect("shape commits");
        let hooks_from = root.join("hooks-from");
        std::fs::create_dir_all(hooks_from.as_path()).expect("hooks dir exists");
        std::fs::write(hooks_from.join("post-commit"), "post-commit\n").expect("hook exists");
        std::fs::write(hooks_from.join("pre-push"), "pre-push\n").expect("hook exists");
        std::fs::write(hooks_from.join("pre-commit"), "pre-commit\n").expect("hook exists");
        // What: Ask for a copy of every byte.
        // Why:  what is checked here follows the copy, so it has to hold on a file system without reflinks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await shapedRepository({ root, name, shape, hooksFrom, copy: 'plain' });
        // ```
        let shaped = shaped_repository(
            root.as_path(),
            "shaped-copy",
            shape_clean.as_path(),
            Some(hooks_from.as_path()),
            ShapeCopy::Plain,
        )
        .await
        .expect("shaped copy is made");
        let expected = expected_value(case);
        let root_text: String = root.to_string_lossy().into_owned();
        let actual_directory: String = normalize_text(
            shaped.to_string_lossy().as_ref(),
            &[(root_text.as_str(), "<root>")],
        );
        assert_eq!(
            actual_directory,
            string_value(field(expected, "directory")),
            "{}",
            case_id(case)
        );
        // What: List non-sample hooks copied into the fixture.
        // Why:  only existing policy hooks are copied from the imitated directory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const hookNames = (await readdir(join(shaped, '.git', 'hooks'))).filter((name) => !name.endsWith('.sample')).sort();
        // ```
        let mut hook_names: Vec<String> = Vec::new();
        for hook_entry in std::fs::read_dir(shaped.join(".git").join("hooks")).expect("hooks list")
        {
            // `hook_entry` borrows one hook file; sample hooks are ignored.
            let found_entry = hook_entry.expect("hook entry reads");
            let name: String = found_entry.file_name().to_string_lossy().into_owned();
            if !name.ends_with(".sample") {
                hook_names.push(name);
            }
        }
        hook_names.sort();
        let expected_names: Vec<String> = from_json(field(expected, "hookNames"));
        assert_eq!(hook_names, expected_names, "{}", case_id(case));
        let expected_hooks: BTreeMap<String, String> = from_json(field(expected, "copiedHooks"));
        // What: Read each copied hook's content.
        // Why:  the captured map pins each hook's bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const name of hookNames) copiedHooks[name] = await readFile(join(shaped, '.git', 'hooks', name), 'utf8');
        // ```
        let mut copied_hooks: BTreeMap<String, String> = BTreeMap::new();
        for name in hook_names.as_slice() {
            // `name` borrows one hook name; its content is read under the copied hooks directory.
            copied_hooks.insert(
                name.clone(),
                read_text(shaped.join(".git").join("hooks").join(name).as_path()),
            );
        }
        assert_eq!(copied_hooks, expected_hooks, "{}", case_id(case));
        let shaped_text: String = shaped.to_string_lossy().into_owned();
        let untracked_cache: String = git_out(
            root.as_path(),
            &[
                String::from("-C"),
                shaped_text.clone(),
                String::from("config"),
                String::from("--get"),
                String::from("core.untrackedcache"),
            ],
        )
        .await;
        assert_eq!(
            untracked_cache.trim(),
            string_value(field(expected, "untrackedCache")),
            "{}",
            case_id(case)
        );
        let status: String = git_out(
            root.as_path(),
            &[
                String::from("-C"),
                shaped_text,
                String::from("status"),
                String::from("--porcelain"),
            ],
        )
        .await;
        assert_eq!(
            status,
            string_value(field(expected, "status")),
            "{}",
            case_id(case)
        );
    }
}
