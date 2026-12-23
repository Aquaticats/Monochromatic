//! What:
//!  The unit the removal's own control-group line names,
//!  the tasks the kernel lists in that unit's control group,
//!  the control-group path the same line prints,
//!  and the refusals a line that names no such unit answers,
//!  and one a file that could not be read answers,
//!  whose sentences are `the_refusal_sentences.rs`'s.
//! Why:
//!  The owner's fourth answer accepts a removal the service manager started,
//!  when its control group names its unit,
//!  and the design reads that as:
//!  the last component of the command's own unified control-group line,
//!  which must end `.service` or `.scope`,
//!  names the requester,
//!  and the tasks the kernel lists in that unit's control group are the processes this removal never ends
//!  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
//!  and `doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md`,
//!  "Under the service manager").
//!  The kernel writes one line per attached hierarchy,
//!  and the unified hierarchy is the line `0::$PATH`
//!  (`/proc/$PID/cgroup` in the kernel's cgroup v2 documentation,
//!  "Organizing Processes and Threads").
//!  A unit name is its own spelling and never unescaped:
//!  ASCII letters,
//!  digits,
//!  `:`,
//!  `-`,
//!  `_`,
//!  `.` and `\`,
//!  with every other byte as a C-style `\xNN` escape
//!  (`systemd.unit(5)`,
//!  "Valid unit names" and "String Escaping for Inclusion in Unit Names").
//!  So `/` never stands inside a name,
//!  and a dash inside a service or scope name is part of that name,
//!  while the escape text stays exactly as the kernel wrote it,
//!  because a manager asked for a unit by another spelling holds no unit.
//!  The group the line prints is the set's other two halves,
//!  so a file that cannot be read answers a refusal and never an empty half:
//!  a removal that cannot read it cannot tell which groups stand above the command,
//!  and the account's manager is one no force count ends
//!  (issue 6816).
//!  Nothing here signals,
//!  stops or ends any task:
//!  the answer is a name,
//!  a path and a list of process numbers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const named = theUnitTheLineNames(readFileSync('/proc/self/cgroup', 'utf8')); // throws NoUnitNamesThisCommand
//! const tasks = theTasksTheKernelLists(readFileSync(`/sys/fs/cgroup${named.cgroup}/cgroup.procs`, 'utf8'));
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text_at;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::a_locked_holders_own_unit::UNIFIED_HIERARCHY_PREFIX;
use std::path::Path;

/// What:
///  The file the kernel prints this process's control-group memberships in.
/// Why:
///  The read is about the removal's own process and no other's,
///  so it asks the kernel for the file that process already holds open on itself,
///  which no number a stale record names can redirect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OWN_CONTROL_GROUP_LINE = '/proc/self/cgroup';
/// ```
pub const OWN_CONTROL_GROUP_LINE: &str = "/proc/self/cgroup";

/// What:
///  The directory the kernel mounts the unified hierarchy on.
/// Why:
///  Each control group's own files are read below this root,
///  at the path the control-group line printed,
///  which is how the unit's tasks are found from its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONTROL_GROUP_ROOT = '/sys/fs/cgroup';
/// ```
pub const CONTROL_GROUP_ROOT: &str = "/sys/fs/cgroup";

/// What:
///  The kernel's file that lists the processes of one control group,
///  one process number per line.
/// Why:
///  It is the only place the kernel lists a control group's tasks,
///  and the design takes the unit's tasks as the set a removal never ends
///  (kernel cgroup v2 documentation,
///  "Core Interface Files",
///  `cgroup.procs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_TASKS_FILE = 'cgroup.procs';
/// ```
pub const THE_TASKS_FILE: &str = "cgroup.procs";

/// What:
///  The two unit types a requester's own line may end with,
///  as systemd spells them.
/// Why:
///  A slice,
///  a socket,
///  a mount or a bare control-group directory is no unit whose tasks a manager runs as one job,
///  and `systemd.unit(5)` ("Valid unit names") gives every other type a suffix of its own,
///  so these two alone say "a job of a service manager".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_UNIT_ENDINGS = ['.service', '.scope'];
/// ```
pub const THE_UNIT_ENDINGS: &[&str] = &[".service", ".scope"];

/// What:
///  How many bytes of the control-group line this reads.
/// Why:
///  A unit name is at most 255 characters (`systemd.unit(5)`),
///  and a path above it is a handful of slice names,
///  so this bound refuses a file another program swapped for a large one rather
///  than reading it into this process's memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_LINE_LIMIT = 64 * 1024;
/// ```
pub const THE_LINE_LIMIT: u64 = 64 * 1024;

/// What:
///  How many bytes of a unit's `cgroup.procs` this reads.
/// Why:
///  The file holds one line per process,
///  and a process number is seven digits at most on this kernel,
///  so this bound holds about nine thousand tasks and refuses a file that is not
///  the kernel's list rather than reading it whole.
///  Measured on this machine on 2026-11-29:
///  the run's own unit listed five processes in 49 bytes,
///  and the longest of the ninety-five `cgroup.procs` files under `/sys/fs/cgroup/user.slice` held 343 bytes
///  (`keep/cgroup-procs-bytes-and-the-shapes-of-this-machines-units.txt`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_TASKS_LIMIT = 64 * 1024;
/// ```
pub const THE_TASKS_LIMIT: u64 = 64 * 1024;

/// What:
///  The command's own control-group line a control states for this thread,
///  with the tasks a kernel would list in the unit it names.
/// Why:
///  The unit and the control group the removal spares come from the command's own line,
///  and a control that states the line and its tasks decides both answers wherever the test runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ACommandOwnLineAControlStates = { line: string; tasks: number[] };
/// ```
#[cfg(test)]
#[derive(Clone)]
struct ACommandOwnLineAControlStates {
    /// The control-group file's text the command's own read answers.
    line: String,
    /// The process numbers the unit's tasks file lists.
    tasks: Vec<i32>,
}

/// What:
///  The command's own control-group line and tasks a control stated for this thread,
///  or nothing when a read goes to the machine's own files.
/// Why:
///  `read_the_requesters_unit` and `read_the_command_own_cgroup_path` both answer from this one value,
///  so a control states one line and the two answers cannot disagree about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let statedCommandOwnLine: ACommandOwnLineAControlStates | undefined = undefined; // this thread only
/// ```
#[cfg(test)]
thread_local! {
    /// The command's own line and tasks a control stated for this thread,
    /// or nothing.
    static STATED_COMMAND_OWN_LINE: std::cell::RefCell<Option<ACommandOwnLineAControlStates>> =
        const { std::cell::RefCell::new(None) };
}

/// What:
///  What a control's stated command line was before this control replaced it,
///  restored when the value goes.
/// Why:
///  A guard restores the thread's line however the control ends,
///  so a failed assertion does not leave the next test reading a line it did not state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ACommandOwnLineStatedByAControl = { before: ACommandOwnLineAControlStates | undefined };
/// ```
#[cfg(test)]
pub(crate) struct ACommandOwnLineStatedByAControl {
    /// What the thread's line was before this control stated one.
    before: Option<ACommandOwnLineAControlStates>,
}

/// What:
///  State the command's own control-group line and tasks every read answers on this thread,
///  and answer the guard that puts the previous line back.
/// Why:
///  The removal spares the command's own unit and control group from that line,
///  so a control states it rather than the machine the test happens to run on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aCommandOwnLineAControlStates(line: string, tasks: number[]): ACommandOwnLineStatedByAControl {
///   const before = STATED_COMMAND_OWN_LINE.get();
///   STATED_COMMAND_OWN_LINE.set({ line, tasks });
///   return { before };
/// }
/// ```
#[cfg(test)]
pub(crate) fn a_command_own_line_a_control_states(
    line: &str,
    tasks: &[i32],
) -> ACommandOwnLineStatedByAControl {
    return ACommandOwnLineStatedByAControl {
        // What: the guard's saved answer, which is the line and tasks the thread held before this call.
        // Why:  the guard restores exactly this value when it goes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // before: STATED_COMMAND_OWN_LINE.replace(Some({ line: String(line), tasks: [...tasks] }))
        // ```
        before: STATED_COMMAND_OWN_LINE.with(|stated| {
            return stated.replace(Some(ACommandOwnLineAControlStates {
                line: String::from(line),
                tasks: tasks.to_vec(),
            }));
        }),
    };
}

/// What:
///  Restore the command line this thread held before the control stated one.
/// Why:
///  The line belongs to one control,
///  so it ends with the control that stated it even when an assertion stops the control early.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// finally { STATED_COMMAND_OWN_LINE.set(this.before); }
/// ```
#[cfg(test)]
impl Drop for ACommandOwnLineStatedByAControl {
    /// Put the thread's previous line and tasks back,
    /// which is the only thing this guard does.
    fn drop(&mut self) {
        STATED_COMMAND_OWN_LINE.with(|stated| {
            let _put_back: Option<ACommandOwnLineAControlStates> =
                stated.replace(self.before.clone());
        });
    }
}

/// What:
///  The command's own control-group line and tasks a control stated on this thread,
///  or nothing when this read goes to the machine's own files.
/// Why:
///  Both reads of that file ask this one value,
///  so a control's stated line reaches each answer and no read reaches the machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stated = STATED_COMMAND_OWN_LINE.get();
/// ```
#[cfg(test)]
fn the_command_own_line_a_control_stated() -> Option<ACommandOwnLineAControlStates> {
    return STATED_COMMAND_OWN_LINE.with(|stated| return stated.borrow().clone());
}

/// What:
///  The unit a control-group line names,
///  with the control-group path that line printed.
/// Why:
///  The path is where the kernel lists the unit's tasks,
///  and the name is what a manager and a person call the unit,
///  so the two travel together,
///  and no caller can pair one unit's name with another's directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheUnitOfTheLine = { unit: string; cgroup: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TheUnitOfTheLine {
    /// The unit's name as the kernel wrote it,
    /// escapes and all,
    /// such as `run-p498459-i546234.scope`.
    pub unit: String,
    /// The control-group path the line printed,
    /// such as `/user.slice/user-1000.slice/run-p498459-i546234.scope`.
    pub cgroup: String,
}

/// What:
///  The requester and the processes a forced removal never ends there.
/// Why:
///  The design gives the never-end set as this unit's tasks,
///  so one value carries the name a report prints,
///  and the numbers a sparing comparison reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheRequestersUnit = { unit: string; cgroup: string; tasks: number[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TheRequestersUnit {
    /// The unit's name as the kernel wrote it.
    pub unit: String,
    /// The control-group path the line printed.
    pub cgroup: String,
    /// The process numbers the kernel listed in that unit's control group,
    /// in the order it listed them.
    pub tasks: Vec<i32>,
}

/// What:
///  Why this command's own control-group line names no unit to take its tasks from.
/// Why:
///  Each cause is a different next act for a person:
///  a file the kernel could not be read asks about the process's own world,
///  a line that ends at a slice asks for a scope of the person's own,
///  and a list that is no list of process numbers says the file was replaced.
///  The design names one of them
///  ("a line whose last component names no unit refuses"),
///  and the read's other causes refuse for the same reason:
///  a set it cannot name is a set it cannot spare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NoUnitNamesThisCommand =
///   | { kind: 'the-line-could-not-be-read'; said: string }
///   | { kind: 'no-unified-line' }
///   | { kind: 'no-component'; line: string }
///   | { kind: 'last-component-is-no-unit'; component: string }
///   | { kind: 'the-tasks-could-not-be-read'; unit: string; said: string }
///   | { kind: 'the-tasks-are-not-the-kernels'; unit: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NoUnitNamesThisCommand {
    /// This process's own control-group file could not be read.
    TheLineCouldNotBeRead {
        /// What the read answered.
        said: String,
    },
    /// The file held no line of the form `0::<path>`.
    NoUnifiedLine,
    /// The unified line named no component at all.
    NoComponent {
        /// The unified line as the kernel wrote it.
        line: String,
    },
    /// The last component is no unit:
    /// a slice,
    /// a socket,
    /// a mount,
    /// or a bare control-group directory.
    LastComponentIsNoUnit {
        /// That component as the kernel wrote it.
        component: String,
    },
    /// The tasks of the unit the line names could not be read.
    TheTasksCouldNotBeRead {
        /// The unit the line named.
        unit: String,
        /// What the read answered.
        said: String,
    },
    /// The unit's tasks file held something that is no list of process numbers.
    TheTasksAreNotTheKernels {
        /// The unit the line named.
        unit: String,
    },
}

impl NoUnitNamesThisCommand {
    /// What:
    ///  The one piece of the kernel's own text this refusal shows a person,
    ///  and an empty text where the read gave none.
    /// Why:
    ///  The sentence that prints it escapes this text exactly once,
    ///  so the escape and the text it guards travel together,
    ///  and no cause reaches the line unescaped.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// refusal.theTextTheKernelWrote(); // the line, the component or the unit, else ''
    /// ```
    pub(crate) fn the_text_the_kernel_wrote(&self) -> &str {
        return match self {
            NoUnitNamesThisCommand::TheLineCouldNotBeRead {
                ..
            } => "",
            NoUnitNamesThisCommand::NoUnifiedLine => "",
            NoUnitNamesThisCommand::NoComponent {
                line,
            } => line.as_str(),
            NoUnitNamesThisCommand::LastComponentIsNoUnit {
                component,
            } => component.as_str(),
            NoUnitNamesThisCommand::TheTasksCouldNotBeRead {
                unit,
                ..
            } => unit.as_str(),
            NoUnitNamesThisCommand::TheTasksAreNotTheKernels {
                unit,
            } => unit.as_str(),
        };
    }
}

/// What:
///  The unit one `/proc/<pid>/cgroup` text names,
///  or why its last component is no unit.
/// Why:
///  The kernel prints one line per attached hierarchy,
///  and only the unified one,
///  the line `0::$PATH`,
///  names a unit of a manager the unified hierarchy holds.
///  A component holds no `/`,
///  because systemd replaces every `/` of a name with `-` when it escapes one,
///  so the split that finds the last component cannot cut a name in two.
///
/// # Errors
/// The text holds no unified line,
/// its path ends at no component,
/// or that component does not end with one of `THE_UNIT_ENDINGS`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const named = theUnitTheLineNames(text); // throws NoUnitNamesThisCommand
/// ```
pub fn the_unit_the_line_names(text: &str) -> Result<TheUnitOfTheLine, NoUnitNamesThisCommand> {
    // What: the one unified line, found by the kernel's prefix for it; every other line names another hierarchy.
    // Why:  a line of another hierarchy holds a path this hierarchy does not mount, so its last component says nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unified = text.split('\n').find((line) => line.startsWith(UNIFIED_HIERARCHY_PREFIX));
    // ```
    let mut found_line: Option<&str> = None;
    for line in text.lines() {
        if line.starts_with(UNIFIED_HIERARCHY_PREFIX) {
            found_line = Some(line);
            break;
        }
    }
    let Some(line) = found_line else {
        return Err(NoUnitNamesThisCommand::NoUnifiedLine);
    };
    // What: the control-group path the line printed, with the prefix taken off.
    // Why:  only what follows the prefix is a path under the unified hierarchy's root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = unified.slice(UNIFIED_HIERARCHY_PREFIX.length);
    // ```
    let path: &str = line.strip_prefix(UNIFIED_HIERARCHY_PREFIX).unwrap_or(line);
    // What: the last component that holds any text, which is the innermost unit or slice the process lives in.
    // Why:  that component alone says what the process's innermost group is called, and a trailing or doubled `/` names nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const last = path.split('/').filter((part) => part !== '').at(-1);
    // ```
    let mut found_component: Option<&str> = None;
    for part in path.split('/').rev() {
        if !part.is_empty() {
            found_component = Some(part);
            break;
        }
    }
    let Some(component) = found_component else {
        return Err(NoUnitNamesThisCommand::NoComponent {
            line: String::from(line),
        });
    };
    // What: whether the component ends with one of the two unit types a job of a service manager has.
    // Why:  a slice, socket, mount or bare directory ends otherwise, and none of those is a unit whose tasks are one job's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!THE_UNIT_ENDINGS.some((ending) => last.endsWith(ending))) throw { kind: 'last-component-is-no-unit', component: last };
    // ```
    let mut names_a_unit: bool = false;
    for ending in THE_UNIT_ENDINGS.iter() {
        if component.ends_with(ending) {
            names_a_unit = true;
            break;
        }
    }
    if !names_a_unit {
        return Err(NoUnitNamesThisCommand::LastComponentIsNoUnit {
            component: String::from(component),
        });
    }
    // What: the name as the kernel wrote it and the path that holds its control group.
    // Why:  a manager is asked for exactly this spelling, so the two reads cannot disagree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { unit: last, cgroup: path };
    // ```
    return Ok(TheUnitOfTheLine {
        unit: String::from(component),
        cgroup: String::from(path),
    });
}

/// What:
///  The control-group path one `/proc/<pid>/cgroup` text printed in the unified hierarchy,
///  whether or not its last component names a unit.
/// Why:
///  The tasks of the requester's own unit are one half of the processes a removal never ends,
///  and a command whose line names no unit still sits in a control group:
///  this machine's own harness prints `.../app.slice/claude-code-bash` for every command of one Bash tool,
///  which names no unit and is still the group the removal must spare,
///  so the path is read apart from the unit name the same line may not hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = thePathTheLinePrints('0::/user.slice/user-1000.slice/run-1.scope');
/// ```
pub(crate) fn the_path_the_line_prints(text: &str) -> Option<String> {
    let mut found_line: Option<&str> = None;
    for line in text.lines() {
        if line.starts_with(UNIFIED_HIERARCHY_PREFIX) {
            found_line = Some(line);
            break;
        }
    }
    let line: &str = found_line?;
    let path: &str = line.strip_prefix(UNIFIED_HIERARCHY_PREFIX).unwrap_or(line);
    return Some(String::from(path));
}

/// What:
///  Why the control group this command's own line prints could not be named.
/// Why:
///  The own-group half of the never-end set spares the group this path names,
///  and the above-the-unit half measures every other group against it,
///  so a command whose path was not read has nothing to measure "above this
///  command" from and would leave the account's manager endable.
///  A file the kernel refused and a text that holds no unified line are the two states the file can be in,
///  and each names what the read answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NoGroupNamesThisCommand = { kind: 'the-line-could-not-be-read'; said: string } | { kind: 'no-unified-line' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum NoGroupNamesThisCommand {
    /// This process's own control-group file could not be read,
    /// which is also the answer to a file larger than `THE_LINE_LIMIT`.
    TheLineCouldNotBeRead {
        /// What the read answered.
        said: String,
    },
    /// The file held no line of the form `0::<path>`.
    NoUnifiedLine,
}

/// What:
///  The control-group path this command's own line printed,
///  or why the line printed no path.
/// Why:
///  The processes a removal never ends are the command's own group and the tasks of the unit that group names,
///  and a command inside a harness's bare group has no unit to take tasks from,
///  so the group is read on its own.
///  A read that fails answers a refusal and never an empty half:
///  the set's two other halves are measured from this path,
///  and a removal that cannot read it cannot tell what stands above the command
///  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
///  "Four Low findings of the forced removal").
///
/// # Errors
/// The file could not be read,
/// or it held no unified line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const own = readTheCommandOwnCgroupPath(); // throws NoGroupNamesThisCommand
/// ```
pub(crate) fn read_the_command_own_cgroup_path() -> Result<String, NoGroupNamesThisCommand> {
    // What: the line a control stated for this thread, when one did.
    // Why:  a control states the unit and control group the removal reads,
    //  so no test reads them from the machine it happens to run on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stated = theCommandOwnLineAControlStated();
    // if (stated !== undefined) return thePathTheLinePrints(stated.line) ?? throw NoUnifiedLine;
    // ```
    #[cfg(test)]
    if let Some(stated) = the_command_own_line_a_control_stated() {
        return the_path_the_line_prints(stated.line.as_str())
            .ok_or(NoGroupNamesThisCommand::NoUnifiedLine);
    }
    // What: the read of the kernel's own file, through the one body a control also reads a text of its own with.
    // Why:  the release names the kernel's path and a control names a file it wrote,
    //  so the bound and the refusals are decided in one place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return theCommandOwnGroupAt(OWN_CONTROL_GROUP_LINE);
    // ```
    return the_command_own_group_at(Path::new(OWN_CONTROL_GROUP_LINE));
}

/// What:
///  The control-group path one control-group file prints,
///  or why that file printed no path.
/// Why:
///  The release reads the kernel's own file and a control reads a text it wrote,
///  so the path is the caller's,
///  and the bound,
///  the message and the two refusals are decided here once.
///
/// # Errors
/// The file could not be read,
/// or it held no unified line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const own = theCommandOwnGroupAt(path); // throws NoGroupNamesThisCommand
/// ```
pub(crate) fn the_command_own_group_at(path: &Path) -> Result<String, NoGroupNamesThisCommand> {
    // What: the file's own text, or the refusal that names what the kernel answered.
    // Why:  the message a person reads is the operating system's own words for the failure,
    //  so a matched `match` is used rather than a `?` that would drop them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text: string;
    // try { text = readPlainTextAt(OWN_CONTROL_GROUP_LINE, THE_LINE_LIMIT); }
    // catch (error) { return { kind: 'the-line-could-not-be-read', said: String(error) }; }
    // ```
    let text: String = match read_plain_text_at(path, THE_LINE_LIMIT) {
        Ok(text) => text,
        // What: `Err(NoGroupNamesThisCommand::TheLineCouldNotBeRead { said })` is the failure variant of this
        //       function's `Result`, carrying the operating system's text.
        // Why:  a read that failed names no group, and the caller turns that into the sentence a person reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'the-line-could-not-be-read', said: error.message };
        // ```
        Err(error) => {
            return Err(NoGroupNamesThisCommand::TheLineCouldNotBeRead {
                said: error.to_string(),
            });
        }
    };
    // What: the path the unified line printed, or the refusal of a text that holds no such line.
    // Why:  only a text with a `0::<path>` line names the group the rest of the set is measured from.
    // Gotcha: `.ok_or(...)` turns the `Option` into this function's `Result` and drops nothing, because the
    //       substituted value is a refusal and not a default.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = thePathTheLinePrints(text);
    // if (path === undefined) return { kind: 'no-unified-line' };
    // return path;
    // ```
    return the_path_the_line_prints(text.as_str()).ok_or(NoGroupNamesThisCommand::NoUnifiedLine);
}

/// What:
///  The process numbers one `cgroup.procs` text lists,
///  and nothing when the text is no such list.
/// Why:
///  The kernel writes one process number per line and nothing else
///  (kernel cgroup v2 documentation,
///  "Core Interface Files"),
///  so a line that is no number says the file was replaced by another program,
///  and a set read from it would spare numbers nobody holds.
///  The kernel may list one number twice,
///  so the list keeps what it read rather than counting distinct processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tasks = theTasksTheKernelLists(text); // undefined when a line is no number
/// ```
pub fn the_tasks_the_kernel_lists(text: &str) -> Option<Vec<i32>> {
    // What: the numbers read so far, one per line the kernel wrote.
    // Why:  the caller wants the whole list, and each line stands on its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tasks: number[] = [];
    // ```
    let mut tasks: Vec<i32> = Vec::new();
    for line in text.lines() {
        // What: one line as text, with what a line ends in taken off.
        // Why:  a number is the whole of a line, so whitespace around it is the only freedom the format has.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const word = line.trim();
        // ```
        let word: &str = line.trim();
        if word.is_empty() {
            continue;
        }
        // What: the number the line holds, or nothing when the line is no number.
        // Why:  a text that holds anything else was written by some other program,
        //  and `?` here answers nothing from the whole function, which is the same refusal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const task = /^[0-9]+$/.test(word) ? Number(word) : undefined; // and an undefined answers the whole read
        // ```
        let task: i32 = word.parse::<i32>().ok()?;
        tasks.push(task);
    }
    return Some(tasks);
}

/// What:
///  The requester's unit and its tasks,
///  read from this process's own control-group line,
///  and from the file the kernel lists that unit's tasks in.
/// Why:
///  One call answers the whole set the design gives a forced removal,
///  so a caller cannot take the name without the tasks,
///  or the tasks without the name.
///  `/proc/self/cgroup` and the unit's `cgroup.procs` are the kernel's own text,
///  read through the reader that cannot wait on a pipe.
///
/// # Errors
/// The line could not be read,
/// it names no unit,
/// the unit's tasks could not be read,
/// or the tasks file is no list of process numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unit = readTheRequestersUnit(); // throws NoUnitNamesThisCommand
/// ```
pub fn read_the_requesters_unit() -> Result<TheRequestersUnit, NoUnitNamesThisCommand> {
    // What: the line and tasks a control stated for this thread, when one did.
    // Why:  a control states the unit and control group the removal reads,
    //  so no test reads them from the machine it happens to run on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stated = theCommandOwnLineAControlStated();
    // if (stated !== undefined) {
    //   const named = theUnitTheLineNames(stated.line);   // throws NoUnitNamesThisCommand
    //   return { unit: named.unit, cgroup: named.cgroup, tasks: stated.tasks };
    // }
    // ```
    #[cfg(test)]
    if let Some(stated) = the_command_own_line_a_control_stated() {
        let named: TheUnitOfTheLine = the_unit_the_line_names(stated.line.as_str())?;
        return Ok(TheRequestersUnit {
            unit: named.unit,
            cgroup: named.cgroup,
            tasks: stated.tasks,
        });
    }
    // What: this process's own control-group file as text.
    // Why:  the refusal of a read names what the operating system answered, so a person knows what to look at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let line: string;
    // try { line = readPlainTextAt(OWN_CONTROL_GROUP_LINE, THE_LINE_LIMIT); }
    // catch (error) { throw { kind: 'the-line-could-not-be-read', said: String(error) }; }
    // ```
    let line: String = match read_plain_text_at(Path::new(OWN_CONTROL_GROUP_LINE), THE_LINE_LIMIT) {
        Ok(text) => text,
        Err(error) => {
            return Err(NoUnitNamesThisCommand::TheLineCouldNotBeRead {
                said: error.to_string(),
            });
        }
    };
    // What: the unit the line names and the control group that holds it.
    // Why:  the path built from it is where the kernel lists the unit's own tasks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = theUnitTheLineNames(line);
    // ```
    let named: TheUnitOfTheLine = the_unit_the_line_names(line.as_str())?;
    // What: the path of the unit's own tasks file under the unified hierarchy's root.
    // Why:  the line prints an absolute path, and joining it below the root reads the file the kernel lists it in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tasksPath = join(CONTROL_GROUP_ROOT, named.cgroup.replace(/^\//, ''), THE_TASKS_FILE);
    // ```
    let tasks_path: std::path::PathBuf = Path::new(CONTROL_GROUP_ROOT)
        .join(named.cgroup.trim_start_matches('/'))
        .join(THE_TASKS_FILE);
    // What: the unit's tasks file as text, or the refusal that names the unit whose read failed.
    // Why:  a set that could not be read is a set the removal cannot spare, so the refusal stops it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let listed: string;
    // try { listed = readPlainTextAt(tasksPath, THE_TASKS_LIMIT); }
    // catch (error) { throw { kind: 'the-tasks-could-not-be-read', unit: named.unit, said: String(error) }; }
    // ```
    let listed: String = match read_plain_text_at(tasks_path.as_path(), THE_TASKS_LIMIT) {
        Ok(text) => text,
        Err(error) => {
            return Err(NoUnitNamesThisCommand::TheTasksCouldNotBeRead {
                unit: named.unit,
                said: error.to_string(),
            });
        }
    };
    // What: the process numbers the kernel listed in that control group.
    // Why:  a text that is no such list is another program's file, and its numbers prove nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tasks = theTasksTheKernelLists(listed) ?? (() => { throw { kind: 'the-tasks-are-not-the-kernels', unit: named.unit }; })();
    // ```
    let Some(tasks) = the_tasks_the_kernel_lists(listed.as_str()) else {
        return Err(NoUnitNamesThisCommand::TheTasksAreNotTheKernels {
            unit: named.unit,
        });
    };
    // What: the name, the control group and the tasks as one value.
    // Why:  the never-end set and the name a report prints come from one read of one process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { unit: named.unit, cgroup: named.cgroup, tasks };
    // ```
    return Ok(TheRequestersUnit {
        unit: named.unit,
        cgroup: named.cgroup,
        tasks,
    });
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_requesters_unit_tests.rs"]
mod tests;
