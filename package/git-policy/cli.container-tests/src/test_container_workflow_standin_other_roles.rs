//! What:
//!  The Cargo,
//!  rustup,
//!  Node resolver and dispatch side of the inert gate test-container workflow stand-in.
//! Why:
//!  Sidecar locks,
//!  dependency stand-ins,
//!  vendoring,
//!  the CachyOS resolver and the Clippy toolchain query need scripted offline answers without real
//!  tools or network access.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const role = basename(process.argv[1]); switch (role) { ... }
//! ```

/// Import the serializer that writes each answer as JSON.
///
/// What:
///     `Serialize` derives the JSON writer for a record type;
///     its sibling `Deserialize` reads JSON,
///     which the stand-in never does for its answers.
/// Why:
///     each Cargo and sidecar answer the stand-in prints is serialized from these records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(answer);
/// ```
use serde::Serialize;
/// Import path helpers for crate metadata responses.
use std::path::Path;
/// Import exit statuses.
use std::process::ExitCode;

/// Import shared stand-in helpers.
use crate::test_container_workflow_standin_common::{
    RUSTC_VARIABLE,
    emit,
    emit_answer,
    environment,
    ignore_sigterm,
    log_call,
    option,
    scenario,
    wait_forever,
};
/// Import the Podman role.
use crate::test_container_workflow_standin_podman::handle_podman;

/// One package entry of a sidecar lock metadata answer.
#[derive(Serialize)]
struct SidecarPackage {
    /// The package name the sidecar lock metadata lists.
    name: String,
    /// The version the sidecar lock metadata gives that package.
    version: String,
}

/// The sidecar lock metadata answer.
#[derive(Serialize)]
struct SidecarDocument {
    /// Every package the sidecar lock metadata lists.
    packages: Vec<SidecarPackage>,
}

/// One package entry of a dependency stand-in metadata answer.
#[derive(Serialize)]
struct TargetDocument {
    /// Every package of the stand-in metadata,
    /// each with its targets.
    packages: Vec<TargetPackage>,
}

/// One package's target list.
#[derive(Serialize)]
struct TargetPackage {
    /// Every Cargo target of one stand-in package.
    targets: Vec<Target>,
}

/// One Cargo target entry for dependency stand-ins.
#[derive(Serialize)]
struct Target {
    /// The target kinds Cargo reads,
    /// such as `lib` or `bin`.
    kind: Vec<String>,
    /// The target's source path relative to its package.
    src_path: String,
}

/// Answer one Cargo tree,
/// metadata or vendor command from the scenario.
fn handle_cargo(
    scenario_value: &serde_json::Value,
    arguments: &[String],
) -> ExitCode {
    let verb: &str = arguments.first().map(String::as_str).unwrap_or("");
    if verb == "tree" {
        let tree: &str = scenario_value
            .get("subjectTree")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("fixture-subject v1.0.0\nfixture-dependency v1.0.0\n");
        return emit(tree, "", 0);
    }
    if verb == "metadata" {
        let manifest: String = option(arguments, "--manifest-path").unwrap_or_default();
        if arguments.iter().any(|word| return word == "--no-deps") {
            let crate_directory = Path::new(manifest.as_str())
                .parent()
                .unwrap_or(Path::new("."));
            let document = TargetDocument {
                packages: vec![TargetPackage {
                    targets: vec![Target {
                        kind: vec![String::from("lib")],
                        src_path: crate_directory
                            .join("src/lib.rs")
                            .to_string_lossy()
                            .into_owned(),
                    }],
                }],
            };
            let text: String = serde_json::to_string(&document).unwrap_or_default();
            return emit(format!("{text}\n").as_str(), "", 0);
        }
        if manifest.ends_with("cli.fuzz/Cargo.toml") {
            let stale: bool = scenario_value
                .get("staleSidecar")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false);
            let dependency_version: &str = if stale { "0.9.0" } else { "1.0.0" };
            let document = SidecarDocument {
                packages: vec![
                    SidecarPackage {
                        name: String::from("fixture-subject"),
                        version: String::from("1.0.0"),
                    },
                    SidecarPackage {
                        name: String::from("fixture-dependency"),
                        version: dependency_version.to_string(),
                    },
                ],
            };
            let text: String = serde_json::to_string(&document).unwrap_or_default();
            return emit(format!("{text}\n").as_str(), "", 0);
        }
        return emit("", "unexpected cargo metadata\n", 90);
    }
    if verb == "vendor" {
        if let Some(failure) = scenario_value.get("cargoVendorFail") {
            return emit_answer(Some(failure));
        }
        let vendor: &str = arguments.last().map(String::as_str).unwrap_or("");
        let quoted: String = serde_json::to_string(vendor).unwrap_or_default();
        return emit(
            format!(
                "[source.crates-io]\nreplace-with = \"vendored-sources\"\n\n[source.vendored-sources]\ndirectory = {quoted}\n"
            )
            .as_str(),
            "",
            0,
        );
    }
    return emit(
        "",
        format!("unexpected cargo call: {}\n", arguments.join(" ")).as_str(),
        90,
    );
}

/// Answer as the stand-in program selected by its symlink file name.
pub fn run_standin() -> ExitCode {
    if environment("WORKFLOW_STANDIN_DESCENDANT").as_deref() == Some("1") {
        if let Some(pid_file) = environment("WORKFLOW_STANDIN_DESCENDANT_PID_FILE") {
            let _written: std::io::Result<()> =
                std::fs::write(pid_file, format!("{}\n", std::process::id()));
        }
        if environment("WORKFLOW_STANDIN_DESCENDANT_IGNORE_TERM").as_deref() == Some("1") {
            ignore_sigterm();
        }
        return wait_forever();
    }
    let program: String = std::env::args().next().unwrap_or_default();
    let role_path = Path::new(program.as_str());
    let role: String = role_path
        .file_name()
        .map(|name| return name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let scenario_value = scenario();
    let is_run: bool = role == "podman" && arguments.first().map(String::as_str) == Some("run");
    if !is_run {
        log_call(role.as_str(), arguments.as_slice());
    }
    if role == "node" {
        // What: a call whose script path ends with the shared wrapper writer bin gets its two name lines.
        // Why:  the base image build asks that owner program to write the pacman wrapper into its context.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (args[0].endsWith('pacman-mirror-retry-wrapper.ts')) { emit('pacman\n/usr/local/bin/pacman\n'); return 0; }
        // ```
        if arguments
            .first()
            .is_some_and(|argument| return argument.ends_with("pacman-mirror-retry-wrapper.ts"))
        {
            return emit("pacman\n/usr/local/bin/pacman\n", "", 0);
        }
        let image: &str = scenario_value
            .get("cachyosImage")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("docker.io/cachyos/cachyos-v4:latest");
        return emit(format!("{image}\n").as_str(), "", 0);
    }
    if role == "rustup" {
        if let Some(failure) = scenario_value.get("rustupFail") {
            return emit_answer(Some(failure));
        }
        let rustc: String = environment(RUSTC_VARIABLE).unwrap_or_default();
        return emit(format!("{rustc}\n").as_str(), "", 0);
    }
    if role == "cargo" {
        return handle_cargo(&scenario_value, arguments.as_slice());
    }
    if role == "podman" {
        return handle_podman(&scenario_value, arguments.as_slice());
    }
    return emit("", format!("unknown role {role}\n").as_str(), 90);
}
