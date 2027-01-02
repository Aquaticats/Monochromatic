//! What a command needs on its machine,
//! read from its words and from the packages it names,
//! with the reason for each need.
//!
//! It replaces `run-commit-work-needs.ts`,
//! `run-commit-package-needs.ts`,
//! `run-commit-added-needs.ts`,
//! `run-commit-need-reasons.ts`,
//! `what-a-run-commit-machine-carries.ts` and `path-exists.ts`.
//! Piece 2 of the plan.
//! This folder only calculates:
//! the caller first probes the lock paths of `paths_of_the_lock_search` in order,
//! stops at the first that stands,
//! asks `lock_root_of` for that root,
//! then probes the package paths of `paths_the_needs_ask_about` under it
//! and hands every answer in (`WhatTheDiskAnswered`),
//! where an `absent` answer says today's `pathExists` answered false.
//! The filesystem helpers of those files (`pathExists`,
//! `isMissingPath`
//! and `isAbsentPathError`) stay with the caller,
//! who owns the disk.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `words_of_a_command.rs`:
//!   one command line's word tokens and package folder paths.
//! - `what_the_disk_answered.rs`:
//!   what stands at each probed path,
//!   handed in by the caller.
//! - `tool_words.rs`:
//!   the tool names whose command asks for a preparation.
//! - `what_a_package_folder_holds.rs`:
//!   one package folder's manifests,
//!   tasks and Android files.
//! - `need_reasons.rs`:
//!   the `--needs` names,
//!   the reason lists,
//!   the refusal,
//!   and the token and marker readers.
//! - `lock_root.rs`:
//!   the worktree root holding `chromapm.lock.json`.
//! - `need_probe_paths.rs`:
//!   every path the calculation asks about,
//!   for the caller to probe.
//! - `added_needs.rs`:
//!   what `--needs` adds on top of what the words asked for.
//! - `run_commit_needs.rs`:
//!   what one command needs prepared,
//!   with its lock root and reasons.
//! - `machine_carries.rs`:
//!   the line that says what the machine will carry for the command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts: export * from './run-commit-work-needs.ts';
//! ```

/// What:
///     A command line read as words and package folder paths.
/// Why:
///     Tool names and package folders decide what a machine carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // wordTokensOf and packagePathsOf
/// ```
mod words_of_a_command;

/// What:
///     What the caller found at each probed path.
/// Why:
///     This folder only calculates and never touches a file itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // pathExists and readFile, as handed-in answers
/// ```
pub mod what_the_disk_answered;

/// What:
///     The tool names whose command asks for a preparation.
/// Why:
///     The same words must ask for the same preparation as today.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // C_COMPILER_WORDS and the sibling word lists
/// ```
mod tool_words;

/// What:
///     What one named package folder holds:
///     manifests,
///     workspace tasks and Android files.
/// Why:
///     That decides what the folder asks for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // packageKindOf and packageNeedsAndroidSdk
/// ```
mod what_a_package_folder_holds;

/// What:
///     The `--needs` names,
///     reason lists,
///     refusal and token/marker readers.
/// Why:
///     Reasons keep their order and an unknown name is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // run-commit-need-reasons.ts
/// ```
pub mod need_reasons;

/// What:
///     The worktree root holding the toolchain lock.
/// Why:
///     The needs are read against that root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // lockRootOf
/// ```
pub mod lock_root;

/// What:
///     Every path the calculation asks about.
/// Why:
///     The caller probes exactly these and hands the answers in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the file probes, collected into one list
/// ```
pub mod need_probe_paths;

/// What:
///     What `--needs` adds on top of the words.
/// Why:
///     A named need asks for the same preparation as a word does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // applyAddedNeeds
/// ```
mod added_needs;

/// What:
///     What one command needs prepared,
///     with lock root and reasons.
/// Why:
///     The plan reads those flags and reasons.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // runCommitNeedsOf
/// ```
pub mod run_commit_needs;

/// What:
///     The line that says what the machine will carry.
/// Why:
///     The person reads it before a machine is rented.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // linesOfMachineCarries
/// ```
pub mod machine_carries;

/// What:
///     The answer at each probed path.
/// Why:
///     The caller hands what it found at the paths in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // WhatStandsAtAPath and WhatTheDiskAnswered
/// ```
pub use what_the_disk_answered::{
    WhatStandsAtAPath,
    WhatTheDiskAnswered,
};

/// What:
///     The reasons collected for each thing a machine carries,
///     and the refusal of an unknown `--needs` value.
/// Why:
///     The plan carries both names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // RunCommitNeedReasons and unknownNeedError's Error
/// ```
pub use need_reasons::{
    NeedReasons,
    UnknownNeed,
};

/// What:
///     The worktree root holding the toolchain lock and its lock file name.
/// Why:
///     The caller probes for that file at each ancestor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // lockRootOf and TOOLCHAIN_LOCK_FILE_NAME
/// ```
pub use lock_root::{
    TOOLCHAIN_LOCK_FILE_NAME,
    lock_root_of,
};

/// What:
///     The lock paths the lock search asks about,
///     nearest folder first,
///     and every package path the calculation asks about under a found lock root.
/// Why:
///     The caller probes the lock paths first,
///     stops at the first that stands,
///     and only then probes the package paths under that root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // pathsTheNeedsAskAbout
/// ```
pub use need_probe_paths::{
    paths_of_the_lock_search,
    paths_the_needs_ask_about,
};

/// What:
///     What one command needs prepared,
///     with its lock root and reasons.
/// Why:
///     The plan reads those flags and reasons.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // RunCommitNeeds and runCommitNeedsOf
/// ```
pub use run_commit_needs::{
    RunCommitNeeds,
    run_commit_needs_of,
};

/// What:
///     The line that says what the machine will carry.
/// Why:
///     The plan prints it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // linesOfMachineCarries
/// ```
pub use machine_carries::lines_of_machine_carries;
