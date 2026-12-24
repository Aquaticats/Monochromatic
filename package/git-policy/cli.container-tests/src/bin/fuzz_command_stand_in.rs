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

/// Import serde's writing trait.
///
/// What:
///     `Serialize` is serde's trait for turning a value into JSON;
///     its sibling `Deserialize` rebuilds a value from JSON text.
/// Why:
///     `Invocation` derives it so each logged call becomes one JSON line in `invocations.jsonl`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(record)
/// ```
use serde::Serialize;
/// Import the argument and environment accessors.
///
/// What:
///     `env` reads the process's argument vector and environment variables;
///     its sibling `env::args_os` yields arguments that are not valid UTF-8.
/// Why:
///     the stand-in reads its own program name,
///     the `FUZZ_STANDIN_*` switches and the folder it was started in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.argv; process.env[name]; process.cwd();
/// ```
use std::env;
/// Import the file system calls.
///
/// What:
///     `fs` creates folders and writes,
///     appends and reads files;
///     its sibling `std::path` only names a path without touching the disk.
/// Why:
///     the stand-in writes the fake container metadata,
///     the vendored source text and the executable nextest file onto the fixture's disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync, appendFileSync, readFileSync } from 'node:fs';
/// ```
use std::fs;
/// Import the stream writing trait.
///
/// What:
///     `Write` is the trait whose `write_all` puts bytes on a stream;
///     its sibling `println!` always writes the process's own standard output and adds a newline.
/// Why:
///     `emit` writes the configured answer bytes to standard output and error verbatim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(stdout); process.stderr.write(stderr);
/// ```
use std::io::Write;
/// Import the Unix file mode extension.
///
/// What:
///     `PermissionsExt` adds `from_mode` to the standard file permissions type;
///     its sibling `std::fs::Permissions` alone holds only a read-only flag on every platform.
/// Why:
///     the stand-in gives the copied instrumented binary and the nextest file mode `0o755`,
///     so the campaign entry can start them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chmodSync(path, 0o755);
/// ```
use std::os::unix::fs::PermissionsExt;
/// Import the borrowed and owned path types.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` is an owned growable one;
///     their sibling `String` cannot join or split path components.
/// Why:
///     the state folder is joined into the metadata,
///     counter and log paths,
///     and the program name is taken from the invoked path's last component.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { basename, join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the process status type.
///
/// What:
///     `ExitCode` is the status a program returns from `main`;
///     its sibling `std::process::exit` ends the process at once and skips destructors.
/// Why:
///     every handler returns the status the fixture configured,
///     and `emit` turns the configured status number into one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = status;
/// ```
use std::process::ExitCode;

/// What:
///     `Invocation` is one logged stand-in call:
///     the program name,
///     its arguments and the working folder it ran in.
/// Why:
///     the fixture tests read `invocations.jsonl` to assert which commands the campaign entry ran and in what order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Invocation = { program: string; args: string[]; cwd: string };
/// ```
#[derive(Serialize)]
struct Invocation<'record> {
    /// The executable name the call came in under,
    /// which is the invoked path's last component.
    program: &'record str,
    /// The arguments after the program name,
    /// in the order they were given.
    args: &'record [String],
    /// The working folder the call ran in,
    /// as text;
    /// `.` stands in when it could not be read.
    cwd: String,
}

/// What:
///     read the environment variable `name`,
///     or `fallback` when it is unset or not UTF-8.
/// Why:
///     every configurable answer has a default,
///     and a fixture overrides it by naming the `FUZZ_STANDIN_*` variable.
/// Gotcha:
///     an unset variable and one holding non-UTF-8 bytes answer alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return process.env[name] ?? fallback;
/// ```
fn env_or(
    name: &str,
    fallback: &str,
) -> String {
    return env::var(name).unwrap_or_else(|_| return fallback.to_string());
}

/// What:
///     read the environment variable `name` as a signed status number,
///     or answer `fallback` when it is unset or not a whole number.
/// Why:
///     a fixture states a failing answer as one number,
///     such as `FUZZ_STANDIN_PULL_STATUS=1`,
///     without changing the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return Number(process.env[name] ?? fallback);
/// ```
fn status_of(
    name: &str,
    fallback: i32,
) -> i32 {
    return env_or(name, &fallback.to_string())
        .parse::<i32>()
        .unwrap_or(fallback);
}

/// What:
///     write `stdout` and `stderr` to the process streams when non-empty,
///     then return `status` as the process exit status.
/// Why:
///     every handler answers one call with its output pair and status through this one function.
/// Gotcha:
///     `status as u8` wraps a status outside 0 to 255,
/// and a failed stream write is dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(stdout); process.stderr.write(stderr); return status;
/// ```
fn emit(
    stdout: &str,
    stderr: &str,
    status: i32,
) -> ExitCode {
    if !stdout.is_empty() {
        let _ = std::io::stdout().write_all(stdout.as_bytes());
    }
    if !stderr.is_empty() {
        let _ = std::io::stderr().write_all(stderr.as_bytes());
    }
    return ExitCode::from(status as u8);
}

/// What:
///     return `text` followed by a newline,
///     or empty text unchanged.
/// Why:
///     a configured line prints as a line,
///     while a stream nothing configured writes nothing at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return text === '' ? '' : `${text}\n`;
/// ```
fn newline_text(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    return format!("{text}\n");
}

/// What:
///     append one JSON line holding `program`,
///     `args` and the current folder to `<state>/invocations.jsonl`,
///     creating the state folder first.
/// Why:
///     the fixture tests assert the exact commands the campaign entry ran.
///     A failed folder,
///     open or write is dropped,
///     so logging never changes the answer the stand-in gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(state, { recursive: true });
/// appendFileSync(join(state, 'invocations.jsonl'), JSON.stringify(record) + '\n');
/// ```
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

/// What:
///     read the whole number in `path` (zero when the file is missing or unreadable),
///     add one,
///     store it back and return the new number.
/// Why:
///     each fake container gets a fresh 64-hex-digit id from the counter file `podman-counter`,
///     so two created containers never share an id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const next = Number(readFileSync(path, 'utf8').trim() || '0') + 1;
/// writeFileSync(path, `${next}\n`); return next;
/// ```
fn next_count(path: &Path) -> u64 {
    let current: u64 = fs::read_to_string(path)
        .ok()
        .and_then(|text| return text.trim().parse::<u64>().ok())
        .unwrap_or(0);
    let next: u64 = current + 1;
    let _ = fs::write(path, format!("{next}\n"));
    return next;
}

/// What:
///     read the stored argument lines of the fake container `id`,
///     or the empty string when its metadata folder is missing.
/// Why:
///     `start` looks through them for the `/fuzz/bin/` program to tell a fuzz target run from a compile call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return readFileSync(join(state, 'containers', id, 'args'), 'utf8') ?? '';
/// ```
fn container_args(
    state: &Path,
    id: &str,
) -> String {
    return fs::read_to_string(state.join("containers").join(id).join("args")).unwrap_or_default();
}

/// What:
///     answer `podman cp id:path destination` by writing a fake seed file for `/fuzz/corpus/`,
///     an empty folder for `/fuzz/artifacts/`,
///     or an executable instrumented file for `/work/build/`.
/// Why:
///     the campaign entry copies its corpus,
///     artifacts and built target out of the container,
///     and the fixture tests read what landed on the destination.
/// Refuses (status 2) a source without a colon and an inner path outside those three trees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [id, inner] = source.split(':');
/// if (inner.startsWith('/fuzz/corpus/')) writeFileSync(join(destination, 'seed.bin'), ...);
/// else if (inner.startsWith('/fuzz/artifacts/')) mkdirSync(destination, { recursive: true });
/// else if (inner.startsWith('/work/build/')) writeFileSync(destination, ...);
/// else return 2;
/// ```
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
        if let Some(parent) = destination_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(&destination_path, format!("instrumented-{name}\n"));
        let _ = fs::set_permissions(&destination_path, fs::Permissions::from_mode(0o755));
        return Ok(());
    }
    return Err(emit("", "podman stand-in: unknown cp source\n", 2));
}

/// What:
///     answer the podman verbs the campaign entry uses (pull,
///     image,
///     build,
///     run,
///     create,
///     start,
///     cp,
///     inspect and rm) from `FUZZ_STANDIN_*` variables and the state folder.
/// Why:
///     the campaign entry runs an ordinary podman command line,
///     while this stand-in keeps every effect inside the fixture and starts no container or image.
/// Refuses an unknown verb and a verb missing its argument with status 2.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// switch (args[0]) { case 'pull': return emit(...); case 'create': ...; default: return 2; }
/// ```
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
                    newline_text(env_or("FUZZ_STANDIN_CREATE_STDERR", "create failed").as_str())
                        .as_str(),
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
        _ => emit(
            "",
            format!("podman stand-in: unknown verb {verb}\n").as_str(),
            2,
        ),
    };
}

/// What:
///     answer `rustc --print sysroot` with `/fixture/rust-sysroot`
///     and `rustc --version` with the configured or default version text.
/// Why:
///     the campaign entry asks rustc for its sysroot and version before it starts the fuzz command,
///     and a refusal (status 2) shows an argument this stand-in does not know.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (args[0] === '--print' && args[1] === 'sysroot') print('/fixture/rust-sysroot');
/// else if (args[0] === '--version') print(version); else return 2;
/// ```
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

/// What:
///     answer `cargo vendor <folder>` with the `[source.crates-io]` replacement text
///     that points a vendored source at that folder,
///     or with a failing status from `FUZZ_STANDIN_CARGO_VENDOR_*`.
/// Why:
///     the image build writes a vendor configuration,
///     and the fixture checks the text it generates and stops it when configured to fail.
/// Refuses any other subcommand with status 2.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (args[0] !== 'vendor') return 2;
/// print(`[source.crates-io]\nreplace-with = "vendored-sources"\n\n[source.vendored-sources]\ndirectory = ${JSON.stringify(folder)}\n`);
/// ```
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
            newline_text(env_or("FUZZ_STANDIN_CARGO_VENDOR_STDERR", "vendor failed").as_str())
                .as_str(),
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

/// What:
///     answer the tar extraction by creating the `--directory` folder
///     and writing an executable `cargo-nextest` file in it,
///     or by answering the configured failing status.
/// Why:
///     the image build extracts nextest from an archive,
///     so the gate finds a runnable nextest where the archive would have put one.
/// Refuses arguments without `--directory=` with status 2.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = args.find((a) => a.startsWith('--directory=')).slice(12);
/// mkdirSync(folder, { recursive: true });
/// writeFileSync(join(folder, 'cargo-nextest'), 'stand-in-nextest\n'); chmodSync(..., 0o755);
/// ```
fn handle_tar(args: &[String]) -> ExitCode {
    let mut directory: Option<String> = None;
    for arg in args {
        if let Some(value) = arg.strip_prefix("--directory=") {
            directory = Some(value.to_string());
        }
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

/// What:
///     read the executable name and arguments,
///     log the call when `FUZZ_STANDIN_STATE` is set,
///     and dispatch on the executable name to the rustc,
///     cargo,
///     tar,
///     podman or cargo-fuzz role.
/// Why:
///     one native binary serves as every stand-in program the fixtures link under those names.
/// Refuses an unknown program with status 2.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [argv0, ...args] = process.argv;
/// const program = basename(argv0);
/// if (process.env.FUZZ_STANDIN_STATE) logInvocation(program, args);
/// return roles[program]?.(args) ?? 2;
/// ```
fn main() -> ExitCode {
    let mut words = env::args();
    let argv0: String = words
        .next()
        .unwrap_or_else(|| return String::from("stand-in"));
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
        _ => emit(
            "",
            format!("stand-in: unknown program {program}\n").as_str(),
            2,
        ),
    };
}
