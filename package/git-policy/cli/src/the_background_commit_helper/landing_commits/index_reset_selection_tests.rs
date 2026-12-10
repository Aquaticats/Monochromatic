//! Controls for the selection of the index entries a change list takes:
//! the set it takes,
//! compared with the rule it replaces,
//! and the number of questions it asks to take it.

use super::*;

/// What:
///  An index entry for `path`,
///  with the mode and object name of a small regular file and zero stat data.
/// Why:
///  These controls read the paths of entries and nothing else,
///  so every other field only has to be a shape the reset accepts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entry = (path: string): FullEntry => ({ stat: zeroStat, mode: 0o100644, id: new Uint8Array(20), flags: 0, extended: 0, path: utf8(path), monitor_valid: false });
/// ```
fn entry(path: &str) -> FullEntry {
    return entry_of(path.as_bytes());
}

/// What:
///  The same entry for a path whose bytes a test draws rather than writes,
///  which is how a case may hold the dot and the dash beside the slash.
/// Why:
///  The drawn control makes its paths byte by byte,
///  and a `&str` would refuse a path whose bytes are not text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entryOf = (path: Uint8Array): FullEntry => ({ stat: zeroStat, mode: 0o100644, id: new Uint8Array(20), flags: 0, extended: 0, path, monitor_valid: false });
/// ```
fn entry_of(path: &[u8]) -> FullEntry {
    return FullEntry {
        stat: crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::stat_fields_of_an_entry::StatData::default(),
        mode: 0o100_644,
        id: vec![1; 20],
        flags: 0,
        extended: 0,
        path: path.to_vec(),
        monitor_valid: false,
    };
}

/// The entries the two controls read,
/// in the one order an index file holds them:
/// by path,
/// with `a` beside `a.txt` and `ab/c`,
/// so the name `a` begins two other paths without being their directory.
fn selection_entries() -> Vec<FullEntry> {
    return vec![
        entry("a"),
        entry("a.txt"),
        entry("ab/c"),
        entry("d/x"),
        entry("d/y"),
        entry("z"),
    ];
}

/// What:
///  The paths in one order,
///  so a control compares what a selection takes and not the order it answers in.
/// Why:
///  The reset sorts the paths it appends before it uses them,
///  so the selection's order is not part of what it promises,
///  and two rules that take the same set may hand it back in different orders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inOneOrder = (paths: Uint8Array[]): Uint8Array[] => [...paths].sort(byteOrder);
/// ```
fn in_one_order(paths: Vec<Vec<u8>>) -> Vec<Vec<u8>> {
    // The same paths in path order, which is the one order a control compares in.
    let mut ordered: Vec<Vec<u8>> = paths;
    ordered.sort();
    return ordered;
}

/// The change list the two set and count controls ask with:
/// a file's name,
/// a directory's name,
/// a name that is only the beginning of two other paths,
/// a name no entry holds,
/// and a name given twice,
/// in no path order.
fn selection_names() -> Vec<Vec<u8>> {
    return vec![
        b"d".to_vec(),
        b"a".to_vec(),
        b"absent".to_vec(),
        b"z".to_vec(),
        b"a".to_vec(),
    ];
}

/// What:
///  The paths a change list takes from a list of entries,
///  worked out by the rule the one-pass scan replaces:
///  every entry asked of every name,
///  from the first name on,
///  ending at the first name that takes it.
/// Why:
///  This is the "before" the selection is compared with,
///  and it stands here rather than in the release code because nothing there calls it any more:
///  the set the one-pass selection takes must still be this rule's set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const oldRule = (entries: FullEntry[], names: Uint8Array[]) => entries.filter((entry) => names.some((name) => entry.path.equals(name) || entry.path.startsWith(name + "/"))).map((entry) => entry.path);
/// ```
fn selected_by_the_rule_that_asked_every_entry(
    entries: &[FullEntry],
    names: &[Vec<u8>],
) -> Vec<Vec<u8>> {
    // The rule's answer, in the order the entries stand in.
    let mut taken: Vec<Vec<u8>> = Vec::new();
    for entry in entries {
        // The entry's path, which every name is asked about in turn.
        let path: &[u8] = entry.path.as_slice();
        for name in names {
            // A name that is the path itself, or a directory above it, takes the path and ends the asking.
            if path == name.as_slice()
                || (path.starts_with(name.as_slice()) && path.get(name.len()) == Some(&b'/'))
            {
                taken.push(path.to_vec());
                break;
            }
        }
    }
    return taken;
}

/// The selection takes what the rule of every entry against every name took,
/// for a list holding a file's name,
/// a directory's name,
/// a name that is only the beginning of two other paths,
/// a name the index does not hold,
/// and a name given twice.
#[test]
fn the_selection_takes_what_the_rule_of_every_entry_against_every_name_took() {
    // The entries, in the one order an index holds them, which the selection reads once.
    let entries: Vec<FullEntry> = selection_entries();
    // The change list, unsorted and holding a repeat, which a caller's list may be.
    let names: Vec<Vec<u8>> = selection_names();
    // The set the selection takes.
    let taken: Vec<Vec<u8>> = in_one_order(selected_paths(entries.as_slice(), names.as_slice()));
    assert_eq!(
        taken,
        in_one_order(selected_by_the_rule_that_asked_every_entry(
            entries.as_slice(),
            names.as_slice()
        )),
        "the selection takes a different set than the rule it replaces"
    );
    // And the set a reader of the list expects: the file `a` itself, the two files below `d`, and `z`, while `a.txt`
    // and `ab/c` begin with the name `a` without being below it.
    assert_eq!(
        taken,
        vec![
            b"a".to_vec(),
            b"d/x".to_vec(),
            b"d/y".to_vec(),
            b"z".to_vec()
        ],
        "the selection takes something other than the names of the list"
    );
}

/// How many entries the count's index holds.
const COUNTED_ENTRIES: usize = 120;

/// And how many entries stand between two names of its change list.
const ENTRIES_BETWEEN_NAMES: usize = 12;

/// The selection asks one search over the entries for each name,
/// and not the whole change list for each entry.
#[test]
fn the_selection_asks_the_entries_logarithm_for_each_name_and_not_every_entry() {
    // The index's entries, in the one order an index holds them: one directory's own files.
    let entries: Vec<FullEntry> = (0..COUNTED_ENTRIES)
        .map(|number| {
            return entry(format!("d/p{number:03}").as_str());
        })
        .collect();
    // The change list: every twelfth entry's path,
    // so every entry sits near a name and few names take anything.
    let names: Vec<Vec<u8>> = entries
        .iter()
        .step_by(ENTRIES_BETWEEN_NAMES)
        .map(|entry| {
            return entry.path.clone();
        })
        .collect();
    // What this thread had asked before this selection,
    // so this selection's own questions can be told from another control's.
    let before: u64 = selection_questions();
    // The set this selection takes, which must not be empty for the count to prove anything.
    let taken: Vec<Vec<u8>> = selected_paths(entries.as_slice(), names.as_slice());
    // How many questions this selection asked.
    let asked: u64 = selection_questions() - before;
    assert!(
        !taken.is_empty(),
        "the shape takes nothing, so it proves nothing"
    );
    // The comparisons one search over the entries may ask:
    // a search halves its stretch until the stretch is empty,
    // so it asks at most one more than the number of bits the entry count needs.
    let longest_search: usize = usize::BITS as usize - entries.len().leading_zeros() as usize + 1;
    // Three searches answer one name:
    // the entries equal to it,
    // and the two ends of the run below it.
    let bound: u64 = (names.len() * 3 * longest_search) as u64;
    assert!(
        asked <= bound,
        "the selection asked {asked} comparisons of {} entries for {} names, and at most {bound} is what three searches of {longest_search} comparisons a name allows",
        entries.len(),
        names.len()
    );
}

/// The entries of one file whose name begins `name`,
/// and one path below `name` as a directory,
/// which stand in that order because the dot sorts below the slash.
fn a_file_beside_the_directory() -> Vec<FullEntry> {
    return vec![entry("a.txt"), entry("a/x")];
}

/// The same shape at a directory every checkout has,
/// where the file's name begins the directory's name and sorts before it for the same reason.
fn a_lock_file_beside_the_directory() -> Vec<FullEntry> {
    return vec![entry("package-lock.json"), entry("package/x")];
}

/// The name `a` takes the path below it as a directory even though a file whose name begins the name stands between
/// them in the index's byte order,
/// which is the order the index file holds,
/// and the rule it replaces takes the same three entries.
#[test]
fn a_name_is_taken_below_a_file_whose_name_begins_with_it() {
    // The dot is 0x2E and the slash is 0x2F, so `a.txt` stands before `a/x` in the index.
    let taken_beside_a_file: Vec<Vec<u8>> = in_one_order(selected_paths(
        a_file_beside_the_directory().as_slice(),
        &[b"a".to_vec()],
    ));
    assert_eq!(
        taken_beside_a_file,
        vec![b"a/x".to_vec()],
        "the name `a` takes `a/x` and not `a.txt`"
    );
    // The same shape at a name a checkout holds beside a lock file.
    let taken_beside_a_lock_file: Vec<Vec<u8>> = in_one_order(selected_paths(
        a_lock_file_beside_the_directory().as_slice(),
        &[b"package".to_vec()],
    ));
    assert_eq!(
        taken_beside_a_lock_file,
        vec![b"package/x".to_vec()],
        "the name `package` takes `package/x` and not `package-lock.json`"
    );
    // Two names where one begins the other: the entry the shorter one takes must not hide the longer one's entry.
    let two_names: Vec<FullEntry> = vec![entry("a"), entry("a.txt"), entry("a/x")];
    let taken_by_two_names: Vec<Vec<u8>> = in_one_order(selected_paths(
        two_names.as_slice(),
        &[b"a".to_vec(), b"a.txt".to_vec()],
    ));
    assert_eq!(
        taken_by_two_names,
        vec![b"a".to_vec(), b"a.txt".to_vec(), b"a/x".to_vec()],
        "the names `a` and `a.txt` take every one of those three entries"
    );
    // And the rule it replaces answers the same for all three shapes.
    for (entries, names) in [
        (a_file_beside_the_directory(), vec![b"a".to_vec()]),
        (
            a_lock_file_beside_the_directory(),
            vec![b"package".to_vec()],
        ),
        (
            vec![entry("a"), entry("a.txt"), entry("a/x")],
            vec![b"a".to_vec(), b"a.txt".to_vec()],
        ),
    ] {
        assert_eq!(
            in_one_order(selected_paths(entries.as_slice(), names.as_slice())),
            in_one_order(selected_by_the_rule_that_asked_every_entry(
                entries.as_slice(),
                names.as_slice()
            )),
            "the selection and the rule it replaces answer differently for {:?} and {:?}",
            entries
                .iter()
                .map(|one| return String::from_utf8_lossy(one.path.as_slice()).into_owned())
                .collect::<Vec<String>>(),
            names
                .iter()
                .map(|one| return String::from_utf8_lossy(one.as_slice()).into_owned())
                .collect::<Vec<String>>()
        );
    }
}

/// How many cases the drawn control asks the two rules about.
const DRAWN_CASES: usize = 2_000;

/// The generator's seed,
/// written as 68 312 026,
/// so a reader draws the same cases again.
const DRAWN_SEED: u64 = 68_312_026;

/// The bytes a drawn path may hold:
/// the two letters the round's first model used,
/// the slash,
/// and the dot and the dash,
/// which sort below the slash and are why a name cannot be dropped at the first path that stands after it.
const DRAWN_BYTES: [u8; 5] = *b"ab/.-";

/// What:
///  The next number of a linear congruential generator,
///  whose multiplier and increment are the ones Numerical Recipes prints,
///  so the drawn cases are the same on every run.
/// Why:
///  A control that compares two rules over drawn cases must draw the same cases every time,
///  and `DRAWN_SEED` and `DRAWN_CASES` beside it say which cases those are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const next = (state: { value: bigint }): number => { state.value = (state.value * 1664525n + 1013904223n) & 0xffffffffn; return Number(state.value >> 9n); };
/// ```
fn next_number(state: &mut u64) -> u64 {
    // The generator's next whole state, which every draw below reads its own number out of.
    *state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    return *state >> 33;
}

/// What:
///  One drawn string of `length` bytes from `DRAWN_BYTES`,
///  as a borrowed slice of a caller's buffer.
/// Why:
///  The paths and the names of the drawn cases are made of exactly the bytes this control is about,
///  so a byte below the slash cannot hide from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const drawn = (state: { value: bigint }, length: number): Uint8Array => Uint8Array.from({ length }, () => DRAWN_BYTES[next(state) % DRAWN_BYTES.length]);
/// ```
fn drawn_string(
    state: &mut u64,
    length: usize,
) -> Vec<u8> {
    // The bytes this draw lands on, one per position of the string.
    let mut text: Vec<u8> = Vec::with_capacity(length);
    for _ in 0..length {
        let pick: usize = (next_number(state) % DRAWN_BYTES.len() as u64) as usize;
        text.push(DRAWN_BYTES[pick]);
    }
    return text;
}

/// The selection takes what the rule of every entry against every name took,
/// over cases drawn from `DRAWN_BYTES` with `DRAWN_SEED` for `DRAWN_CASES` draws,
/// which hold the dot and the dash below the slash.
#[test]
fn the_selection_takes_what_the_rule_took_over_paths_with_a_byte_below_the_slash() {
    // The generator's state, which every draw of this control advances.
    let mut state: u64 = DRAWN_SEED;
    for case in 0..DRAWN_CASES {
        // How many paths this case's index holds, and how long each is.
        let paths: usize = 1 + (next_number(&mut state) % 6) as usize;
        let mut drawn: Vec<Vec<u8>> = Vec::with_capacity(paths);
        for _ in 0..paths {
            let length: usize = 1 + (next_number(&mut state) % 5) as usize;
            drawn.push(drawn_string(&mut state, length));
        }
        // The index's own order, without repeats.
        drawn.sort();
        drawn.dedup();
        let entries: Vec<FullEntry> = drawn
            .iter()
            .map(|path| return entry_of(path.as_slice()))
            .collect();
        // How many names the change list holds, and how long each is.
        let named: usize = 1 + (next_number(&mut state) % 3) as usize;
        let mut names: Vec<Vec<u8>> = Vec::with_capacity(named);
        for _ in 0..named {
            let length: usize = 1 + (next_number(&mut state) % 5) as usize;
            // A landing declines a name that ends in a slash before the scan, so the draw never makes one.
            let mut name: Vec<u8> = drawn_string(&mut state, length);
            while name.last() == Some(&b'/') {
                name.pop();
                if name.is_empty() {
                    name.push(b'a');
                }
            }
            names.push(name);
        }
        assert_eq!(
            in_one_order(selected_paths(entries.as_slice(), names.as_slice())),
            in_one_order(selected_by_the_rule_that_asked_every_entry(
                entries.as_slice(),
                names.as_slice()
            )),
            "case {} of {} drawn with seed {}: the selection and the rule differ for {:?} and {:?}",
            case,
            DRAWN_CASES,
            DRAWN_SEED,
            drawn
                .iter()
                .map(|one| return String::from_utf8_lossy(one.as_slice()).into_owned())
                .collect::<Vec<String>>(),
            names
                .iter()
                .map(|one| return String::from_utf8_lossy(one.as_slice()).into_owned())
                .collect::<Vec<String>>()
        );
    }
}
