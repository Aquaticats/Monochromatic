//! What:
//!  Unit controls for start ticks,
//!  birth text,
//!  boot id and namespace reads.
//! Why:
//!  The TypeScript suite rejects torn stat records and distinguishes gone records from failures.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(startTicksFromStat(statText)).toBe('275883698');
//! ```

/// Import the functions and records under test.
use super::{
    ParsedBirth,
    PidNamespace,
    error_code_of,
    parse_birth,
    read_boot_id,
    read_pid_namespace,
    read_process_birth,
    start_ticks_from_stat,
};
/// Import the typed failures and system error.
use crate::claim_identity_errors::{
    CargoMutantsToolingError,
    ClaimIdentityError,
    SystemError,
};
/// Import the reader trait and shared implementation.
use crate::claim_identity_proc_files::{
    ProcFiles,
    SYSTEM_PROC_FILES,
};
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
pub(crate) fn disposable_tree() -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("test-fixtures");
    fs::create_dir_all(base.as_path()).expect("fixture base directory");
    return Builder::new()
        .prefix("claim-identity-process-")
        .tempdir_in(base.as_path())
        .expect("disposable fixture directory");
}

/// Builds a forty-nine-field stat text with a chosen state and start ticks.
pub(crate) fn stat_text(
    pid: u64,
    command: &str,
    state: &str,
    start_ticks: &str,
) -> String {
    let mut fields: Vec<String> = Vec::<String>::new();
    for index in 0..21 {
        if index == 0 {
            fields.push(state.to_string());
        } else {
            fields.push(index.to_string());
        }
    }
    fields[19] = start_ticks.to_string();
    return format!("{pid} ({command}) {}\n", fields.join(" "));
}

/// Writes one fixture file after creating its parent directory.
pub(crate) fn write_fixture(
    root: &Path,
    relative: &str,
    text: &str,
) {
    let path: PathBuf = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("fixture parent");
    }
    fs::write(path, text).expect("fixture file");
}

/// Plants one fake process entry with status,
///  stat and namespace link.
pub(crate) fn plant_process(
    root: &Path,
    directory_id: u64,
    inner_pid: u64,
    start_ticks: &str,
    namespace: &str,
) {
    let entry: String = format!("{directory_id}");
    let status: String = if directory_id == inner_pid {
        format!("Name:\tcase\nNSpid:\t{inner_pid}\n")
    } else {
        format!("Name:\tcase\nNSpid:\t{directory_id}\t{inner_pid}\n")
    };
    write_fixture(root, format!("{entry}/status").as_str(), status.as_str());
    write_fixture(
        root,
        format!("{entry}/stat").as_str(),
        stat_text(directory_id, "case", "S", start_ticks).as_str(),
    );
    let link_path: PathBuf = root.join(entry).join("ns").join("pid");
    fs::create_dir_all(link_path.parent().expect("link parent")).expect("link directory");
    symlink(namespace, link_path).expect("namespace link");
}

/// Reads a fixture failure through a reader that rejects one path.
struct RejectingFiles {
    /// Path that fails.
    rejected_path: PathBuf,
    /// Failure returned for that path.
    failure: SystemError,
}

/// Implements the reader trait and delegates all other paths to the real filesystem.
impl ProcFiles for RejectingFiles {
    /// Reads text unless this is the rejected path.
    fn read_text(
        &self,
        path: &Path,
    ) -> Result<String, SystemError> {
        if path == self.rejected_path.as_path() {
            return Err(self.failure.clone());
        }
        return SYSTEM_PROC_FILES.read_text(path);
    }

    /// Delegates link reads to the real filesystem.
    fn read_link(
        &self,
        path: &Path,
    ) -> Result<String, SystemError> {
        return SYSTEM_PROC_FILES.read_link(path);
    }

    /// Delegates directory listings to the real filesystem.
    fn read_dir(
        &self,
        path: &Path,
    ) -> Result<Vec<String>, SystemError> {
        return SYSTEM_PROC_FILES.read_dir(path);
    }
}

/// Start ticks follow the last closing parenthesis and reject malformed text.
#[test]
fn reads_start_ticks_and_rejects_malformed_stat_text() {
    let nested: String = stat_text(4321, "node a) b", "S", "275883698");
    assert_eq!(
        start_ticks_from_stat(nested.as_str()).expect("valid stat"),
        Some(String::from("275883698"))
    );
    for state in ["Z", "X"] {
        let exited: String = stat_text(4321, "node", state, "5");
        assert_eq!(
            start_ticks_from_stat(exited.as_str()).expect("exited stat"),
            None
        );
    }
    for malformed in [
        String::from("4321 node S 1\n"),
        String::from("4321 (node) S 1 2 3\n"),
        stat_text(4321, "node", "S", ""),
    ] {
        let error: ClaimIdentityError =
            start_ticks_from_stat(malformed.as_str()).expect_err("malformed stat fails");
        assert_eq!(error.name(), "CargoMutantsToolingError");
        assert!(matches!(
            error,
            ClaimIdentityError::Tooling {
                failure: CargoMutantsToolingError::MissingClosingParenthesis,
            } | ClaimIdentityError::Tooling {
                failure: CargoMutantsToolingError::MissingStartTicks,
            }
        ));
    }
}

/// Birth texts split at the last `@` and reject other spellings.
#[test]
fn parses_birth_text_and_rejects_other_spellings() {
    let parsed: ParsedBirth = parse_birth("linux:4242@3f2a").expect("birth parses");
    assert_eq!(parsed.start_ticks, "4242");
    assert_eq!(parsed.boot, "3f2a");
    let multiple: ParsedBirth = parse_birth("linux:1@a@b").expect("last separator splits");
    assert_eq!(multiple.start_ticks, "1@a");
    assert_eq!(multiple.boot, "b");
    for rejected in [
        "win:1@b",
        "linux:1",
        "linux:1@",
        "linux:@b",
        " linux:1@b",
        "LINUX:1@b",
        "",
    ] {
        assert_eq!(parse_birth(rejected), None);
    }
}

/// Boot id trims whitespace and turns read failures into tooling errors.
#[test]
fn reads_boot_id_and_wraps_failures() {
    let temp: TempDir = disposable_tree();
    let root: &Path = temp.path();
    write_fixture(root, "boot_id", "  boot-fixture \n");
    assert_eq!(
        read_boot_id(root.join("boot_id").as_path()).expect("boot id"),
        "boot-fixture"
    );
    let missing: ClaimIdentityError =
        read_boot_id(root.join("missing").as_path()).expect_err("missing boot file fails");
    assert_eq!(missing.name(), "CargoMutantsToolingError");
    assert_eq!(error_code_of(Some(&missing)), "");
    assert_eq!(error_code_of(None), "");
}

/// Process birth reads success,
///  gone,
///  zombie and injected failures through fake trees.
#[test]
fn reads_process_birth_and_distinguishes_gone_from_refusal() {
    let temp: TempDir = disposable_tree();
    let root: &Path = temp.path();
    let proc_root: &Path = &root.join("proc");
    fs::create_dir_all(proc_root).expect("fake proc root");
    write_fixture(root, "boot_id", "boot-fixture\n");
    write_fixture(
        root,
        "proc/123/stat",
        stat_text(123, "case", "S", "42").as_str(),
    );
    let birth: String = read_process_birth(123, proc_root, root.join("boot_id").as_path())
        .expect("birth read")
        .expect("running process");
    assert_eq!(birth, "linux:42@boot-fixture");
    write_fixture(
        root,
        "proc/124/stat",
        stat_text(124, "case", "Z", "42").as_str(),
    );
    assert_eq!(
        read_process_birth(124, proc_root, root.join("boot_id").as_path()).expect("zombie read"),
        None
    );
    assert_eq!(
        read_process_birth(999, proc_root, root.join("boot_id").as_path()).expect("missing read"),
        None
    );
    store_denied(proc_root, root);
}

/// Replaces a process stat with an injected refusal and checks both branches.
fn store_denied(
    proc_root: &Path,
    root: &Path,
) {
    let denied: RejectingFiles = RejectingFiles {
        rejected_path: proc_root.join("125").join("stat"),
        failure: SystemError::new("EACCES", "denied"),
    };
    let boot_path: PathBuf = root.join("boot_id");
    let error: ClaimIdentityError =
        super::read_process_birth_with(&denied, 125, proc_root, boot_path.as_path())
            .expect_err("denied stat fails");
    assert_eq!(
        error.to_string(),
        format!(
            "Whether process 125 runs cannot be decided: {} cannot be read (Error: denied).",
            proc_root.join("125").join("stat").display()
        )
    );
    let exited: RejectingFiles = RejectingFiles {
        rejected_path: proc_root.join("126").join("stat"),
        failure: SystemError::new("ESRCH", "gone"),
    };
    assert_eq!(
        super::read_process_birth_with(&exited, 126, proc_root, boot_path.as_path())
            .expect("ESRCH is gone"),
        None
    );
}

/// Namespace links read named or unknown without failing.
#[test]
fn reads_namespace_link_or_reports_unknown() {
    let temp: TempDir = disposable_tree();
    let root: &Path = temp.path();
    let proc_root: &Path = root;
    plant_process(proc_root, 123, 123, "1", "pid:[4026531836]");
    assert_eq!(
        read_pid_namespace(123, proc_root),
        PidNamespace::Named {
            namespace: String::from("pid:[4026531836]"),
        }
    );
    assert_eq!(read_pid_namespace(999, proc_root), PidNamespace::Unknown);
    write_fixture(proc_root, "124/ns/pid", "");
    assert_eq!(read_pid_namespace(124, proc_root), PidNamespace::Unknown);
}
