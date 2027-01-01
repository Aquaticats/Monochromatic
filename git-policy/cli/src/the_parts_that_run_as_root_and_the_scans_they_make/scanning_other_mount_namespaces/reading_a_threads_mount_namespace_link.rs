//! What:
//!  Read a thread's mount namespace from the kernel's `ns/mnt` link.
//! Why:
//!  The holder scan must distinguish a thread that disappeared during the walk
//!  from a live thread whose namespace the scanner could not read.
//!  A caller walking an open procfs directory can resolve the link from that same directory.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const result = taskLinkAt(proc, thread);
//! if (result.kind === 'unreadable') refusals.push(result.reason);
//! ```

use rustix::fs::{
    CWD,
    readlinkat,
};
use std::os::fd::AsFd;
use std::path::{
    Path,
    PathBuf,
};

/// The link whose target is a thread's mount-namespace identity.
pub const MOUNT_NAMESPACE_LINK: &[&str] = &["ns", "mnt"];

/// What:
///  What reading one thread's namespace link answered.
/// Why:
///  The three answers mean different things to a caller:
///  a namespace to group under,
///  a thread that ended between the listing and the read,
///  and a refusal the caller reports rather than dropping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TaskLink = { kind: 'namespace'; namespace: string } | { kind: 'ended' } | { kind: 'unreadable'; reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TaskLink {
    /// The thread's namespace identity.
    Namespace(String),
    /// The thread ended between the listing and this read.
    Ended,
    /// The link could not be read for a reason the thread's ending does not explain.
    Unreadable {
        /// What the read answered.
        reason: String,
    },
}

/// Whether one error is the thread having ended between the listing and the read:
/// `ENOENT` for a thread that is gone,
/// `ESRCH` and `EINVAL` for one the kernel is taking down.
/// Why:
///  Every other error is a refusal this reader must report,
///  so the three that mean "it ended" are written once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ended = (errno) => errno === 'ENOENT' || errno === 'ESRCH' || errno === 'EINVAL';
/// ```
pub fn is_a_thread_that_ended(error: &std::io::Error) -> bool {
    return matches!(
        error.raw_os_error(),
        Some(libc::ENOENT) | Some(libc::ESRCH) | Some(libc::EINVAL)
    );
}

/// What:
///  What one `ns/mnt` link says about the thread it belongs to.
/// Why:
///   The identity is the kernel's own text and never a count this code keeps,
///  and the two failures are kept apart because only one of them may be dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const link = taskLink('/proc/11/task/12'); // { kind: 'namespace', namespace: 'mnt:[…]' }
/// ```
pub fn task_link(thread: &Path) -> TaskLink {
    return task_link_at(CWD, thread);
}

/// Read the namespace link relative to the caller's procfs handle.
pub(super) fn task_link_at(
    directory: impl AsFd,
    thread: &Path,
) -> TaskLink {
    let link: PathBuf = thread
        .join(MOUNT_NAMESPACE_LINK[0])
        .join(MOUNT_NAMESPACE_LINK[1]);
    return match readlinkat(directory, &link, Vec::new()).map_err(std::io::Error::from) {
        Ok(target) => TaskLink::Namespace(target.to_string_lossy().into_owned()),
        Err(error) if is_a_thread_that_ended(&error) => TaskLink::Ended,
        Err(error) => TaskLink::Unreadable {
            reason: error.to_string(),
        },
    };
}

/// What:
///  The namespace identity one link names,
///  or nothing when it names none.
/// Why:
///  A caller that wants the reader's own namespace names one link and wants only its target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mine = namespace_target('/proc/self/ns/mnt');
/// ```
pub fn namespace_target(link: &Path) -> Option<String> {
    return match std::fs::read_link(link) {
        Ok(target) => Some(target.to_string_lossy().into_owned()),
        Err(_) => None,
    };
}
