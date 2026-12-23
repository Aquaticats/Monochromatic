//! What:
//!  The files one folder leaves for its target folders,
//!  read from the placements and the rows that decide which of them go.
//! Why:
//!  A file move reads each file's row where the file stands now,
//!  so a row that changed since a folder's move carries the file again,
//!  while a file already standing where its row names moves nowhere.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-the-files-a-folder-leaves.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { filesLeavingWith, readFilesLeaving } from './native-source-folder-move-the-files-a-folder-leaves.ts';
//! ```

/// Import the placement records and answer the writer reads.
use crate::source_placement::FilePlacement;
/// What:
///  `PlacementAnswer` is every placement one read answered,
///  with the files refused and the split indexes.
///  Its sibling `PlacementData` is the planning rows the placements came from.
/// Why:
///  the leaving reader returns one answer with the files that leave it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer: PlacementAnswer = placeSourceFiles({ ... });
/// ```
use crate::source_placement::PlacementAnswer;
/// What:
///  `PlacementData` is the plan's placement data as the placement step holds it.
///  Its sibling `PlacementRow` is one row of that data.
/// Why:
///  the leaving reader takes the rows already loaded instead of re-reading them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const data: PlacementData = readPlacementData({ path });
/// ```
use crate::source_placement::PlacementData;
/// What:
///  `PlacementRow` is one placement row:
///  crate,
///  module,
///  target folder and rules.
///  Its sibling `PlacementData` is the whole plan's rows.
/// Why:
///  the leaving reader matches each file's row to the folder it stands in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const row: PlacementRow = data.rows[0];
/// ```
use crate::source_placement::PlacementRow;
/// What:
///  `RefusedFile` is one file the data places nothing for,
///  with its refusal sentence.
///  Its sibling `SourceFile` is one file the walk read whether placed or not.
/// Why:
///  the leaving reader carries each refused file into its answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refused: RefusedFile = { path, message };
/// ```
use crate::source_placement::RefusedFile;
/// What:
///  `SourceFile` is one Rust source file of a source folder,
///  with its path,
///  text and declared modules.
///  Its sibling `FilePlacement` is where the rules send that file.
/// Why:
///  the leaving reader walks the folder's source files to decide which leave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const file: SourceFile = tree.files[0];
/// ```
use crate::source_placement::SourceFile;
/// Import the boundary traits and the layout facts.
use crate::source_move_model_boundaries::MoveTargetChecks;
/// What:
///  `ReadsTheSourceLayout` is the seam that reads a crate's source layout,
///  and `SourceLayoutFacts` is the three facts it answers.
///  Their sibling `MoveTargetChecks` is the collision seam the placement read calls.
/// Why:
///  the leaving reader loads the layout once and checks file targets before placing them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const layout = await readSourceLayout({ crateRoot, dataPath, liftsPath });
/// ```
use crate::source_move_model_boundaries::ReadsTheSourceLayout;
/// What:
///  `SourceLayoutFacts` is the three layout facts the mover's readers share:
///  the program crate's name,
///  source folder and edition.
///  Its sibling `ReadsTheSourceLayout` is the seam that reads those facts.
/// Why:
///  the leaving reader passes those facts to the placement step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const layout: SourceLayoutFacts = { programCrate, sourceFolder, edition };
/// ```
use crate::source_move_model_boundaries::SourceLayoutFacts;
/// Import the mover's refusal and shared error types.
use crate::source_move_model_error::SourceFolderMoveRefusalError;
/// What:
///  `SourceMoveError` is the one error shape this group's readers return,
///  carrying each underlying class's name and sentence.
///  Its sibling `SourceFolderMoveRefusalError` is the mover's own refusal class.
/// Why:
///  the leaving reader returns this error when a file's placement or read refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new SourceFolderMoveRefusalError(message);
/// ```
use crate::source_move_model_error::SourceMoveError;
/// Import the leaving answer and helpers this module answers with.
use crate::source_move_model_files_a_folder_keeps::FilesLeavingAnswer;
/// What:
///  `SidecarsInput` is what the sidecar-chain walk is given:
///  the folder's files,
///  the moved file and the followed set.
///  Its sibling `the_sidecars_that_follow` walks those sidecars.
/// Why:
///  the leaving reader puts every sidecar of a leaving file in the leaving list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sidecars = theSidecarsThatFollow({ files, subject });
/// ```
use crate::source_move_model_files_a_folder_keeps::SidecarsInput;
/// What:
///  `TheFilesLeaving` is which files leave one folder,
///  with every file that stays beside them.
///  Its sibling `TheFilesKept` is the answer of a folder that keeps some files standing.
/// Why:
///  the leaving reader returns its leaving files in this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const leaving: TheFilesLeaving = { sources, theFolderGoes };
/// ```
use crate::source_move_model_files_a_folder_keeps::TheFilesLeaving;
/// What:
///  `staying_placement` places one staying file at the path it already stands at.
///  Its sibling `the_sidecars_that_follow` walks the sidecars of one file instead.
/// Why:
///  a file that stays behind still needs its placement for the paths rewritten beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const placement = stayingPlacement({ file, ... });
/// ```
use crate::source_move_model_files_a_folder_keeps::staying_placement;
/// What:
///  `the_sidecars_that_follow` lists every sidecar that follows one file,
///  and every sidecar that follows those in turn.
///  Its sibling `staying_placement` places a staying file rather than a companion.
/// Why:
///  a sidecar file follows its subject out of the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sidecars = theSidecarsThatFollow({ files, subject });
/// ```
use crate::source_move_model_files_a_folder_keeps::the_sidecars_that_follow;
/// What:
///  `last_segment` is the final slash-separated segment of one path.
///  Its sibling `dirname_of` is the folder part of that path instead.
/// Why:
///  the leaving reader matches sidecar names by their last segment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const name = path.slice(path.lastIndexOf('/') + 1);
/// ```
use crate::source_move_model_path_of_each_move::last_segment;
/// Import the placement phase that reads the source folder and its rows.
use crate::source_move_model_reading_the_placement::refuse_rows_that_place_nothing;
/// What:
///  `PlaceSourceFilesInput` is what placing every file of one source folder is given,
///  and `place_source_files` places them by the data and the rules.
///  Their sibling `refuse_rows_that_place_nothing` refuses rows for files that do not stand there.
/// Why:
///  the leaving reader places the folder's files with that one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = placeSourceFiles({ ... });
/// ```
use crate::source_placement_placing_a_folders_files::PlaceSourceFilesInput;
/// What:
///  `place_source_files` places every file of one source folder by the data and the rules.
///  Its sibling `place_source_files` takes its inputs in the record above.
/// Why:
///  the leaving reader takes the placement answer that call produces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = placeSourceFiles({ ... });
/// ```
use crate::source_placement_placing_a_folders_files::place_source_files;
/// What:
///  `read_every_decided_row` reads every decided row of the tree from every JSON file of the decided folder.
///  Its sibling `read_placement_data` reads the proposed rows instead.
/// Why:
///  a leaving file's target may already be decided by a decided row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const decided = await readEveryDecidedRow({ folder: decidedPath });
/// ```
use crate::source_placement_reading_the_decided_rows::read_every_decided_row;
/// What:
///  `read_group_record` reads the group record of the path a caller names.
///  Its sibling `read_placement_data` reads the planning rows instead.
/// Why:
///  the leaving reader loads the group record once before placing files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = JSON.parse(await readText({ path: groupPath }));
/// ```
use crate::source_placement_reading_the_group_record::read_group_record;
/// What:
///  `read_placement_data` reads the planning data's `after_the_reformat` section from a JSON file.
///  Its sibling `read_every_decided_row` reads the decided rows instead.
/// Why:
///  the leaving reader reads the placement rows before asking the rules about each file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const data = await readPlacementData({ path: dataPath });
/// ```
use crate::source_placement_reading_the_planning_data::read_placement_data;
/// What:
///  `read_source_files` reads the files of one source folder with their text and path declarations.
///  Its sibling `source_tree_files` only lists the files without reading them.
/// Why:
///  the leaving reader passes the folder's files to the placement step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const files = await readSourceFiles({ crateRoot, folder });
/// ```
use crate::source_placement_reading_the_source_tree::read_source_files;
/// What:
///  `dirname_of` is the directory part of one forward-slash path.
///  Its sibling `last_segment` is the file name part instead.
/// Why:
///  the leaving reader names the folder path each placed file stands under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = dirname(path);
/// ```
use crate::source_placement_reading_where_a_file_stands::dirname_of;
/// Import the group record and Node path joining.
use crate::source_placement_group_record::TheGroupOfEachTargetFolder;
/// What:
///  `node_join` joins path parts with Node's POSIX `path.join` rules.
///  Its sibling `node_relative` spells one path relative to another instead.
/// Why:
///  the leaving reader joins the crate root and source folder into the folder path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(crateRoot, 'src', folder);
/// ```
use crate::source_move_model_node_paths::node_join;
/// Import sorted sets for leaving paths.
use std::collections::BTreeSet;
/// Import paths for the crate root and data files.
use std::path::Path;

/// The inputs of the leaving reader that reads every file from disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadFilesLeavingInput = { crateRoot; folder; files?; dataPath; decidedPath; liftsPath?; groupPath? };
/// ```
pub struct ReadFilesLeavingInput<'a> {
    /// The crate's root.
    pub crate_root: &'a str,
    /// The folder's own path under `src/`.
    pub folder: &'a str,
    /// The files named by a caller,
    /// when it names some.
    pub files: Option<&'a [String]>,
    /// The planning data's file.
    pub data_path: &'a str,
    /// The folder of decided rows.
    pub decided_path: &'a str,
    /// The libraries file,
    /// when the caller names one.
    pub lifts_path: Option<&'a str>,
    /// The group record file,
    /// when the caller names one.
    pub group_path: Option<&'a str>,
}

/// The inputs of the leaving reader from rows the caller already read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FilesLeavingWithInput = { crateRoot; folder; files?; layout; group; data; decided };
/// ```
pub struct FilesLeavingWithInput<'a> {
    /// The crate's root.
    pub crate_root: &'a str,
    /// The folder's own path under `src/`.
    pub folder: &'a str,
    /// The files named by a caller,
    /// when it names some.
    pub files: Option<&'a [String]>,
    /// The crate's source layout.
    pub layout: &'a dyn SourceLayoutFacts,
    /// The shelf each target folder stands under.
    pub group: &'a TheGroupOfEachTargetFolder,
    /// The planning data.
    pub data: &'a PlacementData,
    /// Every decided row of the placement records.
    pub decided: &'a std::collections::BTreeMap<String, PlacementRow>,
}

/// What:
///  Places the files one folder leaves,
///  reading every file's row where it stands.
/// Why:
///  The CLI's file-keyed mover reads the data,
///  layout and group once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readFilesLeaving(input: ReadFilesLeavingInput): Promise<FilesLeavingAnswer>
/// ```
pub fn read_files_leaving(
    input: &ReadFilesLeavingInput<'_>,
    layout_reader: &dyn ReadsTheSourceLayout,
    target_checks: &dyn MoveTargetChecks,
) -> Result<FilesLeavingAnswer, SourceMoveError> {
    // The default libraries file beside the crate's placement rows.
    let default_lifts: String = node_join(&[
        input.crate_root,
        "layout-placement",
        "the-libraries-the-split-lifts.json",
    ]);
    let lifts_path: &str = match input.lifts_path {
        Some(named) => named,
        None => default_lifts.as_str(),
    };
    // The crate's source layout, read from its manifest and libraries file.
    let layout: crate::source_move_model_boundaries::SourceLayoutRecord = layout_reader
        .read_source_layout(
            Path::new(input.crate_root),
            Path::new(input.data_path),
            Path::new(lifts_path),
        )?;
    // The default group file beside the crate's placement rows.
    let default_group: String = node_join(&[
        input.crate_root,
        "layout-placement",
        "the-group-of-each-target-folder.json",
    ]);
    let group_path: String = match input.group_path {
        Some(named) => named.to_string(),
        None => default_group,
    };
    // The group record the placement path rules read.
    let group: TheGroupOfEachTargetFolder = read_group_record(Path::new(group_path.as_str()))?;
    // The planning data the reader places every file by.
    let data: PlacementData = read_placement_data(Path::new(input.data_path))?;
    // Every decided row of the placement records.
    let decided: std::collections::BTreeMap<String, PlacementRow> =
        read_every_decided_row(Path::new(input.decided_path))?;
    return files_leaving_with(
        &FilesLeavingWithInput {
            crate_root: input.crate_root,
            folder: input.folder,
            files: input.files,
            layout: &layout,
            group: &group,
            data: &data,
            decided: &decided,
        },
        target_checks,
    );
}

/// What:
///  Places the files one folder leaves,
///  from rows a caller already read.
/// Why:
///  A sweep reads the data file once and keeps each file's row where it stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function filesLeavingWith(input: FilesLeavingWithInput): Promise<FilesLeavingAnswer>
/// ```
pub fn files_leaving_with(
    input: &FilesLeavingWithInput<'_>,
    target_checks: &dyn MoveTargetChecks,
) -> Result<FilesLeavingAnswer, SourceMoveError> {
    // The folder's files, the declarations it found, and the rows that place them.
    let read = read_source_files(Path::new(input.crate_root), input.folder)?;
    refuse_rows_that_place_nothing(input.crate_root, input.data, input.layout.source_folder())?;
    // Every file of the folder as the data places it.
    let placed: PlacementAnswer = place_source_files(&PlaceSourceFilesInput {
        program_crate: input.layout.program_crate(),
        source_folder: input.layout.source_folder(),
        data: input.data,
        decided: input.decided,
        folder: input.folder,
        files: read.files.as_slice(),
        declarations: &read.declarations,
        group: input.group,
    })?;
    // The refusal an index the move retires still owes a child folder.
    let standing: String = target_checks
        .retired_index_whose_child_still_stands(Path::new(input.crate_root), &placed)?;
    if !standing.is_empty() {
        return Err(SourceFolderMoveRefusalError::new(standing).into());
    }
    // Every file of the folder whose own row sends it elsewhere.
    let sent_elsewhere: Vec<String> = sent_elsewhere(input.folder, &read.files, &placed);
    // The files the move takes out of the folder.
    let leaving_paths: BTreeSet<String> = match input.files {
        None => sent_elsewhere.into_iter().collect(),
        Some(named) => named_leaving_paths(
            input.crate_root,
            named,
            read.files.as_slice(),
        )?,
    };
    // The folder's own index, when the folder holds one.
    let index_path: String = format!("{}/mod.rs", input.folder);
    let index_file: Option<&SourceFile> = read
        .files
        .iter()
        .find(|file| return file.path == index_path);
    // Whether every file of the folder but its index leaves.
    let the_folder_goes: bool = match index_file {
        Some(index) => read
            .files
            .iter()
            .all(|file| return file.path == index.path || leaving_paths.contains(&file.path)),
        None => false,
    };
    if the_folder_goes
        && !placed
            .placements
            .iter()
            .any(|placement| return Some(&placement.source) == index_file.map(|file| return &file.path))
    {
        return Err(SourceFolderMoveRefusalError::new(format!(
            "every file of '{}' would leave it, and the folder's own index is one the data splits across target folders: a folder whose index splits is moved as a folder",
            input.folder
        ))
        .into());
    }
    // The placements the move writes: leaving files and a going folder's index.
    let leaving: Vec<FilePlacement> = placed
        .placements
        .iter()
        .filter(|placement| {
            if leaving_paths.contains(&placement.source) {
                return true;
            }
            return the_folder_goes
                && index_file.is_some_and(|index| return placement.source == index.path);
        })
        .cloned()
        .collect();
    // Every file of the folder placed where it stands after the move.
    let every_placement: Vec<FilePlacement> = placed
        .placements
        .iter()
        .map(|placement| {
            if leaving.iter().any(|one| return one.source == placement.source) {
                return placement.clone();
            }
            let file_opt: Option<&SourceFile> = read
                .files
                .iter()
                .find(|file| return file.path == placement.source);
            return match file_opt {
                Some(file) => staying_placement(
                    file,
                    input.layout.source_folder(),
                    input.layout.program_crate(),
                ),
                None => placement.clone(),
            };
        })
        .collect();
    // The files the move places that the folder's reading refused.
    let refused: Vec<RefusedFile> = placed
        .refused
        .iter()
        .filter(|one| return leaving_paths.contains(&one.source))
        .cloned()
        .collect();
    // The target folders the leaving files go to, in code unit order.
    let mut target_folders: Vec<String> = Vec::new();
    for placement in &leaving {
        if !target_folders.contains(&placement.target_folder) {
            target_folders.push(placement.target_folder.clone());
        }
    }
    crate::sidecar_locks_collation::sort_code_units(target_folders.as_mut_slice());
    // What placing the files that leave answers.
    let answer: PlacementAnswer = PlacementAnswer {
        placements: leaving.clone(),
        refused: refused.clone(),
        target_folders,
        split_indexes: Vec::new(),
        removed_indexes: Vec::new(),
        retired_index_top_docs: Vec::new(),
        reported_target_folders: Vec::new(),
    };
    if refused.is_empty() {
        target_checks.refuse_collisions(Path::new(input.crate_root), &answer)?;
    }
    // Each leaving file's source path and module name.
    let mut sources: Vec<String> = Vec::new();
    let mut modules: Vec<String> = Vec::new();
    for placement in &leaving {
        sources.push(placement.source.clone());
        modules.push(placement.module.clone());
    }
    return Ok(FilesLeavingAnswer {
        answer,
        leaving: TheFilesLeaving {
            folder: input.folder.to_string(),
            folder_name: last_segment(input.folder),
            sources,
            modules,
            the_folder_goes,
            every_placement,
        },
    });
}

/// The files of one folder whose own row sends them to another folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// read.files.filter(...).map(file => file.path);
/// ```
fn sent_elsewhere(
    folder: &str,
    files: &[SourceFile],
    placed: &PlacementAnswer,
) -> Vec<String> {
    // Each file sent elsewhere by its own placement row.
    let mut sent: Vec<String> = Vec::new();
    let index_path: String = format!("{folder}/mod.rs");
    for file in files {
        if file.path == index_path || dirname_of(file.path.as_str()) != folder {
            continue;
        }
        let own: Option<&FilePlacement> = placed
            .placements
            .iter()
            .find(|placement| return placement.source == file.path);
        if let Some(found) = own
            && found.source != found.target
        {
            sent.push(file.path.clone());
        }
    }
    return sent;
}

/// The leaving paths a caller's named files resolve to,
/// with their sidecars.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// files.flatMap(path => { const subject = read.files.find(...); if (!subject) throw ...; return [subject.path, ...theSidecarsThatFollow({ files, subject })]; });
/// ```
fn named_leaving_paths(
    crate_root: &str,
    named: &[String],
    files: &[SourceFile],
) -> Result<BTreeSet<String>, SourceMoveError> {
    // Every leaving path named directly or reached as a sidecar.
    let mut leaving: BTreeSet<String> = BTreeSet::new();
    let empty_followed: BTreeSet<String> = BTreeSet::new();
    for path in named {
        let subject_opt: Option<&SourceFile> = files.iter().find(|file| return &file.path == path);
        let subject: &SourceFile = match subject_opt {
            Some(found) => found,
            None => {
                // The absolute path the refusal names.
                let absolute: String = node_join(&[crate_root, "src", path.as_str()]);
                return Err(SourceFolderMoveRefusalError::new(format!(
                    "the source file '{path}' is not in this crate: '{absolute}' holds nothing"
                ))
                .into());
            }
        };
        leaving.insert(subject.path.clone());
        let sidecars: Vec<String> = the_sidecars_that_follow(&SidecarsInput {
            files,
            subject,
            followed: &empty_followed,
        });
        for sidecar in sidecars {
            leaving.insert(sidecar);
        }
    }
    return Ok(leaving);
}
