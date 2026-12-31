//! What:
//!  Where `--all` applies `.gitignore`:
//!  a directory with no repository above it honors its `.gitignore`,
//!  while a repository keeps its earlier scanning behavior.
//! Why:
//!  The `ignore` crate applies `.gitignore` only inside a Git repository by default,
//!  so a standalone directory scanned a file its `.gitignore` excludes;
//!  making the crate ignore that repository requirement must not change which files a repository scan reads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gitignore-scope.test.ts: standalone ignores and repository behavior preserved
//! ```

use std::fs;
use std::path::PathBuf;
use std::process::Output;

use crate::{
    SENTINEL,
    fixture,
    run_git,
    scan_all,
    write_rules,
};

/// Creates a disposable directory with no `.git` entry above it.
fn standalone_fixture(label: &str) -> PathBuf {
    // The empty home sits below the checkout's target folder, whose ancestors hold the checkout's `.git`.
    // This test needs a folder outside any repository, so it names the real home instead of reading `HOME`.
    let home: PathBuf = monochromatic_empty_home::real_home_path("temp/agent");
    let root: PathBuf = home.join(format!(
        "fs-gitignore-{}-{}",
        label,
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("create standalone fixture");
    for ancestor in root.ancestors() {
        assert!(
            !ancestor.join(".git").exists(),
            "fixture precondition: {} holds a .git entry, so the directory would be inside a repository",
            ancestor.display()
        );
    }
    return root;
}

/// A directory with no repository above it honors the `.gitignore` it holds.
#[test]
fn all_skips_a_file_named_by_a_gitignore_in_a_directory_without_a_repository() {
    let root: PathBuf = standalone_fixture("without-repository");
    let scanned: PathBuf = root.join("scanned");
    fs::create_dir_all(scanned.join("generated")).expect("create scanned fixture");
    fs::write(scanned.join(".gitignore"), "generated/\n").expect("write .gitignore");
    fs::write(
        scanned.join("generated").join("notes.txt"),
        format!("{}\n", SENTINEL),
    )
    .expect("write ignored notes");
    let rules: PathBuf = write_rules(&root);

    let output: Output = scan_all(&scanned, &rules);
    let stderr: std::borrow::Cow<'_, str> = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "the only file holding the sentinel is named by .gitignore, so the scan must pass; got: {}",
        stderr
    );
    assert!(
        !stderr.contains("notes.txt"),
        "a file its .gitignore excludes must not be scanned outside a repository; got: {}",
        stderr
    );

    let _ = fs::remove_dir_all(&root);
}

/// A repository keeps its earlier scanning behavior:
///  nested `.gitignore` files and negated lines apply,
///  a tracked force-added file is still scanned,
///  and `.gitignore` files above the repository root add no exclusions.
#[test]
fn all_scans_a_repository_folder_as_before() {
    let root: PathBuf = fixture("gitignore-in-repository");
    fs::write(root.join(".gitignore"), "*.parent-ignored\n").expect("write parent .gitignore");
    let repository: PathBuf = root.join("repository");
    fs::create_dir_all(repository.join("nested")).expect("create repository dir");
    run_git(&repository, &["init", "-q"]);
    run_git(&repository, &["config", "user.email", "t@t"]);
    run_git(&repository, &["config", "user.name", "t"]);
    fs::write(repository.join(".gitignore"), "*.ignored\n!keep.ignored\n")
        .expect("write repository .gitignore");
    fs::write(repository.join("nested").join(".gitignore"), "*.secret\n")
        .expect("write nested .gitignore");
    for name in [
        "plain.txt",
        "keep.ignored",
        "nested/visible.txt",
        "tracked.ignored",
        "probe.parent-ignored",
        "nested/hidden.secret",
    ] {
        fs::write(repository.join(name), format!("{}\n", SENTINEL)).expect("write fixture file");
    }
    run_git(
        &repository,
        &[
            "add",
            "-f",
            ".gitignore",
            "nested/.gitignore",
            "plain.txt",
            "tracked.ignored",
        ],
    );
    run_git(
        &repository,
        &[
            "commit",
            "-q",
            "-m",
            "initial",
            ".gitignore",
            "nested/.gitignore",
            "plain.txt",
            "tracked.ignored",
        ],
    );
    let rules: PathBuf = write_rules(&root);

    let output: Output = scan_all(&repository, &rules);
    let stderr: std::borrow::Cow<'_, str> = String::from_utf8_lossy(&output.stderr);
    for expected in [
        "plain.txt:1 rule=",
        "keep.ignored:1 rule=",
        "tracked.ignored:1 rule=",
        "nested/visible.txt:1 rule=",
        "probe.parent-ignored:1 rule=",
    ] {
        assert!(
            stderr.contains(expected),
            "a repository scan must still report {}; got: {}",
            expected,
            stderr
        );
    }
    assert!(
        !stderr.contains("hidden.secret"),
        "a nested .gitignore must still exclude its matching file; got: {}",
        stderr
    );

    let _ = fs::remove_dir_all(&root);
}
