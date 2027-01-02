//! What:
//!     Ends one started child and every process below it.
//! Why:
//!     A deadline or an ending signal must leave nothing the started program began still running.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // descendantsOf(child.pid).forEach((member) => member.kill('SIGKILL'));
//! ```

/// Import the process-tree reader and killer used at the deadline and on a signal.
/// What:
///     `descendants_of_read` lists the processes below a child before it dies,
///     and `kill_members` signals each through the descriptor that proves its identity.
///     Their sibling is killing only the child itself.
/// Why:
///     Ending only the child would leave what it started running with nobody waiting for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tree = descendantsOf(child.pid); for (const member of tree) member.kill('SIGKILL');
/// ```
use monochromatic_starting_and_watching_programs::{
    the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::descendants_of_read,
    watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::kill_members,
};

/// Import safe signalling of one process and the process id type.
/// What:
///     `Pid`,
/// `Signal::KILL` and `kill_process` end one process by its number.
///     Their sibling is `kill_process_group` for a whole group.
/// Why:
///     The child stays in this program's own process group,
/// so Ctrl-C at the terminal reaches it too,
///     and it is ended by its own number and the tree below it by their descriptors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(child.pid, 'SIGKILL');
/// ```
use rustix::process::{
    Pid,
    Signal,
    kill_process,
};

/// End one started child and every process below it.
/// What:
///     `pub(crate) fn kill_the_tree_of_a_started_program` reads the tree while the child leads it,
///     kills the child by its number and then each member through its descriptor.
///     Its sibling is today's abort listener that kills only the child with `SIGKILL`.
/// Why:
///     A deadline or a signal must leave no process the started program began still running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tree = descendantsOf(child.pid); child.kill('SIGKILL'); for (const member of tree) member.kill('SIGKILL');
/// ```
pub(crate) fn kill_the_tree_of_a_started_program(child_number: Option<u32>) {
    // What: the child's number as the signed process number the tree reader takes,
    // with the whole ending skipped when the child has none or it does not fit.
    // Why:  a child without a number cannot name a tree to end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (child.pid !== undefined) { /* end the tree below it */ }
    // ```
    if let Some(number) = child_number
        && let Ok(raw) = i32::try_from(number)
    {
        // What: the processes below the child before it dies, or nothing when none were read.
        // Why:  the tree is read while the child still leads it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tree = descendantsOf(raw);
        // ```
        let below = descendants_of_read(raw);
        // What: the child's own process number as the typed pid the safe kill takes.
        // Why:  the child ends first so that it starts nothing more while the tree ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.kill(raw, 'SIGKILL');
        // ```
        if let Some(own) = Pid::from_raw(raw) {
            let _ = kill_process(own, Signal::KILL);
        }
        // What: each member below the child signalled through its descriptor,
        // or no member when the tree read found none.
        // Why:  a member that changed its number since the read cannot be hit by number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const member of tree ?? []) member.kill('SIGKILL');
        // ```
        let _ = kill_members(below.as_deref().unwrap_or_default());
    }
}
