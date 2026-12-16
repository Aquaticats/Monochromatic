//! Observed-state output for the nested-Wayland boundary test.
//!
//! When `FM_STICKY_STATE_PATH` is set,
//!  the controller mirrors a shallow JSON snapshot into that file after every model mutation and every scroll change,
//!  using the exact key set the Electron prototype's main process writes (`activePath`,
//!  `columnCount`,
//!  `overlapCount`,
//!  `paneCount`,
//! `ready`,
//!  `rootPinned`,
//!  `scrolledDown`,
//!  `scrollTopPx`),
//!  so both apps' boundary tests share their assertions.
//!  Writes are atomic (unique temp file plus rename) so a poller never reads a truncated JSON document.

/// What:
///  imports filesystem write/rename helpers.
/// Why:
///  the state file is written to a unique temp path and renamed into place.
use std::fs;
/// What:
///  imports the borrowed filesystem-path type.
/// Why:
///  the publish helper takes the destination path by reference.
use std::path::Path;
/// What:
///  imports the process-id accessor.
/// Why:
///  the temp filename embeds the pid so concurrent apps never collide.
use std::process;
/// What:
///  imports the wall-clock type used in the temp filename.
/// Why:
///  a timestamp keeps successive temp names unique within one process.
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// What:
///  imports the JSON object and value types.
/// Why:
///  the snapshot is a shallow scalar object built explicitly (the `json!` macro expands to a disallowed `unwrap`,
///  so the map is assembled by hand).
use serde_json::{
    Map,
    Value,
};

/// What:
///  imports the pure band math and its placement snapshot type.
/// Why:
///  pinning and overlap facts are recomputed from placements plus scroll,
///  never from widgets.
use crate::band::{
    self,
    Placement,
};
/// What:
///  imports the state-path env-var name.
/// Why:
///  output is enabled only when a boundary test provides a destination.
use crate::constants::STATE_PATH_ENV;

/// What:
///  everything the observed snapshot is computed from.
/// Why:
///  one plain value decouples state output from the controller's interior mutability.
pub(crate) struct ObservedInputs {
    /// Focused pane's location path,
    ///  or empty when none is focused.
    pub(crate) active_path: String,
    /// Number of columns spanned.
    pub(crate) column_count: usize,
    /// Live pane count.
    pub(crate) pane_count: usize,
    /// Latest placement snapshot.
    pub(crate) placements: Vec<Placement>,
    /// Whether the top-level window has mapped;
    ///  boundary tests must not send keys before this,
    /// because a keystroke delivered before the surface exists is silently dropped.
    pub(crate) ready: bool,
    /// Current app vertical scroll offset.
    pub(crate) scroll: f64,
}

/// What:
///  mirror `inputs` into the boundary-test state file when one is configured.
/// Why:
///  called after every reconcile and scroll change;
///  a missing env var makes this a no-op so normal runs never touch the filesystem.
pub(crate) fn write_observed_state(inputs: &ObservedInputs) {
    let Some(path) = std::env::var_os(STATE_PATH_ENV) else {
        return;
    };
    let mut snapshot = Map::new();
    snapshot.insert("activePath".into(), Value::from(inputs.active_path.clone()));
    snapshot.insert("columnCount".into(), Value::from(inputs.column_count));
    snapshot.insert(
        "overlapCount".into(),
        Value::from(band::overlap_count(&inputs.placements, inputs.scroll)),
    );
    snapshot.insert("paneCount".into(), Value::from(inputs.pane_count));
    snapshot.insert("ready".into(), Value::from(inputs.ready));
    snapshot.insert(
        "rootPinned".into(),
        Value::from(band::root_pinned(&inputs.placements, inputs.scroll)),
    );
    snapshot.insert("scrolledDown".into(), Value::from(inputs.scroll > 0.0));
    snapshot.insert(
        "scrollTopPx".into(),
        Value::from(inputs.scroll.round() as i64),
    );
    let snapshot_value = Value::Object(snapshot);
    let stamp = match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(elapsed) => elapsed.as_nanos(),
        Err(_) => 0,
    };
    let temp = {
        let mut temp = path.clone();
        temp.push(format!(".{}.{}.tmp", process::id(), stamp));
        temp
    };
    let body = format!("{snapshot_value:#}\n");
    publish_state(Path::new(&path), Path::new(&temp), &body);
}

/// What:
///  write `body` through `temp` and rename it onto `path` in the same folder.
/// Why:
///  readers poll `path` continuously, so a partial write must never be visible
///  under the destination name;
///  keeping the publish step separate lets tests drive a failing rename without
///  touching the process environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function publishState(path: string, temp: string, body: string): void {
///   try { fs.writeFileSync(temp, body); }
///   catch (error) { log(error); return; }
///   try { fs.renameSync(temp, path); }
///   catch (error) { log(error); }
/// }
/// ```
fn publish_state(
    path: &Path,
    temp: &Path,
    body: &str,
) {
    // What: `fs::write` creates or truncates the temporary file with `body`.
    // Why: the destination stays untouched until the complete JSON exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.writeFileSync(temp, body);
    // ```
    if let Err(error) = fs::write(temp, body) {
        tracing::error!(%error, "failed to write observed-state temp file");
        discard_temp(temp);
        return;
    }
    // What: `fs::rename` atomically replaces `path` with the finished temp file.
    // Why: a reader sees either the old snapshot or the new one, never half a document.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.renameSync(temp, path);
    // ```
    if let Err(error) = fs::rename(temp, path) {
        tracing::error!(%error, "failed to move observed-state file into place");
        discard_temp(temp);
    }
}

/// What:
///  delete a temporary state file whose write or rename failed.
/// Why:
///  every scroll and model mutation attempts a write, so a repeated failure
///  would otherwise leave one leaked `.tmp` sibling per attempt in the state folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function discardTemp(temp: string): void {
///   try { fs.unlinkSync(temp); }
///   catch (error) {
///     if (error.code !== 'ENOENT') log(error);
///   }
/// }
/// ```
fn discard_temp(temp: &Path) {
    // What: `fs::remove_file` unlinks the temporary path.
    // Why: the failed publish must leave no orphan beside the state file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.unlinkSync(temp);
    // ```
    if let Err(error) = fs::remove_file(temp) {
        // What: `ErrorKind::NotFound` means the failed write never created a file.
        // Why: only other cleanup failures need a warning; a missing file is already clean.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (error.code !== 'ENOENT') warn(error);
        // ```
        if error.kind() != std::io::ErrorKind::NotFound {
            tracing::warn!(%error, path = %temp.display(), "failed to remove observed-state temp file");
        }
    }
}

/// What:
///  unit tests for the observed-state writer's error paths.
/// Why:
///  compiled only under test;
///  kept in an exempt `_tests.rs` sibling.
#[cfg(test)]
#[path = "state_out_tests.rs"]
mod tests;
