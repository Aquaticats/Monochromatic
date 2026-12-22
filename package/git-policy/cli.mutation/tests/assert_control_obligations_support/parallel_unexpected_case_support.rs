//! Materialize and run the captured unexpected parallel-launcher refusal through the Rust executable.
//!
//! What:
//!  Builds the closed fake PATH and fixture state of the captured directory-refusal case.
//! Why:
//!  The control exercises the real binary error path and its diagnostic without host state or services.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // createFakePodman(); runCaptured({ program: process.execPath, args: [wrapperPath, ...], environment: fake.environment });
//! ```

/// Import the shared fixture materialization helper.
use crate::support::materialize;
/// Import JSON values for the captured case.
use serde_json::Value;
/// Import filesystem operations for fixture folders and state.
use std::fs;
/// Import Unix symlink creation for the inert role stand-ins.
use std::os::unix::fs::symlink;
/// Import borrowed and owned path types.
use std::path::Path;
/// Import the child process builder.
use std::process::{
    Command,
    Output,
};

/// Load the captured unexpected directory-refusal case.
///
/// What:
///  Finds the named case in the existing run-parallel-git-commands fixture.
/// Why:
///  The new control verifies the same real error line through the executable without duplicating the corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// cases.find((entry) => entry.name === 'unexpected directory refusal keeps the error line')
/// ```
pub fn unexpected_directory_case() -> Value {
    let text: &str = include_str!("../../fixtures/run-parallel-git-commands/cases.json");
    let fixture: Value = serde_json::from_str(text).expect("parallel cases fixture is JSON");
    let cases: &Vec<Value> = fixture["cases"]
        .as_array()
        .expect("parallel cases fixture holds cases");
    for case in cases.iter() {
        if case["name"].as_str() == Some("unexpected directory refusal keeps the error line") {
            return case.clone();
        }
    }
    panic!("the unexpected directory refusal case exists");
}

/// Materialize one captured parallel case below a disposable root.
///
/// What:
///  Creates the standard folders,
///  links the inert role program,
///  writes the stand-in config and image registry and the input file.
/// Why:
///  The executable sees exactly a closed PATH and local fixture state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdir(...folders); symlink(inert, fakeBin); writeFile(config, images, calls, files);
/// ```
pub fn materialize_parallel_case(
    root: &Path,
    input: &Value,
) {
    let folders: [&str; 5] = ["work", "home", "runtime", "fake-bin", "fake-state"];
    for folder in folders {
        fs::create_dir_all(root.join(folder)).expect("parallel fixture folder is created");
    }
    let stand_in: &str = env!("CARGO_BIN_EXE_run_parallel_git_commands_inert_program");
    let roles: [&str; 3] = ["podman", "systemd-run", "systemctl"];
    for role in roles {
        symlink(stand_in, root.join("fake-bin").join(role))
            .expect("inert role link is created");
    }
    let config_text: String =
        serde_json::to_string(&input["standIns"]).expect("stand-in config serializes");
    fs::write(
        root.join("fake-state").join("config.json"),
        config_text.as_bytes(),
    )
    .expect("stand-in config is written");
    let images_text: String =
        serde_json::to_string(&input["images"]).expect("image registry serializes");
    fs::write(
        root.join("fake-state").join("images.json"),
        images_text.as_bytes(),
    )
    .expect("image registry is written");
    fs::write(root.join("fake-state").join("calls.jsonl"), b"")
        .expect("empty call log is written");
    let files = input["files"]
        .as_object()
        .expect("parallel fixture files are an object");
    materialize(root, &[], files);
}

/// Replace `<root>` and `<repo>` placeholders in one argument.
///
/// What:
///  Performs the two documented capture replacements.
/// Why:
///  Captured arguments name the disposable root where the real case runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll('<root>', root).replaceAll('<repo>', repo)
/// ```
fn expand_placeholders(
    text: &str,
    root_text: &str,
    repo_text: &str,
) -> String {
    return text
        .replace("<root>", root_text)
        .replace("<repo>", repo_text);
}

/// Run the compiled launcher for one materialized captured case.
///
/// What:
///  Starts `launch_git_workers` with only the fake PATH and fixture environment.
/// Why:
///  The control checks the actual executable diagnostic rather than an injected stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn(binary, expandedArgs, { cwd: join(root, 'work'), env: { PATH: fakeBin, HOME, XDG_RUNTIME_DIR, FAKE_DIR } })
/// ```
pub fn run_parallel_case(
    root: &Path,
    input: &Value,
) -> Output {
    let root_text: String = fs::canonicalize(root)
        .expect("parallel case root is canonical")
        .to_string_lossy()
        .into_owned();
    let repo: std::path::PathBuf = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..");
    let repo_text: String = fs::canonicalize(repo.as_path())
        .expect("repository root is canonical")
        .to_string_lossy()
        .into_owned();
    let mut arguments: Vec<String> = Vec::new();
    for argument in input["args"]
        .as_array()
        .expect("captured args are an array")
    {
        let text: &str = argument.as_str().expect("captured arg is text");
        arguments.push(expand_placeholders(text, root_text.as_str(), repo_text.as_str()));
    }
    return Command::new(env!("CARGO_BIN_EXE_launch_git_workers"))
        .current_dir(root.join("work"))
        .env_clear()
        .env("PATH", root.join("fake-bin"))
        .env("HOME", root.join("home"))
        .env("XDG_RUNTIME_DIR", root.join("runtime"))
        .env("FAKE_DIR", root.join("fake-state"))
        .args(arguments.as_slice())
        .output()
        .expect("the launch_git_workers executable starts");
}
