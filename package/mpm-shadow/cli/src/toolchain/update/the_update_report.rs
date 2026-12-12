//! What:
//! The text `update` and `outdated` print:
//! one line per tool (a held tool's line says why it was held),
//! then one summary line that says whether the lock was written,
//! what would move,
//! how many tools were held,
//! or how many lookups failed.
//! Why:
//! The same words go to a person's terminal and to the tests that read them,
//! so the whole text is built in one place and never printed from the update itself.
//! A caller imports from `update` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function formatUpdateReport(report: UpdateReport, check: boolean): string;
//! ```

/// Counts moves,
/// holds and failed lookups independently.
use super::super::counted_nouns::{
    counted,
    counted_tools,
};
/// Imports what happened to one tool,
/// and the report the text is built from.
use super::what_an_update_did::{
    OutcomeKind,
    UpdateReport,
};
/// The text `update` prints:
/// one line per tool and a summary.
pub fn format_update_report(
    report: &UpdateReport,
    check: bool,
) -> String {
    let mut text: String = String::new();
    for id in &report.synced {
        text.push_str(&format!("synced    {id}  (was missing from the machine)\n"));
    }
    for outcome in &report.outcomes {
        let line: String = match &outcome.kind {
            OutcomeKind::Unchanged => format!("unchanged {}", outcome.id),
            OutcomeKind::Pinned => format!("pinned    {}", outcome.id),
            OutcomeKind::Kept => format!("kept      {}", outcome.id),
            OutcomeKind::Updated {
                old_version,
                new_version,
            } => format!("updated   {}  {old_version} -> {new_version}", outcome.id),
            OutcomeKind::Added {
                version,
            } => format!("added     {}  {version}", outcome.id),
            OutcomeKind::Failed {
                reason,
            } => format!("failed    {}  {reason}", outcome.id),
            OutcomeKind::Held {
                reason,
            } => format!("held      {}  {reason}", outcome.id),
        };
        text.push_str(&line);
        text.push('\n');
    }
    let mut moved: usize = 0;
    let mut failed: usize = 0;
    let mut held: usize = 0;
    for outcome in &report.outcomes {
        match outcome.kind {
            OutcomeKind::Updated {
                ..
            }
            | OutcomeKind::Added {
                ..
            } => moved += 1,
            OutcomeKind::Failed {
                ..
            } => failed += 1,
            OutcomeKind::Held {
                ..
            } => held += 1,
            _ => {}
        }
    }
    // What: the counts the last line reports when any tool was held: what moved, and how many the lock kept.
    // Why: a caller has to be able to read the number of held tools off the last line alone, because the lines above it
    //  are one per tool and a run of a whole plan is long; the word `held` is the one the status is named after.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const moves = `${countedTools(moved)} moved`;
    // const counts = held > 0 ? `${moves}, ${countedTools(held)} held` : moves;
    // ```
    let moves: String = counted_tools(moved);
    let counts: String = match held > 0 {
        true => format!("{moves} moved, {} held", counted_tools(held)),
        false => format!("{moves} moved"),
    };
    if failed > 0 {
        text.push_str(&format!(
            "toolchain update: {} failed; toolchain.lock.json was not written\n",
            counted(failed, "lookup", "lookups")
        ));
    } else if check {
        text.push_str(&format!(
            "toolchain outdated: {moves} would move; nothing was written or installed\n"
        ));
    } else if report.rewrote_plan && report.wrote {
        text.push_str(&format!(
            "toolchain update: wrote toolchain.plan.jsonc and toolchain.lock.json ({counts})\n"
        ));
    } else if report.rewrote_plan && held > 0 {
        text.push_str(&format!(
            "toolchain update: wrote toolchain.plan.jsonc; toolchain.lock.json is already current ({counts})\n"
        ));
    } else if report.rewrote_plan {
        text.push_str(
            "toolchain update: wrote toolchain.plan.jsonc; toolchain.lock.json is already current\n",
        );
    } else if report.wrote {
        text.push_str(&format!(
            "toolchain update: wrote toolchain.lock.json ({counts})\n"
        ));
    } else if held > 0 {
        text.push_str(&format!(
            "toolchain update: toolchain.lock.json is already current ({counts})\n"
        ));
    } else {
        text.push_str(&format!(
            "toolchain update: toolchain.lock.json is already current\n"
        ));
    }
    return text;
}
