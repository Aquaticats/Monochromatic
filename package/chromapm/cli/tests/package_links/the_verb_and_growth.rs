//! What:
//! The controls of the verb's help and of how its work grows with the packages.
//! Why:
//! A person finds the verb in `--help`,
//! and twice as many packages must cost twice the calls and no more.

/// Imports the fixture and the snapshot helper.
use super::{
    Fixture,
    snapshot_of,
};
/// Imports the file-system module.
use std::fs;
/// Imports the owned path type.
use std::path::PathBuf;
/// Imports the child process output record.
use std::process::Output;

#[test]
fn the_help_names_the_verb_and_says_in_two_lines_what_it_is_for() {
    let fixture: Fixture = Fixture::new();
    let help: Output = fixture
        .command()
        .args(["package-links", "--help"])
        .output()
        .expect("run chromapm package-links --help");
    assert_eq!(
        help.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(help.stderr.as_slice())
    );
    let text: String = String::from_utf8_lossy(help.stdout.as_slice()).into_owned();
    assert!(
        text.contains(
            "Copy the package links another folder's packages hold into a destination folder."
        ),
        "{text}"
    );
    assert!(
        text.contains("It writes only below the destination, starts no program and leaves nothing in the account."),
        "{text}"
    );
    let top: Output = fixture
        .command()
        .arg("--help")
        .output()
        .expect("run chromapm --help");
    assert_eq!(top.status.code(), Some(0));
    let top_text: String = String::from_utf8_lossy(top.stdout.as_slice()).into_owned();
    assert!(
        top_text
            .lines()
            .any(|line| return line.split_whitespace().next() == Some("package-links")),
        "{top_text}"
    );
}

/// Runs one fixture with `packages` package folders and answers its destination entries and strace lines.
fn copied_with_packages(packages: usize) -> (usize, usize) {
    return copied_fixture(packages, 0);
}

/// Runs one fixture with `packages` package folders and `unreachable` folders no pattern reaches.
fn copied_fixture(
    packages: usize,
    unreachable: usize,
) -> (usize, usize) {
    let fixture: Fixture = Fixture::new();
    fixture.workspace(&["package-*"]);
    for index in 0..packages {
        let manifest: String = format!("package-{index}/package.json");
        fixture.write_source(manifest.as_str(), b"{}\n");
        let relative: String = format!("package-{index}/node_modules/entry.txt");
        fixture.write_source(relative.as_str(), b"entry\n");
    }
    for index in 0..unreachable {
        let relative: String = format!("ignored-{index}/inside/file.txt");
        fixture.write_source(relative.as_str(), b"ignored\n");
    }
    let log: PathBuf = fixture.directory.path().join("strace.log");
    let traced: Output = std::process::Command::new("strace")
        .args(["-f", "-o"])
        .arg(log.as_path())
        .arg(env!("CARGO_BIN_EXE_chromapm"))
        .args([
            "package-links",
            "--folder",
            fixture.destination().to_str().expect("utf-8 destination"),
            "--from",
            fixture.source().to_str().expect("utf-8 source"),
        ])
        .env_clear()
        .env("HOME", fixture.account().join("home"))
        .env("XDG_DATA_HOME", fixture.account().join("data"))
        .env("XDG_STATE_HOME", fixture.account().join("state"))
        .env("XDG_CONFIG_HOME", fixture.account().join("config"))
        .env("XDG_CACHE_HOME", fixture.account().join("cache"))
        .env("PATH", "/usr/bin:/bin")
        .output()
        .expect("start strace");
    assert!(
        traced.status.success(),
        "strace run failed: {}",
        String::from_utf8_lossy(traced.stderr.as_slice())
    );
    let entries: usize = snapshot_of(fixture.destination().as_path()).len();
    let calls: usize = fs::read_to_string(log.as_path())
        .expect("read strace log")
        .lines()
        .count();
    return (entries, calls);
}

#[test]
fn twice_as_many_packages_copy_twice_as_many_entries_and_calls_and_no_more() {
    let one: (usize, usize) = copied_with_packages(6);
    let two: (usize, usize) = copied_with_packages(12);
    assert_eq!(two.0, one.0 * 2, "entries one {one:?}, two {two:?}");
    assert!(two.1 > one.1, "calls one {one:?}, two {two:?}");
    assert!(
        two.1 <= one.1 * 2,
        "the calls grew faster than the packages: one {one:?}, two {two:?}"
    );
}

#[test]
fn folders_no_workspace_pattern_reaches_add_no_calls() {
    let without: (usize, usize) = copied_fixture(2, 0);
    let with: (usize, usize) = copied_fixture(2, 20);
    assert_eq!(
        with.1, without.1,
        "unreachable folders added calls: without {without:?}, with {with:?}"
    );
    assert_eq!(with.0, without.0);
}
