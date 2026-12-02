//! What:
//! Unit tests of the PATH lookup in `real_binary.rs`.
//! Why:
//! The lookup decides which program actually runs,
//! so a wrong answer would either loop the shadow into itself or run the wrong tool.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // real-binary.unit.test.ts
//! describe('findInPath', () => { it('finds the first executable outside the skipped path', () => { ... }); });
//! ```

/// What:
/// `use crate::real_binary::find_in_path;` imports the function under test from this crate (`crate` means
/// "the package I am in").
/// Why:
/// The tests call it directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { findInPath } from './real-binary.ts';
/// ```
use crate::real_binary::find_in_path;

/// Imports the file-system module (write fixture files / set permissions / make symlinks).
use std::fs;

/// Imports the trait that adds `from_mode` to permissions (needed to mark a fixture file executable)
/// and the trait that adds `uid()` to file metadata (needed to ask whether this caller is root).
use std::os::unix::fs::{
    MetadataExt,
    PermissionsExt,
};

/// What:
/// `use std::ffi::OsString;` imports the owned operating-system text:
/// a value whose bytes need not be valid UTF-8
/// (`String`,
/// its text-only cousin,
/// refuses such bytes and `OsStr` is the borrowed form).
/// `use std::os::unix::ffi::OsStringExt;` imports the trait that adds `OsString::from_vec`,
/// which builds one from raw bytes,
/// and `OsStrExt` adds `as_bytes`,
/// which reads them back.
/// Why:
/// The test of issue 6775 spells a PATH entry whose last byte is `0xFF`,
/// which no text type can hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathVariable: Buffer = Buffer.concat([Buffer.from('/missing-'), Buffer.from([0xff]), Buffer.from(':'), Buffer.from(realDirectory)]);
/// ```
use std::ffi::OsString;
use std::os::unix::ffi::{
    OsStrExt,
    OsStringExt,
};

/// Imports the borrowed path type.
use std::path::Path;

/// What:
/// `fn write_tool(directory: &Path, name: &str, mode: u32)` declares a helper that writes a one-line shell script
/// named `name` in `directory` and sets its Unix permission bits to `mode`
/// (`u32` is an unsigned 32-bit integer;
/// the siblings are `i32` / `u64`).
/// Why:
/// Each test needs runnable and non-runnable fixture files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeTool(directory: string, name: string, mode: number): void {
///   fs.writeFileSync(path.join(directory, name), '#!/bin/sh\n');
///   fs.chmodSync(path.join(directory, name), mode);
/// }
/// ```
fn write_tool(
    directory: &Path,
    name: &str,
    mode: u32,
) {
    // `.expect("...")` unwraps a `Result` and, on error, stops the test with that message (tests may panic on purpose).
    fs::write(directory.join(name), "#!/bin/sh\n").expect("write the fixture tool");
    fs::set_permissions(directory.join(name), fs::Permissions::from_mode(mode))
        .expect("set the fixture mode");
}

/// What:
///     `fn the_caller_is_root() -> bool` declares a helper that answers whether this process runs as root.
/// Why:
///     Root may execute any file that carries at least one execute bit,
///     whatever the owner's own bits say,
///     so the three fixtures below,
///     which deny a caller the owner's bits deny,
///     describe no caller at all when the tests run as root.
///     They fail with a sentence naming the repair rather than assert something root would rightly contradict,
///     because a suite that passes without the check reports a rule nothing tested.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theCallerIsRoot(): boolean { return process.geteuid() === 0; }
/// ```
fn the_caller_is_root() -> bool {
    // What:     `/proc/self` is a link to this process's own folder in `/proc`, and the kernel gives that folder the
    // owner of the process's effective user; `.uid()` reads that owner number, which is 0 for root.
    // Why:      One `stat` answers the question, with no extra library call and no spawned command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const owner = fs.statSync('/proc/self').uid;
    // ```
    let owner: u32 = fs::metadata("/proc/self").expect("read /proc/self").uid();
    // What:     `owner == 0` is the tail expression, so it is the answer.
    // Why:      Only root owns files as user 0.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return owner === 0;
    // ```
    return owner == 0;
}

/// What:
/// `#[test]` is an attribute marking the next function as a test case the test runner should run.
/// The function takes nothing and passes if it does not panic.
/// Why:
/// Rust's built-in test runner (here driven by nextest) discovers tests by this attribute.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('finds the first executable outside the skipped path', () => { ... });
/// ```
#[test]
fn finds_the_first_executable_on_path() {
    // `scratch()` makes a directory that is deleted when the variable goes out of scope.
    let first = crate::test_scratch::scratch();
    let second = crate::test_scratch::scratch();
    write_tool(first.path(), "rg", 0o755);
    write_tool(second.path(), "rg", 0o755);
    let path_variable = format!("{}:{}", first.path().display(), second.path().display());

    // `Path::new("")` is an empty path, which matches no candidate, so nothing is skipped.
    let found = find_in_path("rg", &path_variable, Path::new(""));

    // `assert_eq!` stops the test with a message when the two values differ (a macro, hence `!`).
    assert_eq!(found, Some(first.path().join("rg")));
}

/// What:
///     `fn skips_a_candidate_the_caller_may_not_execute()` is a test:
///     the first candidate carries an execute bit,
///     but only for the group and for other users,
///     so the owner of the file may not run it,
///     and the lookup must answer the tool behind it.
/// Why:
///     A shell and `execvp` test the caller's right to execute the file,
///     so they pass this candidate over and run the next one;
///     the shadow used to stop at the first candidate with any execute bit,
///     fail to start it and end the search with status 126 (issue 6774).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('skips a candidate the caller may not execute', () => { ... });
/// ```
#[test]
fn skips_a_candidate_the_caller_may_not_execute() {
    if the_caller_is_root() {
        // What:     `panic!` is the failure this test reports when its fixture cannot deny anything.
        // Why:      A suite run as root has to say that the rule went untested, not pass as if it held.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('run the suite as a user that is not root');
        // ```
        panic!(
            "root may execute a file with any execute bit, so the mode-011 fixture this test needs denies root nothing: run the suite as a user that is not root"
        );
    }
    let owned_by_others = crate::test_scratch::scratch();
    let real = crate::test_scratch::scratch();
    // Mode 011: the group and other users may execute it, the owner may not.
    write_tool(owned_by_others.path(), "rg", 0o011);
    write_tool(real.path(), "rg", 0o755);
    let path_variable = format!(
        "{}:{}",
        owned_by_others.path().display(),
        real.path().display()
    );

    let found = find_in_path("rg", &path_variable, Path::new(""));

    assert_eq!(found, Some(real.path().join("rg")));
}

/// What:
///     `fn skips_a_candidate_whose_owner_may_not_execute_it()` is a second test of the same rule with mode 411:
///     the owner's bit is the set-user-identifier bit and no execute right,
///     which is the other mode issue 6774 measured.
/// Why:
///     A mode test that keeps any execute bit is fooled by both modes,
///     and the two reach the kernel by different bits,
///     so both are pinned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('skips a candidate whose owner bit is set-uid and not execute', () => { ... });
/// ```
#[test]
fn skips_a_candidate_whose_owner_may_not_execute_it() {
    if the_caller_is_root() {
        // What:     `panic!` is the failure this test reports when its fixture cannot deny anything.
        // Why:      A suite run as root has to say that the rule went untested, not pass as if it held.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('run the suite as a user that is not root');
        // ```
        panic!(
            "root may execute a file with any execute bit, so the mode-411 fixture this test needs denies root nothing: run the suite as a user that is not root"
        );
    }
    let set_user_identifier = crate::test_scratch::scratch();
    let real = crate::test_scratch::scratch();
    // Mode 411: the owner's slot holds only the set-user-identifier bit; the group and other users may execute.
    write_tool(set_user_identifier.path(), "rg", 0o411);
    write_tool(real.path(), "rg", 0o755);
    let path_variable = format!(
        "{}:{}",
        set_user_identifier.path().display(),
        real.path().display()
    );

    let found = find_in_path("rg", &path_variable, Path::new(""));

    assert_eq!(found, Some(real.path().join("rg")));
}

/// What:
///     `fn keeps_a_candidate_the_caller_may_execute_but_may_not_read()` is the positive control of the two tests above:
///     the first candidate may be executed and not read,
///     and the lookup must choose it rather than the tool behind it.
/// Why:
///     The right that decides is the right to execute,
///     never the right to read,
///     and the identity check reads the file,
///     so an unreadable candidate is where "cannot read" could be mistaken for "cannot run".
///     A lookup that skipped everything it could not read would pass the two tests above and break this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('keeps a candidate the caller may execute but may not read', () => { ... });
/// ```
#[test]
fn keeps_a_candidate_the_caller_may_execute_but_may_not_read() {
    let execute_only = crate::test_scratch::scratch();
    let real = crate::test_scratch::scratch();
    // Mode 111: execute for everyone and read for nobody.
    write_tool(execute_only.path(), "rg", 0o111);
    write_tool(real.path(), "rg", 0o755);
    let path_variable = format!(
        "{}:{}",
        execute_only.path().display(),
        real.path().display()
    );

    let found = find_in_path("rg", &path_variable, Path::new(""));

    assert_eq!(found, Some(execute_only.path().join("rg")));
}

/// The lookup must not return a file without execute bits.
#[test]
fn skips_a_file_that_is_not_executable() {
    let plain = crate::test_scratch::scratch();
    let real = crate::test_scratch::scratch();
    write_tool(plain.path(), "rg", 0o644);
    write_tool(real.path(), "rg", 0o755);
    let path_variable = format!("{}:{}", plain.path().display(), real.path().display());

    let found = find_in_path("rg", &path_variable, Path::new(""));

    assert_eq!(found, Some(real.path().join("rg")));
}

/// A symlink that resolves to the skipped path (the shadow itself) must be passed over,
/// which is what stops the loop.
#[test]
fn skips_a_link_that_resolves_to_the_shadow() {
    let shadow_directory = crate::test_scratch::scratch();
    let real_directory = crate::test_scratch::scratch();
    write_tool(shadow_directory.path(), "search-shadow", 0o755);
    write_tool(real_directory.path(), "rg", 0o755);
    let shadow_executable = shadow_directory.path().join("search-shadow");
    std::os::unix::fs::symlink(&shadow_executable, shadow_directory.path().join("rg"))
        .expect("make the shadow link");
    let path_variable = format!(
        "{}:{}",
        shadow_directory.path().display(),
        real_directory.path().display()
    );

    // The skip value is the resolved path of the shadow executable, as the shim computes it.
    let skip = fs::canonicalize(&shadow_executable).expect("resolve the shadow");
    let found = find_in_path("rg", &path_variable, &skip);

    assert_eq!(found, Some(real_directory.path().join("rg")));
}

/// Missing directories and a directory named like the tool must not stop the search.
///
/// An empty entry is no longer skipped-and-therefore-ignored here:
/// it is the folder a search stands in (see
/// `tests/shim.rs`,
/// which can stand in a fixture folder without moving this test process's own).
#[test]
fn ignores_missing_directories_and_directories_named_like_the_tool() {
    let trap = crate::test_scratch::scratch();
    let real = crate::test_scratch::scratch();
    fs::create_dir(trap.path().join("rg")).expect("make a directory named like the tool");
    write_tool(real.path(), "rg", 0o755);
    let path_variable = format!(
        "/does/not/exist:{}:{}:/also/not/here",
        trap.path().display(),
        real.path().display()
    );

    let found = find_in_path("rg", &path_variable, Path::new(""));

    assert_eq!(found, Some(real.path().join("rg")));
}

/// Nothing runnable on PATH gives `None`,
/// which the shim reports as "not found".
#[test]
fn answers_none_when_no_directory_holds_the_tool() {
    let empty = crate::test_scratch::scratch();
    let path_variable = format!("{}", empty.path().display());

    let found = find_in_path("rg", &path_variable, Path::new(""));

    assert_eq!(found, None);
}

/// What:
///     `fn finds_the_tool_behind_an_entry_that_is_not_valid_text()` is the control for issue 6775:
///     the first PATH entry's last byte is `0xFF`,
///     which no text type holds,
///     and the real tool stands in the entry behind it.
/// Why:
///     The lookup reads the list as operating-system text and splits it at the platform's separator,
///     so one entry that is not text costs none of the rest;
///     the shadow used to read the whole value as text,
///     fail,
///     and answer that no tool was on PATH.
///     The entry names no folder,
///     which is the shape a shell also skips:
///     nothing on disk can be reached through it,
///     and the tool behind it still runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('finds the tool behind an entry that is not valid text', () => { ... });
/// ```
#[test]
fn finds_the_tool_behind_an_entry_that_is_not_valid_text() {
    let real = crate::test_scratch::scratch();
    write_tool(real.path(), "rg", 0o755);

    // What:     `real.path().as_os_str().as_bytes().to_vec()` copies the fixture's own path as bytes, and
    // `Vec::new()` starts the buffer that will hold the whole value;
    // `extend_from_slice` appends raw bytes to it.
    // Why:      The buffer is how a value that is not valid UTF-8 is spelled, which `String` cannot do.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pathBytes: Buffer = Buffer.concat([realBytes, Buffer.from('/missing-'), Buffer.from([0xff]), Buffer.from(':'), realBytes]);
    // ```
    let mut path_bytes: Vec<u8> = Vec::new();
    path_bytes.extend_from_slice(real.path().as_os_str().as_bytes());
    path_bytes.extend_from_slice(b"/missing-byte-");
    // `b'\xff'` is one raw byte, spelled as a byte literal rather than as text.
    path_bytes.push(b'\xff');
    // `b':'` is the separator this platform's path list uses.
    path_bytes.push(b':');
    path_bytes.extend_from_slice(real.path().as_os_str().as_bytes());

    // `OsString::from_vec(path_bytes)` takes ownership of the bytes and answers the operating-system text.
    let path_variable: OsString = OsString::from_vec(path_bytes);

    // `&path_variable` lends the value, and the lookup takes any type that lends itself as operating-system text.
    let found = find_in_path("rg", &path_variable, Path::new(""));

    assert_eq!(found, Some(real.path().join("rg")));
}
