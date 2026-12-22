//! What:
//!  An inert Rust command stand-in for the fuzz container fixture tests.
//! Why:
//!  The tests run the real campaign entry against fake `rustc`,
//!  `cargo`,
//!  `tar`,
//!  `podman` and `cargo-fuzz` programs that record invocations and create only disposable files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node scripts/stand-in.mjs rustc --print sysroot
//! ```

use serde::Serialize;
use std::env;
use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::ExitCode;

#[derive(Serialize)]
struct Invocation<'record> {
    program: &'record str,
    args: &'record [String],
    cwd: String,
}

fn env_or(
    name: &str,
    fallback: &str,
) -> String {
    return env::var(name).unwrap_or_else(|_| return fallback.to_string());
}

fn status_of(
    name: &str,
    fallback: i32,
) -> i32 {
    return env_or(name, &fallback.to_string())
        .parse::<i32>()
        .unwrap_or(fallback);
}

fn emit(
    stdout: &str,
    stderr: &str,
    status: i32,
) -> ExitCode {
    if !stdout.is_empty() { let _ = std::io::stdout().write_all(stdout.as_bytes()); }
    if !stderr.is_empty() { let _ = std::io::stderr().write_all(stderr.as_bytes()); }
    return ExitCode::from(status as u8);
}

fn newline_text(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    return format!("{text}\n");
}

fn log_invocation(
    state: &Path,
    program: &str,
    args: &[String],
) {
    let _ = fs::create_dir_all(state);
    let cwd = env::current_dir().unwrap_or_else(|_| return PathBuf::from("."));
    let record = Invocation {
        program,
        args,
        cwd: cwd.to_string_lossy().into_owned(),
    };
    let line = match serde_json::to_string(&record) {
        Ok(text) => format!("{text}\n"),
        Err(_) => return,
    };
    if let Ok(mut log) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(state.join("invocations.jsonl"))
    {
        let _ = log.write_all(line.as_bytes());
    }
}

fn next_count(path: &Path) -> u64 {
    let current: u64 = fs::read_to_string(path).ok().and_then(|text| return text.trim().parse::<u64>().ok()).unwrap_or(0);
    let next: u64 = current + 1;
    let _ = fs::write(path, format!("{next}\n"));
    return next;
}

fn container_args(state: &Path, id: &str) -> String {
    return fs::read_to_string(state.join("containers").join(id).join("args"))
        .unwrap_or_default();
}

fn copy_from_container(
    source: &str,
    destination: &str,
) -> Result<(), ExitCode> {
    let Some((_id, inner)) = source.split_once(':') else {
        return Err(emit("", "podman stand-in: cp source needs id:path\n", 2));
    };
    let destination_path = PathBuf::from(destination);
    if let Some(name) = inner.strip_prefix("/fuzz/corpus/") {
        let _ = fs::create_dir_all(&destination_path);
        let _ = fs::write(destination_path.join("seed.bin"), format!("seed-{name}\n"));
        return Ok(());
    }
    if inner.starts_with("/fuzz/artifacts/") {
        let _ = fs::create_dir_all(&destination_path);
        return Ok(());
    }
    if inner.starts_with("/work/build/") {
        let name = inner.rsplit('/').next().unwrap_or("target");
        if let Some(parent) = destination_path.parent() { let _ = fs::create_dir_all(parent); }
        let _ = fs::write(&destination_path, format!("instrumented-{name}\n"));
        let _ = fs::set_permissions(&destination_path, fs::Permissions::from_mode(0o755));
        return Ok(());
    }
    return Err(emit("", "podman stand-in: unknown cp source\n", 2));
}

fn handle_podman(
    state: &Path,
    args: &[String],
) -> ExitCode {
    let Some(verb) = args.first().map(String::as_str) else {
        return emit("", "podman stand-in: no verb\n", 2);
    };
    return match verb {
        "pull" => emit(
            newline_text(env_or("FUZZ_STANDIN_PULL_STDOUT", "").as_str()).as_str(),
            newline_text(env_or("FUZZ_STANDIN_PULL_STDERR", "").as_str()).as_str(),
            status_of("FUZZ_STANDIN_PULL_STATUS", 0),
        ),
        "image" => emit(
            newline_text(
                env_or(
                    "FUZZ_STANDIN_INSPECT_STDOUT",
                    "sha256:1111111111111111111111111111111111111111111111111111111111111111",
                )
                .as_str(),
            )
            .as_str(),
            newline_text(env_or("FUZZ_STANDIN_INSPECT_STDERR", "").as_str()).as_str(),
            status_of("FUZZ_STANDIN_INSPECT_STATUS", 0),
        ),
        "build" => emit(
            "",
            newline_text(env_or("FUZZ_STANDIN_BUILD_STDERR", "").as_str()).as_str(),
            status_of("FUZZ_STANDIN_BUILD_STATUS", 0),
        ),
        "run" => emit(
            env_or("FUZZ_STANDIN_RUN_STDOUT", "").as_str(),
            env_or("FUZZ_STANDIN_RUN_STDERR", "").as_str(),
            status_of("FUZZ_STANDIN_RUN_STATUS", 0),
        ),
        "create" => {
            let create_status: i32 = status_of("FUZZ_STANDIN_CREATE_STATUS", 0);
            if create_status != 0 {
                return emit(
                    "",
                    newline_text(env_or("FUZZ_STANDIN_CREATE_STDERR", "create failed").as_str()).as_str(),
                    create_status,
                );
            }
            let _ = fs::create_dir_all(state.join("containers"));
            let count: u64 = next_count(state.join("podman-counter").as_path());
            let id: String = format!("{count:064x}");
            let metadata: PathBuf = state.join("containers").join(&id);
            let _ = fs::create_dir_all(&metadata);
            let _ = fs::write(metadata.join("args"), args.join("\n"));
            return emit(format!("{id}\n").as_str(), "", 0);
        }
        "start" => {
            let Some(id) = args.last() else {
                return emit("", "podman stand-in: start needs id\n", 2);
            };
            let stored: String = container_args(state, id);
            let mut target: Option<String> = None;
            for arg in stored.lines() {
                if let Some(name) = arg.strip_prefix("/fuzz/bin/") {
                    target = Some(name.to_string());
                }
            }
            if let Some(name) = target {
                let key: String = name.to_uppercase();
                return emit(
                    env_or(
                        format!("FUZZ_STANDIN_FUZZ_{key}_STDOUT").as_str(),
                        "stat::number_of_executed_units: 7\n",
                    )
                    .as_str(),
                    env_or(format!("FUZZ_STANDIN_FUZZ_{key}_STDERR").as_str(), "").as_str(),
                    status_of(format!("FUZZ_STANDIN_FUZZ_{key}_STATUS").as_str(), 0),
                );
            }
            return emit(
                "",
                newline_text(env_or("FUZZ_STANDIN_COMPILE_STDERR", "").as_str()).as_str(),
                status_of("FUZZ_STANDIN_COMPILE_STATUS", 0),
            );
        }
        "cp" => {
            let Some(source) = args.get(1) else {
                return emit("", "podman stand-in: cp needs source\n", 2);
            };
            let Some(destination) = args.get(2) else {
                return emit("", "podman stand-in: cp needs destination\n", 2);
            };
            return match copy_from_container(source.as_str(), destination.as_str()) {
                Ok(()) => emit("", "", 0),
                Err(code) => code,
            };
        }
        "inspect" => emit(
            newline_text(
                env_or(
                    "FUZZ_STANDIN_STATE_JSON",
                    "{\"OOMKilled\":false,\"Status\":\"exited\",\"ExitCode\":0}",
                )
                .as_str(),
            )
            .as_str(),
            "",
            0,
        ),
        "rm" => {
            if let Some(id) = args.last() {
                let _ = fs::remove_dir_all(state.join("containers").join(id));
            }
            emit("", "", 0)
        }
        _ => emit("", format!("podman stand-in: unknown verb {verb}\n").as_str(), 2),
    };
}

fn handle_rustc(args: &[String]) -> ExitCode {
    if args.first().map(String::as_str) == Some("--print")
        && args.get(1).map(String::as_str) == Some("sysroot")
    {
        return emit("/fixture/rust-sysroot\n", "", 0);
    }
    if args.first().map(String::as_str) == Some("--version") {
        let version: String = env_or(
            "FUZZ_STANDIN_RUSTC_VERSION",
            "rustc 1.93.0-nightly (fixture 2026-01-01)",
        );
        return emit(format!("{version}\n").as_str(), "", 0);
    }
    return emit("", "rustc stand-in: unsupported arguments\n", 2);
}

fn handle_cargo(args: &[String]) -> ExitCode {
    if args.first().map(String::as_str) != Some("vendor") {
        return emit("", "cargo stand-in: only vendor is supported\n", 2);
    }
    let Some(vendor) = args.last() else {
        return emit("", "cargo stand-in: vendor needs a folder\n", 2);
    };
    let vendor_status: i32 = status_of("FUZZ_STANDIN_CARGO_VENDOR_STATUS", 0);
    if vendor_status != 0 {
        return emit(
            "",
            newline_text(env_or("FUZZ_STANDIN_CARGO_VENDOR_STDERR", "vendor failed").as_str()).as_str(),
            vendor_status,
        );
    }
    let mut text = String::from(
        "[source.crates-io]\nreplace-with = \"vendored-sources\"\n\n[source.vendored-sources]\n",
    );
    if env_or("FUZZ_STANDIN_CARGO_VENDOR_MISSING", "0") != "1" {
        let quoted: String = serde_json::to_string(vendor).unwrap_or_default();
        text.push_str("directory = ");
        text.push_str(quoted.as_str());
        text.push('\n');
    }
    return emit(text.as_str(), "", 0);
}

fn handle_tar(args: &[String]) -> ExitCode {
    let mut directory: Option<String> = None;
    for arg in args {
        if let Some(value) = arg.strip_prefix("--directory=") { directory = Some(value.to_string()); }
    }
    let tar_status: i32 = status_of("FUZZ_STANDIN_TAR_STATUS", 0);
    if tar_status != 0 {
        return emit("", "tar stand-in failed\n", tar_status);
    }
    let Some(folder) = directory else {
        return emit("", "tar stand-in: no --directory\n", 2);
    };
    let _ = fs::create_dir_all(&folder);
    let path: PathBuf = Path::new(&folder).join("cargo-nextest");
    let _ = fs::write(&path, "stand-in-nextest\n");
    let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o755));
    return emit("", "", 0);
}

fn main() -> ExitCode {
    let mut words = env::args();
    let argv0: String = words.next().unwrap_or_else(|| return String::from("stand-in"));
    let program: String = Path::new(&argv0)
        .file_name()
        .map(|name| return name.to_string_lossy().into_owned())
        .unwrap_or_else(|| return String::from("stand-in"));
    let args: Vec<String> = words.collect();
    let state: PathBuf = PathBuf::from(env_or("FUZZ_STANDIN_STATE", ""));
    if !state.as_os_str().is_empty() {
        log_invocation(state.as_path(), program.as_str(), args.as_slice());
    }
    return match program.as_str() {
        "rustc" => handle_rustc(args.as_slice()),
        "cargo" => handle_cargo(args.as_slice()),
        "tar" => handle_tar(args.as_slice()),
        "podman" => handle_podman(state.as_path(), args.as_slice()),
        "cargo-fuzz" => emit("", "", 0),
        _ => emit("", format!("stand-in: unknown program {program}\n").as_str(), 2),
    };
}
