//! What:
//! The controls of the paths `package-links` leaves out and of the folders it refuses.
//! Why:
//! The cache list is `leaves-out`'s one list,
//! every `--leave-out` must be left out,
//! and a destination inside the source or already holding `node_modules` must be refused untouched.

/// Imports the fixture,
/// the account snapshot and the leaves-out runner.
use super::{
    Fixture,
    leaves_out_of,
    snapshot_of,
};
/// Imports the file-system module.
use std::fs;
/// Imports the symlink constructor for the unix implementations Linux and macOS build.
use std::os::unix::fs::symlink;
/// Imports the owned path type.
use std::path::PathBuf;
/// Imports the child process output record.
use std::process::Output;

/// What:
/// The single standard-error line a refusal answers with.
/// Why:
/// Every refusal of this verb is one `chromapm package-links: <reason>` line.
fn refusal_line(output: &Output) -> String {
    assert_eq!(
        output.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(stderr.starts_with("chromapm package-links: "), "{stderr}");
    assert!(output.stdout.is_empty(), "{:?}", output.stdout);
    return stderr;
}

#[test]
fn caches_named_by_leaves_out_are_left_out() {
    let fixture: Fixture = Fixture::new();
    fixture.workspace(&["apps/*"]);
    fixture.write_source("apps/one/package.json", b"{}\n");
    for path in [
        "node_modules/.pnpm-store/x",
        "node_modules/.gradle/x",
        "node_modules/.kotlin/x",
        "node_modules/.zig-cache/x",
        "node_modules/.cache/x",
        "node_modules/pkg/.cache/x",
        "apps/one/node_modules/.cache/x",
        "apps/one/node_modules/.pnpm-store/x",
    ] {
        fixture.write_source(path, b"cache\n");
    }
    fixture.write_source("node_modules/kept.txt", b"kept\n");
    let named: Vec<PathBuf> = leaves_out_of(&fixture);

    let output: Output = fixture.run(&[]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);
    let destination: PathBuf = fixture.destination();
    let mut checked: usize = 0;
    for relative in &named {
        let under_dependencies: bool =
            relative.starts_with("node_modules") || relative.starts_with("apps/one/node_modules");
        if !under_dependencies {
            continue;
        }
        checked += 1;
        assert!(
            !destination.join(relative.as_path()).exists(),
            "{} was named by leaves-out and copied",
            relative.display()
        );
    }
    assert!(checked > 0, "the control checked no cache path: {named:?}");
    assert!(destination.join("node_modules/kept.txt").is_file());
}

#[test]
fn every_leave_out_path_is_left_out() {
    let fixture: Fixture = Fixture::new();
    fixture.workspace(&["apps/*"]);
    fixture.write_source("apps/one/package.json", b"{}\n");
    fixture.write_source("node_modules/.monochromatic/log", b"log\n");
    fixture.write_source("node_modules/drop/file", b"drop\n");
    fixture.write_source("apps/one/node_modules/skip/file", b"skip\n");
    fixture.write_source("node_modules/kept.txt", b"kept\n");

    let output: Output = fixture.run(&[
        "--leave-out",
        "node_modules/.monochromatic",
        "--leave-out",
        "node_modules/drop",
        "--leave-out",
        "apps/one/node_modules/skip",
    ]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let destination: PathBuf = fixture.destination();
    assert!(!destination.join("node_modules/.monochromatic").exists());
    assert!(!destination.join("node_modules/drop").exists());
    assert!(!destination.join("apps/one/node_modules/skip").exists());
    assert!(destination.join("node_modules/kept.txt").is_file());
}

#[test]
fn a_destination_equal_to_or_inside_the_source_is_refused() {
    let fixture: Fixture = Fixture::new();
    fixture.workspace(&["apps/*"]);
    fixture.write_source("node_modules/root.txt", b"root\n");
    fixture.mkdir_source("inside");
    fixture.write_source("inside/keep.txt", b"keep\n");
    let before = snapshot_of(fixture.source().as_path());

    let equal: Output =
        fixture.run_folders(fixture.source().as_path(), fixture.source().as_path(), &[]);
    let equal_line: String = refusal_line(&equal);
    assert!(equal_line.contains("source"), "{equal_line}");
    assert_eq!(snapshot_of(fixture.source().as_path()), before);

    let inside: Output = fixture.run_folders(
        fixture.source().join("inside").as_path(),
        fixture.source().as_path(),
        &[],
    );
    let inside_line: String = refusal_line(&inside);
    assert!(
        inside_line.contains("inside") || inside_line.contains("source"),
        "{inside_line}"
    );
    assert_eq!(snapshot_of(fixture.source().as_path()), before);
}

#[test]
fn a_missing_folder_and_a_leave_out_that_climbs_out_are_refused() {
    let fixture: Fixture = Fixture::new();
    fixture.workspace(&[]);
    fixture.write_source("node_modules/root.txt", b"root\n");

    let missing_destination: PathBuf = fixture.directory.path().join("no-destination");
    let missing_destination_output: Output = fixture.run_folders(
        missing_destination.as_path(),
        fixture.source().as_path(),
        &[],
    );
    refusal_line(&missing_destination_output);

    let missing_source: PathBuf = fixture.directory.path().join("no-source");
    let missing_source_output: Output = fixture.run_folders(
        fixture.destination().as_path(),
        missing_source.as_path(),
        &[],
    );
    refusal_line(&missing_source_output);

    for climbing in ["../up", "node_modules/../../up", "/absolute"] {
        let climbing_output: Output = fixture.run(&["--leave-out", climbing]);
        let line: String = refusal_line(&climbing_output);
        assert!(line.contains(climbing), "{line}");
        assert!(!fixture.destination().join("node_modules").exists());
    }
}

#[test]
fn a_destination_holding_node_modules_is_refused_untouched() {
    let fixture: Fixture = Fixture::new();
    fixture.workspace(&["apps/*"]);
    fixture.write_source("node_modules/root.txt", b"root\n");
    let existing: PathBuf = fixture.destination().join("node_modules/existing.txt");
    fs::create_dir_all(existing.parent().expect("parent")).expect("make destination modules");
    fs::write(existing.as_path(), b"stay\n").expect("write existing file");

    let output: Output = fixture.run(&[]);
    let line: String = refusal_line(&output);
    assert!(line.contains("node_modules"), "{line}");
    assert_eq!(
        fs::read(existing.as_path()).expect("read existing"),
        b"stay\n"
    );
    assert!(!fixture.destination().join("node_modules/root.txt").exists());
}

#[test]
fn a_symlink_in_the_destination_is_not_followed_and_a_failure_says_nothing_was_left() {
    let fixture: Fixture = Fixture::new();
    fixture.workspace(&["apps/*"]);
    fixture.write_source("apps/one/package.json", b"{}\n");
    fixture.write_source("node_modules/first.txt", b"one\n");
    fixture.write_source("apps/one/node_modules/copied.txt", b"copied\n");
    let outside: PathBuf = fixture.directory.path().join("outside");
    fs::create_dir_all(outside.as_path()).expect("make outside folder");
    let linked_parent: PathBuf = fixture.destination().join("apps");
    fs::create_dir_all(linked_parent.as_path()).expect("make destination apps");
    let kept_file: PathBuf = fixture.destination().join("keep.txt");
    fs::write(kept_file.as_path(), b"kept\n").expect("write destination file");
    symlink(outside.as_path(), linked_parent.join("one")).expect("make destination link");

    let output: Output = fixture.run(&[]);
    let line: String = refusal_line(&output);
    assert!(line.contains("nothing was left"), "{line}");
    assert!(
        !line.contains("node_modules/first.txt"),
        "the sentence lists the paths it made: {line}"
    );
    assert!(
        !fixture.destination().join("node_modules").exists(),
        "the run removed the folder it made whole"
    );
    assert_eq!(
        fs::read(kept_file.as_path()).expect("read kept file"),
        b"kept\n"
    );
    assert_eq!(
        fs::read_link(linked_parent.join("one")).expect("read destination link"),
        outside
    );
    assert!(!outside.join("node_modules").exists());
}
