//! What:
//! The part of the shim tests that starts the binary with a `PATH` whose bytes are not text,
//! and with no `PATH` at all,
//! and reads what a person gets back:
//! the real `mpm` behind an entry that is not valid UTF-8 runs as it does from an entry that is,
//! and the line for a `PATH` that is not set says so.
//! Why:
//! `PATH` is operating-system text,
//! and one entry that is not valid UTF-8 used to make the whole value read as the empty text,
//! so the shadow said no real `mpm` was in any directory and ended 127 while the tool was there
//! (issue 6803).
//! A unit test of the lookup cannot see this:
//! the variable is read by this crate,
//! and only a real process shows what a person's run gets back.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // shim/the-path-the-shadow-is-given.test.ts
//! test('an entry that is not text hides no real mpm', () => {
//!   const plain = startShadowWithPath(root, [], Buffer.from(goodPath));
//!   const withBytes = startShadowWithPath(root, [], Buffer.concat([badEntry, Buffer.from(':' + goodPath)]));
//!   expect(withBytes).toEqual(plain);
//! });
//! ```

/// Imports the borrowed operating-system text type,
/// whose owning sibling is `OsString`
/// and whose text-only cousin is `&str`.
use std::ffi::OsStr;
/// Imports the owning operating-system text type,
/// whose borrowed sibling is `&OsStr`
/// and whose text-only cousin is `String`.
use std::ffi::OsString;
/// Imports the borrowed path type
/// (its owning sibling is `PathBuf`).
use std::path::Path;
/// Imports the trait that reads a byte list as operating-system text,
/// so a fixture can hold the one byte no text encoding here produces.
use std::os::unix::ffi::OsStrExt;
/// Imports the captured output of a run.
use std::process::Output;

/// Imports the crate's status for "no real `mpm` to start".
use mpm_shadow::constants::NOT_FOUND_EXIT_CODE;

/// Imports the fixture helpers from `tests/shim.rs`:
/// a disposable root,
/// the stand-in real `mpm` writer,
/// the two starters that give the shadow a `PATH` of text alone,
/// and the starter that gives it no `PATH` at all.
use crate::{
    fixture_root,
    start_shadow,
    start_shadow_with_path,
    start_shadow_without_path,
    text_path,
    write_fake_mpm,
};

/// What:
/// `const STAND_IN: &str = "#!/bin/sh\necho hello\n";` is the whole program of the stand-in real `mpm`.
/// Why:
/// It prints one line and ends 0,
/// so a run that reached it is told apart by its standard output alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STAND_IN = '#!/bin/sh\necho hello\n'
/// ```
const STAND_IN: &str = "#!/bin/sh\necho hello\n";

/// What:
/// `const A_BYTE_THAT_IS_NOT_TEXT: u8 = 0xFF;` is one byte no UTF-8 sequence starts with,
/// so an entry that holds it is not text at all.
/// Why:
/// The case is a `PATH` whose bytes are not text:
/// this workstation's file systems refuse such a name,
/// so the entry's folder need not exist and only the variable's bytes matter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_BYTE_THAT_IS_NOT_TEXT = 0xff
/// ```
const A_BYTE_THAT_IS_NOT_TEXT: u8 = 0xFF;

/// What:
/// `fn a_path_entry_that_is_not_text(root: &Path) -> OsString` builds one `PATH` entry whose name ends in that byte.
/// Why:
/// The entry is the whole case,
/// and it is built rather than written because no text literal can hold the byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aPathEntryThatIsNotText(root: string): Buffer {
///   return Buffer.concat([Buffer.from(root + '/not-a-folder-'), Buffer.from([A_BYTE_THAT_IS_NOT_TEXT])])
/// }
/// ```
fn a_path_entry_that_is_not_text(root: &Path) -> OsString {
    // What: `root`'s own bytes start the entry, `.to_os_string()` copies them into the owning type, and `.push(text)`
    // appends text to it.
    // Why: The entry has to name a folder under the fixture, so nothing outside the fixture is touched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let entry = Buffer.from(root)
    // entry = Buffer.concat([entry, Buffer.from('/not-a-folder-')])
    // ```
    let mut entry: OsString = root.as_os_str().to_os_string();
    entry.push("/not-a-folder-");
    // What: `OsStr::from_bytes(...)` reads a byte list as operating-system text, and `.push(...)` appends it to the
    // owned value; this is the one way to put a byte into the value that the text type cannot hold.
    // Why: The value under test is exactly a value whose bytes are not text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // entry = Buffer.concat([entry, Buffer.from([A_BYTE_THAT_IS_NOT_TEXT])])
    // ```
    entry.push(OsStr::from_bytes(&[A_BYTE_THAT_IS_NOT_TEXT]));
    return entry;
}

/// What:
/// `fn path_led_by(root: &Path, entry: &OsStr) -> OsString` puts one entry in front of the fixture's `PATH` of text.
/// Why:
/// The arms differ in one entry alone,
/// so every other entry a run reads is the same one in both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathLedBy(root: string, entry: Buffer): Buffer {
///   return Buffer.concat([entry, Buffer.from(':' + textPath(root))])
/// }
/// ```
fn path_led_by(
    root: &Path,
    entry: &OsStr,
) -> OsString {
    // What: the entry, then the platform's separator as text, then the fixture's `PATH` of text.
    // Why:  `PATH` is a list split at one separator, and the entry has to be first so a text read loses the rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const joined = entry + ':' + textPath(root)
    // ```
    let mut joined: OsString = entry.to_os_string();
    joined.push(":");
    joined.push(text_path(root));
    return joined;
}

/// The real `mpm` behind an entry that is not valid UTF-8 runs,
/// and the run answers exactly what the same run answers from a `PATH` of text alone.
#[test]
fn an_entry_that_is_not_text_hides_no_real_mpm() {
    let root = fixture_root();
    write_fake_mpm(&root.path().join("real"), STAND_IN);

    // What: the arm whose `PATH` is text alone is the positive control; it must show the output and the status the
    // arm under test is compared with.
    // Why:  a green on the other arm alone could be a run that never read `PATH` at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plain = startShadowWithPath(root, [], Buffer.from(textPath(root)))
    // ```
    let plain: Output = start_shadow(root.path(), &[]);
    assert_eq!(
        String::from_utf8_lossy(&plain.stdout),
        "hello\n",
        "the fixture's stand-in real mpm did not run: {}",
        String::from_utf8_lossy(&plain.stderr)
    );
    assert_eq!(plain.status.code(), Some(0));

    // What: the arm under test puts the entry that is not text first, so a lookup that reads the variable as text
    // loses every entry after it.
    // Why:  that is the shape the issue measured: the stand-in real tool is there and the shadow says it is not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const withBytes = startShadowWithPath(root, [], pathLedBy(root, aPathEntryThatIsNotText(root)))
    // ```
    let entry: OsString = a_path_entry_that_is_not_text(root.path());
    let path_with_the_entry: OsString = path_led_by(root.path(), &entry);
    let with_bytes: Output = start_shadow_with_path(root.path(), &[], &path_with_the_entry);

    assert_eq!(
        String::from_utf8_lossy(&with_bytes.stderr),
        String::from_utf8_lossy(&plain.stderr),
        "the run whose PATH holds an entry that is not text said something the run from a PATH of text did not"
    );
    assert_eq!(
        String::from_utf8_lossy(&with_bytes.stdout),
        String::from_utf8_lossy(&plain.stdout),
        "the real mpm behind an entry that is not text did not run as it runs from a PATH of text"
    );
    assert_eq!(
        with_bytes.status.code(),
        plain.status.code(),
        "the run whose PATH holds an entry that is not text ended with another status"
    );
}

/// No `PATH` at all is reported as the missing variable,
/// with the status a shell gives a program it cannot find,
/// and never as a list of directories that holds no `mpm`.
#[test]
fn an_unset_path_says_the_variable_is_missing() {
    let root = fixture_root();
    write_fake_mpm(&root.path().join("real"), STAND_IN);

    // What: the fixture reaches this state by removing the variable from the child's environment, not by emptying it.
    // Why:  an empty value and an absent one are different states, and the line has to tell them apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = startShadowWithoutPath(root, [])
    // ```
    let output: Output = start_shadow_without_path(root.path(), &[]);
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();

    assert_eq!(output.status.code(), Some(NOT_FOUND_EXIT_CODE), "{stderr}");
    assert!(
        stderr.contains("PATH is not set"),
        "the line for a PATH that is not set has to name the variable: {stderr}"
    );
    assert!(
        !stderr.contains("nothing named `mpm` is in any directory on PATH"),
        "a PATH that was not there is no list of directories, so the line may not name them: {stderr}"
    );
}

/// A `PATH` that is present and empty was read,
/// and holds one empty entry the lookup skips,
/// so the line names the directories rather than the variable.
#[test]
fn an_empty_path_is_read_and_holds_no_directory() {
    let root = fixture_root();
    write_fake_mpm(&root.path().join("real"), STAND_IN);

    // What: `OsStr::new("")` is an empty value, which is one empty entry rather than an absent variable.
    // Why:  the empty entry is the folder the run stands in, which the lookup skips on purpose,
    //       so this run reports a `PATH` it read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = startShadowWithPath(root, [], Buffer.from(''))
    // ```
    let output: Output = start_shadow_with_path(root.path(), &[], OsStr::new(""));
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();

    assert_eq!(output.status.code(), Some(NOT_FOUND_EXIT_CODE), "{stderr}");
    assert!(
        stderr.contains("nothing named `mpm` is in any directory on PATH"),
        "an empty PATH was read, so the line names what it holds none of: {stderr}"
    );
    assert!(!stderr.contains("PATH is not set"), "{stderr}");
}
