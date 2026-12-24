//! What:
//!  Materializes one committed source-move-composition base fixture and its sterile Git repository.
//! Why:
//!  The corpus stores inert `.fixture` bytes and symlink metadata,
//!  so tests copy
//!  and rename them only inside a disposable folder under the package target.

/// Import the move option record.
use git_policy_cli_container_tests::source_move_model_records::MoveOptions;
/// Import JSON reading and value building.
use serde_json::Value;
/// Import collections for the sterile environment map.
use std::collections::BTreeMap;
/// Import filesystem operations and Unix permissions.
use std::fs;
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import process spawning for disposable repository setup.
use std::process::Command;
/// Import temporary directories.
use tempfile::TempDir;

/// The root of the committed source-move-composition fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(import.meta.dirname, 'fixtures/source-move-composition')
/// ```
pub fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/source-move-composition");
}

/// The package target directory disposable fixtures stand under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(crateRoot, 'target')
/// ```
pub fn scratch_parent() -> PathBuf {
    // The package target folder.
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("package target directory is created");
    return parent;
}

/// Read one committed case JSON file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile(join(fixtureRoot, 'cases', name, 'case.json'), 'utf8'));
/// ```
pub fn load_case(case_name: &str) -> Value {
    // The case file's path.
    let path: PathBuf = fixture_root()
        .join("cases")
        .join(case_name)
        .join("case.json");
    // The case file's text.
    let text: String = fs::read_to_string(path).expect("case file is readable");
    return serde_json::from_str(text.as_str()).expect("case file is valid JSON");
}

/// Copy one fixture file under its materialized name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFile(dest, readFile(source));
/// ```
fn copy_fixture_file(
    source: &Path,
    dest: &Path,
) {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).expect("fixture parent directory is created");
    }
    // The fixture bytes copied unchanged.
    let bytes: Vec<u8> = fs::read(source).expect("fixture file is readable");
    fs::write(dest, bytes).expect("materialized fixture file is written");
}

/// Strip the inert `.fixture` suffix from one materialized file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// name.endsWith('.fixture') ? name.slice(0, -'.fixture'.length) : name;
/// ```
fn materialized_name(name: &str) -> String {
    return match name.strip_suffix(".fixture") {
        Some(stem) => stem.to_string(),
        None => name.to_string(),
    };
}

/// Copy one base fixture tree into a disposable root,
/// stripping inert suffixes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// copyTree(join(fixtureRoot, 'bases', baseName), root);
/// ```
fn copy_base_tree(
    source: &Path,
    root: &Path,
) {
    // The directory entries of this base folder.
    let entries = fs::read_dir(source).expect("fixture directory is readable");
    for entry_result in entries {
        // One directory entry.
        let entry = entry_result.expect("fixture entry is readable");
        // The entry's own source path.
        let path: PathBuf = entry.path();
        // The entry's own file name.
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name == "meta.json.fixture" {
            continue;
        }
        // The materialized entry name.
        let target_name: String = materialized_name(name.as_str());
        // The destination path in the disposable tree.
        let dest: PathBuf = root.join(target_name);
        if entry
            .file_type()
            .expect("fixture entry type is readable")
            .is_dir()
        {
            fs::create_dir_all(dest.as_path()).expect("fixture directory is created");
            copy_base_tree(path.as_path(), dest.as_path());
        } else {
            copy_fixture_file(path.as_path(), dest.as_path());
        }
    }
}

/// Create the symlinks named by one base fixture's metadata file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const link of meta.links) symlink(link.target, join(root, link.path), 'dir');
/// ```
fn create_base_links(
    base: &Path,
    root: &Path,
) {
    // The metadata file's text.
    let text: String = fs::read_to_string(base.join("meta.json.fixture"))
        .expect("fixture link metadata is readable");
    // The metadata JSON value.
    let meta: Value = serde_json::from_str(text.as_str()).expect("fixture metadata is valid JSON");
    if let Some(links) = meta.get("links").and_then(Value::as_array) {
        for link in links {
            // The link's path under the fixture root.
            let path: &str = link
                .get("path")
                .and_then(Value::as_str)
                .expect("link path is text");
            // The link's target spelling.
            let target: &str = link
                .get("target")
                .and_then(Value::as_str)
                .expect("link target is text");
            // The link's full path in the disposable root.
            let full: PathBuf = root.join(path);
            if let Some(parent) = full.parent() {
                fs::create_dir_all(parent).expect("link parent directory is created");
            }
            symlink(target, full.as_path()).expect("fixture symlink is created");
        }
    }
}

/// Materialize one committed base fixture in a disposable folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const temp = mkdtemp(join(target, 'base-'));
/// copyBaseTree(join(fixtureRoot, 'bases', baseName), temp);
/// createBaseLinks(...);
/// ```
pub fn materialize_base(
    base_name: &str,
    root: &Path,
) {
    // The committed base folder.
    let base: PathBuf = fixture_root().join("bases").join(base_name);
    copy_base_tree(base.as_path(), root);
    create_base_links(base.as_path(), root);
}

/// Write the case's pre-commit overlay files into one disposable root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const [path, text] of Object.entries(case.overlay ?? {})) writeFile(join(root, path), text);
/// ```
fn apply_overlay(
    case: &Value,
    root: &Path,
) {
    if let Some(overlay) = case.get("overlay").and_then(Value::as_object) {
        for (path, content) in overlay {
            // The overlay file's text.
            let text: String = content
                .as_str()
                .expect("overlay content is text")
                .to_string();
            // The overlay file's destination path.
            let full: PathBuf = root.join(path);
            if let Some(parent) = full.parent() {
                fs::create_dir_all(parent).expect("overlay parent directory is created");
            }
            fs::write(full.as_path(), text).expect("overlay file is written");
        }
    }
}

/// Build the sterile environment a captured Git repository runs under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { PATH: '/usr/bin:/bin', HOME, XDG_RUNTIME_DIR, GIT_CONFIG_NOSYSTEM: '1', GIT_CONFIG_GLOBAL: FIXTURE_GLOBAL_CONFIG, ... }
/// ```
pub fn sterile_environment(root: &Path) -> BTreeMap<String, String> {
    // The sterile home folder.
    let home: PathBuf = root.join(".sterile-home");
    // The sterile runtime folder.
    let runtime: PathBuf = root.join(".sterile-runtime");
    fs::create_dir_all(home.as_path()).expect("sterile home is created");
    fs::create_dir_all(runtime.as_path()).expect("sterile runtime is created");
    fs::set_permissions(runtime.as_path(), fs::Permissions::from_mode(0o700))
        .expect("sterile runtime mode is set");
    // The environment map in deterministic key order.
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert("PATH".to_string(), "/usr/bin:/bin".to_string());
    environment.insert("HOME".to_string(), home.to_string_lossy().into_owned());
    environment.insert(
        "XDG_RUNTIME_DIR".to_string(),
        runtime.to_string_lossy().into_owned(),
    );
    environment.insert("GIT_CONFIG_NOSYSTEM".to_string(), "1".to_string());
    environment.insert(
        "GIT_CONFIG_GLOBAL".to_string(),
        git_policy_cli_container_tests::fixture_global_git_configuration::FIXTURE_GLOBAL_CONFIG
            .to_owned(),
    );
    environment.insert("GIT_TERMINAL_PROMPT".to_string(), "0".to_string());
    environment.insert("GIT_PAGER".to_string(), "cat".to_string());
    return environment;
}

/// Run one disposable Git setup command with a clear environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawnSync('git', ['-c', 'init.defaultBranch=main', ...args], { cwd: root, env: environment });
/// ```
fn run_git_setup(
    root: &Path,
    environment: &BTreeMap<String, String>,
    args: &[&str],
) {
    // The child command builder.
    let mut command: Command = Command::new("git");
    command.current_dir(root);
    command.arg("-c");
    command.arg("init.defaultBranch=main");
    command.args(args);
    command.env_clear();
    command.envs(environment);
    // The finished child output.
    let output = command.output().expect("fixture git command starts");
    assert!(
        output.status.success(),
        "fixture git {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(output.stderr.as_slice())
    );
}

/// Initialize one disposable repository and make its initial commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// git init; git config ...; git add --all; git commit --message 'initial fixture';
/// ```
pub fn init_fixture_repo(
    case: &Value,
    root: &Path,
) -> BTreeMap<String, String> {
    apply_overlay(case, root);
    // The sterile environment for this repository.
    let environment: BTreeMap<String, String> = sterile_environment(root);
    run_git_setup(root, &environment, &["init", "--quiet"]);
    run_git_setup(root, &environment, &["config", "user.name", "Fixture"]);
    run_git_setup(
        root,
        &environment,
        &["config", "user.email", "fixture@example.invalid"],
    );
    run_git_setup(root, &environment, &["config", "commit.gpgsign", "false"]);
    run_git_setup(root, &environment, &["config", "core.autocrlf", "false"]);
    run_git_setup(root, &environment, &["add", "--all"]);
    run_git_setup(
        root,
        &environment,
        &["commit", "--quiet", "--message", "initial fixture"],
    );
    if let Some(touch) = case.get("touch").and_then(Value::as_str) {
        // The touched file's full path.
        let full: PathBuf = root.join(touch);
        // The file's text before the uncommitted edit.
        let mut text: String =
            fs::read_to_string(full.as_path()).expect("touched file is readable");
        text.push_str("// uncommitted change\n");
        fs::write(full.as_path(), text).expect("touched file is written");
    }
    return environment;
}

/// Materialize,
/// initialize and touch one captured case fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFixture(root); initRepo(root); applyOverlay(root); applyTouch(root);
/// ```
pub fn materialize_case(case: &Value) -> (TempDir, String, BTreeMap<String, String>) {
    // The disposable case folder.
    let temp: TempDir = tempfile::Builder::new()
        .prefix("source-move-composition-")
        .tempdir_in(scratch_parent())
        .expect("disposable case directory is created");
    // What: The crate root inside the disposable folder.
    // Why: Its parent holds an empty rustfmt configuration so repository formatting
    // settings do not reach the fixture and stay outside the tree snapshot.
    let crate_root: PathBuf = temp.path().join("crate");
    fs::create_dir_all(crate_root.as_path()).expect("disposable crate root is created");
    // What: The empty formatter configuration beside the crate root.
    // Why: The original fixtures were formatted with the default rustfmt configuration.
    fs::write(temp.path().join("rustfmt.toml"), "").expect("isolated formatting is written");
    // The base fixture's name.
    let base_name: &str = case
        .get("fixture")
        .and_then(Value::as_str)
        .expect("case names its base fixture");
    materialize_base(base_name, crate_root.as_path());
    // The sterile environment of this repository.
    let environment: BTreeMap<String, String> = init_fixture_repo(case, crate_root.as_path());
    // The disposable root as text.
    let root: String = crate_root.to_string_lossy().into_owned();
    return (temp, root, environment);
}

/// Build the move options a captured case and a disposable root spell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { crateRoot: root, repositoryRoot: root, sourceFolder, ..., gitEnvironment }
/// ```
pub fn build_move_options(
    case: &Value,
    root: &str,
    environment: &BTreeMap<String, String>,
) -> MoveOptions {
    // What: The options object of the case.
    // Why: Single-step cases keep their options at the top level.
    let spec = case.get("options").expect("case carries options");
    return build_move_options_from_spec(spec, root, environment);
}

/// What:
///  Build the move options from one options object and a disposable root.
/// Why:
///  Multi-step cases carry a different options object on each step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildMoveOptions(spec, root, environment) { ... }
/// ```
pub fn build_move_options_from_spec(
    spec: &Value,
    root: &str,
    environment: &BTreeMap<String, String>,
) -> MoveOptions {
    // The source folder's path under `src/`.
    let source_folder: String = spec
        .get("sourceFolder")
        .and_then(Value::as_str)
        .expect("options name the source folder")
        .to_string();
    return MoveOptions {
        crate_root: root.to_string(),
        repository_root: root.to_string(),
        source_folder,
        files: spec.get("files").and_then(Value::as_array).map(|items| {
            return items
                .iter()
                .map(|item| {
                    return item.as_str().expect("file name is text").to_string();
                })
                .collect();
        }),
        data_path: format!("{root}/data.json"),
        decided_path: format!("{root}/decided"),
        target_tree_files_path: format!("{root}/target-tree.md"),
        dry_run: spec.get("dryRun").and_then(Value::as_bool).unwrap_or(false),
        check_command: spec
            .get("checkCommand")
            .and_then(Value::as_str)
            .map(str::to_string),
        message: spec
            .get("message")
            .and_then(Value::as_str)
            .map(str::to_string),
        lifts_path: Some(format!("{root}/lifts.json")),
        group_path: Some(format!("{root}/the-group-of-each-target-folder.json")),
        beside_the_crate: None,
        git_environment: Some(environment.clone()),
    };
}
