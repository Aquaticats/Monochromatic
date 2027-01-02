//! What:
//!  A merge that changes `pnpm-lock.yaml` hands the merged worktree's package relink to the commit service.
//! Why:
//!   Issue 7043:
//!  a worktree made before a lock change kept its old `node_modules` after it merged `main`,
//!  so checks there ran against packages older than the lock and a generated dependency file went stale.
//!  The add already hands a new worktree's relink to the commit service;
//!  a merge that changed the lock does the same for the worktree it merged into,
//!  whether that is a linked worktree or the main checkout,
//!  and says the service will bring its packages up to the lock while a service holds the record or leaves it queued,
//!  and names the manual command to have them at once if it has not brought them yet,
//!  or the manual command alone when no service can take the record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! relocateAfterAMerge({ context, identity, window, code }); // queue pnpm install --offline --frozen-lockfile when the lock changed
//! ```

/// Import the merge's before-head and the worktree roots its identity carries.
/// What:
///     `LandedWindow` is the branch as a merge found it,
///     and `head_of`/`current_root`/`common_directory` read the branch now and the two roots of a worktree.
/// Why:
///     The merge alone sees the commit before and after,
/// so only it can ask whether the lock moved in this merge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LandedWindow, headOf, currentRoot, commonDirectory } from './worktree_landed_after_a_merge';
/// ```
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_after_a_merge::{
    LandedWindow,
    common_directory,
    current_root,
    head_of,
};
/// Import the shape that says whether a worktree is the main checkout or a linked one.
/// What:
///     `WorktreeIdentity` is the repository shape the invocation selected,
///     including the linked worktree whose `.git` pointer the relink record proves.
/// Why:
///     Only a linked worktree passes the relink record's registration proof,
///     so the main checkout is told plainly instead of queuing work the service would skip.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WorktreeIdentity } from './worktree_identity';
/// ```
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
/// Import the environment the program builds for one repair.
/// What:
///     `the_environment_of_this_process` reads the person's search path and start directory once.
/// Why:
///     The relink record must name the search path the person's command used,
///     because the service is a resident process whose own path may hold another pnpm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theEnvironmentOfThisProcess } from './package_repair_relink_job';
/// ```
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_job::the_environment_of_this_process;
/// Import the hand-over that writes and wakes one relink record.
/// What:
///     `hand_over_to_the_service` writes the record,
/// wakes the service,
/// and waits for its claim.
/// Why:
///     The merge does not run pnpm itself,
///     so the same frozen offline install the add hands over is what brings the worktree's links up to the merged lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { handOverToTheService } from './package_repair_relink';
/// ```
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink::hand_over_to_the_service;
/// Import the relink record and the search path it carries.
/// What:
///     `RelinkEntry` is the worktree,
/// search path and tools a service record asks for,
///     and `SearchPathOfTheAdd` keeps the three answers a search path can have.
/// Why:
///     The service reads only the record,
/// so the merge must spell the worktree and pnpm's tool name there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RelinkEntry, SearchPathOfTheAdd } from './package_repair_relink_record';
/// ```
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::{
    RelinkEntry,
    RelinkProof,
    SearchPathOfTheAdd,
};
/// Import the one diagnostic log this crate writes.
/// What:
///     `debug` writes a line for the wrapper's log without changing standard output or error.
/// Why:
///     A Git read that could not answer leaves the merge untouched and leaves a record of why the relink check stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { debug } from './debug_and_warning_lines_on_standard_error';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// Import the Git context,
/// request and captured output types.
/// What:
///     `GitContext` is the real Git and its overlay,
///     `GitRequest` is one argument list run in one directory,
///     and `GitOutput` is its exit code and two streams.
/// Why:
///     The lock comparison is one captured Git start after the merge has moved `HEAD`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GitContext, GitRequest, GitOutput } from './transaction_git_request_and_reply_types';
/// ```
/// The request with its pathspecs declared the wrapper's own.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments_pathspec_modes::own_pathspecs;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
/// Import the captured-output runner for a transaction Git start.
/// What:
///     `run_git` runs one request with the wrapper's hooks off and returns its exit code and streams.
/// Why:
///     The lock comparison asks Git,
/// which knows whether the merge changed the path,
///     rather than reading two blobs in this process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGit } from './transaction_git';
/// ```
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
/// Import the command a person runs when no service took the relink.
/// What:
///     `manual_command` prints `pnpm --dir <worktree> install --offline --frozen-lockfile` with the path quoted.
/// Why:
///     A worktree whose service record was not taken must still be told plainly how to bring its packages up to date.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { manualCommand } from './package_repair_pnpm';
/// ```
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_pnpm::manual_command;
/// Import the tool name a relink record asks for.
/// What:
///     `RelinkTool::Pnpm` is the one tool this merge's lock change needs relinked.
/// Why:
///     The toolchain lock is another file,
/// and this check moves only the packages `pnpm-lock.yaml` installs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RelinkTool } from './package_repair_relink_here';
/// ```
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_relink_here::RelinkTool;
/// Import the environment one repair's tools read.
/// What:
///     `RepairEnvironment` holds the search path and the start directory the service's pnpm inherits.
/// Why:
///     The merge builds the same value the add builds,
/// so the record carries the person's path rather than the service's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RepairEnvironment } from './package_repair_request';
/// ```
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairEnvironment;
/// Import the guard that a node_modules directory lies inside its worktree.
/// What:
///     `is_inside_the_worktree` follows links and answers whether the directory an install would rewrite is the worktree's.
/// Why:
///     A `node_modules` linked to another checkout must be left alone,
///     and the merge must not promise a relink that the repair will decline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isInsideTheWorktree } from './package_repair_touches_only_its_own_worktree';
/// ```
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_touches_only_its_own_worktree::is_inside_the_worktree;
/// Import the identity a filesystem path names now without following its final link.
/// What:
///     `path_identity` answers the device,
///     inode and birth time of the entry at a path.
/// Why:
///     The main checkout's record carries the identities of the checkout and repository it proved,
///     so the service can refuse a replacement directory at either path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pathIdentity } from './worktree_add_binding_registration_path';
/// ```
use crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_add_binding_registration_path::path_identity;
/// Import owned operating-system text for Git arguments.
/// What:
///     `OsString` is the owned byte-preserving form of one argument and `OsStr` is its borrowed form.
/// Why:
///     The commit names and the lockfile path travel as arguments without UTF-8 loss.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // string[] on a platform whose paths are bytes.
/// ```
use std::ffi::OsString;
/// Import the write call for the person's standard error.
/// What:
///     `Write` is the trait that gives a stream `write_all`.
/// Why:
///     The merge's own report owns standard output,
/// so the relink notice goes to standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.stderr.write(text)
/// ```
use std::io::Write;
/// Import the borrowed and owned filesystem path types.
/// What:
///     `Path` is a borrowed path and `PathBuf` owns one.
/// Why:
///     The symlink,
/// worktree root and search entries are paths this check joins and reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // string, with a separate owned form when it is built.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Tag used for diagnostics from this module.
const TAG: &str = "worktreePackagesFollowLock";

/// The lockfile whose movement changes what packages a worktree must have installed.
const LOCKFILE: &str = "pnpm-lock.yaml";

/// The folder pnpm links packages into and the relink rewrites.
const MODULES: &str = "node_modules";

/// What:
///  Whether one merge changed `pnpm-lock.yaml` between the branch before and the branch after.
/// Why:
///   A merge of unrelated files must not start an install,
///  while a merge that moved the lock must,
///  and Git's own difference between the two commits is the one answer to both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockChanged(context, root, before, now): boolean {
///   const out = runGit(context, gitRequest(root, ['diff', '--name-only', '--no-renames', before, now, '--', 'pnpm-lock.yaml']));
///   return out.code === 0 && out.stdout.length > 0;
/// }
/// ```
fn lock_changed(
    context: &GitContext,
    root: &Path,
    before: &str,
    now: &str,
) -> bool {
    // What: the six words of one `git diff` that names changed paths between the two commits, limited to the lockfile.
    // Why:  `--no-renames` keeps a lockfile replaced by another file reported as a change of that path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments = ['diff', '--name-only', '--no-renames', before, now, '--', 'pnpm-lock.yaml'];
    // ```
    let arguments: Vec<OsString> = [
        OsString::from("diff"),
        OsString::from("--name-only"),
        OsString::from("--no-renames"),
        OsString::from(before),
        OsString::from(now),
        OsString::from("--"),
        OsString::from(LOCKFILE),
    ]
    .to_vec();
    // What: the request that reads the diff with this wrapper's own literal pathspec.
    // Why:  a pathspec mode the person set must not widen or narrow the one lockfile this check names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = ownPathspecs(gitRequest(root, arguments));
    // ```
    let request: GitRequest = own_pathspecs(GitRequest::new(root, arguments.as_slice()));
    // What: Git's answer, or the error of a Git that could not start.
    // Why:  a failed read is logged and answers no change, so it never fails the merge.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let output: GitOutput;
    // try { output = runGit(context, request); } catch (error) { debug(TAG, ...); return false; }
    // ```
    let output: GitOutput = match run_git(context, &request) {
        Ok(finished) => finished,
        Err(error) => {
            debug(
                TAG,
                format!("Git could not compare {LOCKFILE} across the merge ({error})").as_str(),
            );
            return false;
        }
    };
    // What: whether Git exited zero with at least one changed path printed.
    // Why:  a nonzero status proves nothing about the lock, and an empty listing proves it did not change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return output.code === 0 && output.stdout.length > 0;
    // ```
    if output.code != Some(0) || output.stdout.is_empty() {
        debug(
            TAG,
            format!(
                "Git could not list a change of {LOCKFILE} across the merge: {}",
                String::from_utf8_lossy(output.stderr.as_slice()).trim()
            )
            .as_str(),
        );
        return false;
    }
    return true;
}

/// What:
///  Write one notice line to standard error.
/// Why:
///   The merge's own output owns standard output,
///  and a closed standard error must not change the merge's exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tell(text: string) { try { process.stderr.write(text); } catch {} }
/// ```
fn tell(text: &str) {
    // What: this process's standard error stream.
    // Why:  every notice of the wrapper reaches the person there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stderr = process.stderr;
    // ```
    let mut stderr: std::io::Stderr = std::io::stderr();
    // What: the one line, with the write's refusal discarded.
    // Why:  a merge that landed must not fail because its notice had nowhere to go.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { stderr.write(text); } catch {}
    // ```
    let _written = stderr.write_all(text.as_bytes());
}

/// What:
///  Tell the person this merge left the installed packages possibly stale and name the command that updates them.
/// Why:
///  A worktree shape whose proof this release cannot carry is answered plainly rather than queued as work the service
///  would decline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tellStale(root, manual) { tell(`monochromatic-git-policy-cli: this merge changed pnpm-lock.yaml, so the packages installed in ${root} may be stale; run ${manual} to bring them up to date.\n`); }
/// ```
fn tell_stale(
    root: &Path,
    manual: &str,
) {
    tell(
        format!(
            "monochromatic-git-policy-cli: this merge changed {LOCKFILE}, so the packages installed in {} may be stale; run {manual} to bring them up to date.\n",
            root.display()
        )
        .as_str(),
    );
}

/// What:
///  Hand one merged worktree's package relink to the commit service when the merge moved its lock,
///  or say plainly that its packages are stale and the command that brings them up to date.
/// Why:
///   Issue 7043:
///  a worktree made before a lock change kept its old `node_modules` after merging `main`,
///  and issue 7376:
///  the same merge in the main checkout left its packages stale.
///  A linked worktree and the main checkout take the same relink record ending as a new one,
///  each carrying the proof of the worktree shape it is;
///  while a service holds the record or leaves it queued after reading the wake,
///  the merge says the service will bring the packages up to the lock,
///  where its record shows that it has,
///  and the command to have them at once if it has not;
///  only a merge no service can take prints the manual command instead of starting a tool inside the merge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packagesFollowTheLockAMergeBrought({ context, identity, window, code }) {
///   if (code !== 0) return;
///   const root = currentRoot(identity); if (!root) return;
///   if (!exists(root + '/pnpm-lock.yaml') || !isDirInside(root, root + '/node_modules')) return;
///   const now = headOf(context, identity); if (!now || now === window.before) return;
///   if (!lockChanged(context, root, window.before, now)) return;
///   try { const record = handOverToTheService(entryFor(root, proofOf(identity))); tell(queuedLine(root, record)); }
///   catch (notTaken) { tell(staleLine(root, notTaken.reason)); }
/// }
/// ```
pub(crate) fn packages_follow_the_lock_a_merge_brought(
    context: &GitContext,
    identity: &WorktreeIdentity,
    window: &LandedWindow,
    code: i32,
) {
    // What: nothing to do for a merge that failed or did not conclude.
    // Why:  a failed merge changed no branch and a conflict must stay untouched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (code !== 0) return;
    // ```
    if code != 0 {
        return;
    }
    // What: the worktree top level this merge ran in, or nothing for a bare repository.
    // Why:  the lockfile and the installed packages are files of a worktree and nowhere else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = currentRoot(identity); if (!root) return;
    // ```
    let Some(root): Option<PathBuf> = current_root(identity) else {
        return;
    };
    // What: the lockfile and the installed modules at the worktree's top.
    // Why:  a worktree holding either no lockfile or no node_modules has no installed layout this merge can make stale.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lockfile = join(root, 'pnpm-lock.yaml');
    // const modules = join(root, 'node_modules');
    // ```
    let lockfile: PathBuf = root.join(LOCKFILE);
    let modules: PathBuf = root.join(MODULES);
    // What: whether the layout exists and points inside this worktree.
    // Why:  a node_modules that is a link out of the worktree belongs to the checkout it names and no install may rewrite it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!stat(lockfile).isFile() || !stat(modules).isDirectory() || !isInsideTheWorktree(root, modules)) return;
    // ```
    if !lockfile.is_file()
        || !modules.is_dir()
        || !is_inside_the_worktree(root.as_path(), modules.as_path())
    {
        return;
    }
    // What: the commit this worktree holds after the merge.
    // Why:  the relink is for a merge that moved the branch, so an unchanged head starts no comparison.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now = headOf(context, identity); if (!now || now === window.before) return;
    // ```
    let Some(now): Option<String> = head_of(context, identity) else {
        return;
    };
    if now == window.before {
        return;
    }
    // What: whether the merge moved `pnpm-lock.yaml` between the two heads.
    // Why:  a merge that left the lock at the same bytes needs no install and prints nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!lockChanged(context, root, window.before, now)) return;
    // ```
    if !lock_changed(
        context,
        root.as_path(),
        window.before.as_str(),
        now.as_str(),
    ) {
        return;
    }
    // What: the command a person runs to bring this worktree's packages up to its lock by hand.
    // Why:  the notice names it whenever the service could not take the relink or the main checkout has no linked registration.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const manual = manualCommand(root);
    // ```
    let manual: String = manual_command(root.as_path());
    // What: the repository's common Git directory, which owns the service queue the record is written into.
    // Why:  a record is filed beside the common directory, so a linked worktree cannot use its own administrative directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const common = commonDirectory(identity); if (!common) return;
    // ```
    let Some(common): Option<PathBuf> = common_directory(identity) else {
        return;
    };
    // What: which worktree proof the record carries, from the shape Git reported for this worktree.
    // Why:  a linked worktree is proved by its pointer and registration,
    //  while the main checkout is proved by the identities of its own directory and its `.git` directory;
    //  a main checkout reached through a separate Git directory has no `.git` folder to prove, so today's manual line stays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let proof: RelinkProof;
    // if (identity.kind === 'linked-worktree') proof = 'linked-worktree';
    // else if (identity.kind === 'main-worktree' && commonDir === join(identity.worktreeRoot, '.git') && isDirectory(join(identity.worktreeRoot, '.git'))) {
    //   const checkout = identityOf(identity.worktreeRoot); const repository = identityOf(commonDir);
    //   if (!checkout || !repository) { tellStale(root, manual); return; }
    //   proof = { kind: 'main-checkout', checkout, repository };
    // } else { tellStale(root, manual); return; }
    // ```
    let proof: RelinkProof = match identity {
        WorktreeIdentity::LinkedWorktree {
            ..
        } => RelinkProof::LinkedWorktree,
        WorktreeIdentity::MainWorktree {
            worktree_root,
            ..
        } => {
            let main_git: PathBuf = worktree_root.join(".git");
            let main_git_is_a_directory: bool = match std::fs::symlink_metadata(main_git.as_path())
            {
                Ok(metadata) => metadata.is_dir(),
                Err(_) => false,
            };
            if main_git.as_path() != common.as_path() || !main_git_is_a_directory {
                tell_stale(root.as_path(), manual.as_str());
                return;
            }
            let (Some(checkout_identity), Some(repository_identity)) = (
                path_identity(root.as_path()),
                path_identity(common.as_path()),
            ) else {
                tell_stale(root.as_path(), manual.as_str());
                return;
            };
            RelinkProof::MainCheckout {
                checkout: checkout_identity,
                repository: repository_identity,
            }
        }
        WorktreeIdentity::BareRepository {
            ..
        }
        | WorktreeIdentity::OutsideWorktree => {
            tell_stale(root.as_path(), manual.as_str());
            return;
        }
    };
    // What: the environment whose search path the service's pnpm must use.
    // Why:  the service runs in another session and its own path may hold no pnpm or another one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = theEnvironmentOfThisProcess();
    // ```
    let environment: RepairEnvironment = the_environment_of_this_process();
    // What: the search-path answer the record carries.
    // Why:  an unset search path is different from one recorded before this release, so both travel explicitly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const searchPath = environment.searchPath === undefined ? unset : { kind: 'set', path: environment.searchPath };
    // ```
    let search_path: SearchPathOfTheAdd = match environment.search_path.as_ref() {
        None => SearchPathOfTheAdd::Unset,
        Some(path) => SearchPathOfTheAdd::Set(path.clone()),
    };
    // What: the one relink record this merge asks the service for.
    // Why:  pnpm alone installs the packages the lock names, and the record names the worktree it serves and how the service proves it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entry = { root, searchPath, tools: ['pnpm'], proof };
    // ```
    let entry: RelinkEntry = RelinkEntry {
        root: root.clone(),
        search_path,
        tools: vec![RelinkTool::Pnpm],
        proof,
        same_allowance_as: None,
    };
    // What: the record a service holds or left queued, or why no service can take it.
    // Why:  the merge reports which happened without failing or starting pnpm inside itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = handOverToTheService({ realGit: context.realGit, commonDir: common, destination: root, entry, start: environment.startDirectory });
    // ```
    match hand_over_to_the_service(
        context.real_git.as_path(),
        common.as_path(),
        root.as_path(),
        &entry,
        &environment.start_directory,
    ) {
        Ok(record) => tell(
            format!(
                "monochromatic-git-policy-cli: this merge changed {LOCKFILE}, so the commit service will bring the packages of {} up to the lock; its record {} shows its progress in {}/{{pending,claimed,done,failed}}, and done there means the packages are up to date; if they are not up to date yet and you want them at once, run {manual}.\n",
                root.display(),
                record.id,
                record.work_dir.display()
            )
            .as_str(),
        ),
        Err(not_taken) => tell(
            format!(
                "monochromatic-git-policy-cli: this merge changed {LOCKFILE}, and the packages installed in {} are stale because no commit service can take the relink ({}); run {manual} to bring them up to date.\n",
                root.display(),
                not_taken.reason.replace('\n', " ")
            )
            .as_str(),
        ),
    }
}
