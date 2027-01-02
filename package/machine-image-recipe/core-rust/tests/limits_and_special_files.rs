//! What:
//!     Tests for the size bound and for folder entries a recipe may not hold.
//! Why:
//!     A recipe past what a machine can be sent and a special file are both refused.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // limits-and-special-files.unit.test.ts
//! describe('recipe bounds', () => { ... });
//! ```

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

mod support;

use monochromatic_machine_image_recipe::{
    MAX_RECIPE_BYTES,
    read_recipe,
};
use std::fs::{
    self,
    File,
};
use support::{
    LINUX_SCRIPT,
    folder_recipe,
    refusal_text,
    scratch,
    write_file,
};

/// What:
///     A file past the bound is refused naming the file and the bound.
/// Why:
///     A folder of a gigabyte is refused rather than read whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses a recipe larger than the sent-message bound', () => { ... });
/// ```
#[test]
fn refuses_a_recipe_larger_than_the_sent_message_bound() {
    let scratch = scratch();
    let oversized = scratch.path().join("huge.sh");
    let file = File::create(oversized.as_path()).expect("make the oversized file");
    let length = u64::try_from(MAX_RECIPE_BYTES).expect("the bound fits in u64") + 1;
    file.set_len(length)
        .expect("grow the oversized file sparsely");
    drop(file);
    let text = refusal_text(read_recipe(oversized.as_path(), "good", None));
    assert!(
        text.contains("huge.sh"),
        "sentence did not name the file: {text}"
    );
    assert!(
        text.contains(MAX_RECIPE_BYTES.to_string().as_str()),
        "sentence did not name the bound: {text}"
    );
    let folder = scratch.path().join("big-folder");
    folder_recipe(
        folder.as_path(),
        "{\"ubuntu\": {\"base\": \"ubuntu\", \"script\": \"linux.sh\"}}",
        &[("linux.sh", LINUX_SCRIPT)],
    );
    let extra = folder.join("assets/blob.bin");
    fs::create_dir_all(folder.join("assets").as_path()).expect("make fixture folder");
    let file = File::create(extra.as_path()).expect("make the extra file");
    file.set_len(length).expect("grow the extra file sparsely");
    drop(file);
    let text = refusal_text(read_recipe(folder.as_path(), "good", None));
    assert!(
        text.contains("blob.bin"),
        "sentence did not name the file: {text}"
    );
    assert!(
        text.contains(MAX_RECIPE_BYTES.to_string().as_str()),
        "sentence did not name the bound: {text}"
    );
}

/// What:
///     A folder entry that is not a regular file or folder is refused naming it.
/// Why:
///     Only regular files and folders can be copied into a guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses a Unix socket inside the recipe folder', () => { ... });
/// ```
#[cfg(unix)]
#[test]
fn refuses_a_unix_socket_inside_the_recipe_folder() {
    use std::os::unix::net::UnixListener;
    let scratch = scratch();
    let folder = scratch.path().join("socket-folder");
    folder_recipe(
        folder.as_path(),
        "{\"ubuntu\": {\"base\": \"ubuntu\", \"script\": \"linux.sh\"}}",
        &[("linux.sh", LINUX_SCRIPT)],
    );
    let socket_path = folder.join("ipc.sock");
    let listener = UnixListener::bind(socket_path.as_path()).expect("make a Unix socket file");
    let text = refusal_text(read_recipe(folder.as_path(), "good", None));
    drop(listener);
    assert!(
        text.contains("ipc.sock"),
        "sentence did not name the socket: {text}"
    );
    assert!(
        text.contains("regular file"),
        "sentence did not say what kind is allowed: {text}"
    );
}

/// What:
///     A folder entry whose name is not UTF-8 is refused naming it.
/// Why:
///     A relative path in `recipe.json` and the digest are UTF-8 text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('refuses a file name that is not UTF-8', () => { ... });
/// ```
#[cfg(unix)]
#[test]
fn refuses_a_file_name_that_is_not_utf8() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let scratch = scratch();
    let folder = scratch.path().join("bad-name");
    folder_recipe(
        folder.as_path(),
        "{\"ubuntu\": {\"base\": \"ubuntu\", \"script\": \"linux.sh\"}}",
        &[("linux.sh", LINUX_SCRIPT)],
    );
    let bad_name = OsStr::from_bytes(b"bad-\xff-name");
    let bad_path = folder.join(bad_name);
    write_file(bad_path.as_path(), b"data");
    let text = refusal_text(read_recipe(folder.as_path(), "good", None));
    assert!(
        text.contains("bad-"),
        "sentence did not name the file: {text}"
    );
    assert!(text.contains("UTF-8"), "sentence did not say UTF-8: {text}");
}

/// What:
///     The bound comes from the message bound the connection crate holds.
/// Why:
///     A recipe travels to a machine as what the server sends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('takes its bound from the connection message bound', () => { ... });
/// ```
#[test]
fn takes_its_bound_from_the_connection_message_bound() {
    assert_eq!(
        MAX_RECIPE_BYTES,
        connection_between_a_client_and_its_server::messages::MAX_MESSAGE_BYTES
    );
}
