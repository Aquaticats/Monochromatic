//! What:
//!  Everything one sweep run reads before its first folder moves:
//!  the layout,
//!  the placement data,
//!  the group file,
//!  the decided rows and the bottom-first order.
//! Why:
//!  The order is the plan's own bottom-first order and the unnamed list keeps
//!  a sweep from claiming nothing is left while a folder stands unvisited.
//!  Captured from `native-move-every-source-folder-reading-the-sweep.ts`.

/// Import the layout boundary values.
use crate::source_move_sweep_boundary::{
    LayoutNames,
    LayoutRequest,
};
/// Import the boundary failure type.
use crate::source_move_sweep_failure::SweepFailure;
/// Import the folder placement helpers.
use crate::source_move_sweep_folders_placed::{
    group_record_or_nothing,
    named_folders,
};
/// Import the standing folder readers.
use crate::source_move_sweep_folders_standing::{
    folders_holding_placed_rust,
    folders_standing,
    resolved_source_folders,
};
/// Import the visited-folder helpers.
use crate::source_move_sweep_folders_visits::{
    folders_named,
    folders_placed,
    unnamed_folders,
};
/// Import the uses graph and order reader.
use crate::source_move_sweep_order::{
    folder_uses,
    folders_bottom_first,
};
/// Import the sweep options.
use crate::source_move_sweep_options::SweepWords;
/// Import the placement data and decided row readers.
use crate::source_placement::{
    PlacementData,
    PlacementRow,
};
/// Import the decided row reader.
use crate::source_placement_reading_the_decided_rows::read_every_decided_row;
/// Import the planning data reader.
use crate::source_placement_reading_the_planning_data::read_placement_data;
/// Import the standing path folder helper.
use crate::source_placement_reading_where_a_file_stands::dirname_of;
/// Import the group record.
use crate::source_placement_group_record::TheGroupOfEachTargetFolder;
/// Import sets for unique decided folders.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import display output for the missing-group warning.
use std::io::Write;
/// Import paths for the injected files.
use std::path::Path;

/// What one sweep run reads before its first folder moves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheSweepOfOneRun = { readonly layout: SourceLayout; readonly ordered: readonly string[]; readonly unnamed: readonly string[]; readonly missingDataKeys: readonly string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SweepReading {
    /// The crate layout's names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sweep.layout
    /// ```
    pub layout: LayoutNames,
    /// The folders the order visits,
    /// each after every folder it uses.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sweep.ordered
    /// ```
    pub ordered: Vec<String>,
    /// The folders standing under the source root that the order never names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sweep.unnamed
    /// ```
    pub unnamed: Vec<String>,
    /// The data's own folder keys this tree holds no folder for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sweep.missingDataKeys
    /// ```
    pub missing_data_keys: Vec<String>,
}

/// Reads everything the sweep needs before its first folder moves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readTheSweep({ options }): Promise<TheSweepOfOneRun>
/// ```
pub fn read_the_sweep(
    options: &SweepWords,
    read_layout: &mut dyn for<'r> FnMut(
        &LayoutRequest<'r>,
    ) -> Result<LayoutNames, SweepFailure>,
    stderr: &mut dyn Write,
) -> Result<SweepReading, SweepFailure> {
    // The layout read from the manifest and planning data.
    let layout: LayoutNames = read_layout(&LayoutRequest {
        crate_root: options.crate_root.as_str(),
        data_path: options.data.as_str(),
        lifts_path: options.lifts.as_deref(),
    })?;
    // The planning data's rows.
    let data: PlacementData =
        read_placement_data(Path::new(&options.data)).map_err(SweepFailure::from)?;
    // The group file this run reads.
    let group_path: String = match &options.group {
        Some(named) => named.clone(),
        None => Path::new(&options.crate_root)
            .join("layout-placement")
            .join("the-group-of-each-target-folder.json")
            .to_string_lossy()
            .into_owned(),
    };
    // The group file's record, or none when the tree holds no file.
    let group: Option<TheGroupOfEachTargetFolder> =
        group_record_or_nothing(Path::new(&group_path))?;
    // The decided rows under the decided folder.
    let decided: BTreeMap<String, PlacementRow> =
        read_every_decided_row(Path::new(&options.decided))
            .map_err(SweepFailure::from)?;
    // Every folder a move may put a file in.
    let named: Vec<String> = named_folders(
        &data,
        group.as_ref(),
        &layout.source_folder,
        Some(&decided),
    );
    if group.is_none() {
        writeln!(
            stderr,
            "native-move-every-source-folder: no group file stands at '{}', so this walk names each target as a folder of the source root and no shelf",
            group_path
        )
        .map_err(|error| return SweepFailure::Other(error.to_string()))?;
    }
    // The folders standing under the source root.
    let standing: Vec<String> = folders_standing(
        Path::new(&options.crate_root),
        &layout.source_folder,
    )
    .map_err(|error| return SweepFailure::Other(error.to_string()))?;
    // The data's folder keys.
    let keys: Vec<String> = data.folder_placement.keys().cloned().collect();
    // The data keys resolved against the tree's standing folders.
    let resolved = resolved_source_folders(&keys, &standing);
    // The unique folders decided rows name.
    let mut decided_key_set: BTreeSet<String> = BTreeSet::new();
    for key in decided.keys() {
        let _inserted = decided_key_set.insert(dirname_of(key));
    }
    let decided_keys: Vec<String> = decided_key_set.into_iter().collect();
    // The folders those decided rows name in this tree.
    let decided_folders: Vec<String> =
        resolved_source_folders(&decided_keys, &standing).folders;
    // The source root folders holding placed Rust files.
    let mut source_folders: Vec<String> = folders_holding_placed_rust(
        Path::new(&options.crate_root),
        &layout.source_folder,
        &data.placements,
    )
    .map_err(|error| return SweepFailure::Other(error.to_string()))?;
    source_folders.extend(decided_folders);
    // The folders the data places, leaving out bare targets.
    let queued: Vec<String> =
        folders_placed(&resolved.folders, &source_folders, &named);
    // The uses each queued folder has.
    let uses = folder_uses(
        Path::new(&options.crate_root),
        &layout.source_folder,
        &queued,
    )
    .map_err(|error| return SweepFailure::Other(error.to_string()))?;
    // The folders in bottom-first order.
    let ordered: Vec<String> = folders_bottom_first(&queued, &uses);
    // Every named folder the order never visits.
    let unnamed: Vec<String> = unnamed_folders(
        &standing,
        &folders_named(&queued, &named, &[]),
    );
    return Ok(SweepReading {
        layout,
        ordered,
        unnamed,
        missing_data_keys: resolved.missing,
    });
}
