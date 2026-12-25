//! What:
//!  `git monochromatic-git-policy-cli doctor`:
//! list the traditional hooks a repository holds and the external hooks its Git configuration defines,
//! and note the retired `hooks.concurrentCommits` key.
//! Why:
//!  Traditional hooks (executable scripts in `<git-common-dir>/hooks` or in a `core.hooksPath` directory) are
//!  unsupported,
//! and their behavior with the wrapper is undefined.
//!  The commit path warns when `core.hooksPath` is configured but never scans a directory,
//! because a scan costs file system calls on every commit;
//! this command is where the scan happens,
//! on request.
//!  Exit status 0 means none were found,
//! 1 means at least one was (a configured hook counts),
//! and 2 means the repository could not be located.
//!  A hook file that is byte for byte the shim `git lfs` writes for its own name is expected and harmless,
//! because the wrapper does the Git LFS upload itself and starts Git with traditional hooks off;
//! it is explained apart from the other hooks and does not make the exit status 1.
//!  It also says on standard error whether Git's own fsmonitor is off (one line) or which file and scope turn it on
//!  (a finding with the command);
//! that never changes the exit status (`doctor_fsmonitor.rs`).
//!  It ends with the sections a person reads about where the checkout stands:
//!  the filesystem facts (`doctor_filesystem.rs`),
//!  and,
//!  on a host with the ZFS route,
//!  the route's own checks,
//!  one line per check,
//!  each answered from one gather of this machine's facts
//!  (`machine_route_facts`).
//!  A check this machine refused to prove answers unknown with that read's own words,
//!  and the route's report changes nothing on the machine but the two known
//!  staging forms a killed writer left in the slot identity store.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const hooks = (await Promise.all(directories.map(scanHooksDirectory))).flat();
//! process.exitCode = hooks.length === 0 ? 0 : 1;
//! ```

use super::doctor_explained_report::{
    ExplainedReport,
    explained_shim_report,
};
use super::doctor_failure::doctor_failure;
/// Configured external hooks and the retired `hooks` key.
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discarded_report::doctor_section;
/// What a command that only finishes hands back.
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::Finished;
/// The process's one runtime,
/// which runs the doctor's Git questions.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
/// How the checkout the section describes is laid out.
use crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::checkout_layout::CheckoutLayout;
use crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::doctor_config::{
    ConfigFindings,
    config_findings,
    render_hook_lines,
    render_notes,
};
/// Whether Git's own fsmonitor is off,
/// or which setting turns it on.
use crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::doctor_fsmonitor::fsmonitor_report;
use crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::doctor_hook_entries::find_traditional_hooks;
use crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::doctor_hook_entries::render_hooks;
/// One required Git start with the caller's context.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// Where the repository keeps its hooks,
/// and the Git questions that answer it.
use crate::extra_working_folders_for_one_project::running_the_doctor_command_and_deciding_its_exit_status::doctor_locating_the_hooks::{
    HooksLocation,
    hook_directories,
    locate_hooks,
    path_answer_question,
};
/// `Path`/`PathBuf` are borrowed/owned filesystem paths.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::destroying_the_origin_snapshot_each_worktree_command_finds::origin_cleanup_look::doctor_origin_report;
/// The box a short report's counted lines are written into while the viewpoint is only read.
use std::cell::RefCell;
/// The words of the two lines a short report only counts.
use crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::doctor_fsmonitor::OFF_AS_DECIDED;
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discarded_report::SAVED_COPIES_STATED;
use std::path::{
    Path,
    PathBuf,
};

/// Exit status when at least one traditional hook was found.
pub const HOOKS_FOUND_EXIT_CODE: i32 = 1;

/// What:
///  The explanation printed beside a non-empty report.
/// Why:
///   The paths alone do not say why they are listed or what to do with them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const explanation: string;
/// ```
const FOUND_EXPLANATION: &str = "git monochromatic-git-policy-cli doctor: the traditional hooks listed on standard output never run through \
monochromatic-git-policy-cli, which supports no external hook program and runs no program named by any configuration. Delete each script, \
or express what it checked as a policy under policies in monochromatic-git-policy-cli.config.jsonc.\n";

use crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::lfs_shims::is_lfs_shim;
use crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::lfs_shims::render_lfs_shims;

/// What:
///  Decide what `git monochromatic-git-policy-cli doctor` prints and exits with,
/// entering the process's runtime once for the whole report.
/// Why:
///   Exit 0 with no output means no traditional hook was found,
/// exit 1 lists each one on standard output,
/// and exit 2 reports a repository or a directory that could not be examined.
///  Git LFS shims are explained on standard error apart from the other hooks and leave an exit status of 0 as it is;
///  any other hook beside them still ends in 1 with the unsupported report.
///  The report is built on the runtime (`doctor_action_with_section`),
/// so this face is the one a caller that is still synchronous uses,
/// and it goes with the last of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function doctor({ context, cwd }): Promise<Finished>;
/// ```
pub fn doctor_action(
    context: &GitContext,
    cwd: &Path,
) -> Finished {
    // What:     the sections a synchronous caller prints, which are none.
    // Why:      This face is the one a caller that is still synchronous uses, and it prints no host section of its own.
    let sections: TheDoctorsSections<'_> = TheDoctorsSections {
        filesystem: &no_filesystem_section,
        route: &no_route_section,
        owed_index_records: &no_owed_index_records_section,
        worktree_place: &no_worktree_place_section,
    };
    return match run_on_runtime(read_for_doctor(context, cwd)) {
        Ok(Ok(read)) => read.report(None, sections, None),
        Ok(Err(failure)) => failure,
        Err(refusal) => {
            doctor_failure(format!("the runtime could not be entered: {refusal}").as_str())
        }
    };
}

/// What:
///  What the filesystem section is told about the repository the command runs in.
///  `Option<&Path>` is a borrowed path or nothing;
/// `CheckoutLayout` is how a checkout that exists is laid out.
/// Why:
///   The section describes a checkout,
/// and Git alone says which directory is one:
/// it reported no top level for a bare repository,
/// so that field is `None` there and no checkout advice is printed.
///  The home is the one the invocation names,
/// which the line about the repository's link to another drive reads.
///  The common Git directory is the one Git reported,
/// which the route's staging claims hang under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckoutViewpoint = { checkout?: string; layout: CheckoutLayout; home?: string; gitDir: string; commonDir: string };
/// ```
pub struct CheckoutViewpoint<'a> {
    /// The checkout Git reported for where the command runs,
    /// or nothing when the repository has none.
    pub checkout: Option<&'a Path>,
    /// How that checkout is laid out;
    /// meaningless without a checkout.
    pub layout: CheckoutLayout,
    /// The home the invocation names.
    pub home: Option<&'a Path>,
    /// The Git directory Git selected,
    /// which is the worktree's own and holds the records a landing leaves there.
    pub git_dir: &'a Path,
    /// The repository's common Git directory,
    /// where the route's staging claims stand beside the copy journal.
    pub(crate) common_dir: &'a Path,
    /// The repository's worktree place,
    ///  when its settings list `worktree-place` and do not turn it off.
    pub(crate) worktree_place: Option<&'a str>,
    /// Where a short report counts what needs nobody;
    /// nothing when every line is asked for.
    pub(crate) counted: Option<&'a RefCell<Vec<String>>>,
}

/// What:
///  The host sections the report appends after its notes,
///  each read from the running system by the executable and from a control's own text by a control:
///  the filesystem section,
///  the ZFS route's checks,
///  and the owed index records of the Git directory Git selected.
/// Why:
///  Every one of them reads this machine and none changes its exit status,
///  so all are handed in rather than called:
///  a control's exact output then does not depend on the host it runs on,
///  and no control of this report opens `/dev/zfs` or the route's store.
///  The route's section is printed last,
///  after the filesystem facts a person reads first,
///  and the records are named with the other notes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheDoctorsSections = { filesystem: (viewpoint: CheckoutViewpoint) => string; route: (viewpoint: CheckoutViewpoint) => string; owedIndexRecords: (viewpoint: CheckoutViewpoint) => string };
/// ```
pub(crate) struct TheDoctorsSections<'a> {
    /// The filesystem section,
    /// which describes the checkout Git named.
    pub filesystem: &'a dyn Fn(&CheckoutViewpoint<'_>) -> String,
    /// The ZFS route's checks,
    /// which read the same checkout's route.
    pub route: &'a dyn Fn(&CheckoutViewpoint<'_>) -> String,
    /// The owed index records the selected Git directory holds,
    /// which this report names and leaves as they are.
    pub owed_index_records: &'a dyn Fn(&CheckoutViewpoint<'_>) -> String,
    /// The registered worktrees outside the repository's place,
    /// which this report names and never moves.
    pub worktree_place: &'a dyn Fn(&CheckoutViewpoint<'_>) -> String,
}

/// What:
///  The checkout this command reports on,
/// and its layout,
/// as Git answers them.
/// Why:
///   `git rev-parse --show-toplevel` names a worktree root and fails where there is none (a bare repository),
/// so the section is never pointed at the directory above a Git directory,
/// which is a metadata directory or a bare repository's parent and not a checkout.
///  The Git directory equal to the common one means the command runs in the main worktree;
/// a different one means a linked worktree,
/// whose conversion command differs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { checkout, layout } = await checkoutOf({ context, cwd, location });
/// ```
async fn checkout_of(
    context: &GitContext,
    cwd: &Path,
    location: &HooksLocation,
) -> (Option<PathBuf>, CheckoutLayout) {
    let layout: CheckoutLayout = if location.git_directory == location.common_directory {
        CheckoutLayout::Main
    } else {
        CheckoutLayout::Linked
    };
    let checkout: Option<PathBuf> = path_answer_question(
        context,
        cwd,
        &["rev-parse", "--path-format=absolute", "--show-toplevel"],
    )
    .await
    .ok();
    return (checkout, layout);
}

/// What:
///  A filesystem section that is always empty.
/// Why:
///   `doctor_action` prints no filesystem section,
/// and `doctor_action_with_sections` takes its sections as functions,
///  so this named function stands where a closure that ignored its arguments stood.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noFilesystemSection = (_viewpoint: CheckoutViewpoint) => '';
/// ```
pub(crate) fn no_filesystem_section(_viewpoint: &CheckoutViewpoint<'_>) -> String {
    return String::new();
}

/// What:
///  A route section that is always empty,
///  for the report that prints no host facts at all.
/// Why:
///   The synchronous face and a control that judges the hook listing print no route,
///  so this named function stands where a closure returning nothing would.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noRouteSection = (_viewpoint: CheckoutViewpoint) => '';
/// ```
pub(crate) fn no_route_section(_viewpoint: &CheckoutViewpoint<'_>) -> String {
    return String::new();
}

/// What:
///  A records section that is always empty,
///  for every caller that judges the report without reading the Git directory's records.
/// Why:
///   A control compares exact output,
///  and the fixture it made holds no record of an earlier checkout,
///  so the caller names this function where it wants none of those lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noOwedIndexRecordsSection = (_viewpoint: CheckoutViewpoint) => '';
/// ```
pub(crate) fn no_owed_index_records_section(_viewpoint: &CheckoutViewpoint<'_>) -> String {
    return String::new();
}

/// What:
///  A worktree-place section that is always empty,
///  for every caller that judges the report without reading registered worktrees.
/// Why:
///   A control compares exact output,
///  and its fixtures hold no registered worktree outside a place,
///  so the caller names this function where it wants none of those lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noWorktreePlaceSection = (_viewpoint: CheckoutViewpoint) => '';
/// ```
pub(crate) fn no_worktree_place_section(_viewpoint: &CheckoutViewpoint<'_>) -> String {
    return String::new();
}

/// What:
///  The doctor's ZFS route section read from the running system:
///  one gather of this machine's route facts,
///  one line per check,
///  the words a check this machine refused to prove answered with,
///  and the report of the two known staging forms the store's decision leaves to `doctor` to remove.
/// Why:
///  The checks and their gather were built ahead of the report that prints them,
///  so this is the one call that makes `doctor` their caller,
///  and the only change it makes to the machine is the store's two staging forms.
///  It lives beside the report rather than in the invocation that passes it,
///  because the route's folder and that one are already inside one loop a tolerated allow-list entry records,
///  and a tolerated loop may only lose uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostRouteSection(viewpoint: CheckoutViewpoint): string; // one gather, one line per check
/// ```
#[cfg(target_os = "linux")]
pub(crate) fn host_route_section(viewpoint: &CheckoutViewpoint<'_>) -> String {
    // What: whether this checkout is where the ZFS clone route can serve an add.
    // Why: a host that stands elsewhere would read a section about a route its checkout is not on.
    let the_route_applies: bool =
        crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::doctor_filesystem::the_checkout_is_a_zfs_dataset(viewpoint.checkout);
    // What:     the section reads the repository's common directory this run already holds.
    // Why:      The claims live in the repository rather than under the cache, so the gather is handed the one directory Git reported.
    let section = RouteSectionFor {
        common_dir: viewpoint.common_dir,
        counted: viewpoint.counted,
    };
    return host_route_section_with(&section, the_route_applies);
}

/// What:
///  The same section with the gather and that route verdict given.
/// Why:
///  The executable passes the gather this machine answers and the verdict this checkout answers,
///  and a control passes its own text and verdict,
///  so the control that the section is left out where the route cannot apply reads no device on the host it runs on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostRouteSectionWith(section: () => string, theRouteApplies: boolean): string;
/// ```
#[cfg(target_os = "linux")]
pub(crate) fn host_route_section_with(
    section: &dyn TheRouteSection,
    the_route_applies: bool,
) -> String {
    // What: the gathered section, or nothing where the route cannot serve an add on this checkout.
    // Why: a person on another file system would otherwise read forty-odd lines about a route nothing there uses.
    return match the_route_applies {
        true => section.section(),
        false => String::new(),
    };
}

/// What:
///  The route section text one gather answers.
/// Why:
///  `host_route_section_with` asks a named callable so a closure carrying the common directory is not needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface TheRouteSection { section(): string }
/// ```
pub(crate) trait TheRouteSection {
    /// Return the gathered route section text.
    fn section(&self) -> String;
}

impl<Section> TheRouteSection for Section
where
    Section: Fn() -> String,
{
    fn section(&self) -> String {
        return self();
    }
}

/// What:
///  The route section gathered for one common directory.
/// Why:
///  The executable holds the directory in a named type rather than a capturing closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RouteSectionFor { constructor(commonDir) {} section() { return theMachinesRouteSection(this.commonDir); } }
/// ```
struct RouteSectionFor<'common> {
    common_dir: &'common Path,
    /// Where a short report counts what needs nobody.
    counted: Option<&'common RefCell<Vec<String>>>,
}

impl TheRouteSection for RouteSectionFor<'_> {
    fn section(&self) -> String {
        return crate::extra_working_folders_for_one_project::printing_the_zfs_route_section_from_one_gather_of_facts::the_machines_route_section(
            self.common_dir,
            self.counted,
        );
    }
}

/// What:
///  A host with no ZFS route prints no section for it.
/// Why:
///  Every path and check of the route is that machine's own,
///  and the modules that read them are compiled only there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostRouteSection(_viewpoint: CheckoutViewpoint): string { return ''; }
/// ```
#[cfg(not(target_os = "linux"))]
pub(crate) fn host_route_section(_viewpoint: &CheckoutViewpoint<'_>) -> String {
    return String::new();
}

/// What:
///  The same decision with a filesystem section appended to standard error.
///  `&dyn Fn(&Path, Option<&Path>) -> String` is a borrowed function from the repository's common Git directory and
/// the home the invocation names to the section text.
/// Why:
///   The section is informational and comes last,
/// after every hook line and note;
/// a run that could not examine the repository (status 2) prints none,
/// and the exit status never depends on it.
/// Git selected the common directory
///  (so `-C`,
/// `--git-dir` and linked worktrees are honored),
/// and the caller supplies the text function and the home the invocation names,
/// so the exact-output controls pass one that returns nothing and stay independent of the host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function doctorWithSection({ context, cwd, home, filesystemSection }): Promise<Finished>;
/// ```
pub async fn doctor_action_with_section(
    context: &GitContext,
    cwd: &Path,
    home: Option<&Path>,
    filesystem_section: &dyn Fn(&CheckoutViewpoint<'_>) -> String,
) -> Finished {
    // What:     the filesystem section this caller supplied, and no route section, which that caller prints none of.
    // Why:      One body builds the report, so the face that takes one section hands the other a function that answers nothing.
    let sections: TheDoctorsSections<'_> = TheDoctorsSections {
        filesystem: filesystem_section,
        route: &no_route_section,
        owed_index_records: &no_owed_index_records_section,
        worktree_place: &no_worktree_place_section,
    };
    return match read_for_doctor(context, cwd).await {
        Ok(read) => read.report(home, sections, None),
        Err(failure) => failure,
    };
}

/// What:
///  The same report with the host sections the caller supplies,
///  the filesystem facts a person reads first and the ZFS route's checks after them.
/// Why:
///  The executable hands in the sections it reads from the running system,
///  and a control hands in its own text,
///  so one body decides which lines go where and neither caller can put the route's lines before the filesystem's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function doctorWithSections({ context, cwd, home, sections }): Finished;
/// ```
pub(crate) fn doctor_action_with_sections(
    context: &GitContext,
    cwd: &Path,
    home: Option<&Path>,
    sections: TheDoctorsSections<'_>,
    counted: Option<&RefCell<Vec<String>>>,
) -> Finished {
    // Leave the runtime before requesting the route. On an encrypted checkout
    // that section must make a separate bounded call to the system manager.
    return match run_on_runtime(read_for_doctor(context, cwd)) {
        Ok(Ok(read)) => read.report(home, sections, counted),
        Ok(Err(failure)) => failure,
        Err(refusal) => doctor_failure(format!("the doctor could not ask Git: {refusal}").as_str()),
    };
}

/// What:
///  The discarded-copies lines a person has to read:
///  with a short report,
///  a line that only states how much is saved is counted and dropped.
/// Why:
///  A problem with a saved copy needs a person;
///  its size does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kept = countTheSavedCopies(report, counted);
/// ```
fn count_the_saved_copies(
    report: String,
    counted: Option<&RefCell<Vec<String>>>,
) -> String {
    // What:     `let ... else` leaves at once when there is no list, so the report stays whole.
    // Why:      `--every-line` hands over none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!counted) return report;
    // ```
    let Some(list) = counted else {
        return report;
    };
    let mut kept: String = String::new();
    let mut stated: usize = 0;
    // `split_inclusive` walks the lines and leaves each its line feed.
    for line in report.split_inclusive('\n') {
        if line.contains(SAVED_COPIES_STATED) {
            stated += 1;
        } else {
            // `push_str` appends the line to the text kept.
            kept.push_str(line);
        }
    }
    if stated != 0 {
        list.borrow_mut().push(format!(
            "doctor: discarded copies: folders holding saves: {stated}"
        ));
    }
    return kept;
}

/// What:
///  Everything the repository can answer before the host sections are gathered.
/// Why:
///  The report borrows its checkout and Git directory from this one read,
///  including when the route needs a wait of its own.
struct DoctorRead {
    location: HooksLocation,
    hooks: Vec<PathBuf>,
    shims: Vec<PathBuf>,
    findings: ConfigFindings,
    checkout: Option<PathBuf>,
    layout: CheckoutLayout,
    fsmonitor: String,
}

/// What:
///  Ask Git the questions shared by the library and the executable.
/// Why:
///  No host callback should have to enter the runtime while it is running these questions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const read = await readForDoctor({ context, cwd });
/// ```
async fn read_for_doctor(
    context: &GitContext,
    cwd: &Path,
) -> Result<DoctorRead, Finished> {
    let location: HooksLocation = match locate_hooks(context, cwd).await {
        Ok(found) => found,
        Err(message) => return Err(doctor_failure(message.as_str())),
    };
    // The scan reads directories and shim files under its ceiling (`scan_hooks_directory`), so a mount that stops
    // answering ends the read instead of the report.
    let found: Vec<PathBuf> = match find_traditional_hooks(hook_directories(&location).as_slice()) {
        Ok(listed) => listed,
        Err(error) => {
            return Err(doctor_failure(
                format!("cannot read a hooks directory: {error}").as_str(),
            ));
        }
    };
    let mut shims: Vec<PathBuf> = Vec::new();
    let mut hooks: Vec<PathBuf> = Vec::new();
    for path in found {
        match is_lfs_shim(path.as_path()) {
            Ok(true) => shims.push(path),
            Ok(false) => hooks.push(path),
            Err(error) => {
                return Err(doctor_failure(
                    format!("cannot read a hook file: {error}").as_str(),
                ));
            }
        }
    }
    let findings: ConfigFindings = config_findings(context, cwd).await;
    // The host facts read `statfs` and the mount table under their own ceiling, for the checkout Git named.
    let (checkout, layout): (Option<PathBuf>, CheckoutLayout) =
        checkout_of(context, cwd, &location).await;
    return Ok(DoctorRead {
        location,
        hooks,
        shims,
        findings,
        checkout,
        layout,
        fsmonitor: fsmonitor_report(context, cwd).await,
    });
}

impl DoctorRead {
    /// What:
    ///  Assemble the sections in the order they appear on the terminal.
    /// Why:
    ///  The executable can gather host facts after its Git questions have returned.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const finished = read.report({ home, sections });
    /// ```
    fn report(
        self,
        home: Option<&Path>,
        sections: TheDoctorsSections<'_>,
        counted: Option<&RefCell<Vec<String>>>,
    ) -> Finished {
        let Self {
            location,
            hooks,
            shims,
            findings,
            checkout,
            layout,
            fsmonitor,
        } = self;
        // The shims are named by the bytes of their pathnames, as the list of other hooks is, so the explanation is bytes too.
        // What:     `match` on the pair of whether there are shims and whether the report is short.
        //           `borrow_mut` takes the list of counted lines for writing.
        // Why:      shims need nobody, so a short report counts them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const shimReport = counted ? (counted.push(...), '') : renderLfsShims(shims);
        // ```
        let shim_report: Vec<u8> = match (shims.is_empty(), counted) {
            (true, _) => Vec::new(),
            (false, Some(list)) => {
                list.borrow_mut().push(format!(
                    "doctor: Git LFS shim hooks, byte for byte: {}",
                    shims.len()
                ));
                Vec::new()
            }
            (false, None) => render_lfs_shims(shims.as_slice()),
        };
        let viewpoint: CheckoutViewpoint<'_> = CheckoutViewpoint {
            checkout: checkout.as_deref(),
            layout,
            home,
            git_dir: location.git_directory.as_path(),
            common_dir: location.common_directory.as_path(),
            worktree_place: findings.worktree_place.as_deref(),
            counted,
        };
        // The fsmonitor line that says it is off as decided needs nobody.
        let fsmonitor_said: String = match counted {
            Some(list) if fsmonitor.contains(OFF_AS_DECIDED) => {
                list.borrow_mut()
                    .push(String::from("doctor: fsmonitor: off as decided"));
                String::new()
            }
            _ => fsmonitor,
        };
        // What:     the notes about the configuration, the fsmonitor line, and the owed index records this Git directory holds.
        // Why:      The records are read where they are and nothing of them is changed: a record whose index is not this
        //           worktree's is named here and settled by no command, so this report is where a person learns it stands.
        let notes: String = format!(
            "{}{}{}",
            render_notes(&findings),
            fsmonitor_said,
            (sections.owed_index_records)(&viewpoint)
        );
        // A report changes nothing, so the earlier release's names in this directory are read where they are and never moved
        // (`SPEC.md`, section Doctor): moving them is left to the commands that write there.
        let discarded: String = count_the_saved_copies(
            doctor_section(location.common_directory.as_path(), findings.discarded),
            counted,
        );
        // What:     the filesystem section, then the route's section, in the order a person reads them.
        // Why:      The route's checks name the checkout the filesystem section just described, and the route is printed last.
        let section: String = format!(
            "{}{}{}{}",
            (sections.filesystem)(&viewpoint),
            (sections.worktree_place)(&viewpoint),
            (sections.route)(&viewpoint),
            doctor_origin_report(location.common_directory.as_path())
        );
        if hooks.is_empty() && findings.hooks.is_empty() && shims.is_empty() {
            // No report names a pathname, so the explanation is text and `Finished::explaining` is the shape it takes.
            return Finished::explaining(0, format!("{notes}{discarded}{section}").as_str());
        }
        if hooks.is_empty() && findings.hooks.is_empty() {
            // Nothing is listed on standard output, and what explains the shims names their pathnames by their bytes.
            let explaining: ExplainedReport<'_> = ExplainedReport {
                shims: shim_report,
                notes: notes.as_str(),
                discarded: discarded.as_str(),
                section: section.as_str(),
            };
            return Finished::reporting(0, Vec::new(), explained_shim_report(explaining));
        }
        let explanation: &str = if hooks.is_empty() {
            ""
        } else {
            FOUND_EXPLANATION
        };
        // The hook pathnames are bytes and the configured hooks are text, so the report is one byte stream.
        let mut report: Vec<u8> = render_hooks(hooks.as_slice());
        report.extend_from_slice(render_hook_lines(&findings).as_bytes());
        let explaining: ExplainedReport<'_> = ExplainedReport {
            shims: shim_report,
            notes: notes.as_str(),
            discarded: discarded.as_str(),
            section: section.as_str(),
        };
        let mut explanation_and_report: Vec<u8> = explanation.as_bytes().to_vec();
        explanation_and_report.extend_from_slice(explained_shim_report(explaining).as_slice());
        return Finished::reporting(HOOKS_FOUND_EXIT_CODE, report, explanation_and_report);
    }
}

/// Doctor controls stay out of the release executable.
#[cfg(test)]
#[path = "doctor_tests.rs"]
mod tests;
