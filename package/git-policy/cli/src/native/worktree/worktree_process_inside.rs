//! What:
//!  Whether any process on this machine is working in a folder,
//!  named by its process id,
//!  and what the read of its working folder showed.
//! Why:
//!   A worktree whose branch has landed is removed only when nothing is working inside it:
//!  a process whose working folder is in the worktree is a person's shell,
//!  an agent's session,
//!  or a build that would fail the moment the folder went.
//!  This is a read of each process's working folder (`/proc/<pid>/cwd`)
//!  and of the files it holds open (`/proc/<pid>/fd`),
//!  never of its environment.
//!  A process whose working folder is elsewhere can still be working in a worktree:
//!  an editor,
//! a pager,
//! a build started with `-C` from another directory,
//!  or any program that opened a file there and went on,
//!  holds a descriptor into it,
//!  and removing the worktree pulls the files out from under it
//!  (a qwen4-max-preview audit of 0.6.1-alpha.10,
//! `574063773d`,
//! finding 2,
//! reproduced with a `tail -f` of a file in the worktree whose working folder was the fixture root).
//!  A descriptor into the worktree's own Git directory does not count:
//!  the wrapper's commit service holds its marker there for as long as it lives
//!  (measured on this host:
//! `.../<worktree>/.git/index.lock.cli-git-marker-<pid>...`),
//!  and counting it would keep every landed worktree whose service is up,
//!  which is most of them.
//!  The descriptor read costs one listing and one link read per descriptor of every process:
//!  measured on this host with 1 567 processes,
//!  five rounds took 137.7,
//! 113.4,
//! 108.0,
//! 97.7 and 95.5 ms,
//!  so it is paid once per worktree a merge considers removing and nowhere else.
//!  A kernel gives no reverse lookup from a directory to the processes holding it open,
//!  so a scan is what the truth costs.
//!  A process that ended while it was being read is skipped:
//!  it cannot be working there any more.
//!  A process of this account whose working folder cannot be read is judged by two reads,
//!  and the first of them is a fact rather than a guess:
//!  a program can hide its working folder from every other reader
//!  (`PR_SET_DUMPABLE` 0 makes `/proc/<pid>/cwd` unreadable to the account that owns the process),
//!  and skipping such a process removed a worktree under a live one,
//!  which a cross-vendor review of the landed sweep reproduced
//!  with the same process keeping its worktree while the link was readable.
//!  The kernel still answers the process's mount table (`/proc/<pid>/mountinfo`),
//!  and a mount table is a fact about where a path leads for that process:
//!  two processes share a mount namespace only when their tables name the same mounts,
//!  because a mount's number is unique on the machine and never reused while it is mounted,
//!  so a process whose table shares no mount with this command's stands in a namespace of its own.
//!  Two namespaces are not by themselves two folders at this worktree's path:
//!  a namespace copied from this one holds every mount of it under a number of its own,
//!  and the folder at the path is then this worktree,
//!  so the mount that covers the path in each table is read as well,
//!  by the device it is on and the root within that filesystem,
//!  and the same two in both tables keep the process with this command.
//!  A process that reaches this worktree through another filesystem or another root is taken to work outside it
//!  and the removal goes on
//!  (measured on this host,
//!  2026-11-30:
//!  `cwd`,
//!  `root`,
//!  `exe`,
//!  `fd` and `ns/mnt` are refused with `EACCES` for a process that is not dumpable,
//!  and `mountinfo`,
//!  `stat`,
//!  `status` and `cmdline` are answered;
//!  `doc/planning/git-policy-cli-cleans-up-after-its-own-worktrees.md`).
//!  What the mount table cannot show is whether a process in this command's own namespace stands in the worktree,
//!  which is the case every desktop program that hides its folder is in,
//!  so the process's start decides the rest:
//!  a process of this account whose working folder cannot be read is taken to be working inside the worktree
//!  when it started after the worktree was made,
//!  when its age and the worktree's own are equal,
//!  when its start cannot be read,
//!  or when the age of the worktree cannot be read,
//!  and taken to be outside when it started before the worktree was made,
//!  and the reason names the process when the answer is that it may be inside.
//!  A worktree whose made time no record names is kept as well,
//!  and its reason says that nothing shows when the worktree was made,
//!  because that is not the same fact as a process younger than it,
//!  and a person reading it knows whether the worktree's own records are what to look at.
//!  That second rule is a guess at which processes change into a worktree,
//!  not a proof:
//!  a process that started before the worktree was made can change into it afterwards,
//!  and one that does is the miss this rule leaves.
//!  Whether that miss is accepted is an open question for the owner
//!  (`doc/handover/cli-git-rust-implementation.md`,
//! `Questions kept for the owner's return`,
//!  the item added 2026-11-15T03:06:17-05:00).
//!  The processes that hide their folders on a desktop are the services that start at login
//!  (measured here:
//! `systemd --user`,
//! `(sd-pam)`,
//! `kwin_wayland` and three more),
//!  so an answer that kept every worktree a hidden process might be in would remove none.
//!  A refused read of the files a process holds open is never none either:
//!  a program can keep its working folder readable and stop every other reader of its descriptor table
//!  (measured on this host with a password manager that runs from login:
//! its working folder read as the account's home folder,
//! and its descriptor table refused with `EACCES`),
//!  so a file it holds in a worktree would be invisible.
//!  The same ages decide that answer as decide a working folder that cannot be read:
//!  the process is taken to be working inside when it is younger than the worktree,
//!  when its age and the worktree's own are equal,
//!  when its age cannot be read,
//!  or when the age of the worktree cannot be read,
//!  and taken to be outside when it is older.
//!  The miss is larger there than it is for a working folder,
//!  because a program can open a file in a worktree long after it started:
//!  an older program that opens one after the worktree was made is taken to be outside all the same.
//!  The rule is as it is because without it every walk of this host stops at that password manager,
//!  which keeps every worktree and removes none,
//!  and whether its miss is accepted is the same open question for the owner as the folder's.
//!  A process of another account is skipped:
//!  its folder is unreadable to this account by design,
//!  and `git worktree remove` has never waited for one.
//!  This command's own process is read like every other one:
//!  a wrapper started with a worktree as its working folder
//!  (a program that spawns `git -C <another worktree> merge <branch>` there,
//!  which is what a tool driving this wrapper does)
//!  does not work in the worktree `-C` names,
//!  and skipping it removed the folder the command itself was started in,
//!  which a cross-vendor audit of the landed sweep reproduced:
//!  `/proc/<pid>/cwd` of the wrapper was the landed worktree,
//! and no other process was in it.
//!  The worktree then stays,
//! the notice says this command was started in it,
//!  and a person removes it when nothing there is theirs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const working = processWorkingInside(worktree, '/proc'); // undefined: nothing works there
//! ```

use crate::worktree_process_mount_namespace::stands_in_its_own_mount_namespace;
use std::path::Path;
use std::time::Duration;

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
    made_time_known: bool,
    /// The name the kernel shows for the program it runs,
    /// empty when the kernel showed none because the process had ended.
    /// Private because it is only ever words for a person:
    /// the answer the caller decides by does not read it.
    name: String,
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

/// What:
///  The first process id whose working folder is `root` or below it,
///  or whose working folder this account cannot read and could lead into it.
/// Why:
///   The removal needs only one reason to keep a worktree,
///  and the question is the same for every process,
///  so the walk stops at the first answer.
///  The caller's own process is read like every other one:
///  a command started in a worktree is a process working there,
///  and `-C` names the repository rather than that folder.
///  `worktree_age` is how long ago `root` was made,
///  which is what a process this account could not see into is judged by:
///  one older than the worktree is taken to be outside it,
///  though one can change into it or open a file in it after the worktree was made,
///  which is the miss the module doc names.
///  The caller reads that time from the record Git wrote as it added the worktree
///  (`worktree_age` in `worktree_removal_second_look.rs`):
///  the worktree's folder carries a snapshot's birth time and is not when the worktree was made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// processWorkingInside(root, procRoot, worktreeAge) // WorkingProcess | undefined
/// ```
pub fn process_working_inside(
    root: &Path,
    git_dir: &Path,
    proc_root: &Path,
    worktree_age: Option<Duration>,
) -> Option<WorkingProcess> {
    // Every answer keeps the worktree here, which is the rule of a sweep that keeps one.
    return the_first_process(
        root,
        git_dir,
        proc_root,
        worktree_age,
        |_one: &WorkingProcess| {
            return true;
        },
    );
}

/// What:
///  The first process whose working folder is `root` or below it,
///  or which holds a file open inside it,
///  and nothing for the answers that are a guess.
/// Why:
///   A removal a person typed refuses for an answer its person can act on:
///  a program standing in the worktree, named by its number,
///  whose folder goes with the removal.
///  The two answers about a process this account cannot see into are guesses,
///  and their advice ("end that program") names a program the kernel will not show,
///  so a person can do nothing with them:
///  a refusal on one of those costs every removal a program of the account happens to make young enough while its
///  descriptor table is unreadable,
///  which a run of this crate's own controls met on a rented machine (2026-12-02,
///  a `git` of another control).
///  The miss that leaves is the one this module's doc names:
///  a program that hides its files and opened one in the worktree after it was made is taken to be outside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// processSeenWorkingInside(root, procRoot, worktreeAge) // WorkingProcess | undefined
/// ```
pub(crate) fn process_seen_working_inside(
    root: &Path,
    git_dir: &Path,
    proc_root: &Path,
    worktree_age: Option<Duration>,
) -> Option<WorkingProcess> {
    return the_first_process(
        root,
        git_dir,
        proc_root,
        worktree_age,
        |one: &WorkingProcess| {
            return matches!(one.folder, WorkingFolder::Inside | WorkingFolder::OpenFile);
        },
    );
}

/// What:
///  The first process the walk of `proc_root` answers about,
///  among the answers `keeps` reads as one that keeps the worktree.
/// Why:
///   The walk is the same question for every caller,
///  and only which answers end it differs:
///  a sweep keeps a worktree for a guess,
///  and a removal a person typed keeps it for what the kernel showed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theFirstProcess(root, procRoot, age, (one) => one.folder === 'inside')
/// ```
fn the_first_process(
    root: &Path,
    git_dir: &Path,
    proc_root: &Path,
    worktree_age: Option<Duration>,
    keeps: impl Fn(&WorkingProcess) -> bool,
) -> Option<WorkingProcess> {
    let listing = std::fs::read_dir(proc_root).ok()?;
    let uptime: Option<Duration> = uptime_of(proc_root);
    // What the words of the two answers about a process this account could not see into rest on, read once.
    let made_time_known: bool = worktree_age.is_some();
    for entry in listing.flatten() {
        let name: String = entry.file_name().to_string_lossy().into_owned();
        let Ok(pid) = name.parse::<u32>() else {
            continue;
        };
        match std::fs::read_link(entry.path().join("cwd")) {
            Ok(working) if working.starts_with(root) => {
                let one: WorkingProcess = working_process(
                    entry.path().as_path(),
                    pid,
                    WorkingFolder::Inside,
                    made_time_known,
                );
                if keeps(&one) {
                    return Some(one);
                }
            }
            Ok(_elsewhere) => {
                // A folder outside the worktree can still hold a file open in it, and that process is working there.
                match open_files_in(entry.path().as_path(), root, git_dir) {
                    OpenFiles::Inside => {
                        let one: WorkingProcess = working_process(
                            entry.path().as_path(),
                            pid,
                            WorkingFolder::OpenFile,
                            made_time_known,
                        );
                        if keeps(&one) {
                            return Some(one);
                        }
                    }
                    OpenFiles::Outside => {}
                    // A descriptor table this account may not read hides what the process holds, so the age of the
                    // process decides it as it decides a hidden working folder: one younger than the worktree keeps
                    // it, as do equal ages and an age that cannot be read, one older is taken to hold nothing there,
                    // and an older one that opened a file there after the worktree was made is the miss the module
                    // doc names.
                    OpenFiles::Unreadable => {
                        if could_be_working_inside(
                            entry.path().as_path(),
                            proc_root,
                            pid,
                            uptime,
                            worktree_age,
                        ) {
                            let one: WorkingProcess = working_process(
                                entry.path().as_path(),
                                pid,
                                WorkingFolder::OpenFilesUnreadable,
                                made_time_known,
                            );
                            if keeps(&one) {
                                return Some(one);
                            }
                        }
                    }
                }
            }
            // The process went while it was being read, so it cannot be working in the worktree any more.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_refused) => {
                // A program that hides its working folder can still be one of another mount namespace, where this
                // worktree's path may name a folder that has nothing to do with this worktree. The kernel answers its mount
                // table, and a table whose covering mount reaches this worktree through another filesystem or another root
                // puts it there, which is the one fact that places it: the removal goes on past it. A copy of this
                // command's mount namespace reaches this worktree through the same device and the same root and is not
                // outside, and nothing else proves it either, so a table the kernel refuses, one it cannot match and one
                // that shares a mount with this command's leave the age of the process deciding, as before.
                if could_be_working_inside(
                    entry.path().as_path(),
                    proc_root,
                    pid,
                    uptime,
                    worktree_age,
                ) && !stands_in_its_own_mount_namespace(entry.path().as_path(), proc_root, root)
                {
                    let one: WorkingProcess = working_process(
                        entry.path().as_path(),
                        pid,
                        WorkingFolder::Unreadable,
                        made_time_known,
                    );
                    if keeps(&one) {
                        return Some(one);
                    }
                }
            }
        }
    }
    return None;
}

/// What:
///  One process that keeps the worktree,
///  with the name the kernel shows for the program it runs,
///  and whether the records named when the worktree was made.
/// Why:
///   The words a person reads name the program,
///  and the kernel's own name for it is one of the few things it still answers about a process that hides the rest
///  (measured on this host,
///  2026-11-30:
///  `/proc/<pid>/comm` and `cmdline` are answered while `cwd`,
///  `exe` and `fd` are refused).
///  The name carries no argument,
///  so a folder a person's command line holds stays out of a line this program prints.
///  A process that ended between the read and this one shows nothing,
///  and its words say it has ended.
///  The made time decides which fact the words report:
///  a time the records name is the one the process's start is compared with,
///  and a time nothing names is no comparison at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// workingProcess('/proc/4242', 4242, 'unreadable', true) // { pid, folder, made_time_known, name }
/// ```
fn working_process(
    entry: &Path,
    pid: u32,
    folder: WorkingFolder,
    made_time_known: bool,
) -> WorkingProcess {
    return WorkingProcess {
        pid,
        folder,
        made_time_known,
        name: name_of(entry),
    };
}

/// What:
///  The name the kernel shows for what one process runs,
///  or nothing when it shows none.
/// Why:
///  `/proc/<pid>/comm` holds the program's name as the kernel keeps it,
///  and it is one of the files a process that hides its working folder still answers
///  (measured on this host,
///  2026-11-30).
///  It holds no argument,
///  so nothing a person typed reaches a line this program prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// nameOf('/proc/4242') // 'kscreenlocker_greet'
/// ```
fn name_of(entry: &Path) -> String {
    let Ok(text) = crate::plain_file::read_plain_text_at(
        entry.join("comm").as_path(),
        PROCESS_NAME_FILE_LIMIT,
    ) else {
        return String::new();
    };
    return String::from(text.trim_end_matches(['\n', '\r']));
}

/// How many bytes of `/proc/<pid>/comm` this reads:
/// this program's own bound on the read,
/// not the kernel's limit on the name.
/// Why:
///  The kernel keeps a process's name in `TASK_COMM_LEN`,
/// which is 16 bytes including its end
///  (the kernel's `include/linux/sched.h`,
///  `TASK_COMM_LEN = 16`),
///  so the name it keeps is 15 bytes,
/// and the newline after it makes the file 16 bytes at most,
///  a quarter of this bound.
///  The number is this program's,
/// stated rather than derived from the kernel's constant,
///  because a name is another program's text and a bound is all this read needs.
///  It sits above the kernel's own limit,
/// so the kernel's truncation,
/// never this read,
///  decides where a name ends
///  and no name the kernel writes is refused here.
///  A file past the bound is refused rather than shortened,
///  and a refused read leaves the process with no name at all.
///  The file is read through `plain_file`,
/// which opens without blocking and refuses anything but a plain file.
///  No workload measurement and no owner's decision stand beside this value,
///  because the kernel's own `TASK_COMM_LEN` makes the file 16 bytes at most,
///  so no read of it reaches the bound it sets.
const PROCESS_NAME_FILE_LIMIT: u64 = 64;

/// What a read of one process's open files showed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum OpenFiles {
    /// A descriptor names a file of the worktree.
    Inside,
    /// Every descriptor was read and none names one.
    Outside,
    /// The descriptor table,
    /// or one descriptor's target,
    /// could not be read,
    /// so nothing proves what it holds.
    Unreadable,
}

/// What:
///  Whether a process this account could not see into may still be working in the worktree.
/// Why:
///   Two reads can be refused for the same reason,
///  a working folder and a descriptor table,
///  and both are judged by the same two facts:
///  another account's process is not this account's to wait for,
///  and a process that started before the worktree was made is taken to be outside it,
///  though one can change into it or open a file in it afterwards,
///  which is the miss the module doc names.
///  An age that cannot be read excuses nothing,
///  so the worktree stays.
///  What a hidden working folder is judged by besides this is the mount table the kernel answers for it,
///  and that reading belongs to the answer that keeps the worktree rather than here,
///  because the files a process holds open are read through paths this command's own namespace resolves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// couldBeWorkingInside(entry, procRoot, pid, uptime, worktreeAge) // boolean
/// ```
fn could_be_working_inside(
    entry: &Path,
    proc_root: &Path,
    pid: u32,
    uptime: Option<Duration>,
    worktree_age: Option<Duration>,
) -> bool {
    if !owned_by_this_account(entry) {
        return false;
    }
    return !started_before(started_ago(proc_root, pid, uptime), worktree_age);
}

/// What:
///  Whether the process at `entry` holds a file open inside the worktree,
///  its own Git directory excepted.
/// Why:
///   A descriptor is the kernel's own record of what a program is using,
///  so a file a program writes or watches there is found however that program was started.
///  The worktree's Git directory is left out because this program's own commit service
///  holds its marker file there for as long as it lives,
///  and a rule that counted it would keep every landed worktree a service runs for.
///  A process that ended while it was being read is not inside:
///  the kernel closed its descriptors with it,
///  and a descriptor that went between the listing and its link is no descriptor any more.
///  A table or a link that could not be read for another reason says nothing,
///  and none is never the answer to a read that did not happen:
///  a program can keep its working folder readable and stop every other reader of its descriptors
///  (measured on this host:
/// a password manager that runs from login),
///  and a refused read answering none takes the worktree out from under a file such a program holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// openFilesIn(entry, worktree, gitDir) // 'inside' | 'outside' | 'unreadable'
/// ```
fn open_files_in(
    entry: &Path,
    worktree: &Path,
    git_dir: &Path,
) -> OpenFiles {
    let descriptors: std::fs::ReadDir = match std::fs::read_dir(entry.join("fd")) {
        Ok(found) => found,
        // The process went while it was being read, and its descriptors went with it.
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return OpenFiles::Outside,
        Err(_refused) => return OpenFiles::Unreadable,
    };
    for listed in descriptors {
        let descriptor: std::fs::DirEntry = match listed {
            Ok(one) => one,
            Err(_unread) => return OpenFiles::Unreadable,
        };
        let target: std::path::PathBuf = match std::fs::read_link(descriptor.path()) {
            Ok(found) => found,
            // The descriptor closed between the listing and the read, so it holds no file now.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_refused) => return OpenFiles::Unreadable,
        };
        // The kernel appends this to a path whose file is already deleted, and the file itself is what a removal takes.
        let named: &Path = without_deleted_suffix(target.as_path());
        if named.starts_with(worktree) && !named.starts_with(git_dir) {
            return OpenFiles::Inside;
        }
    }
    return OpenFiles::Outside;
}

/// What:
///  The path a descriptor names,
///  without the text the kernel appends to a target whose file is already unlinked.
/// Why:
///  A program reading a file the worktree no longer holds still holds its descriptor,
///  and the file's directory is what a removal takes.
///  A target that is not text is used as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutDeletedSuffix = (target) => target.replace(/ \(deleted\)$/, '');
/// ```
fn without_deleted_suffix(target: &Path) -> &Path {
    let Some(text) = target.to_str() else {
        return target;
    };
    return match text.strip_suffix(DELETED_SUFFIX) {
        Some(stripped) => Path::new(stripped),
        None => target,
    };
}

/// The text the kernel appends to the target of a descriptor whose file is already unlinked.
const DELETED_SUFFIX: &str = " (deleted)";

/// What:
///  Whether a process that started this long ago is taken to be outside a folder this young.
/// Why:
///   A working folder is a directory the process changed into,
///  and a process that started before the worktree was made can change into it afterwards,
///  so this answers by a guess at which processes do that and not by a proof:
///  what it assumes is that a process works in the folder it started in.
///  A process younger than the worktree may be inside,
///  as may one whose age cannot be read,
///  and one that started before and came in anyway is the miss the module doc names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startedBefore(processAge, worktreeAge) // boolean
/// ```
fn started_before(
    process_age: Option<Duration>,
    worktree_age: Option<Duration>,
) -> bool {
    // `match` on both ages: only two ages can decide it, and every other pair keeps the worktree.
    let (Some(aged_process), Some(aged_folder)) = (process_age, worktree_age) else {
        return false;
    };
    return aged_process > aged_folder;
}

/// The first field of the process table's `uptime`,
/// which is how long this machine has been up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// uptimeOf(procRoot) // Duration | undefined
/// ```
fn uptime_of(proc_root: &Path) -> Option<Duration> {
    let text: String = std::fs::read_to_string(proc_root.join("uptime")).ok()?;
    let seconds: f64 = text.split_whitespace().next()?.parse::<f64>().ok()?;
    return Duration::try_from_secs_f64(seconds).ok();
}

/// The clock ticks one second holds,
/// which is how `stat` counts a process's start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ticksPerSecond() // number
/// ```
#[cfg(unix)]
fn ticks_per_second() -> f64 {
    // SAFETY: `sysconf` reads one system constant and touches no memory of this process.
    let ticks: libc::c_long = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
    return if ticks > 0 {
        f64::from(i32::try_from(ticks).unwrap_or(100))
    } else {
        100.0
    };
}

/// No clock ticks to read on a platform without Unix processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ticksPerSecond() // 100
/// ```
#[cfg(not(unix))]
fn ticks_per_second() -> f64 {
    return 100.0;
}

/// What:
///  How long ago one process started,
///  or nothing when the table does not say.
/// Why:
///   The start is the only thing the kernel still answers about a process that hides its working folder,
///  and this is the one reader of it (`/proc/<pid>/stat`,
/// field 22,
/// counted from this machine's boot).
///  The machine's uptime is read before the walk's own loop,
///  and a process that started after that read makes the subtraction go below zero,
///  which a clock cannot report:
///  such a process is answered as young as the clock can say,
///  and nothing then proves it older than the folder.
///  That is the safe answer for a removal,
///  and it is the case a control that reads the machine's whole table met
///  (`worktree_process_inside_tests.rs`,
///  `a_hidden_process_that_started_after_the_tables_uptime_may_be_inside`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startedAgo(procRoot, pid, uptime) // Duration | undefined
/// ```
fn started_ago(
    proc_root: &Path,
    pid: u32,
    uptime: Option<Duration>,
) -> Option<Duration> {
    let up: Duration = uptime?;
    let stat: String =
        std::fs::read_to_string(proc_root.join(pid.to_string()).join("stat")).ok()?;
    // The second field is the program's name in parentheses and may hold spaces and parentheses, so the fields after it
    // are counted from the last closing parenthesis: the start time is the twentieth of those.
    let after_name: &str = stat.rsplit_once(')')?.1;
    let start_ticks: f64 = after_name.split_whitespace().nth(19)?.parse::<f64>().ok()?;
    let started: Duration = Duration::try_from_secs_f64(start_ticks / ticks_per_second()).ok()?;
    return Some(up.saturating_sub(started));
}

/// What:
///  Whether the process entry belongs to the account this program runs as.
/// Why:
///   A folder only this account's processes hide is this account's to protect,
///  and another account's process is not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ownedByThisAccount('/proc/4242') // boolean
/// ```
#[cfg(unix)]
fn owned_by_this_account(entry: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    let Ok(theirs) = std::fs::metadata(entry) else {
        return false;
    };
    let Ok(ours) = std::fs::metadata(Path::new("/proc/self")) else {
        return false;
    };
    return theirs.uid() == ours.uid();
}

// UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
/// No account of its own on a platform without Unix users,
/// so a folder that cannot be read is read as another program's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ownedByThisAccount(entry) // false
/// ```
#[cfg(not(unix))]
fn owned_by_this_account(_entry: &Path) -> bool {
    return false;
}

/// Process look controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_process_inside_tests.rs"]
mod tests;
