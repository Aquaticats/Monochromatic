//! The tests of this tool's own record of the mount points a pass has seen a file system mounted at.
//! Each test builds its state as folders under this crate's scratch folder,
//! so no test mounts anything and none writes the record this account's own passes keep.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use std::collections::{
    BTreeMap,
    BTreeSet,
};
use super::{
    MOUNT_RECORD_FILE_NAME,
    Record,
    mount_points_seen,
    read_apart,
    remember,
};
use crate::lean_mounts::{
    Absence,
    DeclaredMounts,
    MountTable,
    WhyNotConfirmed,
};
use crate::lean_policy::{
    DAY_SECONDS,
    MOUNT_RECORD_STALE_SECONDS,
};
use crate::test_scratch::scratch;

/// What:
/// `mod the_parser_of_0_1_5_alpha_29` is the record's reader exactly as the last published release has it:
/// `mount_points_named`,
/// copied from `src/lean_mounts/remembered_mount_points.rs` at the tag
/// `monochromatic-cargo-shadow-v0.1.5-alpha.29`,
/// where it read `fn mount_points_named(text: &str) -> BTreeSet<PathBuf>`.
/// Why:
/// A record is shared state between the copy of this tool a person installs and the copy a later
/// release installs,
/// and a line shape this parser cannot read is a line that names nothing to that release,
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
    /// const mountPointsNamed = (text: string): Set<string> => new Set(text.split('\n').filter((line) => line.startsWith(MOUNT_LINE_PREFIX)).map((line) => line.slice(MOUNT_LINE_PREFIX.length)).filter((named) => named.length > 0));;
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
/// `fn the_second_a_pass_is_at() -> i64` is a fixed second every test here weighs a line against.
/// Why:
/// The rule weighs a line against the clock of the pass that reads it,
/// and a control that read this machine's clock would measure the clock instead of the rule.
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
    // What: the prefix, a comment, a blank line and a line of another shape name nothing, and the path after the prefix is taken as
    // written, spaces and all.
    // Why: a folder whose name holds a space is a folder, and trimming a line would read it as a folder that is not there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = '# the record\n\nmount /a/folder\nmount /a folder with spaces\nmount /trailing \nmount\nnot a mount line\n'; assert([...mountPointsNamed(text)].length === 3);
    // ```
    let (named, older_shape): (BTreeMap<PathBuf, i64>, bool) = mount_points_seen(
        "# the record\n\nmount 1800000000 /a/folder\nmount /a folder with spaces\nmount /trailing \nmount\nnot a mount line\n",
        1_700_000_000,
    );
    assert!(
        older_shape,
        "two lines carry no second of their own, so the record is written again"
    );
    let found: Vec<String> = named.iter().map(|(point, second)| {
        return format!("{} at {second}", point.display());
    }).collect();
    assert_eq!(
        found,
        vec![
            String::from("/a/folder at 1800000000"),
            String::from("/a folder with spaces at 1700000000"),
            String::from("/trailing  at 1700000000"),
        ],
        "three lines name a folder, each is the folder it was written for, and a line that carries no second is seen when the record was"
    );
}

#[test]
fn a_pass_keeps_the_mount_points_it_saw_and_the_line_a_person_wrote_before_it() {
    // What: the record holds one line a person wrote and one mount point the pass saw, and the pass adds the folders that are
    // directories now.
    // Why: a record that dropped what an earlier pass wrote would lose exactly the evidence the next pass needs, and one that added
    // a name that is no directory would name a folder nothing can be mounted at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(theRecord(root), `mount ${anOlderFolder}\n`); remember(root, [aFolder, aFile]); assert(read_apart(root)[0] has both folders and not the file);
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
        format!("mount {}\n", older.display()),
    )
    .expect("what an earlier pass wrote");
    let now: i64 = the_second_a_pass_is_at();
    let notes: Vec<String> = remember(Some(root.path()), &[
        folder.clone(),
        file.clone(),
    ], now);
    assert_eq!(notes, Vec::<String>::new(), "the record was kept");
    let record: Record = read_apart(Some(root.path()), now);
    let points: BTreeMap<PathBuf, i64> = record.points;
    assert_eq!(record.unread, None);
    assert!(
        points.contains_key(&older) && points.contains_key(&folder),
        "both the folder a person wrote and the folder this pass saw are kept: {points:?}"
    );
    assert_eq!(
        points.get(&folder),
        Some(&now),
        "the line this pass added carries the second it saw the folder mounted at"
    );
    assert!(
        !points.contains_key(&file),
        "a path that is not a directory is no mount point: {points:?}"
    );
    let text: String = fs::read_to_string(the_record(root.path())).expect("the record");
    assert!(
        text.starts_with('#'),
        "the record says what it is in its first line: {text}"
    );
}

#[test]
fn a_pass_that_saw_nothing_new_leaves_the_record_as_it_was() {
    // What: a second pass over the same mount points writes nothing.
    // Why: a pass that rewrites its records on every run is a pass a person cannot tell a change of state from, and the record is
    // read on every pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // remember(root, [aFolder]); const before = statSync(theRecord(root)).mtimeMs; remember(root, [aFolder]); assert(statSync(theRecord(root)).mtimeMs === before);
    // ```
    let root = scratch();
    let folder: PathBuf = root.path().join("mounted-now");
    fs::create_dir_all(&folder).expect("a folder");
    let now: i64 = the_second_a_pass_is_at();
    assert_eq!(
        remember(Some(root.path()), std::slice::from_ref(&folder), now),
        Vec::<String>::new()
    );
    let written: fs::Metadata = fs::metadata(the_record(root.path())).expect("the record");
    let mtime: std::time::SystemTime = written.modified().expect("its time");
    assert_eq!(remember(Some(root.path()), &[folder], now), Vec::<String>::new());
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
    // Why: overwriting the record would drop exactly the lines the pass could not read, and the answer that never destroys is to keep
    // what it holds and say so in one line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(theRecord(root)); const notes = remember(root, [aFolder]); assert(notes[0].includes('mount record')); assert(statSync(theRecord(root)).isDirectory());
    // ```
    let root = scratch();
    let folder: PathBuf = root.path().join("mounted-now");
    fs::create_dir_all(&folder).expect("a folder");
    fs::create_dir_all(the_record(root.path())).expect("a folder at the record's name");
    let notes: Vec<String> = remember(Some(root.path()), &[folder], the_second_a_pass_is_at());
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        notes[0].contains("mount record")
            && notes[0].contains("nothing is removed or retired on an absence this pass could not qualify"),
        "the line names the record and what the pass does without it: {notes:?}"
    );
    assert!(
        the_record(root.path()).is_dir(),
        "what was there before the pass is still there"
    );
}

#[test]
fn a_state_directory_that_is_not_named_keeps_no_record_and_says_what_that_costs() {
    // What: a pass with no state directory cannot keep a record, and says in one line that the mount rule has nowhere to remember a mount
    // point.
    // Why: the line about the progress record names a starting position and says nothing about a file system that is not mounted, so a
    // person reading a pass with no state directory could not tell that an absence under a mount point no register names reads as gone
    // (Low 1 of the second-pass read of `0.1.5-alpha.27`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const notes = remember(undefined, [aFolder]); assert(notes.length === 1 && notes[0].includes('a folder this tool will not know')); assert(readApart(undefined)[0].size === 0);
    // ```
    let root = scratch();
    let folder: PathBuf = root.path().join("mounted-now");
    fs::create_dir_all(&folder).expect("a folder");
    let notes: Vec<String> = remember(None, &[folder], the_second_a_pass_is_at());
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        notes[0].contains("mount record")
            && notes[0].contains("the mount points this pass saw are not kept")
            && notes[0].contains("a folder this tool will not know"),
        "the line says the record cannot exist and what that costs: {notes:?}"
    );
    assert!(
        read_apart(None, the_second_a_pass_is_at()).points.is_empty(),
        "a pass with no state directory has no record to read"
    );
}

#[test]
fn a_line_whose_folder_is_gone_and_that_no_pass_saw_mounted_for_the_stale_period_is_dropped() {
    // What: a line a pass saw a file system mounted at, whose own folder is not there any more, and that no pass has seen mounted
    // for longer than the stale period.
    // Why: this is the only state in which a line goes,
    // and a record that never dropped one grows with every container run a pass met.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gone = join(root, 'a-container-that-ended', 'merged'); const now = theSecondAPassIsAt(); writeFileSync(theRecord(root), `mount ${now - STALE - DAY} ${gone}\n`); const notes = remember(root, [], now); assert(notes.length === 1 && !readApart(root, now)[0].has(gone));
    // ```
    let root = scratch();
    let gone: PathBuf = root.path().join("a-container-that-ended").join("merged");
    let now: i64 = the_second_a_pass_is_at();
    let written: i64 = now - MOUNT_RECORD_STALE_SECONDS - DAY_SECONDS;
    fs::write(
        the_record(root.path()),
        format!("mount {written} {}\n", gone.display()),
    )
    .expect("a record an earlier pass wrote");
    let notes: Vec<String> = remember(Some(root.path()), &[], now);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        notes[0].contains("no longer kept")
            && notes[0].contains(&gone.display().to_string())
            && notes[0].contains("mounting one of these folders and running a pass adds its line again"),
        "the line names each folder that went and what a person does about it: {notes:?}"
    );
    let record: Record = read_apart(Some(root.path()), now);
    let points: BTreeMap<PathBuf, i64> = record.points;
    assert_eq!(record.unread, None);
    assert!(
        !points.contains_key(&gone),
        "the line is no longer in the record: {points:?}"
    );
}

#[test]
fn a_line_whose_folder_is_gone_and_that_a_pass_saw_mounted_inside_the_stale_period_is_kept() {
    // What: the control of the drop test: the same gone folder, seen mounted one day inside the period.
    // Why: a rule that dropped every line whose folder is gone would drop the mount point of a file system that went away an hour
    // ago, which is exactly the state the record exists for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gone = join(root, 'a-dataset-that-went', 'build'); const now = theSecondAPassIsAt(); writeFileSync(theRecord(root), `mount ${now - STALE + DAY} ${gone}\n`); assert(remember(root, [], now).length === 0 && readApart(root, now)[0].get(gone) === now - STALE + DAY);
    // ```
    let root = scratch();
    let gone: PathBuf = root.path().join("a-dataset-that-went").join("build");
    let now: i64 = the_second_a_pass_is_at();
    let written: i64 = now - MOUNT_RECORD_STALE_SECONDS + DAY_SECONDS;
    fs::write(
        the_record(root.path()),
        format!("mount {written} {}\n", gone.display()),
    )
    .expect("a record an earlier pass wrote");
    let notes: Vec<String> = remember(Some(root.path()), &[], now);
    assert_eq!(notes, Vec::<String>::new(), "a line inside the period is kept without a word");
    let points: BTreeMap<PathBuf, i64> = read_apart(Some(root.path()), now).points;
    assert_eq!(
        points.get(&gone),
        Some(&written),
        "the line is still there, and its own second is unchanged: {points:?}"
    );
}

#[test]
fn a_line_whose_folder_is_still_there_is_kept_however_long_its_file_system_is_away() {
    // What: a mount point that exists and that no pass has seen mounted for a season.
    // Why: a dataset unmounted for months leaves its mount point folder, and what a build wrote into it is still there; a rule that
    // dropped that line would read the entries a build wrote into the bare mount point as a folder a workspace was deleted from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(folder); writeFileSync(theRecord(root), `mount ${now - 300 * DAY} ${folder}\n`); assert(remember(root, [], now).length === 0 && readApart(root, now)[0].has(folder));
    // ```
    let root = scratch();
    let folder: PathBuf = root.path().join("a-dataset-that-is-away");
    fs::create_dir_all(&folder).expect("a folder");
    let now: i64 = the_second_a_pass_is_at();
    let written: i64 = now - 300 * DAY_SECONDS;
    fs::write(
        the_record(root.path()),
        format!("mount {written} {}\n", folder.display()),
    )
    .expect("a record an earlier pass wrote");
    let notes: Vec<String> = remember(Some(root.path()), &[], now);
    assert_eq!(notes, Vec::<String>::new());
    let points: BTreeMap<PathBuf, i64> = read_apart(Some(root.path()), now).points;
    assert!(
        points.contains_key(&folder),
        "a folder that is there keeps its line however long its file system is away: {points:?}"
    );
}

#[test]
fn a_line_of_the_older_shape_is_taken_as_seen_now_and_written_in_this_pass_s_shape() {
    // What: a line written before this record carried a second, over a folder that is gone.
    // Why: a record kept by an earlier release has no second on any of its lines,
    // and reading those lines as "never seen" would drop every one of them on the first pass of the release that added the rule.
    // The pass takes them as seen now and writes the record again, so the week starts with this pass and a later pass can weigh them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now = theSecondAPassIsAt(); writeFileSync(theRecord(root), `mount ${gone}\n`); const notes = remember(root, [], now); assert(notes.length === 0); const points = readApart(root, now).points; assert(points.get(gone) === now); assert(readFileSync(theRecord(root)).includes(`mount ${now} ${gone}`));
    // ```
    let root = scratch();
    let gone: PathBuf = root.path().join("a-dataset-that-went").join("build");
    let now: i64 = the_second_a_pass_is_at();
    fs::write(
        the_record(root.path()),
        format!("mount {}\n", gone.display()),
    )
    .expect("a record an earlier release wrote");
    let notes: Vec<String> = remember(Some(root.path()), &[], now);
    assert_eq!(
        notes, Vec::<String>::new(),
        "a line this pass has just taken as seen now is no line to drop"
    );
    let record: Record = read_apart(Some(root.path()), now);
    assert_eq!(
        record.points.get(&gone),
        Some(&now),
        "the line is taken as seen at this pass's own second: {:?}",
        record.points
    );
    let text: String = fs::read_to_string(the_record(root.path())).expect("the record");
    assert!(
        text.contains(&format!("mount {now} {}", gone.display())),
        "the record is written again in this pass's shape: {text}"
    );
    // What: the pass eight days later finds the same line, now dated, over a folder that is still gone.
    // Why: the upgrade gives the line one week, and then the rule that bounds the record reaches it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(remember(root, [], now + STALE + DAY).length === 1); assert(!readApart(root, now).points.has(gone));
    // ```
    let later: Vec<String> = remember(
        Some(root.path()),
        &[],
        now + MOUNT_RECORD_STALE_SECONDS + DAY_SECONDS,
    );
    assert_eq!(later.len(), 1, "{later:?}");
    assert!(
        !read_apart(Some(root.path()), now).points.contains_key(&gone),
        "the line is dropped once the week it was given is over"
    );
}

#[test]
fn a_pass_writes_a_line_s_second_again_once_it_is_a_day_old() {
    // What: a pass that sees a mount point whose line carries a second older than a day.
    // Why: the second is what a later pass tells a mount point that is still mounted from one that went,
    // and a line whose second never moved would be dropped as though nobody had seen it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(folder); writeFileSync(theRecord(root), `mount ${now - 2 * DAY} ${folder}\n`); assert(remember(root, [folder], now).length === 0); assert(readApart(root, now)[0].get(folder) === now);
    // ```
    let root = scratch();
    let folder: PathBuf = root.path().join("mounted-now");
    fs::create_dir_all(&folder).expect("a folder");
    let now: i64 = the_second_a_pass_is_at();
    fs::write(
        the_record(root.path()),
        format!("mount {} {}\n", now - 2 * DAY_SECONDS, folder.display()),
    )
    .expect("a record an earlier pass wrote");
    assert_eq!(
        remember(Some(root.path()), std::slice::from_ref(&folder), now),
        Vec::<String>::new(),
        "a second written down again is no line a person needs"
    );
    let points: BTreeMap<PathBuf, i64> = read_apart(Some(root.path()), now).points;
    assert_eq!(
        points.get(&folder),
        Some(&now),
        "the line carries the second this pass is at: {points:?}"
    );
}

#[test]
fn a_line_over_a_gone_folder_and_older_than_the_bar_keeps_a_ledger_path_below_it_reading_as_a_mount_a_pass_saw() {
    // What: a record line written long before the bar the record weighs a line against, whose own mount point
    // folder went with its dataset, and a ledger's path below it in a pass that reads the record after that.
    // Why: the line is the one fact that tells a path below an unmounted dataset from a path a workspace was
    // deleted from, so a pass that forgets the line reads the ledger's workspace as gone and its tree goes at the
    // seven-day bar. A pass that drops a line still holds it in its own table, because the table reads the record
    // before `remember` writes it, so the question is asked on the pass after it: `remember` first, then a table
    // built from the record as it now stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gone = join(root, 'a-dataset-that-went'); const ledger = join(gone, 'ws', 'package', 'crate'); writeFileSync(theRecord(root), `mount ${now - 300 * DAY} ${gone}\n`); remember(root, [], now); const table = MountTable.fromParts(names([]), names([]), names(readApart(root, now).points.keys())); assert(absenceOf(table, ledger) === MaybeNotMounted(gone, APassSawItMounted));
    // ```
    let root = scratch();
    let gone: PathBuf = root.path().join("a-dataset-that-went");
    let ledger: PathBuf = gone.join("ws").join("package").join("crate");
    let now: i64 = the_second_a_pass_is_at();
    // What: the line is three hundred days old, which is far past the bar a line is weighed against.
    // Why: the state is the one a dataset unmounted for a season leaves, and no fixture waits a season for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const written = now - 300 * DAY
    // ```
    let written: i64 = now - 300 * DAY_SECONDS;
    fs::write(
        the_record(root.path()),
        format!("mount {written} {}\n", gone.display()),
    )
    .expect("a record an earlier pass wrote");
    // What: `remember` is one pass that mounts nothing new.
    // Why: the fixture is about what a pass leaves in the record, and a pass that saw a file system mounted at
    // nothing new gives the rule no other fact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // remember(root, [], now)
    // ```
    remember(Some(root.path()), &[], now);
    // What: `remembered` is the record as the next pass reads it, prepared into the table's own reading.
    // Why: the table a pass builds is built from the record, so a reading taken from the file is the same fact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const remembered = { kind: 'names', names: [...readApart(root, now).points.keys()] }
    // ```
    let remembered: DeclaredMounts = DeclaredMounts::Names(
        read_apart(Some(root.path()), now)
            .points
            .into_keys()
            .collect(),
    );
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
    // const root = scratch(); const folders = [join(root, 'mounted-now'), join(root, 'a folder with a space')]; for (const f of folders) mkdirSync(f); remember(root, folders, now); const text = readFileSync(theRecord(root)); assert(theParserOf0_1_5Alpha29.mountPointsNamed(text) === new Set(folders));
    // ```
    let root = scratch();
    let folder: PathBuf = root.path().join("mounted-now");
    let spaced: PathBuf = root.path().join("a folder with a space");
    for directory in [&folder, &spaced] {
        fs::create_dir_all(directory).expect("a folder");
    }
    let now: i64 = the_second_a_pass_is_at();
    assert_eq!(
        remember(Some(root.path()), &[
            folder.clone(),
            spaced.clone(),
        ], now),
        Vec::<String>::new(),
        "the record was kept"
    );
    let text: String = fs::read_to_string(the_record(root.path())).expect("the record a pass wrote");
    // What: `wanted` is the folders the writer was told about, which is what the record has to name.
    // Why: the comparison is between the writer's own input and the older reader's answer, so neither a line
    // shape nor a spelling can hide inside the assertion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wanted = new Set([folder, spaced])
    // ```
    let wanted: BTreeSet<PathBuf> = [folder.clone(), spaced.clone()].into_iter().collect();
    let read: BTreeSet<PathBuf> = the_parser_of_0_1_5_alpha_29::mount_points_named(&text);
    assert_eq!(
        read, wanted,
        "the reader of 0.1.5-alpha.29 names every folder this writer wrote, from this text: {text}"
    );
}
