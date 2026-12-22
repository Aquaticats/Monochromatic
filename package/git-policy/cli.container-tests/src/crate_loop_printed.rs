//! What:
//!  The printed lines of the loops command:
//!  counts first,
//!  then file loops,
//!  folder loops,
//!  group lines and mutual folder pairs.
//! Why:
//!  A reader plans the untangling from these lines,
//!  so every loop the reading found is printed,
//!  a use is printed at its defining file,
//!  and singular and plural words agree with their counts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-loops-printed.ts
//! ```

/// Import the reading record.
use crate::crate_loop_reading_shapes::{
    FileLoop,
    FolderLoop,
    FolderPair,
    LoopsReading,
    PairEnds,
    PairWhy,
};
/// Import the use and stop records.
use crate::crate_loop_use_shapes::{Unfollowed, Use};

// Up to three example names, with an ellipsis when more exist.
fn first_few(names: &[String]) -> String {
    if names.len() <= 3 {
        return names.join(", ");
    }
    return format!("{}, ...", names[..3].join(", "));
}

// One use as a printed line.
fn use_line(use_item: &Use) -> String {
    return format!(
        "    {} -> {} ({})",
        use_item.from, use_item.to, use_item.item
    );
}

// One unfollowed use as a printed line.
fn unfollowed_line(stop: &Unfollowed) -> String {
    return format!(
        "  {}: {} ({})",
        stop.from,
        stop.written,
        stop.kind.text()
    );
}

// The lines counting what the reading read and could not follow.
fn counted_lines(reading: &LoopsReading) -> Vec<String> {
    let mut kinds: Vec<(String, usize)> = Vec::new();
    for stop in &reading.unfollowed {
        let text: String = stop.kind.text().to_string();
        let mut found: bool = false;
        for (kind, count) in kinds.iter_mut() {
            if *kind == text {
                *count += 1;
                found = true;
                break;
            }
        }
        if !found {
            kinds.push((text, 1));
        }
    }
    let mut lines: Vec<String> = Vec::new();
    lines.push(
        "split:loops: the loops between the files, the target folders and the groups of package/git-policy/cli's sources, each use followed to the file that defines the item it names".to_string(),
    );
    let mut read_line: String = format!(
        "read {} source files: {} the build compiles and {} only a test-gated declaration reaches",
        reading.read.source_files,
        reading.read.release_files,
        reading.read.test_only_files
    );
    if !reading.read.unreached_files.is_empty() {
        read_line.push_str(&format!(
            ", and {} no `mod` declaration reaches",
            reading.read.unreached_files.len()
        ));
    }
    lines.push(read_line);
    lines.push(format!(
        "wrote {} paths and followed {} uses at the file that defines the item; {} paths named only names of the file that writes them, {} named a file no placement covers, and {} a file only tests compile",
        reading.read.paths_written,
        reading.read.uses_followed,
        reading.read.uses_inside_one_file,
        reading.read.uses_naming_an_unplaced_file,
        reading.read.uses_naming_a_test_only_file
    ));
    if reading.unfollowed.is_empty() {
        lines.push("every use was followed to the file that defines the item".to_string());
    } else {
        let mut counted: Vec<String> = Vec::new();
        for (kind, count) in &kinds {
            counted.push(format!("{kind}, {count}"));
        }
        lines.push(format!(
            "could not follow {} uses: {}",
            reading.unfollowed.len(),
            counted.join("; ")
        ));
        for stop in &reading.unfollowed {
            lines.push(unfollowed_line(stop));
        }
    }
    return lines;
}

// The lines naming every loop between files.
fn file_loop_lines(reading: &LoopsReading) -> Vec<String> {
    let mut held: Vec<String> = Vec::new();
    for loop_record in &reading.file_loops {
        for file in &loop_record.files {
            if !held.contains(file) {
                held.push(file.clone());
            }
        }
    }
    let mut lines: Vec<String> = Vec::new();
    lines.push(format!(
        "loops between files: {} of two or more, holding {} of the {} release files",
        reading.file_loops.len(),
        held.len(),
        reading.read.release_files
    ));
    for (at, loop_record) in reading.file_loops.iter().enumerate() {
        lines.push(format!(
            "  file loop {}: {} files and {} uses; {}",
            at + 1,
            loop_record.size,
            loop_record.uses_inside,
            first_few(&loop_record.files)
        ));
    }
    return lines;
}

// The lines naming every loop between target folders.
fn folder_loop_lines(reading: &LoopsReading) -> Vec<String> {
    let mut held: Vec<String> = Vec::new();
    for loop_record in &reading.folder_loops {
        for folder in &loop_record.folders {
            if !held.contains(folder) {
                held.push(folder.clone());
            }
        }
    }
    let mut lines: Vec<String> = Vec::new();
    lines.push(format!(
        "loops between target folders: {} of two or more, holding {} of the {} folders the placement data gives the release files",
        reading.folder_loops.len(),
        held.len(),
        reading.read.target_folders
    ));
    for (at, loop_record) in reading.folder_loops.iter().enumerate() {
        lines.push(format!(
            "  folder loop {}: {} folders of {}; {}",
            at + 1,
            loop_record.size,
            loop_record.crates.join(", "),
            first_few(&loop_record.folders)
        ));
    }
    return lines;
}

// The lines about the group level.
fn group_lines(reading: &LoopsReading) -> Vec<String> {
    if !reading.groups.stands {
        return vec![format!(
            "loops between groups: the group data does not stand at {}, so this reading prints the loops between files and between target folders and no group level",
            reading.groups.file
        )];
    }
    let mut lines: Vec<String> = Vec::new();
    lines.push(format!(
        "loops between groups: {} of two or more, read from {}; {} folders of the graph are in no group of that data",
        reading.group_loops.len(),
        reading.groups.file,
        reading.groups.ungrouped_folders.len()
    ));
    for (at, loop_record) in reading.group_loops.iter().enumerate() {
        lines.push(format!(
            "  group loop {}: {} groups; {}",
            at + 1,
            loop_record.size,
            first_few(&loop_record.groups)
        ));
    }
    return lines;
}

// A count of uses with the verb that agrees with it.
fn uses_running(count: usize) -> String {
    if count == 1 {
        return "1 use runs".to_string();
    }
    return format!("{count} uses run");
}

// The lines of one mutual pair of target folders.
fn pair_lines(pair: &FolderPair, at: usize, total: usize) -> Vec<String> {
    let ending: String = match pair.ends {
        PairEnds::Code => match pair.why {
            PairWhy::LoopBetweenFiles => format!(
                "CODE ends it: {} files stand in one loop between files, {}",
                pair.file_loop.len(),
                first_few(&pair.file_loop)
            ),
            _ => format!(
                "CODE ends it: no set of files ends it without moving every file of one folder, which is no placement row ({} uses run each way)",
                pair.first_to_second.len()
            ),
        },
        PairEnds::Row => {
            let moved_count: usize = pair.moved.len();
            let file_word: &str = if moved_count == 1 { "file" } else { "files" };
            let moves_word: &str = if moved_count == 1 { "moves" } else { "move" };
            let named: String = if moved_count == 0 {
                "none named".to_string()
            } else {
                first_few(&pair.moved)
            };
            format!(
                "ROW ends it: {moved_count} {file_word} {moves_word} to the other folder of the pair, {named}, and after the move {} {} -> {} and {} {} -> {}",
                uses_running(pair.after_the_move.first_to_second),
                pair.first,
                pair.second,
                uses_running(pair.after_the_move.second_to_first),
                pair.second,
                pair.first
            )
        }
    };
    let mut lines: Vec<String> = Vec::new();
    lines.push(format!(
        "folder pair {} of {}: {} and {}: {}",
        at + 1,
        total,
        pair.first,
        pair.second,
        ending
    ));
    let use_word_first: &str = if pair.first_to_second.len() == 1 { "use" } else { "uses" };
    lines.push(format!(
        "  {} -> {}: {} {use_word_first}",
        pair.first,
        pair.second,
        pair.first_to_second.len()
    ));
    for use_item in &pair.first_to_second {
        lines.push(use_line(use_item));
    }
    let use_word_second: &str = if pair.second_to_first.len() == 1 { "use" } else { "uses" };
    lines.push(format!(
        "  {} -> {}: {} {use_word_second}",
        pair.second,
        pair.first,
        pair.second_to_first.len()
    ));
    for use_item in &pair.second_to_first {
        lines.push(use_line(use_item));
    }
    return lines;
}

// The lines of every mutual pair of target folders.
fn pair_section_lines(reading: &LoopsReading) -> Vec<String> {
    let by_code: usize = reading
        .pairs
        .iter()
        .filter(|pair| return pair.ends == PairEnds::Code)
        .count();
    let by_a_loop: usize = reading
        .pairs
        .iter()
        .filter(|pair| {
            return pair.ends == PairEnds::Code && pair.why == PairWhy::LoopBetweenFiles;
        })
        .count();
    let total: usize = reading.pairs.len();
    let mut lines: Vec<String> = Vec::new();
    lines.push(format!(
        "pairs of target folders that use each other: {total}; CODE ends {by_code} ({by_a_loop} by a loop between files and {} because no set of files ends it without moving every file of one folder), ROW ends {}",
        by_code - by_a_loop,
        total - by_code
    ));
    for (at, pair) in reading.pairs.iter().enumerate() {
        lines.extend(pair_lines(pair, at, total));
    }
    return lines;
}

// Keep the type names reachable for callers of the shapes.
const _LOOP_TYPES: (fn(&FileLoop), fn(&FolderLoop)) = (|_| {}, |_| {});

/// Every line the command prints,
/// in the order a reader takes them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// linesOf({ reading });
/// ```
pub fn lines_of(reading: &LoopsReading) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    lines.extend(counted_lines(reading));
    lines.extend(file_loop_lines(reading));
    lines.extend(folder_loop_lines(reading));
    lines.extend(group_lines(reading));
    lines.extend(pair_section_lines(reading));
    if reading.unplaced.is_empty() {
        lines.push("every release file has a placement row".to_string());
    } else {
        lines.push(format!(
            "no placement covers {} release files: {}",
            reading.unplaced.len(),
            first_few(&reading.unplaced)
        ));
    }
    return lines;
}
