//! What:
//! The rule "a shadow never starts a shadow,
//! of any version,
//! as its real program",
//! in parts:
//! an identity text that every shadow program carries inside its own file,
//! a check that reads that text from a candidate (through launcher records when the candidate is a launcher),
//! and an arrival marker in the environment that stops a shadow which a shadow started anyway.
//! Why:
//! A shadow sits first on `PATH` under the real tool's name.
//! Judging a candidate by its path or by this program's own path cannot tell another copy or another release of a shadow,
//! so two shadows at different paths chose each other as the real tool and replaced themselves with each other without end
//! (measured 2026-11-07,
//! `search-shadow` 0.2.2 against another copy:
//! about 105 starts per second under `strace`).
//! The owner's rule:
//! "We should never invoke ourselves recursively.
//! That's bad design."
//! What a file is does not depend on its path or its version:
//! every shadow carries the same identity text in a section of its own,
//! so a shadow skips such a candidate without starting it.
//! What no test of a file can recognize (a script that runs a shadow,
//! a launcher with no record) is stopped by the start itself:
//! a shadow marks the environment of the program it starts with its own process number and birth identity,
//! the name of the tool it looked up and the number of shadow starts its chain has made,
//! and a shadow that finds the mark left for its own process,
//! or for its direct parent,
//! was started by a shadow:
//! it stops when it runs under the name the mark holds,
//! or when the chain has made as many starts as one chain may,
//! and it runs the real tool when a script of the family handed it another name (GNU's `egrep` ends in `exec grep`).
//! Anything started further down (a script the real tool runs,
//! which may call the shadow again) has another process in between and passes,
//! and the count it carries is the one of the chain it inherited:
//! a chain that has made as many starts as one chain may stops there,
//! whoever the marker was written for,
//! which is what ends a ring a program the starter ran makes by running this shadow as a child of its own.
//!
//! `cargo-shadow`,
//! `pnpm-shadow` and `search-shadow` carry this rule once,
//! here,
//! in the order the parts depend on one another:
//! the identity text and the carried section (`identity_text.rs`),
//! the section reader (`elf_section.rs`),
//! the launcher records (`launcher_chain.rs`),
//! the arrival marker (`arrival_marker.rs`),
//! the checked start (`vetted_program.rs`),
//! and the stops that marker decides and the line each prints (`arrival_stops.rs`).
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `identity_text.rs`:
//!   the identity text,
//!   its section name,
//!   and the macro a shadow program invokes to carry its own.
//! - `elf_section.rs`:
//!   the reader for the ELF section that holds the identity text.
//! - `launcher_chain.rs`:
//!   the launcher records that lead from a candidate to the program it starts.
//! - `arrival_marker.rs`:
//!   the marker a shadow puts in the environment of the program it starts,
//!   and what it says.
//! - `start_name_root_folder.rs`:
//!   the root folder a start's own folder is made in,
//!   and the check that makes it this account's own.
//! - `start_name_directory.rs`:
//!   the path one start is given,
//!   whose last segment is the tool's own name.
//! - `arrival_stops.rs`:
//!   the stops that marker decides,
//!   and the line each one prints.
//! - `vetted_program.rs`:
//!   the program chosen as the real tool,
//!   opened and checked before it starts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // shadow-identity.ts
//! export function identityOfFile(file: FileHandle): string | undefined { /* the ELF section ".monochromatic_shadow_identity" */ }
//! export function shadowBehind(candidate: string): string | undefined { /* follow `.launch` records, then identityOfFile */ }
//! export function arrivalAtThisProcess(value: string | undefined): Arrival | undefined { /* pid + birth identity */ }
//! ```

// What:
// The whole crate exists only on Unix,
// where the ELF section reader and the `/proc` birth identity exist.
// Why:
// A Windows build carries no shadow of this rule;
// the crate still builds there as an empty library.
//
// In TS you'd write (pseudocode):
// ```ts
// if (process.platform === 'win32') { /* the module is empty */ }
// ```
#![cfg(unix)]

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Declares this test binary's own identity section,
/// so the tests of this crate carry the identity they read from the running program.
#[cfg(test)]
declare_shadow_identity!();

/// The fixture whose folder denies every search,
/// which a test of a using program reads and which no shipped start calls.
#[cfg(any(test, feature = "test-only-switches"))]
pub mod a_file_nothing_may_open;
/// The arrival marker that stops a shadow a shadow started.
mod arrival_marker;
/// The stops that marker decides,
/// and the line each one prints.
mod arrival_stops;
/// The reader for the ELF section that holds the identity text.
mod elf_section;
/// The identity text and what this program says it is.
mod identity_text;
/// The launcher records that lead from a candidate to the program it starts.
mod launcher_chain;
/// The path one start is given,
/// whose last segment is the tool's own name.
pub mod start_name_directory;
/// The root folder a start's own folder is made in,
/// and the check that makes it this account's own.
mod start_name_root_folder;
/// The program chosen as the real tool,
/// opened and checked before it starts.
mod vetted_program;

/// Re-exports the arrival marker,
/// what it says and the rule that reads it.
pub use self::arrival_marker::{
    ARRIVAL_EXIT_CODE,
    ARRIVAL_VARIABLE,
    Arrival,
    MAX_ARRIVAL_HOPS,
    StartMode,
    THE_DEEPEST_NESTING_MEASURED,
    THE_LONGEST_HONEST_CHAIN_MEASURED,
    arrival_in_this_environment,
    arrival_value,
    birth_in,
    mark_start,
    parse_arrival,
    process_birth,
};
/// Re-exports the stops a marker decides,
/// the line each prints,
/// and the list of programs that line names.
/// `unreadable_file_sentence` leaves the crate beside them for the same reason `path_text` does:
/// the shared unit tests hold the sentence a copy that cannot read its own file prints,
/// and a sentence reached only through a run of the line would be held only where such a copy can be built.
pub use self::arrival_stops::{
    ArrivalStop,
    arrival_at_this_process,
    arrival_handed_on_at_its_cap,
    arrival_line,
    arrival_stop,
    chain_at_its_cap,
    is_meant_for,
    name_text,
    path_text,
    programs_on_path,
    programs_text,
    unreadable_file_sentence,
};
/// Re-exports the reader for the identity section.
pub use self::elf_section::identity_of_open_file;
/// Re-exports the identity text's names and the helper the macro copies bytes with.
pub use self::identity_text::{
    IDENTITY_PREFIX,
    IDENTITY_SECTION,
    copy_into,
};
/// Re-exports the launcher record suffix,
/// the hop bound and the record follow.
pub use self::launcher_chain::{
    LAUNCH_RECORD_SUFFIX,
    MAX_LAUNCHER_HOPS,
    identity_of_open_file_unless_launcher,
    shadow_at,
    shadow_behind,
};
/// Re-exports the path one start is given,
/// which names the process after the tool and still starts the checked file.
pub use self::start_name_directory::StartName;
/// Re-exports the checked program,
/// the check,
/// and the reasons the check hands nothing back.
pub use self::vetted_program::{
    VetRefusal,
    Vetted,
    vet,
};

/// The unit tests of the identity,
/// the launcher-record follow,
/// the checked start and the arrival marker.
#[cfg(test)]
mod shadow_identity_tests;
