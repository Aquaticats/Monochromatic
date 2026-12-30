//! What:
//!  Disposable project materialization,
//!  inert stand-in setup and campaign execution for the fuzz command fixture tests.
//! Why:
//!  The replays need one repository-shaped fixture tree,
//!  only stand-ins on PATH and one captured output buffer per case.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // mkdtemp; write fixture tree; spawn node bin/container.ts with PATH=<stand-ins>
//! ```

pub mod normalize;
pub mod outcome;

use git_policy_cli_container_tests::fuzz_command_base_image::FixedBaseImageLoader;
use git_policy_cli_container_tests::fuzz_command_campaign::run_fuzz_command;
use git_policy_cli_container_tests::fuzz_command_environment::FuzzEnvironment;
use git_policy_cli_container_tests::fuzz_command_error::FuzzCommandError;
use git_policy_cli_container_tests::fuzz_command_nextest::NextestSnapshot;
use git_policy_cli_container_tests::fuzz_command_output::BufferedOutput;
use git_policy_cli_container_tests::fuzz_command_process::{
    CaptureMode,
    NO_DEADLINE,
    run_command,
};
use git_policy_cli_container_tests::fuzz_command_runtime::FuzzCommandRuntime;
use git_policy_cli_container_tests::fuzz_verification_inputs::VERIFICATION_CRATE_ENTRIES;
use git_policy_cli_container_tests::source_snapshot_nextest::nextest_release_for_working_directory;
use serde_json::Value;
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::fs::symlink;
use std::path::{
    Path,
    PathBuf,
};
use tempfile::{
    Builder,
    TempDir,
};

const CRATE_ENTRIES: [(&str, &[&str]); 12] = [
    (
        "git-policy/cli",
        &[
            ".config",
            "Cargo.toml",
            "Cargo.lock",
            "README.md",
            "SPEC.md",
            "clippy.toml",
            "e2e",
            "layout-allow-list",
            "layout-placement",
            "src",
        ],
    ),
    (
        "disposable-test-folders/core-rust",
        &["Cargo.toml", "Cargo.lock", "README.md", "src"],
    ),
    (
        "jsonc-edit/core-rust",
        &["Cargo.toml", "Cargo.lock", "src", "fixtures"],
    ),
    (
        "catalog-specifier/core-rust",
        &["Cargo.toml", "Cargo.lock", "src", "fixtures"],
    ),
    (
        "dependent-version-bump-check/core-rust",
        &["Cargo.toml", "Cargo.lock", "src"],
    ),
    (
        "parallel-work-within-a-budget/core-rust",
        &["Cargo.toml", "Cargo.lock", "src"],
    ),
    (
        "starting-and-watching-programs/core-rust",
        &["Cargo.toml", "Cargo.lock", "src"],
    ),
    (
        "fix-packages-after-copying-a-folder/core-rust",
        &["Cargo.toml", "Cargo.lock", "src"],
    ),
    (
        "forbidden-strings/cli",
        &["Cargo.toml", "Cargo.lock", "build.rs", "src", "data"],
    ),
    (
        "forbidden-strings/core",
        &["Cargo.toml", "Cargo.lock", "src"],
    ),
    (
        "linter/monochromatic-lint",
        &["Cargo.toml", "Cargo.lock", "src"],
    ),
    (
        "zfs/request-to-openzfs-kernel-device",
        &["Cargo.toml", "Cargo.lock", "src"],
    ),
];
const DIRECTORY_ENTRIES: [&str; 7] = [
    ".config",
    "e2e",
    "layout-allow-list",
    "layout-placement",
    "src",
    "fixtures",
    "data",
];

pub struct DisposableProject {
    pub temporary: TempDir,
    pub root: PathBuf,
    pub source: PathBuf,
    pub bin: PathBuf,
    pub state: PathBuf,
    pub home: PathBuf,
    pub runtime_directory: PathBuf,
    pub temporary_directory: PathBuf,
}

pub fn load_fixture() -> Value {
    let text: &str = include_str!("../../fixtures/fuzz-command/fuzz-command.json");
    return serde_json::from_str(text).expect("the fuzz command fixture is JSON");
}

/// Build a lock with the recorded cargo-nextest row so the captured archive names stay old.
pub fn recorded_nextest_lock_text() -> String {
    let text: &str = include_str!("../../fixtures/snapshot-files/nextest.json");
    let fixture: Value = serde_json::from_str(text).expect("the recorded nextest fixture is JSON");
    let version: &str = fixture["nextestVersion"]
        .as_str()
        .expect("recorded nextest version is text");
    let message: &str = fixture["cases"]
        .as_array()
        .expect("recorded nextest cases are a list")
        .iter()
        .find(|case| return case["name"].as_str() == Some("checksum-mismatch-refusal"))
        .expect("checksum mismatch case exists")["outcome"]["error"]["message"]
        .as_str()
        .expect("checksum mismatch message is text");
    let checksum: &str = message
        .split("not the pinned ")
        .nth(1)
        .expect("checksum mismatch message names the pinned digest")
        .split(';')
        .next()
        .expect("checksum ends before the semicolon");
    let url: String = format!(
        "https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-{version}/cargo-nextest-{version}-x86_64-unknown-linux-musl.tar.gz"
    );
    return format!(
        "{{\"tools\":{{\"cargo:cargo-nextest\":{{\"version\":\"{version}\",\"artifacts\":{{\"linux-x64-musl\":{{\"url\":\"{url}\",\"sha256\":\"{checksum}\"}}}}}}}}}}"
    );
}

fn write_fixture_file(
    path: &Path,
    text: &str,
) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("fixture parent is created");
    }
    fs::write(path, text).expect("fixture file is written");
}

fn materialize_package_tree(root: &Path) {
    // The verification crates come from the table the campaign itself copies by, so a new entry stands here too.
    let verification = VERIFICATION_CRATE_ENTRIES
        .iter()
        .map(|entry| return (entry.crate_folder, entry.names));
    for (crate_folder, names) in CRATE_ENTRIES.into_iter().chain(verification) {
        for name in names {
            let entry: PathBuf = root.join("package").join(crate_folder).join(name);
            if DIRECTORY_ENTRIES.contains(name) {
                fs::create_dir_all(&entry).expect("fixture directory is created");
                write_fixture_file(
                    entry.join("fixture-entry.txt").as_path(),
                    format!("entry:{crate_folder}/{name}\n").as_str(),
                );
            } else {
                write_fixture_file(
                    entry.as_path(),
                    format!("wrapper:{crate_folder}/{name}\n").as_str(),
                );
            }
        }
    }
    let fuzz_root: PathBuf = root.join("package/git-policy/cli.fuzz");
    write_fixture_file(fuzz_root.join("Cargo.toml").as_path(), "manifest\n");
    write_fixture_file(fuzz_root.join("Cargo.lock").as_path(), "lock\n");
    write_fixture_file(
        fuzz_root.join("src/lib.rs").as_path(),
        "pub fn fixture() {}\n",
    );
    write_fixture_file(
        fuzz_root.join("fuzz_targets/global_arguments.rs").as_path(),
        "fn main() {}\n",
    );
    write_fixture_file(
        fuzz_root.join("fuzz_targets/config_loading.rs").as_path(),
        "fn main() {}\n",
    );
    write_fixture_file(
        fuzz_root.join("seed/global_arguments/seed.txt").as_path(),
        "seed\n",
    );
    write_fixture_file(
        fuzz_root.join("seed/config_loading/seed.txt").as_path(),
        "seed\n",
    );
    write_fixture_file(
        fuzz_root.join("dictionary/arguments.dict").as_path(),
        "\"fixture\"\n",
    );
    write_fixture_file(
        fuzz_root.join("dictionary/config_schema.dict").as_path(),
        "\"fixture\"\n",
    );
}

fn install_stand_ins(bin: &Path) {
    fs::create_dir_all(bin).expect("stand-in bin folder is created");
    let stand_in: &str = env!("CARGO_BIN_EXE_fuzz_command_stand_in");
    for name in ["rustc", "cargo", "tar", "podman", "cargo-fuzz"] {
        symlink(stand_in, bin.join(name)).expect("stand-in link is created");
    }
}

pub fn make_project(prefix: &str) -> DisposableProject {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/fuzz-command-tests");
    fs::create_dir_all(&base).expect("fixture base exists");
    let temporary: TempDir = Builder::new()
        .prefix(prefix)
        .tempdir_in(base)
        .expect("disposable case folder is created");
    let root: PathBuf = temporary.path().join("project");
    let bin: PathBuf = temporary.path().join("bin");
    let state: PathBuf = temporary.path().join("state");
    let home: PathBuf = temporary.path().join("home");
    let runtime_directory: PathBuf = temporary.path().join("runtime");
    let temporary_directory: PathBuf = temporary.path().join("tmp");
    for directory in [
        root.as_path(),
        state.as_path(),
        home.as_path(),
        runtime_directory.as_path(),
        temporary_directory.as_path(),
    ] {
        fs::create_dir_all(directory).expect("case directory is created");
    }
    fs::set_permissions(
        runtime_directory.as_path(),
        fs::Permissions::from_mode(0o700),
    )
    .expect("runtime folder is private");
    materialize_package_tree(root.as_path());
    write_fixture_file(
        root.join("chromapm.lock.json").as_path(),
        recorded_nextest_lock_text().as_str(),
    );
    install_stand_ins(bin.as_path());
    let source: PathBuf = root.join("package/git-policy/cli.fuzz");
    return DisposableProject {
        temporary,
        root,
        source,
        bin,
        state,
        home,
        runtime_directory,
        temporary_directory,
    };
}

pub fn environment_for(
    project: &DisposableProject,
    case_environment: &Value,
) -> FuzzEnvironment {
    let mut environment: FuzzEnvironment = BTreeMap::new();
    environment.insert(
        String::from("PATH"),
        project.bin.to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("HOME"),
        project.home.to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("XDG_RUNTIME_DIR"),
        project.runtime_directory.to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("TMPDIR"),
        project.temporary_directory.to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("FUZZ_STANDIN_STATE"),
        project.state.to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("CONTAINER_LIMIT_DISK_WEIGHT"),
        String::from("off"),
    );
    if let Some(object) = case_environment.as_object() {
        for (name, value) in object {
            environment.insert(name.clone(), value.as_str().unwrap_or_default().to_string());
        }
    }
    return environment;
}

pub struct StandInNextestSnapshot;

impl NextestSnapshot for StandInNextestSnapshot {
    fn copy_nextest(
        &self,
        runtime: &mut FuzzCommandRuntime<'_>,
        context: &Path,
    ) -> Result<(), FuzzCommandError> {
        let release = nextest_release_for_working_directory(runtime.working_directory)
            .expect("the project lock names the nextest release");
        let cache: PathBuf = runtime
            .working_directory
            .join("target/verification/nextest-cache");
        fs::create_dir_all(&cache).expect("nextest cache folder is created");
        let archive: PathBuf =
            cache.join(format!("cargo-nextest-{}-musl.tar.gz", release.version));
        fs::write(&archive, b"fixture-archive\n").expect("fixture archive is written");
        let arguments: Vec<String> = vec![
            String::from("--extract"),
            String::from("--gzip"),
            format!("--file={}", archive.to_string_lossy()),
            format!("--directory={}", context.to_string_lossy()),
            String::from("cargo-nextest"),
        ];
        let _extracted = run_command(
            runtime,
            "tar",
            arguments.as_slice(),
            CaptureMode::Capture,
            false,
            NO_DEADLINE,
        )?;
        return Ok(());
    }
}

pub fn fixed_loader() -> FixedBaseImageLoader {
    return FixedBaseImageLoader {
        report: Ok(String::from(
            "  x86-64-v4 (supported, searched)\n  x86-64-v3 (supported, searched)\n  x86-64-v2 (supported, searched)\n",
        )),
    };
}

pub fn run_campaign(
    project: &DisposableProject,
    arguments: &[String],
    case_environment: &Value,
) -> (i64, String, String) {
    let environment: FuzzEnvironment = environment_for(project, case_environment);
    let loader = fixed_loader();
    let snapshot = StandInNextestSnapshot;
    let mut output = BufferedOutput::default();
    let result = run_fuzz_command(
        arguments,
        project.source.as_path(),
        &environment,
        &loader,
        &snapshot,
        &mut output,
    );
    let status: i64 = match result {
        Ok(()) => 0,
        Err(error) => {
            output.stderr.push_str(error.report().as_str());
            output.stderr.push('\n');
            1
        }
    };
    return (status, output.stdout, output.stderr);
}

pub fn strings(value: &Value) -> Vec<String> {
    let mut output: Vec<String> = Vec::new();
    for item in value.as_array().expect("argument array") {
        output.push(item.as_str().expect("argument string").to_string());
    }
    return output;
}
