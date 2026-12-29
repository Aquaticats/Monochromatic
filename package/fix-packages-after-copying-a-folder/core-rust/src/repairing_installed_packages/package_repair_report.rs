//! What:
//!  What a worktree repair tells the person:
//! one line for repairs finished or queued,
//! and one plain line per repair that could not finish,
//! each naming the command that finishes it;
//! and what it answers its caller:
//! those findings,
//! and the steps it measured,
//! which the add records in its own timing record.
//! Why:
//!  A repair never fails the add.
//! The person must still learn that a worktree needs one more command,
//! and which,
//! so a failure is always printed (even under `--quiet`,
//! which silences only the reports of completed and queued work).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! process.stderr.write(render(destination, findings, quiet));
//! ```

use crate::repairing_installed_packages::package_repair_command_answers::{
    ToolEnd,
    ToolRun,
};
use std::path::Path;
/// Import the length of a stretch of work,
/// in whole nanoseconds and seconds.
use std::time::Duration;

/// What:
///  The tool a finding is about.
/// Why:
///   The report names tools that ran and tools the service will try.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Tool = 'pnpm' | 'cargo' | 'toolchain';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tool {
    /// pnpm relinked `node_modules`.
    Pnpm,
    /// Cargo build state was cloned and the worktree's own crates were cleaned.
    Cargo,
    /// The worktree's toolchain program rebuilt the worktree's toolchain links and launchers.
    Toolchain,
}

/// What:
///  How one repair ended.
/// Why:
///   A completed repair and a queue receipt measure different work.
/// A failure carries the reason and the command that finishes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Outcome = { kind: 'repaired' | 'queued'; detail: string; millis: number } | { kind: 'failed'; reason: string; runInstead: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Outcome {
    /// The repair finished.
    Repaired {
        /// What was done,
        /// in words that follow the tool name.
        detail: String,
        /// Wall time in milliseconds.
        millis: u128,
    },
    /// The service accepted work whose result is not yet known.
    Queued {
        /// The requested work and where to check it.
        detail: String,
        /// Wall time of the hand-over in milliseconds.
        millis: u128,
    },
    /// The tool did not finish and can have changed the copied state.
    Failed {
        /// Why,
        /// in a phrase.
        reason: String,
        /// The command that finishes it.
        run_instead: String,
    },
}

/// What:
///  One tool's outcome.
/// Why:
///   The orchestrator collects them and the renderer words them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Finding = { tool: Tool; outcome: Outcome; note?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Finding {
    /// The tool.
    pub tool: Tool,
    /// How its repair ended.
    pub outcome: Outcome,
    /// Extra fact the relink record must keep when the repair succeeded,
    /// or nothing for a failure and for the other tools.
    /// Why:
    ///   A failed record carries its reason in `lastFailure`,
    ///   while a successful record has nowhere else to say that an online install ran and for which package.
    pub note: Option<String>,
}

/// What:
///  What one repair of a worktree answers its caller:
/// the findings it rendered,
/// and the steps it measured,
/// each a name and how long it took.
/// Why:
///   The repair measures its own steps and the program records them in the add's timing record,
/// so the durations travel back in the value the repair already hands its caller,
/// and no file of the repair names the recorder
/// (`doc/planning/cli-git-source-layout-target-tree.md`,
/// "The repair reports its step times").
///  A lane that measured steps and found nothing is a real case,
/// so the steps travel beside the findings rather than inside them:
/// a finding is what the person is told,
/// and a step is what the record keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatTheRepairDid = { findings: Finding[]; steps: [name: string, spent: number][] };
/// ```
pub struct WhatTheRepairDid {
    /// The findings the repair rendered for the person.
    pub findings: Vec<Finding>,
    /// The steps the repair measured,
    /// each the name the add's timing record keeps and the time that step took.
    pub steps: Vec<(String, Duration)>,
}

/// What:
///  The finding for one tool run:
/// a success worded by the caller,
/// or a failure whose reason is the run's own.
/// Why:
///   Every tool ends the same four ways,
/// so the wording of a timeout lives in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findingFrom(tool: Tool, run: ToolRun, detail: string, runInstead: string): Finding;
/// ```
pub fn finding_from(
    tool: Tool,
    run: &ToolRun,
    detail: &str,
    run_instead: &str,
) -> Finding {
    let outcome: Outcome = match &run.end {
        ToolEnd::Succeeded => Outcome::Repaired {
            detail: detail.to_owned(),
            millis: run.millis,
        },
        ToolEnd::Failed(reason) => Outcome::Failed {
            reason: reason.clone(),
            run_instead: run_instead.to_owned(),
        },
        ToolEnd::TimedOut => Outcome::Failed {
            reason: String::from("it showed no sign of work for the quiet window and was stopped"),
            run_instead: run_instead.to_owned(),
        },
        ToolEnd::CeilingReached(ceiling) => Outcome::Failed {
            reason: ceiling_reason(tool, *ceiling),
            run_instead: run_instead.to_owned(),
        },
    };
    return Finding {
        tool,
        outcome,
        note: None,
    };
}

/// What:
///  The reason of a tool that was stopped at the ceiling:
/// the tool,
/// what it was doing,
/// how long it ran,
/// and that its whole process group was stopped.
/// Why:
///   The owner,
/// 2026-11-04,
/// "Silence plus a ceiling (Recommended)":
/// the tool is "ended with an error naming the tool".
/// The command that finishes the repair is the finding's `run_instead`,
/// which the line prints after this reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ceilingReason(tool: Tool, ceilingMs: number): string;
/// ```
pub fn ceiling_reason(
    tool: Tool,
    ceiling: Duration,
) -> String {
    let doing: &str = match tool {
        Tool::Pnpm => "pnpm, relinking node_modules",
        Tool::Cargo => "cargo, cloning and cleaning build state",
        Tool::Toolchain => "chromapm install, rebuilding the links and launchers",
    };
    return format!(
        "{doing}, ran for {} seconds, the longest the wrapper lets one repair tool run, and was stopped with its whole process group; if the repository is very large, run it by hand",
        ceiling.as_secs()
    );
}

/// What:
///  The finding for a tool the search path does not provide.
/// Why:
///   A missing tool is a verdict with the command to run once it is installed,
/// never an error of the add.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function missingTool(tool: Tool, program: string, runInstead: string): Finding;
/// ```
pub fn missing_tool(
    tool: Tool,
    program: &str,
    run_instead: &str,
) -> Finding {
    return Finding {
        tool,
        outcome: Outcome::Failed {
            reason: format!("{program} was not found on the search path"),
            run_instead: run_instead.to_owned(),
        },
        note: None,
    };
}

/// What:
///  A time in milliseconds as seconds with one decimal.
/// Why:
///   The person reads a repair's time in seconds;
/// one decimal is the precision the measurements are made to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function seconds(millis: number): string; // "2.1 s"
/// ```
fn seconds(millis: u128) -> String {
    let tenths: u128 = millis / 100;
    return format!("{}.{} s", tenths / 10, tenths % 10);
}

/// What:
///  The text on one line.
/// Why:
///   A tool's output tail spans lines,
/// and each failure is one line the person can act on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split(/\s+/).join(' ');
/// ```
pub(super) fn single_line(text: &str) -> String {
    return text.split_whitespace().collect::<Vec<&str>>().join(" ");
}

/// What:
///  The lines to print for one worktree:
/// failures always,
/// completed and queued work unless quiet.
/// Why:
///   Under `--quiet` the add prints nothing it can leave out,
/// but a worktree that still needs a command is never silent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function render(destination: string, findings: Finding[], quiet: boolean): string;
/// ```
pub fn render(
    destination: &Path,
    findings: &[Finding],
    quiet: bool,
) -> String {
    let shown: String = destination.display().to_string();
    let mut text: String = String::new();
    let mut reports: Vec<String> = Vec::new();
    let mut queued: bool = false;
    let mut partial: bool = false;
    for finding in findings {
        match &finding.outcome {
            Outcome::Repaired {
                detail,
                millis,
            } => reports.push(format!("{detail} in {}", seconds(*millis))),
            Outcome::Queued {
                detail,
                millis,
            } => {
                queued = true;
                reports.push(format!("{detail}, queued in {}", seconds(*millis)));
            }
            Outcome::Failed {
                ..
            } => partial = true,
        }
    }
    if !reports.is_empty() && !quiet {
        let scope: &str = if partial {
            "part of the package-manager state"
        } else {
            "the package-manager state"
        };
        if queued {
            text.push_str(
                format!(
                    "monochromatic-git-policy-cli: {scope} of {shown} has work queued: {}.\n",
                    reports.join("; ")
                )
                .as_str(),
            );
        } else {
            text.push_str(format!("monochromatic-git-policy-cli: made {scope} of {shown} work at its new location: {}.\n", reports.join("; ")).as_str());
        }
    }
    for finding in findings {
        if let Outcome::Failed {
            reason,
            run_instead,
        } = &finding.outcome
        {
            text.push_str(format!("monochromatic-git-policy-cli: the worktree {shown} still needs one step ({}); run {}.\n", single_line(reason), single_line(run_instead)).as_str());
        }
    }
    return text;
}

/// Report controls stay out of the release executable.
#[cfg(test)]
#[path = "package_repair_report_tests.rs"]
mod tests;
