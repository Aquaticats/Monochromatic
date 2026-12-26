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
    covered_mount_points,
    foreign_mount_points,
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
/// `struct OperandShape` is what the system says about one operand:
/// whether it is a countable root,
/// its countable nested roots and foreign mounts to walk,
/// whether it makes the command eligible for the shortcut,
/// and whether it forces the whole command to the real `du`.
/// Why:
/// One operand that is or holds a root is enough for the shortcut while other plain operands are walked by the shadow,
/// but a non-counting whole mount as the operand itself still hands the whole command to the real `du`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OperandShape = { isRoot: boolean; nested: string[]; foreign: string[]; eligible: boolean; declinesWholeCommand: boolean };
/// ```
struct OperandShape {
    /// Whether this operand itself is a countable whole file-system root.
    is_root: bool,
    /// Countable whole file-system roots below this operand.
    nested: Vec<PathBuf>,
    /// Top-level foreign mounts below this operand that its root answer must walk.
    foreign: Vec<PathBuf>,
    /// Whether this operand makes the shortcut answer at all.
    eligible: bool,
    /// Whether this operand itself is a non-counting whole mount and hands the whole command to the real `du`.
    declines_whole_command: bool,
}

/// What:
/// `struct OperandPlan` holds one operand's resolved place and what the system said about its file systems.
/// Why:
/// The command must be declined as a whole if any operand cannot be answered or walked,
/// so every operand is inspected before any line is printed;
/// after that a plain operand among a root operand is walked by the shadow as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OperandPlan = { operand: Buffer; place: Place; isRoot: boolean; nested: string[]; foreign: string[] };
/// ```
struct OperandPlan {
    /// The operand spelling the answer line prints.
    operand: OsString,
    /// Where the operand really is and which device holds it.
    place: Place,
    /// Whether the operand itself is the root of a countable whole file system.
    is_root: bool,
    /// The countable nested file-system roots below it.
    nested: Vec<PathBuf>,
    /// The foreign mounts below it that its root answer walks.
    foreign: Vec<PathBuf>,
    /// Btrfs subvolume mounts below it already covered by a counted top mount's used bytes.
    covered: HashSet<PathBuf>,
}

/// What:
/// `fn shape_operand(place, mounts, one_file_system) -> io::Result<OperandShape>` classifies one operand from the mount
/// list without walking anything.
/// Why:
/// The live command and the written-mount-list controls share this one rule:
/// a root with a foreign mount below it still answers (walking only that foreign mount,
/// or skipping it under `-x`),
/// a plain operand is walked by the shadow when another operand carries the shortcut,
/// and a non-counting whole mount as the operand itself declines the whole command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shapeOperand(place: Place, mounts: MountEntry[], oneFileSystem: boolean): OperandShape {
///   const isRoot = isFilesystemRoot(place, mounts) && !isPartialMount(place, mounts);
///   const decline = isWholeMountOfNonCountingType(place, mounts);
///   const nested = decline ? [] : nestedMountPoints(place, mounts);
///   const foreign = isRoot ? foreignMountPoints(place, mounts, oneFileSystem) : [];
///   const eligible = !decline && (isRoot || (!oneFileSystem && nested.length > 0));
///   return { isRoot, nested, foreign, eligible, declinesWholeCommand: decline };
/// }
/// ```
fn shape_operand(
    place: &Place,
    mounts: &[MountEntry],
    one_file_system: bool,
) -> std::io::Result<OperandShape> {
    let is_root: bool = is_filesystem_root(place, mounts) && !is_partial_mount(place, mounts)?;
    let declines_whole_command: bool = is_whole_mount_of_non_counting_type(place, mounts);
    if declines_whole_command {
        return Ok(OperandShape {
            is_root: false,
            nested: Vec::new(),
            foreign: Vec::new(),
            eligible: false,
            declines_whole_command: true,
        });
    }
    let nested: Vec<PathBuf> = nested_mount_points(place, mounts)?;
    let foreign: Vec<PathBuf> = if is_root {
        foreign_mount_points(place, mounts, one_file_system)?
    } else {
        Vec::new()
    };
    let eligible: bool = is_root || (!one_file_system && !nested.is_empty());
    let decline: bool = !eligible || (is_root && !foreign.is_empty());
    return Ok(OperandShape {
        is_root,
        nested,
        foreign,
        eligible,
        declines_whole_command: decline,
    });
}

/// What:
/// `pub fn shortcut_leaves_operand_to_real_du(operand, mount_list_text, one_file_system) -> bool` answers whether the
/// shortcut declines one operand under a written `/proc/self/mountinfo` text.
/// Why:
/// The built-program tests check a container's mount layout,
/// a root with a foreign mount below it and `-x` from
/// written lists without mounting anything,
/// using the same rule the live command runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function shortcutLeavesOperandToRealDu(operand: string, mountListText: string, oneFileSystem: boolean): boolean {
///   const mounts = parseMountPoints(mountListText);
///   const place = placeOf(operand);
///   const shape = shapeOperand(place, mounts, oneFileSystem);
///   return shape.declinesWholeCommand || !shape.eligible;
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
    let shape: OperandShape = match shape_operand(&place, &mounts, one_file_system) {
        Ok(value) => value,
        Err(_) => return true,
    };
    return shape.declines_whole_command || !shape.eligible;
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
    let mut any_eligible: bool = false;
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
        let shape: OperandShape = shape_operand(&place, &mounts, options.one_file_system).ok()?;
        if shape.declines_whole_command {
            return None;
        }
        if shape.eligible {
            any_eligible = true;
        }
        let covered: HashSet<PathBuf> = covered_mount_points(&place, &mounts).ok()?;
        plans.push(OperandPlan {
            operand: operand.clone(),
            place,
            is_root: shape.is_root,
            nested: shape.nested,
            foreign: shape.foreign,
            covered,
        });
    }
    if !any_eligible {
        return None;
    }

    let whole_mounts: HashSet<PathBuf> = countable_whole_mount_paths(&mounts);
    let mut seen: SeenObjects = new_seen_objects();
    let mut answers: Vec<(OsString, Total)> = Vec::new();
    for plan in plans {
        let total: Total = if plan.is_root {
            answer_for_filesystem_root(
                &plan.place,
                &plan.nested,
                &plan.foreign,
                options.one_file_system,
                &mut seen,
                &whole_mounts,
                &plan.covered,
            )
            .ok()?
        } else {
            walk_operand(
                &plan.place,
                options.one_file_system,
                &mut seen,
                &whole_mounts,
                &plan.covered,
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
