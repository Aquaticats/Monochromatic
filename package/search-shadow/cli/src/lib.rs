//! What:
//! The crate root:
//! it lists the submodules of the `search-shadow` library.
//! The library holds all the logic (policy / PATH lookup / launching / linking).
//! `main.rs` only decides which mode to start.
//! Why:
//! Keeping the logic in a library lets the unit tests call it without starting a process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts
//! export * from './cli.ts';
//! export * from './constants.ts';
//! // ...one line per module...
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
/// `pub mod cli;` declares a public submodule named `cli` whose code is in `src/cli.rs`.
/// `pub` makes it visible to code outside the crate
/// (here `main.rs` and the integration tests).
/// Why:
/// `main.rs` calls into it for the `search-shadow` command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './cli.ts';
/// ```
pub mod cli;

/// The line and section a shadowed tool adds after its own `--version` and `--help` output.
pub mod announce;

/// The rewrite that lets a walk following links read each file once and end instead of going round a link circle.
pub mod follow_links;

/// The shell's exit code for a child process that ended:
/// its own code,
/// or `128 + signal` when a signal ended it.
/// Both features that run the real tool as a child report through it.
pub mod child_exit;

/// The fixed values:
/// the escape-hatch variable,
/// the exit codes and the shadowed names.
pub mod constants;

/// The name the program was started under,
/// which picks between shadow mode and the command-line tool.
pub mod invoked_name;

/// The one place that replaces the running process with the real tool.
pub mod launch;

/// The `link` subcommand:
/// creating the symlinks named `rg` / `grep` / `find` and so on.
pub mod link;

/// What:
/// The question the shadow asks before it replaces itself with the real tool:
/// the record every refusal rule reads (`Invocation`),
/// and the rule that picks which tool's policy answers it (`refusal_for`).
/// Why:
/// The rules themselves are one file each,
/// and this one chooses between them,
/// so no caller picks a tool family on its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './policy.ts';
/// ```
pub mod policy;

/// What:
/// The reader of one ripgrep invocation:
/// which words ripgrep parses at all,
/// and what those words say about the walk.
/// Why:
/// Three refusals decide on that one reading,
/// so none of them can disagree with another about what a command line says.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './walk-reader.ts';
/// ```
pub mod walk_reader;

/// What:
/// The three ripgrep invocations this crate refuses,
/// and the line each one prints.
/// Why:
/// `rg -r` rewrites every match instead of listing files,
/// a pipe beside a search path is dropped,
/// and a repository-wide unrestricted walk stalls the disk for every session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './rg-refusal.ts';
/// ```
pub mod rg_refusal;

/// What:
/// The parts of a ripgrep walk that a flag can widen,
/// and the reading that turns the walk reader's switches into the list of them.
/// Why:
/// `walk_reader.rs` writes one switch per part,
/// and this file says what those switches mean,
/// which is the reading the table under `tests/widening_flag_pairs/` holds against the real tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './walk-part.ts';
/// ```
pub mod walk_part;

/// What:
/// `pub mod rg_flags;` declares the module holding ripgrep's own flag vocabulary:
/// which long flags and which one-letter flags exist,
/// which take a value,
/// and which widen a walk.
/// Why:
/// The refusals read an argument list,
/// and a word they cannot place makes the count of search paths a guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './rg-flags.ts';
/// ```
pub mod rg_flags;

/// The ripgrep configuration file a `RIPGREP_CONFIG_PATH` value names:
/// whether ripgrep reads one,
/// the words it prepends when the shadow can read it too,
/// and the case the shadow cannot read.
pub mod rg_config;

/// The refusal rule for a recursive `grep` from a repository root,
/// the home directory or `/`.
pub mod policy_grep;

/// The refusal rule for a `find` or `bfs` walk from those places without a small `-maxdepth`.
pub mod policy_find;

/// The cap on how much of each of the real tool's two streams the shadow passes on:
/// it stops a tool whose standard output or standard error prints past the cap,
/// and says which stream it was.
pub mod output_cap;

/// One of the crate's `unsafe` calls:
/// lowering the process's disk priority.
pub mod priority;

/// What a tool's standard input is attached to:
/// nothing,
/// a file,
/// a pipe or a socket.
pub mod stdin_kind;

/// Where a tree walk would start:
/// a repository root,
/// the home directory,
/// `/` or something bounded.
pub mod walk_target;

/// The PATH lookup that finds the real tool while skipping the shadow itself.
pub mod real_binary;

/// The system call that replaces this process with the real tool,
/// with no shell in between.
pub mod exec_directly;

/// The interpreter a program's own file names:
/// a script's `#!` program,
/// or a compiled program's dynamic linker.
pub mod named_interpreter;

/// Writing a path so that a byte which is not valid text still appears in the parts.
pub mod readable_path;

/// What a refused start gives its callers:
/// the parts the shadow prints,
/// and the reason they describe.
pub mod refused_start;

/// The rule that a shadow never starts a shadow:
/// the identity every shadow carries,
/// the check of a candidate,
/// and the arrival marker.
pub use monochromatic_no_shadow_starts_a_shadow as shadow_identity;

/// Declares this program's own identity text in its ELF section,
/// so another shadow skips it and its marker names this program.
monochromatic_no_shadow_starts_a_shadow::declare_shadow_identity!();

/// What:
/// Answers a summarized `du` total for a folder that is a file system's root or holds one below it
/// from the file system's used bytes instead of a walk.
/// Why:
/// The shared build folder is a file system of its own,
/// and walking it held two runs for twenty minutes or more.
pub mod du_total;

/// The shadow mode:
/// policy check,
/// then lookup,
/// then launch.
pub mod shim;

/// What:
/// `#[cfg(test)] mod real_binary_tests;` declares a submodule that exists only when compiling tests.
/// `#[cfg(test)]` is an attribute (a compiler instruction attached to the next line)
/// meaning "include this only in test builds".
/// The code is in `src/real_binary_tests.rs`.
/// Why:
/// The tests stay in their own file,
/// out of the production module,
/// and cost nothing in release builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // real-binary.unit.test.ts sits beside real-binary.ts and is excluded from the build output.
/// ```
#[cfg(test)]
mod real_binary_tests;

/// The unit tests of the version and help announcements.
#[cfg(test)]
mod announce_tests;

/// The unit tests of the invocation-name reader.
#[cfg(test)]
mod invoked_name_tests;

/// The unit tests of the policy module.
#[cfg(test)]
mod policy_tests;

/// What:
/// The test that holds the walk reader against what the real ripgrep walked for every widening flag alone and for
/// every ordered pair of two of them.
/// Why:
/// The table it reads was measured by another program,
/// so the reading is checked against ripgrep rather than against a second copy of the same understanding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './widening-flag-pair.test.ts';
/// ```
#[cfg(test)]
mod widening_flag_pair_tests;

/// The unit tests of the writer of a path that holds a byte which is not valid text.
#[cfg(test)]
mod readable_path_tests;

/// The unit tests of the link module.
#[cfg(test)]
mod link_tests;

/// The unit tests of the walk-target classifier.
#[cfg(test)]
mod walk_target_tests;

/// The unit tests of the grep and find refusal rules.
#[cfg(test)]
mod policy_walk_tests;

/// The unit tests of what a refused start prints and hands on.
#[cfg(test)]
mod refused_start_tests;

/// Scratch directories for the unit tests,
/// placed beside the build output.
#[cfg(test)]
mod test_scratch;
