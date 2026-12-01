//! The unit tests of the PATH lookup:
//! the first executable wins,
//! non-executables and the shadow itself are skipped,
//! and every entry it passed over is kept with its reason (issue 6754).

/// Imports the reasons the lookup keeps and the function under test.
use crate::lookup_skip::SkipReason;
use crate::real_binary::{
    Lookup,
    find_in_path,
};
/// Imports the scratch directories.
use crate::test_scratch::scratch;

/// What:
/// `use std::ffi::OsString;` imports the owned operating-system text type (siblings:
/// `String`,
/// which must be valid UTF-8,
/// and `Vec<u8>`,
/// which carries no path meaning).
/// Why:
/// The test that hands the lookup an entry which is not valid text needs a value no text type can hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: every Node string is text.
/// ```
use std::ffi::OsString;

/// Imports the owner-only and executable mode helpers.
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};

/// What:
/// `use std::os::unix::ffi::OsStringExt;` imports a trait that adds `from_vec` to `OsString`,
/// which builds operating-system text from a list of bytes.
/// Why:
/// It is the one way to build a `PATH` value holding a byte that is not valid text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: Node cannot build a path value from raw bytes.
/// ```
use std::os::unix::ffi::OsStringExt;
/// Imports the path types.
use std::path::{
    Path,
    PathBuf,
};

/// The program name the tests look for.
const NAME: &str = "pnpm";

/// The mode of a file the owner may run.
const EXECUTABLE_MODE: u32 = 0o755;

/// The mode of a file nobody may run.
const PLAIN_MODE: u32 = 0o644;

/// Writes a file named `NAME` in `directory` with the given mode and returns its path.
fn write_program(
    directory: &Path,
    mode: u32,
) -> PathBuf {
    let path: PathBuf = directory.join(NAME);
    std::fs::write(&path, "#!/bin/sh\n").expect("write the program");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).expect("set the mode");
    return path;
}

/// Joins directories into a PATH value.
fn path_value(directories: &[&Path]) -> String {
    let mut parts: Vec<String> = Vec::new();
    for directory in directories {
        parts.push(directory.to_string_lossy().to_string());
    }
    return parts.join(":");
}

#[test]
fn the_first_executable_in_path_order_wins() {
    let first = scratch();
    let second = scratch();
    let expected: PathBuf = write_program(first.path(), EXECUTABLE_MODE);
    write_program(second.path(), EXECUTABLE_MODE);

    let lookup: Lookup = find_in_path(
        NAME,
        path_value(&[first.path(), second.path()]),
        Path::new(""),
        &[],
    );

    assert_eq!(lookup.found, Some(expected));
}

#[test]
fn a_file_without_an_execute_bit_is_skipped() {
    let plain = scratch();
    let runnable = scratch();
    write_program(plain.path(), PLAIN_MODE);
    let expected: PathBuf = write_program(runnable.path(), EXECUTABLE_MODE);

    let lookup: Lookup = find_in_path(
        NAME,
        path_value(&[plain.path(), runnable.path()]),
        Path::new(""),
        &[],
    );

    assert_eq!(lookup.found, Some(expected));
    // The file without an execute bit is kept with the reason a person has to read, and the found program behind it
    // does not remove it from the list.
    assert!(
        matches!(
            lookup.passed_over.first().map(|entry| return &entry.reason),
            Some(SkipReason::NoExecuteBit)
        ),
        "the plain file was not kept with its reason"
    );
}

#[test]
fn a_candidate_that_resolves_to_the_shadow_is_skipped_under_any_name() {
    let shadow_directory = scratch();
    let link_directory = scratch();
    let real_directory = scratch();
    let shadow: PathBuf = shadow_directory.path().join("pnpm-shadow");
    std::fs::write(&shadow, "#!/bin/sh\n").expect("write the shadow");
    std::fs::set_permissions(&shadow, std::fs::Permissions::from_mode(EXECUTABLE_MODE))
        .expect("set the mode");
    symlink(&shadow, link_directory.path().join(NAME)).expect("link the shadow as pnpm");
    let expected: PathBuf = write_program(real_directory.path(), EXECUTABLE_MODE);
    let resolved_shadow: PathBuf = std::fs::canonicalize(&shadow).expect("resolve the shadow");

    let lookup: Lookup = find_in_path(
        NAME,
        path_value(&[link_directory.path(), real_directory.path()]),
        &resolved_shadow,
        &[],
    );

    assert_eq!(lookup.found, Some(expected));
    assert_eq!(lookup.passed_over.len(), 1);
    assert!(
        matches!(lookup.passed_over[0].reason, SkipReason::IsThisShadow),
        "the shadow's own link was named for another reason"
    );
}

#[test]
fn an_empty_path_entry_is_ignored_and_a_missing_program_is_none() {
    let empty = scratch();

    let lookup: Lookup = find_in_path(
        NAME,
        format!(":{}:", empty.path().display()),
        Path::new(""),
        &[],
    );

    assert_eq!(lookup.found, None);
    // Both empty entries are kept, so the line can say they were never searched.
    assert_eq!(lookup.passed_over.len(), 2);
    assert!(
        lookup
            .passed_over
            .iter()
            .all(|entry| matches!(entry.reason, SkipReason::EmptyEntry)),
        "an empty entry was kept for another reason"
    );
}

#[test]
fn every_resolved_path_in_the_skip_list_is_skipped_not_only_the_first() {
    let launcher_directory = scratch();
    let tried_directory = scratch();
    let real_directory = scratch();
    let launcher: PathBuf = write_program(launcher_directory.path(), EXECUTABLE_MODE);
    let tried: PathBuf = write_program(tried_directory.path(), EXECUTABLE_MODE);
    let expected: PathBuf = write_program(real_directory.path(), EXECUTABLE_MODE);
    let skip: Vec<PathBuf> = vec![
        std::fs::canonicalize(&launcher).expect("resolve the launcher"),
        std::fs::canonicalize(&tried).expect("resolve the tried candidate"),
    ];

    let lookup: Lookup = find_in_path(
        NAME,
        path_value(&[
            launcher_directory.path(),
            tried_directory.path(),
            real_directory.path(),
        ]),
        &skip[0],
        &skip[1..],
    );

    assert_eq!(lookup.found, Some(expected));
    // The first candidate is the shadow's own program and the second was picked by an earlier start, so the two are
    // named for two different reasons.
    assert_eq!(lookup.passed_over.len(), 2);
    assert!(
        matches!(lookup.passed_over[0].reason, SkipReason::IsThisShadow),
        "the shadow's own program was named for another reason"
    );
    assert!(
        matches!(
            lookup.passed_over[1].reason,
            SkipReason::PassedOverByAnEarlierStart
        ),
        "a candidate an earlier start picked was kept for another reason"
    );
}

/// What:
/// `fn finds_the_program_behind_an_entry_that_is_not_valid_text()` is issue 6751's control in the lookup itself:
/// the first entry of the list ends in the bytes `\xff\xfe`,
/// and the program stands on the entry behind it.
/// Why:
/// The lookup used to take `&str` and cut the list at the colon byte,
/// so a value that is not valid text could not reach it at all,
/// and the shadow answered that no real pnpm was on `PATH`.
/// An entry whose bytes are not text has to be looked up like any other:
/// no folder of that name exists here (this workstation's file system refuses such a name),
/// so it is passed over and the program behind it is found.
#[test]
fn finds_the_program_behind_an_entry_that_is_not_valid_text() {
    let real_directory = scratch();
    let expected: PathBuf = write_program(real_directory.path(), EXECUTABLE_MODE);

    // What:     `let mut bytes: Vec<u8> = Vec::new();` starts an empty byte buffer; `extend_from_slice` appends a run
    // of bytes to it and `push` appends one byte.
    // Why:      The value is built as bytes because its first entry is not text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes: Buffer = Buffer.concat([Buffer.from([0xff, 0xfe]), Buffer.from(':'), Buffer.from(realFolder)]);
    // ```
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(b"nowhere-\xff\xfe");
    // `b':'` is the separator this platform's path list uses, written as one byte.
    bytes.push(b':');
    bytes.extend_from_slice(path_value(&[real_directory.path()]).as_bytes());

    // What:     `OsString::from_vec(bytes)` takes the buffer and answers operating-system text, handing the bytes over
    // without decoding them.
    // Why:      This is the value the lookup is handed, and its first entry is one no text type could spell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value: Buffer = bytes;
    // ```
    let value: OsString = OsString::from_vec(bytes);

    let lookup: Lookup = find_in_path(NAME, &value, Path::new(""), &[]);

    assert_eq!(lookup.found, Some(expected));
}

/// What:
/// `fn a_link_to_nowhere(directory: &Path) -> PathBuf` puts a symbolic link named `NAME` in `directory` that leads to
/// a file which is not there,
/// and answers its path.
/// Why:
/// It is the state an upgrade in progress leaves behind,
/// and the lookup has to keep it with the reason a person can act on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aLinkToNowhere = (directory: string): string => { const link = join(directory, NAME); symlink(join(directory, 'gone'), link); return link; };
/// ```
fn a_link_to_nowhere(directory: &Path) -> PathBuf {
    let link: PathBuf = directory.join(NAME);
    symlink(directory.join("gone"), &link).expect("link a file that is not there");
    return link;
}

#[test]
fn a_link_to_nowhere_and_a_folder_are_kept_with_their_own_reasons() {
    let dangling_directory = scratch();
    let folder_directory = scratch();
    let dangling: PathBuf = a_link_to_nowhere(dangling_directory.path());
    let folder: PathBuf = folder_directory.path().join(NAME);
    std::fs::create_dir_all(&folder).expect("make a folder named pnpm");

    let lookup: Lookup = find_in_path(
        NAME,
        path_value(&[dangling_directory.path(), folder_directory.path()]),
        Path::new(""),
        &[],
    );

    assert_eq!(lookup.found, None);
    let reasons: Vec<&SkipReason> = lookup
        .passed_over
        .iter()
        .map(|entry| return &entry.reason)
        .collect();
    assert_eq!(reasons.len(), 2, "an entry was kept twice or not at all");
    assert!(
        matches!(reasons[0], SkipReason::DanglingLink),
        "the dangling link was not read as one"
    );
    assert!(
        matches!(reasons[1], SkipReason::Folder),
        "the folder was not read as one"
    );
    assert_eq!(lookup.passed_over[0].path, dangling);
    assert_eq!(lookup.passed_over[1].path, folder);
}

#[test]
fn a_search_that_finds_the_program_keeps_only_the_entries_it_passed_over() {
    let missing_directory = scratch();
    let real_directory = scratch();
    let expected: PathBuf = write_program(real_directory.path(), EXECUTABLE_MODE);

    let lookup: Lookup = find_in_path(
        NAME,
        path_value(&[missing_directory.path(), real_directory.path()]),
        Path::new(""),
        &[],
    );

    assert_eq!(lookup.found, Some(expected));
    assert!(
        lookup.passed_over.is_empty(),
        "a folder with nothing named pnpm in it was kept as a reason"
    );
}
