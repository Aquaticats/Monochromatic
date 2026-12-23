//! What:
//!  The inert Podman stand-in role for the gate test-container workflow.
//! Why:
//!  It answers image listing,
//!  security info,
//!  pull,
//!  inspect,
//!  build,
//!  run and removal calls,
//!  writes container ID files and sequences the suite and Clippy starts through manifest and marker waits.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // if (verb === 'run') { writeFileSync(cidFile, id); ... } else if (verb === 'images') ...
//! ```

/// Import filesystem writes for ID files.
use std::fs;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import exit statuses.
use std::process::ExitCode;
/// Import the sleep used by the overflow answer.
use std::time::Duration;
/// Import the serializer that writes each answer as JSON.
///
/// What:
///     `Serialize` derives the JSON writer for a record type;
///     its sibling `Deserialize` reads JSON,
///     which the stand-in never does for its answers.
/// Why:
///     each Podman answer the stand-in prints is serialized from these records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(answer);
/// ```
use serde::Serialize;

/// Import shared stand-in helpers.
use crate::test_container_workflow_standin_common::{
    ROOT_VARIABLE,
    built_tags,
    emit,
    emit_answer,
    environment,
    ignore_sigterm,
    log_call,
    manifest_contains,
    next_count,
    option,
    remember_tag,
    state_path,
    status_of,
    text_of,
    wait_for,
    wait_forever,
    write_live,
    write_marker,
};

/// Podman's JSON report of its security settings.
#[derive(Serialize)]
struct SecurityReport {
    /// Whether Podman reports the seccomp profile as enabled.
    #[serde(rename = "seccompEnabled")]
    seccomp_enabled: bool,
    /// The seccomp profile path Podman reports,
    /// absent when it names none.
    #[serde(rename = "seccompProfilePath", skip_serializing_if = "Option::is_none")]
    seccomp_profile_path: Option<String>,
}

/// Emit one role's configured stdout,
/// stderr and exit status.
fn emit_role(
    role_scenario: &serde_json::Value,
    role_name: &str,
) -> ExitCode {
    let selected: Option<&serde_json::Value> =
        role_scenario.get(role_name);
    let stdout: String = text_of(selected.and_then(|value| return value.get("stdout")));
    let stderr: String = text_of(selected.and_then(|value| return value.get("stderr")));
    let exit_code: i32 = status_of(selected.and_then(|value| return value.get("exit")));
    return emit(stdout.as_str(), stderr.as_str(), exit_code);
}

/// Run one scripted `podman run` call for the suite or Clippy role.
fn run_container(
    scenario: &serde_json::Value,
    arguments: &[String],
) -> ExitCode {
    let cid_file: String = match option(arguments, "--cidfile") {
        Some(found) => found,
        None => return emit("", "podman run stand-in needs --cidfile\n", 90),
    };
    let cid_path = Path::new(cid_file.as_str());
    let evidence = match cid_path.parent() {
        Some(found) => found,
        None => return emit("", "podman run stand-in needs an evidence folder\n", 90),
    };
    let manifest: PathBuf = evidence.join("manifest.json");
    let suite: bool = cid_file.ends_with("/suite.cid");
    let role_name: &str = if suite { "suite" } else { "clippy" };
    let suite_id: String = scenario
        .get("suiteId")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("fixture-suite-id")
        .to_string();
    let clippy_id: String = scenario
        .get("clippyId")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("fixture-clippy-id")
        .to_string();
    let id: String = scenario
        .get(format!("{role_name}Id").as_str())
        .and_then(serde_json::Value::as_str)
        .unwrap_or("")
        .to_string();
    if suite {
        log_call("podman", arguments);
        let _written: std::io::Result<()> = fs::write(cid_path, format!("{id}\n"));
        write_marker("suite-run");
        if let Some(live) = scenario.get("suiteLive") {
            write_live(
                std::io::stdout(),
                text_of(live.get("stdout")).as_str(),
            );
            write_live(
                std::io::stderr(),
                text_of(live.get("stderr")).as_str(),
            );
        }
        if let Some(release) = scenario
            .get("suiteLiveReleaseFile")
            .and_then(serde_json::Value::as_str)
            && let Err(code) = wait_for(|| return Path::new(release).exists())
        {
            return code;
        }
        if let Some(pid_file) = scenario
            .get("suiteDescendantPidFile")
            .and_then(serde_json::Value::as_str)
            && let Ok(executable) = std::env::current_exe()
        {
            let mut descendant = std::process::Command::new(executable);
            descendant
                .env("WORKFLOW_STANDIN_DESCENDANT", "1")
                .env("WORKFLOW_STANDIN_DESCENDANT_PID_FILE", pid_file);
            if scenario
                .get("suiteDescendantIgnoreTerm")
                .and_then(serde_json::Value::as_bool)
                == Some(true)
            {
                descendant.env("WORKFLOW_STANDIN_DESCENDANT_IGNORE_TERM", "1");
            }
            let _spawned = descendant.spawn();
        }
        if scenario
            .get("suiteIgnoreTerm")
            .and_then(serde_json::Value::as_bool)
            == Some(true)
        {
            ignore_sigterm();
        }
        if scenario
            .get("suiteHang")
            .and_then(serde_json::Value::as_bool)
            == Some(true)
        {
            return wait_forever();
        }
        if let Err(code) = wait_for(|| return manifest_contains(manifest.as_path(), id.as_str())) {
            return code;
        }
        if let Err(code) =
            wait_for(|| return manifest_contains(manifest.as_path(), clippy_id.as_str()))
        {
            return code;
        }
        return emit_role(scenario, "suite");
    }
    if let Err(code) = wait_for(|| return state_path("suite-run").exists()) {
        return code;
    }
    log_call("podman", arguments);
    if let Err(code) =
        wait_for(|| return manifest_contains(manifest.as_path(), suite_id.as_str()))
    {
        return code;
    }
    let _written: std::io::Result<()> = fs::write(cid_path, format!("{id}\n"));
    if let Err(code) = wait_for(|| {
        return state_path("suite-removed").exists()
            || !manifest_contains(manifest.as_path(), suite_id.as_str());
    }) {
        return code;
    }
    return emit_role(scenario, "clippy");
}

/// Write one stream past the capture limit,
/// wait,
/// then leave a marker.
fn write_overflow_response(config: &serde_json::Value) -> ExitCode {
    let bytes: usize = config
        .get("bytes")
        .and_then(serde_json::Value::as_u64)
        .and_then(|value| return usize::try_from(value).ok())
        .unwrap_or(67_108_864 + 8_192);
    let sleep_milliseconds: u64 = config
        .get("sleepMilliseconds")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(0);
    let mut output = std::io::stdout().lock();
    let chunk: Vec<u8> = vec![b'a'; 1_048_576];
    let mut remaining: usize = bytes;
    while remaining > 0 {
        let take: usize = remaining.min(chunk.len());
        if std::io::Write::write_all(&mut output, &chunk[..take]).is_err() {
            break;
        }
        remaining -= take;
    }
    let _flushed: std::io::Result<()> = std::io::Write::flush(&mut output);
    drop(output);
    if sleep_milliseconds > 0 {
        std::thread::sleep(Duration::from_millis(sleep_milliseconds));
    }
    if let Some(marker) = config
        .get("markerFile")
        .and_then(serde_json::Value::as_str)
    {
        let _written: std::io::Result<()> = fs::write(marker, b"1");
    }
    return ExitCode::from(u8::try_from(status_of(config.get("status"))).unwrap_or(0));
}

/// Answer one Podman command from the configured scenario.
pub fn handle_podman(
    scenario: &serde_json::Value,
    arguments: &[String],
) -> ExitCode {
    let verb: &str = arguments.first().map(String::as_str).unwrap_or("");
    let root: String = environment(ROOT_VARIABLE).unwrap_or_default();
    if verb == "images" {
        if let Some(overflow) = scenario.get("imagesOverflow") {
            return write_overflow_response(overflow);
        }
        let index: u64 = next_count("images-calls");
        let answers = scenario.get("images").and_then(serde_json::Value::as_array);
        let answer = match answers {
            Some(list) if !list.is_empty() => {
                let bounded: usize = usize::try_from(index).unwrap_or(usize::MAX);
                list.get(bounded.min(list.len() - 1))
            }
            _ => None,
        };
        return emit_answer(answer);
    }
    if verb == "info" {
        if let Some(overflow) = scenario.get("infoOverflow") {
            return write_overflow_response(overflow);
        }
        let mode: &str = scenario
            .get("seccomp")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("disabled");
        if mode == "disabled" {
            let text: String = serde_json::to_string(&SecurityReport {
                seccomp_enabled: false,
                seccomp_profile_path: None,
            })
            .unwrap_or_default();
            return emit(format!("{text}\n").as_str(), "", 0);
        }
        let profile: PathBuf = Path::new(root.as_str()).join("seccomp-host.json");
        let text: String = serde_json::to_string(&SecurityReport {
            seccomp_enabled: true,
            seccomp_profile_path: Some(profile.to_string_lossy().into_owned()),
        })
        .unwrap_or_default();
        return emit(format!("{text}\n").as_str(), "", 0);
    }
    if verb == "pull" {
        return emit_answer(scenario.get("pull"));
    }
    if verb == "image" && arguments.get(1).map(String::as_str) == Some("inspect") {
        let image: &str = arguments.get(2).map(String::as_str).unwrap_or("");
        let cachyos: &str = scenario
            .get("cachyosImage")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("docker.io/cachyos/cachyos-v4:latest");
        if image == cachyos {
            let digits: &str = scenario
                .get("cachyosImageIdDigits")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc");
            return emit(format!("sha256:{digits}\n").as_str(), "", 0);
        }
        if image.starts_with("localhost/git-policy-native-test:") {
            let id: &str = scenario
                .get("testImageId")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("fixture-test-image-id");
            return emit(format!("{id}\n").as_str(), "", 0);
        }
        if image.starts_with("localhost/git-policy-native-test-base:") {
            let cached: bool = scenario
                .get("baseCached")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false);
            if cached || built_tags().iter().any(|tag| return tag.as_str() == image) {
                let digits: &str = scenario
                    .get("baseIdDigits")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb");
                return emit(format!("sha256:{digits}\n").as_str(), "", 0);
            }
            return emit("", "no such image\n", 1);
        }
        return emit("", format!("unexpected inspect {image}\n").as_str(), 90);
    }
    if verb == "build" {
        if arguments.iter().any(|word| return word == "--file") {
            if let Some(failure) = scenario.get("baseBuildFail") {
                return emit_answer(Some(failure));
            }
            if let Some(tag) = option(arguments, "--tag") {
                remember_tag(tag.as_str());
            }
            return emit("", "", 0);
        }
        if let Some(failure) = scenario.get("testBuildFail") {
            return emit_answer(Some(failure));
        }
        return emit("", "", 0);
    }
    if verb == "image" && arguments.get(1).map(String::as_str) == Some("rm") {
        return emit_answer(scenario.get("imageRm"));
    }
    if verb == "rm" {
        if let Some(cid_file) = option(arguments, "--cidfile")
            && cid_file.ends_with("/suite.cid")
        {
            write_marker("suite-removed");
        }
        return emit("", "", 0);
    }
    if verb == "run" {
        return run_container(scenario, arguments);
    }
    return emit(
        "",
        format!("unexpected podman call: {}\n", arguments.join(" ")).as_str(),
        90,
    );
}
