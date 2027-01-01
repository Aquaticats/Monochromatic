//! What:
//! The controls of what `package-links` puts into the destination:
//! links whose targets lie in the source and outside it,
//! dangling links,
//! regular files with their modes,
//! and the workspace packages the source's own file selects.
//! Why:
//! The Git program's build folder expects the links and files its own copy used to make.

/// Imports the fixture and its helpers from the test binary root.
use super::Fixture;
/// Imports the file-system module for reading and modes.
use std::fs;
/// Imports the permissions trait for reading and setting a file's mode.
use std::os::unix::fs::PermissionsExt;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the child process output record.
use std::process::Output;

/// What:
/// One file's mode bits below the mode type bits.
/// Why:
/// A copied launcher must keep the executable bits the source file had.
fn mode_of(path: &Path) -> u32 {
    return fs::metadata(path).expect("stat file").permissions().mode() & 0o777;
}

#[test]
fn links_inside_and_outside_and_file_modes_are_copied_as_the_wrapper_copies_them() {
    let fixture: Fixture = Fixture::new();
    fixture.workspace(&["apps/*"]);
    fixture.mkdir_source("apps/one");
    fixture.mkdir_source("apps/other");
    fixture.write_source("apps/one/package.json", b"{\"name\":\"one\"}\n");
    fixture.write_source("apps/other/package.json", b"{\"name\":\"other\"}\n");
    fixture.write_source("node_modules/bin/tool", b"#!/bin/sh\necho tool\n");
    let tool: PathBuf = fixture.source().join("node_modules/bin/tool");
    let mut permissions = fs::metadata(tool.as_path())
        .expect("stat fixture tool")
        .permissions();
    permissions.set_mode(0o751);
    fs::set_permissions(tool.as_path(), permissions).expect("set fixture tool mode");
    fixture.write_source("node_modules/plain.txt", b"plain\n");
    fixture.symlink_source("node_modules/workspace-link", "../apps/one");
    fixture.symlink_source("apps/one/node_modules/inside-link", "../../../apps/other");
    fixture.write_source("apps/one/node_modules/entry.txt", b"one entry\n");
    let store: PathBuf = fixture.directory.path().join("store/pkg");
    fs::create_dir_all(store.as_path()).expect("make store folder");
    fs::write(store.join("package.json"), b"{\"name\":\"store\"}\n").expect("write store file");
    fixture.symlink_source("node_modules/store-link", "../../store/pkg");
    for relative in ["apps/one", "apps/other"] {
        fs::create_dir_all(fixture.destination().join(relative)).expect("make destination folder");
    }

    let output: Output = fixture.run(&[]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    assert!(output.stdout.is_empty(), "{:?}", output.stdout);
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);

    let destination: PathBuf = fixture.destination();
    assert_eq!(
        fs::read(destination.join("node_modules/plain.txt")).expect("read plain"),
        b"plain\n"
    );
    assert_eq!(
        fs::read(destination.join("node_modules/bin/tool")).expect("read tool"),
        b"#!/bin/sh\necho tool\n"
    );
    assert_eq!(
        mode_of(destination.join("node_modules/bin/tool").as_path()),
        0o751
    );
    assert_eq!(
        fs::canonicalize(destination.join("node_modules/workspace-link"))
            .expect("resolve workspace link"),
        fs::canonicalize(destination.join("apps/one")).expect("resolve destination package")
    );
    assert_eq!(
        fs::canonicalize(destination.join("apps/one/node_modules/inside-link"))
            .expect("resolve inside link"),
        fs::canonicalize(destination.join("apps/other")).expect("resolve other package")
    );
    assert_eq!(
        fs::canonicalize(destination.join("node_modules/store-link")).expect("resolve store link"),
        fs::canonicalize(store.as_path()).expect("resolve store")
    );
    assert_eq!(
        fs::read(destination.join("apps/one/node_modules/entry.txt")).expect("read package entry"),
        b"one entry\n"
    );
}

#[test]
fn a_dangling_link_keeps_its_text_and_is_said_on_one_line() {
    let fixture: Fixture = Fixture::new();
    fixture.workspace(&[]);
    fixture.symlink_source("node_modules/dangling", "missing/place");

    let output: Output = fixture.run(&[]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    assert!(output.stdout.is_empty(), "{:?}", output.stdout);
    let target: PathBuf =
        fs::read_link(fixture.destination().join("node_modules/dangling")).expect("read link");
    assert_eq!(target, PathBuf::from("missing/place"));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
    assert!(stderr.contains("dangling"), "{stderr}");
    assert!(stderr.contains("node_modules/dangling"), "{stderr}");
    assert!(stderr.contains("missing/place"), "{stderr}");
}

#[test]
fn workspace_packages_are_read_from_the_workspace_file_at_any_depth() {
    let fixture: Fixture = Fixture::new();
    fixture.workspace(&["apps/**", "extra/deep/nested/package", "!apps/excluded"]);
    fixture.write_source("node_modules/root.txt", b"root\n");
    fixture.write_source("apps/group/one/package.json", b"{}\n");
    fixture.write_source("apps/group/one/node_modules/deep.txt", b"deep\n");
    fixture.write_source("extra/deep/nested/package/package.json", b"{}\n");
    fixture.write_source(
        "extra/deep/nested/package/node_modules/explicit.txt",
        b"explicit\n",
    );
    fixture.write_source("apps/excluded/package.json", b"{}\n");
    fixture.write_source("apps/excluded/node_modules/excluded.txt", b"excluded\n");
    fixture.write_source("outside/package.json", b"{}\n");
    fixture.write_source("outside/node_modules/outside.txt", b"outside\n");

    let output: Output = fixture.run(&[]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let destination: PathBuf = fixture.destination();
    assert!(destination.join("node_modules/root.txt").is_file());
    assert!(
        destination
            .join("apps/group/one/node_modules/deep.txt")
            .is_file()
    );
    assert!(
        destination
            .join("extra/deep/nested/package/node_modules/explicit.txt")
            .is_file()
    );
    assert!(!destination.join("apps/excluded").exists());
    assert!(!destination.join("outside").exists());
}

#[test]
fn without_a_workspace_file_only_the_root_dependencies_are_copied() {
    let fixture: Fixture = Fixture::new();
    fixture.write_source("node_modules/root.txt", b"root\n");
    fixture.write_source("apps/one/package.json", b"{}\n");
    fixture.write_source("apps/one/node_modules/not-root.txt", b"not root\n");

    let output: Output = fixture.run(&[]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let destination: PathBuf = fixture.destination();
    assert!(destination.join("node_modules/root.txt").is_file());
    assert!(!destination.join("apps/one").exists());
}

#[test]
fn a_merge_build_folder_builds_its_conflicted_file_with_the_package_links_it_gets() {
    let fixture: Fixture = Fixture::new();
    fixture.workspace(&["plugin/*"]);
    fixture.mkdir_source("plugin/demo");
    fixture.write_source("plugin/demo/package.json", b"{}\n");
    fixture.write_source(
        "node_modules/dep/value.txt",
        b"from chromapm package-links\n",
    );
    fixture.write_source("node_modules/.monochromatic/log", b"log\n");
    fixture.write_source("plugin/demo/node_modules/entry.txt", b"demo entry\n");
    let destination: PathBuf = fixture.destination();
    fs::create_dir_all(destination.join("plugin/demo")).expect("merged plugin folder");
    fs::write(
        destination.join("plugin/demo/source.txt"),
        b"merged source\n",
    )
    .expect("merged source");

    let output: Output = fixture.run(&["--leave-out", "node_modules/.monochromatic"]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    assert!(!destination.join("node_modules/.monochromatic").exists());
    assert!(
        destination
            .join("plugin/demo/node_modules/entry.txt")
            .is_file()
    );

    let mut built: Vec<u8> =
        fs::read(destination.join("plugin/demo/source.txt")).expect("merged source");
    built.extend_from_slice(
        fs::read(destination.join("node_modules/dep/value.txt"))
            .expect("linked package")
            .as_slice(),
    );
    fs::write(destination.join("plugin/demo/built.txt"), built.as_slice()).expect("built file");
    assert_eq!(
        fs::read(destination.join("plugin/demo/built.txt")).expect("built file"),
        b"merged source\nfrom chromapm package-links\n"
    );
}
