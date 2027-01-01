//! What:
//! The additions a tool-version command's environment gets so a prompt never installs or waits for a person.
//! Why:
//! A command run while drawing a prompt must not change the user's machine or stop on the terminal.
//! The record names `RUSTUP_AUTO_INSTALL=0` as Starship's precaution for its Rust probe,
//! and this file keeps that and the other settings a command in a prompt needs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const PRECAUTIONS: [string, string][] = [['RUSTUP_AUTO_INSTALL', '0']];
//! ```

/// What:
/// The environment addition that stops `rustup` from installing a toolchain.
/// `&str` is a borrowed text slice in the program's data (sibling:
/// `String`,
/// which owns a growable copy);
/// the value is fixed for the whole program.
/// Why:
/// Starship sets `RUSTUP_AUTO_INSTALL=0` on every `rustc` and `rustup` call
/// (`src/modules/rust.rs:407`,
/// `src/modules/rust.rs:976`),
/// because a prompt must never download a toolchain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUSTUP_AUTO_INSTALL = 'RUSTUP_AUTO_INSTALL';
/// ```
pub const RUSTUP_AUTO_INSTALL_VARIABLE: &str = "RUSTUP_AUTO_INSTALL";

/// What:
/// The value that turns `rustup`'s automatic installation off.
/// Why:
/// It is the value Starship and the linter of this repository both set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUSTUP_AUTO_INSTALL_OFF = '0';
/// ```
pub const RUSTUP_AUTO_INSTALL_OFF: &str = "0";

/// What:
/// The precautions applied to every tool-version command this module starts.
/// `&[(&str, &str)]` is a borrowed fixed list of name-and-value pairs.
/// Why:
/// There is one list of precautions to read and to test,
/// so no command is started without them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRECAUTIONS: [string, string][] = [[RUSTUP_AUTO_INSTALL_VARIABLE, RUSTUP_AUTO_INSTALL_OFF]];
/// ```
pub const PRECAUTIONS: &[(&str, &str)] = &[(RUSTUP_AUTO_INSTALL_VARIABLE, RUSTUP_AUTO_INSTALL_OFF)];
