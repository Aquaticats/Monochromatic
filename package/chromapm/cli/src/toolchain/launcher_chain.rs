//! What:
//! The check that the launchers a launcher leads through never come back to it and never go in a circle.
//! Why:
//! A launcher replaces itself with the program its record names.
//! When that program is a launcher again (a record that names its own launcher,
//! or two records that name each other),
//! each one replaces itself with the other in the same process,
//! and nothing ever runs:
//! the owner's rule is "We should never invoke ourselves recursively",
//! and "nothing should ever wait forever or indefinitely".
//! A chain of launchers that ends at a program is fine (a launcher may name another launcher of a real program);
//! only a chain that revisits a launcher,
//! or runs past `MAX_LAUNCHER_CHAIN`,
//! is refused,
//! before anything is started.
//! The refusal names the command that repairs the scope the launcher belongs to,
//! which the caller hands in,
//! because a machine-global launcher's record is repaired by the machine-global install and no checkout owns it
//! (M-2 of the second-pass read of `0.2.7-alpha.31`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function chainProblem(own: string, program: string, repair: string): string | undefined
//! ```

/// Imports the file-system module that canonicalizes paths and reads launcher records.
use std::fs;
/// Imports the borrowed and owned path types of the programs and records that are followed.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the reader of a launcher record and the path where a record stands beside a launcher.
use super::launcher::{
    parse_record,
    record_path,
};

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// How many launchers in a row are followed before the chain counts as one that never reaches a program.
/// Delegated pick under the owner's rule that nothing waits without end (the same bound as the shadows' lookups,
/// `src/shadow_identity.rs`,
/// `MAX_LAUNCHER_HOPS`);
/// not a measurement.
pub const MAX_LAUNCHER_CHAIN: usize = 8;

/// What:
/// `pub fn chain_problem(own: &Path, program: &Path, repair: &str) -> Option<String>` is the reason a launcher must not start `program`,
/// when there is one.
/// Why:
/// It follows the records from `program` (a launcher is a program with a `.launch` record beside its resolved path) and compares every
/// resolved path with this launcher's own resolved path and with the paths already followed.
/// A program that does not resolve,
/// or a record that cannot be read,
/// ends the walk with no problem:
/// the start itself reports a missing program.
/// `repair` is the one command that writes the records of this launcher's own scope again,
/// already worded for that scope,
/// so the refusal never sends a person to an install their shell cannot run
/// (M-2 of the second-pass read of `0.2.7-alpha.31`).
pub fn chain_problem(
    own: &Path,
    program: &Path,
    repair: &str,
) -> Option<String> {
    return chain_problem_with(own, program, || return repair.to_owned());
}

/// What:
/// Check every link before building any instructions for a failed launch.
/// Why:
/// Most programs have no launch record of their own.
/// Only the error path needs to quote a repair command for this checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const problem = chainProblemWith(own, program, () => repairCommand(scope, lock));
/// ```
pub(super) fn chain_problem_with(
    own: &Path,
    program: &Path,
    repair_command: impl FnOnce() -> String,
) -> Option<String> {
    let own_resolved: PathBuf = match fs::canonicalize(own) {
        Ok(resolved) => resolved,
        Err(_) => own.to_path_buf(),
    };
    let mut followed: Vec<PathBuf> = Vec::new();
    let mut current: std::borrow::Cow<'_, Path> = std::borrow::Cow::Borrowed(program);
    for _hop in 0..=MAX_LAUNCHER_CHAIN {
        let Ok(resolved) = fs::canonicalize(&current) else {
            return None;
        };
        if resolved == own_resolved {
            let repair = repair_command();
            return Some(format!(
                "the launcher {} leads back to itself: the program its record names, directly or through other launchers, is this launcher. \
                 Nothing was started. Repair the record {} ({repair})",
                shown_in_a_sentence(&own_resolved),
                shown_in_a_sentence(&record_path(&own_resolved))
            ));
        }
        if followed.contains(&resolved) {
            let repair = repair_command();
            return Some(format!(
                "the launchers {} and {} lead in a circle: their records name each other, directly or through other launchers, and no program ever starts. \
                 Nothing was started. Repair the records ({repair})",
                shown_in_a_sentence(&own_resolved),
                shown_in_a_sentence(&resolved)
            ));
        }
        let Ok(text) = fs::read_to_string(record_path(&resolved)) else {
            return None;
        };
        let record = parse_record(&text)?;
        followed.push(resolved);
        current = std::borrow::Cow::Owned(record.real);
    }
    let repair = repair_command();
    return Some(format!(
        "the launcher {} leads through more than {MAX_LAUNCHER_CHAIN} launchers in a row without reaching a program. Nothing was started. \
         Repair the records ({repair})",
        shown_in_a_sentence(&own_resolved)
    ));
}

/// The unit tests of the launcher chain walk.
#[cfg(test)]
#[path = "launcher_chain_tests.rs"]
mod tests;
