//! What:
//! The retirement of a launcher,
//! its launch record and the links that reach it,
//! once the lock no longer declares the tool they belong to.
//! Why:
//! An `install` whose lock drops a tool used to leave the tool's launcher,
//! its record and its postinstall link behind (issue 6431):
//! the link kept a name early on `PATH` that ran a tool the plan had stopped declaring,
//! and a launcher nothing points at is a copy of this program nobody will ever start.
//! The lock only says what is declared now,
//! so the launcher's own record is the only memory that the file is this tool's,
//! and the record of postinstall links is what says which links a killed install may have left.
//!
//! The order of one retirement is the order of what proves what:
//! first the links that reach the launcher,
//! because a launcher behind a link is still reached;
//! then the launcher,
//! whose place in the launcher folder frees the name;
//! and then the record,
//! which is the only proof that the file was a launcher and is removed last for exactly that reason.
//! A kill between any two leaves the proofs of the later steps in place,
//! and the next install decides the same entries again.
//!
//! A launcher is retired only when all of these hold:
//! a record beside it parses and names this scope's lock file (so it is this checkout's launcher);
//! neither the tool it names nor the name it stands under is declared by the lock read from disk at that
//! instant (so a run that published a lock in between keeps what it declared);
//! no link that reaches it is declared,
//! and every link that reached it is gone;
//! and the entry removed is the entry judged (`super::super::taking_an_entry_aside`).
//! A record that cannot be read retires nothing at all:
//! an entry of the postinstall record this tool cannot validate may name a link that still reaches a launcher,
//! and a launcher retired past such a link leaves it pointing at nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-stale-launchers.ts
//! export function retireTheStaleLaunchers(ctx: Context): { retiredLinks: string[]; retired: string[]; warnings: string[] };
//! ```

/// Imports the two collections the answers are held in.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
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
/// Imports the read of the record of postinstall links.
use super::super::postinstall_links::{
    read_record,
    record_file,
};
/// Imports the judgement of an entry and its removal.
use super::super::taking_an_entry_aside::{
    Judged,
    Removal,
    judge,
    remove_if_still_the_judged_entry,
};
/// Imports `file_name_text` from `super::super::util`.
use super::super::util::file_name_text;
/// Imports the instant a control stands in,
/// which a shipped build answers with nothing.
use super::a_control_holds_the_instant_before_the_lock_is_asked::reached_the_instant_before_the_lock_is_asked;
/// Imports the repair of the hidden names a kill left.
use super::the_leftovers_of_a_killed_run::repair_what_a_kill_left;
/// Imports the links that reach a launcher the lock no longer declares.
use super::the_links_that_reach_a_launcher::remove_the_links_that_reach_an_undeclared_launcher;
/// Imports the names the lock's rows declare,
/// and the question a removal asks the lock on disk.
use super::the_lock_as_it_stands_on_disk::{
    names_the_rows_declare,
    nothing_declares,
};
/// Imports the bounds this phase reads launchers and records with.
use super::{
    THE_LAUNCHER_BYTES,
    THE_RECORD_BYTES,
};

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// What the retirement did:
/// the links and the launchers and records it retired,
/// and what it left with the reason.
/// Why:
/// The postinstall links this pass removes belong in the report's list of retired links,
/// and a launcher or record it left is a file on the person's disk the report has to explain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Retirement = { retiredLinks: string[]; retired: string[]; warnings: string[] }
/// ```
#[derive(Debug, Default, Eq, PartialEq)]
pub(crate) struct Retirement {
    /// One sentence per postinstall link the links' scan removed.
    pub(crate) retired_links: Vec<String>,
    /// One sentence per launcher and per record retired.
    pub(crate) retired: Vec<String>,
    /// One sentence per entry left where it is.
    pub(crate) warnings: Vec<String>,
}

/// What:
/// Retires every launcher,
/// launch record and postinstall link of a tool the lock no longer declares,
/// in the scope `ctx` names.
/// Why:
/// This is the one entry `install` calls,
/// and every refusal inside it leaves the entry it could not prove where it is and says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function retireTheStaleLaunchers(ctx: Context): Retirement
/// ```
pub(crate) fn retire_the_stale_launchers(ctx: &Context) -> Retirement {
    let mut notices: Retirement = Retirement::default();
    let declared: BTreeSet<String> = names_the_rows_declare(ctx.tools);
    let Some(recorded) = the_record_of_postinstall_links(ctx, &mut notices) else {
        return notices;
    };
    let repair = repair_what_a_kill_left(ctx);
    notices.retired.extend(repair.retired);
    notices.warnings.extend(repair.warnings);
    let swept = remove_the_links_that_reach_an_undeclared_launcher(ctx, &declared, &recorded);
    notices.retired_links.extend(swept.retired);
    notices.warnings.extend(swept.warnings);
    retire_the_launchers(ctx, &declared, &swept.kept, &mut notices);
    return notices;
}

/// What:
/// The links the record of postinstall links names,
/// or `None` when that record cannot be trusted,
/// with the sentence saying why.
/// Why:
/// An entry of the record this tool cannot validate may name the link that still reaches a launcher,
/// and a launcher retired past such a link leaves it pointing at nothing;
/// so a record that is not whole retires no launcher at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRecordOfPostinstallLinks(ctx: Context, notices: Retirement): Map<string, string> | undefined
/// ```
fn the_record_of_postinstall_links(
    ctx: &Context,
    notices: &mut Retirement,
) -> Option<BTreeMap<PathBuf, PathBuf>> {
    let file: PathBuf = record_file(ctx);
    let read = read_record(&file);
    if let Some(warning) = read.unreadable {
        notices.warnings.push(warning);
        return None;
    }
    if !read.complete {
        notices.warnings.push(format!(
            "no launcher is retired, because {} holds an entry this tool cannot read as a link and a path, \
             and a link it cannot see may be the one that still reaches a launcher",
            shown_in_a_sentence(&file)
        ));
        return None;
    }
    return Some(read.links);
}

/// What:
/// Retires every launcher whose record names a tool the lock no longer declares,
/// and then that record.
/// Why:
/// The record is what proves the launcher is this tool's,
/// so it is read first and removed last.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function retireTheLaunchers(ctx, declared, kept, notices): void
/// ```
fn retire_the_launchers(
    ctx: &Context,
    declared: &BTreeSet<String>,
    kept: &BTreeSet<String>,
    notices: &mut Retirement,
) {
    let launcher_dir: &Path = &ctx.scope.launcher_dir;
    let entries: fs::ReadDir = match fs::read_dir(launcher_dir) {
        Ok(found) => found,
        // What: a scope that never made a launcher has nothing to retire.
        // Why: a first install creates this folder, and a warning about its absence would be a warning about
        //  a state this tool made.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // catch (error) { if (error.code === 'ENOENT') return; }
        // ```
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
        Err(error) => {
            notices.warnings.push(format!(
                "cannot read {}, so no launcher it holds is retired: {error}",
                shown_in_a_sentence(launcher_dir)
            ));
            return;
        }
    };
    let mut records: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        let path: PathBuf = entry.path();
        let name: String = file_name_text(&path);
        if name.starts_with('.') || !name.ends_with(RECORD_SUFFIX) {
            continue;
        }
        records.push(path);
    }
    records.sort();
    for record_file in records {
        retire_one(ctx, declared, kept, &record_file, notices);
    }
}

/// What:
/// One launcher and its record,
/// retired when the lock no longer declares the tool,
/// with every refusal naming the file it keeps.
/// Why:
/// One launcher's removal can fail without the next one being affected,
/// so each answers its own sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function retireOne(ctx, declared, kept, recordFile, notices): void
/// ```
fn retire_one(
    ctx: &Context,
    declared: &BTreeSet<String>,
    kept: &BTreeSet<String>,
    record_file: &Path,
    notices: &mut Retirement,
) {
    let name: String = file_name_text(record_file);
    let Some(stem) = name.strip_suffix(RECORD_SUFFIX) else {
        return;
    };
    if stem.is_empty() {
        return;
    }
    let text: String = match the_text(record_file, THE_RECORD_BYTES) {
        Ok(Some(found)) => found,
        Ok(None) => return,
        Err(why) => {
            notices.warnings.push(format!(
                "left {} and the launcher it may belong to, because {why}",
                shown_in_a_sentence(record_file)
            ));
            return;
        }
    };
    let Some(record) = parse_record(&text) else {
        notices.warnings.push(format!(
            "left {} and the launcher it may belong to, because this tool cannot read it as a launch record",
            shown_in_a_sentence(record_file)
        ));
        return;
    };
    if record.lock_file != ctx.scope.lock_file {
        return;
    }
    if declared.contains(&record.tool_id) || declared.contains(stem) {
        return;
    }
    if kept.contains(stem) {
        notices.warnings.push(format!(
            "left the launcher {} and its record {}, because a postinstall link that reaches it could not be removed \
             and the launcher is what that link runs",
            shown_in_a_sentence(&ctx.scope.launcher_dir.join(stem)),
            shown_in_a_sentence(record_file)
        ));
        return;
    }
    let launcher: PathBuf = ctx.scope.launcher_dir.join(stem);
    match judge(&launcher, THE_LAUNCHER_BYTES) {
        Ok(Some(judged)) => {
            // What: the instant a control stands in, between the judgement of the entry and the question the
            //  removal asks the lock on disk.
            // Why: a lock another run publishes in this instant declares the name, and the removal has to keep it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // reachedTheInstantBeforeTheLockIsAsked(ctx.scope);
            // ```
            reached_the_instant_before_the_lock_is_asked(ctx.scope);
            let mut may_remove = || return nothing_declares(ctx, &record.tool_id, stem);
            match remove_if_still_the_judged_entry(
                &launcher,
                &judged,
                THE_LAUNCHER_BYTES,
                &mut may_remove,
            ) {
                Ok(Removal::Retired) => {
                    notices
                        .retired
                        .push(launcher_sentence(&launcher, record_file, &record))
                }
                Ok(Removal::Gone) => {}
                Ok(Removal::Kept) => {
                    notices.warnings.push(format!(
                        "left the launcher {} and its record {}, because the lock on disk declares {} again",
                        shown_in_a_sentence(&launcher),
                        shown_in_a_sentence(record_file),
                        record.tool_id
                    ));
                    return;
                }
                Ok(Removal::Replaced) => {
                    notices.warnings.push(format!(
                        "left the launcher {} and its record {}, because the file at that name is not the entry this run judged any more",
                        shown_in_a_sentence(&launcher),
                        shown_in_a_sentence(record_file)
                    ));
                    return;
                }
                Err(why) => {
                    notices.warnings.push(format!(
                        "left the launcher {} and its record {}: {why}",
                        shown_in_a_sentence(&launcher),
                        shown_in_a_sentence(record_file)
                    ));
                    return;
                }
            }
        }
        Ok(None) => {}
        Err(why) => {
            notices.warnings.push(format!(
                "left the launcher {} and its record {}, because {why}",
                shown_in_a_sentence(&launcher),
                shown_in_a_sentence(record_file)
            ));
            return;
        }
    }
    let judged_record: Judged = match judge(record_file, THE_RECORD_BYTES) {
        Ok(Some(found)) => found,
        Ok(None) => return,
        Err(why) => {
            notices.warnings.push(format!(
                "left {}, because {why}",
                shown_in_a_sentence(record_file)
            ));
            return;
        }
    };
    let mut may_remove_record = || return nothing_declares(ctx, &record.tool_id, stem);
    match remove_if_still_the_judged_entry(
        record_file,
        &judged_record,
        THE_RECORD_BYTES,
        &mut may_remove_record,
    ) {
        Ok(Removal::Retired) => notices.retired.push(format!(
            "retired the record {}, which described the launcher of {}, and the lock no longer declares it",
            shown_in_a_sentence(record_file),
            record.tool_id
        )),
        Ok(Removal::Gone) => {}
        Ok(Removal::Kept) => notices.warnings.push(format!(
            "left {}, because the lock on disk declares {} again",
            shown_in_a_sentence(record_file),
            record.tool_id
        )),
        Ok(Removal::Replaced) => notices.warnings.push(format!(
            "left {}, because it is not the record this run judged any more",
            shown_in_a_sentence(record_file)
        )),
        Err(why) => notices.warnings.push(format!(
            "left {}: {why}",
            shown_in_a_sentence(record_file)
        )),
    }
}

/// What:
/// The sentence for one launcher this pass retired,
/// naming the record that proved it and the tool that went.
/// Why:
/// A person reading the report has to know which tool's launcher left and what stood beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function launcherSentence(launcher: string, recordFile: string, record: LaunchRecord): string
/// ```
fn launcher_sentence(
    launcher: &Path,
    record_file: &Path,
    record: &LaunchRecord,
) -> String {
    return format!(
        "retired the launcher {} (its record {} named {}, which the lock no longer declares)",
        shown_in_a_sentence(launcher),
        shown_in_a_sentence(record_file),
        record.tool_id
    );
}
