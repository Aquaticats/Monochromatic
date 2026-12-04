//! What:
//!  Controls for the record of the real Git a worktree's commit service runs,
//!  and for the unit text an earlier release's service records it in.
//! Why:
//!  The fallback of `real_git.rs` is only as sound as this reading:
//!  a path taken from the wrong word,
//! a relative path,
//! a file past the bound,
//!  or a path read as text where it is not would start the wrong program or name a place that is not there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(readRecordedGit(record)).toBe('/usr/bin/git');
//! // expect(recordedGitPath('ExecStart=/bin/service --git /usr/bin/git --instance x')).toBe('/usr/bin/git');
//! ```
#![cfg(unix)]

/// The reading under test,
///  the product's own unit renderer so the unit controls follow the text the wrapper writes,
///  and the fixture helpers.
use super::{
    read_recorded_git,
    read_recorded_git_from_the_unit,
    record_file,
    recorded_git_bytes,
    recorded_git_path,
    service_unit_file,
    worktree_git_dir_above,
    write_recorded_git,
};
use crate::real_git_candidate::MAX_SCRIPT_INSPECTION_BYTES;
use crate::service_provision::{
    ProvisionHost,
    SERVICE_UNIT_NAME,
    unit_texts,
};
use crate::test_support::{
    fixture,
    remove,
};
use std::os::unix::ffi::OsStrExt;
use std::path::{
    Path,
    PathBuf,
};

/// The unit text the wrapper writes for `git`,
///  rendered by the product.
fn rendered_service_unit(git: &Path) -> String {
    let host: ProvisionHost = ProvisionHost {
        runtime_dir: PathBuf::from("/run/user/1"),
        user_unit_dir: None,
        bus: PathBuf::from("/nonexistent/bus"),
        service_binary: PathBuf::from("/opt/tool/monochromatic-git-policy-cli"),
        git: git.to_path_buf(),
        instance: String::from("x"),
        git_dir: std::path::PathBuf::new(),
        retirement_wait: std::time::Duration::ZERO,
    };
    for (name, text) in unit_texts(&host) {
        if name == SERVICE_UNIT_NAME {
            return text;
        }
    }
    panic!("the service unit is one of the two units the wrapper writes");
}

/// What:
///  The record sits beside the socket of the instance it is named for.
/// Why:
///  The folder is the one the addresses are in,
///  so a command that found a service's socket found its record too.
#[test]
fn the_record_sits_beside_the_socket_of_its_instance() {
    assert_eq!(
        record_file(Path::new("/run/user/7/monochromatic-git-policy-cli"), "abc"),
        PathBuf::from("/run/user/7/monochromatic-git-policy-cli/abc.git")
    );
}

/// What:
///  The record's first line,
///  when it is an absolute path,
///  is what the record names;
///  a relative one,
///  an empty one and a first line with spaces around it name nothing;
///  and a path that is not text is read as the bytes it holds.
/// Why:
///   A path is bytes,
///   so reading the record as text named a place with U+FFFD in it (`Path::display`),
///  and a relative path would name a different file for each directory the wrapper runs in.
#[test]
fn the_recorded_path_is_the_first_absolute_line_and_a_path_that_is_not_text_is_one_too() {
    assert_eq!(
        recorded_git_bytes(b"/usr/bin/git\n"),
        Some(PathBuf::from("/usr/bin/git"))
    );
    // What no record may name: a line that only holds an absolute path after a space is not one.
    assert_eq!(recorded_git_bytes(b"  /opt/git/bin/git  \n"), None);
    assert_eq!(recorded_git_bytes(b"git\n"), None);
    assert_eq!(recorded_git_bytes(b""), None);
    assert_eq!(recorded_git_bytes(b"\n"), None);
    // What a path that is not UTF-8 keeps: every byte the file system gave.
    assert_eq!(
        recorded_git_bytes(b"/opt/git\xff/git\n"),
        Some(PathBuf::from(std::ffi::OsStr::from_bytes(
            b"/opt/git\xff/git"
        )))
    );
}

/// What:
///  What the service writes is what a later command reads,
///  a path that is not text is written and read back as itself,
///  and a missing file,
///  a directory and a file past the bound name nothing.
/// Why:
///  The write and the read are one fact:
///  a record the server writes in a form the wrapper cannot read back is no record at all.
#[test]
fn what_the_service_writes_is_read_back_and_a_file_that_is_not_a_record_names_nothing() {
    let root: PathBuf = fixture("record-read");
    let folder: PathBuf = root.join("monochromatic-git-policy-cli");
    std::fs::create_dir_all(folder.as_path()).expect("the instance's folder");
    let record: PathBuf = record_file(folder.as_path(), "instance");
    write_recorded_git(record.as_path(), Path::new("/opt/git/bin/git")).expect("the record");
    assert_eq!(
        std::fs::read_to_string(record.as_path()).expect("the record's text"),
        "/opt/git/bin/git\n",
        "one line, one absolute path"
    );
    assert_eq!(
        read_recorded_git(record.as_path()),
        Some(PathBuf::from("/opt/git/bin/git"))
    );
    assert_eq!(read_recorded_git(root.join("missing").as_path()), None);
    assert_eq!(read_recorded_git(folder.as_path()), None);
    // What a record of a Git whose path is not text names: the path itself, never a place with U+FFFD in it.
    let binary: PathBuf = root.join("binary");
    std::fs::write(&binary, b"/opt/git\xff/git\n").expect("a path that is not text");
    assert_eq!(
        read_recorded_git(binary.as_path()),
        Some(PathBuf::from(std::ffi::OsStr::from_bytes(
            b"/opt/git\xff/git"
        )))
    );
    // A record whose Git is not text is written as the bytes of that path and read back as itself.
    let not_text: PathBuf = PathBuf::from(std::ffi::OsStr::from_bytes(b"/opt/git\xff/git"));
    write_recorded_git(record.as_path(), not_text.as_path()).expect("the record");
    assert_eq!(read_recorded_git(record.as_path()), Some(not_text));
    // The record is one line, and a file past the bound is not one the server wrote.
    let long: PathBuf = root.join("long");
    let mut text: String = String::from("/opt/git/bin/git\n");
    text.push_str("#".repeat(MAX_SCRIPT_INSPECTION_BYTES).as_str());
    std::fs::write(&long, text).expect("a file past the bound");
    assert_eq!(read_recorded_git(long.as_path()), None);
    remove(root.as_path());
}

/// What:
///  The worktree's Git directory is the first `.git` at or above the directory a command ran in,
///  a `.git` directory and a `.git` pointer file both count,
///  and a directory with no `.git` above it has none.
/// Why:
///  The record is named after the instance that Git directory gives,
///  and a command that runs anywhere inside a worktree must find the same one.
#[test]
fn the_worktree_git_dir_is_the_first_dot_git_at_or_above_the_directory() {
    let root: PathBuf = fixture("record-worktree-above");
    let worktree: PathBuf = root.join("worktree");
    let below: PathBuf = worktree.join("a/below");
    std::fs::create_dir_all(worktree.join(".git/objects").as_path()).expect("a Git directory");
    std::fs::create_dir_all(below.as_path()).expect("a directory below it");
    assert_eq!(
        worktree_git_dir_above(below.as_path()),
        Some(worktree.join(".git")),
        "the Git directory is found from a directory below it"
    );
    // A linked worktree's `.git` is a pointer file, and the directory it names is that worktree's.
    let linked: PathBuf = root.join("linked");
    std::fs::create_dir_all(linked.as_path()).expect("a worktree");
    std::fs::create_dir_all(root.join("administration").as_path()).expect("its administration");
    std::fs::write(
        linked.join(".git"),
        format!("gitdir: {}\n", root.join("administration").display()),
    )
    .expect("a pointer file");
    assert_eq!(
        worktree_git_dir_above(linked.as_path()),
        Some(root.join("administration"))
    );
    assert_eq!(
        worktree_git_dir_above(root.join("nothing").as_path()),
        None,
        "no .git above a directory outside a worktree"
    );
    remove(root.as_path());
}

/// The text the product writes holds the path after `--git`,
///  and the comment lines above it do not confuse the reading.
#[test]
fn the_path_after_git_on_the_exec_start_line_of_the_product_unit_is_read() {
    let text: String = rendered_service_unit(Path::new("/opt/git/bin/git"));
    assert_eq!(
        recorded_git_path(text.as_str()),
        Some(PathBuf::from("/opt/git/bin/git"))
    );
}

/// A line that is not `ExecStart`,
///  a missing option,
///  an option with no value after it and a relative value each name nothing.
#[test]
fn text_without_an_absolute_git_option_on_an_exec_start_line_names_nothing() {
    assert_eq!(recorded_git_path(""), None);
    assert_eq!(recorded_git_path("Description=--git /usr/bin/git\n"), None);
    assert_eq!(
        recorded_git_path("ExecStart=/bin/service --journal /j --instance x\n"),
        None
    );
    assert_eq!(recorded_git_path("ExecStart=/bin/service --git"), None);
    assert_eq!(
        recorded_git_path("ExecStart=/bin/service --git git --instance x\n"),
        None
    );
    assert_eq!(
        recorded_git_path("ExecStart=/bin/service --git ./git --instance x\n"),
        None
    );
}

/// The first `ExecStart` line that names an absolute Git wins,
///  after an earlier line that names none.
#[test]
fn the_first_exec_start_line_that_names_a_git_is_the_record() {
    let text: &str = "ExecStart=/bin/a --instance x\n  ExecStart=/bin/b --git /one/git\nExecStart=/bin/c --git /two/git\n";
    assert_eq!(recorded_git_path(text), Some(PathBuf::from("/one/git")));
}

/// The unit file is looked for below the runtime directory in the place the wrapper writes it.
#[test]
fn the_unit_file_is_the_service_template_below_the_runtime_directory() {
    assert_eq!(
        service_unit_file(Path::new("/run/user/7")),
        PathBuf::from("/run/user/7/systemd/user/monochromatic-git-policy-cli@.service")
    );
}

/// A readable unit gives its path;
///  a missing file,
/// a directory,
/// a file that is not text and a file past the bound give nothing.
#[test]
fn a_unit_file_is_read_with_a_bound_and_an_unreadable_one_names_nothing() {
    let root: PathBuf = fixture("unit-read");
    let unit: PathBuf = root.join("unit");
    std::fs::write(&unit, rendered_service_unit(Path::new("/opt/git/bin/git"))).expect("unit file");
    assert_eq!(
        read_recorded_git_from_the_unit(unit.as_path()),
        Some(PathBuf::from("/opt/git/bin/git"))
    );
    assert_eq!(
        read_recorded_git_from_the_unit(root.join("missing").as_path()),
        None
    );
    assert_eq!(read_recorded_git_from_the_unit(root.as_path()), None);
    let binary: PathBuf = root.join("binary");
    std::fs::write(&binary, b"ExecStart=/bin/s --git /opt/git\xff/git\n").expect("binary file");
    assert_eq!(read_recorded_git_from_the_unit(binary.as_path()), None);
    // The record is in the first bytes, and the file is one byte over the bound: it is not the wrapper's unit.
    let mut long: String = rendered_service_unit(Path::new("/opt/git/bin/git"));
    long.push_str("#".repeat(MAX_SCRIPT_INSPECTION_BYTES).as_str());
    let over: PathBuf = root.join("over");
    std::fs::write(&over, long).expect("long file");
    assert_eq!(read_recorded_git_from_the_unit(over.as_path()), None);
    remove(&root);
}
