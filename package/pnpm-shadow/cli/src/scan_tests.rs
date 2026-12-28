//! The unit tests of the workspace root lookup and the manifest walk.

/// Imports the constants the expectations derive from.
use crate::constants::WORKSPACE_MARKER;
/// Imports the functions under test.
use crate::scan::{
    find_workspace_root,
    scan_workspace,
    store_dir_value,
    store_directory_from_setting,
};
/// Imports the scratch directories.
use crate::test_scratch::scratch;

/// Imports the permission helper for the unreadable-file test and the link helper for the symlink test.
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};
/// Imports the path types.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the child-process builder for the named-pipe fixture.
use std::process::Command;

/// A manifest the rule accepts.
const CLEAN: &str =
    r#"{ "name": "clean", "dependencies": { "x": "catalog:", "y": "workspace:*" } }"#;

/// A manifest the rule rejects:
/// one literal version.
const LITERAL: &str = r#"{ "name": "literal", "dependencies": { "left-pad": "1.3.0" } }"#;

/// Text that is not JSON at all.
const BROKEN: &str = "{ not json";

/// Writes `content` at `relative` under `root`,
/// creating the directories.
fn write(
    root: &Path,
    relative: &str,
    content: &str,
) {
    let path: PathBuf = root.join(relative);
    std::fs::create_dir_all(path.parent().expect("a parent directory"))
        .expect("make the directories");
    std::fs::write(&path, content).expect("write the file");
}

/// The paths of a report's findings,
/// in report order.
fn finding_paths(root: &Path) -> Vec<String> {
    let mut paths: Vec<String> = Vec::new();
    for finding in scan_workspace(root).findings {
        paths.push(finding.path);
    }
    return paths;
}

#[test]
fn the_root_is_the_nearest_ancestor_that_holds_the_marker() {
    let workspace = scratch();
    write(workspace.path(), WORKSPACE_MARKER, "packages: []\n");
    write(workspace.path(), "a/b/leaf.txt", "x");

    let found = find_workspace_root(&workspace.path().join("a/b"));

    assert_eq!(found, Some(workspace.path().to_path_buf()));
}

#[test]
fn a_directory_tree_with_no_marker_has_no_root() {
    // `/` has no `pnpm-workspace.yaml`, and every ancestor of it is itself.
    assert_eq!(find_workspace_root(Path::new("/")), None);
}

#[test]
fn a_clean_workspace_has_no_findings_and_counts_every_manifest_it_read() {
    let workspace = scratch();
    let readable: [&str; 3] = ["package.json", "a/package.json", ".config/package.json"];
    for relative in readable {
        write(workspace.path(), relative, CLEAN);
    }

    let report = scan_workspace(workspace.path());

    assert!(report.findings.is_empty());
    assert!(report.notes.is_empty());
    assert_eq!(report.manifests_checked, readable.len());
}

#[test]
fn a_literal_version_is_reported_with_its_path_relative_to_the_root() {
    let workspace = scratch();
    write(workspace.path(), "package.json", CLEAN);
    write(workspace.path(), "package/x/package.json", LITERAL);

    assert_eq!(
        finding_paths(workspace.path()),
        vec!["package/x/package.json".to_string()]
    );
}

#[test]
fn unsupported_manifest_names_are_reported_by_name_without_being_read() {
    let workspace = scratch();
    // Bytes that would be an `invalid-manifest` finding if they were read: only the name finding may appear.
    let names: [&str; 3] = ["a/package.json5", "b/package.yaml", "c/package.yml"];
    for name in names {
        write(workspace.path(), name, BROKEN);
    }

    let report = scan_workspace(workspace.path());

    let mut paths: Vec<String> = Vec::new();
    for finding in &report.findings {
        paths.push(finding.path.clone());
        assert_eq!(finding.kind.as_str(), "unsupported-manifest-format");
    }
    let expected: Vec<String> = names
        .iter()
        .map(|name| {
            return name.to_string();
        })
        .collect();
    assert_eq!(paths, expected);
    assert_eq!(report.manifests_checked, 0);
}

#[test]
fn an_unparseable_package_json_is_a_finding() {
    let workspace = scratch();
    write(workspace.path(), "package.json", BROKEN);

    let report = scan_workspace(workspace.path());

    assert_eq!(report.findings.len(), 1);
    assert_eq!(report.findings[0].kind.as_str(), "invalid-manifest");
}

#[test]
fn node_modules_git_and_gitignored_directories_are_never_entered() {
    let workspace = scratch();
    write(workspace.path(), ".gitignore", "ignored/\n");
    write(workspace.path(), "package.json", CLEAN);
    write(workspace.path(), "node_modules/dep/package.json", LITERAL);
    write(workspace.path(), ".git/inner/package.json", LITERAL);
    write(workspace.path(), "ignored/package.json", LITERAL);

    assert_eq!(finding_paths(workspace.path()), Vec::<String>::new());
}

#[test]
fn findings_come_in_path_order_whatever_order_the_files_were_made_in() {
    let workspace = scratch();
    let in_creation_order: [&str; 3] = ["c/package.json", "a/package.json", "b/package.json"];
    for relative in in_creation_order {
        write(workspace.path(), relative, LITERAL);
    }
    let mut expected: Vec<String> = in_creation_order
        .iter()
        .map(|path| {
            return path.to_string();
        })
        .collect();
    expected.sort();

    assert_eq!(finding_paths(workspace.path()), expected);
}

#[test]
fn an_unreadable_package_json_becomes_a_note_and_not_a_failure() {
    let workspace = scratch();
    write(workspace.path(), "locked/package.json", CLEAN);
    let locked: PathBuf = workspace.path().join("locked/package.json");
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000))
        .expect("remove all access");
    // A user who can read it anyway (root) cannot run this case; the permission is what the test needs.
    if std::fs::read(&locked).is_ok() {
        return;
    }

    let report = scan_workspace(workspace.path());

    assert_eq!(report.manifests_checked, 0);
    assert_eq!(report.notes.len(), 1);
    assert!(report.notes[0].contains("locked/package.json"));
}

/// What:
/// `fn write_named_pipe(path: &Path)` makes a named pipe at `path` with the system's `mkfifo`.
/// Why:
/// The fixture needs a special file whose open for reading waits for a writer,
/// and no standard-library call creates one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeNamedPipe = (path: string): void => { spawnSync('mkfifo', [path]); };
/// ```
fn write_named_pipe(path: &Path) {
    // What: `Command::new("mkfifo")` starts the pipe-making tool with one path argument and waits for its status.
    // Why: The test needs a real named pipe, and `mkfifo` is the installed tool that makes one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = spawnSync('mkfifo', [path]).status;
    // ```
    let status: std::process::ExitStatus = Command::new("mkfifo")
        .arg(path)
        .status()
        .expect("run mkfifo");
    assert!(status.success(), "mkfifo refused the path");
}

/// The nested `.gitignore` files keep their own anchored rules and a later negation re-includes a directory.
#[test]
fn nested_and_negated_gitignore_rules_still_choose_manifests() {
    let workspace = scratch();
    write(
        workspace.path(),
        ".gitignore",
        "generated/\n!generated/\nskip-dir/\n",
    );
    write(workspace.path(), "package.json", CLEAN);
    write(workspace.path(), "generated/package.json", LITERAL);
    write(workspace.path(), "skip-dir/package.json", LITERAL);
    write(workspace.path(), "sub/.gitignore", "/package.json\n");
    write(workspace.path(), "sub/package.json", LITERAL);
    write(workspace.path(), "sub/child/package.json", LITERAL);

    let paths: Vec<String> = finding_paths(workspace.path());

    assert_eq!(
        paths,
        vec![
            "generated/package.json".to_string(),
            "sub/child/package.json".to_string(),
        ]
    );
}

/// A symlinked directory and a symlinked manifest are not followed,
/// while the real files still are.
#[test]
fn symbolic_links_are_not_followed_in_the_walk() {
    let workspace = scratch();
    write(workspace.path(), "real/package.json", LITERAL);
    symlink(
        workspace.path().join("real"),
        workspace.path().join("linked"),
    )
    .expect("link the real directory");
    std::fs::create_dir_all(workspace.path().join("other")).expect("make the other folder");
    symlink(
        workspace.path().join("real/package.json"),
        workspace.path().join("other/package.json"),
    )
    .expect("link the manifest name");

    let paths: Vec<String> = finding_paths(workspace.path());

    assert_eq!(paths, vec!["real/package.json".to_string()]);
}

/// A named pipe at a nested `.gitignore` becomes a note and the rest of the tree is still scanned.
#[test]
fn a_named_pipe_at_a_nested_gitignore_is_a_note_and_not_a_stop() {
    let workspace = scratch();
    write(workspace.path(), ".gitignore", "skip-dir/\n");
    write(workspace.path(), "package.json", CLEAN);
    write(workspace.path(), "skip-dir/package.json", LITERAL);
    write(workspace.path(), "keep/package.json", LITERAL);
    write_named_pipe(&workspace.path().join("keep/.gitignore"));

    let report = scan_workspace(workspace.path());

    let paths: Vec<String> = report
        .findings
        .iter()
        .map(|finding| return finding.path.clone())
        .collect();
    assert_eq!(paths, vec!["keep/package.json".to_string()]);
    assert_eq!(report.notes.len(), 1);
    assert!(
        report.notes[0].contains("keep/.gitignore"),
        "{:?}",
        report.notes
    );
}

/// A named pipe at `.ignore` or `.git/info/exclude` is refused with a note,
/// never read as a rule file.
#[test]
fn named_pipes_at_the_other_ignore_files_are_notes_and_never_read() {
    let workspace = scratch();
    write(workspace.path(), "package.json", CLEAN);
    write_named_pipe(&workspace.path().join(".ignore"));
    std::fs::create_dir_all(workspace.path().join(".git/info")).expect("make the git info folder");
    write_named_pipe(&workspace.path().join(".git/info/exclude"));

    let report = scan_workspace(workspace.path());

    assert!(report.findings.is_empty());
    assert_eq!(report.notes.len(), 2, "{:?}", report.notes);
    assert!(report.notes[0] < report.notes[1], "{:?}", report.notes);
    assert!(
        report
            .notes
            .iter()
            .any(|note| return note.contains(".ignore"))
    );
    assert!(
        report
            .notes
            .iter()
            .any(|note| return note.contains(".git/info/exclude"))
    );
}

/// A named pipe at a manifest name is not read as a manifest,
/// and its regular sibling is still checked.
#[test]
fn a_named_pipe_at_a_manifest_is_not_read_and_its_sibling_is_still_checked() {
    let workspace = scratch();
    write(workspace.path(), "package.json", CLEAN);
    write(workspace.path(), "normal/package.json", LITERAL);
    std::fs::create_dir_all(workspace.path().join("pipe")).expect("make the pipe folder");
    write_named_pipe(&workspace.path().join("pipe/package.json"));

    let report = scan_workspace(workspace.path());

    let paths: Vec<String> = report
        .findings
        .iter()
        .map(|finding| return finding.path.clone())
        .collect();
    assert_eq!(paths, vec!["normal/package.json".to_string()]);
    assert_eq!(report.manifests_checked, 2);
    assert!(report.notes.is_empty(), "{:?}", report.notes);
}

/// A workspace reached through a symlink still finds its root and checks its manifests.
#[test]
fn a_symlinked_workspace_directory_still_scans_its_manifests() {
    let holder = scratch();
    let real: PathBuf = holder.path().join("real");
    std::fs::create_dir_all(&real).expect("make the real workspace");
    write(&real, WORKSPACE_MARKER, "packages: []\n");
    write(&real, "package.json", LITERAL);
    let linked: PathBuf = holder.path().join("link");
    symlink(&real, &linked).expect("link the workspace folder");

    let found: Option<PathBuf> = find_workspace_root(&linked);
    assert_eq!(found, Some(linked.clone()));
    assert_eq!(finding_paths(&linked), vec!["package.json".to_string()]);
}

/// The workspace `storeDir` scalar is read from the top-level key in its plain,
/// quoted or commented spelling.
#[test]
fn store_dir_value_reads_the_top_level_setting() {
    assert_eq!(
        store_dir_value("packages: []\nstoreDir: ${HOME}/.local/share/pnpm/store\n"),
        Some("${HOME}/.local/share/pnpm/store".to_string()),
    );
    assert_eq!(
        store_dir_value("storeDir: '${HOME}/store' # local\n"),
        Some("${HOME}/store".to_string()),
    );
    assert_eq!(
        store_dir_value("storeDir: \"/tmp/store\"\n"),
        Some("/tmp/store".to_string()),
    );
    assert_eq!(store_dir_value("packages: []\n"), None);
    assert_eq!(store_dir_value("# storeDir: /ignored\n"), None);
    assert_eq!(store_dir_value("storeDir:\n"), None);
    assert_eq!(store_dir_value("storeDir: # use the default\n"), None);
    assert_eq!(store_dir_value("storeDir:    #\n"), None);
    assert_eq!(
        store_dir_value("storeDir: '#shared' # comment\n"),
        Some("#shared".to_string())
    );
    assert_eq!(
        store_dir_value("storeDir: store#part # comment\n"),
        Some("store#part".to_string())
    );
}

/// The setting expands `${HOME}` with the canonical home path while a setting without it stays as written.
#[test]
fn store_directory_expands_home_with_the_given_canonical_path() {
    let root = scratch();
    let home = root.path().join("fixture");
    assert_eq!(
        store_directory_from_setting("${HOME}/.local/share/pnpm/store", Some(home.as_path())),
        Some(home.join(".local/share/pnpm/store")),
    );
    assert_eq!(
        store_directory_from_setting("${HOME}", Some(home.as_path())),
        Some(home.clone()),
    );
    assert_eq!(
        store_directory_from_setting("prefix/${HOME}/store", Some(home.as_path())),
        Some(PathBuf::from(format!("prefix/{}/store", home.display()))),
    );
    assert_eq!(
        store_directory_from_setting("/absolute/store", None),
        Some(PathBuf::from("/absolute/store")),
    );
    assert_eq!(store_directory_from_setting("${HOME}/store", None), None);
}

/// A catalog reference whose package has no entry in the workspace catalog is reported,
/// with the manifest,
/// the package,
/// the catalog and the override that is not an entry.
#[test]
fn a_missing_catalog_entry_is_reported() {
    let workspace = scratch();
    write(
        workspace.path(),
        WORKSPACE_MARKER,
        "packages:\n  - 'package/*/*'\noverrides:\n  'fast-xml-parser': '>=5.7.0'\n",
    );
    write(
        workspace.path(),
        "package/example/cli/package.json",
        r#"{ "dependencies": { "fast-xml-parser": "catalog:" } }"#,
    );
    // A manifest outside the workspace patterns is not judged for a catalog entry.
    write(
        workspace.path(),
        "package-paused/webapp-search/exa-search/package.json",
        r#"{ "dependencies": { "tsdown": "catalog:" } }"#,
    );

    let report = scan_workspace(workspace.path());

    assert_eq!(report.findings.len(), 1);
    let finding = &report.findings[0];
    assert_eq!(finding.kind.as_str(), "missing-catalog-entry");
    assert_eq!(finding.path, "package/example/cli/package.json");
    let text = finding.to_string();
    assert!(text.contains("fast-xml-parser"), "{text}");
    assert!(text.contains("catalog 'default'"), "{text}");
    assert!(text.contains("overrides"), "{text}");
    assert!(text.contains("not a catalog entry"), "{text}");
}

/// An unreadable workspace file becomes a note and the syntax check still runs.
#[test]
fn an_unreadable_workspace_file_is_a_note_and_the_scan_continues() {
    let workspace = scratch();
    write(workspace.path(), WORKSPACE_MARKER, "catalog: []\n");
    write(workspace.path(), "package.json", CLEAN);

    let report = scan_workspace(workspace.path());

    assert!(report.findings.is_empty());
    assert_eq!(report.notes.len(), 1, "{:?}", report.notes);
    assert!(
        report.notes[0].contains("pnpm-workspace.yaml"),
        "{:?}",
        report.notes
    );
}
