//! What:
//! Answers a `du` that asks for the total of a folder that is the root of its own file system,
//! or that holds such a root below it,
//! from the file system's own used-byte count instead of walking every file.
//! The normal `du` line goes to standard output,
//! and one sentence on standard error names each file system and its size and says it came from the file system
//! (statvfs) and not from a walk.
//! Every other `du` command answers nothing here and runs as the real tool does.
//! Why:
//! Twice in three days an agent asked for the size of the shared build folder and stood still:
//! one summarized `du` of the build folder ran for twenty minutes on 2026-12-16 until it was ended,
//! and one over a folder holding it took twenty-four minutes,
//! because that folder holds hundreds of thousands of small files and every agent builds there.
//! The folder is a file system of its own,
//! so the system already knows its size and answers in milliseconds.
//! The project prefers letting an unfamiliar command walk to refusing it,
//! so any option or operand this module cannot reproduce returns `None` and leaves the real tool untouched.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // du-total.ts
//! export function answerDuTotal(name: string, args: Buffer[]): number | undefined { ... }
//! ```

/// Imports the process-environment module,
/// read for the one variable that changes `du`'s default block size (`POSIXLY_CORRECT`).
use std::env;

/// Imports the owned operating-system text type,
/// because `du` operands keep the bytes the shell passed.
use std::ffi::OsString;

/// Imports the owned set type to refuse a command that names the same folder twice.
use std::collections::HashSet;

/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the writer of the standard output lines and the standard error sentence.
mod answer_output;

/// Imports the byte-size expression reader used after `-B` and `--block-size`.
mod block_size;

/// Imports the `du` option reader,
/// its options record and its parser.
mod du_arguments;

/// Imports the file-system used-byte reader (`statvfs`).
mod filesystem_usage;

/// Imports the directory walk and the file-system answer builders.
mod filesystem_walk;

/// Imports the mount-list reader that finds nested file-system roots without a walk.
mod mount_list;

/// Imports the system questions:
/// mount points,
/// file-system roots and `statvfs` used bytes.
mod mount_points;

/// Imports the size formatter and its output mode.
mod size_text;

/// Imports the parsed option type.
use du_arguments::DuOptions;
/// Imports the `du` option parser from `du_arguments`.
use du_arguments::parse_du_arguments;

/// Imports the walk entry points and shared state.
use filesystem_walk::{
    SeenObjects,
    Total,
    answer_for_filesystem_root,
    new_seen_objects,
    walk_operand,
};

/// Imports the place resolver,
/// root test and nested-root finder.
use mount_points::{
    Place,
    countable_whole_mount_paths,
    has_uncounted_mount_below,
    is_filesystem_root,
    is_partial_mount,
    is_whole_mount_of_non_counting_type,
    nested_mount_points,
    place_of,
};

/// Imports the mount-list reader,
/// parser and the mount entry type.
use mount_list::{
    MountEntry,
    parse_mount_points,
    reads_mount_points,
};

/// Imports the answer writer and its explanatory sentence builder.
use answer_output::{
    notice_for,
    write_answers,
};

/// What:
/// `struct OperandPlan` holds one operand's resolved place and what the system said about its file systems.
/// Why:
/// The command must be declined as a whole if any operand cannot be answered or walked,
/// so every operand is inspected before any line is printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OperandPlan = { operand: Buffer; place: Place; isRoot: boolean; nested: string[] };
/// ```
struct OperandPlan {
    /// The operand spelling the answer line prints.
    operand: OsString,
    /// Where the operand really is and which device holds it.
    place: Place,
    /// Whether the operand itself is the root of a file system of its own.
    is_root: bool,
    /// The nested file-system roots below it.
    nested: Vec<PathBuf>,
}

/// What:
/// `fn shape_operand(place, mounts, one_file_system) -> io::Result<Option<(bool, Vec<PathBuf>)>>` decides whether one
/// operand may be answered from the shortcut and answers whether it is a root plus its countable nested roots.
/// Why:
/// The live command and the written-mount-list control share this one rule,
/// so a root holding an uncounted overlay below it or a non-counting mount as the operand itself is declined
/// identically in both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shapeOperand(place: Place, mounts: MountEntry[], oneFileSystem: boolean): { isRoot: boolean; nested: string[] } | undefined {
///   const isRoot = isFilesystemRoot(place, mounts) && !isPartialMount(place, mounts);
///   if (isRoot && hasUncountedMountBelow(place, mounts)) return undefined;
///   if (isWholeMountOfNonCountingType(place, mounts)) return undefined;
///   const nested = nestedMountPoints(place, mounts);
///   if (!isRoot && (oneFileSystem || nested.length === 0)) return undefined;
///   return { isRoot, nested };
/// }
/// ```
fn shape_operand(
    place: &Place,
    mounts: &[MountEntry],
    one_file_system: bool,
) -> std::io::Result<Option<(bool, Vec<PathBuf>)>> {
    let is_root: bool = is_filesystem_root(place, mounts) && !is_partial_mount(place, mounts)?;
    if is_root && has_uncounted_mount_below(place, mounts)? {
        return Ok(None);
    }
    if is_whole_mount_of_non_counting_type(place, mounts) {
        return Ok(None);
    }
    let nested: Vec<PathBuf> = nested_mount_points(place, mounts)?;
    let eligible: bool = is_root || (!one_file_system && !nested.is_empty());
    if !eligible {
        return Ok(None);
    }
    return Ok(Some((is_root, nested)));
}

/// What:
/// `pub fn shortcut_leaves_operand_to_real_du(operand, mount_list_text, one_file_system) -> bool` answers whether the
/// shortcut declines one operand under a written `/proc/self/mountinfo` text.
/// Why:
/// The built-program test shows a container's mount layout being left to the real `du` from a written list without
/// mounting anything,
/// using the same rule the live command runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function shortcutLeavesOperandToRealDu(operand: string, mountListText: string, oneFileSystem: boolean): boolean {
///   const mounts = parseMountPoints(mountListText);
///   const place = placeOf(operand);
///   return shapeOperand(place, mounts, oneFileSystem) === undefined;
/// }
/// ```
pub fn shortcut_leaves_operand_to_real_du(
    operand: &Path,
    mount_list_text: &str,
    one_file_system: bool,
) -> bool {
    let mounts: Vec<MountEntry> = parse_mount_points(mount_list_text);
    let Ok(place) = place_of(operand) else {
        return true;
    };
    let shape: Option<(bool, Vec<PathBuf>)> = match shape_operand(&place, &mounts, one_file_system)
    {
        Ok(value) => value,
        Err(_) => return true,
    };
    return shape.is_none();
}

/// What:
/// `pub fn answer_du_total(name: &str, arguments: &[OsString]) -> Option<i32>` is the one entry the shim calls
/// for a shadowed `du`.
/// It answers `Some(exit_code)` only when the whole command is a summarized total that can come from the file
/// system,
/// and `None` when the real `du` must run its own walk.
/// Why:
/// The `None` answer is how every other `du` keeps its exact old output and behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function answerDuTotal(name: string, args: Buffer[]): number | undefined { ... }
/// ```
pub fn answer_du_total(
    name: &str,
    arguments: &[OsString],
) -> Option<i32> {
    if name != "du" {
        return None;
    }
    // What:     GNU `du` defaults to 1024-byte blocks, or 512 in POSIX mode.
    // Why:      The printed total has to use the same default block size the real tool would.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const defaultBlockSize = process.env.POSIXLY_CORRECT !== undefined ? 512 : 1024;
    // ```
    let default_block_size: u64 = if env::var_os("POSIXLY_CORRECT").is_some() {
        512
    } else {
        1024
    };
    let options: DuOptions = parse_du_arguments(arguments, default_block_size)?;
    let mounts: Vec<MountEntry> = reads_mount_points().ok()?;

    let mut plans: Vec<OperandPlan> = Vec::new();
    let mut canonical_paths: HashSet<PathBuf> = HashSet::new();
    for operand in &options.operands {
        // What:     Require every operand to be an actual directory, not a file or symbolic link.
        // Why:      A file operand or a link has a different `du` answer this shortcut does not reproduce.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const metadata = fs.lstatSync(operand);
        // if (!metadata.isDirectory()) return undefined;
        // ```
        let metadata: std::fs::Metadata = match std::fs::symlink_metadata(operand) {
            Ok(value) => value,
            Err(_) => return None,
        };
        if !metadata.is_dir() {
            return None;
        }
        let place: Place = place_of(Path::new(operand.as_os_str())).ok()?;
        if !canonical_paths.insert(place.canonical.clone()) {
            return None;
        }
        let (is_root, nested): (bool, Vec<PathBuf>) =
            shape_operand(&place, &mounts, options.one_file_system).ok()??;
        plans.push(OperandPlan {
            operand: operand.clone(),
            place,
            is_root,
            nested,
        });
    }

    let whole_mounts: HashSet<PathBuf> = countable_whole_mount_paths(&mounts);
    let mut seen: SeenObjects = new_seen_objects();
    let mut answers: Vec<(OsString, Total)> = Vec::new();
    for plan in plans {
        let total: Total = if plan.is_root {
            answer_for_filesystem_root(&plan.place, &plan.nested, options.one_file_system).ok()?
        } else {
            walk_operand(
                &plan.place,
                options.one_file_system,
                &mut seen,
                &whole_mounts,
            )
            .ok()?
        };
        answers.push((plan.operand, total));
    }

    if let Err(error) = write_answers(&answers, &options.output) {
        eprintln!("search-shadow: could not write du's answer: {error}");
        return Some(1);
    }
    let notice: String = notice_for(&answers, &options.output);
    eprintln!("{notice}");
    return Some(0);
}
