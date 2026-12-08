//! What:
//!  Creates the shadow repository of one published transaction:
//!       an empty bare repository,
//!       its config and alternates,
//!       the linked shared entries,
//!       the conclusion state,
//!       and the ref snapshot.
//! Why:
//!  The shadow is a separate repository rather than a registered worktree,
//!  so `git worktree list` never shows it and preparation creates no ref in the real repository.
//!  Its object store receives the objects native `git commit` writes,
//!  and its alternates name the real object directory,
//!  so a real `git prune` cannot delete a pending commit.
//!  The private files it makes and the facts it is made from are in sibling modules,
//!  re-exported here under the paths they had,
//!  and the checks and parts that belong to one commit alone are in
//!  `shadow_create_for_one_commit.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await createShadowRepository({ gitPath, cwd, capture, transactionId, transactionDirectory });
//! ```

/// Invocation capture.
use crate::commit::capture_invocation::InvocationCapture;
/// The build phase's stretches,
/// which the creation marks as it goes.
use crate::commit::commit_build_part_durations::BuildPartClock;
/// What a connection to a socket that takes no connection costs.
use crate::foundation::unix_socket_connect_within_a_deadline::connect_within;
/// A reader of the answers,
/// and the failure of a socket that closed.
use crate::service::service_client_listen_and_ask_to_retire::read_message;
/// The span one ask has, from the connection to the last byte of its answer.
use crate::service::service_client_shadow_hand_out::DRAWN_ANSWER_DEADLINE;
use crate::service::service_protocol_encode_client_messages::encode_client;
/// One line of the protocol in each direction.
use crate::service::service_protocol_messages_and_name_checks::{
    ClientMessage,
    ServiceMessage,
};
/// Where the service listens.
use crate::service::service_server_socket_binding::Bind;
use crate::shadow::shadow_create_for_one_commit::may_be_handed_a_tree;
use crate::shadow::shadow_create_for_one_commit::{
    carry_the_commit_parts,
    conclusion_state_present,
};
/// The private parent of a shadow.
use crate::shadow::shadow_create_private_storage::create_parent;
use crate::shadow::shadow_create_template::ShadowTemplate;
/// The creation of everything but the commit's own parts,
/// and the failure text of one step of it.
use crate::shadow::shadow_create_the_commit_free_parts::{
    create_shadow_template,
    step_failure,
};
/// Whether an answer names a tree of this worktree's drawn folder.
use crate::shadow::shadow_drawn::is_a_drawn_tree;
/// Shadow path.
use crate::shadow::shadow_git::shadow_repository_path;
/// What a tree must be for this invocation,
/// which is the question a claim and a hand-out both ask.
use crate::shadow::shadow_pool_member::refusal;
/// Process context and the failure of a step.
use crate::transaction::transaction_git_request_and_reply_types::{
    GitContext,
    GitFailure,
};
/// The connection and the reader over it.
use std::io::BufReader;
/// The bytes of one line.
use std::io::Write;
use std::os::unix::net::UnixStream;
/// `Path`/`PathBuf` are borrowed/owned filesystem paths:
/// a socket's name and the path an answer names.
use std::path::{
    Path,
    PathBuf,
};
/// The deadline of one ask.
use std::time::{
    Duration,
    Instant,
};

/// What:
///  Creates the shadow repository of one published transaction.
/// Why:
///   Every step runs before any native Git command reads the shadow,
///  so the first read already sees the real config,
/// objects,
/// links and refs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await createShadowRepository({ gitPath, cwd, capture, transactionId, transactionDirectory });
/// ```
pub fn create_shadow_repository(
    context: &GitContext,
    cwd: &Path,
    capture: &InvocationCapture,
    transaction_id: &str,
    transaction_directory: &Path,
) -> Result<PathBuf, GitFailure> {
    let shadow: PathBuf =
        shadow_repository_path(capture.layout.common_dir.as_path(), transaction_id);
    // No Git child runs here, so the stretch is named for the record a commit writes.
    let mut clock: BuildPartClock = BuildPartClock::begin("shadow parent");
    step_failure(
        create_parent(shadow.as_path()),
        "creating",
        shadow.as_path(),
    )?;
    create_shadow_repository_at(
        context,
        cwd,
        capture,
        shadow.as_path(),
        transaction_directory,
        &mut clock,
    )?;
    return Ok(shadow);
}

/// What:
///  Creates a shadow repository at a given path,
/// whose parent directory exists.
/// Why:
///   The commit service builds the commits Git must build (an editor,
/// a signature) in a scratch repository inside its own
///  scratch directory,
/// away from the registry directory that recovery scans,
/// so no other process mistakes it for a dead
///  transaction's shadow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await createShadowRepositoryAt({ gitPath, cwd, capture, shadowPath, transactionDirectory });
/// ```
pub fn create_shadow_repository_at(
    context: &GitContext,
    cwd: &Path,
    capture: &InvocationCapture,
    shadow: &Path,
    transaction_directory: &Path,
    clock: &mut BuildPartClock,
) -> Result<(), GitFailure> {
    return create_shadow_repository_carrying(
        context,
        cwd,
        capture,
        shadow,
        transaction_directory,
        true,
        clock,
    );
}

/// What:
///  `create_shadow_repository_at`,
/// with the merge,
/// cherry-pick and revert conclusion state of the worktree either copied into
///  the scratch repository or left out of it.
/// Why:
///   A commit of named paths while another session's merge is unfinished must build as an ordinary commit of those paths on
///  `HEAD` (real Git refuses it as a partial commit during a merge);
/// a scratch repository that holds no `MERGE_HEAD` builds
///  exactly that,
/// and the landing then leaves the worktree's own conclusion state alone because the scratch repository
///  never held it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await createShadowRepositoryCarrying({ gitPath, cwd, capture, shadowPath, transactionDirectory, carryConclusion });
/// ```
pub fn create_shadow_repository_carrying(
    context: &GitContext,
    cwd: &Path,
    capture: &InvocationCapture,
    shadow: &Path,
    transaction_directory: &Path,
    carry_conclusion: bool,
    clock: &mut BuildPartClock,
) -> Result<(), GitFailure> {
    let template: ShadowTemplate = ShadowTemplate::of(context, &capture.layout)?;
    create_shadow_template(context, &template, shadow, clock)?;
    return carry_the_commit_parts(
        context,
        cwd,
        capture,
        shadow,
        transaction_directory,
        carry_conclusion,
        clock,
    );
}

/// What:
///  The shadow one commit was given,
///  and the finished one the service drew ahead of it when that is where it came from.
/// Why:
///   A drawn tree is used where it stands and is not the commit's own,
///  so the value that keeps it renewed,
///  releases it,
///  and tells the request which tree to name travels with the path:
///  a caller that took the path alone would leave a tree nothing renews.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ShadowTree = { path: string; handed?: HandedShadow };
/// ```
pub struct ShadowTree {
    /// Where the shadow is.
    pub path: PathBuf,
    /// The drawn tree the service handed this commit,
    /// which is renewed while the commit lives and released when the service does not take it;
    /// nothing when the shadow is inside the commit's own scratch tree.
    pub handed: Option<crate::shadow::shadow_drawn::HandedShadow>,
}

/// What:
///  The shadow of one commit:
/// a finished one the service drew ahead and handed over,
/// a finished one this invocation can use from the pool,
/// or one made here when neither is there.
/// Why:
///   The creation is about 40 calls that create a directory entry on the volume the commit already waits on:
/// ten `mkdir`,
///  two file writes and three mode changes,
/// one link per shared entry,
/// one directory for the conclusion copies,
///  and the ref store.
/// A commit that takes a finished member makes one `rename` instead,
/// and a commit the pool cannot serve
///  makes the creation exactly as it did before
/// (`doc/planning/cli-git-commit-latency-under-many-agents.md`,
/// "What each part of a commit's private repository is for,
/// and how many commits need it").
///   The ref store and the conclusion state are always this commit's,
/// after a claim as well as after a creation:
/// they name the branch and base of this invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await takeOrCreateShadow({ context, cwd, capture, shadow, transactionDirectory, carryConclusion, clock });
/// ```
pub fn take_or_create_shadow(
    context: &GitContext,
    cwd: &Path,
    capture: &InvocationCapture,
    shadow: &Path,
    transaction_directory: &Path,
    carry_conclusion: bool,
    clock: &mut BuildPartClock,
    service: &crate::service::service_server_socket_binding::Bind,
) -> Result<ShadowTree, GitFailure> {
    let template: ShadowTemplate = ShadowTemplate::of(context, &capture.layout)?;
    // What: The commit asks whether the service drew a finished shadow ahead of it, and where it is.
    // Why:  The one write a claim makes is the call that waited seconds on this volume, and the service made it before
    //       the commit asked. Every check a claim runs is still run here, on the tree the commit was handed, and a tree
    //       this invocation refuses is handed back and the commit takes the pool's member or makes its own: nothing about
    //       the question can fail a commit.
    clock.next("shadow hand-out");
    let concludes: bool =
        carry_conclusion && conclusion_state_present(capture.layout.git_dir.as_path());
    let asked: Option<PathBuf> = match may_be_handed_a_tree(&template, concludes) {
        true => ask_for_a_drawn_shadow(service, &template, transaction_directory),
        false => None,
    };
    if let Some(drawn) = asked {
        match refusal(&template, drawn.as_path()) {
            Ok(None) => {
                let handed = crate::shadow::shadow_drawn::HandedShadow::hold(drawn.clone());
                carry_the_commit_parts(
                    context,
                    cwd,
                    capture,
                    drawn.as_path(),
                    transaction_directory,
                    carry_conclusion,
                    clock,
                )?;
                return Ok(ShadowTree {
                    path: drawn,
                    handed: Some(handed),
                });
            }
            Ok(Some(reason)) => crate::foundation::diagnostic_log::debug(
                "shadowDrawn",
                format!("refused the drawn shadow {}: {reason}", drawn.display()).as_str(),
            ),
            Err(error) => crate::foundation::diagnostic_log::debug(
                "shadowDrawn",
                format!("refused the drawn shadow {}: {error}", drawn.display()).as_str(),
            ),
        }
        // A tree this invocation cannot use is the service's own, and this commit is the last thing that held it.
        crate::service::service_scratch_release_removal::start(drawn);
    }
    clock.next("shadow pool");
    if crate::shadow::shadow_pool::take(&template, shadow) {
        carry_the_commit_parts(
            context,
            cwd,
            capture,
            shadow,
            transaction_directory,
            carry_conclusion,
            clock,
        )?;
        return Ok(ShadowTree {
            path: shadow.to_path_buf(),
            handed: None,
        });
    }
    clock.next("shadow skeleton");
    create_shadow_template(context, &template, shadow, clock)?;
    carry_the_commit_parts(
        context,
        cwd,
        capture,
        shadow,
        transaction_directory,
        carry_conclusion,
        clock,
    )?;
    return Ok(ShadowTree {
        path: shadow.to_path_buf(),
        handed: None,
    });
}

/// What:
///  Asks the service for the finished shadow it drew ahead of this commit,
///  and answers where it is,
///  or nothing when the service holds none or did not answer.
/// Why:
///  The ask is an offer and never a step the commit needs,
///  so every ending other than a tree this invocation can use is silence:
///  a socket nothing listens on is answered without a wait,
///  the exchange is bounded as a whole,
///  and an answer naming a path outside this worktree's drawn folder is refused here
///  even though the service is this wrapper's own,
///  because a commit removes the tree it was handed and must never remove one the wrapper did not make.
///  A socket with no name in the filesystem is not asked:
///  this ask holds a connection to a deadline and looks for the socket's file before it connects,
///  and an abstract address has no file (`service_address_of_a_worktree.rs`).
///  A commit under a runtime directory too long for a path therefore builds its own shadow,
///  which is the path this ask saves a second off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tree = askForADrawnShadow(address, template, scratch);
/// ```
pub fn ask_for_a_drawn_shadow(
    address: &Bind,
    template: &ShadowTemplate,
    scratch: &Path,
) -> Option<PathBuf> {
    let socket: &Path = match address {
        Bind::Path(path) => path.as_path(),
        Bind::Abstract(_) | Bind::Inherited => return None,
    };
    // A socket file that is not there is no service, and asking would start one: the commit keeps today's path.
    if !socket.exists() {
        return None;
    }
    let deadline: Instant = Instant::now() + DRAWN_ANSWER_DEADLINE;
    let line: String = encode_client(&ClientMessage::Shadow {
        git_dir: template.git_dir.clone(),
        scratch: scratch.to_path_buf(),
    });
    let mut reader: BufReader<UnixStream> = BufReader::new(connected_within(socket, deadline)?);
    let _greeting: ServiceMessage = answered_within(&mut reader, deadline)?;
    let _set: std::io::Result<()> = reader.get_mut().set_write_timeout(Some(left_of(deadline)?));
    if reader
        .get_mut()
        .write_all(format!("{line}\n").as_bytes())
        .is_err()
    {
        return None;
    }
    let answer: ServiceMessage = answered_within(&mut reader, deadline)?;
    let ServiceMessage::Drawn {
        tree,
    } = answer
    else {
        return None;
    };
    if !is_a_drawn_tree(
        tree.as_path(),
        template.common_dir.as_path(),
        template.git_dir.as_path(),
    ) {
        crate::foundation::diagnostic_log::debug(
            "shadowDrawn",
            format!(
                "refused the answer {}: it is not a drawn shadow of this worktree",
                tree.display()
            )
            .as_str(),
        );
        return None;
    }
    return Some(tree);
}

/// What:
///  A connection to the service's socket made within the deadline.
/// Why:
///  A socket whose listener is stopped takes no connection and refuses nothing,
///  and the ask is bounded from its first byte,
///  not from its first answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stream = connectedWithin(socket, deadline); // undefined when the deadline passed
/// ```
fn connected_within(
    socket: &Path,
    deadline: Instant,
) -> Option<UnixStream> {
    return connect_within(socket, left_of(deadline)?).ok();
}

/// What:
///  One message of the service read within the deadline.
/// Why:
///  A service that greets and then says nothing is the same to a commit as no service,
///  and its read timeout is what ends the wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const message = answeredWithin(reader, deadline); // undefined when nothing came in time
/// ```
fn answered_within(
    reader: &mut BufReader<UnixStream>,
    deadline: Instant,
) -> Option<ServiceMessage> {
    let left: Duration = left_of(deadline)?;
    let _set: std::io::Result<()> = reader.get_ref().set_read_timeout(Some(left));
    return read_message(reader);
}

/// What:
///  What is left of the ask's deadline,
///  and nothing when it has passed.
/// Why:
///  Every step shares the one span,
///  so a slow connection cannot be followed by a slow read that doubles it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const left = (deadline) => deadline - Date.now() || undefined;
/// ```
fn left_of(deadline: Instant) -> Option<Duration> {
    let left: Duration = deadline.saturating_duration_since(Instant::now());
    if left.is_zero() {
        return None;
    }
    return Some(left);
}

/// Shadow creation controls stay out of the release executable.
#[cfg(test)]
#[path = "shadow_create_tests.rs"]
mod tests;
