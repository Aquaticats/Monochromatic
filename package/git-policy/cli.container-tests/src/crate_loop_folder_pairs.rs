//! What:
//!  What ends a pair of target folders that use each other:
//!  the fewest files a placement row moves,
//!  or the code change a shared file loop or a whole-folder move demands.
//! Why:
//!  A moved file keeps its uses of the files it leaves behind,
//!  so a cut that looked only at the uses between the two folders would name a
//!  set whose move leaves a use running back.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-loops-folder-pairs.ts
//! ```

/// Import folder lookups and the two directions between a pair.
use crate::crate_loop_folders::uses_between;
/// Import the folder cut over the pair's full use graph.
use crate::crate_loop_folders_cut::{
    CutResult,
    fewest_files_to_move,
};
/// Import graph records and mutual-pair discovery.
use crate::crate_loop_graph_sets::{
    Edge,
    Graph,
};
/// Import mutual pair discovery and loop membership.
use crate::crate_loop_graphs::{
    LoopMembers,
    mutual_pairs_of,
};
/// Import the pair record and its branch enums.
use crate::crate_loop_reading_shapes::{
    FolderPair,
    MoveCounts,
    PairEnds,
    PairWhy,
};
/// Import the use record.
use crate::crate_loop_use_shapes::Use;
/// Import ordered maps for folder lookups.
use std::collections::BTreeMap;

/// The uses of each direction after one set of files moves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// usesAfterTheMove({ uses, first, second, moved });
/// ```
pub fn uses_after_the_move(
    uses: &[Use],
    first: &[String],
    second: &[String],
    moved: &[String],
) -> MoveCounts {
    let mut on_first_side: BTreeMap<String, bool> = BTreeMap::new();
    for file in first {
        let _ = on_first_side.insert(file.clone(), !moved.contains(file));
    }
    for file in second {
        let _ = on_first_side.insert(file.clone(), moved.contains(file));
    }
    let mut first_to_second: usize = 0;
    let mut second_to_first: usize = 0;
    for use_item in uses {
        let from: Option<&bool> = on_first_side.get(&use_item.from);
        let to: Option<&bool> = on_first_side.get(&use_item.to);
        if (from == Some(&true)) && (to == Some(&false)) {
            first_to_second += 1;
        }
        if (from == Some(&false)) && (to == Some(&true)) {
            second_to_first += 1;
        }
    }
    return MoveCounts {
        first_to_second,
        second_to_first,
    };
}

/// What:
///  turn one use record into the directed edge from its file to the file it uses.
/// Why:
///  `fewest_files_that_end_the_pair` weighs these edges in its cut,
///  which names endpoints rather than use records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const edges = uses.map((u) => ({ from: u.from, to: u.to }));
/// ```
fn edge_of_use(use_item: &Use) -> Edge {
    return Edge {
        from: use_item.from.clone(),
        to: use_item.to.clone(),
    };
}

/// The fewest files whose move ends a pair,
/// whichever direction it empties.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fewestFilesThatEndThePair({ first, second, uses });
/// ```
pub fn fewest_files_that_end_the_pair(
    first: &[String],
    second: &[String],
    uses: &[Use],
) -> Vec<String> {
    let edges: Vec<Edge> = uses.iter().map(edge_of_use).collect();
    let forwards: CutResult = fewest_files_to_move(first, second, &edges);
    let backwards: CutResult = fewest_files_to_move(second, first, &edges);
    if !forwards.found {
        return backwards.moved;
    }
    if !backwards.found {
        return forwards.moved;
    }
    if backwards.moved.len() < forwards.moved.len() {
        return backwards.moved;
    }
    return forwards.moved;
}

/// What:
///  find the first file loop between the two folders' files that holds files from both sides,
///  and answer its members,
///  or nothing when no loop spans them.
/// Why:
///  moving files cannot end a loop that still runs through two folders,
///  so such a pair ends by a code change and not by a row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const loop of loops) if (loop.filter((f) => combined.includes(f)).length > 1) return loop;
/// return undefined;
/// ```
fn shared_file_loop(
    first: &[String],
    second: &[String],
    loop_of_file: &LoopMembers,
) -> Option<Vec<String>> {
    let mut combined: Vec<String> = first.to_vec();
    combined.extend(second.iter().cloned());
    let mut names: Vec<String> = Vec::new();
    for file in &combined {
        let joined: String = match loop_of_file.get(file) {
            Some(loop_members) => loop_members.join("\u{0000}"),
            None => String::new(),
        };
        if !names.contains(&joined) {
            names.push(joined);
        }
    }
    for name in names {
        if name.is_empty() {
            continue;
        }
        let members: Vec<String> = name
            .split('\u{0000}')
            .map(|part| return part.to_string())
            .collect();
        let held_count: usize = combined
            .iter()
            .filter(|file| return members.contains(*file))
            .count();
        if held_count > 1 {
            return Some(members);
        }
    }
    return None;
}

/// What:
///  order the pairs so a code-ended pair comes before a row-ended one,
///  then the smallest moved row,
///  then the largest file loop,
///  then by the two folder names.
/// Why:
///  the report lists the work that ends the most first,
///  and the order is fixed so the captured output matches (MGN names the keys).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pairs.sort((a, b) => (a.ends !== b.ends ? (a.ends === 'code' ? -1 : 1) : ...));
/// ```
fn sort_pairs(pairs: &mut [FolderPair]) {
    pairs.sort_by(|one, other| {
        if one.ends != other.ends {
            return match one.ends {
                PairEnds::Code => std::cmp::Ordering::Less,
                PairEnds::Row => std::cmp::Ordering::Greater,
            };
        }
        if (one.ends == PairEnds::Row) && (one.moved.len() != other.moved.len()) {
            return one.moved.len().cmp(&other.moved.len());
        }
        if (one.ends == PairEnds::Code) && (one.file_loop.len() != other.file_loop.len()) {
            return other.file_loop.len().cmp(&one.file_loop.len());
        }
        let one_key: String = format!("{}\u{0000}{}", one.first, one.second);
        let other_key: String = format!("{}\u{0000}{}", other.first, other.second);
        return one_key.cmp(&other_key);
    });
}

/// The pairs of target folders that use each other,
/// with what ends each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pairsOf({ graph, uses, releaseFiles, folderOfFile, loopOfFile });
/// ```
pub fn pairs_of(
    graph: &Graph,
    uses: &[Use],
    release_files: &[String],
    folder_of_file: &BTreeMap<String, String>,
    loop_of_file: &LoopMembers,
) -> Vec<FolderPair> {
    let mut pairs: Vec<FolderPair> = Vec::new();
    for pair in mutual_pairs_of(graph) {
        let both = uses_between(uses, folder_of_file, &pair);
        let first_files: Vec<String> = release_files
            .iter()
            .filter(|file| return folder_of_file.get(*file) == Some(&pair.0))
            .cloned()
            .collect();
        let second_files: Vec<String> = release_files
            .iter()
            .filter(|file| return folder_of_file.get(*file) == Some(&pair.1))
            .cloned()
            .collect();
        let shared: Option<Vec<String>> =
            shared_file_loop(&first_files, &second_files, loop_of_file);
        if let Some(file_loop) = shared {
            pairs.push(FolderPair {
                first: pair.0,
                second: pair.1,
                ends: PairEnds::Code,
                why: PairWhy::LoopBetweenFiles,
                moved: Vec::new(),
                file_loop,
                after_the_move: MoveCounts {
                    first_to_second: both.0.len(),
                    second_to_first: both.1.len(),
                },
                first_to_second: both.0,
                second_to_first: both.1,
            });
            continue;
        }
        let among_pair: Vec<Use> = uses
            .iter()
            .filter(|use_item| {
                let from_first: bool = first_files.contains(&use_item.from);
                let to_first_or_second: bool =
                    first_files.contains(&use_item.to) || second_files.contains(&use_item.to);
                let from_second: bool = second_files.contains(&use_item.from);
                let to_second_or_first: bool =
                    second_files.contains(&use_item.to) || first_files.contains(&use_item.to);
                return (from_first && to_first_or_second) || (from_second && to_second_or_first);
            })
            .cloned()
            .collect();
        let moved: Vec<String> =
            fewest_files_that_end_the_pair(&first_files, &second_files, &among_pair);
        let covers_first: bool =
            !first_files.is_empty() && first_files.iter().all(|file| return moved.contains(file));
        let covers_second: bool = second_files.iter().all(|file| return moved.contains(file));
        if covers_first || covers_second {
            pairs.push(FolderPair {
                first: pair.0,
                second: pair.1,
                ends: PairEnds::Code,
                why: PairWhy::EveryFileOfOneFolder,
                moved: Vec::new(),
                file_loop: Vec::new(),
                after_the_move: MoveCounts {
                    first_to_second: both.0.len(),
                    second_to_first: both.1.len(),
                },
                first_to_second: both.0,
                second_to_first: both.1,
            });
            continue;
        }
        let after_move: MoveCounts =
            uses_after_the_move(&among_pair, &first_files, &second_files, &moved);
        pairs.push(FolderPair {
            first: pair.0,
            second: pair.1,
            ends: PairEnds::Row,
            why: PairWhy::Empty,
            moved,
            file_loop: Vec::new(),
            after_the_move: after_move,
            first_to_second: both.0,
            second_to_first: both.1,
        });
    }
    sort_pairs(&mut pairs);
    return pairs;
}
