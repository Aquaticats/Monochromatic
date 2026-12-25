//! What:
//! What one plain `file-enforcer check` of a small folder whose files are all as they should be
//! opens,
//! reads,
//! changes and starts.
//! Why:
//! Every check a person waits for and every push's file check runs it,
//! and it compares each managed file with what the configuration says.
//! A fast drive hides disk work,
//! so it is counted and never timed.
//! The test is a probe while its bounds are measured.
//!
//! The counting is the repository's own,
//! in `package/test-harness/core`,
//! run here as a program because a Rust test cannot import it.
//! It needs Linux and `strace`.

// What:     `#![cfg(...)]` with a leading `!` keeps this whole file out of every other system's tests.
// Why:      `strace` is Linux's.
//
// In TS you'd write (pseudocode):
// ```ts
// if (process.platform !== 'linux') return;
// ```
#![cfg(target_os = "linux")]

use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

/// The program that counts,
/// by its source.
const COUNTER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../test-harness/core/src/count-disk-work-for-a-test-in-another-language.ts"
);

/// The configuration of the small folder:
/// one rule that builds `CLAUDE.md` from a fixed first line and `AGENTS.md`.
const CONFIG: &str = r#"{"rules": [{"kind": "concat", "id": "claude", "output": "CLAUDE.md", "parts": ["head\n", {"file": "AGENTS.md"}]}]}"#;

/// What:
/// The text of one `--allow`:
/// a JSON object,
/// built by `serde_json` so that a path is quoted as JSON quotes it.
/// Why:
/// The counter is told what the job needs beyond reading each file once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const allowance = JSON.stringify({ path, ...kinds });
/// ```
fn allowance(
    place: &str,
    path: &Path,
    kinds: &[(&str, serde_json::Value)],
) -> String {
    let mut object = serde_json::Map::new();
    object.insert(
        place.to_string(),
        serde_json::Value::from(path.display().to_string()),
    );
    for (kind, most) in kinds {
        object.insert((*kind).to_string(), most.clone());
    }
    return serde_json::Value::Object(object).to_string();
}

#[test]
fn a_plain_check_is_counted() -> io::Result<()> {
    let scratch = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR"))?;
    let root = fs::canonicalize(scratch.path())?;
    let work = root.join("work");
    let home = root.join("home");
    for folder in [&work, &home] {
        fs::create_dir(folder)?;
    }
    let runtime_base = Path::new(&std::env::var("HOME").expect("HOME is set"))
        .join("temp/agent/fe-cli-tests");
    fs::create_dir_all(&runtime_base)?;
    let runtime = tempfile::tempdir_in(&runtime_base)?;
    fs::set_permissions(runtime.path(), fs::Permissions::from_mode(0o700))?;
    fs::write(
        work.join("file-enforcer.config.jsonc"),
        CONFIG,
    )?;
    fs::write(work.join("AGENTS.md"), "body\n")?;
    fs::write(work.join("CLAUDE.md"), "head\nbody\n")?;
    let inherited = std::env::var_os("PATH").unwrap_or_default();
    let any = serde_json::Value::from("any");
    let all_kinds = [
        ("opens", any.clone()),
        ("failedOpens", any.clone()),
        ("stats", any.clone()),
        ("reads", any.clone()),
        ("bytesRead", any.clone()),
        ("listings", any.clone()),
        ("maps", any.clone()),
        ("writes", any.clone()),
        ("syncs", any.clone()),
        ("changes", any.clone()),
    ];
    let mut counter = Command::new("node");
    counter
        .arg(COUNTER)
        .args([
            "--what",
            "one plain check of a folder whose files are all as they should be",
            "--folder",
        ])
        .arg(&root)
        .arg("--folder")
        .arg(runtime.path())
        .args(["--starts", "file-enforcer", "--must-open"])
        .arg(work.join("file-enforcer.config.jsonc"))
        .arg("--must-open")
        .arg(work.join("AGENTS.md"))
        .arg("--must-open")
        .arg(work.join("CLAUDE.md"))
        .arg("--allow")
        .arg(allowance("under", &root, &all_kinds))
        .arg("--allow")
        .arg(allowance("under", runtime.path(), &all_kinds))
        .arg("--")
        .arg(env!("CARGO_BIN_EXE_file-enforcer"))
        .arg("check")
        .env_clear()
        .env("PATH", inherited)
        .env("HOME", &home)
        .env("XDG_RUNTIME_DIR", runtime.path())
        .env(
            "DBUS_SESSION_BUS_ADDRESS",
            format!(
                "unix:path={}",
                runtime.path().join("no-session-bus").display()
            ),
        )
        .env("FILE_ENFORCER_IDLE_SECONDS", "1")
        .current_dir(&work);
    let output = counter.output()?;
    panic!(
        "probe status {:?}\nstdout:\n{}\nstderr:\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
