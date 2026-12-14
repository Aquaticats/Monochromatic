//! The native package manager owns the same interface under every command name.
//! A launcher with a record is exercised separately by the launcher suite.

/// File operations for this test's private command directory.
use std::fs;
/// Install an alias without copying the compiled program.
use std::os::unix::fs::symlink;
/// Run the same executable a user would start.
use std::process::Command;

/// The fixture writer closes all write handles before another process starts the script.
#[path = "written_programs/through_a_child_process.rs"]
mod through_a_child_process;

/// What:
/// Exercise the public command and a name left behind by an older checkout.
/// Why:
/// A fallback to the former package manager would run arbitrary arguments a second time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = run(alias, ['--no-color', '--version']);
/// expect(answer.status).toBe(2);
/// expect(existsSync(marker)).toBe(false);
/// ```
#[test]
fn even_an_old_command_link_never_forwards_to_meta_package_manager() {
    let root =
        tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("private command directory");
    let bin = root.path().join("other");
    fs::create_dir(&bin).expect("stand-in directory");
    let marker = root.path().join("called");
    through_a_child_process::write_program(
        &bin.join("mpm"),
        b"#!/bin/sh\necho called > \"$HOME/called\"\nexit 77\n",
    );
    for name in ["mpm", "mpm-shadow", "chromapm"] {
        let alias = root.path().join(name);
        symlink(env!("CARGO_BIN_EXE_chromapm"), &alias).expect("fixture command");
        let output = Command::new(&alias)
            .env_clear()
            .env("PATH", &bin)
            .env("HOME", root.path())
            .current_dir(root.path())
            .args(["--no-color", "--version"])
            .output()
            .expect("start the command");
        assert!(!marker.exists(), "the external mpm ran through {name}");
        assert_eq!(
            output.status.code(),
            Some(2),
            "unexpected status for {name}"
        );
        assert!(String::from_utf8_lossy(&output.stderr).contains("chromapm"));
    }
}

/// A clean install needs no legacy config,
/// compatibility link or network.
#[test]
fn update_and_offline_install_use_only_the_native_plan_and_lock() {
    let directory = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("workspace");
    let home = directory.path().join("home");
    fs::create_dir(&home).expect("home");
    fs::write(
        directory.path().join("chromapm.plan.jsonc"),
        r#"{"schemaVersion":1,"tools":{}}"#,
    )
    .expect("empty plan");
    for args in [
        &["update"][..],
        &["install", "--lockfile-only", "--offline"],
    ] {
        let result = Command::new(env!("CARGO_BIN_EXE_chromapm"))
            .env_clear()
            .env("HOME", &home)
            .env("PATH", &home)
            .current_dir(directory.path())
            .args(args)
            .output()
            .expect("start chromapm");
        assert!(
            result.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
    assert!(!directory.path().join("toolchain.lock.json").exists());
    let lock =
        fs::read_to_string(directory.path().join("chromapm.lock.json")).expect("native lockfile");
    let parsed: serde_json::Value = serde_json::from_str(&lock).expect("lockfile JSON");
    assert_eq!(parsed["generatedFrom"], "chromapm.plan.jsonc");
}

/// An old checkout still running its previous cleanup needs a stable name for the native lock.
/// Updating that lock must not leave a stale copy,
/// and neither writer may claim the other's plan.
#[test]
fn a_previous_install_can_see_the_same_lock_after_each_replacement() {
    let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("workspace");
    let home = root.path().join("home");
    let older = home.join(".local/share/monochromatic-dev/toolchain/mpm-shadow/current");
    fs::create_dir_all(&older).expect("previous installer folder");
    fs::write(older.join("mpm-shadow"), "an earlier installation").expect("previous version");
    fs::write(
        root.path().join("chromapm.plan.jsonc"),
        r#"{"schemaVersion":1,"tools":{}}"#,
    )
    .expect("plan");
    let update = || {
        return Command::new(env!("CARGO_BIN_EXE_chromapm"))
            .env_clear()
            .env("HOME", &home)
            .env("PATH", &home)
            .current_dir(root.path())
            .arg("update")
            .output()
            .expect("update");
    };
    let result = update();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let previous = root.path().join("toolchain.lock.json");
    let current = root.path().join("chromapm.lock.json");
    assert_eq!(
        fs::read_link(&previous).expect("shared lock"),
        std::path::Path::new("chromapm.lock.json")
    );
    assert_eq!(
        fs::read(&previous).expect("earlier name"),
        fs::read(&current).expect("current name")
    );
    fs::remove_file(&previous).expect("withdraw link");
    fs::write(&previous, "other user's lock").expect("other record");
    let _second = update();
    assert_eq!(
        fs::read_to_string(&previous).expect("existing file"),
        "other user's lock"
    );
}

/// A frozen command is not a migration command.
#[test]
fn a_global_previous_pair_gets_an_upgrade_message_and_no_writes() {
    let root = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("workspace");
    let config = root.path().join(".config/monochromatic-dev/toolchain");
    fs::create_dir_all(&config).expect("config");
    fs::write(config.join("toolchain.plan.jsonc"), "previous plan").expect("old plan");
    fs::write(config.join("toolchain.lock.json"), "previous lock").expect("old lock");
    let output = Command::new(env!("CARGO_BIN_EXE_chromapm"))
        .env_clear()
        .env("HOME", root.path())
        .env("PATH", root.path())
        .current_dir(root.path())
        .args(["install", "-g", "--frozen-lockfile"])
        .output()
        .expect("start");
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    for file in [
        "chromapm.plan.jsonc",
        "chromapm.lock.json",
        "toolchain.plan.jsonc",
        "toolchain.lock.json",
    ] {
        assert!(message.contains(file), "{message}");
    }
    assert_eq!(
        fs::read_to_string(config.join("toolchain.lock.json")).expect("old lock"),
        "previous lock"
    );
    assert!(!config.join("chromapm.lock.json").exists());
}

/// The example is the id of the bootstrap entry in the project lock.
#[test]
fn store_status_help_names_the_native_tool_id() {
    let answer = Command::new(env!("CARGO_BIN_EXE_chromapm"))
        .env_clear()
        .args(["store", "status", "--help"])
        .output()
        .expect("print the usage");
    assert!(answer.status.success());
    let help = String::from_utf8_lossy(&answer.stdout);
    assert!(help.contains("for example chromapm"), "{help}");
}
