//! What:
//!  The podman and Cargo replays of the gate assembly native stand-in.
//! Why:
//!  Each program answers the recorded scenario and logs its arguments,
//!  so the live wrapper drives real code without a container or build.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // podman(argv, scenario) and cargo(argv, scenario) deterministic stand-ins
//! ```

/// Import the filesystem module:
/// the test image build reads the generated `Containerfile` text out of the build context.
use std::fs;
/// Import the path types:
/// `Path` lends the state and context paths,
/// while `PathBuf` owns the Containerfile path joined onto the context.
use std::path::{
    Path,
    PathBuf,
};

/// Import the shared scenario and state records plus the reader,
/// writer and outcome helpers every replayed podman or Cargo call answers with.
use crate::scenario::{
    MetadataDocument,
    MetadataPackage,
    MetadataTarget,
    Outcome,
    Scenario,
    SidecarDocument,
    StandinState,
    after,
    ended,
    lines_text,
    ok,
    ok_out,
    read_state,
    write_state,
};

/// A stand-in record closure captures the call log path.
pub(crate) type Recorder<'log> = &'log mut dyn FnMut(Option<String>) -> Result<(), String>;

/// Handle one podman invocation.
pub(crate) fn podman(
    args: &[String],
    scenario: &Scenario,
    state_path: &Path,
    record: Recorder<'_>,
) -> Result<Outcome, String> {
    let command: &str = args.first().map(String::as_str).unwrap_or("");
    if command == "images" {
        let mut state: StandinState = read_state(state_path)?;
        let count: u64 = state.images_calls.unwrap_or(0) + 1;
        state.images_calls = Some(count);
        write_state(state_path, &state)?;
        record(None)?;
        let lines: &[String] = if count == 1 {
            scenario.images_before.as_slice()
        } else {
            scenario.images_after.as_slice()
        };
        return Ok(ok_out(lines_text(lines)));
    }
    if command == "info" {
        record(None)?;
        if scenario.seccomp_kind == "invalid" {
            return Ok(ok_out(String::from("not-json\n")));
        }
        if scenario.seccomp_kind == "disabled" {
            return Ok(ok_out(String::from("{\"seccompEnabled\":false}\n")));
        }
        let path_text: String = serde_json::to_string(
            scenario
                .host_profile_path
                .as_deref()
                .unwrap_or_default(),
        )
        .map_err(|error| return error.to_string())?;
        return Ok(ok_out(format!(
            "{{\"seccompEnabled\":true,\"seccompProfilePath\":{path_text}}}\n"
        )));
    }
    if command == "pull" {
        record(None)?;
        return Ok(ended(
            scenario.pull_exit.unwrap_or(0),
            "",
            scenario.pull_stderr.clone().unwrap_or_default(),
        ));
    }
    if command == "build" {
        let tag: &str = after(args, "--tag").unwrap_or("");
        if tag.starts_with("localhost/git-policy-native-test-base:") {
            record(None)?;
            let status: i32 = scenario.base_build_exit.unwrap_or(0);
            if status != 0 {
                return Ok(ended(
                    status,
                    "",
                    scenario.base_build_stderr.clone().unwrap_or_default(),
                ));
            }
            let mut state: StandinState = read_state(state_path)?;
            state.built_base = Some(true);
            write_state(state_path, &state)?;
            return Ok(ok());
        }
        let context_path: String = args.last().cloned().unwrap_or_default();
        let containerfile_path: PathBuf = Path::new(context_path.as_str()).join("Containerfile");
        let containerfile: Option<String> = fs::read_to_string(containerfile_path.as_path()).ok();
        record(containerfile)?;
        let status: i32 = scenario.test_build_exit.unwrap_or(0);
        if status != 0 {
            return Ok(ended(
                status,
                "",
                scenario.test_build_stderr.clone().unwrap_or_default(),
            ));
        }
        let mut state: StandinState = read_state(state_path)?;
        state.built_test = Some(true);
        write_state(state_path, &state)?;
        return Ok(ok());
    }
    if command == "image" && args.get(1).map(String::as_str) == Some("inspect") {
        let image: &str = args.get(2).map(String::as_str).unwrap_or("");
        record(None)?;
        let state: StandinState = read_state(state_path)?;
        if image == scenario.cachyos_image {
            return Ok(ok_out(format!("sha256:{}\n", scenario.cachyos_image_id)));
        }
        if image.starts_with("localhost/git-policy-native-test-base:") {
            if scenario.base_present.unwrap_or(false) || state.built_base.unwrap_or(false) {
                return Ok(ok_out(format!("sha256:{}\n", scenario.base_image_id)));
            }
            return Ok(ended(1, "", "image not known\n"));
        }
        if image.starts_with("localhost/git-policy-native-test:") {
            if scenario.test_image_present.unwrap_or(false) || state.built_test.unwrap_or(false) {
                return Ok(ok_out(format!("sha256:{}\n", scenario.test_image_id)));
            }
            return Ok(ended(1, "", "image not known\n"));
        }
        return Ok(ended(1, "", "image not known\n"));
    }
    if command == "run" {
        let cid_file: &str = after(args, "--cidfile").unwrap_or("");
        let is_clippy: bool = Path::new(cid_file)
            .file_name()
            .map(|name| return name.to_string_lossy() == "clippy.cid")
            .unwrap_or(false);
        record(None)?;
        let id: &str = if is_clippy {
            scenario.container_ids.clippy.as_str()
        } else {
            scenario.container_ids.suite.as_str()
        };
        fs::write(cid_file, format!("{id}\n").as_bytes())
            .map_err(|error| return error.to_string())?;
        if is_clippy {
            return Ok(ended(
                scenario.clippy_exit.unwrap_or(0),
                scenario.clippy_stdout.clone().unwrap_or_default(),
                scenario.clippy_stderr.clone().unwrap_or_default(),
            ));
        }
        return Ok(ended(scenario.suite_exit.unwrap_or(0), "", ""));
    }
    if command == "rm" {
        let cid_file: &str = after(args, "--cidfile").unwrap_or("");
        record(None)?;
        let _removed: Result<(), std::io::Error> = fs::remove_file(cid_file);
        return Ok(ok());
    }
    if command == "image" && args.get(1).map(String::as_str) == Some("rm") {
        record(None)?;
        return Ok(ended(
            scenario.image_rm_exit.unwrap_or(0),
            "",
            scenario.image_rm_stderr.clone().unwrap_or_default(),
        ));
    }
    record(None)?;
    return Ok(ended(
        1,
        "",
        format!("unknown podman command: {}\n", args.join(" ")),
    ));
}

/// Handle one Cargo invocation.
pub(crate) fn cargo(
    args: &[String],
    scenario: &Scenario,
    record: Recorder<'_>,
) -> Result<Outcome, String> {
    let command: &str = args.first().map(String::as_str).unwrap_or("");
    if command == "tree" {
        record(None)?;
        return Ok(ok_out(lines_text(scenario.subject_tree_lines.as_slice())));
    }
    if command == "metadata" {
        record(None)?;
        let manifest_path: &str = after(args, "--manifest-path").unwrap_or("");
        if manifest_path.contains("cli.checkside") {
            let document = SidecarDocument {
                packages: scenario.sidecar_packages.clone(),
            };
            let text: String =
                serde_json::to_string(&document).map_err(|error| return error.to_string())?;
            return Ok(ok_out(format!("{text}\n")));
        }
        let directory: &Path = Path::new(manifest_path)
            .parent()
            .unwrap_or(Path::new(""));
        let is_subject: bool = directory
            .file_name()
            .map(|name| return name.to_string_lossy() == "cli")
            .unwrap_or(false);
        let crate_name: &str = if is_subject {
            "git-policy-cli"
        } else {
            "fixture-crate"
        };
        let mut targets: Vec<MetadataTarget> = vec![MetadataTarget {
            kind: vec![String::from("lib")],
            src_path: directory.join("src/lib.rs").to_string_lossy().into_owned(),
        }];
        if is_subject && args.iter().any(|argument| return argument == "--no-deps") {
            targets.push(MetadataTarget {
                kind: vec![String::from("bin")],
                src_path: directory.join("src/main.rs").to_string_lossy().into_owned(),
            });
        }
        let document = MetadataDocument {
            packages: vec![MetadataPackage {
                name: String::from(crate_name),
                version: String::from("0.0.0"),
                targets,
            }],
        };
        let text: String =
            serde_json::to_string(&document).map_err(|error| return error.to_string())?;
        return Ok(ok_out(format!("{text}\n")));
    }
    if command == "vendor" {
        record(None)?;
        let vendor_path: &str = args.last().map(String::as_str).unwrap_or("");
        let quoted: String =
            serde_json::to_string(vendor_path).map_err(|error| return error.to_string())?;
        return Ok(ok_out(format!(
            "[source.vendored-sources]\ndirectory = {quoted}\n"
        )));
    }
    record(None)?;
    return Ok(ended(
        1,
        "",
        format!("unknown cargo command: {}\n", args.join(" ")),
    ));
}
