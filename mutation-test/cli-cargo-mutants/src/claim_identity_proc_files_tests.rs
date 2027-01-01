//! What:
//!  Unit controls for the production filesystem reader.
//! Why:
//!  Fake proc and cgroup trees must read text,
//!  links and directory names and report Node-style codes for failures.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await readFile(file, 'utf8'); await readlink(link); await readdir(directory);
//! ```

/// Import the production reader under test.
use super::{
    ProcFiles,
    SYSTEM_PROC_FILES,
    SystemProcFiles,
};
/// Import the typed system error.
use crate::claim_identity_errors::SystemError;
/// Import filesystem setup calls.
use std::fs;
/// Import Unix symlink creation.
use std::os::unix::fs::symlink;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the disposable directory holder.
use tempfile::{
    Builder,
    TempDir,
};

/// Creates a disposable tree under the package build directory.
fn disposable_tree() -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("test-fixtures");
    fs::create_dir_all(base.as_path()).expect("fixture base directory");
    return Builder::new()
        .prefix("claim-identity-proc-files-")
        .tempdir_in(base.as_path())
        .expect("disposable fixture directory");
}

/// Reads text and a symlink target from a disposable tree.
#[test]
fn reads_text_and_symbolic_link_targets() {
    let temp: TempDir = disposable_tree();
    let root: &Path = temp.path();
    fs::write(root.join("stat"), "4321 (case) S 1\n").expect("stat file");
    symlink("pid:[4026531836]", root.join("link")).expect("namespace link");
    let files: SystemProcFiles = SYSTEM_PROC_FILES;
    assert_eq!(
        files
            .read_text(root.join("stat").as_path())
            .expect("stat text"),
        "4321 (case) S 1\n"
    );
    assert_eq!(
        files
            .read_link(root.join("link").as_path())
            .expect("link target"),
        "pid:[4026531836]"
    );
}

/// Lists entry names and turns missing paths into ENOENT codes.
#[test]
fn lists_directory_names_and_reports_missing_codes() {
    let temp: TempDir = disposable_tree();
    let root: &Path = temp.path();
    fs::create_dir(root.join("entries")).expect("entries directory");
    fs::write(root.join("entries").join("item.owner.1"), "").expect("entry file");
    fs::write(root.join("entries").join("item.owner.2"), "").expect("entry file");
    let files: SystemProcFiles = SystemProcFiles;
    let mut names: Vec<String> = files
        .read_dir(root.join("entries").as_path())
        .expect("directory listing");
    names.sort();
    assert_eq!(names, vec!["item.owner.1", "item.owner.2"]);
    let missing_text: SystemError = files
        .read_text(root.join("missing").as_path())
        .expect_err("missing text fails");
    assert_eq!(missing_text.code, "ENOENT");
    let missing_link: SystemError = files
        .read_link(root.join("missing").as_path())
        .expect_err("missing link fails");
    assert_eq!(missing_link.code, "ENOENT");
    let missing_dir: SystemError = files
        .read_dir(root.join("missing").as_path())
        .expect_err("missing directory fails");
    assert_eq!(missing_dir.code, "ENOENT");
    let regular: SystemError = files
        .read_link(root.join("entries").join("item.owner.1").as_path())
        .expect_err("regular file is not a link");
    assert_eq!(regular.code, "EINVAL");
}
