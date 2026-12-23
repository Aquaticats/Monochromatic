//! What:
//!  Scenario,
//!  state,
//!  call-log and outcome records shared by the gate assembly stand-in binary.
//! Why:
//!  The stand-in replays one recorded scenario and logs every invocation in a fixed JSON shape.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const scenario = JSON.parse(readFileSync(process.env.GATE_CAPTURE_SCENARIO, 'utf8'));
//! ```

/// Import the filesystem module:
/// the scenario state file is read and written through it.
use std::fs;
/// Import the `Write` trait:
/// the call log lines are appended to the log file through its `write_all` method.
use std::io::Write;
/// Import the borrowed path type:
/// the state file and the log path are read as borrowed paths.
use std::path::Path;

/// Import serde's two traits:
/// `Deserialize` rebuilds the scenario records from JSON,
/// and `Serialize` writes each recorded call back out.
use serde::{
    Deserialize,
    Serialize,
};

/// One recorded external call.
#[derive(Debug, Serialize)]
pub(crate) struct RecordedCall {
    /// The program name this helper was invoked as.
    pub(crate) program: String,
    /// The complete argument array.
    pub(crate) args: Vec<String>,
    /// The child's `TMPDIR` when one was set.
    pub(crate) tmpdir: Option<String>,
    /// The generated Containerfile text read for a test image build.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) containerfile: Option<String>,
}

/// One container ID pair of the scenario.
#[derive(Debug, Deserialize)]
pub(crate) struct ContainerIds {
    /// The suite container ID written to its ID file.
    pub(crate) suite: String,
    /// The Clippy container ID written to its ID file.
    pub(crate) clippy: String,
}

/// One package entry of a Cargo metadata answer.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub(crate) struct PackageEntry {
    /// The package name.
    pub(crate) name: String,
    /// The package version.
    pub(crate) version: String,
}

/// One target of a dependency stand-in metadata answer.
#[derive(Debug, Serialize)]
pub(crate) struct MetadataTarget {
    /// The target kinds.
    pub(crate) kind: Vec<String>,
    /// The target source path under the crate.
    pub(crate) src_path: String,
}

/// One package of a dependency stand-in metadata answer.
#[derive(Debug, Serialize)]
pub(crate) struct MetadataPackage {
    /// The package name.
    pub(crate) name: String,
    /// The package version.
    pub(crate) version: String,
    /// The package targets.
    pub(crate) targets: Vec<MetadataTarget>,
}

/// One dependency stand-in metadata document.
#[derive(Debug, Serialize)]
pub(crate) struct MetadataDocument {
    /// The packages the document lists.
    pub(crate) packages: Vec<MetadataPackage>,
}

/// One sidecar metadata document.
#[derive(Debug, Serialize)]
pub(crate) struct SidecarDocument {
    /// The packages the document lists.
    pub(crate) packages: Vec<PackageEntry>,
}

/// The scenario one stand-in replays.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Scenario {
    /// The CachyOS image reference the resolver reports.
    pub(crate) cachyos_image: String,
    /// The pulled CachyOS image ID.
    pub(crate) cachyos_image_id: String,
    /// The derived base image ID.
    pub(crate) base_image_id: String,
    /// The built test image ID.
    pub(crate) test_image_id: String,
    /// The two container IDs.
    pub(crate) container_ids: ContainerIds,
    /// The podman security report kind.
    pub(crate) seccomp_kind: String,
    /// The host seccomp profile path reported by podman.
    pub(crate) host_profile_path: Option<String>,
    /// The subject package labels of the sidecar dependency tree.
    #[serde(default)]
    pub(crate) subject_tree_lines: Vec<String>,
    /// The sidecar metadata packages.
    #[serde(default)]
    pub(crate) sidecar_packages: Vec<PackageEntry>,
    /// The image names listed before the test build.
    #[serde(default)]
    pub(crate) images_before: Vec<String>,
    /// The image names listed after the test build.
    #[serde(default)]
    pub(crate) images_after: Vec<String>,
    /// The replaced image removal exit status.
    pub(crate) image_rm_exit: Option<i32>,
    /// The replaced image removal stderr.
    pub(crate) image_rm_stderr: Option<String>,
    /// Whether the base tag already names an image.
    pub(crate) base_present: Option<bool>,
    /// Whether the test image tag already names an image.
    pub(crate) test_image_present: Option<bool>,
    /// The pull exit status.
    pub(crate) pull_exit: Option<i32>,
    /// The pull stderr.
    pub(crate) pull_stderr: Option<String>,
    /// The base build exit status.
    pub(crate) base_build_exit: Option<i32>,
    /// The base build stderr.
    pub(crate) base_build_stderr: Option<String>,
    /// The test build exit status.
    pub(crate) test_build_exit: Option<i32>,
    /// The test build stderr.
    pub(crate) test_build_stderr: Option<String>,
    /// The suite container exit status.
    pub(crate) suite_exit: Option<i32>,
    /// The Clippy container exit status.
    pub(crate) clippy_exit: Option<i32>,
    /// The Clippy container stdout.
    pub(crate) clippy_stdout: Option<String>,
    /// The Clippy container stderr.
    pub(crate) clippy_stderr: Option<String>,
}

/// The persisted state across the commands of one case.
#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StandinState {
    /// How many image listings ran.
    pub(crate) images_calls: Option<u64>,
    /// Whether the derived base build succeeded.
    pub(crate) built_base: Option<bool>,
    /// Whether the test image build succeeded.
    pub(crate) built_test: Option<bool>,
}

/// The outcome one stand-in program returns.
pub(crate) struct Outcome {
    /// The exit status.
    pub(crate) status: i32,
    /// The standard output text.
    pub(crate) stdout: String,
    /// The standard error text.
    pub(crate) stderr: String,
}

/// Answer a zero exit with no streams.
pub(crate) fn ok() -> Outcome {
    return Outcome {
        status: 0,
        stdout: String::new(),
        stderr: String::new(),
    };
}

/// Answer a zero exit with one standard output text.
pub(crate) fn ok_out(stdout: String) -> Outcome {
    return Outcome {
        status: 0,
        stdout,
        stderr: String::new(),
    };
}

/// Answer one exit status with both streams.
pub(crate) fn ended(
    status: i32,
    stdout: impl Into<String>,
    stderr: impl Into<String>,
) -> Outcome {
    return Outcome {
        status,
        stdout: stdout.into(),
        stderr: stderr.into(),
    };
}

/// Answer the value after one option in an argument array.
pub(crate) fn after<'a>(
    args: &'a [String],
    option: &str,
) -> Option<&'a str> {
    for (index, argument) in args.iter().enumerate() {
        if argument.as_str() == option {
            return args.get(index + 1).map(|value| return value.as_str());
        }
    }
    return None;
}

/// Answer the environment variable named by a control,
/// or refuse.
pub(crate) fn required_env(name: &str) -> Result<String, String> {
    return std::env::var(name).map_err(|_error| return format!("missing {name}"));
}

/// Read the persisted state from its file.
pub(crate) fn read_state(path: &Path) -> Result<StandinState, String> {
    let text: String = fs::read_to_string(path).map_err(|error| return error.to_string())?;
    return serde_json::from_str(text.as_str()).map_err(|error| return error.to_string());
}

/// Write the persisted state to its file.
pub(crate) fn write_state(
    path: &Path,
    state: &StandinState,
) -> Result<(), String> {
    let text: String =
        serde_json::to_string(state).map_err(|error| return error.to_string())?;
    fs::write(path, format!("{text}\n").as_bytes()).map_err(|error| return error.to_string())?;
    return Ok(());
}

/// Append one recorded call as a complete JSON line.
pub(crate) fn append_call(
    log_path: &Path,
    call: &RecordedCall,
) -> Result<(), String> {
    let line: String = serde_json::to_string(call).map_err(|error| return error.to_string())?;
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path)
        .map_err(|error| return error.to_string())?;
    let complete: String = format!("{line}\n");
    file.write_all(complete.as_bytes())
        .map_err(|error| return error.to_string())?;
    return Ok(());
}

/// Answer the program name from the invocation path.
pub(crate) fn program_name(path: &str) -> String {
    return Path::new(path)
        .file_name()
        .map(|name| return name.to_string_lossy().into_owned())
        .unwrap_or_default();
}

/// Answer one joined output line list with its trailing newline.
pub(crate) fn lines_text(lines: &[String]) -> String {
    if lines.is_empty() {
        return String::new();
    }
    return format!("{}\n", lines.join("\n"));
}
