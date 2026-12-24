//! The tests of this tool's own record of the mount points a pass has seen a file system mounted at.
//! Each test builds its state as folders under this crate's scratch folder,
//! so no test mounts anything and none writes the record this account's own passes keep.

use std::collections::BTreeSet;
use std::fs;
use std::os::unix::ffi::OsStringExt;
use std::path::{
    Path,
    PathBuf,
};

use super::{
    MOUNT_RECORD_FILE_NAME,
    Record,
    mount_points_named,
    read_apart,
    remember,
};
use crate::lean_mounts::{
    Absence,
    DeclaredMounts,
    MountTable,
    WhyNotConfirmed,
};
use crate::lean_policy::DAY_SECONDS;
use crate::lean_test_support::{
    a_descriptor_limit_nothing_may_open_past,
    make_pipe,
};
use crate::test_scratch::{
    scratch,
    skip_or_fail,
};

/// What:
/// `mod the_parser_of_0_1_5_alpha_29` is the record's reader exactly as the last published release has it:
/// `mount_points_named`,
/// copied from `src/lean_mounts/remembered_mount_points.rs`,
/// at the tag `monochromatic-cargo-shadow-v0.1.5-alpha.29`,
/// where it read `fn mount_points_named(text: &str) -> BTreeSet<PathBuf>`.
/// Why:
/// A record is shared state between the copy of this tool a person installs
/// and the copy a later release installs,
/// and a line shape that parser cannot read is a line that names nothing to that release,
/// so the writer of today is held to the reader of the last release that is out.
/// The copy is frozen rather than imported,
/// because a test that read the live parser would move with the shape it is here to hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace theParserOf0_1_5Alpha29 { const MOUNT_LINE_PREFIX = 'mount '; export const mountPointsNamed = (text: string): Set<string> => new Set(text.split('\n').filter((line) => line.startsWith(MOUNT_LINE_PREFIX)).map((line) => line.slice(MOUNT_LINE_PREFIX.length)).filter((named) => named.length > 0)) }
/// ```
mod the_parser_of_0_1_5_alpha_29 {
    // What: `use std::collections::BTreeSet;` imports the sorted set the release's reader answered with.
    // Why: the frozen copy answers the same type the tag's function answered,
    // so nothing below can be read as a shape this release alone chose.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // type BTreeSet<T> = Set<T>
    // ```
    use std::collections::BTreeSet;
    // What: `use std::path::PathBuf;` imports the owned path type a line of the record names.
    // Why: the release's reader turned each line into an owned path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // type PathBuf = string
    // ```
    use std::path::PathBuf;

    /// What:
    /// `const MOUNT_LINE_PREFIX: &str = "mount ";` is the first field of a line that names a mount point,
    /// as the release has it.
    /// Why:
    /// Everything after this prefix is the whole path to that reader,
    /// which is the property this control is about.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const MOUNT_LINE_PREFIX = 'mount '
    /// ```
    const MOUNT_LINE_PREFIX: &str = "mount ";

    /// What:
    /// `pub(super) fn mount_points_named(text: &str) -> BTreeSet<PathBuf>` is every mount point the
    /// release reads out of a record's text.
    /// Why:
    /// The control asks this reader about the text this crate's writer wrote,
    /// and the answer has to be every folder the writer meant.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const mountPointsNamed = (text: string): Set<string> => new Set(text.split('\n').filter((line) => line.startsWith(MOUNT_LINE_PREFIX)).map((line) => line.slice(MOUNT_LINE_PREFIX.length)).filter((named) => named.length > 0));
    /// ```
    pub(super) fn mount_points_named(text: &str) -> BTreeSet<PathBuf> {
        // What: `points` is one entry for each line that names a folder.
        // Why: the answer is what the release knows about the mount points of a pass.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const points = new Set<string>()
        // ```
        let mut points: BTreeSet<PathBuf> = BTreeSet::new();
        for line in text.lines() {
            // What: `named` is the rest of a line that opens with the prefix, and nothing for any other line.
            // Why: the release's reader took everything after the prefix as the path, with no field after it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const named = line.startsWith(MOUNT_LINE_PREFIX) ? line.slice(MOUNT_LINE_PREFIX.length) : undefined
            // ```
            let Some(named) = line.strip_prefix(MOUNT_LINE_PREFIX) else {
                continue;
            };
            if named.is_empty() {
                continue;
            }
            points.insert(PathBuf::from(named));
        }
        // What: `points` is the tail expression, so it is the answer.
        // Why: the control compares this set with the folders the writer was given.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return points
        // ```
        return points;
    }
}

/// What:
/// `fn the_record(root: &Path) -> PathBuf` is where a pass of one fixture keeps its record.
/// Why:
/// Every test here hands in its own state directory,
/// so the record a test writes is never the one this tool keeps for the account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theRecord = (root: string): string => join(root, MOUNT_RECORD_FILE_NAME);
/// ```
fn the_record(root: &Path) -> PathBuf {
    return root.join(MOUNT_RECORD_FILE_NAME);
}

/// What:
/// `fn the_header() -> &'static str` is the first line a pass writes into the record,
/// copied from `src/lean_mounts/remembered_mount_points.rs`,
/// at the tag `monochromatic-cargo-shadow-v0.1.5-alpha.29`,
/// where it said one to a line and nothing about a second.
/// Why:
/// A control that reads the file's shape has to know which line says what the file is,
/// and a copy taken from the release rather than from today's writer is what holds the writer to the
/// sentence a person's installed copy of the tool wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theHeader = (): string => '# the mount points a pass of cargo-shadow has seen a file system mounted at, one to a line'
/// ```
fn the_header() -> &'static str {
    return "# the mount points a pass of cargo-shadow has seen a file system mounted at, one to a line";
}

/// What:
/// `fn the_mark() -> &'static str` is the last line a pass of this version writes into the record,
/// copied from `src/lean_mounts/remembered_mount_points.rs`.
/// Why:
/// A record a pass of this version wrote ends with it and a record an older release wrote does not,
/// so a fixture that means a whole record has to write it,
/// and a fixture that means a text a write stopped in has to leave it out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theMark = (): string => '# end of the record: every line above it was written by one pass'
/// ```
fn the_mark() -> &'static str {
    return "# end of the record: every line above it was written by one pass";
}

/// What:
/// `fn the_second_a_pass_is_at() -> i64` is a fixed second a control writes into a line of the withdrawn shape.
/// Why:
/// That shape carried the second a pass last saw a file system mounted there,
/// and a control that took this machine's clock would state a pass at a time no other assertion names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theSecondAPassIsAt = (): number => 1_800_000_000;
/// ```
fn the_second_a_pass_is_at() -> i64 {
    return 1_800_000_000;
}

#[test]
fn a_line_of_the_record_names_the_folder_it_was_written_for() {
    // What: the prefix, a comment, a blank line and a line of another shape name nothing, the path after the prefix
    // is taken as written, spaces and all, and a line written by a build that bounded the record names the folder
    // after its second.
    // Why: a folder whose name holds a space is a folder, and a record a newer build wrote has to name the folder its
    // writer meant rather than the second in front of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = '# the record\n\nmount /a/folder\nmount /a folder with spaces\nmount /trailing \nmount 1800000000 /a/stamped/folder\nmount\nnot a mount line\n'; const [named, stamped] = mountPointsNamed(text); assert(stamped); assert([...named] === ['/a/folder', '/a folder with spaces', '/a/stamped/folder', '/trailing ']);
    // ```
    let (named, stamped): (BTreeSet<PathBuf>, bool) = mount_points_named(&format!(
        "{}\n\nmount /a/folder\nmount /a folder with spaces\nmount /trailing \nmount 1800000000 /a/stamped/folder\nmount\nnot a mount line\n",
        the_header()
    ));
    assert!(
        stamped,
        "one line carries a second in front of its folder, so the record is written again in the plain shape"
    );
    let mut found: Vec<String> = named
        .iter()
        .map(|point| {
            return point.display().to_string();
        })
        .collect();
    found.sort();
    let mut wanted: Vec<String> = vec![
        String::from("/a folder with spaces"),
        String::from("/a/folder"),
        String::from("/a/stamped/folder"),
        String::from("/trailing "),
    ];
    wanted.sort();
    assert_eq!(
        found, wanted,
        "four lines name a folder, each is the folder it was written for, and a second in front of a folder is no part of it"
    );
}

#[test]
fn a_pass_keeps_the_mount_points_it_saw_and_the_line_a_person_wrote_before_it() {
    // What: the record holds one line a person wrote and one mount point the pass saw, and the pass adds the folders
    // that are directories now.
    // Why: a record that dropped what an earlier pass wrote would lose exactly the evidence the next pass needs, and
    // one that added a name that is no directory would name a folder nothing can be mounted at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(theRecord(root), `mount ${anOlderFolder}\n`); remember(root, [aFolder, aFile]); assert(readApart(root).points has both folders and not the file);
    // ```
    let root = scratch();
    let older: PathBuf = root.path().join("an-older-mount-point");
    let folder: PathBuf = root.path().join("mounted-now");
    let file: PathBuf = root.path().join("a-file-is-no-mount-point");
    for directory in [older.clone(), folder.clone()] {
        fs::create_dir_all(directory).expect("a folder");
    }
    fs::write(&file, "").expect("a file");
    fs::write(
        the_record(root.path()),
        format!(
            "{}\nmount {}\n{}\n",
            the_header(),
            older.display(),
            the_mark()
        ),
    )
    .expect("what an earlier pass wrote");
    let notes: Vec<String> = remember(Some(root.path()), &[folder.clone(), file.clone()]);
    assert_eq!(notes, Vec::<String>::new(), "the record was kept");
    let record: Record = read_apart(Some(root.path()));
    let points: BTreeSet<PathBuf> = record.points;
    assert_eq!(record.unread, None);
    assert!(
        points.contains(&older) && points.contains(&folder),
        "both the folder a person wrote and the folder this pass saw are kept: {points:?}"
    );
    assert!(
        !points.contains(&file),
        "a path that is not a directory is no mount point: {points:?}"
    );
    let text: String = fs::read_to_string(the_record(root.path())).expect("the record");
    assert_eq!(
        text,
        format!(
            "{}\nmount {}\nmount {}\n{}\n",
            the_header(),
            older.display(),
            folder.display(),
            the_mark()
        ),
        "the file is the header and one line a folder with the mark of a whole record after them, and a line is the prefix and the folder with nothing in front of it"
    );
}

#[test]
fn a_pass_that_saw_nothing_new_leaves_the_record_as_it_was() {
    // What: a second pass over the same mount points writes nothing.
    // Why: a pass that rewrites its records on every run is a pass a person cannot tell a change of state from, and
    // the record is read on every pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // remember(root, [aFolder]); const before = statSync(theRecord(root)).mtimeMs; remember(root, [aFolder]); assert(statSync(theRecord(root)).mtimeMs === before);
    // ```
    let root = scratch();
    let folder: PathBuf = root.path().join("mounted-now");
    fs::create_dir_all(&folder).expect("a folder");
    assert_eq!(
        remember(Some(root.path()), std::slice::from_ref(&folder)),
        Vec::<String>::new()
    );
    let written: fs::Metadata = fs::metadata(the_record(root.path())).expect("the record");
    let mtime: std::time::SystemTime = written.modified().expect("its time");
    assert_eq!(remember(Some(root.path()), &[folder]), Vec::<String>::new());
    let again: fs::Metadata = fs::metadata(the_record(root.path())).expect("the record");
    assert_eq!(
        again.modified().expect("its time"),
        mtime,
        "a pass that saw nothing new wrote nothing"
    );
}

#[test]
fn a_record_that_cannot_be_read_is_reported_and_never_overwritten() {
    // What: a folder where the record's name should be cannot be read as the record's text.
    // Why: overwriting the record would drop exactly the lines the pass could not read, and the answer that never
    // destroys is to keep what it holds and say so in one line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(theRecord(root)); const notes = remember(root, [aFolder]); assert(notes[0].includes('mount record')); assert(statSync(theRecord(root)).isDirectory());
    // ```
    let root = scratch();
    let folder: PathBuf = root.path().join("mounted-now");
    fs::create_dir_all(&folder).expect("a folder");
    fs::create_dir_all(the_record(root.path())).expect("a folder at the record's name");
    let notes: Vec<String> = remember(Some(root.path()), &[folder]);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        notes[0].contains("mount record")
            && notes[0].contains(
                "nothing is removed or retired on an absence this pass could not qualify"
            ),
        "the line names the record and what the pass does without it: {notes:?}"
    );
    assert!(
        the_record(root.path()).is_dir(),
        "what was there before the pass is still there"
    );
}

#[test]
fn a_state_directory_that_is_not_named_keeps_no_record_and_says_what_that_costs() {
    // What: a pass with no state directory cannot keep a record, and says in one line that the mount rule has nowhere
    // to remember a mount point.
    // Why: the line about the progress record names a starting position and says nothing about a file system that is
    // not mounted, so a person reading a pass with no state directory could not tell that an absence under a mount
    // point no register names reads as gone (Low 1 of the second-pass read of `0.1.5-alpha.27`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const notes = remember(undefined, [aFolder]); assert(notes.length === 1 && notes[0].includes('a folder this tool will not know')); assert(readApart(undefined).points.size === 0);
    // ```
    let root = scratch();
    let folder: PathBuf = root.path().join("mounted-now");
    fs::create_dir_all(&folder).expect("a folder");
    let notes: Vec<String> = remember(None, &[folder]);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        notes[0].contains("mount record")
            && notes[0].contains("the mount points this pass saw are not kept")
            && notes[0].contains("a folder this tool will not know"),
        "the line says the record cannot exist and what that costs: {notes:?}"
    );
    assert!(
        read_apart(None).points.is_empty(),
        "a pass with no state directory has no record to read"
    );
}

#[test]
fn a_line_whose_folder_went_with_its_dataset_is_kept_however_long_its_file_system_is_away() {
    // What: a line whose own mount point folder is not there at all any more.
    // Why: the folder often goes with the dataset it was mounted from, and the line is the one fact that keeps what a
    // ledger names below it from reading as a folder a workspace was deleted from.
    // A pass that removed lines would remove this one, and the tree below it would go at the seven-day bar while
    // `0.1.5-alpha.29` kept every tree below a line of its record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gone = join(root, 'a-dataset-that-went', 'build'); writeFileSync(theRecord(root), `mount ${gone}\n`); assert(remember(root, []).length === 0); assert(readApart(root).points.has(gone));
    // ```
    let root = scratch();
    let gone: PathBuf = root.path().join("a-dataset-that-went").join("build");
    fs::write(
        the_record(root.path()),
        format!(
            "{}\nmount {}\n{}\n",
            the_header(),
            gone.display(),
            the_mark()
        ),
    )
    .expect("a record an earlier pass wrote");
    let notes: Vec<String> = remember(Some(root.path()), &[]);
    assert_eq!(
        notes,
        Vec::<String>::new(),
        "a pass that read a line of this shape and saw no new mount point writes nothing and says nothing"
    );
    let points: BTreeSet<PathBuf> = read_apart(Some(root.path())).points;
    assert!(
        points.contains(&gone),
        "a line whose folder went with its dataset is kept, however long its file system is away: {points:?}"
    );
}

#[test]
fn a_line_a_build_of_the_withdrawn_shape_wrote_names_its_folder_and_is_written_back_in_the_plain_shape()
 {
    // What: a record a build that bounded the record wrote: one line a folder with the second a pass last saw a file
    // system mounted there in front of it, over a folder that is there and one that went with its dataset, and the
    // same folder named twice.
    // Why: a release that bounded the record was built and withdrawn before it was published, and a pass of it may
    // have written this file on this account or another. The reader has to name the folders its writer meant, which
    // is what keeps the absence below them open, and the file a person opens has to be one shape again, because this
    // release writes no second and a later one that does would read its own lines only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = `${headerWithASecond}\nmount ${now} ${gone}\nmount ${now} ${folder}\nmount ${folder}\n`; writeFileSync(theRecord(root), text); assert(readApart(root).points === new Set([gone, folder])); remember(root, []); const after = readFileSync(theRecord(root)); assert(!/^mount \d{10} /m.test(after) && after.includes(`mount ${gone}\n`) && after.includes(`mount ${folder}\n`));
    // ```
    let root = scratch();
    let folder: PathBuf = root.path().join("mounted-now");
    let gone: PathBuf = root.path().join("a-dataset-that-went").join("build");
    fs::create_dir_all(&folder).expect("a folder");
    let now: i64 = the_second_a_pass_is_at();
    fs::write(
        the_record(root.path()),
        format!(
            "# the mount points a pass of cargo-shadow has seen a file system mounted at, and the second it last saw one there, one to a line\nmount {now} {}\nmount {now} {}\nmount {}\n{}\n",
            gone.display(),
            folder.display(),
            folder.display(),
            the_mark()
        ),
    )
    .expect("a record the build that bounded the record wrote");
    let record: Record = read_apart(Some(root.path()));
    let wanted: BTreeSet<PathBuf> = [gone.clone(), folder.clone()].into_iter().collect();
    assert_eq!(
        record.points, wanted,
        "the second in front of a folder is no part of it, and a folder named twice is one line"
    );
    assert!(
        record.stamped,
        "the record held a line of the withdrawn shape, so this pass writes it again"
    );
    assert_eq!(
        remember(Some(root.path()), &[]),
        Vec::<String>::new(),
        "writing the record back in this shape is no change a person needs a line about"
    );
    let after: String = fs::read_to_string(the_record(root.path())).expect("the record");
    // What: `stamped_lines` is every line whose folder is preceded by a byte that could open a second.
    // Why: a folder of this record is an absolute path, so a digit after the prefix is the second of the withdrawn
    // shape and nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stamped = after.split('\n').filter((line) => line.startsWith('mount ') && /^[0-9]$/.test(line[6] ?? ''))
    // ```
    let stamped_lines: Vec<&str> = after
        .lines()
        .filter(|line| {
            let after_prefix: Option<&u8> = line.as_bytes().get("mount ".len());
            return line.starts_with("mount ")
                && after_prefix.is_some_and(|byte| {
                    return byte.is_ascii_digit();
                });
        })
        .collect();
    assert!(
        stamped_lines.is_empty(),
        "no line carries a second any more: {stamped_lines:?} of {after}"
    );
    assert_eq!(
        after,
        format!(
            "{}\nmount {}\nmount {}\n{}\n",
            the_header(),
            gone.display(),
            folder.display(),
            the_mark()
        ),
        "the file is the header, one line a folder, sorted, and the mark of a whole record, in the shape 0.1.5-alpha.29 reads"
    );
}

#[test]
fn a_line_over_a_gone_folder_and_older_than_the_bar_keeps_a_ledger_path_below_it_reading_as_a_mount_a_pass_saw()
 {
    // What: a record line written long before the bar the withdrawn bound weighed a line against, whose own mount
    // point folder went with its dataset, and a ledger's path below it in a pass that reads the record after that.
    // Why: the line is the one fact that tells a path below an unmounted dataset from a path a workspace was deleted
    // from, so a pass that forgets the line reads the ledger's workspace as gone and its tree goes at the seven-day
    // bar. A pass that dropped a line still held it in its own table, because the table reads the record before
    // `remember` wrote it, so the question is asked on the pass after it: `remember` first, then a table built from
    // the record as it now stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gone = join(root, 'a-dataset-that-went'); const ledger = join(gone, 'ws', 'package', 'crate'); writeFileSync(theRecord(root), `mount ${now - 300 * DAY} ${gone}\n`); remember(root, []); const points = readApart(root).points; assert(points.has(gone)); const table = MountTable.fromParts(names([]), names([]), names([...points])); assert(absenceOf(table, ledger) === MaybeNotMounted(gone, APassSawItMounted));
    // ```
    let root = scratch();
    let gone: PathBuf = root.path().join("a-dataset-that-went");
    let ledger: PathBuf = gone.join("ws").join("package").join("crate");
    // What: the line is three hundred days old, which is far past the bar the withdrawn bound weighed a line against.
    // Why: the state is the one a dataset unmounted for a season leaves, and no fixture waits a season for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const written = theSecondAPassIsAt() - 300 * DAY_SECONDS
    // ```
    let written: i64 = the_second_a_pass_is_at() - 300 * DAY_SECONDS;
    fs::write(
        the_record(root.path()),
        format!(
            "{}\nmount {written} {}\n{}\n",
            the_header(),
            gone.display(),
            the_mark()
        ),
    )
    .expect("a record the build that bounded the record wrote");
    // What: `remember` is one pass that mounts nothing new.
    // Why: the fixture is about what a pass leaves in the record, and a pass that saw a file system mounted at
    // nothing new gives the rule no other fact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // remember(root, [])
    // ```
    remember(Some(root.path()), &[]);
    // What: `points` is the record as the next pass reads it.
    // Why: the table a pass builds is built from the record, so a reading taken from the file is the same fact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const points = readApart(root).points
    // ```
    let points: BTreeSet<PathBuf> = read_apart(Some(root.path())).points;
    assert!(
        points.contains(&gone),
        "the line is still in the record after the pass that read it: {points:?}"
    );
    // What: `remembered` is that record prepared as the table's own reading.
    // Why: the question a pass asks is asked of a table, and the table's reading of the record is what a pass holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const remembered = { kind: 'names', names: [...points] }
    // ```
    let remembered: DeclaredMounts = DeclaredMounts::Names(points.into_iter().collect());
    // What: `table` is a mount table that names no file system mounted and no register row, and holds the record's lines.
    // Why: the two other readings name nothing so that the only fact the answer can rest on is the record's line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = MountTable.fromParts({ kind: 'names', names: [] }, { kind: 'names', names: [] }, remembered)
    // ```
    let table: MountTable = MountTable::from_parts(
        DeclaredMounts::Names(Vec::new()),
        DeclaredMounts::Names(Vec::new()),
        remembered,
    );
    match table.absence_of(&ledger) {
        Absence::MaybeNotMounted {
            folder,
            why,
        } => {
            assert_eq!(
                why,
                WhyNotConfirmed::APassSawItMounted,
                "the line still says a pass saw a file system mounted at {}, and the ledger's path below it reads as that: {folder:?}",
                gone.display()
            );
            assert_eq!(
                folder, gone,
                "the fact the line names is the mount point itself"
            );
        }
        other => {
            panic!(
                "a line older than the bar over a folder that went with its dataset is still a line, and the path a ledger names below it still reads as a mount a pass saw: {other:?}"
            );
        }
    }
}

#[test]
fn the_parser_of_the_last_published_alpha_reads_every_folder_this_writer_wrote() {
    // What: the record this crate's writer writes, read by the reader the last published release has.
    // Why: one state directory is shared by the copy a person has installed and the copy a later release
    // installs, and a line that reader cannot read names no folder to it, so the record a newer copy writes
    // protects nothing to the older copy. The folders below include one whose name holds a space, because the
    // prefix and the path are all a line holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = scratch(); const folders = [join(root, 'mounted-now'), join(root, 'a folder with a space')]; for (const f of folders) mkdirSync(f); remember(root, folders); const text = readFileSync(theRecord(root)); assert(theParserOf0_1_5Alpha29.mountPointsNamed(text) === new Set(folders));
    // ```
    let root = scratch();
    let folder: PathBuf = root.path().join("mounted-now");
    let spaced: PathBuf = root.path().join("a folder with a space");
    for directory in [&folder, &spaced] {
        fs::create_dir_all(directory).expect("a folder");
    }
    assert_eq!(
        remember(Some(root.path()), &[folder.clone(), spaced.clone(),]),
        Vec::<String>::new(),
        "the record was kept"
    );
    let text: String =
        fs::read_to_string(the_record(root.path())).expect("the record a pass wrote");
    // What: `wanted` is the folders the writer was told about, which is what the record has to name.
    // Why: the comparison is between the writer's own input and the older reader's answer, so neither a line
    // shape nor a spelling can hide inside the assertion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wanted = new Set([folder, spaced])
    // ```
    let wanted: BTreeSet<PathBuf> = [folder.clone(), spaced.clone()].into_iter().collect();
    // What: `read` is what the release's own reader makes of that text.
    // Why: this is the answer a person's installed copy would give about the record this build wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = theParserOf0_1_5Alpha29.mountPointsNamed(text)
    // ```
    let read: BTreeSet<PathBuf> = the_parser_of_0_1_5_alpha_29::mount_points_named(&text);
    assert_eq!(
        read, wanted,
        "the reader of 0.1.5-alpha.29 names every folder this writer wrote, from this text: {text}"
    );
}

#[test]
fn a_record_cut_short_inside_its_last_line_is_not_read_as_a_whole_record() {
    // What: a record whose last line stops partway through the folder it names,
    // which is what a write that a power loss stopped leaves.
    // Why: the folder that line names is the characters it holds,
    // so a reader that took the lines it found would read a folder no pass ever saw a file system mounted at,
    // and the absence of the folder the writer did name would be read as one no pass has a word about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(theRecord(root), `${header}\nmount /data/w\nmount /srv/long-na`); const record = readApart(root); assert(record.points.size === 0); assert(record.unread !== undefined);
    // ```
    let root = scratch();
    let cut: String = format!("{}\nmount /data/w\nmount /srv/long-na", the_header());
    fs::write(the_record(root.path()), &cut).expect("a record a stopped write left");
    let record: Record = read_apart(Some(root.path()));
    assert!(
        record.points.is_empty(),
        "no line of a record cut short is read as a folder a pass saw a file system mounted at: {:?}",
        record.points
    );
    assert!(
        record.unread.is_some(),
        "the answer says the record is not one this tool reads as whole, so the rule rests on nothing it holds"
    );
    // What: `notes` is what a pass that saw no file system mounted says about the record it could not read.
    // Why: a record read as nothing is a silence, and a silence reads as though the pass had looked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const notes = remember(root, []); assert(notes.length === 1 && notes[0].includes('mount record'));
    // ```
    let notes: Vec<String> = remember(Some(root.path()), &[]);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        notes[0].contains("mount record")
            && notes[0].contains(
                "nothing is removed or retired on an absence this pass could not qualify"
            ),
        "the line names the record and what the pass does without it: {notes:?}"
    );
    assert_eq!(
        fs::read_to_string(the_record(root.path())).expect("the record"),
        cut,
        "a record the pass could not read is left exactly as it was, because it is the only witness of where a file system was mounted"
    );
}

#[test]
fn a_record_cut_between_its_lines_is_read_once_and_the_pass_writes_the_mark_into_it() {
    // What: a record whose write stopped exactly where a line ended,
    // so it ends with a line feed and names one folder fewer than the pass that wrote it saw.
    // Why: this file is the shape a record an older release wrote has, and no reading of its lines can tell the two
    // apart. The answer this version takes reads the lines and writes the file again with the mark of a whole record,
    // so the file this pass leaves says it is whole, and a write that stops in it after this pass ends without the mark
    // rather than at a boundary. What stays open is the line the earlier write lost, which no pass can see.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(theRecord(root), `${header}\nmount ${folder}\n`); const record = readApart(root); assert(record.points === new Set([folder])); assert(record.unmarked); assert(remember(root, []) === []); const after = readFileSync(theRecord(root)); assert(after === `${header}\nmount ${folder}\n${theMark()}\n`);
    // ```
    let root = scratch();
    let folder: PathBuf = root.path().join("data").join("w");
    let stopped: String = format!("{}\nmount {}\n", the_header(), folder.display());
    fs::write(the_record(root.path()), &stopped)
        .expect("a record a write stopped between two lines of");
    let record: Record = read_apart(Some(root.path()));
    let wanted: BTreeSet<PathBuf> = [folder.clone()].into_iter().collect();
    assert_eq!(
        record.points, wanted,
        "the line a whole record would hold is read, because the answer this version takes reads a file with no mark"
    );
    assert!(
        record.unmarked,
        "the answer says the file carries no mark, which is what makes this pass write one into it"
    );
    assert_eq!(record.unread, None, "a file this pass read is no silence");
    assert_eq!(
        remember(Some(root.path()), &[]),
        Vec::<String>::new(),
        "writing the mark into a record this read is no change a person needs a line about"
    );
    assert_eq!(
        fs::read_to_string(the_record(root.path())).expect("the record"),
        format!(
            "{}\nmount {}\n{}\n",
            the_header(),
            folder.display(),
            the_mark()
        ),
        "the pass left the line it read and the mark after it, so the next write that stops at a boundary leaves a text without the mark"
    );
    let second: Record = read_apart(Some(root.path()));
    assert!(
        !second.unmarked && second.unread.is_none(),
        "the file the pass wrote is a whole record, so the pass after it has nothing to repair"
    );
    assert_eq!(
        remember(Some(root.path()), &[]),
        Vec::<String>::new(),
        "and it writes nothing over a file it can call whole"
    );
}

/// What:
/// `mod the_parser_of_0_1_5_alpha_30` is the record's reader exactly as `0.1.5-alpha.30` has it:
/// `mount_points_named` and the one function it calls,
/// copied from `src/lean_mounts/remembered_mount_points.rs`,
/// at the tag `monochromatic-cargo-shadow-v0.1.5-alpha.30`,
/// where it read `fn mount_points_named(text: &str) -> (BTreeSet<PathBuf>, bool)`.
/// Why:
/// It is the reader of the release a person has installed beside the one this branch builds,
/// and it reads a record line differently from the release before it:
/// this is the copy that knows the withdrawn shape's second in front of a folder.
/// The copy is frozen rather than imported,
/// because a test that read the live parser would move with the shape it is here to hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace theParserOf0_1_5Alpha30 { export const mountPointsNamed = (text: string): [Set<string>, boolean] => { ... } }
/// ```
mod the_parser_of_0_1_5_alpha_30 {
    // What: `use std::collections::BTreeSet;` and `use std::path::PathBuf;` import the two types the release's
    // reader answered with.
    // Why: the frozen copy has to answer what the tag's function answered, or nothing below could be read as the
    // release's own reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // type BTreeSet<T> = Set<T>; type PathBuf = string
    // ```
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    /// What:
    /// `const MOUNT_LINE_PREFIX: &str = "mount ";` is the first field of a line that names a mount point,
    /// as the release has it.
    /// Why:
    /// Everything after this prefix is the rest of the line,
    /// which is a second and a folder or just a folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const MOUNT_LINE_PREFIX = 'mount '
    /// ```
    const MOUNT_LINE_PREFIX: &str = "mount ";

    /// What:
    /// `const STAMP_DIGITS: usize = 10;` is the number of digits a second has in front of a folder.
    /// Why:
    /// A second of the Unix epoch has ten digits from 2001 to 2286,
    /// and no absolute path opens with digits.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const STAMP_DIGITS = 10
    /// ```
    const STAMP_DIGITS: usize = 10;

    /// What:
    /// `fn folder_after_a_second(rest: &str) -> Option<&str>` is the folder a line of the withdrawn shape names,
    /// and nothing when the line carries no second.
    /// Why:
    /// That shape wrote one line as `mount <ten digits> <path>`,
    /// and a line of the record's own shape is `mount <path>`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const folderAfterASecond = (rest: string): string | undefined => { const bytes = Buffer.from(rest); if (bytes.length <= STAMP_DIGITS || bytes[STAMP_DIGITS] !== 0x20) return undefined; if (!/^[0-9]{10}$/.test(rest.slice(0, STAMP_DIGITS))) return undefined; const folder = rest.slice(STAMP_DIGITS + 1); return folder.length === 0 ? undefined : folder; };
    /// ```
    fn folder_after_a_second(rest: &str) -> Option<&str> {
        let bytes: &[u8] = rest.as_bytes();
        if bytes.len() <= STAMP_DIGITS || bytes[STAMP_DIGITS] != b' ' {
            return None;
        }
        if !bytes[..STAMP_DIGITS].iter().all(|byte| {
            return byte.is_ascii_digit();
        }) {
            return None;
        }
        let folder: &str = &rest[STAMP_DIGITS + 1..];
        if folder.is_empty() {
            return None;
        }
        return Some(folder);
    }

    /// What:
    /// `pub(super) fn mount_points_named(text: &str) -> (BTreeSet<PathBuf>, bool)` is every mount point the release
    /// reads out of a record's text,
    /// and whether a line carried a second.
    /// Why:
    /// The control asks this reader about the text this crate's writer wrote,
    /// and the answer has to be every folder the writer meant.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const mountPointsNamed = (text: string): [Set<string>, boolean] => { const points = new Set<string>(); let stamped = false; for (const line of text.split('\n')) { if (!line.startsWith(MOUNT_LINE_PREFIX)) continue; const rest = line.slice(MOUNT_LINE_PREFIX.length); if (rest.length === 0) continue; const after = folderAfterASecond(rest); const named = after ?? rest; if (after !== undefined) stamped = true; if (named.length === 0) continue; points.add(named); } return [points, stamped]; };
    /// ```
    pub(super) fn mount_points_named(text: &str) -> (BTreeSet<PathBuf>, bool) {
        let mut points: BTreeSet<PathBuf> = BTreeSet::new();
        let mut stamped: bool = false;
        for line in text.lines() {
            let Some(rest) = line.strip_prefix(MOUNT_LINE_PREFIX) else {
                continue;
            };
            if rest.is_empty() {
                continue;
            }
            let after_a_second: Option<&str> = folder_after_a_second(rest);
            let named: &str = match after_a_second {
                Some(folder) => {
                    stamped = true;
                    folder
                }
                None => rest,
            };
            if named.is_empty() {
                continue;
            }
            points.insert(PathBuf::from(named));
        }
        return (points, stamped);
    }
}

#[test]
fn the_parser_of_0_1_5_alpha_30_reads_every_folder_this_writer_wrote_and_ignores_the_mark() {
    // What: the record this crate's writer writes, read by the reader `0.1.5-alpha.30` has.
    // Why: the line this branch added at the end of the record is a line that release never wrote,
    // and a folder it read out of the mark would be a folder no pass saw mounted:
    // what the release does with the added line is skip it, because it does not open with the prefix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = scratch(); mkdirSync(folder); remember(root, [folder]); const text = readFileSync(theRecord(root)); assert(text.endsWith(`${theMark()}\n`)); assert(theParserOf0_1_5Alpha30.mountPointsNamed(text)[0] === new Set([folder]));
    // ```
    let root = scratch();
    let folder: PathBuf = root.path().join("mounted-now");
    let spaced: PathBuf = root.path().join("a folder with a space");
    for directory in [&folder, &spaced] {
        fs::create_dir_all(directory).expect("a folder");
    }
    assert_eq!(
        remember(Some(root.path()), &[folder.clone(), spaced.clone(),]),
        Vec::<String>::new(),
        "the record was kept"
    );
    let text: String =
        fs::read_to_string(the_record(root.path())).expect("the record a pass wrote");
    assert!(
        text.ends_with(&format!("{}\n", the_mark())),
        "the writer's text ends with the mark this branch added: {text}"
    );
    let (read, stamped): (BTreeSet<PathBuf>, bool) =
        the_parser_of_0_1_5_alpha_30::mount_points_named(&text);
    let wanted: BTreeSet<PathBuf> = [folder.clone(), spaced.clone()].into_iter().collect();
    assert_eq!(
        read, wanted,
        "the reader of 0.1.5-alpha.30 names every folder this writer wrote and nothing for the mark line: {text}"
    );
    assert!(
        !stamped,
        "no line of the plain shape carries a second, so that reader writes the file again for no reason here"
    );
}

/// A link at the record's name is not the record this tool wrote.
/// The record of the progress of the long passes,
/// the record of the clock,
/// and the record of the access times are all read with the reader that refuses a link
/// (`crate::lean_text::read_unlinked_small_text`),
/// and this record is the one that was read by a plain read of the file,
/// which follows the link.
/// Two states are held here,
/// a link to a file that is there,
/// whose lines name folders no pass of this tool saw,
/// and a link to a file that is not there,
/// which a plain read answers as a name nothing is at,
/// so the pass then writes the record through the link's name and the link is gone.
#[test]
fn a_link_at_the_records_name_is_refused_and_the_record_is_not_written_over() {
    // What: `root` is one empty folder of this control's own, which stands in for the tool's state directory.
    // Why: the state directory of the account is not a control's to write.
    let root = scratch();
    // What: `elsewhere` is a file of the user's beside the state directory, holding a whole record of this version's shape.
    // Why: a link at the record's name to a file of the user's is the state in which following the link reads a record no pass wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const elsewhere = join(root, 'a-file-of-the-user')
    // ```
    let elsewhere: PathBuf = root.path().join("a-file-of-the-user");
    // What: `target` is that file's text: the header, one line naming a folder no pass saw a file system mounted at, and the mark.
    // Why: a record of this version's shape is read as this record, so a link to it is what a plain read answers with folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = `${theHeader()}\nmount /data/w\n${theMark()}\n`
    // ```
    let target: String = format!("{}\nmount /data/w\n{}\n", the_header(), the_mark());
    fs::write(&elsewhere, &target).expect("a record-shaped file of the user's");
    // What: `link` is the record's own name inside the state directory.
    // Why: the answer says which file a person has to look at, so the control holds the name the pass reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const link = theRecord(root)
    // ```
    let link: PathBuf = the_record(root.path());
    // What: `std::os::unix::fs::symlink` makes a symbolic link at the second path that names the first, and `.expect` panics with the
    // kernel's reason when it cannot.
    // Why: the link is the state under test, and there is no other way to make one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // symlinkSync(elsewhere, link)
    // ```
    std::os::unix::fs::symlink(&elsewhere, &link).expect("a link at the record's name");
    // What: `record` is what this version's reader makes of that name.
    // Why: a folder read through a link is a folder no pass of this tool saw mounted, and its absence would be weighed as one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = readApart(root)
    // ```
    let record: Record = read_apart(Some(root.path()));
    assert!(
        record.points.is_empty(),
        "a link at the record's name names no folder this tool saw a file system mounted at: {:?}",
        record.points
    );
    assert!(
        record.unread.is_some(),
        "the answer says the record could not be read, so the rule rests on nothing the file holds"
    );
    // What: `mounted` is a folder this pass is told the mount table names now.
    // Why: a pass that has a mount point to remember writes the record, which is the write that would go through the link's name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mounted = join(root, 'mounted-now'); mkdirSync(mounted)
    // ```
    let mounted: PathBuf = root.path().join("mounted-now");
    fs::create_dir(&mounted).expect("a folder the mount table would name");
    // What: `notes` is what the pass says about the record it read.
    // Why: a record that cannot be read is a silence a reader must not take for a finding, so one line has to say it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const notes = remember(root, [mounted])
    // ```
    let notes: Vec<String> = remember(Some(root.path()), &[mounted]);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        notes[0].contains("mount record"),
        "the line names the record: {notes:?}"
    );
    // What: `.file_type().is_symlink()` is the kernel's own answer about the entry at the record's name, read without following it.
    // Why: the record is published by a rename onto that name, which replaces a link, so this is the assertion that the pass wrote
    // nothing there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(lstatSync(link).isSymbolicLink())
    // ```
    assert!(
        fs::symlink_metadata(&link)
            .expect("the entry at the record's name")
            .file_type()
            .is_symlink(),
        "a pass writes nothing through a link at the record's name"
    );
    assert_eq!(
        fs::read_to_string(&elsewhere).expect("the file the link names"),
        target,
        "the file the link names is left exactly as it was"
    );
    // What: `fs::remove_file(&link)` takes the link away, leaving the state directory with the file it names and nothing else.
    // Why: the second state is a link that names nothing, and a link beside the first one would be read as that state already.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // unlinkSync(link)
    // ```
    fs::remove_file(&link).expect("the link goes");
    // What: `dangling` names a file this control does not create, so the link below names nothing.
    // Why: a dangling link is the state a plain read answers as "no record", which is the state in which the next write replaces it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dangling = join(root, 'a-file-that-is-not-there')
    // ```
    let dangling: PathBuf = root.path().join("a-file-that-is-not-there");
    // What: `symlink` makes the second link, and `.expect` panics with the kernel's reason when it cannot.
    // Why: this is the arm the finding names, where a link at the record's name reads as no record at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // symlinkSync(dangling, link)
    // ```
    std::os::unix::fs::symlink(&dangling, &link).expect("a link that names nothing");
    // What: `dangling_record` is what the reader answers for that name.
    // Why: a link that names nothing is still a name this tool never wrote, so it is not the first pass either.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const danglingRecord = readApart(root)
    // ```
    let dangling_record: Record = read_apart(Some(root.path()));
    assert!(
        dangling_record.unread.is_some(),
        "a link that names nothing is refused as a link, not read as a name nothing is at"
    );
    assert!(
        fs::symlink_metadata(&link)
            .expect("the entry at the record's name")
            .file_type()
            .is_symlink(),
        "a pass writes nothing through a link that names nothing, so the link is still there"
    );
}

/// What:
/// `fn the_line_about_a_record_that_cannot_be_read(root: &Path) -> String` is the one line a pass prints about the record
/// of the state directory it is given,
/// built the way a pass builds it.
/// Why:
/// The reader's own reason is only part of what a person reads:
/// the line joins that reason with what the pass did without the record,
/// and the issue this control serves is about the sentence of the line,
/// so a control that asserted on the reason alone would hold half of the claim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theLineAboutARecordThatCannotBeRead = (root: string): string => { const why = readApart(root).unread; assert(why !== undefined); const table = MountTable.fromParts(names([]), names([]), notRead(why)); const notes = table.readingNotes(); assert(notes.length === 1); return notes[0]; }
/// ```
fn the_line_about_a_record_that_cannot_be_read(root: &Path) -> String {
    // What: `record` is what this version's reader makes of the record's name in that state directory.
    // Why: the reason a person reads is the one this reader answered, from the entry the control made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = readApart(root)
    // ```
    let record: Record = read_apart(Some(root));
    // What: `why` is the reason the reader gave, and `.expect` fails the control when the reader read the record as a whole.
    // Why: every state below is one a pass may not read as a record, so a reason is owed in each of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const why = record.unread ?? panic('the record could not be read')
    // ```
    let why: String = record.unread.expect("the record could not be read");
    // What: `table` is a mount table whose record is that reason and whose other two readings name nothing.
    // Why: the line is built by the table from the three readings, and only the record's is under test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = MountTable.fromParts({ kind: 'names', names: [] }, { kind: 'names', names: [] }, { kind: 'not-read', why })
    // ```
    let table: MountTable = MountTable::from_parts(
        DeclaredMounts::Names(Vec::new()),
        DeclaredMounts::Names(Vec::new()),
        DeclaredMounts::NotRead(why),
    );
    // What: `notes` is every line the pass prints about a reading it could not make, and `assert_eq!` fails the control when
    // that is not the record's one line.
    // Why: a second line would mean one of the other two readings answered a state the control did not build.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const notes = table.readingNotes(); assert(notes.length === 1)
    // ```
    let notes: Vec<String> = table.reading_notes();
    assert_eq!(notes.len(), 1, "{notes:?}");
    return notes.into_iter().next().expect("the record's one line");
}

/// What:
/// `fn the_clause_this_note_no_longer_carries() -> &'static str` is the clause the note of a record that cannot be read used
/// to end with.
/// Why:
/// The clause is false of a link,
/// a folder,
/// a pipe,
/// a device,
/// a mode and a text that is not text,
/// because each of those is refused for what it is and no later pass reads it differently,
/// so every control below asserts that the line a person reads does not carry it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theClauseThisNoteNoLongerCarries = (): string => 'run the pass again where that file can be read'
/// ```
fn the_clause_this_note_no_longer_carries() -> &'static str {
    return "run the pass again where that file can be read";
}

/// A link,
/// a folder and a pipe at the record's name are refused for what they are,
/// so the note says what a person does about each of them and never sends them to read the file again.
/// Each state is made by a real system call under one scratch folder,
/// and the line each one prints is the pass's own composition of the reader's reason.
/// A device node needs privilege to make and a socket cannot be bound at a name this long here
/// (`path must be shorter than SUN_LEN`,
/// measured in this control's own scratch folder),
/// so the fourth kind the reader refuses as not a regular file is held by the sentence the pipe prints,
/// which names a pipe,
/// a device and a socket together.
#[test]
fn a_link_a_folder_and_a_pipe_each_say_what_a_person_can_do_about_it() {
    // What: `root` is one empty folder of this control's own, which stands in for the tool's state directory.
    // Why: the state directory of the account is not a control's to write.
    let root = scratch();
    // What: `elsewhere` is a file of the user's beside the record's name, which the link below leads to.
    // Why: a link is refused for being a link whatever it leads to, and a file that is there is what a person can read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const elsewhere = join(root, 'a-file-of-the-user')
    // ```
    let elsewhere: PathBuf = root.path().join("a-file-of-the-user");
    fs::write(&elsewhere, "not a record").expect("a file beside the record's name");
    // What: `record` is the name this tool's record has inside the state directory.
    // Why: every state below is one state of that one name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = theRecord(root)
    // ```
    let record: PathBuf = the_record(root.path());
    // What: `std::os::unix::fs::symlink` makes a symbolic link at the second path that names the first.
    // Why: a link at the record's name is the state the issue names, and there is no other way to make one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // symlinkSync(elsewhere, record)
    // ```
    std::os::unix::fs::symlink(&elsewhere, &record).expect("a link at the record's name");
    // What: `the_link` is the line the pass prints about that name.
    // Why: the line is what a person reads, and the sentence it says about a link is the issue's subject.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const theLink = theLineAboutARecordThatCannotBeRead(root)
    // ```
    let the_link: String = the_line_about_a_record_that_cannot_be_read(root.path());
    assert!(
        the_link.contains("is a symbolic link") && the_link.contains("never through a link"),
        "the line says what is at the name and that this tool does not read its record through it: {the_link}"
    );
    assert!(
        the_link.contains("copy its text into a file at the name and take the link away"),
        "the line says what a person does about a link: {the_link}"
    );
    assert!(
        !the_link.contains(the_clause_this_note_no_longer_carries()),
        "the line does not send a person to read a file that can be read and is refused for what it is: {the_link}"
    );
    // What: `fs::remove_file(&record)` takes the link away, so the next state can be made at the same name.
    // Why: one name is one state at a time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // unlinkSync(record)
    // ```
    fs::remove_file(&record).expect("the link goes");
    // What: `fs::create_dir(&record)` puts a folder at the record's name.
    // Why: a folder is one of the kinds the reader refuses before reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(record)
    // ```
    fs::create_dir(&record).expect("a folder at the record's name");
    // What: `the_folder` is the line the pass prints about that folder.
    // Why: a folder holds no record, and the sentence has to say so and what a person does with it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const theFolder = theLineAboutARecordThatCannotBeRead(root)
    // ```
    let the_folder: String = the_line_about_a_record_that_cannot_be_read(root.path());
    assert!(
        the_folder.contains("is a folder") && the_folder.contains("move it away or remove it"),
        "the line says what is at the name and what a person does about it: {the_folder}"
    );
    assert!(
        !the_folder.contains("symbolic link")
            && !the_folder.contains(the_clause_this_note_no_longer_carries()),
        "the line says nothing a folder makes untrue: {the_folder}"
    );
    // What: `fs::remove_dir(&record)` takes the folder away, so the next state can be made at the same name.
    // Why: the three states below share one name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rmdirSync(record)
    // ```
    fs::remove_dir(&record).expect("the folder goes");
    // What: `make_pipe(&record)` makes a named pipe at the record's name.
    // Why: a pipe is the kind a plain read would wait on, and the reader refuses it by the kind of the entry it opened.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // makePipe(record)
    // ```
    make_pipe(&record);
    // What: `the_pipe` is the line the pass prints about that pipe.
    // Why: the sentence for a pipe is the one a device and a socket print too, so it is the one line held here for three kinds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const thePipe = theLineAboutARecordThatCannotBeRead(root)
    // ```
    let the_pipe: String = the_line_about_a_record_that_cannot_be_read(root.path());
    assert!(
        the_pipe.contains("a pipe, a device or a socket")
            && the_pipe.contains("move it away or remove it"),
        "the line names the kinds that are not a regular file and what a person does about them: {the_pipe}"
    );
    assert!(
        !the_pipe.contains(the_clause_this_note_no_longer_carries()),
        "the line does not send a person to read a pipe, a device or a socket again: {the_pipe}"
    );
}

/// A mode that refuses the read,
/// a file whose bytes are not text,
/// and a read that failed for a moment are the three kinds a regular file can answer,
/// and the note sends a person to a different repair in each:
/// a mode to change,
/// a file to take away,
/// and a moment that the next pass reads again.
/// All three are real:
/// the mode is made with `chmod`,
/// the bytes are written,
/// and the moment is a process with no descriptor left to open a file with.
#[test]
fn a_mode_a_text_that_is_not_text_and_a_moment_each_say_what_a_person_can_do_about_it() {
    // What: `root` is one empty folder of this control's own.
    // Why: each of the three kinds is a state of the record's name inside a state directory of its own.
    let root = scratch();
    // What: `record` is the name this tool's record has inside that folder.
    // Why: the three states are three states of that one name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = theRecord(root)
    // ```
    let record: PathBuf = the_record(root.path());
    // What: the text is a whole record of this version's shape, which the mode below refuses to this user.
    // Why: a mode and not the text is the state under test, so the text is one a later pass would read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(record, `${theHeader()}\n${theMark()}\n`)
    // ```
    fs::write(&record, format!("{}\n{}\n", the_header(), the_mark())).expect("a whole record");
    // What: `permissions` is that file's mode, taken to `0o000` for this user and put back with `set_permissions`.
    // Why: a mode is the one kind of a regular file a person changes in place, and the line has to say so.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(record, 0o000)
    // ```
    let mut permissions: fs::Permissions = fs::metadata(&record).expect("the record").permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut permissions, 0o000);
    fs::set_permissions(&record, permissions).expect("a mode that refuses the read");
    // What: whether this account reads the mode-000 record anyway occupies this control.
    // Why: a run as root does, and the line about the mode is then built from a file it could read (issue 7132).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (readFileSync(record)) skipOrFail('this account may read a file of mode 0o000...')
    // ```
    if fs::read(&record).is_ok() {
        let mut readable: fs::Permissions =
            fs::metadata(&record).expect("the record").permissions();
        std::os::unix::fs::PermissionsExt::set_mode(&mut readable, 0o600);
        fs::set_permissions(&record, readable).expect("a mode this user can read");
        skip_or_fail(
            "this account may read a file of mode 0o000, as a test run as root does, so a record cannot be shown to be refused by its mode",
        );
    }
    // What: `the_mode` is the line the pass prints about that mode.
    // Why: the old clause sent a person to a place this account's own record cannot be read in, and the line now names the mode.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const theMode = theLineAboutARecordThatCannotBeRead(root)
    // ```
    let the_mode: String = the_line_about_a_record_that_cannot_be_read(root.path());
    assert!(
        the_mode.contains("this user may not read") && the_mode.contains("make it readable by you"),
        "the line names the mode and what a person does about it: {the_mode}"
    );
    assert!(
        !the_mode.contains(the_clause_this_note_no_longer_carries()),
        "the line does not send a person to read the same file somewhere else: {the_mode}"
    );
    // What: `fs::set_permissions` puts the file's mode back, so the next state can write over it.
    // Why: a file this user may not write is a file the control cannot put the next state into.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(record, 0o600)
    // ```
    let mut readable: fs::Permissions = fs::metadata(&record).expect("the record").permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut readable, 0o600);
    fs::set_permissions(&record, readable).expect("a mode this user can read");
    // What: the two bytes `0xff` and `0xfe` are not UTF-8, so the reader answers a text the decoder refused.
    // Why: a regular file whose bytes are not text is a state a person repairs by taking the file away, not by reading it again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(record, Buffer.from([0xff, 0xfe]))
    // ```
    fs::write(&record, [0xff_u8, 0xfe_u8]).expect("bytes that are not text");
    // What: `the_bytes` is the line the pass prints about that file.
    // Why: the sentence has to send a person to remove a file no pass reads, and not to read it again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const theBytes = theLineAboutARecordThatCannotBeRead(root)
    // ```
    let the_bytes: String = the_line_about_a_record_that_cannot_be_read(root.path());
    assert!(
        the_bytes.contains("bytes that are not text")
            && the_bytes.contains("move it away or remove it"),
        "the line says what the file holds and what a person does about it: {the_bytes}"
    );
    assert!(
        !the_bytes.contains(the_clause_this_note_no_longer_carries()),
        "the line does not send a person to read bytes no pass reads as text: {the_bytes}"
    );
    // What: `fs::write` puts a whole record of this version's shape back at the name.
    // Why: the moment below is a failure of the read and not of the file, so the file is one a pass would read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(record, `${theHeader()}\n${theMark()}\n`)
    // ```
    let whole: String = format!("{}\n{}\n", the_header(), the_mark());
    fs::write(&record, &whole).expect("a whole record");
    // What: `under` is the value that has taken this process's descriptors away, and holds the answer that puts them back.
    // Why: the record's reader opens the file, so a process with no descriptor left answers the failure of the moment under
    // test, and the limit is put back when the value is dropped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const under = aDescriptorLimitNothingMayOpenPast()
    // ```
    let under = a_descriptor_limit_nothing_may_open_past();
    // What: `the_moment` is the line the pass prints for that read, taken while the limit is still away.
    // Why: the reader's own answer is the error of the moment, and the sentence has to say the next pass reads the file again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const theMoment = theLineAboutARecordThatCannotBeRead(root)
    // ```
    let the_moment: String = the_line_about_a_record_that_cannot_be_read(root.path());
    // What: `drop(under)` puts the limit back before any assertion can panic unwinding through it.
    // Why: a limit of zero left behind would fail every later open of this test binary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // drop(under)
    // ```
    drop(under);
    assert!(
        the_moment.contains("the next pass opens that file again")
            && the_moment.contains("leaves it exactly as it was")
            && the_moment.contains("look at that file"),
        "the line says the next pass opens the file again, that this pass leaves it as it was, and what a repeat of the line means: {the_moment}"
    );
    assert!(
        !the_moment.contains("move it away") && !the_moment.contains("make it readable"),
        "the line asks nothing of a person for a failure of the moment: {the_moment}"
    );
    assert_eq!(
        fs::read_to_string(&record).expect("the file the line names"),
        whole,
        "the file is left exactly as it was"
    );
}

/// One mount point is one line of the record,
/// and a folder this pass saw a file system mounted at has to come back from the reader as the folder it was given.
/// A path may hold a line feed,
/// and the mount table writes it as `\012` and the reader of the table makes it a line feed again
/// (`src/lean_mounts/declared_and_mounted.rs`),
/// so a writer that put such a folder on one line would write two lines,
/// and the reader would keep the first part as another folder and drop the rest.
/// This writer leaves such a folder out of the record and says so in one line,
/// because no escape this record could carry is a line `0.1.5-alpha.29` still reads as that folder:
/// the line it would read is a folder no pass saw mounted,
/// and a record is shared with the copies of the releases a person has installed.
#[test]
fn a_mount_point_whose_path_holds_a_line_feed_is_left_out_of_the_record_and_said() {
    // What: `root` is one empty folder of this control's own, which stands in for the tool's state directory.
    // Why: the state directory of the account is not a control's to write.
    let root = scratch();
    // What: `ordinary` is a folder of this control's own whose name holds nothing odd.
    // Why: the record has to hold it, so the control can show what the writer does with a folder it can write.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ordinary = join(root, 'mounted-now'); mkdirSync(ordinary)
    // ```
    let ordinary: PathBuf = root.path().join("mounted-now");
    fs::create_dir(&ordinary).expect("a folder the mount table would name");
    // What: `odd` is a folder whose own name holds a line feed, made under the scratch folder.
    // Why: the mount table can name such a folder, so the record's writer has to meet one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const odd = join(root, 'a\nb'); mkdirSync(odd)
    // ```
    let odd: PathBuf = root.path().join("a\nb");
    fs::create_dir(&odd).expect("a folder whose name holds a line feed");
    // What: `notes` is what the pass says about the record it wrote.
    // Why: a folder the record cannot hold is a silence a reader must not take for a record that holds it, so one line has to
    // say it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const notes = remember(root, [ordinary, odd])
    // ```
    let notes: Vec<String> = remember(Some(root.path()), &[ordinary.clone(), odd.clone()]);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        notes[0].contains("mount record") && notes[0].contains("line feed"),
        "the line names the record and why the folder is left out: {notes:?}"
    );
    // What: `path_in_the_note` is the folder as the line writes it, in Rust's own quoted form.
    // Why: the line is one line, so the character the record cannot hold is written as an escape and not as itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pathInTheNote = JSON.stringify(odd)
    // ```
    let path_in_the_note: String = format!("{odd:?}");
    assert!(
        notes[0].contains(&path_in_the_note),
        "the line names the folder in a form a line can hold ({path_in_the_note}): {notes:?}"
    );
    assert!(
        !notes[0].contains('\n') && !notes[0].contains('\r'),
        "the line holds no line feed and no carriage return of its own: {notes:?}"
    );
    // What: `text` is the file the pass wrote, read back as a person would read it.
    // Why: the shape of the file is half of the finding: two lines for one mount point is the split.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readFileSync(theRecord(root), 'utf8')
    // ```
    let text: String =
        fs::read_to_string(the_record(root.path())).expect("the record a pass wrote");
    // What: `mount_lines` is the file's lines that name a mount point, in the order it holds them.
    // Why: one mount point is one line, and the folder the writer cannot hold must not appear as a line of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mountLines = text.split('\n').filter((line) => line.startsWith('mount '))
    // ```
    let mount_lines: Vec<&str> = text
        .lines()
        .filter(|line| {
            return line.starts_with("mount ");
        })
        .collect();
    // What: `wanted_line` is the one line a record holding this folder's mount point is.
    // Why: the assertion compares a line the control built with the lines the writer wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wantedLine = `mount ${ordinary}`
    // ```
    let wanted_line: String = format!("mount {}", ordinary.display());
    assert_eq!(
        mount_lines,
        vec![wanted_line.as_str()],
        "the record holds one line per mount point, and the folder a line cannot hold is left out: {text:?}"
    );
    // What: `read` is what this version's reader makes of that text.
    // Why: the reader has to name the folders the file holds and nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = readApart(root)
    // ```
    let read: Record = read_apart(Some(root.path()));
    // What: `wanted` is the one folder the record can hold.
    // Why: the comparison is between the writer's own input and the reader's answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wanted = new Set([ordinary])
    // ```
    let wanted: BTreeSet<PathBuf> = [ordinary.clone()].into_iter().collect();
    assert_eq!(
        read.points, wanted,
        "the reader names the folder the record holds and no half of the one it cannot: {text:?}"
    );
    // What: `carriage` is a folder whose own last character is a carriage return, made under the scratch folder.
    // Why: the reader of a line takes that character for part of the line's end, so a writer that wrote it would lose it and
    // name another folder silently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const carriage = join(root, 'c\r'); mkdirSync(carriage)
    // ```
    let carriage: PathBuf = root.path().join("c\r");
    fs::create_dir(&carriage).expect("a folder whose name ends with a carriage return");
    // What: `more_notes` is what a second pass says about the folder it cannot write either.
    // Why: the two characters are one rule with two reasons, and each reason has to be said.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const moreNotes = remember(root, [carriage])
    // ```
    let more_notes: Vec<String> = remember(Some(root.path()), &[carriage]);
    assert_eq!(more_notes.len(), 1, "{more_notes:?}");
    assert!(
        more_notes[0].contains("carriage return"),
        "the line names the character the record cannot hold: {more_notes:?}"
    );
    assert_eq!(
        fs::read_to_string(the_record(root.path()))
            .expect("the record")
            .lines()
            .filter(|line| {
                return line.starts_with("mount ");
            })
            .count(),
        1,
        "the record still holds the one folder it can write, and not the one whose last character a line cannot keep"
    );
    // What: `release_read` is what the reader of `0.1.5-alpha.29` makes of the same text.
    // Why: the record is shared with the copies of the releases a person has installed, and a line this writer writes has to
    // be a folder that release reads, whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const releaseRead = theParserOf0_1_5Alpha29.mountPointsNamed(text)
    // ```
    let release_read: BTreeSet<PathBuf> = the_parser_of_0_1_5_alpha_29::mount_points_named(&text);
    assert_eq!(
        release_read, wanted,
        "the reader of 0.1.5-alpha.29 names the same folder from the text this writer wrote: {text:?}"
    );
}

/// A folder whose name is not valid UTF-8 cannot be written into a file of text at all,
/// and a record that left it out without a word would drop a mount point no pass could be told about.
/// The name is made here rather than on a file system,
/// because this account's pool refuses such a name (`utf8only=on`,
/// issue 6550),
/// so the predicate is what the control holds.
#[test]
fn a_folder_whose_name_is_not_text_is_a_reason_of_its_own() {
    // What: `bytes` is a name of the shape an operating system holds, with one byte that is not UTF-8.
    // Why: the predicate reads a path and not a file, so the state needs no entry on a disk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = new Uint8Array([0x2f, 0x61, 0xff])
    // ```
    let bytes: Vec<u8> = vec![b'/', b'a', 0xff];
    // What: `invalid` is that name as a path, made through the Unix extension that takes bytes.
    // Why: a path with a name that is not text is exactly the state under test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const invalid = Buffer.from(bytes).toString('latin1')
    // ```
    let invalid: PathBuf = PathBuf::from(std::ffi::OsString::from_vec(bytes));
    assert_eq!(
        super::why_not_one_line(&invalid),
        Some("is not valid UTF-8, so no line of text can hold it"),
        "a name that is not text is a reason of its own, and not a silent leaving-out"
    );
}

/// What:
///  One checkout,
///  one newly observed mount and an unrelated entry already protected by Cargo.
/// Why:
///  A successful removal authorizes only the one observation Git confirmed.
///  The normal mount line must also remain readable to older Cargo shadows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// observeMountedClone()
/// expect(retireAfterMatchingReceipt()).toEqual([olderMount])
/// ```
#[cfg(target_os = "linux")]
#[test]
fn a_missing_clone_needs_the_exact_completion_and_a_live_checkout() {
    use super::{
        confirmed::Observations,
        remember_in,
    };
    use crate::lean_mounts::where_a_bind_mount_leads::mount_table_lines;
    let state = scratch();
    let checkout = state.path().join("project");
    let target = checkout.join(".claude/worktrees/one");
    let common = checkout.join(".git");
    let home = common.join("monochromatic-git-policy-cli/worktree-clones/v1");
    let admin = common.join("worktrees/one");
    let marker = admin.join("monochromatic-git-policy-cli-worktree-added");
    let binding = home.join("one.binding");
    let receipt = home.join("one.retired");
    let previous = state.path().join("offline");
    for dir in [&home, &admin, &target] {
        fs::create_dir_all(dir).expect("directory");
    }
    fs::write(
        the_record(state.path()),
        format!(
            "{}\nmount {}\n{}\n",
            the_header(),
            previous.display(),
            the_mark()
        ),
    )
    .expect("earlier protection");
    let digest = "80f70afeef3caa57646fd20afb95be9c3f2c03d38e091906de31838813dcc22e";
    let boot = "7509e576-ac6a-46c0-9bf6-ca8e5ab6a8b7";
    let expected = format!("git-zfs-v1 {boot} 901 902 {digest} {}\n", target.display());
    fs::write(&marker, format!("zfs-clone-v1 {digest}\n")).expect("marker");
    fs::write(&binding, "binding").expect("binding");
    let root_line = format!("9 1 0:1 / {} rw - zfs tank/repo rw\n", checkout.display());
    let lines = mount_table_lines(&format!(
        "{root_line}10 9 0:2 / {} rw - zfs tank/one rw\n",
        target.display()
    ));
    let checkout_only = mount_table_lines(&root_line);
    let unique = |path: &Path| return if path == target { Some(902) } else { Some(901) };
    let live = Observations {
        boot,
        lines: &lines,
        declared: Some(&[]),
        unique: &unique,
        dry_run: false,
    };
    let run = |facts: &Observations<'_>| {
        let mounted: Vec<_> = facts
            .lines
            .iter()
            .map(|line| return line.point.clone())
            .collect();
        return remember_in(Some(state.path()), &mounted, Some(facts), None).notes;
    };
    let protects = || return read_apart(Some(state.path())).points.contains(&target);
    assert!(run(&live).is_empty());
    let observed = fs::read_to_string(the_record(state.path())).expect("record");
    assert!(observed.contains(&format!("# {expected}")), "{observed}");
    assert!(the_parser_of_0_1_5_alpha_29::mount_points_named(&observed).contains(&target));

    // What: an isolated pass uses another checkout mount number for the very same files.
    // Why: it cannot invalidate the host's exact observation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // observeInAnotherNamespace()
    // expect(record).toEqual(original)
    // ```
    run(&Observations {
        unique: &|path| return if path == target { Some(912) } else { Some(911) },
        dry_run: true,
        ..live
    });
    assert_eq!(
        fs::read_to_string(the_record(state.path())).expect("isolated pass"),
        observed
    );

    // A pass can also see the add's own empty folder after unmount and before Git settles.
    run(&Observations {
        lines: &checkout_only,
        unique: &|_| return Some(901),
        ..live
    });
    assert_eq!(
        fs::read_to_string(the_record(state.path())).expect("unmount"),
        observed
    );

    fs::remove_dir(&target).expect("gone");
    fs::remove_file(&marker).expect("marker gone");
    fs::remove_dir(&admin).expect("registration gone");
    fs::remove_file(&binding).expect("binding gone");
    let gone = Observations {
        lines: &checkout_only,
        ..live
    };
    let preview = Observations {
        dry_run: true,
        ..gone
    };
    assert!(run(&preview).is_empty(), "no claim without a receipt");
    run(&gone);
    assert!(protects(), "no receipt");
    fs::write(&receipt, expected.replace(" 902 ", " 903 ")).expect("a different mount");
    assert!(
        run(&preview).is_empty(),
        "a stale receipt cannot predict retirement"
    );
    run(&gone);
    assert!(protects(), "a stale receipt");
    fs::write(&receipt, &expected).expect("completion");
    let proposal = run(&preview);
    assert_eq!(proposal.len(), 1, "{proposal:?}");
    assert!(
        proposal[0].contains(&format!("mount record: would retire {target:?}")),
        "{proposal:?}"
    );
    assert_eq!(
        fs::read_to_string(the_record(state.path())).expect("dry run retained both lines"),
        observed
    );
    // The dry run judges without the line it left in the file.
    assert_eq!(
        remember_in(Some(state.path()), &[], Some(&preview), None).set_aside,
        BTreeSet::from([target.clone()])
    );
    for guarded in [
        Observations {
            lines: &[],
            ..gone
        },
        Observations {
            boot: "different-boot",
            ..gone
        },
        Observations {
            declared: None,
            ..gone
        },
        Observations {
            declared: Some(std::slice::from_ref(&target)),
            ..gone
        },
        Observations {
            unique: &|_| return Some(911),
            ..gone
        },
    ] {
        assert!(
            run(&Observations {
                dry_run: true,
                ..guarded
            })
            .is_empty()
        );
        run(&guarded);
        assert!(protects());
    }
    fs::write(&binding, "still settling").expect("standing binding");
    run(&gone);
    assert!(protects());
    fs::remove_file(&binding).expect("finished");
    // The run that retires a line reads the record afterwards, so the line is out for that run and it sets nothing aside.
    let correction = remember_in(
        Some(state.path()),
        std::slice::from_ref(&checkout),
        Some(&gone),
        None,
    );
    assert!(
        correction.set_aside.is_empty(),
        "{:?}",
        correction.set_aside
    );
    let report: Vec<String> = correction.notes;
    assert!(!protects(), "{report:?}");
    assert!(
        !report.iter().any(|line| return line.contains("next pass")),
        "{report:?}"
    );
    assert!(
        run(&preview).is_empty(),
        "a completed retirement is not announced again"
    );
    assert!(
        report
            .iter()
            .any(|line| return line.contains("retired") && line.contains("one"))
    );
    assert!(read_apart(Some(state.path())).points.contains(&previous));

    // What: go back to the saved live observation and let another filesystem occupy that pathname.
    // Why: a stale success must never remove the replacement's protection on a later pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // replaceMountThenDisconnect()
    // expect(readRecord()).toContain(target)
    // ```
    fs::write(the_record(state.path()), observed).expect("restore this fixture's observation");
    fs::create_dir(&target).expect("replacement");
    let another = mount_table_lines(&format!(
        "{root_line}15 9 0:9 / {} rw - ext4 /dev/other rw\n",
        target.display()
    ));
    run(&Observations {
        lines: &another,
        ..live
    });
    fs::remove_dir(&target).expect("replacement offline");
    run(&gone);
    assert!(protects());
    let now = fs::read_to_string(the_record(state.path())).expect("protection");
    assert!(!now.contains(digest), "{now}");
}

/// What:
///  Let another writer hold the one mount-record claim during a real update attempt.
/// Why:
///  A process that read an older copy cannot overwrite a newer protection or confirmation.
///  A released file descriptor must leave the claim available without a PID check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// withMountRecordLock(() => expect(writeAgain()).toReportBusy())
/// expect(writeAgain()).toKeepBothPoints()
/// ```
#[test]
fn a_contending_mount_writer_keeps_the_previous_file_and_reports_the_skipped_update() {
    let state = scratch();
    let first = state.path().join("seen earlier");
    let next = state.path().join("mounted now");
    fs::create_dir(&first).expect("first");
    fs::create_dir(&next).expect("second");
    let update = |point: &PathBuf| {
        return super::remember_for_run(
            state.path(),
            std::slice::from_ref(point),
            "",
            false,
            &crate::lean_mounts::forgetting_a_mount_point::Computer {
                declared: &|| return Err(String::from("nothing is asked here")),
                mounted_now: &|_| return true,
            },
        )
        .notes;
    };
    assert!(update(&first).is_empty());
    let original = fs::read(the_record(state.path())).expect("mount history");
    let guard = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(state.path().join("lean-mount-points.lock"))
        .expect("writer");
    guard.try_lock().expect("claim");
    let notes = update(&next);
    assert!(
        notes
            .iter()
            .any(|line| return line.contains("another pass")),
        "{notes:?}"
    );
    assert_eq!(
        fs::read(the_record(state.path())).expect("unchanged"),
        original
    );
    drop(guard);
    assert!(update(&next).is_empty());
    assert_eq!(
        read_apart(Some(state.path())).points,
        BTreeSet::from([first, next])
    );
}

/// A record that names a clone which a pass with real questions forgets,
/// and the pool a mounted one was on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// remember(record, table); expect(record).toContain('# zfs-pool tank'); ...
/// ```
#[test]
fn the_record_keeps_the_pool_of_a_mount_and_drops_a_line_nothing_can_mount() {
    let state = scratch();
    let point: PathBuf = state.path().join("dataset");
    let snapshot: PathBuf = point.join(".zfs/snapshot/hourly");
    fs::create_dir_all(&snapshot).expect("snapshot");
    let mounted: String = format!(
        "9 1 0:9 / {} rw - zfs tank/a rw\n10 9 0:10 / {} ro - zfs tank/a@hourly ro\n",
        point.display(),
        snapshot.display()
    );
    let ask = |imported: &[&str], table: &str, mounted_points: &[PathBuf]| {
        let pools: BTreeSet<String> = imported
            .iter()
            .map(|pool| return (*pool).to_owned())
            .collect();
        return super::remember_for_run(
            state.path(),
            mounted_points,
            table,
            false,
            &crate::lean_mounts::forgetting_a_mount_point::Computer {
                declared: &|| {
                    return Ok(
                        crate::lean_mounts::what_the_computer_declares::Declarations {
                            folders: Vec::new(),
                            pools: pools.clone(),
                        },
                    );
                },
                mounted_now: &|_| return false,
            },
        )
        .notes;
    };
    let record = || return fs::read_to_string(the_record(state.path())).expect("record");
    let notes = ask(&["tank"], &mounted, &[point.clone(), snapshot.clone()]);
    assert!(
        notes.is_empty(),
        "a mounted snapshot is never written, so none is forgotten: {notes:?}"
    );
    assert!(record().contains("# zfs-pool tank\n"), "{}", record());
    assert!(!record().contains(".zfs/snapshot"), "{}", record());
    fs::remove_dir_all(&point).expect("the pool is exported and its folder goes");
    fs::write(state.path().join("file"), b"x").expect("the state folder holds something");
    ask(&[], "", &[]);
    assert!(
        read_apart(Some(state.path())).points.contains(&point),
        "{}",
        record()
    );
    ask(&["tank"], "", &[]);
    assert!(
        !read_apart(Some(state.path())).points.contains(&point),
        "{}",
        record()
    );
    assert!(!record().contains("zfs-pool"), "{}", record());
}
