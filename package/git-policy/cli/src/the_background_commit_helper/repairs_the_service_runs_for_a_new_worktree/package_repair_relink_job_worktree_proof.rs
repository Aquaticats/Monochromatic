//! What:
//!  What a delayed relink proves about the worktree its record names,
//!  before it starts that record's first tool and before every tool after it.
//! Why:
//!  A record outlives the worktree it was written for:
//!  a service that died holds a claim,
//!  a claim that ran out is queued again,
//!  and a person may remove the worktree and put their own directory at that path meanwhile.
//!  The tools rewrite link layouts in place,
//!  so the directory is proved to be a registration of this repository,
//!  or the repository's main checkout whose directory and `.git` directory are the identities the record names,
//!  before any of them starts,
//!  and the answer names what was left exactly as it is.
//!  One record names one directory,
//!  so that directory is held open:
//!  the pointer is read through the descriptor rather than through the path,
//!  and the proof is repeated before every tool,
//!  because the tool before it can take a minute and the path may hold another directory by then.
//!  A worktree removed and added again at the same path before this record was drained is a registration
//!  of this repository too,
//!  and each tool decides its need again from the directory it finds,
//!  so the run there is the one that worktree's own record asks for.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const held = HeldWorktree.open(entry.root);
//! for (const tool of entry.tools) { const refusal = refusalOf(held, item, entry); if (refusal) return refusal; await tool(); }
//! ```

use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_registration_proof::{
    is_absent,
    registration_of_pointer,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::{
    ObjectId,
    identity_of,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
use crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_registration_record::{
    RegistrationRefusal,
    read_record,
};
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::{
    RelinkEntry,
    RelinkProof,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Why this record is not acted on now:
///  it is no longer the directory that was proved to be the record's worktree,
///  or that directory is no longer this repository's registration at that path,
///  or no longer the main checkout whose directory and repository identities the record names.
/// Why:
///   The tools rewrite link layouts in place,
/// so a directory this repository no longer registers there,
/// or whose `.git` folder is not the repository the record names,
/// is left exactly as it is,
/// and one that could not be read now may be readable a moment later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = (held, item, entry) => {
///   if (!held.stillAt(entry.root)) return 'the directory was replaced';
///   if (entry.proof.kind === 'main-checkout') return held.provenAsMainCheckoutOf(item.gitDir, entry.root, entry.proof.checkout, entry.proof.repository).error;
///   return registrationOfPointer(item.gitDir, entry.root, held.pointer()).error;
/// };
/// ```
pub(super) fn refusal_of_a_replaced_or_unregistered_worktree(
    item: &WorkItem,
    entry: &RelinkEntry,
    held: &HeldWorktree,
) -> Option<Verdict> {
    if !held.still_at(entry.root.as_path()) {
        return Some(Verdict::Skipped(format!(
            "{} is no longer the directory this relink was proved on, so it was left exactly as it is",
            entry.root.display()
        )));
    }
    return match entry.proof {
        RelinkProof::LinkedWorktree => {
            // The pointer is read through the descriptor the run holds, while the words name the path the record carries:
            //  `/proc/self/fd/<descriptor>` is nothing the person typed or could look for.
            let pointer: Vec<u8> = match read_record(
                held.inside(".git").as_path(),
                &entry.root.join(".git"),
                "the worktree's pointer",
            ) {
                Ok(bytes) => bytes,
                Err(refusal) => return Some(verdict_for_a_refusal(refusal)),
            };
            match registration_of_pointer(
                item.git_dir.as_path(),
                entry.root.as_path(),
                pointer.as_slice(),
            ) {
                Ok(_registration) => None,
                Err(refusal) => Some(verdict_for_a_refusal(refusal)),
            }
        }
        RelinkProof::MainCheckout {
            checkout,
            repository,
        } => match held.proven_as_main_checkout_of(
            item.git_dir.as_path(),
            entry.root.as_path(),
            checkout,
            repository,
        ) {
            Ok(()) => None,
            Err(refusal) => Some(verdict_for_a_refusal(refusal)),
        },
    };
}

/// What:
///  The verdict one refusal of the registration is.
/// Why:
///   A directory that is no worktree of this repository any more is left exactly as it is and its record is done,
/// while a proof that could not be read for a reason that may pass
/// (a permission,
/// an input-output error,
/// a descriptor table that is full) keeps the record's claim,
/// which queues the same work again when the claim runs out,
/// so a transient refusal costs one try and never the promised repair.
/// The words name the reason the proof gave,
/// so the service's journal says what was left and why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const verdict = (refusal) => refusal.kind === 'not-this-repository'
///   ? { skipped: `this directory is no worktree of the repository any more (${refusal.reason})` }
///   : { retry: `this directory's registration could not be read now (${refusal.reason})` };
/// ```
pub(super) fn verdict_for_a_refusal(refusal: RegistrationRefusal) -> Verdict {
    return match refusal {
        RegistrationRefusal::NotThisRepository(reason) => Verdict::Skipped(format!(
            "this directory is no worktree of the repository any more ({reason}), so it was left exactly as it is"
        )),
        RegistrationRefusal::Undecided(reason) => Verdict::Retry(format!(
            "this directory's registration could not be read now ({reason})"
        )),
    };
}

/// What:
///  The worktree's directory held open for one relink.
/// Why:
///   The record outlives the worktree it was written for,
/// so the run reads the pointer through this descriptor
/// and asks the path again before every tool,
/// and stops the run when the path names another directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = HeldWorktree.open(root); // { directory, identity }
/// if (!held.stillAt(root)) return skipped('the directory was replaced');
/// ```
pub(super) struct HeldWorktree {
    /// The directory's descriptor,
    /// which keeps naming the directory it was opened on.
    directory: std::fs::File,
    /// The identity the directory had when it was opened.
    identity: ObjectId,
    /// The canonical path the descriptor was opened on,
    /// which is what the tools run in and what their root variable names.
    named: PathBuf,
}

impl HeldWorktree {
    /// What:
    ///  Open `root` and take its identity.
    /// Why:
    ///   `open_root` refuses a path reached through a link or by a non-canonical spelling,
    /// which a worktree Git registered under its own canonical path never is,
    /// and it holds the directory so the names inside it are read through this descriptor rather than through the path.
    /// A missing directory is this record's worktree gone,
    /// while a directory the system refused to open for another reason may be readable a moment later.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const held = HeldWorktree.open(root);
    /// ```
    pub(crate) fn open(root: &Path) -> Result<HeldWorktree, RegistrationRefusal> {
        // The record carries the path the add wrote, which a person may spell through a link or a relative segment; the
        //  proof is about one directory, so the path it is about is resolved once and named from there on.
        let named: PathBuf = match std::fs::canonicalize(root) {
            Ok(resolved) => resolved,
            Err(error) if is_absent(&error) => {
                return Err(RegistrationRefusal::NotThisRepository(format!(
                    "{} does not exist ({error})",
                    root.display()
                )));
            }
            Err(error) => {
                return Err(RegistrationRefusal::Undecided(format!(
                    "{} cannot be resolved ({error})",
                    root.display()
                )));
            }
        };
        let directory: std::fs::File =
            match crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root(named.as_path()) {
                Ok(opened) => opened,
                Err(error)
                    if is_absent(&error) || error.kind() == std::io::ErrorKind::InvalidInput =>
                {
                    return Err(RegistrationRefusal::NotThisRepository(format!(
                        "{} is no directory of this repository ({error})",
                        named.display()
                    )));
                }
                Err(error) => {
                    return Err(RegistrationRefusal::Undecided(format!(
                        "{} cannot be opened ({error})",
                        named.display()
                    )));
                }
            };
        return match crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of(&directory) {
            Ok(identity) => Ok(HeldWorktree {
                directory,
                identity,
                named,
            }),
            Err(error) => Err(RegistrationRefusal::Undecided(format!(
                "{} cannot be examined ({error})",
                named.display()
            ))),
        };
    }

    /// The canonical directory the proof is about,
    /// which the tools run in.
    pub(crate) fn path(&self) -> &Path {
        return self.named.as_path();
    }

    /// What:
    ///  The path of `name` inside the held directory,
    ///  addressed through its descriptor.
    /// Why:
    ///   A path such as `<worktree>/.git` is resolved again for every call,
    /// so a directory replaced at that path between two calls would have its own files read.
    /// `/proc/self/fd/<descriptor>/<name>` names the directory that was opened,
    /// whatever its path names later.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const pointerPath = held.inside('.git');
    /// ```
    pub(crate) fn inside(
        &self,
        name: &str,
    ) -> PathBuf {
        return self.descriptor().join(name);
    }

    /// The path that names the held directory itself.
    fn descriptor(&self) -> PathBuf {
        use std::os::unix::io::AsRawFd as _;
        return PathBuf::from(format!("/proc/self/fd/{}", self.directory.as_raw_fd()));
    }

    /// What:
    ///  Prove the held directory is still the main checkout whose repository identities the record names.
    /// Why:
    ///   The record outlives the merge that wrote it,
    ///  so a replacement directory at the checkout's path,
    ///  or a `.git` that is gone or another directory,
    ///  must be refused before any tool starts;
    ///  comparing the held directory and its `.git` folder with the identities the merge recorded catches a replacement
    ///  even when it happened before this service opened the record,
    ///  and the repository path is read again so a record whose repository moved is refused too.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const same = held.identity === checkout && identityOf(openAt(held.dir, '.git')) === repository && realpath(item.gitDir) === join(held.named, '.git') && identityOf(openRoot(realpath(item.gitDir))) === repository;
    /// ```
    pub(super) fn proven_as_main_checkout_of(
        &self,
        repository: &Path,
        root: &Path,
        checkout_identity: ObjectId,
        repository_identity: ObjectId,
    ) -> Result<(), RegistrationRefusal> {
        if self.identity != checkout_identity {
            return Err(RegistrationRefusal::NotThisRepository(format!(
                "{} is no longer the directory the relink record named",
                root.display()
            )));
        }
        let git_directory: std::fs::File = match crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_directory_at(
            &self.directory,
            std::ffi::OsStr::new(".git"),
        ) {
            Ok(opened) => opened,
            Err(error)
                if is_absent(&error) || error.kind() == std::io::ErrorKind::InvalidInput =>
            {
                return Err(RegistrationRefusal::NotThisRepository(format!(
                    "{} is no main checkout of {} ({error})",
                    root.display(),
                    repository.display()
                )));
            }
            Err(error) => {
                return Err(RegistrationRefusal::Undecided(format!(
                    "the .git directory of {} cannot be opened ({error})",
                    root.display()
                )));
            }
        };
        let held_git_identity: ObjectId = match identity_of(&git_directory) {
            Ok(identity) => identity,
            Err(error) => {
                return Err(RegistrationRefusal::Undecided(format!(
                    "the .git directory of {} cannot be examined ({error})",
                    root.display()
                )));
            }
        };
        if held_git_identity != repository_identity {
            return Err(RegistrationRefusal::NotThisRepository(format!(
                "the .git directory of {} is not the repository the relink record named",
                root.display()
            )));
        }
        let named_repository: PathBuf = match std::fs::canonicalize(repository) {
            Ok(resolved) => resolved,
            Err(error) if is_absent(&error) => {
                return Err(RegistrationRefusal::NotThisRepository(format!(
                    "the repository {} of the relink record does not exist ({error})",
                    repository.display()
                )));
            }
            Err(error) => {
                return Err(RegistrationRefusal::Undecided(format!(
                    "the repository {} of the relink record cannot be resolved ({error})",
                    repository.display()
                )));
            }
        };
        let expected_repository: PathBuf = self.named.join(".git");
        if named_repository.as_path() != expected_repository.as_path() {
            return Err(RegistrationRefusal::NotThisRepository(format!(
                "{} is not the main checkout of the repository {} the relink record named",
                root.display(),
                named_repository.display()
            )));
        }
        let opened_repository: std::fs::File = match open_root(named_repository.as_path()) {
            Ok(opened) => opened,
            Err(error) if is_absent(&error) || error.kind() == std::io::ErrorKind::InvalidInput => {
                return Err(RegistrationRefusal::NotThisRepository(format!(
                    "the repository {} of the relink record is no directory ({error})",
                    named_repository.display()
                )));
            }
            Err(error) => {
                return Err(RegistrationRefusal::Undecided(format!(
                    "the repository {} of the relink record cannot be opened ({error})",
                    named_repository.display()
                )));
            }
        };
        let current_repository_identity: ObjectId = match identity_of(&opened_repository) {
            Ok(identity) => identity,
            Err(error) => {
                return Err(RegistrationRefusal::Undecided(format!(
                    "the repository {} of the relink record cannot be examined ({error})",
                    named_repository.display()
                )));
            }
        };
        if current_repository_identity != repository_identity {
            return Err(RegistrationRefusal::NotThisRepository(format!(
                "the repository {} of the relink record is no longer the directory it named",
                named_repository.display()
            )));
        }
        return Ok(());
    }

    /// What:
    ///  Whether `root` still names the directory this was opened on.
    /// Why:
    ///   The proof about the registration is a proof about one directory,
    /// so a tool may only start in it:
    /// a directory removed and replaced at the same path is another directory,
    /// whatever its pointer says.
    /// Three questions are asked because none answers alone:
    /// the descriptor's own name says whether the directory it holds is still the one at that path
    /// (a removed one reads `<path> (deleted)`,
    /// and a renamed one reads its new path),
    /// the record's spelling of the path says whether it still resolves to that directory,
    /// and the identity says whether that name holds the same directory rather than another one whose inode the
    /// filesystem reused.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const same = readlink(held.descriptor) === held.named && realpath(root) === held.named && identityOfPath(held.named) === held.identity;
    /// ```
    pub(super) fn still_at(
        &self,
        root: &Path,
    ) -> bool {
        let descriptor: PathBuf = self.descriptor();
        let Ok(named_at) = std::fs::read_link(descriptor.as_path()) else {
            return false;
        };
        if named_at.as_os_str() != self.named.as_os_str() {
            return false;
        }
        if std::fs::canonicalize(root).ok().as_deref() != Some(self.named.as_path()) {
            return false;
        }
        return crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_add_binding_registration_path::path_identity(
            self.named.as_path(),
        )
        .as_ref()
            == Some(&self.identity);
    }
}
