//! Reading the process tree of this session from `/proc`.
//!
//! The keyboard monitor lets only the Orca started by this session call it.
//!  The session's own Orca sandbox is a `bubblewrap` process under a supervisor child of this
//!  session,
//!  and Orca is a descendant of that `bubblewrap` process.
//! Looking for the caller's ancestors in `/proc` proves that relation without searching for an
//!  Orca outside this session.
//! Every walk is bounded so a malformed or cyclic parent entry cannot loop forever.

/// How many parent links one ancestry walk follows before giving up.
///
/// What:
///      `const MAX_ANCESTRY_DEPTH: usize = 128`.
/// Why:
///       A real process tree is far shallower,
///  and a cycle or corrupt entry must end the walk instead of looping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_ANCESTRY_DEPTH = 128;
/// ```
const MAX_ANCESTRY_DEPTH: usize = 128;

/// Reads the command name and parent process number of one process from `/proc`.
///
/// What:
///      `pub fn process_name_and_parent(pid: u32) -> Option<(String, u32)>`.
///  Parses `/proc/<pid>/stat` as `(command name, parent pid)`,
///  returning `None` when the process is gone or the entry is malformed.
/// Why:
///       The name distinguishes Orca from other processes,
///  and the parent chain places a caller inside this session's sandbox.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processNameAndParent(pid: number): [string, number] | undefined {
///   const stat = readFileSync(`/proc/${pid}/stat`, "utf8");
///   const close = stat.lastIndexOf(") ");
///   const name = stat.slice(stat.indexOf("(") + 1, close);
///   const ppid = Number(stat.slice(close + 2).trim().split(/\s+/)[1]);
///   return [name, ppid];
/// }
/// ```
///
/// # Errors
///
/// Returns `None` when `/proc/<pid>/stat` cannot be read or does not have the expected shape.
pub fn process_name_and_parent(pid: u32) -> Option<(String, u32)> {
    let path = format!("/proc/{pid}/stat");
    let content = std::fs::read_to_string(path).ok()?;
    let open = content.find('(')?;
    let close = content.rfind(") ")?;
    if close <= open {
        return None;
    }
    let name = content.get(open + 1..close)?.to_owned();
    let rest = content.get(close + 2..)?;
    let mut fields = rest.split_whitespace();
    let _state = fields.next()?;
    let parent = fields.next()?.parse::<u32>().ok()?;
    return Some((name, parent));
}

/// Answers whether `pid` is one of `roots` or a descendant of one of them.
///
/// What:
///      `pub fn process_belongs_to_roots(pid: u32, roots: &[u32]) -> bool`.
///  Walks parent links from `pid` until it meets a root,
///  reaches process 0,
///  or exhausts `MAX_ANCESTRY_DEPTH`.
/// Why:
///       The session knows the `bubblewrap` and supervisor process numbers it started,
///  so this check accepts only processes inside that sandbox,
///  never one from the host or another session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processBelongsToRoots(pid: number, roots: number[]): boolean {
///   let current = pid;
///   for (let depth = 0; depth < MAX_ANCESTRY_DEPTH; depth++) {
///     if (roots.includes(current)) return true;
///     const entry = processNameAndParent(current);
///     if (!entry || entry[1] === 0 || entry[1] === current) return false;
///     current = entry[1];
///   }
///   return false;
/// }
/// ```
#[must_use]
pub fn process_belongs_to_roots(
    pid: u32,
    roots: &[u32],
) -> bool {
    if pid == 0 {
        return false;
    }
    let mut current = pid;
    for _depth in 0..MAX_ANCESTRY_DEPTH {
        if roots.contains(&current) {
            return true;
        }
        let Some((_name, parent)) = process_name_and_parent(current) else {
            return false;
        };
        if parent == 0 || parent == current {
            return false;
        }
        current = parent;
    }
    return false;
}

/// Answers whether `pid` has command name `name` and belongs to `ancestor`.
///
/// What:
///      `pub fn process_is_named_descendant(pid: u32, name: &str, ancestor: u32) -> bool`.
///  Checks the process's `/proc` command name and that its parent chain reaches `ancestor`.
/// Why:
///       Before the sandbox root numbers are recorded,
///  the session can still recognize its own Orca by name under its own process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processIsNamedDescendant(pid: number, name: string, ancestor: number): boolean {
///   const entry = processNameAndParent(pid);
///   return entry !== undefined && entry[0] === name && processBelongsToRoots(pid, [ancestor]);
/// }
/// ```
#[must_use]
pub fn process_is_named_descendant(
    pid: u32,
    name: &str,
    ancestor: u32,
) -> bool {
    let Some((observed_name, _parent)) = process_name_and_parent(pid) else {
        return false;
    };
    if observed_name != name {
        return false;
    }
    return process_belongs_to_roots(pid, &[ancestor]);
}

/// What:
///      `#[cfg(test)] #[path = "process_tree_tests.rs"] mod tests;`.
/// Why:
///       Keep the process-tree tests beside the readers they check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import "./process_tree_tests";
/// ```
#[cfg(test)]
#[path = "process_tree_tests.rs"]
mod tests;
