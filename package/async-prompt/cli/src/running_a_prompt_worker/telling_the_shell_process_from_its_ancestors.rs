//! What:
//! Reads which shell process owns a prompt by looking at the process's command name,
//! its ancestors and what the shell is blocked on.
//! Why:
//! Bash and PowerShell on Linux receive the worker's own painting only when the passed process is that shell
//! and its line editor is waiting for typing,
//! and a wrapper script around `async-prompt start` must be walked past to find it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function processCommandName(pid: number): string | undefined;
//! function findAncestorWithCommandName(startingPid: number, name: string): number | undefined;
//! function isAWaitForAKey(waitChannel: string): boolean;
//! function processWaitChannel(pid: number): string | undefined;
//! function terminalIsNonCanonical(terminal: File): boolean;
//! ```

/// Imports the file type the terminal mode check reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a terminal is a file descriptor number in Node.
/// ```
#[cfg(target_os = "linux")]
use std::fs::File;

/// What:
/// The environment variable a test sets to force the wait-channel reading instead of `/proc/<pid>/wchan`.
/// `&str` is borrowed text;
/// its sibling `String` owns it and is not needed for a constant.
/// Why:
/// This is a stand-in for a kernel or sandbox whose wait channel is unreadable or reports another symbol.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FORCED_WAIT_CHANNEL_VARIABLE = 'ASYNC_PROMPT_TEST_WCHAN_READING';
/// ```
#[cfg(target_os = "linux")]
const FORCED_WAIT_CHANNEL_VARIABLE: &str = "ASYNC_PROMPT_TEST_WCHAN_READING";

/// What:
/// The forced wait-channel value that stands in for an unreadable `/proc/<pid>/wchan`.
/// `&str` is borrowed text,
/// the form the environment variable is compared in.
/// Why:
/// A read failure yields no channel,
/// which the bash wait must treat as unavailable rather than waiting out the prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNREADABLE_WAIT_CHANNEL_READING = 'unreadable';
/// ```
#[cfg(target_os = "linux")]
const UNREADABLE_WAIT_CHANNEL_READING: &str = "unreadable";

/// What:
/// The most parent processes `find_ancestor_with_command_name` looks through.
/// `usize` is what a range count uses (siblings:
/// `u32`,
/// `u64`).
/// Why:
/// Process trees on this machine are far shallower,
/// and the bound guarantees the walk ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_ANCESTOR_STEPS = 64;
/// ```
#[cfg(target_os = "linux")]
pub(super) const MAX_ANCESTOR_STEPS: usize = 64;

/// What:
/// Reads the command name of one process from `/proc/<pid>/comm`.
/// `Option<String>` is the trimmed name or `None` when the process is gone or unreadable.
/// Why:
/// The painter only uses the bash select wait or the PowerShell marker when the passed process is that shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processCommandName(pid: number): string | undefined {
///   try { return readFileSync(`/proc/${pid}/comm`, 'utf8').trim(); } catch { return undefined; }
/// }
/// ```
#[cfg(target_os = "linux")]
pub(super) fn process_command_name(pid: i32) -> Option<String> {
    // What:
    // `std::fs::read_to_string(format!("/proc/{pid}/comm"))` reads the process's command name;
    // `.ok()` turns a read failure into `None`, and `.map(|name| name.trim().to_string())` trims and owns it.
    // Why:
    // The name tells whether the parent is the shell whose prompt wait applies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return readProcFile(pid, 'comm')?.trim();
    // ```
    return std::fs::read_to_string(format!("/proc/{pid}/comm"))
        .ok()
        .map(|name| return name.trim().to_string());
}

/// What:
/// Walks a process's ancestors for the nearest one whose command name is `name`.
/// `Option<i32>` is that process number or `None` when no ancestor in the bounded walk has the name.
/// Why:
/// A wrapper shell script around `async-prompt start` sits between the interactive shell and the worker,
/// so `start` walks past that wrapper to pass the real shell process number to the painter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findAncestorWithCommandName(pid: number, name: string): number | undefined {
///   for (let steps = 0; steps < MAX_ANCESTOR_STEPS; steps++) {
///     const comm = processCommandName(pid);
///     if (comm === undefined) return undefined;
///     if (comm === name) return pid;
///     pid = parentProcessId(pid);
///     if (pid === undefined || pid <= 1) return undefined;
///   }
///   return undefined;
/// }
/// ```
#[cfg(target_os = "linux")]
pub fn find_ancestor_with_command_name(
    starting_pid: i32,
    name: &str,
) -> Option<i32> {
    // What:
    // `pid` is the process number looked at this turn, starting from the given process and moving to its parent.
    // Why:
    // The nearest matching ancestor is the interactive shell that owns the prompt.
    let mut pid: i32 = starting_pid;
    // What:
    // `for _ in 0..MAX_ANCESTOR_STEPS` bounds the walk so a malformed process record cannot loop forever.
    // Why:
    // Process trees are finite, and a bounded walk satisfies the rule for recursive walks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let step = 0; step < MAX_ANCESTOR_STEPS; step++) { ... }
    // ```
    for _ in 0..MAX_ANCESTOR_STEPS {
        // `if process_command_name(pid).as_deref() == Some(name)` returns this process when its name matches.
        if process_command_name(pid).as_deref() == Some(name) {
            return Some(pid);
        }
        // What:
        // `let parent_pid = parent_process_id(pid)?` reads this process's parent or returns `None`.
        // Why:
        // A missing process record means the walk left the live process tree.
        let parent_pid: i32 = parent_process_id(pid)?;
        // `if parent_pid <= 1` stops before the init process or an unset parent.
        if parent_pid <= 1 {
            return None;
        }
        // `pid = parent_pid` moves the walk to the next ancestor.
        pid = parent_pid;
    }
    // `None` means the bounded walk found no ancestor with the wanted name.
    return None;
}

/// What:
/// The kernel functions bash is asleep in while readline waits for a key.
/// `[&str; 2]` is a list of a fixed length (siblings:
/// `Vec<&str>`,
/// which can grow,
/// and `&[&str]`,
/// which only borrows a list).
/// Why:
/// Readline waits in `select`,
/// whose kernel function `do_select` sleeps by calling `poll_schedule_timeout`
/// ([`fs/select.c` of Linux 6.18](https://github.com/torvalds/linux/blob/v6.18/fs/select.c#L601)).
/// The compiler that built the kernel may fold the second into the first,
/// and `/proc/<pid>/wchan` names the innermost of the two that is left,
/// so the same wait has either name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KERNEL_FUNCTIONS_OF_A_KEY_WAIT = ['do_select', 'poll_schedule_timeout'] as const;
/// ```
#[cfg(target_os = "linux")]
const KERNEL_FUNCTIONS_OF_A_KEY_WAIT: [&str; 2] = ["do_select", "poll_schedule_timeout"];

/// What:
/// Says whether a wait-channel name is readline's wait for a key.
/// `wait_channel` is borrowed text as `/proc/<pid>/wchan` gives it;
/// `bool` is true for either kernel function of that wait,
/// also with an ending such as `.constprop.0` or `.isra.0`.
/// Why:
/// A compiler adds such an ending to a function it made a special copy of.
/// Comparing the whole name with one spelling made every late result wait for the fallback on such a kernel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isAWaitForAKey(waitChannel: string): boolean {
///   const functionName = waitChannel.split('.')[0];
///   return KERNEL_FUNCTIONS_OF_A_KEY_WAIT.includes(functionName);
/// }
/// ```
#[cfg(target_os = "linux")]
pub fn is_a_wait_for_a_key(wait_channel: &str) -> bool {
    // What:
    // `split_once('.')` cuts the text at its first dot and gives both sides,
    // or `None` when there is no dot.
    // Why:
    // No C function name holds a dot, so everything from the first one on is the compiler's ending.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const functionName = waitChannel.split('.')[0];
    // ```
    let function_name: &str = match wait_channel.split_once('.') {
        // `Some((name, _ending))` keeps the side before the dot and ignores the compiler's ending.
        Some((name, _ending)) => name,
        // `None` means the name has no ending, so all of it is the function's name.
        None => wait_channel,
    };
    // `.contains(&function_name)` compares the name with each entry; `&` lends it for the comparison.
    return KERNEL_FUNCTIONS_OF_A_KEY_WAIT.contains(&function_name);
}

/// What:
/// Reads the wait-channel symbol of one process from `/proc/<pid>/wchan`.
/// `Option<String>` is the trimmed symbol or `None` when it cannot be read.
/// Why:
/// Bash's `do_select` symbol shows that readline has finished drawing its prompt and is blocked waiting for a key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processWaitChannel(pid: number): string | undefined {
///   try { return readFileSync(`/proc/${pid}/wchan`, 'utf8').trim(); } catch { return undefined; }
/// }
/// ```
#[cfg(target_os = "linux")]
pub(super) fn process_wait_channel(pid: i32) -> Option<String> {
    // What:
    // `if let Ok(forced) = std::env::var(FORCED_WAIT_CHANNEL_VARIABLE)` lets a test supply the reading.
    // Why:
    // A deterministic test needs to simulate an unreadable or differently reported wait channel on this kernel.
    if let Ok(forced) = std::env::var(FORCED_WAIT_CHANNEL_VARIABLE) {
        // `forced.trim()` ignores surrounding whitespace as reading the file does.
        let trimmed: &str = forced.trim();
        // `if trimmed == UNREADABLE_WAIT_CHANNEL_READING` stands in for a failed read.
        if trimmed == UNREADABLE_WAIT_CHANNEL_READING {
            return None;
        }
        // `return Some(trimmed.to_string())` gives the forced reading as owned text.
        return Some(trimmed.to_string());
    }
    // What:
    // `std::fs::read_to_string(format!("/proc/{pid}/wchan"))` reads the blocking symbol;
    // `.ok()` gives `None` on failure and `.map(...)` trims and owns it.
    // Why:
    // The symbol `do_select` shows bash is blocked in readline's key wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return readProcFile(pid, 'wchan')?.trim();
    // ```
    return std::fs::read_to_string(format!("/proc/{pid}/wchan"))
        .ok()
        .map(|wait_channel| return wait_channel.trim().to_string());
}

/// What:
/// Reads one process's parent process number from `/proc/<pid>/status`.
/// `Option<i32>` is the parent number or `None` when the record cannot be read or holds no `PPid` line.
/// Why:
/// Walking a process's ancestors needs each parent number to move one step up the process tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parentProcessId(pid: number): number | undefined {
///   try {
///     const status = readFileSync(`/proc/${pid}/status`, 'utf8');
///     const line = status.split('\n').find((l) => l.startsWith('PPid:'));
///     return line ? Number(line.split(/\s+/)[1]) : undefined;
///   } catch { return undefined; }
/// }
/// ```
#[cfg(target_os = "linux")]
pub(super) fn parent_process_id(pid: i32) -> Option<i32> {
    // What:
    // `std::fs::read_to_string(format!("/proc/{pid}/status"))` reads the process's status lines;
    // `.ok()` gives `None` on failure.
    // Why:
    // The parent number is one process a step above this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = readProcFile(pid, 'status');
    // ```
    let status_text: String = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
    // `for line in status_text.lines()` walks the status lines one at a time.
    for line in status_text.lines() {
        // `let Some(parent_text) = line.strip_prefix("PPid:")` takes the parent number text after the label.
        let Some(parent_text) = line.strip_prefix("PPid:") else {
            continue;
        };
        // `parent_text.trim().parse::<i32>()` reads the number; `.ok()` gives `None` when malformed.
        return parent_text.trim().parse::<i32>().ok();
    }
    // `None` means this status record had no parent line.
    return None;
}

/// What:
/// Says whether the terminal behind `terminal` has canonical mode off.
/// `bool` is true when the line editor holds the terminal in its typing mode.
/// Why:
/// Both readline and PSReadLine turn canonical mode off when the line editor takes the terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function terminalIsNonCanonical(terminal: File): boolean {
///   try { return (tcgetattr(terminal).lflag & ICANON) === 0; } catch { return false; }
/// }
/// ```
#[cfg(target_os = "linux")]
pub(super) fn terminal_is_non_canonical(terminal: &File) -> bool {
    // What:
    // `rustix::termios::tcgetattr(terminal)` reads the terminal's modes and gives a `Result`;
    // `.local_modes.contains(LocalModes::ICANON)` tests canonical mode; `.unwrap_or(true)` treats an unreadable terminal as still canonical.
    // Why:
    // Only when `ICANON` is clear has the line editor taken the terminal for typing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return !tcgetattr(terminal).local_modes.has(ICANON); } catch { return false; }
    // ```
    return rustix::termios::tcgetattr(terminal)
        .map(|termios| {
            return !termios
                .local_modes
                .contains(rustix::termios::LocalModes::ICANON);
        })
        .unwrap_or(false);
}
