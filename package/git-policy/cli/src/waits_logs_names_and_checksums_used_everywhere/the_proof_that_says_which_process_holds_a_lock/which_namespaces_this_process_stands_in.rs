//! What:
//!  Which user namespace and which process namespace this process stands in,
//!  read from its own namespace links in the process table it was given.
//!  The commit service asks before it judges a folder,
//!  and a forwarded command asks about its process namespace before it removes a dead index lock
//!  (`removing_a_dead_lock_before_a_command_begins.rs`).
//! Why:
//!  A service that stands in another user namespace than the machine's first one
//!  cannot place the processes outside it in a folder,
//!  so it must not judge whether a worktree or a leftover folder is in use:
//!  a service that can see does that.
//!  The kernel names a user namespace by the inode its `/proc/<pid>/ns/user` link spells:
//!  `namespaces(7)` gives the link's `user:[<inode>]` form
//!  and says two processes in one namespace share its device and inode,
//!  and the kernel's own UAPI header `include/uapi/linux/nsfs.h` names the first namespace's inode
//!  `USER_NS_INIT_INO = 0xEFFFFFFD` (`user:[4026531837]`).
//!  The alternative reading in `user_namespaces(7)` is the dummy mapping
//!  `0 0 4294967295` that `/proc/self/uid_map` shows only in the initial namespace.
//!  A process namespace of its own hides the other programs as completely,
//!  in a rootful container whose user namespace is still the first one:
//!  the same header names that namespace's inode too,
//!  `PID_NS_INIT_INO = 0xEFFFFFFC` (`pid:[4026531836]`),
//!  read from `/proc/<pid>/ns/pid`.
//!  A container whose user namespace is not the first one is such a place too:
//!  a service inside it leaves every removal to a service in the first namespace,
//!  although its own PID namespace shows it every process of the container.
//!  A link that cannot be read proves no namespace either way,
//!  and a hidden process keeps nothing on its own,
//!  so the caller leaves the removal to a service that can read the link
//!  rather than risk removing a folder somebody works in.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const users = userNamespaceStanding('/proc'); // 'first' | 'another' | 'unreadable'
//! const processes = processNamespaceStanding('/proc');
//! ```

use std::path::Path;

/// What:
///  The kernel's spelling of the machine's first user namespace:
///  the namespace type and the inode `USER_NS_INIT_INO = 0xEFFFFFFD`,
///  4026531837 in decimal.
/// Why:
///  The link `/proc/self/ns/user` holds this text exactly in the initial namespace,
///  as the kernel's `include/uapi/linux/nsfs.h` defines it,
///  and a service in any child user namespace,
///  a container's included,
///  holds another inode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FIRST_USER_NAMESPACE = 'user:[4026531837]';
/// ```
pub(crate) const THE_FIRST_USER_NAMESPACE: &str = "user:[4026531837]";

/// What:
///  Where one of this process's namespaces stands against the machine's first one of its kind:
///  in it,
///  in another one,
///  or in an answer that could not be read.
/// Why:
///  Only `First` may judge whether a worktree is in use;
///  `Another` leaves that judgment to a service in the first namespace,
///  and `Unreadable` leaves it too,
///  because a process table whose namespace link
///  cannot be read gives no evidence that this service sees every process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NamespaceStanding = 'first' | 'another' | 'unreadable';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum NamespaceStanding {
    /// The service stands in the machine's first user namespace.
    First,
    /// The service stands in a child user namespace of the machine's first one.
    Another,
    /// The process table gave no user namespace answer this process could read,
    /// so the folder is left for a service that can read its own namespace.
    Unreadable,
}

/// What:
///  Where this process stands against the machine's first user namespace,
///  read through the process table rooted at `proc_root`.
/// Why:
///  The production service passes `/proc`,
///  so the read is the kernel's own answer for this process;
///  a control passes the fixture process table or writes the namespace link it tests,
///  and a missing or unreadable link answers `Unreadable`,
///  which leaves the folder in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function userNamespaceStanding(procRoot: string): NamespaceStanding {
///   try {
///     return readlinkSync(`${procRoot}/self/ns/user`) === THE_FIRST_USER_NAMESPACE ? 'first' : 'another';
///   } catch {
///     return 'unreadable';
///   }
/// }
/// ```
pub(crate) fn user_namespace_standing(proc_root: &Path) -> NamespaceStanding {
    // What: the kernel's namespace link for this process under the process table this caller named.
    // Why:  the link's target names the inode of this process's user namespace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const link = join(procRoot, 'self', 'ns', 'user');
    // ```
    let link: std::path::PathBuf = proc_root.join("self").join("ns").join("user");
    // What: `std::fs::read_link` reads the link's target text without following it,
    //       and answers `Err` when the path is absent or not a symbolic link.
    // Why:  the target is the kernel's `user:[<inode>]` answer;
    //       a refused or absent link is no answer at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let target: string;
    // try { target = readlinkSync(link); } catch { return 'unreadable'; }
    // ```
    match std::fs::read_link(link.as_path()) {
        // What: `Ok(target)` is the link's target, as a path of bytes.
        // Why:  the comparison with the first namespace's spelling needs the target's text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // target === THE_FIRST_USER_NAMESPACE ? 'first' : 'another'
        // ```
        Ok(target) => {
            // What: the target compared with the kernel's own spelling of the first user namespace.
            // Why:  an exact match is the first namespace; every other readable namespace inode is another one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (target === THE_FIRST_USER_NAMESPACE) return 'first';
            // return 'another';
            // ```
            if target.as_path() == Path::new(THE_FIRST_USER_NAMESPACE) {
                return NamespaceStanding::First;
            }
            return NamespaceStanding::Another;
        }
        // What: `Err(_refused)` is a link that could not be read or was not a link.
        // Why:  no answer proves the first namespace, so the caller removes nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // catch { return 'unreadable'; }
        // ```
        Err(_refused) => return NamespaceStanding::Unreadable,
    }
}

/// What:
///  The kernel's spelling of the machine's first process namespace:
///  the inode `PID_NS_INIT_INO = 0xEFFFFFFC`,
///  4026531836 in decimal.
/// Why:
///  A service whose process namespace is another one lists only the programs of that namespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FIRST_PROCESS_NAMESPACE = 'pid:[4026531836]';
/// ```
pub(crate) const THE_FIRST_PROCESS_NAMESPACE: &str = "pid:[4026531836]";

/// What:
///  Where this process's process namespace stands against the machine's first one,
///  read through the process table rooted at `proc_root`.
/// Why:
///  The same three answers as for the user namespace,
///  from the link beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processNamespaceStanding(procRoot: string): NamespaceStanding
/// ```
pub(crate) fn process_namespace_standing(proc_root: &Path) -> NamespaceStanding {
    let link: std::path::PathBuf = proc_root.join("self").join("ns").join("pid");
    // What: `match` takes the link's target, or the failure to read one.
    // Why:  only the first namespace's exact spelling is a yes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return readlinkSync(link) === THE_FIRST_PROCESS_NAMESPACE ? 'first' : 'another'; }
    // catch { return 'unreadable'; }
    // ```
    match std::fs::read_link(link.as_path()) {
        Ok(target) => {
            if target.as_path() == Path::new(THE_FIRST_PROCESS_NAMESPACE) {
                return NamespaceStanding::First;
            }
            return NamespaceStanding::Another;
        }
        Err(_refused) => return NamespaceStanding::Unreadable,
    }
}

/// Controls for the namespace read stay out of the release executable.
#[cfg(test)]
#[path = "which_namespaces_this_process_stands_in_tests.rs"]
mod tests;
