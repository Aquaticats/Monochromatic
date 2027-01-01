//! What:
//! The hidden names a killed removal left in the launcher folder,
//! and the repair that decides each of them.
//! Why:
//! A removal holds an entry under a hidden name,
//! `.⟨name⟩.⟨pid⟩.⟨attempt⟩.retired`,
//! for the length of one sequence of file system calls
//! (`super::super::taking_an_entry_aside` states every step and what a kill after it leaves),
//! and a kill between two of those calls leaves that name behind.
//! A name whose visible path still holds the same entry is one more name of a launcher that is there,
//! a name whose visible path is free holds the only name of an entry a kill was removing,
//! and a name a live process made belongs to a removal that is happening and is never touched.
//! So this pass removes either of the first two,
//! and only while it can prove which entry the name holds:
//!
//! - the visible name holds the same device,
//!   inode,
//!   size and content,
//!   so the hidden name is one more name of an entry that is there anyway,
//!   and unlinking it loses nothing;
//! - the hidden name's stem names a launcher,
//!   that launcher's own record is there and names a tool the lock on disk no longer declares,
//!   no launcher stands at the visible path,
//!   and the hidden name's bytes are a program rather than a record:
//!   the entry is the launcher this pass exists to retire;
//! - the hidden name's stem ends in `.launch`,
//!   its own bytes are a launch record of this scope naming a tool the lock on disk no longer declares,
//!   and no record stands at the visible path:
//!   the entry is a record this pass exists to retire.
//!
//! Everything else stays where it is and is named,
//! because nothing proves whose entry it holds,
//! and a file removed that was not the one judged is a loss:
//! a launcher a later install replaced leaves a leftover nothing can prove,
//! and a person reading the warning removes it by hand.
//! The lock on disk is read again before the first of these proofs,
//! which is the owner's answer of 2026-11-15 ("read again before each deletion"),
//! and a lock that cannot be read stops the repair with its own sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-leftovers-of-a-killed-run.ts
//! export function repairWhatAKillLeft(ctx: Context): { retired: string[]; warnings: string[] };
//! ```

/// Imports the collection the names the lock declares are held in.
use std::collections::BTreeSet;
/// Imports `fs` from `std`.
use std::fs;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the record read that is bounded.
use super::super::a_record_read_with_a_bound::the_text;
/// Imports `Context` from `super::super::context`.
use super::super::context::Context;
/// Imports the record of a launcher and the suffix its file name carries.
use super::super::launcher::{
    LaunchRecord,
    RECORD_SUFFIX,
    parse_record,
};
/// Imports the names the lock on disk declares.
use super::super::links_and_launchers::the_lock_as_it_stands_on_disk::the_names_it_declares;
/// Imports the judgement of an entry,
/// the question whether the process that made a hidden name is gone,
/// and the removal of one leftover.
use super::super::taking_an_entry_aside::{
    Judged,
    judge,
    leftover_of_a_killed_run,
    remove_the_leftover,
    the_process_that_made_it_is_gone,
};
/// Imports `file_name_text` from `super::super::util`.
use super::super::util::file_name_text;
/// Imports the bounds this phase reads launchers and records with.
use super::{
    THE_LAUNCHER_BYTES,
    THE_RECORD_BYTES,
};

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// What the repair did:
/// the leftovers it removed,
/// and the ones it left with the reason.
/// Why:
/// A leftover holding the only name of an entry is a file on the person's disk,
/// so the report says it went or why it stayed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Repair = { retired: string[]; warnings: string[] }
/// ```
#[derive(Debug, Default)]
pub(super) struct Repair {
    /// One sentence per leftover removed.
    pub(super) retired: Vec<String>,
    /// One sentence per leftover left where it is.
    pub(super) warnings: Vec<String>,
}

/// What:
/// Repairs the hidden names a killed removal left in the launcher folder.
/// Why:
/// The next pass is the one place that knows the name shape,
/// the judgement and the lock on disk,
/// and a leftover whose visible path is free is an entry nothing else would ever decide.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function repairWhatAKillLeft(ctx: Context): Repair
/// ```
pub(super) fn repair_what_a_kill_left(ctx: &Context) -> Repair {
    let mut repair: Repair = Repair::default();
    let leftovers: Vec<PathBuf> = the_leftovers_whose_maker_is_gone(ctx);
    if leftovers.is_empty() {
        return repair;
    }
    let declared: BTreeSet<String> = match the_names_it_declares(ctx) {
        Ok(names) => names,
        Err(why) => {
            repair.warnings.push(format!(
                "left every hidden name a killed run made, because {why}"
            ));
            return repair;
        }
    };
    for hidden in leftovers {
        let name: String = file_name_text(&hidden);
        let Some(leftover) = leftover_of_a_killed_run(&name) else {
            continue;
        };
        let judged: Judged = match judge(&hidden, THE_LAUNCHER_BYTES) {
            Ok(Some(found)) => found,
            Ok(None) => continue,
            Err(why) => {
                repair.warnings.push(format!(
                    "left {}, which a killed run made, because {why}",
                    shown_in_a_sentence(&hidden)
                ));
                continue;
            }
        };
        let visible: PathBuf = ctx.scope.launcher_dir.join(&leftover.stem);
        let proof: Option<String> = what_proves_it(
            ctx.scope,
            &declared,
            &judged,
            &hidden,
            &visible,
            &leftover.stem,
        );
        let Some(shown_proof) = proof else {
            repair.warnings.push(format!(
                "left {}, which a killed run made: nothing proves which entry it holds, so remove it yourself if it is stale",
                shown_in_a_sentence(&hidden)
            ));
            continue;
        };
        match remove_the_leftover(&hidden, &judged) {
            Ok(()) => repair.retired.push(format!(
                "removed {}, a hidden name a killed run left, because {}",
                shown_in_a_sentence(&hidden),
                shown_proof
            )),
            Err(why) => repair.warnings.push(format!(
                "cannot remove {}, a hidden name a killed run left: {why}",
                shown_in_a_sentence(&hidden)
            )),
        }
    }
    return repair;
}

/// The leftovers in the launcher folder whose maker is no longer running.
fn the_leftovers_whose_maker_is_gone(ctx: &Context) -> Vec<PathBuf> {
    let entries: fs::ReadDir = match fs::read_dir(&ctx.scope.launcher_dir) {
        Ok(found) => found,
        Err(_) => return Vec::new(),
    };
    let mut leftovers: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        let path: PathBuf = entry.path();
        let name: String = file_name_text(&path);
        let Some(leftover) = leftover_of_a_killed_run(&name) else {
            continue;
        };
        if !the_process_that_made_it_is_gone(leftover.pid) {
            continue;
        }
        leftovers.push(path);
    }
    return leftovers;
}

/// What:
/// The sentence saying what proves which entry a leftover holds,
/// or `None` when nothing does.
/// Why:
/// The three proofs are the whole permission this pass has to unlink a name whose visible path is free.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatProvesIt(scope, declared, judged, hidden, visible, stem): string | undefined
/// ```
fn what_proves_it(
    scope: &super::super::scope::Scope,
    declared: &BTreeSet<String>,
    judged: &Judged,
    hidden: &Path,
    visible: &Path,
    stem: &str,
) -> Option<String> {
    if let Ok(Some(standing)) = judge(visible, THE_LAUNCHER_BYTES)
        && standing == *judged
    {
        return Some(format!(
            "the entry at {} is the same one, so this is a second name of it",
            shown_in_a_sentence(visible)
        ));
    }
    let visible_is_there: bool = fs::symlink_metadata(visible).is_ok();
    if visible_is_there {
        return None;
    }
    let record_file: PathBuf = scope.launcher_dir.join(format!("{stem}{RECORD_SUFFIX}"));
    if !stem.ends_with(RECORD_SUFFIX)
        && let Some(record) = the_record_at(scope, &record_file)
        && !declared.contains(&record.tool_id)
        && !declared.contains(stem)
    {
        return Some(format!(
            "its record {} names {}, which the lock no longer declares, and no launcher stands at {}",
            shown_in_a_sentence(&record_file),
            record.tool_id,
            shown_in_a_sentence(visible)
        ));
    }
    if stem.ends_with(RECORD_SUFFIX)
        && let Some(record) = the_record_at(scope, hidden)
        && !declared.contains(&record.tool_id)
    {
        return Some(format!(
            "its own bytes are the record of {}, which the lock no longer declares, and no record stands at {}",
            record.tool_id,
            shown_in_a_sentence(visible)
        ));
    }
    return None;
}

/// The launch record at `file`,
/// or `None` when it is absent,
/// not one,
/// or another scope's.
fn the_record_at(
    scope: &super::super::scope::Scope,
    file: &Path,
) -> Option<LaunchRecord> {
    let text: String = match the_text(file, THE_RECORD_BYTES) {
        Ok(Some(found)) => found,
        _ => return None,
    };
    let record: LaunchRecord = parse_record(&text)?;
    if record.lock_file != scope.lock_file {
        return None;
    }
    return Some(record);
}
