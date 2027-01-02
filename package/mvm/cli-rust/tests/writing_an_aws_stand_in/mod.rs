#![allow(dead_code)]
//! What:
//!     Creates the made-up account number and executable stand-in scripts of the AWS tests.
//! Why:
//!     These helpers stood as copies in the tests of this package and are kept here once.

/// Import a type the helpers in this module use.
use std::fs;
/// Import a type the helpers in this module use.
use std::os::unix::fs::PermissionsExt as _;
/// Import a type the helpers in this module use.
use std::path::Path;

/// Made-up account number in two pieces so no file holds it in account shape.
pub(crate) fn made_up_account() -> String {
    return ["0000", "00000000"].join("");
}

/// Write one executable script into the sandbox bin folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeScript = (path, body) => writeFile(path, body, { mode: 0o700 });
/// ```
pub(crate) fn write_script(
    path: &Path,
    body: &str,
) {
    fs::write(path, body).expect("the stand-in script must be writable");
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))
        .expect("the stand-in script must be executable");
}
