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
    return FullEntry {
        stat: crate::index_stat::StatData::default(),
        mode: 0o100_644,
        id: vec![1; 20],
        flags: 0,
        extended: 0,
        path: path.as_bytes().to_vec(),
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
    let taken: Vec<Vec<u8>> = selected_paths(entries.as_slice(), names.as_slice());
    assert_eq!(
        taken,
        selected_by_the_rule_that_asked_every_entry(entries.as_slice(), names.as_slice()),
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

/// The selection asks about each entry once and about each name once,
/// not about every name of the change list for every entry of the index.
#[test]
fn the_selection_asks_about_each_entry_and_name_once_not_about_every_name_for_an_entry() {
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
    assert!(
        asked <= (entries.len() + names.len()) as u64,
        "the selection asked {asked} questions of {} entries and {} names",
        entries.len(),
        names.len()
    );
}
