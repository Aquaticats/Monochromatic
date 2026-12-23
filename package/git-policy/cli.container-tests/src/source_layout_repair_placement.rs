//! What:
//!  The tree and planning facts one repair placement reading stands on:
//!  the crate's sources,
//!  the planning rows,
//!  the decided rows,
//!  the group record
//!  and the program crate's name and source root.
//! Why:
//!  The repair library's test files and the files named by a placing both need
//!  the same walk and the same one placement rule.
//!  Captured from `package/git-policy/cli/bin/the-crate-split-rounds-left-placement-data.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const data = await placementDataOf({ root }); const placements = placementsIn({ data, tree });
//! ```

/// Import ordered maps for source grouping and texts.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the placement data records and errors.
use crate::source_placement::{
    OneFilesPlacement,
    PlacementRow,
    SourceFile,
};
/// Import the planning data reader.
use crate::source_placement_reading_the_planning_data::read_placement_data;
/// Import the decided row reader.
use crate::source_placement_reading_the_decided_rows::read_every_decided_row;
/// Import the group record reader.
use crate::source_placement_reading_the_group_record::read_group_record;
/// Import the group record type.
use crate::source_placement_group_record::TheGroupOfEachTargetFolder;
/// Import the source file helpers.
use crate::source_placement_the_names_of_a_file::{
    is_sidecar,
    module_of_file,
};
/// Import the one-file placement rule.
use crate::source_placement_one_files_placement::{
    OneFilePlacementInput,
    placement_row_of_one_file,
};
/// Import path declarations.
use crate::source_placement_reading_the_source_tree::{
    path_declarations_in,
    the_last_declarer_of_each_name,
};
/// Import the manifest test-target roots.
use crate::source_placement_reading_the_crates_manifest::test_target_roots_of;
/// Import shared placement inputs.
use crate::source_placement::PlacementInputs;
/// Import the crate source walk.
use crate::source_layout_source_tree::source_tree_files;
/// Import the source layout reader.
use crate::source_layout::read_source_layout;
/// Import Node's relative path calculation.
use crate::source_layout_node_paths::relative_posix;
/// Import the repair layout failure.
use crate::source_layout_repair_error::RepairLayoutError;

/// What:
///  `PACKAGE_FOLDER` is the program crate's folder relative to the repository root.
///  Its sibling typing the folder at each join would let the walk and the manifest read different places.
/// Why:
///  the crate source walk starts from that folder's `src` directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PACKAGE_FOLDER = 'package/git-policy/cli';
/// ```
const PACKAGE_FOLDER: &str = "package/git-policy/cli";
/// What:
///  `PLACEMENT_DATA_FILE` is the planning data file's path relative to the repository root.
///  Its sibling a path relative to the crate would move with the crate folder.
/// Why:
///  the repair reader reads the planning rows out of that file under the repository root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLACEMENT_DATA_FILE = 'doc/planning/cli-git-source-layout-groups.json';
/// ```
const PLACEMENT_DATA_FILE: &str = "doc/planning/cli-git-source-layout-groups.json";
/// What:
///  `LIFTED_LIBRARIES_FILE` is the lifts decision file's path relative to the repository root.
///  Its sibling the placement data file holds the rows rather than the lifted crate names.
/// Why:
///  this reader takes the lifted crate names from that decision file under the repository root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIFTED_LIBRARIES_FILE = 'package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json';
/// ```
const LIFTED_LIBRARIES_FILE: &str = "package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json";
/// What:
///  `DECIDED_FOLDER` is the folder of decided rows relative to the repository root.
///  Its sibling the planning data file holds the proposed rows instead.
/// Why:
///  the reader reads every decided row out of that folder under the repository root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DECIDED_FOLDER = 'package/git-policy/cli/layout-placement/decided';
/// ```
const DECIDED_FOLDER: &str = "package/git-policy/cli/layout-placement/decided";
/// What:
///  `GROUP_FILE` is the group record file's path relative to the repository root.
///  Its sibling the decided rows folder holds one file per decided row rather than the group record.
/// Why:
///  the reader reads the group of each target folder out of that file under the repository root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GROUP_FILE = 'package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json';
/// ```
const GROUP_FILE: &str = "package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json";

/// What:
///  The Rust sources of the program crate and their texts.
/// Why:
///  Every repair placement reading walks the crate once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CrateSources = { files: string[]; sources: string[]; texts: Map<string, string> };
/// ```
#[derive(Debug, Clone, Default)]
pub struct RepairCrateSources {
    /// All files under the crate's `src`,
    /// in code-unit order and with links not followed.
    pub files: Vec<String>,
    /// The Rust sources among `files`,
    /// the files a repair reads for moved names.
    pub sources: Vec<String>,
    /// Each source's whole text,
    /// keyed by the file's absolute path so one lookup gives the text beside it.
    pub texts: BTreeMap<String, String>,
}

/// What:
///  `folder_of` answers the folder one file stands in,
///  as its path under `src`.
/// Why:
///  the placement rule keys each folder's own files by that path,
///  and a file at the crate's root has no folder to give.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pathUnderSource.includes('/') ? pathUnderSource.slice(0, pathUnderSource.lastIndexOf('/')) : '';
/// ```
fn folder_of(path_under_source: &str) -> String {
    return match path_under_source.rfind('/') {
        Some(at) => path_under_source[..at].to_string(),
        None => String::new(),
    };
}

/// What:
///  Read the program crate's sources,
///  once.
/// Why:
///  The placement tree and every file's declared-by list share one walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readCrateSources({ root });
/// ```
pub fn read_repair_crate_sources(root: &Path) -> Result<RepairCrateSources, RepairLayoutError> {
    let source_root: PathBuf = root.join(PACKAGE_FOLDER).join("src");
    let walked = source_tree_files(&source_root).map_err(|error| {
        return RepairLayoutError::Io {
            path: source_root.to_string_lossy().into_owned(),
            reason: error.to_string(),
        };
    })?;
    let mut files: Vec<String> = Vec::new();
    for path in walked {
        files.push(path.to_string_lossy().into_owned());
    }
    let mut sources: Vec<String> = Vec::new();
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    for file in &files {
        if !file.ends_with(".rs") {
            continue;
        }
        let text: String = std::fs::read_to_string(file).map_err(|error| {
            return RepairLayoutError::Io {
                path: file.clone(),
                reason: error.to_string(),
            };
        })?;
        sources.push(file.clone());
        let _ = texts.insert(file.clone(), text);
    }
    return Ok(RepairCrateSources {
        files,
        sources,
        texts,
    });
}

/// What:
///  The facts one repair placement reading needs,
///  read from one repository root.
/// Why:
///  Files and placings share the same walk,
///  rows and one placement rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// placementDataOf({ root }) + placementTreeOf({ sources, sourceRoot }) + placementsIn(...);
/// ```
#[derive(Debug, Clone)]
pub struct RepairPlacement {
    /// The crate's sources,
    /// read once for the whole tree walk.
    pub crate_sources: RepairCrateSources,
    /// The source folder's absolute path,
    /// which every path under `src` is read against.
    pub source_root: PathBuf,
    /// The planning data the placement rule reads its rows from.
    pub data: crate::source_placement::PlacementData,
    /// Every decided row,
    /// keyed by the file it decides.
    pub decided: BTreeMap<String, PlacementRow>,
    /// The group record,
    /// or none when the tree holds no such file.
    pub group: Option<TheGroupOfEachTargetFolder>,
    /// The program crate's name,
    /// which decides whether a moved file names it as its own crate.
    pub program_crate: String,
    /// The source root's path under `src`,
    /// empty when the root is `src` itself.
    pub source_folder: String,
    /// Every source file,
    /// in walk order.
    pub files: Vec<SourceFile>,
    /// Each folder's own files,
    /// keyed by the folder's path under `src`.
    pub files_by_folder: BTreeMap<String, Vec<SourceFile>>,
    /// The last file declaring each `#[path]` name,
    /// which decides where that name resolves to.
    pub declarations: BTreeMap<String, String>,
}

/// What:
///  `impl RepairPlacement` lets a caller ask the placement rule for one file's row.
/// Why:
///  the test file filter and the named-file placing ask the same rule of the same reading,
///  so the rule is a method on the reading they share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RepairPlacement { rowOf(file) { ... } }
/// ```
impl RepairPlacement {
    /// What:
    ///  One file's placement row,
    ///  when the rules place it as a row.
    /// Why:
    ///  Both the test file filter and the named-file placing ask one rule.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// placements.rowOf(under).row;
    /// ```
    pub fn row_of(&self, file: &SourceFile) -> Result<Option<PlacementRow>, RepairLayoutError> {
        let folder: String = folder_of(file.path.as_str());
        let folder_files: &[SourceFile] = match self.files_by_folder.get(&folder) {
            Some(found) => found.as_slice(),
            None => &[],
        };
        let inputs = PlacementInputs {
            data: &self.data,
            decided: &self.decided,
            group: self.group.as_ref(),
            program_crate: self.program_crate.as_str(),
            source_folder: self.source_folder.as_str(),
        };
        let answer = placement_row_of_one_file(&OneFilePlacementInput {
            inputs,
            folder: folder.as_str(),
            files: folder_files,
            declarations: &self.declarations,
            file,
            chain: None,
            own: None,
            place_the_subject: None,
        })
        .map_err(|error| return RepairLayoutError::Message(error.message().to_string()))?;
        return match answer {
            OneFilesPlacement::Row(row_answer) => Ok(Some(row_answer.row)),
            _ => Ok(None),
        };
    }
}

/// What:
///  Read every placement fact and source file of one repository root.
/// Why:
///  One constructor keeps the repair readers from carrying two walks or rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// placementDataOf({ root });
/// ```
pub fn repair_placement_of(root: &Path) -> Result<RepairPlacement, RepairLayoutError> {
    let crate_root: PathBuf = root.join(PACKAGE_FOLDER);
    let data_path: PathBuf = root.join(PLACEMENT_DATA_FILE);
    let lifts_path: PathBuf = root.join(LIFTED_LIBRARIES_FILE);
    let decided_path: PathBuf = root.join(DECIDED_FOLDER);
    let group_path: PathBuf = root.join(GROUP_FILE);
    let crate_sources: RepairCrateSources = read_repair_crate_sources(root)?;
    let data = read_placement_data(&data_path)?;
    let decided = read_every_decided_row(&decided_path)?;
    let group: Option<TheGroupOfEachTargetFolder> = if group_path.is_file() {
        Some(read_group_record(&group_path).map_err(RepairLayoutError::GroupRecord)?)
    } else {
        None
    };
    // The program crate's name and source root, with the fixture fallback.
    let (program_crate, source_folder): (String, String) = if crate_root.join("Cargo.toml").is_file() {
        let layout = read_source_layout(&crate_root, &data_path, &lifts_path)?;
        (layout.program_crate, layout.source_folder)
    } else {
        ("cli".to_string(), String::new())
    };
    let test_targets: BTreeSet<String> = test_target_roots_of(&crate_root)
        .map_err(|reason| return RepairLayoutError::Message(reason))?;
    let source_root: PathBuf = crate_root.join("src");
    let source_root_text: String = source_root.to_string_lossy().into_owned();
    // Every source's path under `src` and text, for the declaration reader.
    let mut for_declarations: Vec<(String, String)> = Vec::new();
    for source in &crate_sources.sources {
        let under: String = relative_posix(source_root_text.as_str(), source.as_str());
        let text: String = crate_sources
            .texts
            .get(source)
            .cloned()
            .unwrap_or_default();
        for_declarations.push((under, text));
    }
    let declarers = path_declarations_in(&for_declarations);
    let declarations = the_last_declarer_of_each_name(&declarers);
    // Every source file in walk order and each folder's own files.
    let mut files: Vec<SourceFile> = Vec::new();
    let mut files_by_folder: BTreeMap<String, Vec<SourceFile>> = BTreeMap::new();
    for source in &crate_sources.sources {
        let under: String = relative_posix(source_root_text.as_str(), source.as_str());
        let module: String = module_of_file(under.as_str());
        let text: String = crate_sources
            .texts
            .get(source)
            .cloned()
            .unwrap_or_default();
        let declared_by: Vec<String> = declarers
            .get(&format!("{module}.rs"))
            .cloned()
            .unwrap_or_default();
        let one: SourceFile = SourceFile {
            path: under.clone(),
            module,
            text,
            sidecar: is_sidecar(under.as_str()),
            test_target: test_targets.contains(&under),
            declared_by,
        };
        let folder: String = folder_of(under.as_str());
        files_by_folder.entry(folder).or_default().push(one.clone());
        files.push(one);
    }
    return Ok(RepairPlacement {
        crate_sources,
        source_root,
        data,
        decided,
        group,
        program_crate,
        source_folder,
        files,
        files_by_folder,
        declarations,
    });
}
