//! What:
//! Reads the values Starship 1.28.0 shows for the Rust,
//! Python and Java tool versions:
//! `rust` selects the toolchain rustup would choose,
//! `python` tries three commands in order and reads the virtual environment,
//! and `java` chooses its launcher from `JAVA_HOME`.
//! Why:
//! These three built-ins need code beside their configuration entries because
//! one command and one output pattern cannot give what Starship shows
//! (doc/planning/bash-prompt-to-replace-starship-evidence/what-starship-prints-for-each-tool-version-and-from-what-2026-12-20.md).
//! Every command runs as a child its caller can end,
//! and a child ended early or failing gives no result.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `running_a_tool_command.rs`:
//!   starts a tool command as a child the caller can end and captures its output.
//! - `reading_a_small_file.rs`:
//!   reads a bounded text file without blocking on a named pipe.
//! - `guessing_the_host_triple.rs`:
//!   guesses this machine's Rust host triple when `settings.toml` names none.
//! - `reading_rustup_settings.rs`:
//!   finds the rustup home and reads rustup's `settings.toml`.
//! - `finding_the_rust_compiler.rs`:
//!   finds `rustc` on `PATH` and classifies a rustup proxy,
//!   an installed toolchain
//!   compiler,
//!   or another compiler.
//! - `choosing_the_rust_toolchain.rs`:
//!   selects the toolchain in rustup's precedence order and resolves its folder.
//! - `reading_the_rust_manual_page.rs`:
//!   reads an installed toolchain's `rustc(1)` header version.
//! - `asking_the_rust_compiler.rs`:
//!   runs rustc and rustup with Starship's precautions and parses their version output.
//! - `detecting_the_rust_compiler.rs`:
//!   picks the compiler's version source and caches its outcome and toolchain name.
//! - `reading_the_rust_version.rs`:
//!   returns Starship's three Rust format values for one prompt.
//! - `reading_the_python_version.rs`:
//!   returns the Python version and virtual environment name.
//! - `reading_the_java_version.rs`:
//!   returns the Java version from `$JAVA_HOME/bin/java` or `java`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './running_a_tool_command';
//! export * from './reading_a_small_file';
//! export * from './guessing_the_host_triple';
//! export * from './reading_rustup_settings';
//! export * from './finding_the_rust_compiler';
//! export * from './choosing_the_rust_toolchain';
//! export * from './reading_the_rust_manual_page';
//! export * from './asking_the_rust_compiler';
//! export * from './detecting_the_rust_compiler';
//! export * from './reading_the_rust_version';
//! export * from './reading_the_python_version';
//! export * from './reading_the_java_version';
//! ```

/// Starts a tool command as a child the caller can end and captures its output.
pub mod running_a_tool_command;

/// Reads a bounded text file without blocking on a named pipe.
pub(crate) mod reading_a_small_file;

/// Guesses this machine's Rust host triple when `settings.toml` names none.
pub mod guessing_the_host_triple;

/// Finds the rustup home and reads rustup's `settings.toml`.
pub mod reading_rustup_settings;

/// Finds `rustc` on `PATH` and classifies a rustup proxy,
/// a toolchain compiler,
/// or another compiler.
pub mod finding_the_rust_compiler;

/// Selects the rustup toolchain and resolves its installed folder.
pub mod choosing_the_rust_toolchain;

/// Reads an installed toolchain's `rustc(1)` manual page header version.
pub mod reading_the_rust_manual_page;

/// Runs rustc and rustup with Starship's precautions and parses their output.
pub mod asking_the_rust_compiler;

/// Detects the Rust compiler's version outcome and toolchain name.
pub mod detecting_the_rust_compiler;

/// Reads what Starship's Rust module shows.
pub mod reading_the_rust_version;

/// Reads what Starship's Python module shows.
pub mod reading_the_python_version;

/// Reads what Starship's Java module shows.
pub mod reading_the_java_version;
