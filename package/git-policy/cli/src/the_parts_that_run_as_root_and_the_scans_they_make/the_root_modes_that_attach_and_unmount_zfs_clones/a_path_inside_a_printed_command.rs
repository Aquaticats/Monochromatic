//! What:
//!  A path as the one word a shell reads back,
//!  for a command this program prints for a person to paste.
//! Why:
//!  A path from a file or a mount table can hold a space,
//!  a quote,
//!  a `$`,
//!  a `;` or a byte that is not UTF-8,
//!  and a command that printed one bare reaches the program as several words,
//!  as another word the shell expanded,
//!  or as a second command (`SPEC.md`,
//!  "Messages as printed").
//!  This decides no spelling of its own:
//!  it takes the path's bytes to the crate's one owner of that spelling,
//!  `monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command`.
//!  It is here because a folder that prints one of the wrapper's own root modes may not name the quoter's folder
//!  (`rust/folder-uses-links`),
//!  and this is the shared building block those folders may name instead.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const word = shellQuote({ value: path.asEncodedBytes() });
//! ```

use std::path::Path;

/// What:
///  `as_a_shell_word(path)` is the path's own bytes,
///  quoted so bash,
///  zsh,
///  ksh and fish read them back as one word with exactly those bytes.
/// Why:
///  a command a person pastes is read by a shell,
///  so the printed operand has to be a word a shell hands over whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function asAShellWord(path: Path): string;
/// ```
pub(crate) fn as_a_shell_word(path: &Path) -> String {
    // What: the path's bytes as the filesystem holds them, which is what the quoter reads.
    // Why:  `display()` would replace a byte that is not UTF-8 with U+FFFD, which is another path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes: Buffer = Buffer.from(path.asEncodedBytes());
    // ```
    let bytes: &[u8] = path.as_os_str().as_encoded_bytes();
    return monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(bytes);
}
