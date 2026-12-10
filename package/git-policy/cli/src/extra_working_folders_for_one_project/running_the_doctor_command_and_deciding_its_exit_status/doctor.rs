//! What:
//!  `git monochromatic-git-policy-cli doctor`:
//! list the traditional hooks a repository holds and the external hooks its Git
//!  configuration defines,
//! and note the retired `hooks.concurrentCommits` key.
//! Why:
//!  Traditional hooks (executable scripts in `<git-common-dir>/hooks` or in a `core.hooksPath` directory) are
//!  unsupported,
//! and their behavior with the wrapper is undefined.
//!  The commit path warns when `core.hooksPath` is configured but never scans a directory,
//! because a scan costs
//!  file system calls on every commit;
//! this command is where the scan happens,
//! on request.
//!  Exit status 0 means none were found,
//! 1 means at least one was (a configured hook counts),
//! and 2 means the
//!  repository could not be located.
//!  A hook file that is byte for byte the shim `git lfs` writes for its own name is expected and harmless,
//! because the
//!  wrapper does the Git LFS upload itself and starts Git with traditional hooks off;
//! it is explained apart from the
//!  other hooks and does not make the exit status 1.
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
//!  A check this machine refused to prove answers unknown with that read's own
//!  words,
//!  and the route's report changes nothing on the machine but the two known
//!  staging forms a killed writer left in the slot identity store.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const hooks = (await Promise.all(directories.map(scanHooksDirectory))).flat();
//! process.exitCode = hooks.length === 0 ? 0 : 1;
//! ```

/// Configured external hooks and the retired `hooks` key.
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discarded_report::doctor_section;
/// What a command that only finishes hands back.
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::Finished;
/// The status of a wrapper failure that is not a finding.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE;
/// The process's one runtime,
/// which the doctor's report is built on.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
/// The job of such a read,
/// run on a thread of its own.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::work_awaited_within_a_ceiling::work_within;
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
/// The ceiling of each file system read of the report.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::REPORT_SCAN_CEILING;
/// The same Git start awaited by a task of the runtime.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git_awaiting::run_git_awaiting;
/// One required Git start with the caller's context.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitRequest,
};
/// `Path`/`PathBuf` are borrowed/owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};
/// `Duration` is how long a file system read of the report may take.
use std::time::Duration;

/// Exit status when at least one traditional hook was found.
pub const HOOKS_FOUND_EXIT_CODE: i32 = 1;

/// What:
///  Where a repository keeps hooks.
/// Why:
///   Git reads hooks from `<git-common-dir>/hooks` unless `core.hooksPath` names another directory,
/// and a
///  repository can hold hooks in both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HooksLocation = { commonDirectory: string; configured?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HooksLocation {
    /// Absolute common Git directory,
    /// whose `hooks` directory is the default.
    pub common_directory: PathBuf,
    /// Absolute Git directory of the worktree the command runs in,
    /// which equals the common one there and differs in a linked worktree.
    pub git_directory: PathBuf,
    /// Absolute directory a configured `core.hooksPath` names,
    /// resolved the way Git resolves it.
    pub configured: Option<PathBuf>,
}

/// What:
///  The identity the file system gives one pathname,
/// or nothing when it names no directory.
///  `fn(&Path) -> Option<PathBuf>` is a function pointer,
/// so a control can stand a resolution that never answers where
///  a mount that stopped answering stands.
/// Why:
///   Pathname resolution asks the file system,
/// which waits in the kernel on a mount whose server has stopped;
/// this is the
///  read the ceiling is placed on,
/// and it is a value the report is given rather than a call it makes itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DirectoryIdentity = (path: string) => string | undefined;
/// ```
pub type DirectoryIdentity = fn(&Path) -> Option<PathBuf>;

/// What:
///  The identity the file system gives one pathname.
/// Why:
///   This is the production resolution the bounded comparison takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identityByTheFileSystem = (path) => { try { return realpathSync(path); } catch { return undefined; } };
/// ```
fn identity_by_the_file_system(path: &Path) -> Option<PathBuf> {
    return std::fs::canonicalize(path).ok();
}

/// What:
///  The directories to scan,
/// each once.
/// Why:
///   The default directory comes first,
/// then the configured one unless it is the same directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// unique([join(commonDirectory, 'hooks'), configured].filter(Boolean));
/// ```
pub fn hook_directories(location: &HooksLocation) -> Vec<PathBuf> {
    return hook_directories_with(identity_by_the_file_system, REPORT_SCAN_CEILING, location);
}

/// What:
///  `hook_directories` with the directory identity and the ceiling given.
/// Why:
///   Deciding whether two spellings are one directory resolves both,
/// and that resolution waits in the kernel when a mount
///  holding either has stopped answering;
/// it runs on a thread of its own and is awaited no longer than the ceiling,
///  because "nothing should ever wait forever or indefinitely".
/// A resolution that gives no answer keeps the configured directory:
/// a
///  directory that is scanned twice costs one line the reader can tell apart,
/// and a directory Git runs hooks in that was
///  never looked at costs the finding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// hookDirectoriesWith(identityByTheFileSystem, REPORT_SCAN_CEILING, location);
/// ```
pub fn hook_directories_with(
    identity: DirectoryIdentity,
    ceiling: Duration,
    location: &HooksLocation,
) -> Vec<PathBuf> {
    let mut directories: Vec<PathBuf> = vec![location.common_directory.join("hooks")];
    if let Some(configured) = &location.configured
        && !directory_is_listed_with(
            identity,
            ceiling,
            directories.as_slice(),
            configured.as_path(),
        )
    {
        directories.push(configured.clone());
    }
    return directories;
}

/// What:
///  Whether `candidate` is one of the directories already listed,
/// judged by the identity the file system gives it,
/// within `ceiling`.
/// Why:
///   Only the file system can say that `redirect/../hooks` and `hooks` are one directory,
/// because a symbolic link
///  in the way decides it:
/// a lexical rewrite of the path removed the component before `..` without asking,
/// and then the
///  scan looked at a directory Git runs no hook in.
///  A spelling whose directory does not exist is kept as given,
/// because one that does not exist holds no hooks either
///  way,
/// and so is one whose resolution gives no answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const same = (realpath(listed)) === (realpath(candidate));
/// ```
fn directory_is_listed_with(
    identity: DirectoryIdentity,
    ceiling: Duration,
    listed: &[PathBuf],
    candidate: &Path,
) -> bool {
    // Two spellings of the same bytes are the same directory without asking the file system.
    let mut others: Vec<PathBuf> = Vec::new();
    for existing in listed {
        if existing.as_path() == candidate {
            return true;
        }
        others.push(existing.clone());
    }
    let named: PathBuf = candidate.to_path_buf();
    let identified: Option<bool> = work_within(ceiling, move || {
        let Some(found) = identity(named.as_path()) else {
            return false;
        };
        for existing in &others {
            if identity(existing.as_path()).as_deref() == Some(found.as_path()) {
                return true;
            }
        }
        return false;
    });
    return identified.unwrap_or(false);
}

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

/// What:
///  Run one Git query in `cwd` and return its standard output as bytes.
/// Why:
///   Locating the repository takes a few small questions,
/// and each failure is reported with Git's own words.
/// A path answer is
///  bytes,
/// not text:
/// a pathname is a byte string,
/// and one that is not UTF-8 is a directory Git runs hooks in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { stdout } = await git(args, { cwd });
/// ```
async fn query(
    context: &GitContext,
    cwd: &Path,
    arguments: &[&str],
) -> Result<Option<Vec<u8>>, String> {
    let request: GitRequest = GitRequest::new(cwd, arguments);
    let output = match run_git_awaiting(context, &request).await {
        Ok(done) => done,
        Err(error) => {
            return Err(format!(
                "git {} could not start: {error}",
                arguments.join(" ")
            ));
        }
    };
    if output.code == Some(1) && arguments.first() == Some(&"config") {
        return Ok(None);
    }
    if !output.succeeded() {
        return Err(format!(
            "git {} failed: {}",
            arguments.join(" "),
            output.error_text()
        ));
    }
    return Ok(Some(output.stdout));
}

/// What:
///  Ask Git for one pathname and read its own answer.
/// Why:
///   Each pathname is asked for alone:
/// a pathname may hold the line feed that separated two answers in one report,
///  and then a shared report cannot be split into them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = await gitQuestion(context, cwd, args);
/// ```
async fn path_answer_question(
    context: &GitContext,
    cwd: &Path,
    arguments: &[&str],
) -> Result<PathBuf, String> {
    let answer: Vec<u8> = query(context, cwd, arguments).await?.unwrap_or_default();
    let value: &[u8] = without_the_terminator(answer.as_slice());
    if value.is_empty() {
        return Err(format!("git {} printed no path", arguments.join(" ")));
    }
    return Ok(path_answer(value));
}

/// What:
///  Locate the hooks of the repository that Git selects from `cwd` and the caller's global options.
/// Why:
///   Git alone knows the common directory (worktrees,
/// `--git-dir`,
/// `GIT_DIR`) and how `core.hooksPath` expands.
///  A relative `core.hooksPath` is relative to where Git runs hooks,
/// which is the worktree root,
/// or the Git
///  directory of a bare repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const location = await locateHooks({ context, cwd });
/// ```
pub async fn locate_hooks(
    context: &GitContext,
    cwd: &Path,
) -> Result<HooksLocation, String> {
    // One question per pathname: a pathname may hold the line feed that a shared report is split at.
    let common: PathBuf = path_answer_question(
        context,
        cwd,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )
    .await?;
    let git_directory: PathBuf = path_answer_question(
        context,
        cwd,
        &["rev-parse", "--path-format=absolute", "--absolute-git-dir"],
    )
    .await?;
    // Every value of the key with its scope, because the wrapper's own command-scope entry is placed last by Git; the
    //  listing is NUL-delimited, so a value holding a line feed stays one value.
    let configured: Option<PathBuf> = match query(
        context,
        cwd,
        &[
            "config",
            "--type=path",
            "--null",
            "--show-scope",
            "--get-all",
            "core.hooksPath",
        ],
    )
    .await?
    {
        Some(listing) => configured_hooks_directory(listing.as_slice()),
        None => None,
    };
    let Some(chosen) = configured else {
        return Ok(HooksLocation {
            common_directory: common.clone(),
            git_directory,
            configured: None,
        });
    };
    if chosen.is_absolute() {
        return Ok(HooksLocation {
            common_directory: common,
            git_directory,
            configured: Some(chosen),
        });
    }
    // A relative value resolves where Git runs hooks; a repository without a worktree has no top level.
    let base: PathBuf = match path_answer_question(
        context,
        cwd,
        &["rev-parse", "--path-format=absolute", "--show-toplevel"],
    )
    .await
    {
        Ok(top) => top,
        Err(_) => git_directory.clone(),
    };
    return Ok(HooksLocation {
        common_directory: common,
        git_directory,
        configured: Some(base.join(chosen)),
    });
}

/// The bytes Git prints for a pathname,
/// and the values of `core.hooksPath`.
use crate::waits_logs_names_and_checksums_used_everywhere::reading_the_pathnames_git_prints_and_the_hook_paths_it_configures::hooks_path_values::{
    configured_hooks_directory,
    path_answer,
    without_the_terminator,
};
use crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::lfs_shims::is_lfs_shim;
use crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::lfs_shims::render_lfs_shims;

/// What:
///  Decide what `git monochromatic-git-policy-cli doctor` prints and exits with,
/// entering the process's runtime once for the whole report.
/// Why:
///   Exit 0 with no output means no traditional hook was found,
/// exit 1 lists each one on standard output,
/// and exit 2
///  reports a repository or a directory that could not be examined.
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
    // What:     the two sections a synchronous caller prints, which are none.
    // Why:      This face is the one a caller that is still synchronous uses, and it prints no host section of its own.
    let sections: TheDoctorsSections<'_> = TheDoctorsSections {
        filesystem: &no_filesystem_section,
        route: &no_route_section,
    };
    return match run_on_runtime(doctor_action_with_sections(context, cwd, None, sections)) {
        Ok(action) => action,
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
/// it reported no top
///  level for a bare repository,
/// so that field is `None` there and no checkout advice is printed.
///  The home is the one the invocation names,
/// which the line about the repository's link to another drive reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckoutViewpoint = { checkout?: string; layout: CheckoutLayout; home?: string };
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
}

/// What:
///  The two host sections the report appends after its notes,
///  each read from the running system by the executable and from a control's
///  own text by a control:
///  the filesystem section and the ZFS route's checks.
/// Why:
///  Both sections read this machine and neither changes its exit status,
///  so both are handed in rather than called:
///  a control's exact output then does not depend on the host it runs on,
///  and no control of this report opens `/dev/zfs` or the route's store.
///  The route's section is printed last,
///  after the filesystem facts a person reads first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheDoctorsSections = { filesystem: (viewpoint: CheckoutViewpoint) => string; route: (viewpoint: CheckoutViewpoint) => string };
/// ```
pub(crate) struct TheDoctorsSections<'a> {
    /// The filesystem section,
    /// which describes the checkout Git named.
    pub filesystem: &'a dyn Fn(&CheckoutViewpoint<'_>) -> String,
    /// The ZFS route's checks,
    /// which read the same checkout's route.
    pub route: &'a dyn Fn(&CheckoutViewpoint<'_>) -> String,
}

/// What:
///  The checkout this command reports on,
/// and its layout,
/// as Git answers them.
/// Why:
///   `git rev-parse --show-toplevel` names a worktree root and fails where there is none (a bare repository),
/// so
///  the section is never pointed at the directory above a Git directory,
/// which is a metadata directory or a bare
///  repository's parent and not a checkout.
///  The Git directory equal to the common one means the command runs in the main worktree;
/// a different one means a
///  linked worktree,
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
///   The synchronous face and a control that judges the hook listing print no
///  route,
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
///  The doctor's ZFS route section read from the running system:
///  one gather of this machine's route facts,
///  one line per check,
///  the words a check this machine refused to prove answered with,
///  and the report of the two known staging forms the store's decision leaves
///  to `doctor` to remove.
/// Why:
///  The checks and their gather were built ahead of the report that prints them,
///  so this is the one call that makes `doctor` their caller,
///  and the only change it makes to the machine is the store's two staging
///  forms.
///  It lives beside the report rather than in the invocation that passes it,
///  because the route's folder and that one are already inside one loop a
///  tolerated allow-list entry records,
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
    return host_route_section_with(
        &crate::extra_working_folders_for_one_project::printing_the_zfs_route_section_from_one_gather_of_facts::the_machines_route_section,
        the_route_applies,
    );
}

/// What:
///  The same section with the gather and that route verdict given.
/// Why:
///  The executable passes the gather this machine answers and the verdict this
///  checkout answers,
///  and a control passes its own text and verdict,
///  so the control that the section is left out where the route cannot apply
///  reads no device on the host it runs on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostRouteSectionWith(section: () => string, theRouteApplies: boolean): string;
/// ```
#[cfg(target_os = "linux")]
pub(crate) fn host_route_section_with(
    section: &dyn Fn() -> String,
    the_route_applies: bool,
) -> String {
    // What: the gathered section, or nothing where the route cannot serve an add on this checkout.
    // Why: a person on another file system would otherwise read forty-odd lines about a route nothing there uses.
    return match the_route_applies {
        true => section(),
        false => String::new(),
    };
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
/// a run that could not examine the
///  repository (status 2) prints none,
/// and the exit status never depends on it.
/// Git selected the common directory
///  (so `-C`,
/// `--git-dir` and linked worktrees are honored),
/// and the caller supplies the text function and the home the invocation names,
/// so the
///  exact-output controls pass one that returns nothing and stay independent of the host.
///
/// What:
///  The parts of the doctor's standard-error explanation:
/// the Git LFS shims it names,
/// and the text sections that follow them.
/// Why:
///   The shims are pathnames and are already the bytes of those pathnames,
/// while each other section is text;
/// one struct keeps the four parts in the order the report prints them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ExplainedReport = { shims: Buffer; notes: string; discarded: string; section: string };
/// ```
struct ExplainedReport<'a> {
    /// The shim explanation,
    /// already the bytes of each pathname it names.
    shims: Vec<u8>,
    /// The notes about the configuration the report read.
    notes: &'a str,
    /// What became of the earlier release's names in the directory.
    discarded: &'a str,
    /// The informational filesystem section,
    /// when the caller supplies one.
    section: &'a str,
}

/// What:
///  The doctor's standard-error explanation as one byte stream.
/// Why:
///   The shims' explanation names pathnames,
/// which are bytes,
/// and every section after it is text,
/// so the report is assembled where the shapes meet rather than spelling a pathname as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.concat([report.shims, Buffer.from(report.notes + report.discarded + report.section)]);
/// ```
fn explained_shim_report(report: ExplainedReport<'_>) -> Vec<u8> {
    let mut explained: Vec<u8> = report.shims;
    for text in [report.notes, report.discarded, report.section] {
        explained.extend_from_slice(text.as_bytes());
    }
    return explained;
}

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
    };
    return doctor_action_with_sections(context, cwd, home, sections).await;
}

/// What:
///  The same report with both host sections the caller supplies,
///  the filesystem facts a person reads first and the ZFS route's checks after
///  them.
/// Why:
///  The executable hands in the two sections it reads from the running system,
///  and a control hands in its own text,
///  so one body decides which lines go where and neither caller can put the
///  route's lines before the filesystem's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function doctorWithSections({ context, cwd, home, sections }): Promise<Finished>;
/// ```
pub(crate) async fn doctor_action_with_sections(
    context: &GitContext,
    cwd: &Path,
    home: Option<&Path>,
    sections: TheDoctorsSections<'_>,
) -> Finished {
    let location: HooksLocation = match locate_hooks(context, cwd).await {
        Ok(found) => found,
        Err(message) => return doctor_failure(message.as_str()),
    };
    // The scan reads directories and shim files under its ceiling (`scan_hooks_directory`), so a mount that stops
    // answering ends the read instead of the report.
    let found: Vec<PathBuf> = match find_traditional_hooks(hook_directories(&location).as_slice()) {
        Ok(listed) => listed,
        Err(error) => {
            return doctor_failure(format!("cannot read a hooks directory: {error}").as_str());
        }
    };
    let mut shims: Vec<PathBuf> = Vec::new();
    let mut hooks: Vec<PathBuf> = Vec::new();
    for path in found {
        match is_lfs_shim(path.as_path()) {
            Ok(true) => shims.push(path),
            Ok(false) => hooks.push(path),
            Err(error) => {
                return doctor_failure(format!("cannot read a hook file: {error}").as_str());
            }
        }
    }
    // The shims are named by the bytes of their pathnames, as the list of other hooks is, so the explanation is bytes too.
    let shim_report: Vec<u8> = if shims.is_empty() {
        Vec::new()
    } else {
        render_lfs_shims(shims.as_slice())
    };
    let findings: ConfigFindings = config_findings(context, cwd).await;
    let notes: String = format!(
        "{}{}",
        render_notes(&findings),
        fsmonitor_report(context, cwd).await
    );
    // A report changes nothing, so the earlier release's names in this directory are read where they are and never moved
    // (`SPEC.md`, section Doctor): moving them is left to the commands that write there.
    let discarded: String = doctor_section(location.common_directory.as_path(), findings.discarded);
    // The host facts read `statfs` and the mount table under their own ceiling, for the checkout Git named.
    let (checkout, layout): (Option<PathBuf>, CheckoutLayout) =
        checkout_of(context, cwd, &location).await;
    let viewpoint: CheckoutViewpoint<'_> = CheckoutViewpoint {
        checkout: checkout.as_deref(),
        layout,
        home,
    };
    // What:     the filesystem section, then the route's section, in the order a person reads them.
    // Why:      The route's checks name the checkout the filesystem section just described, and the route is printed last.
    let section: String = format!(
        "{}{}",
        (sections.filesystem)(&viewpoint),
        (sections.route)(&viewpoint)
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

/// What:
///  The action for a doctor run that could not examine the repository.
/// Why:
///   Status 2 is the wrapper's status for a failure that is not a finding.
/// The command's own prefix is used here and not the wrapper's,
/// so a report that could not be started reads like every other doctor failure
/// (`what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/deciding_what_a_cli_git_command_does.rs`,
/// `plan_doctor`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { code: 2, stdout: '', stderr: `git monochromatic-git-policy-cli doctor: ${message}\n` }
/// ```
pub(crate) fn doctor_failure(message: &str) -> Finished {
    return Finished::explaining(
        ENGINE_FAILURE_EXIT_CODE,
        format!("git monochromatic-git-policy-cli doctor: {message}\n").as_str(),
    );
}

/// Doctor controls stay out of the release executable.
#[cfg(test)]
#[path = "doctor_tests.rs"]
mod tests;
