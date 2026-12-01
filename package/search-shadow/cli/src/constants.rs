//! What:
//! Fixed values shared by the shadow modules:
//! the escape-hatch variable name,
//! the exit codes and the names of the shadowed tools.
//! Why:
//! One place to read and change them,
//! so no other file repeats a literal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // constants.ts
//! export const ALLOW_WIDE_VARIABLE = 'SEARCH_SHADOW_ALLOW_WIDE';
//! ```

/// What:
/// `pub const ALLOW_WIDE_VARIABLE: &str = "..."` is a public constant string slice
/// (`&str` is a borrowed read-only piece of text;
/// the sibling `String` is an owned growable text).
/// Why:
/// The environment variable name that lets one deliberate full walk through.
/// It is `&str` and not `String` because a constant is baked into the binary and never changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const ALLOW_WIDE_VARIABLE = 'SEARCH_SHADOW_ALLOW_WIDE';
/// ```
pub const ALLOW_WIDE_VARIABLE: &str = "SEARCH_SHADOW_ALLOW_WIDE";

/// What:
/// `pub const REFUSED_EXIT_CODE: i32 = 2;` is a public constant 32-bit signed integer
/// (the siblings are `u8` / `u32` / `i64`).
/// Why:
/// The exit code when the policy refuses a walk.
/// It is `i32` and not `u8` because `std::process::exit` takes an `i32`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const REFUSED_EXIT_CODE = 2;
/// ```
pub const REFUSED_EXIT_CODE: i32 = 2;

/// The exit code when the real tool is not on PATH (the shell convention for "command not found").
pub const NOT_FOUND_EXIT_CODE: i32 = 127;

/// The exit code when the real tool was found but could not be started (the shell convention).
pub const EXEC_FAILED_EXIT_CODE: i32 = 126;

/// What:
/// `pub const MAX_OUTPUT_BYTES: u64 = 8 * 1024 * 1024;` is the most of the real tool's bytes the shadow passes on for
/// one stream in one run,
/// 8,388,608 bytes of standard output and 8,388,608 bytes of standard error,
/// counted apart.
/// The siblings a reader might expect are `u32` (too narrow:
/// a byte count of a run that printed 4 GiB does not fit) and `usize` (a size of memory,
/// where this is a count of bytes on a pipe);
/// `u64` is the width of a file size (`std::fs::Metadata::len`),
/// which is what the numbers it is compared with are.
/// Why:
/// An `rg` over a tree that is not a repository printed 13,328,044,032 bytes into a 16 GiB tmpfs and filled it
/// (issue 3474),
/// and the owner answered its closing question "Cap its output" on 2026-11-10.
/// The same figure bounds standard error,
/// which the owner's answer of 2026-12-01 gave a pipe and a bound of its own,
/// so a file that receives both streams on one descriptor can still reach 16,777,216 bytes.
/// What the size rests on,
/// measured on this checkout at commit `92a989421f`
/// (run at 2026-11-30T18:56:06-05:00):
/// the largest honest search of the nine measured prints 5,147,943 bytes
/// (`rg -n 'import ' -g '*.ts' .`,
/// 43,839 lines),
/// and the largest listing is 2,628,040 bytes (`rg --files .`,
/// 32,420 files).
/// So a cap must be above 5,147,943 bytes or it cuts an honest answer,
/// and 8 MiB is the next whole power of two,
/// which leaves that search 63 percent of headroom
/// and is 1,589 times smaller than the 13,328,044,032-byte run it answers.
/// A search a person or an agent reads whole in one answer is far smaller still:
/// the agent harness stops a tool's output at 50,000 bytes or 2,000 lines,
/// whichever comes first (`@earendil-works/pi-coding-agent/docs/extensions.md`,
/// "The built-in limit is **50KB** (~10k tokens) and **2000 lines**"),
/// so the cap is 167 times what one answer holds.
/// The number is this round's pick and no record of the project decides it,
/// so the owner may veto it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const MAX_OUTPUT_BYTES = 8 * 1024 * 1024;
/// ```
pub const MAX_OUTPUT_BYTES: u64 = 8 * 1024 * 1024;

/// What:
/// `pub const CAPPED_EXIT_CODE: i32 = 124;` is the exit code of a run the cap stopped.
/// Why:
/// `timeout(1)` ends a command it stopped with 124,
/// and so does this repository's push cap,
/// so a script that branches on 124 reads both the same way.
/// It is not `REFUSED_EXIT_CODE` (2):
/// the walk was wanted and ran,
/// and only the text after the cap was dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const CAPPED_EXIT_CODE = 124;
/// ```
pub const CAPPED_EXIT_CODE: i32 = 124;

/// What:
/// `pub const OUTPUT_FAILED_EXIT_CODE: i32 = 1;` is the exit code of a run whose output could not be written
/// (a full disk,
/// an input/output error),
/// when the real tool itself reported success.
/// Why:
/// A shortened answer that passes for a complete one is the failure this crate exists to prevent,
/// and a script reads a failed run through this code.
/// A tool that failed on its own keeps its own code instead (see `run_capped`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const OUTPUT_FAILED_EXIT_CODE = 1;
/// ```
pub const OUTPUT_FAILED_EXIT_CODE: i32 = 1;

/// The exit code for a bad `search-shadow` command line.
pub const USAGE_EXIT_CODE: i32 = 2;

/// What:
/// `pub const SHADOWED_NAMES: &[&str] = &[...]` is the public list of tool names that get a shadow link:
/// the names the real tools use on PATH.
/// A link is made only for names whose real tool exists on this host,
/// so the list may name tools that are not installed
/// (for example `fdfind` is the Debian name of `fd`).
/// Why:
/// The `link` subcommand reads it.
/// The toolchain plan does not repeat it,
/// so adding a tool is one change here.
/// The groups are searchers
/// (`rg` / `grep` / `egrep` / `fgrep` / `ugrep` / `ug` / `ag` / `ack`),
/// finders (`find` / `fd` / `fdfind` / `bfs` / `tree`)
/// and whole-tree readers (`du` / `ncdu` / `tokei` / `cloc`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SHADOWED_NAMES: readonly string[] = ['rg', 'grep', 'egrep', /* ... */ 'cloc'];
/// ```
pub const SHADOWED_NAMES: &[&str] = &[
    "rg", "grep", "egrep", "fgrep", "ugrep", "ug", "ag", "ack", "find", "fd", "fdfind", "bfs",
    "tree", "du", "ncdu", "tokei", "cloc",
];
