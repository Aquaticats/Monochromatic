//! What:
//!  The command a step hands the top level to run next:
//!  its arguments and the environment it runs with.
//! Why:
//!  A part of the program that used to plan and run another invocation itself
//!  (the push of an integrated race,
//!  the finish of a stopped operation)
//!  now answers with this value,
//!  and the top level plans and runs it,
//!  so the program's one loop is the only place that runs a command
//!  (`doc/planning/cli-git-source-layout.md`,
//!  "Changes to how code is called").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type NextCommand = { arguments: string[]; environment: [string, string][] };
//! ```

/// What:
///  `OsString` is owned operating-system text of raw OS bytes
///  (its siblings are `String`,
///  which must be UTF-8,
///  and `&OsStr`,
///  which borrows text another value owns).
/// Why:
///  A Git argument is passed to the planner and then to Git exactly as the caller wrote it,
///  and a path or an option that is not UTF-8 must not be decoded on the way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.argv entries and process.env keys, byte-preserving.
/// ```
use std::ffi::OsString;

/// What:
///  One invocation for the top level to run:
///  the arguments after the program name,
///  and the complete environment it runs with.
///  `Vec<OsString>` is an owned list of owned operating-system strings;
///  `Vec<(OsString, OsString)>` is an owned list of name and value pairs.
/// Why:
///  The top level plans this with the same planner a typed command goes through,
///  so a command a part of the program hands up passes the same gates
///  as one a person typed,
///  and nothing of the part that handed it up decides how it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NextCommand = { arguments: string[]; environment: [string, string][] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct NextCommand {
    /// The arguments Git receives,
    /// global options included,
    /// as the part that handed them up built them.
    pub(crate) arguments: Vec<OsString>,
    /// The whole environment the command runs with,
    /// which is the caller's environment with whatever that part adds.
    pub(crate) environment: Vec<(OsString, OsString)>,
}
