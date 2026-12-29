//! What:
//!  The part of a repair of a copied worktree that only the program can do:
//!  hand the worktree's relink to the commit service,
//!  hand the filling of the worktree's Cargo build directories to that service,
//!  and write the notice a given-up relink leaves where a command in that worktree shows it.
//! Why:
//!  The decision of 2026-12-07 keeps in the program what speaks to the commit service,
//!  and a library file may name no file of the program,
//!  so the repair takes this value from its caller and asks it for the three things it cannot do itself
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  section "Round 5's rest:
//!  five questions of the round that wrote its briefs,
//!  decided,
//!  and the rows measured").
//!  The rule the split follows is the plan's own:
//!  a library takes what it needs from the program as a value its caller hands it,
//!  hands back what happened,
//!  and takes no closure.
//!  The value is one trait rather than three because the program builds one thing:
//!  the three questions are what the library needs of the program,
//!  and one trait is one answer.
//!  A value the library is handed must survive a job of the blocking pool,
//!  so the trait is `Send` and `Sync` and the caller hands it as a shared pointer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! interface TheProgramsOwnPartOfARepair {
//!   carryTheRelinkRecord(request: RepairRequest, tools: readonly string[], steps: StepTimesMeasured): Promise<WhatTheCommitServiceAnswered>;
//!   recordANotice(worktree: string, id: string, text: string): { written: boolean; problem?: string };
//!   handTheCargoFillingOver(request: RepairRequest, entries: readonly PrewarmEntry[], commonDir: string | undefined, steps: StepTimesMeasured): Promise<Finding>;
//! }
//! ```

/// What:
///  `PrewarmEntry` is one workspace whose build state the commit service fills or cleans,
///  with the source's build directory,
///  the worktree's own,
///  the members to clean and the staging name the add may have made.
///  The siblings a reader might expect are the three facts a clone reads,
///  a source path,
///  a destination path and a member list;
///  they are one entry here because the service acts on all of them together.
/// Why:
///  The Cargo repair decides the entries and the program writes them into a record,
///  so the entries travel to the program as the library's own value rather than as paths this file would have to
///  take apart,
///  and the entries stand in this library because the library decides them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PrewarmEntry } from './package_repair_prewarm_entry';
/// ```
use crate::repairing_installed_packages::package_repair_prewarm_entry::PrewarmEntry;
/// What:
///  The lines a repair reports are the program's report values,
///  which this library's part builds and hands back.
/// Why:
///  A line the person reads about one tool is the repair's own vocabulary,
///  and the report file is the library's,
///  so the program's answer carries those lines rather than text this file would have to reword.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Finding } from './package_repair_report';
/// ```
use crate::repairing_installed_packages::package_repair_report::Finding;
/// What:
///  `RepairRequest` is what one repair reads and is asked,
///  lent by its caller.
/// Why:
///  The program's hand-over needs the worktree,
///  the Git program,
///  the common directory's ask and the environment,
///  which are the request's own fields,
///  so the request travels to it rather than a copy of each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RepairRequest } from './package_repair_request';
/// ```
use crate::repairing_installed_packages::package_repair_request::RepairRequest;
/// What:
///  `StepTimesMeasured` records how long each step of one repair took.
/// Why:
///  The hand-over is one of the steps the add's timing record keeps,
///  and the program's hand-over notes its own time in the record the library passes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StepTimesMeasured } from './package_repair_step_times';
/// ```
use crate::repairing_installed_packages::package_repair_step_times::StepTimesMeasured;
/// What:
///  `Future` is the type a wait has before it is polled,
///  and `Pin` is the pointer that keeps a boxed wait in one place while it is polled.
/// Why:
///  The program's hand-over answers with a wait,
///  and a wait that must live in a box needs its pointer named here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: a Promise needs no pinning.
/// ```
use std::future::Future;
/// What:
///  `Path` is a borrowed filesystem path,
///  whose owned sibling is `PathBuf`.
/// Why:
///  The worktree a notice is written in is borrowed for the length of one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Path } from './paths';
/// ```
use std::path::Path;
/// What:
///  `Pin` is the pointer that keeps a boxed wait where it was put.
/// Why:
///  One wait is boxed and moved into the program's own answer,
///  and a wait that moves after it was polled has to be pinned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::pin::Pin;

/// What:
///  `WhatTheCommitServiceAnswered` is what one hand-over of a relink record came to,
///  in the two shapes the repair acts on:
///  the service holds the record,
///  or the add relinks the worktree here.
///  The sibling a reader might expect is a `Result`,
///  which would make "no service took it" an error;
///  it is no error,
///  because the add does the work itself and the worktree is whole either way.
/// Why:
///  The program words a line for each tool the record names when the service holds it,
///  and takes the record back when it does not,
///  so the two answers carry different work and are told apart here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatTheCommitServiceAnswered = { kind: 'held'; lines: Finding[] } | { kind: 'not-held'; reason: string; queued?: TakingBackTheRecord };
/// ```
pub enum WhatTheCommitServiceAnswered {
    /// The record reached the service,
    /// so the relinking is its work and these are the lines the person reads,
    /// one for each tool the record asked for,
    /// kept in the two lists the report orders its lines by.
    Held {
        /// pnpm's lines.
        pnpm: Vec<Finding>,
        /// The toolchain program's lines.
        toolchain: Vec<Finding>,
    },
    /// No service took the record,
    /// so the add relinks the worktree here;
    /// the text says why the hand-over failed,
    /// and the record still queued is taken back after the add's own run.
    NotHeld {
        /// Why no service took the record,
        /// in the words the hand-over gave.
        reason: String,
        /// The record the queue still holds,
        /// or nothing when no record could be written at all.
        queued: Option<Box<dyn TakingBackTheRecord>>,
    },
}

/// What:
///  The record one hand-over wrote,
///  as the queue holds it,
///  which the repair takes back when it did the work itself.
///  The sibling a reader might expect is the record's own type;
///  the library may name no type of the program,
///  so the one thing the repair does with it is the one thing this trait names.
/// Why:
///   A record left behind names a worktree the add has already relinked,
///   so a service draining it later would run the tools a second time,
///   and the record goes once the add's own run has finished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface TakingBackTheRecord { takeBack(note?: string): Promise<void> }
/// ```
pub trait TakingBackTheRecord: Send {
    /// Take the record back,
    /// now that the add's own run has finished,
    /// and wait for any renewal of its claim to stop.
    /// `note` is the fact a successful record must keep,
    /// such as the package whose missing metadata the network fetched.
    fn take_back(
        self: Box<Self>,
        note: Option<String>,
    ) -> Pin<Box<dyn Future<Output = ()> + Send>>;
}

/// What:
///  What the hand-over of one Cargo look came to:
///  the service claimed the record and answers the line the person reads,
///  or no service took it and the add makes the look itself before it answers.
/// Why:
///  The line names the record and the queue only the program knows,
///  while the look and its filling are the library's own work;
///  one answer carries both the program's words and the record the add settles after its own run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatTheCargoLookCameTo = { kind: 'held'; finding: Finding } | { kind: 'not-held'; reason: string; queued?: TakingBackTheRecord };
/// ```
pub enum WhatTheCargoLookCameTo {
    /// The service claimed the record,
    /// so the look is its work and this is the line the person reads.
    Held(Finding),
    /// No service took the record,
    /// so the add makes the look itself before it answers.
    NotHeld {
        /// Why no service took the record,
        /// in the words the hand-over gave.
        reason: String,
        /// The record the queue still holds,
        /// or nothing when no record could be written at all.
        queued: Option<Box<dyn TakingBackTheRecord>>,
    },
}

/// What:
///  `TheProgramsOwnPartOfARepair` is the program's own part of one repair,
///  handed to the repair as one value.
///  `Send` and `Sync` because a repair's waits run on the process's runtime and one of them is a job of the blocking
///  pool,
///  whose state must be shared with the thread that runs it.
/// Why:
///  The library cannot reach the commit service and cannot find or write a notice in a worktree's Git directory,
///  so all three are asked of the value its caller built,
///  and a library the placement data lifts names no file of the program for any of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface TheProgramsOwnPartOfARepair {
///   carryTheRelinkRecord(request, tools, steps): Promise<WhatTheCommitServiceAnswered>;
///   recordANotice(worktree, id, text): { written: boolean; problem?: string };
///   handTheCargoFillingOver(request, entries, commonDir, steps): Promise<Finding>;
/// }
/// ```
pub trait TheProgramsOwnPartOfARepair: Send + Sync {
    /// What:
    ///  Hand the relinking of one worktree's copied package state to the commit service,
    ///  and say what became of the record.
    /// Why:
    ///  The record,
    ///  its wake and the line the person reads for a record the service holds are the program's work,
    ///  and the tools a worktree needs are the library's,
    ///  so the library hands over the tool names it decided on and gets back what happened.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// carryTheRelinkRecord(request: RepairRequest, tools: readonly string[], steps: StepTimesMeasured): Promise<WhatTheCommitServiceAnswered>
    /// ```
    fn carry_the_relink_record<'a>(
        &'a self,
        request: &'a RepairRequest<'_>,
        tools: &'a [&'a str],
        steps: &'a StepTimesMeasured,
    ) -> Pin<Box<dyn Future<Output = WhatTheCommitServiceAnswered> + Send + 'a>>;

    /// What:
    ///  Write the words about one record a killed pass kept aside where a command run in `worktree` shows them once.
    ///  `Ok(true)` says they were written,
    ///  `Ok(false)` says the worktree holds no Git directory this release can read,
    ///  and `Err` says what stopped the write.
    /// Why:
    ///   The place the words wait in is the worktree's own Git directory,
    ///   which only the program can find and prove,
    ///   and the library words the line and asks for it here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// recordANotice(worktree: string, id: string, text: string): Result<boolean, string>
    /// ```
    fn record_a_notice(
        &self,
        worktree: &Path,
        id: &str,
        text: &str,
    ) -> Result<bool, String>;

    /// What:
    ///  Hand the filling of a new worktree's Cargo build directories to the commit service,
    ///  and answer the one line the add prints about it.
    /// Why:
    ///   The record,
    ///   its wake and the line naming where its progress shows are the program's work,
    ///   and the entries a workspace needs are the library's,
    ///   so the library hands over the entries it decided on and gets back the line the person reads.
    ///   The line is a `Finding` and never a failure of the add:
    ///   the worktree is correct without the filling and only its first build is slower.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// handTheCargoFillingOver(request: RepairRequest, entries: readonly PrewarmEntry[], commonDir: string | undefined, steps: StepTimesMeasured): Promise<Finding>
    /// ```
    fn hand_the_cargo_filling_over<'a>(
        &'a self,
        request: &'a RepairRequest<'_>,
        entries: &'a [PrewarmEntry],
        common_dir: Option<&'a Path>,
        steps: &'a StepTimesMeasured,
    ) -> Pin<Box<dyn Future<Output = Finding> + Send + 'a>>;

    /// What:
    ///  Hand the look at the workspaces whose build directories lie outside the new worktree to the commit service,
    ///  and say what became of the record.
    /// Why:
    ///  The record and its wake are the program's work,
    ///  and whether a service took it decides whether the add starts `cargo metadata` itself before it answers.
    ///  A program that cannot hand a look over makes the look here,
    ///  which is the behaviour every repair had before this hand-over existed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// handTheCargoLookOver(request: RepairRequest, manifestDirectories: readonly string[], steps: StepTimesMeasured): Promise<WhatTheCargoLookCameTo>
    /// ```
    fn hand_the_cargo_look_over<'a>(
        &'a self,
        _request: &'a RepairRequest<'_>,
        _manifest_directories: &'a [std::path::PathBuf],
        _steps: &'a StepTimesMeasured,
    ) -> Pin<Box<dyn Future<Output = WhatTheCargoLookCameTo> + Send + 'a>> {
        return Box::pin(async move {
            return WhatTheCargoLookCameTo::NotHeld {
                reason: String::from("this program hands no Cargo look to a service"),
                queued: None,
            };
        });
    }

    /// What:
    ///  Whether this caller's Cargo look repairs only workspaces whose build directory is provably outside the worktree.
    /// Why:
    ///  The service's look runs with its own environment and may find a directory inside a worktree the add returned;
    ///  the add's own repair settles inside workspaces,
    ///  so only the program's look asks for this check.
    fn cargo_look_keeps_only_outside_workspaces(&self) -> bool {
        return false;
    }

    /// What:
    ///  Note a workspace left alone because its build directory is not provably outside the worktree.
    /// Why:
    ///  The service's journal must name the workspace and the directory it skipped.
    fn a_cargo_workspace_was_left_alone(
        &self,
        _workspace: &Path,
        _build_directory: &Path,
    ) {
    }

    /// What:
    ///  Wait before one workspace's Cargo work starts,
    ///  when the caller needs a removal to keep the service from that folder.
    /// Why:
    ///  The service's look reads and fills workspaces in a worktree a removal may claim meanwhile,
    ///  and a removal that holds the record makes the look pause before the next workspace;
    ///  the add needs no wait and keeps this default.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// beforeAWorkspaceWork(): Promise<void>
    /// ```
    fn before_a_workspace_work<'a>(&'a self) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        return Box::pin(async {});
    }
}
