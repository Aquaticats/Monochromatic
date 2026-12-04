//! What:
//!  The answers one read of a process gives,
//!  and the words a person reads about the process that keeps a worktree.
//! Why:
//!  A caller decides by these and a person reads what a refusal says about them,
//!  which is not the syscalls that produce them:
//!  the walk and the entry points stay in `worktree_process_inside.rs`,
//!  and this file holds the shapes they answer with.
//!  They live here because that file reached the repository's line ceiling with them in it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type WorkingFolder = 'inside' | 'open-file' | 'unreadable' | 'open-files-unreadable';
//! type WorkingProcess = { pid: number; folder: WorkingFolder; madeTimeKnown: boolean; name: string };
//! ```

/// What the reads of one process showed:
/// where it works,
/// and what it holds open.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WorkingFolder {
    /// It is the worktree or a folder below it.
    Inside,
    /// Its working folder is elsewhere,
    /// and it holds a file open inside the worktree.
    OpenFile,
    /// Its working folder could not be read,
    /// its mount table shows no mount of another namespace,
    /// and the process is this account's,
    /// so nothing proves it is outside the worktree.
    Unreadable,
    /// Its working folder is elsewhere,
    /// and the files it holds open could not be read,
    /// and the process is this account's,
    /// so nothing proves it holds none inside the worktree.
    OpenFilesUnreadable,
}

/// One process that keeps a worktree.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkingProcess {
    /// Its process id.
    pub pid: u32,
    /// What the reads of this process showed.
    pub folder: WorkingFolder,
    /// Whether the records name when the worktree this process is judged against was made,
    /// which decides the words of the two answers about a process this account could not see into.
    /// Private because it is only ever words for a person:
    /// the answer the caller decides by does not read it.
    pub(super) made_time_known: bool,
    /// The name the kernel shows for the program it runs,
    /// empty when the kernel showed none because the process had ended.
    /// Private because it is only ever words for a person:
    /// the answer the caller decides by does not read it.
    pub(super) name: String,
}

impl WorkingProcess {
    /// What:
    ///  The words that say why this process keeps the worktree.
    /// Why:
    ///   A person reads the reason and decides,
    ///  so it names the process and its own command line,
    ///  says whether its folder or the files it holds could not be read at all,
    ///  names what the kernel refused and what it still answers,
    ///  and gives the way on:
    ///  a program that hides its working folder shows it again once it has ended,
    ///  and the notice that prints these words adds the command that removes the worktree by hand.
    ///  This command's own process is named as itself:
    ///  "process 4242 is working in it" about the command a person just ran says nothing to them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// working.why() // 'process 4242 is working in it'
    /// ```
    pub fn why(&self) -> String {
        if self.folder == WorkingFolder::Inside && self.pid == std::process::id() {
            return String::from(
                "this command is working in it, because it was started in that folder",
            );
        }
        return match self.folder {
            WorkingFolder::Inside => format!("process {} is working in it", self.pid),
            WorkingFolder::OpenFile => format!(
                "process {} has a file open in it, though its working folder is elsewhere",
                self.pid
            ),
            WorkingFolder::Unreadable => {
                let start: &str = if self.made_time_known {
                    "nothing shows it started before this worktree was made"
                } else {
                    "nothing shows when this worktree was made"
                };
                return format!(
                    "process {} ({}) belongs to this account, and hides its working folder, so the kernel refuses this account every answer that would say where it stands: its working folder, its root, the program it runs, the files it holds open and its mount namespace. Nothing the kernel still answers about it shows it outside this worktree, and {start}, so it may be working in it. What the kernel does answer is what it runs and when it started, and `ps --pid {} --format lstart=,args=` shows both to a person. End that program and run the command again; unlocking the screen ends the screen locker",
                    self.pid,
                    self.name_text(),
                    self.pid,
                );
            }
            WorkingFolder::OpenFilesUnreadable => {
                let start: &str = if self.made_time_known {
                    "nothing shows it started before this worktree was made"
                } else {
                    "nothing shows when this worktree was made"
                };
                return format!(
                    "process {} ({}) belongs to this account and its working folder is elsewhere, but the kernel refuses this account the files it holds open, so nothing proves it holds none in this worktree, and {start}, so it may be holding one in it. `ps --pid {} --format lstart=,args=` names the program and when it started for a person to read. End that program (unlocking the screen ends the screen locker) and run the command again",
                    self.pid,
                    self.name_text(),
                    self.pid,
                );
            }
        };
    }

    /// What:
    ///  The name the kernel shows for the program this process runs,
    ///  or words saying it shows none.
    /// Why:
    ///   A number says nothing to a person,
    ///  and the program's own name is what tells them whether it could have been working in a worktree at all:
    ///  a screen locker's is obviously not,
    ///  and a shell's obviously is.
    ///  `/proc/<pid>/comm` is one file the kernel answers for a process that hides the rest
    ///  (measured on this host,
    ///  2026-11-30),
    ///  and it may also be gone by the time the words are written,
    ///  which is said rather than left as an empty bracket.
    ///  It is the kernel's name for the program and never its arguments,
    ///  so no folder a person's arguments name reaches this line:
    ///  these words are written into a record beside the person's repository.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nameText() // 'kscreenlocker_greet'
    /// ```
    fn name_text(&self) -> String {
        if self.name.is_empty() {
            return String::from("which the kernel no longer shows, having ended");
        }
        return self.name.clone();
    }
}
