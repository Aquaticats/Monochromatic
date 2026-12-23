//! What:
//!  The concrete source layout reader and the sweep's layout callback.
//! Why:
//!  The move model takes a layout seam,
//!  and the source layout reader in the container-tests package owns reading the manifest and planning data.

/// Import path types for the layout request.
use std::path::Path;
/// Import the source layout reader and its answer.
use crate::source_layout::{
    SourceLayout,
    read_source_layout,
};
/// Import the model layout boundary trait and record.
use crate::source_move_model_boundaries::{
    ReadsTheSourceLayout,
    SourceLayoutRecord,
};
/// What:
///  `SourceMoveFailure` is the model's failure class and sentence,
///  which the layout seam passes on when the layout reader refuses.
///  Its sibling `SweepFailure` is the sweep binary's wider failure type.
/// Why:
///  `read_source_layout` errors are mapped onto this failure before the seam returns them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeGateError(message);
/// ```
use crate::source_move_model_error::SourceMoveFailure;
/// Import the model layout reader function.
use crate::source_move_model_reading_the_placement::read_layout;
/// Import the sweep boundary names,
/// request and failure.
use crate::source_move_sweep_boundary::{
    LayoutNames,
    LayoutRequest,
};
/// What:
///  `SweepFailure` is the failure a sweep callback reports:
///  a refusal,
///  an operating-system failure or a native gate failure.
///  Its sibling `SourceMoveFailure` is the model's own failure before mapping.
/// Why:
///  the sweep's layout callback returns this one failure type to the binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeGateError(message);
/// ```
use crate::source_move_sweep_failure::SweepFailure;
/// Import the shared error mapping.
use crate::source_move_composition_errors::{
    from_failure,
    from_layout,
};

/// What:
///  Connects the model layout seam to the concrete source layout reader.
/// Why:
///  Every format of the crate's manifest and libraries file stays in one reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { readSourceLayout: (crateRoot, dataPath, liftsPath) => readSourceLayout({ crateRoot, dataPath, liftsPath }) }
/// ```
pub struct ConcreteLayoutReader;

/// What:
///  `impl ReadsTheSourceLayout for ConcreteLayoutReader` makes the concrete layout reader usable behind the model's seam.
/// Why:
///  the move model takes a `&dyn ReadsTheSourceLayout`,
///  and production passes this value so every format of the manifest and libraries file stays in one reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ConcreteLayoutReader implements ReadsTheSourceLayout { ... }
/// ```
impl ReadsTheSourceLayout for ConcreteLayoutReader {
    /// Read the crate's program name,
    /// source root and edition.
    fn read_source_layout(
        &self,
        crate_root: &Path,
        data_path: &Path,
        lifts_path: &Path,
    ) -> Result<SourceLayoutRecord, SourceMoveFailure> {
        return match read_source_layout(crate_root, data_path, lifts_path) {
            Ok(SourceLayout {
                program_crate,
                source_folder,
                edition,
            }) => Ok(SourceLayoutRecord {
                program_crate,
                source_folder,
                edition,
            }),
            Err(error) => {
                // The class name the layout failure carries.
                let name: &str = error.name();
                // The failure sentence the layout reader printed.
                let message: String = error.message();
                Err(SourceMoveFailure::new(name, message))
            }
        };
    }
}

/// Read the crate's layout through the concrete reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readLayout({ crateRoot, dataPath, liftsPath });
/// ```
pub fn load_layout(
    crate_root: &str,
    data_path: &str,
    lifts_path: Option<&str>,
) -> Result<SourceLayoutRecord, SweepFailure> {
    // The libraries file the caller named or the default beside the crate rows.
    return read_layout(crate_root, data_path, lifts_path, &ConcreteLayoutReader)
        .map_err(|error| return from_failure(error));
}

/// Read the two layout names the sweep callbacks receive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { programCrate: layout.programCrate, sourceFolder: layout.sourceFolder }
/// ```
pub fn read_layout_callback(
    request: &LayoutRequest<'_>,
) -> Result<LayoutNames, SweepFailure> {
    // The layout read from the manifest and planning data.
    let layout: SourceLayoutRecord = load_layout(
        request.crate_root,
        request.data_path,
        request.lifts_path,
    )?;
    return Ok(LayoutNames {
        program_crate: layout.program_crate,
        source_folder: layout.source_folder,
    });
}

/// Read a layout directly and map a layout reader refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fromLayout(await readSourceLayout(input));
/// ```
pub fn map_layout_error(
    error: crate::source_layout_error::SourceLayoutReadError,
) -> SweepFailure {
    return from_layout(error);
}
