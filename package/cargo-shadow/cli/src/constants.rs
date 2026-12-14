//! What:
//! The fixed values of the shadow:
//! the name it answers to,
//! the file that marks a catalog repository,
//! the directories
//! it never enters,
//! the text every warning begins with,
//! and the exit codes it uses when it cannot run cargo.
//! Why:
//! One place names each value,
//! so the code and the tests read the same constant instead of repeating a literal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // constants.ts
//! export const SHADOWED_NAME = 'cargo';
//! ```

/// What:
/// `pub const SHADOWED_NAME: &str = "cargo";` is a constant text value.
/// `&str` is a borrowed string slice (sibling:
/// `String`,
/// the owned growable one).
/// Constants live for the whole program,
/// so a borrowed slice is enough.
/// Why:
/// The binary started under this name runs in shadow mode;
/// the PATH search looks for this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SHADOWED_NAME = 'cargo';
/// ```
pub const SHADOWED_NAME: &str = "cargo";

/// The name of the binary itself.
/// Cargo runs any `cargo-<name>` executable on PATH as `cargo <name>`,
/// so this one
/// also answers to `cargo shadow <command>`.
pub const OWN_NAME: &str = "cargo-shadow";

/// The word cargo passes as the first argument when it runs `cargo-shadow` as the subcommand `cargo shadow`.
pub const PLUGIN_WORD: &str = "shadow";

/// The file whose presence marks the root of a repository that uses the Rust dependency catalog.
pub const CATALOG_MARKER: &str = "rust-catalog.toml";

/// The manifest file name of a Cargo package or workspace.
pub const MANIFEST_NAME: &str = "Cargo.toml";

/// The lockfile name in each crate root.
pub const LOCKFILE_NAME: &str = "Cargo.lock";

/// The crate dir of a crate whose folder is the catalog root:
/// `.`,
/// the folder a person opens the catalog root as.
/// Why:
/// That crate root's relative path is the empty text,
/// and the crate dir is a folder a line names and the stamps and the journal are filed under,
/// so the catalog root itself is spelled `.` and never as nothing and never with a leading `/`.
pub const CATALOG_ROOT_CRATE_DIR: &str = ".";

/// What:
/// `pub const TOOLCHAIN_LOCK_NAME: &str = "chromapm.lock.json";` is the name of the file that pins the toolchains a checkout
/// builds with,
/// at the checkout's root.
/// `&str` is a borrowed text slice (sibling:
/// `String`,
/// the owned growable one),
/// and a constant lives for the whole program,
/// so the borrowed form is the whole value.
/// Why:
/// `chromapm` writes this one name and nothing else,
/// so a file of any other name pins nothing and is never read:
/// a lock this pass read under a name nothing writes could keep a toolchain on the strength of a file no install made.
/// The name is typed once here and every read of it names this constant,
/// so no second spelling can drift from the one the installer writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOOLCHAIN_LOCK_NAME = 'chromapm.lock.json';
/// ```
pub const TOOLCHAIN_LOCK_NAME: &str = "chromapm.lock.json";

/// What:
/// `pub const TOOLCHAIN_ENVIRONMENT_NAME: &str = "chromapm.env.json";` is the name of the generated environment record,
/// inside a checkout's `.cache` folder.
/// `&str` is a borrowed text slice for the reason the lock name is one.
/// Why:
/// The install writes this one name,
/// and the record names the toolchain the checkout's own builds run under,
/// so a record of any other name names no toolchain this pass keeps:
/// the `.cache` folder also holds records of other tools,
/// and one of those is not this repository's pin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOOLCHAIN_ENVIRONMENT_NAME = 'chromapm.env.json';
/// ```
pub const TOOLCHAIN_ENVIRONMENT_NAME: &str = "chromapm.env.json";

/// Directory names the walks never enter.
pub const SKIPPED_DIRECTORIES: [&str; 3] = [".git", "node_modules", "target"];

/// The shell convention for "found but could not start".
pub const EXEC_FAILED_EXIT_CODE: i32 = 126;

/// The shell convention for "command not found".
pub const NOT_FOUND_EXIT_CODE: i32 = 127;

/// The exit code of a refused or failed install step.
pub const INSTALL_FAILED_EXIT_CODE: i32 = 1;

/// The environment variable that names the per-user runtime directory,
/// where the notice handshake leaves its marker files.
pub const RUNTIME_DIR_VARIABLE: &str = "XDG_RUNTIME_DIR";

/// What:
/// `pub const PATH_VARIABLE: &str = "PATH";` is the name of the environment variable that holds the list
/// of folders a program is looked for in.
/// `&str` is a borrowed text slice (sibling:
/// `String`,
/// the owned growable one);
/// a constant lives for the whole program,
/// so the borrowed form is enough.
/// Why:
/// The name is typed here once and every read of the list names this constant,
/// so no second spelling of the variable can drift from the one the shadow reads.
/// The guard `src/path_read_as_text_guard_tests.rs` fails on a text read of the variable anywhere in the crate's
/// shipped code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const PATH_VARIABLE = 'PATH';
/// ```
pub const PATH_VARIABLE: &str = "PATH";

/// The start of the name of a notice marker;
/// the process id of the instance the marker is for follows it.
pub const NOTICE_MARKER_PREFIX: &str = "cargo-shadow-notice-";

/// A child killed by signal `n` exits as `128 + n` in a shell,
/// and the shadow reports it the same way.
pub const SIGNAL_EXIT_CODE_OFFSET: i32 = 128;

/// What:
/// `pub(crate) const WARNING_LEAD: &str = "cargo-shadow: warning: ";` is the text this program writes in front of every warning
/// it prints:
/// the program's own name,
/// the word that marks the line as a warning,
/// and the space between that word and the sentence.
/// `&str` is a borrowed string slice;
/// its sibling `String` is the owned growable one,
/// and a constant lives for the whole program,
/// so a borrowed slice is enough.
/// Why:
/// Every place in this crate that prints a warning writes this constant in front of its own sentence,
/// so the words a person reads and the words a control looks for are one text that cannot drift apart.
/// `src/one_warning_lead_tests.rs` reads this definition and fails when any other line of the crate spells the words again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const WARNING_LEAD = 'cargo-shadow: warning: ';
/// ```
pub(crate) const WARNING_LEAD: &str = "cargo-shadow: warning: ";
