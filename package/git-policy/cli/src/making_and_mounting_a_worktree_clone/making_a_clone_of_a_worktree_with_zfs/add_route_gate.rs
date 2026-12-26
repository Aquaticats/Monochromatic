//! What:
//!  Which `git worktree add` the ZFS add route serves,
//!  and the facts the route
//!  then uses:
//!  the checkout's dataset and pool,
//!  the clone container,
//!  the slot and its name.
//! Why:
//!  The route is wired into the wrapper's one add path,
//!  and it must serve nothing else:
//!  an add on another filesystem,
//!  or in a checkout that is not the dataset the design pins,
//!  takes the route it took before,
//!  exactly as today (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Dataset and path layout").
//!  The checkout's dataset is the gate the plan names without a word of its own:
//!  the route needs `monochromatic-git-checkout` mounted at the source,
//!  which only plan step 19's one-time migration makes,
//!  so no person meets the route before that step
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 19).
//!  A checkout on a ZFS mount of another leaf name,
//!  which is this machine
//!  before the migration,
//!  keeps Git's own checkout.
//!  The decision takes the two facts a host cannot fake (the filesystem kind
//!  and the dataset lookup) as a value,
//!  so every branch is a control on any machine.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const facts = theRoutesAdd(identity, destination, mounts); // null: the ordinary add
//! ```

use super::add_slot_name_for_a_new_clone::slot_of_a_new_clone;
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::{
    FilesystemKind,
    filesystem_kind,
};
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitRequest,
};
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_repository_path::filesystem_path;
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::MountedDatasets;
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::the_designs_datasets_in_the_mount_table::{
    the_checkout_dataset_at,
    the_designs_container_beside,
};
use std::path::{
    Path,
    PathBuf,
};

/// The folder,
/// below the checkout,
/// that holds every worktree the route makes.
pub const WORKTREES_FOLDER: &str = "worktrees";

/// The wrapper's own folder below the checkout,
/// which holds the worktrees folder.
pub const WRAPPER_FOLDER_BELOW_THE_CHECKOUT: &str = ".claude";

/// What:
///  What a checkout's mount says about the design's dataset.
/// Why:
///  The decision below is a function of this answer,
///  so the mount read and the rule stay apart and every rule's branch is a host control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckoutMount = { kind: 'not-zfs' } | { kind: 'other-dataset' } | { kind: 'the-designs'; dataset: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CheckoutMount {
    /// The source is not on ZFS at all.
    NotZfs,
    /// The source is on a ZFS dataset of another leaf name,
    /// or on no dataset.
    OtherDataset,
    /// The source is the design's checkout dataset.
    TheDesigns {
        /// The dataset's name.
        dataset: String,
    },
}

/// What:
///  Everything the route reads once and passes to every step after it.
/// Why:
///  A step that recomputed one of these could disagree with the step before it,
///  and the record names all of them,
///  so one value carries the facts the gate proved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RouteFacts = { sourceRoot; commonDir; gitDir; destination; slot; checkoutDataset; containerDataset; pool };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RouteFacts {
    /// The main checkout's root,
    /// where the dataset is mounted.
    pub source_root: PathBuf,
    /// The repository's common Git directory.
    pub common_dir: PathBuf,
    /// The main checkout's own Git directory,
    /// which is the common one.
    pub git_dir: PathBuf,
    /// The destination the person's command names.
    pub destination: PathBuf,
    /// The destination's last name,
    /// which keys every record.
    pub slot: String,
    /// The dataset mounted at the source root.
    pub checkout_dataset: String,
    /// The sibling container the clones are made in.
    pub container_dataset: String,
    /// The pool that holds the checkout,
    /// which a snapshot set names.
    pub pool: String,
}

impl RouteFacts {
    /// The path of the `.claude/worktrees` folder the destination lies in.
    pub fn worktrees_parent(&self) -> PathBuf {
        return self
            .source_root
            .join(WRAPPER_FOLDER_BELOW_THE_CHECKOUT)
            .join(WORKTREES_FOLDER);
    }

    /// The dataset name of the clone this add will make for this slot.
    pub fn clone_dataset(&self) -> String {
        return format!("{}/{slot}", self.container_dataset, slot = self.slot);
    }

    /// Whether the destination rule holds for the design's route.
    ///
    /// # Errors
    /// The destination is not a direct child of the worktrees folder.
    pub fn proves_it_can_serve(&self) -> Result<(), String> {
        if self.destination.parent() != Some(self.worktrees_parent().as_path()) {
            return Err(format!(
                "the destination {} is not a direct child of {}, so the ZFS clone route cannot key its record by the slot",
                self.destination.display(),
                self.worktrees_parent().display()
            ));
        }
        return Ok(());
    }
}

/// What:
///  Whether the destination is the shape the route serves:
///  a direct child of `<source>/.claude/worktrees`.
/// Why:
///  The design puts every managed clone at that path,
///  and a record is keyed by the slot's last name,
///  so an add anywhere else is not this route's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mine = destination.parent === join(sourceRoot, '.claude', 'worktrees');
/// ```
pub fn destination_is_the_routes_slot(
    source_root: &Path,
    destination: &Path,
) -> bool {
    let parent: PathBuf = source_root
        .join(WRAPPER_FOLDER_BELOW_THE_CHECKOUT)
        .join(WORKTREES_FOLDER);
    return destination.parent() == Some(parent.as_path()) && destination.file_name().is_some();
}

/// What:
///  The main checkout whose dataset the ZFS clone route snapshots,
///  for an add typed in the main checkout or in one of its linked worktrees.
/// Why:
///  A linked worktree's own dataset is a clone (or an ordinary directory inside the main dataset),
///  while the route's origin snapshot,
///  capture,
///  mount handler and readiness record all belong to
///  the main checkout dataset;
///  taking the main checkout as the source keeps one route for both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mainRoot = identity.kind === 'linked-worktree' ? parent(identity.commonDir) : identity.worktreeRoot;
/// ```
fn main_checkout_root_of(identity: &WorktreeIdentity) -> Option<PathBuf> {
    return match identity {
        WorktreeIdentity::MainWorktree {
            worktree_root,
            ..
        } => Some(worktree_root.clone()),
        WorktreeIdentity::LinkedWorktree {
            common_dir,
            ..
        } => {
            if common_dir.file_name() != Some(std::ffi::OsStr::new(".git")) {
                return None;
            }
            return common_dir.parent().map(Path::to_path_buf);
        }
        WorktreeIdentity::BareRepository {
            ..
        }
        | WorktreeIdentity::OutsideWorktree => None,
    };
}

/// What:
///  The ignored roots that stand only in the invoking linked worktree,
///  and not at the same relative path in the main checkout.
/// Why:
///  The clone is made from the main checkout's snapshot,
///  so an ignored file that only the linked
///  worktree holds would be missing from the new worktree although today's add copies it;
///  the route declines such an add and the ordinary add copies the linked worktree's ignored
///  state as before,
///  with the reason in the timing record.
///
/// # Errors
/// The linked worktree or main checkout could not be listed.
pub fn ignored_roots_only_in_the_linked_worktree(
    context: &GitContext,
    linked_root: &Path,
    main_root: &Path,
) -> Result<Vec<Vec<u8>>, String> {
    let request: GitRequest = GitRequest {
        cwd: linked_root.to_path_buf(),
        arguments: vec![
            "ls-files".into(),
            "--others".into(),
            "--ignored".into(),
            "--exclude-standard".into(),
            "--directory".into(),
            "-z".into(),
        ],
        without_prefix: true,
        ..GitRequest::default()
    };
    let output = run_git(context, &request).map_err(|error| return error.to_string())?;
    if output.code != Some(0) {
        return Err(format!(
            "Git could not list the linked worktree's ignored roots: {}",
            String::from_utf8_lossy(output.stderr.as_slice())
        ));
    }
    let mut missing: Vec<Vec<u8>> = Vec::new();
    for field in output.stdout.split(|byte| return *byte == 0u8) {
        if field.is_empty() {
            continue;
        }
        let root: &[u8] = field.strip_suffix(b"/").unwrap_or(field);
        let at_main = filesystem_path(main_root, root).map_err(|error| return error.0)?;
        if !at_main.exists() {
            missing.push(root.to_vec());
        }
    }
    return Ok(missing);
}

/// What:
///  The route's facts from the facts the caller read,
///  or nothing when the add is not the route's,
///  or the refusal that stops the add.
/// Why:
///  The caller makes the two host reads (the filesystem kind and the mount lookup) and this rule decides,
///  so a control supplies both answers and no control needs a pool.
///
/// # Errors
/// The checkout is the design's dataset but the destination breaks the route's shape,
/// or its name is no slot.
pub fn decide_the_routes_add(
    identity: &WorktreeIdentity,
    destination: &Path,
    checkout: &CheckoutMount,
) -> Result<Option<RouteFacts>, String> {
    let Some(worktree_root) = main_checkout_root_of(identity) else {
        return Ok(None);
    };
    let common_dir: &Path = match identity {
        WorktreeIdentity::MainWorktree {
            common_dir,
            ..
        }
        | WorktreeIdentity::LinkedWorktree {
            common_dir,
            ..
        } => common_dir.as_path(),
        _ => return Ok(None),
    };
    let CheckoutMount::TheDesigns {
        dataset,
    } = checkout
    else {
        return Ok(None);
    };
    if !destination_is_the_routes_slot(worktree_root.as_path(), destination) {
        return Ok(None);
    }
    let container_dataset: String = match the_designs_container_beside(dataset.as_str()) {
        Ok(container) => container,
        Err(refusal) => {
            return Err(format!(
                "the checkout dataset `{dataset}` names no sibling clone container ({refusal:?}), so the ZFS clone route cannot name where the clone goes"
            ));
        }
    };
    let pool: String = match dataset.split_once('/') {
        Some((pool, _rest)) => String::from(pool),
        None => dataset.clone(),
    };
    // What: the slot the destination names for the clone this add makes,
    //       or the sentence that refuses the name.
    // Why:  the record family and the clone's dataset are both keyed by it,
    //       and the clone's dataset is `<container>/<slot>`.
    //       So the pool's own refusal is answered here,
    //       where the add names it,
    //       rather than at the step that asks for the clone after the claim.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const slot = slotOfANewClone(destination, join(worktreeRoot, '.claude', 'worktrees'));
    // ```
    let slot: String = slot_of_a_new_clone(
        destination,
        worktree_root
            .join(WRAPPER_FOLDER_BELOW_THE_CHECKOUT)
            .join(WORKTREES_FOLDER)
            .as_path(),
    )?;
    let facts: RouteFacts = RouteFacts {
        source_root: worktree_root.clone(),
        common_dir: common_dir.to_path_buf(),
        git_dir: common_dir.to_path_buf(),
        destination: destination.to_path_buf(),
        slot,
        checkout_dataset: dataset.clone(),
        container_dataset,
        pool,
    };
    facts.proves_it_can_serve()?;
    return Ok(Some(facts));
}

/// What:
///  The route's facts for one add,
///  reading the two host facts first.
/// Why:
///  The wrapper's add path asks this once.
///  `Ok(None)` keeps the ladder and the copy exactly as they were.
///
/// # Errors
/// The rule refused the add.
pub fn the_routes_add(
    identity: &WorktreeIdentity,
    destination: &Path,
    mounts: &dyn MountedDatasets,
) -> Result<Option<RouteFacts>, String> {
    return match the_routes_add_answered(identity, destination, mounts)? {
        RouteGate::Served(facts) => Ok(Some(facts)),
        RouteGate::NotThisRoute(_reason) => Ok(None),
    };
}

/// What:
///  One add's gate answer:
///  the route's facts,
///  or the reason this route does not serve it.
/// Why:
///  The timing record names why an add made no clone,
///  so the gate carries the reason the ordinary path records.
pub enum RouteGate {
    /// The route serves this add.
    Served(RouteFacts),
    /// The ordinary path serves this add;
    /// the sentence says why no clone is made.
    NotThisRoute(String),
}

/// What:
///  The route's facts for one add,
///  or the reason the route leaves it to the ordinary path.
/// Why:
///  This is `the_routes_add` with the reason kept,
///  because a person's timing record has to say why no clone was made.
///
/// # Errors
/// The rule refused the add.
pub fn the_routes_add_answered(
    identity: &WorktreeIdentity,
    destination: &Path,
    mounts: &dyn MountedDatasets,
) -> Result<RouteGate, String> {
    let Some(worktree_root) = main_checkout_root_of(identity) else {
        return Ok(RouteGate::NotThisRoute(String::from(
            "the add does not run in the main checkout or a linked worktree of its repository",
        )));
    };
    // The destination's shape decides first, so an add anywhere else pays neither the `statfs` below nor the mount-table read.
    if !destination_is_the_routes_slot(worktree_root.as_path(), destination) {
        return Ok(RouteGate::NotThisRoute(format!(
            "the destination {} is not a direct child of the worktrees folder below the main checkout {}",
            destination.display(),
            worktree_root.display()
        )));
    }
    // One `statfs` keeps every add on another filesystem off the mount-table read.
    let checkout: CheckoutMount = match filesystem_kind(worktree_root.as_path()) {
        Ok(FilesystemKind::Zfs) => match the_checkout_dataset_at(worktree_root.as_path(), mounts) {
            Ok(dataset) => CheckoutMount::TheDesigns {
                dataset,
            },
            // A ZFS mount of another leaf name is this machine before the
            // migration, and it keeps Git's own checkout.
            Err(_another_dataset) => CheckoutMount::OtherDataset,
        },
        _ => CheckoutMount::NotZfs,
    };
    return match decide_the_routes_add(identity, destination, &checkout)? {
        Some(facts) => Ok(RouteGate::Served(facts)),
        None => Ok(RouteGate::NotThisRoute(format!(
            "the main checkout {} is not the design's ZFS checkout dataset",
            worktree_root.display()
        ))),
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_route_gate_tests.rs"]
mod tests;
