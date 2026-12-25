#![cfg(target_os = "linux")]

use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

const COUNTER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../test-harness/core/src/count-disk-work-for-a-test-in-another-language.ts"
);

fn counted(
    program: &Path,
    args: &[&str],
    root: &Path,
    home: &Path,
    runtime: &Path,
    work: &Path,
) -> String {
    let any = serde_json::Value::from("any");
    let mut open = serde_json::Map::new();
    open.insert("under".to_string(), serde_json::Value::from(root.display().to_string()));
    for kind in [
        "opens",
        "failedOpens",
        "stats",
        "reads",
        "bytesRead",
        "listings",
        "maps",
        "writes",
        "syncs",
        "changes",
    ] {
        open.insert(kind.to_string(), any.clone());
    }
    let root_allow = serde_json::Value::Object(open).to_string();
    let mut open = serde_json::Map::new();
    open.insert("under".to_string(), serde_json::Value::from(runtime.display().to_string()));
    for kind in [
        "opens",
        "failedOpens",
        "stats",
        "reads",
        "bytesRead",
        "listings",
        "maps",
        "writes",
        "syncs",
        "changes",
    ] {
        open.insert(kind.to_string(), any.clone());
    }
    let runtime_allow = serde_json::Value::Object(open).to_string();
    let mut counter = Command::new("node");
    counter
        .arg(COUNTER)
        .args(["--what", "control", "--folder"])
        .arg(root)
        .arg("--folder")
        .arg(runtime)
        .arg("--allow")
        .arg(root_allow)
        .arg("--allow")
        .arg(runtime_allow)
        .arg("--")
        .arg(program)
        .args(args)
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("HOME", home)
        .env("XDG_RUNTIME_DIR", runtime)
        .env(
            "DBUS_SESSION_BUS_ADDRESS",
            format!("unix:path={}", runtime.join("no-session-bus").display()),
        )
        .env("FILE_ENFORCER_IDLE_SECONDS", "1")
        .current_dir(work);
    let output = counter.output().expect("run counter");
    return format!(
        "status: {:?}\nstdout: {}\nstderr:\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn control_counts() -> io::Result<()> {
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
    fs::write(work.join("file-enforcer.config.jsonc"), "{\"rules\": []}")?;
    fs::write(work.join("AGENTS.md"), "body\n")?;
    fs::write(work.join("CLAUDE.md"), "head\nbody\n")?;
    let help = counted(
        Path::new(env!("CARGO_BIN_EXE_file-enforcer")),
        &["--help"],
        &root,
        &home,
        runtime.path(),
        &work,
    );
    let version = counted(
        Path::new(env!("CARGO_BIN_EXE_file-enforcer")),
        &["--version"],
        &root,
        &home,
        runtime.path(),
        &work,
    );
    let empty = counted(
        Path::new("/usr/bin/true"),
        &[],
        &root,
        &home,
        runtime.path(),
        &work,
    );
    panic!(
        "same program without the check path (`file-enforcer --help`):\n{help}\n\nsame program, empty invocation (`file-enforcer --version`):\n{version}\n\nempty program (`/usr/bin/true`):\n{empty}"
    );
}
