//! What:
//!  Replays one captured assert-ordered-folder-sweeps case through the real binary.
//! Why:
//!  The added controls must match the captured TypeScript behavior at the command boundary,
//!  with an inert Git stand-in,
//!  a sterile home and runtime folder,
//!  and the captured expected streams,
//!  calls and tree after each step.

/// Import the fixture loading and materialization helpers.
use crate::assert_ordered_folder_sweeps_support::assert_ordered_folder_sweeps_fixture::{
    load_case,
    materialize_case,
    scratch_parent,
};
/// Import tree snapshot and root normalization helpers.
use crate::assert_ordered_folder_sweeps_support::assert_ordered_folder_sweeps_snapshot::{
    normalize_value,
    snapshot_tree,
};
/// Import the compiled stand-in's fixed commit hash.
use git_policy_cli_container_tests::apply_source_move_git_stand_in_program::STAND_IN_COMMIT_HASH;
/// Import the repository root helper for the live placement control.
use git_policy_cli_container_tests::container_image_base_image_constants::repository_root;
/// Import concrete placement collaborators.
use git_policy_cli_container_tests::source_move_composition_boundaries::ConcreteMoveTargetChecks;
use git_policy_cli_container_tests::source_move_composition_layout::ConcreteLayoutReader;
/// Import the placement reader and its input record.
use git_policy_cli_container_tests::source_move_model_reading_the_placement::{
    ReadPlacementInput,
    read_placement,
};
/// Import deserialization for one recorded stand-in call line.
use serde::Deserialize;
/// Import JSON values.
use serde_json::Value;
/// Import filesystem operations and Unix permissions.
use std::fs;
use std::os::unix::fs::PermissionsExt;
/// Import owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import process spawning.
use std::process::{
    Command,
    Output,
};
/// Import temporary directories.
use tempfile::TempDir;

/// What:
///  One recorded stand-in Git call parsed from the fixture log.
///  Its sibling a bare vector would not carry the `args` field name the log writes.
/// Why:
///  The test compares each recorded argument array with the captured expected arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordedCall = { readonly args: readonly string[] };
/// ```
#[derive(Debug, Deserialize)]
struct RecordedGitCall {
    /// The argument words the move passed to the stand-in Git program.
    args: Vec<String>,
}

/// What:
///  The two source folders the split carried the formerly refused folders into.
///  Its sibling spelling old `native/` paths would read folders that no longer stand.
/// Why:
///  The live placement control reads exactly the folders the original TypeScript test named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folders = ['the_real_git_and_the_stand_ins_a_control_starts', 'extra_working_folders_for_one_project/copying_ignored_files_into_a_stage'];
/// ```
const LIVE_SPLIT_FOLDERS: [&str; 2] = [
    "the_real_git_and_the_stand_ins_a_control_starts",
    "extra_working_folders_for_one_project/copying_ignored_files_into_a_stage",
];

/// What:
///  Read the JSON lines the compiled stand-in Git wrote.
///  Its sibling returning an error on an absent log would fail cases with no Git call.
/// Why:
///  Every step compares the exact cumulative Git call arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const calls = existsSync(log) ? readFileSync(log, 'utf8').split('\n').filter(Boolean).map(JSON.parse).map((entry) => entry.args) : [];
/// ```
fn read_git_calls(log_path: &Path) -> Vec<Vec<String>> {
    if !log_path.exists() {
        return Vec::new();
    }
    // What: The log file's whole text.
    // Why: Each non-empty line is one recorded call object.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readFileSync(logPath, 'utf8');
    // ```
    let text: String = fs::read_to_string(log_path).expect("stand-in git log is readable");
    // What: Every argument array the stand-in recorded in order.
    // Why: The test compares this list with the captured expected calls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const calls: string[][] = [];
    // ```
    let mut calls: Vec<Vec<String>> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        // What: One recorded call parsed from its JSON line.
        // Why: Its `args` array is the command boundary the move crossed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const call = JSON.parse(line);
        // ```
        let call: RecordedGitCall =
            serde_json::from_str(line).expect("stand-in git log line is valid JSON");
        calls.push(call.args);
    }
    return calls;
}

/// What:
///  Install the compiled Rust stand-in as `git` in the disposable tools folder.
///  Its sibling a Node-shebang stand-in would require a Node search path.
/// Why:
///  The Rust tests exercise the inert stand-in without recreating the TypeScript Node fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// copyFileSync(CARGO_BIN_EXE_apply_source_move_git_stand_in, join(tools, 'git'));
/// chmodSync(join(tools, 'git'), 0o755);
/// ```
fn install_stand_in(
    tools: &Path,
    needs_root_guard: bool,
) -> Option<PathBuf> {
    // What: The compiled Rust stand-in binary path.
    // Why: Cargo exposes the built stand-in to integration tests through this name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const compiled = process.env.CARGO_BIN_EXE_apply_source_move_git_stand_in;
    // ```
    let compiled: &str = env!("CARGO_BIN_EXE_apply_source_move_git_stand_in");
    // What: The program name every move starts through `PATH`.
    // Why: The move invokes the plain word `git` from its configured search path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = join(tools, 'git');
    // ```
    let target: PathBuf = tools.join("git");
    if !needs_root_guard {
        fs::copy(compiled, target.as_path()).expect("stand-in git binary is copied");
        fs::set_permissions(target.as_path(), fs::Permissions::from_mode(0o755))
            .expect("stand-in git mode is set");
        return None;
    }
    // What: The forwarded compiled stand-in path behind the root-check wrapper.
    // Why: The wrapper checks the working folder before starting the compiled binary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const forwarded = join(tools, 'inert-git-stand-in');
    // ```
    let forwarded: PathBuf = tools.join("inert-git-stand-in");
    fs::copy(compiled, forwarded.as_path()).expect("forwarded stand-in binary is copied");
    fs::set_permissions(forwarded.as_path(), fs::Permissions::from_mode(0o755))
        .expect("forwarded stand-in mode is set");
    // What: A tiny shell wrapper that refuses a Git call below the repository root.
    // Why: The original fixture proved the move always starts Git at the repository root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.env.FIXTURE_GIT_ONLY_AT_ROOT && process.cwd() !== process.env.FIXTURE_REPOSITORY_ROOT) { ... exit(1); }
    // ```
    let wrapper: &str = concat!(
        "#!/bin/sh\n",
        "if [ -n \"$FIXTURE_GIT_ONLY_AT_ROOT\" ] && [ \"$(pwd)\" != \"$FIXTURE_REPOSITORY_ROOT\" ]; then\n",
        "  printf '%s\\n' '{\"type\":\"finding\",\"policyId\":\"require-root\",\"code\":\"require-root/not-at-root\",\"message\":\"not at the root of the git repository\"}'\n",
        "  exit 1\n",
        "fi\n",
        "exec \"$FIXTURE_GIT_PROGRAM\" \"$@\"\n",
    );
    fs::write(target.as_path(), wrapper).expect("stand-in root guard wrapper is written");
    fs::set_permissions(target.as_path(), fs::Permissions::from_mode(0o755))
        .expect("stand-in root guard wrapper mode is set");
    return Some(forwarded);
}

/// What:
///  Build the command argument array one captured step names.
///  Its sibling hardcoding one case's arguments would ignore step words.
/// Why:
///  Every case spells the same fixture roots and adds its own extra words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ['--crate-root', root, '--repository-root', root, '--data', join(root, 'data.json'), ...words];
/// ```
fn resolved_words(
    step: &Value,
    root_text: &str,
) -> Vec<String> {
    // What: The argument words every captured step receives before its extra words.
    // Why: The fixture materializes its data under the disposable root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = ['--crate-root', root, ...];
    // ```
    let mut words: Vec<String> = vec![
        "--crate-root".to_string(),
        root_text.to_string(),
        "--repository-root".to_string(),
        root_text.to_string(),
        "--data".to_string(),
        Path::new(root_text).join("data.json").to_string_lossy().into_owned(),
        "--decided".to_string(),
        Path::new(root_text).join("decided").to_string_lossy().into_owned(),
        "--target-tree-files".to_string(),
        Path::new(root_text).join("target-tree.md").to_string_lossy().into_owned(),
        "--lifts".to_string(),
        Path::new(root_text).join("lifts.json").to_string_lossy().into_owned(),
        "--group".to_string(),
        Path::new(root_text)
            .join("the-group-of-each-target-folder.json")
            .to_string_lossy()
            .into_owned(),
        "--message-prefix".to_string(),
        "refactor".to_string(),
    ];
    if let Some(extra) = step.get("words").and_then(Value::as_array) {
        for item in extra {
            // What: One extra word the step supplied.
            // Why: It selects dry run or another command-line choice.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // words.push(item);
            // ```
            let word: &str = item.as_str().expect("step word is text");
            words.push(word.to_string());
        }
    }
    return words;
}

/// What:
///  Run one captured step through the real every-source-folder binary.
///  Its sibling calling the library directly would skip the process boundary.
/// Why:
///  Each control must exercise the program's own working folder,
///  environment and streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = spawnSync(binary, args, { cwd, env });
/// ```
fn run_step(
    step: &Value,
    fixture_root: &Path,
    tools_root: &Path,
    home: &Path,
    runtime: &Path,
    git_log: &Path,
    git_program: Option<&Path>,
    root_text: &str,
) -> Value {
    // What: The finished child command builder.
    // Why: Its working directory,
    // environment and arguments come from this step alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawn(binary, args, { cwd, env });
    // ```
    let mut command: Command =
        Command::new(env!("CARGO_BIN_EXE_apply_source_move_every_source_folder"));
    command.args(resolved_words(step, root_text).as_slice());
    // What: The folder the command process starts in.
    // Why: One case starts below the repository root to test the root guard.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cwd = startedIn ? join(root, startedIn) : root;
    // ```
    let start_directory: PathBuf = match step.get("started_in").and_then(Value::as_str) {
        Some(relative) => fixture_root.join(relative),
        None => fixture_root.to_path_buf(),
    };
    command.current_dir(start_directory.as_path());
    // What: The inherited search path words.
    // Why: The formatter still comes from the test's own toolchain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inheritedPath = process.env.PATH ?? '';
    // ```
    let inherited_path: std::ffi::OsString = std::env::var_os("PATH").unwrap_or_default();
    // What: The child's search path with the stand-in tools folder first.
    // Why: The move starts the plain word `git` and must find the inert stand-in first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const childPath = [tools, inheritedPath].join(':');
    // ```
    let mut path_parts: Vec<PathBuf> = vec![tools_root.to_path_buf()];
    path_parts.extend(std::env::split_paths(inherited_path.as_os_str()));
    let child_path = std::env::join_paths(path_parts).expect("child search path joins");
    command.env("PATH", child_path);
    command.env("HOME", home);
    command.env("XDG_RUNTIME_DIR", runtime);
    command.env_remove("DBUS_SESSION_BUS_ADDRESS");
    command.env_remove("FIXTURE_GIT_ONLY_AT_ROOT");
    command.env_remove("FIXTURE_GIT_TREE_STATUS");
    command.env_remove("FIXTURE_GIT_STATUS");
    command.env_remove("FIXTURE_GIT_LS_TREE");
    command.env_remove("FIXTURE_GIT_REFUSE_INDEX");
    command.env_remove("FIXTURE_GIT_PROGRAM");
    command.env("FIXTURE_GIT_LOG", git_log);
    command.env("FIXTURE_REPOSITORY_ROOT", root_text);
    if let Some(program) = git_program {
        command.env("FIXTURE_GIT_PROGRAM", program);
    }
    if let Some(environment) = step.get("environment").and_then(Value::as_object) {
        for (key, value) in environment {
            // What: One environment value the step names.
            // Why: It prompts the stand-in's dirty status or root-only refusal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // command.env(key, value);
            // ```
            let text: &str = value.as_str().expect("step environment value is text");
            command.env(key, text);
        }
    }
    // What: The finished command output.
    // Why: Its status and streams are compared with the captured outcome.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = spawnSync(binary, args, { cwd, env, encoding: 'utf8' });
    // ```
    let output: Output = command.output().expect("assert-ordered-folder-sweeps command starts");
    // What: The recorded Git call arrays read after this step.
    // Why: Expected calls accumulate across a multi-step case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gitCalls = readGitCalls(gitLog);
    // ```
    let git_calls: Vec<Vec<String>> = read_git_calls(git_log);
    // What: The fixture's complete tree snapshot after this step.
    // Why: A move's file writes, removals and links are part of its outcome.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tree = snapshotTree(root);
    // ```
    let tree: Value = snapshot_tree(fixture_root);
    // What: The unnormalized outcome object.
    // Why: All five fields are built before replacing the disposable root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const actual = { status: result.status, stdout: result.stdout, stderr: result.stderr, gitCalls, tree };
    // ```
    let mut actual = serde_json::Map::new();
    actual.insert(
        "status".to_string(),
        Value::from(output.status.code().unwrap_or(-1)),
    );
    actual.insert(
        "stdout".to_string(),
        Value::String(String::from_utf8_lossy(output.stdout.as_slice()).into_owned()),
    );
    actual.insert(
        "stderr".to_string(),
        Value::String(String::from_utf8_lossy(output.stderr.as_slice()).into_owned()),
    );
    actual.insert(
        "gitCalls".to_string(),
        serde_json::to_value(&git_calls).expect("git calls serialize"),
    );
    actual.insert("tree".to_string(), tree);
    return normalize_value(&Value::Object(actual), root_text);
}

/// What:
///  Compare one actual outcome object with its captured expected fields.
///  Its sibling comparing only status would miss streams,
///  calls and file changes.
/// Why:
///  Each step's behavioral contract is the complete normalized outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const field of ['status', 'stdout', 'stderr', 'gitCalls', 'tree']) expect(actual[field]).toEqual(expected[field]);
/// ```
fn assert_step_outcome(
    case_name: &str,
    step_number: usize,
    actual: &Value,
    expected: &Value,
) {
    for field in ["status", "stdout", "stderr", "gitCalls", "tree"] {
        assert_eq!(
            actual.get(field),
            expected.get(field),
            "case {case_name} step {step_number} field {field} differs"
        );
    }
}

/// What:
///  Replay one captured case through the real every-source-folder binary.
///  Its sibling running the library directly would skip the process boundary.
/// Why:
///  These controls prove all added behavioral cases match the TypeScript captures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runCase(caseName);
/// ```
pub fn replay_case(case_name: &str) {
    // What: The committed case JSON value.
    // Why: Its base,
    // overlay and expected steps are the durable oracle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const testCase = loadCase(caseName);
    // ```
    let case: Value = load_case(case_name);
    // What: The materialized disposable fixture folder.
    // Why: Every step of this case runs against the same tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = materializeCase(testCase);
    // ```
    let fixture: TempDir = materialize_case(&case);
    // What: The disposable tools folder.
    // Why: Stand-in programs,
    // home and runtime stay outside the snapshotted fixture tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tools = mkdtemp(join(scratchParent(), 'assert-ordered-folder-sweeps-tools-'));
    // ```
    let tools: TempDir = tempfile::Builder::new()
        .prefix("assert-ordered-folder-sweeps-tools-")
        .tempdir_in(scratch_parent())
        .expect("disposable tools directory is created");
    // What: The sterile home folder for the command child.
    // Why: A run must not read or write the real user's home state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = join(tools, 'home');
    // ```
    let home: PathBuf = tools.path().join("home");
    fs::create_dir_all(home.as_path()).expect("sterile home directory is created");
    // What: The sterile runtime folder for the command child.
    // Why: A run must not touch the real session runtime directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtime = join(tools, 'runtime');
    // ```
    let runtime: PathBuf = tools.path().join("runtime");
    fs::create_dir_all(runtime.as_path()).expect("sterile runtime directory is created");
    fs::set_permissions(runtime.as_path(), fs::Permissions::from_mode(0o700))
        .expect("sterile runtime mode is set");
    // What: The steps array of the committed case.
    // Why: Single-step and chained-sweep cases share one replay loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const steps = testCase.steps;
    // ```
    let steps: &Vec<Value> = case
        .get("steps")
        .and_then(Value::as_array)
        .expect("case carries its steps");
    // What: Whether any step asks the stand-in to refuse calls outside the root.
    // Why: Only that case needs the root-check wrapper around the compiled stand-in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const needsRootGuard = steps.some((step) => step.environment?.FIXTURE_GIT_ONLY_AT_ROOT !== undefined);
    // ```
    let needs_root_guard: bool = steps.iter().any(|step| {
        return step
            .get("environment")
            .and_then(Value::as_object)
            .is_some_and(|environment| {
                return environment.contains_key("FIXTURE_GIT_ONLY_AT_ROOT");
            });
    });
    // What: The forwarded compiled stand-in path when the wrapper stands in front.
    // Why: The wrapper must start the compiled inert program at the checked folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gitProgram = installStandIn(tools, needsRootGuard);
    // ```
    let git_program: Option<PathBuf> = install_stand_in(tools.path(), needs_root_guard);
    // What: The file the stand-in appends its recorded calls to.
    // Why: Every step compares the cumulative call list with the captured expected list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gitLog = join(tools, 'git.jsonl');
    // ```
    let git_log: PathBuf = tools.path().join("git.jsonl");
    // What: The disposable fixture root as text.
    // Why: Arguments and normalization use the same root spelling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rootText = fixture.path;
    // ```
    let root_text: String = fixture.path().to_string_lossy().into_owned();
    for (index, step) in steps.iter().enumerate() {
        // What: The actual normalized outcome of this step.
        // Why: Every captured field is compared against it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = runStep(step, ...);
        // ```
        let actual: Value = run_step(
            step,
            fixture.path(),
            tools.path(),
            home.as_path(),
            runtime.as_path(),
            git_log.as_path(),
            git_program.as_deref(),
            root_text.as_str(),
        );
        // What: The captured expected outcome of this step.
        // Why: It is the durable TypeScript oracle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const expected = step.expected;
        // ```
        let expected: &Value = step
            .get("expected")
            .expect("step carries its expected outcome");
        assert_step_outcome(case_name, index + 1, &actual, expected);
    }
}

/// What:
///  Read placement for the two live split folders and assert placements with no refusals.
///  Its sibling a fixture-only reading would not prove the live data passes the sweep.
/// Why:
///  The original TypeScript control names these two folders and expects the sweep to pass them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const folder of folders) { const answer = await readPlacement({...}); expect(answer.placements.length).toBeGreaterThan(0); expect(answer.refused).toEqual([]); }
/// ```
pub fn assert_live_split_folders_place_without_refusal() {
    // What: The repository's root folder.
    // Why: The live data and crate root are resolved from the checkout this test runs in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const repositoryRoot = join(crateRoot, '..', '..', '..');
    // ```
    let repository: PathBuf = repository_root();
    // What: The Git wrapper crate's root folder.
    // Why: The placement reader reads its sources,
    // manifest and layout placement rows from here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const crateRoot = join(repositoryRoot, 'package', 'git-policy', 'cli');
    // ```
    let crate_root: PathBuf = repository.join("package/git-policy/cli");
    // What: The live planning data file path.
    // Why: The placement rows and folder targets come from this file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dataPath = join(repositoryRoot, 'doc', 'planning', 'cli-git-source-layout-groups.json');
    // ```
    let data_path: PathBuf = repository.join("doc/planning/cli-git-source-layout-groups.json");
    // What: The live decided rows folder path.
    // Why: Single-item placement decisions are read from this folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decidedPath = join(crateRoot, 'layout-placement', 'decided');
    // ```
    let decided_path: PathBuf = crate_root.join("layout-placement/decided");
    // What: The crate root spelled as text for the reader input.
    // Why: The input record borrows the path string for one folder read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const crateRootText = crateRoot;
    // ```
    let crate_root_text: String = crate_root.to_string_lossy().into_owned();
    // What: The data path spelled as text for the reader input.
    // Why: The input record borrows the path string for one folder read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dataPathText = dataPath;
    // ```
    let data_path_text: String = data_path.to_string_lossy().into_owned();
    // What: The decided folder spelled as text for the reader input.
    // Why: The input record borrows the path string for one folder read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decidedPathText = decidedPath;
    // ```
    let decided_path_text: String = decided_path.to_string_lossy().into_owned();
    for folder in LIVE_SPLIT_FOLDERS {
        // What: The placement reader input for this live folder.
        // Why: It supplies the live data,
        // decided rows and crate root the sweep uses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const input = { crateRoot, sourceFolder: folder, dataPath, decidedPath };
        // ```
        let input = ReadPlacementInput {
            crate_root: crate_root_text.as_str(),
            source_folder: folder,
            data_path: data_path_text.as_str(),
            decided_path: decided_path_text.as_str(),
            lifts_path: None,
            group_path: None,
        };
        // What: The placement answer for this folder.
        // Why: The sweep passes only when it places files and refuses none.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer = await readPlacement(input);
        // ```
        let answer = read_placement(&input, &ConcreteLayoutReader, &ConcreteMoveTargetChecks)
            .unwrap_or_else(|error| {
                panic!("live folder {folder} refused: {} {}", error.name(), error.message());
            });
        assert!(
            !answer.placements.is_empty(),
            "live folder {folder} placed no file"
        );
        // What: Each refusal sentence prefixed with its folder.
        // Why: The original TypeScript test reports every refused file by folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const refusals = answer.refused.map((refused) => `${folder}: ${refused.message}`);
        // ```
        let refusals: Vec<String> = answer
            .refused
            .iter()
            .map(|refused| return format!("{folder}: {}", refused.message))
            .collect();
        assert_eq!(refusals, Vec::<String>::new(), "live folder {folder} refused files");
    }
}

/// What:
///  Start the compiled Rust stand-in as `git` from a closed inert search path.
///  Its sibling the TypeScript Node-shebang stand-in needed Node on the search path.
/// Why:
///  The Rust fixture proves the old Node-only search-path requirement is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const found = spawnSync('node', ['--print', 'process.execPath'], { env });
/// expect(found.stdout.trim()).toBe(process.execPath);
/// const standIn = spawnSync('git', ['rev-parse', 'HEAD'], { env });
/// expect(standIn.status).toBe(0);
/// expect(standIn.stdout.trim()).toBe(STAND_IN_HASH);
/// ```
pub fn assert_compiled_stand_in_answers_from_search_path() {
    // What: The disposable tools folder holding the compiled stand-in as `git`.
    // Why: The search path resolves `git` to this binary alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tools = mkdtemp(join(scratchParent(), 'assert-ordered-folder-sweeps-stand-in-'));
    // ```
    let tools: TempDir = tempfile::Builder::new()
        .prefix("assert-ordered-folder-sweeps-stand-in-")
        .tempdir_in(scratch_parent())
        .expect("disposable stand-in directory is created");
    // What: The path the compiled stand-in takes as `git`.
    // Why: The shell resolves this program name from the child search path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = join(tools, 'git');
    // ```
    let target: PathBuf = tools.path().join("git");
    fs::copy(
        env!("CARGO_BIN_EXE_apply_source_move_git_stand_in"),
        target.as_path(),
    )
    .expect("compiled stand-in git binary is copied");
    fs::set_permissions(target.as_path(), fs::Permissions::from_mode(0o755))
        .expect("compiled stand-in git mode is set");
    // What: A later search-path folder holding a different `git`.
    // Why: It proves the tools folder wins before any fallback program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shadow = join(tools, 'shadow'); mkdirSync(shadow);
    // ```
    let shadow: PathBuf = tools.path().join("shadow");
    fs::create_dir_all(shadow.as_path()).expect("shadow directory is created");
    // What: The shadow program that would fail if selected.
    // Why: A passing answer proves the compiled stand-in came first on the search path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(shadow, 'git'), '#!/bin/sh\nexit 77\n'); chmodSync(..., 0o755);
    // ```
    let shadow_git: PathBuf = shadow.join("git");
    fs::write(shadow_git.as_path(), "#!/bin/sh\nexit 77\n")
        .expect("shadow git script is written");
    fs::set_permissions(shadow_git.as_path(), fs::Permissions::from_mode(0o755))
        .expect("shadow git script mode is set");
    // What: The closed child search path with only the two test folders.
    // Why: No real Git or Node folder is reachable from this child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const childPath = [tools, shadow].join(':');
    // ```
    let child_path = std::env::join_paths([tools.path(), shadow.as_path()])
        .expect("closed child search path joins");
    // What: The log the compiled stand-in writes its call to.
    // Why: It proves the compiled stand-in itself handled the call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const log = join(tools, 'git.jsonl');
    // ```
    let log_path: PathBuf = tools.path().join("git.jsonl");
    // What: The finished shell output that resolved `git` from the child path.
    // Why: Its status and stdout show the compiled stand-in answered `rev-parse`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = spawnSync('/bin/sh', ['-c', 'git rev-parse HEAD'], { env: { PATH: childPath, FIXTURE_GIT_LOG: log } });
    // ```
    let output: Output = Command::new("/bin/sh")
        .args(["-c", "git rev-parse HEAD"])
        .env_clear()
        .env("PATH", child_path)
        .env("FIXTURE_GIT_LOG", log_path.as_path())
        .output()
        .expect("closed search path shell runs");
    assert!(
        output.status.success(),
        "compiled stand-in git failed: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    assert_eq!(
        String::from_utf8_lossy(output.stdout.as_slice()).trim(),
        STAND_IN_COMMIT_HASH,
        "compiled stand-in git answered the fixed hash"
    );
    // What: The calls the compiled stand-in recorded.
    // Why: It shows the first search-path program handled the query.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(readFileSync(log, 'utf8')).toContain('"rev-parse"');
    // ```
    let calls: Vec<Vec<String>> = read_git_calls(log_path.as_path());
    assert_eq!(
        calls,
        vec![vec!["rev-parse".to_string(), "HEAD".to_string()]],
        "compiled stand-in recorded the rev-parse call"
    );
}
