//! What:
//!  The search for who keeps a dataset busy when the pool refused to destroy it:
//!  every process this account can read,
//!  and the mount table of every mount namespace it can read.
//! Why:
//!  The scan before a destroy looks for mounts that name the dataset,
//!  and an overlay whose layer lies inside the worktree names none,
//!  so a refused removal named nobody
//!  (`doc/troubleshooting/buildah-context-overlay-keeps-a-zfs-worktree-busy.md`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const found = whoKeepsItBusy({ procRoot: '/proc', dataset, places: [worktree], bound });
//! report(found.lines());
//! ```

/// What:
///  Bring in the record one holder of a held worktree is written as,
///  and the mark that says the holder is an overlay.
/// Why:
///  A removal the commit service carries out waits for the holders this search names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Holder, LAYER_HOLDER_MARK } from './heldWorktreeRecord';
/// ```
use super::held_worktree_record::{
    AHolderOfAHeldWorktree,
    LAYER_HOLDER_MARK,
};
/// What:
///  Bring in the reader of an overlay's layers.
/// Why:
///  A layer inside the worktree keeps its dataset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theLayersOf } from './theLayersAnOverlayMountNames';
/// ```
use super::the_layers_an_overlay_mount_names::the_layers_of;
/// What:
///  Bring in the reader of one mount table row.
/// Why:
///  One reader of the table's escapes serves the whole program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MountFacts, parseMountTable } from './mountedDisks';
/// ```
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::{
    MountFacts,
    parse_mount_table,
};
/// What:
///  Bring in the words a report names a process with:
///  its number,
///  its program and when it started.
/// Why:
///  Every report of a holder names a process alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { processWords } from './holderWords';
/// ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_holder_words_a_report_prints::the_process_words_for_a_process_number;
/// What:
///  Bring in the read of one process:
///  working folder,
///  root,
///  program,
///  open files and mappings.
/// Why:
///  It is the read the removal's other holder searches make.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AReadThatShowsAPathHolder, whatOneTaskShows } from './pathHolders';
/// ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_path_holders_the_commands_namespace_has::{
    AReadThatShowsAPathHolder,
    WhatOneTaskShows,
    what_one_task_shows,
};
/// What:
///  The most holders one result names,
///  as the other scans bound theirs.
/// Why:
///  A report is read by a person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAXIMUM_DETAIL_LINES } from './holderScan';
/// ```
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::MAXIMUM_DETAIL_LINES;
/// What:
///  Bring in the reader that refuses anything but a plain file and stops at a byte limit,
///  and the limit of a mount table.
/// Why:
///  A table is read whole or not at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MOUNT_TABLE_LIMIT, readPlainFile } from './plainFile';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    MOUNT_TABLE_LIMIT,
    read_plain_file,
};
/// What:
///  `HashMap` and `HashSet`,
///  TypeScript's `Map` and `Set`.
/// Why:
///  Each mount table is read once for its namespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Map and Set.
/// ```
use std::collections::{
    HashMap,
    HashSet,
};
/// What:
///  A borrowed path (`Path`) and an owned one (`PathBuf`).
/// Why:
///  The places and the process folders are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  A span of time and a moment of a clock that only goes forward.
/// Why:
///  The search has a bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now().
/// ```
use std::time::{
    Duration,
    Instant,
};

/// The file system type an overlay's row carries.
const OVERLAY: &str = "overlay";

/// What:
///  How long one search may take before it stops and says so.
/// Why:
///  A person waits for the answer.
///  One search of this workstation's processes,
///  in a test build,
///  took 0.75 s on 2026-12-24
///  (the printed line of `a_child_standing_in_a_folder_is_found_among_this_machines_processes`),
///  so the bound is well above a search that works
///  and still ends one over a process table that stalls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SEARCH_BOUND_MS = 10_000;
/// ```
pub(super) const SEARCH_BOUND: Duration = Duration::from_secs(10);

/// What:
///  What one search is asked:
///  the folder that lists the processes,
///  the dataset the pool refused,
///  the folders whose use keeps it,
///  and the bound.
///  `'a` says the value borrows from its caller and lives no longer.
/// Why:
///  A control hands a process folder of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Search = { procRoot: string; dataset: string; places: string[]; boundMs: number };
/// ```
pub(super) struct TheRefusedDestroySearch<'a> {
    /// `/proc`,
    /// or a control's stand-in for it.
    pub(super) proc_root: &'a Path,
    /// The dataset the pool would not destroy.
    pub(super) dataset: &'a str,
    /// The worktree's folders.
    pub(super) places: &'a [PathBuf],
    /// The bound of this search.
    pub(super) bound: Duration,
}

/// What:
///  One way a process,
///  or a mount of its namespace,
///  keeps the worktree.
///  An `enum` is one of several shapes,
///  like a tagged union.
/// Why:
///  Each way is ended differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Way = { kind: 'process'; how: Read } | { kind: 'mount'; at: string } | { kind: 'layer'; option; folder; at };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AWayOfKeeping {
    /// The process itself stands in the worktree,
    /// runs from it,
    /// or holds a file of it.
    Itself(AReadThatShowsAPathHolder),
    /// A mount of the dataset,
    /// or a mount inside the worktree,
    /// in its mount namespace.
    AMount {
        /// Where it is mounted.
        at: PathBuf,
    },
    /// An overlay of its mount namespace with a layer inside the worktree.
    ALayer {
        /// The option that named the folder.
        option: String,
        /// The folder inside the worktree.
        folder: PathBuf,
        /// Where the overlay is mounted.
        at: PathBuf,
    },
}

/// What:
///  One process that keeps the worktree,
///  itself or as the one its mount namespace is named by.
/// Why:
///  A person is told of each once,
///  with every way it keeps it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Keeper = { pid; words; ways; namespace?; userNamespace?; others: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AKeeper {
    /// The process number.
    pub(super) pid: u32,
    /// Its number,
    /// program and start,
    /// as every report says them.
    pub(super) words: String,
    /// Every way found.
    pub(super) ways: Vec<AWayOfKeeping>,
    /// Its mount namespace,
    /// and nothing where that could not be read.
    pub(super) namespace: Option<String>,
    /// Whether its mount namespace is the searching command's own.
    pub(super) in_our_mount_namespace: bool,
    /// Whether its user namespace is another than the searching command's.
    pub(super) in_another_user_namespace: bool,
    /// How many other processes share its mount namespace.
    pub(super) others_in_the_namespace: usize,
}

/// What:
///  Everything one search found,
///  and everything it could not read.
/// Why:
///  A report that names nobody must say what it did not see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Found = { keepers; unreadProcesses; unreadTables; cutRows; notLookedAt; listingRefused?; bound };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WhoKeepsItBusy {
    /// The processes found.
    pub(super) keepers: Vec<AKeeper>,
    /// Processes whose working folder,
    /// root,
    /// program or open files could not be read.
    pub(super) unread_processes: usize,
    /// Mount namespaces whose table no process gave.
    pub(super) unread_tables: usize,
    /// Rows of a table that could not be read as rows,
    /// or were cut short.
    pub(super) cut_rows: usize,
    /// Processes the search never reached because its bound or its list ran out.
    pub(super) not_looked_at: usize,
    /// Why the processes could not be listed at all.
    pub(super) listing_refused: Option<String>,
    /// Whether the bound of time ended the search.
    pub(super) bound_ended: Option<Duration>,
}

/// What:
///  Whether one path lies in one of the places.
///  `starts_with` compares whole parts of a path,
///  so `/a/bc` is not under `/a/b`.
/// Why:
///  A folder whose name only begins like the worktree's is another folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isInside = (p, places) => places.some(place => p === place || p.startsWith(place + '/'));
/// ```
fn is_inside(
    path: &Path,
    places: &[PathBuf],
) -> bool {
    for place in places {
        // What: `as_path` lends the owned path as a borrowed one.
        // Why:  `starts_with` takes a borrowed path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (path.startsWith(place)) return true;
        // ```
        if path.starts_with(place.as_path()) {
            return true;
        }
    }
    return false;
}

/// What:
///  The ways one mount row keeps the worktree.
/// Why:
///  A mount of the dataset itself,
///  a mount placed inside the worktree and an overlay layer each pin it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWaysOfARow(row, search, ways): void
/// ```
fn the_ways_of_a_row(
    row: &MountFacts,
    search: &TheRefusedDestroySearch<'_>,
    ways: &mut Vec<AWayOfKeeping>,
) {
    // What: `strip_prefix` answers what follows the dataset's name, or nothing when the source does not begin with it.
    // Why:  `pool/a` mounts itself or its snapshot `pool/a@s`, and `pool/ab` is another dataset.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ofIt = row.source === dataset || row.source.startsWith(dataset + '@') || row.source.startsWith(dataset + '/');
    // ```
    let of_the_dataset: bool = match row.source.strip_prefix(search.dataset) {
        Some(rest) => rest.is_empty() || rest.starts_with('@') || rest.starts_with('/'),
        None => false,
    };
    if of_the_dataset || is_inside(row.mount_point.as_path(), search.places) {
        // What: `clone` makes an owned copy of the path.
        // Why:  the way outlives the row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ways.push({ kind: 'mount', at: row.mountPoint });
        // ```
        ways.push(AWayOfKeeping::AMount {
            at: row.mount_point.clone(),
        });
    }
    if row.filesystem_type != OVERLAY {
        return;
    }
    for layer in the_layers_of(row.super_options.as_slice()) {
        if is_inside(layer.folder.as_path(), search.places) {
            ways.push(AWayOfKeeping::ALayer {
                option: layer.option,
                folder: layer.folder,
                at: row.mount_point.clone(),
            });
        }
    }
}

/// What:
///  The ways every row of one table keeps the worktree,
///  and how many rows could not be read.
///  The answer is a pair,
///  a TypeScript tuple.
/// Why:
///  A row that is cut short is something not read,
///  never something that keeps nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theWaysOfATable(table, search): [Way[], number]
/// ```
fn the_ways_of_a_table(
    table: &[u8],
    search: &TheRefusedDestroySearch<'_>,
) -> (Vec<AWayOfKeeping>, usize) {
    let mut ways: Vec<AWayOfKeeping> = Vec::new();
    let mut cut_rows: usize = 0;
    // What: `split` cuts at every line break; `b'\n'` is that byte and `|byte| ...` an arrow function.
    // Why:  the table has one mount in each line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of table.split('\n')) { ... }
    // ```
    for line in table.split(|byte| return *byte == b'\n') {
        if line.is_empty() {
            continue;
        }
        let rows: Vec<MountFacts> = parse_mount_table(line);
        if rows.is_empty() {
            cut_rows += 1;
            continue;
        }
        for row in &rows {
            the_ways_of_a_row(row, search, &mut ways);
        }
    }
    // The kernel ends every row with a line break, so a table that does not end with one was cut.
    if !table.is_empty() && !table.ends_with(b"\n") {
        cut_rows += 1;
    }
    return (ways, cut_rows);
}

/// What:
///  The name of one namespace of a process,
///  read from its link,
///  and nothing where the link could not be read.
///  `Option<String>` is `string | undefined`.
/// Why:
///  Two processes of one mount namespace share one table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namespaceOf = (process, kind) => tryReadlink(`${process}/ns/${kind}`);
/// ```
fn the_namespace_of(
    process: &Path,
    kind: &str,
) -> Option<String> {
    // What: `ok()?` leaves with nothing when the read failed; `to_string_lossy` turns the link's bytes into text.
    // Why:  `mnt:[4026531841]` is text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return fs.readlinkSync(path.join(process, 'ns', kind));
    // ```
    let target: PathBuf = std::fs::read_link(process.join("ns").join(kind)).ok()?;
    return Some(target.to_string_lossy().into_owned());
}

/// What:
///  Whether a refusal to read says that the process ended.
/// Why:
///  A process that ended keeps nothing and was not missed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ended = (error) => ['ENOENT', 'ESRCH', 'EINVAL'].includes(error.code);
/// ```
fn it_ended(refusal: &std::io::Error) -> bool {
    // What: `matches!` tests a value against several shapes.
    // Why:  a zombie's table answers `EINVAL`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [ENOENT, ESRCH, EINVAL].includes(refusal.errno);
    // ```
    return matches!(
        refusal.raw_os_error(),
        Some(libc::ENOENT) | Some(libc::ESRCH) | Some(libc::EINVAL)
    );
}

/// What:
///  The process numbers one process folder lists,
///  smallest first.
///  `Result<A, B>` is either the value or the refusal.
/// Why:
///  The smallest number of a namespace is the process that made it,
///  in the usual case,
///  and it is the one named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pids = fs.readdirSync(procRoot).filter(isNumber).sort((a, b) => a - b);
/// ```
fn the_process_numbers(proc_root: &Path) -> Result<Vec<u32>, std::io::Error> {
    let mut numbers: Vec<u32> = Vec::new();
    // What: `?` hands the listing's refusal to the caller; `flatten` skips entries that could not be read.
    // Why:  an unlisted table of processes is said as such.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of fs.readdirSync(procRoot)) if (/^\d+$/.test(entry)) numbers.push(Number(entry));
    // ```
    for entry in std::fs::read_dir(proc_root)?.flatten() {
        if let Ok(number) = entry.file_name().to_string_lossy().parse::<u32>() {
            numbers.push(number);
        }
    }
    numbers.sort();
    return Ok(numbers);
}

/// What:
///  Search every process for one that keeps the refused dataset busy.
/// Why:
///  The pool says only that it is busy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whoKeepsItBusy(search: Search): Found
/// ```
pub(super) fn who_keeps_it_busy(search: &TheRefusedDestroySearch<'_>) -> WhoKeepsItBusy {
    let started: Instant = Instant::now();
    // What: `default()` is the value with every count zero and every list empty.
    // Why:  the search adds to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = emptyFound();
    // ```
    let mut found: WhoKeepsItBusy = WhoKeepsItBusy::default();
    let numbers: Vec<u32> = match the_process_numbers(search.proc_root) {
        Ok(numbers) => numbers,
        Err(refusal) => {
            found.listing_refused = Some(refusal.to_string());
            return found;
        }
    };
    let own: PathBuf = search.proc_root.join("self");
    let own_mounts: Option<String> = the_namespace_of(own.as_path(), "mnt");
    let own_users: Option<String> = the_namespace_of(own.as_path(), "user");
    // Namespaces whose table was read, namespaces no process gave a table of yet, and tables of processes whose
    // namespace could not be named.
    let mut read: HashMap<String, usize> = HashMap::new();
    let mut unread: HashSet<String> = HashSet::new();
    let mut unnamed_tables: HashSet<Vec<u8>> = HashSet::new();
    // What: `enumerate` gives each number with its place in the list.
    // Why:  the place says how many were not reached.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [at, pid] of numbers.entries()) { ... }
    // ```
    for (at, pid) in numbers.iter().enumerate() {
        if started.elapsed() >= search.bound {
            found.bound_ended = Some(search.bound);
            found.not_looked_at = numbers.len() - at;
            break;
        }
        if found.keepers.len() >= MAXIMUM_DETAIL_LINES {
            found.not_looked_at = numbers.len() - at;
            break;
        }
        let process: PathBuf = search.proc_root.join(pid.to_string());
        let mut ways: Vec<AWayOfKeeping> = Vec::new();
        // What: `&[]` hands over an empty list of sockets.
        // Why:  a socket bound in the worktree does not keep its dataset once the folder is unmounted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const shows = whatOneTaskShows(process, places, []);
        // ```
        match what_one_task_shows(process.as_path(), search.places, &[]) {
            WhatOneTaskShows::Holds {
                how,
                ..
            } => ways.push(AWayOfKeeping::Itself(how)),
            WhatOneTaskShows::HoldsNothing {
                blind,
            } => {
                if !blind.is_empty() {
                    found.unread_processes += 1;
                }
            }
            WhatOneTaskShows::Gone => continue,
        }
        let namespace: Option<String> = the_namespace_of(process.as_path(), "mnt");
        let table_is_read: bool = match &namespace {
            Some(name) => read.contains_key(name),
            None => false,
        };
        if table_is_read {
            if let Some(name) = &namespace {
                *read.entry(name.clone()).or_insert(0) += 1;
            }
        } else {
            match read_plain_file(process.join("mountinfo").as_path(), MOUNT_TABLE_LIMIT) {
                Ok(table) => {
                    let is_new: bool = match &namespace {
                        Some(name) => {
                            unread.remove(name);
                            read.insert(name.clone(), 1);
                            true
                        }
                        None => unnamed_tables.insert(table.clone()),
                    };
                    if is_new {
                        let (mut of_the_table, cut_rows) =
                            the_ways_of_a_table(table.as_slice(), search);
                        ways.append(&mut of_the_table);
                        found.cut_rows += cut_rows;
                    }
                }
                Err(refusal) if it_ended(&refusal) => {}
                Err(_refused) => match &namespace {
                    Some(name) => {
                        unread.insert(name.clone());
                    }
                    None => found.unread_tables += 1,
                },
            }
        }
        if ways.is_empty() {
            continue;
        }
        let users: Option<String> = the_namespace_of(process.as_path(), "user");
        found.keepers.push(AKeeper {
            pid: *pid,
            words: the_process_words_for_a_process_number(*pid, search.proc_root),
            ways,
            in_our_mount_namespace: namespace.is_some() && namespace == own_mounts,
            in_another_user_namespace: users.is_some() && users != own_users,
            namespace,
            others_in_the_namespace: 0,
        });
    }
    found.unread_tables += unread.len();
    for keeper in &mut found.keepers {
        if let Some(name) = &keeper.namespace {
            // What: `unwrap_or(1)` takes the count or, where none was kept, the process itself.
            // Why:  a namespace with no entry has only this process read.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // keeper.others = (read.get(name) ?? 1) - 1;
            // ```
            keeper.others_in_the_namespace = read.get(name).copied().unwrap_or(1).saturating_sub(1);
        }
    }
    return found;
}

/// What:
///  The holders a held worktree's record keeps for what was found.
/// Why:
///  A removal the commit service carries out then leaves the worktree while they last,
///  and says so once,
///  instead of trying on every command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holders = found.keepers.flatMap(keeper => keeper.ways.map(way => record(keeper, way)));
/// ```
pub(super) fn the_holders_to_record(
    found: &WhoKeepsItBusy,
    places: &[PathBuf],
) -> Vec<AHolderOfAHeldWorktree> {
    let mut holders: Vec<AHolderOfAHeldWorktree> = Vec::new();
    for keeper in &found.keepers {
        for way in &keeper.ways {
            let mut namespace: String = keeper.namespace.clone().unwrap_or_default();
            // What: `match` picks the mount point each way is recorded at; a process itself is recorded at the place.
            // Why:  an overlay is marked, so the record ends when the overlay goes and not only when its process ends.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const at = way.kind === 'process' ? places[0] : way.at;
            // ```
            let at: PathBuf = match way {
                AWayOfKeeping::Itself(_how) => places.first().cloned().unwrap_or_default(),
                AWayOfKeeping::AMount {
                    at,
                } => at.clone(),
                AWayOfKeeping::ALayer {
                    at,
                    ..
                } => {
                    namespace = format!("{LAYER_HOLDER_MARK}{namespace}");
                    at.clone()
                }
            };
            holders.push(AHolderOfAHeldWorktree {
                pid: keeper.pid,
                namespace,
                mount_point: at.display().to_string(),
                process_words: keeper.words.clone(),
            });
        }
    }
    return holders;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "who_keeps_a_refused_destroy_busy_tests.rs"]
mod tests;

/// The arm a guest with a real pool runs.
#[cfg(test)]
#[path = "who_keeps_a_refused_destroy_busy_guest_arm_tests.rs"]
mod guest_arm_tests;
