//! What:
//! The program an existing exposure link still names,
//! when its target is a working program of this tool at its locked version.
//! Why:
//! A link that already names the right program needs no search through its install folder,
//! and a multi-program archive's folder would otherwise be walked once for every bin on every install.
//! The link's target is checked against the directories this tool's route searches,
//! so a moved version or a missing program falls back to the search and is reported.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // an-existing-link-still-names-the-program.ts
//! export function anExistingLinkStillNamesTheProgram(ctx, tool, name, primary, linkPath, channelBin): string | undefined
//! ```

/// Imports `fs` from `std`.
use std::fs;
/// Imports the path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `is_repository_published` from `super::super::cargo_installs`.
use super::super::cargo_installs::is_repository_published;
/// Imports `Context` from `super::super::context`.
use super::super::context::Context;
/// Imports the launcher record reader.
use super::super::launcher::{
    parse_record,
    record_path,
};
/// Imports the executable check and the directories each route searches.
use super::super::layout::{
    bin_search_dirs,
    is_executable,
};
/// Imports `LockedTool` from `super::super::model`.
use super::super::model::LockedTool;
/// Imports the directories the farm searches beside a route's own.
use super::extra_dirs;

/// What:
/// The program an existing exposure link still names,
/// or `None` when the link must be searched and linked again.
/// Why:
/// The target is checked against the directories the tool's route searches,
/// so a moved version or a missing program falls back to the search and is reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anExistingLinkStillNamesTheProgram(ctx, tool, name, primary, linkPath, channelBin): string | undefined
/// ```
pub(super) fn an_existing_link_still_names_the_program(
    ctx: &Context,
    tool: &LockedTool,
    name: &str,
    primary: &str,
    link_path: &Path,
    channel_bin: Option<&Path>,
) -> Option<PathBuf> {
    let existing: PathBuf = fs::read_link(link_path).ok()?;
    if is_repository_published(tool) {
        let launcher: PathBuf = ctx.scope.launcher_dir.join(name);
        if existing != launcher || !launcher.is_file() {
            return None;
        }
        let record_text: String = fs::read_to_string(record_path(&launcher)).ok()?;
        let record = parse_record(&record_text)?;
        if record.tool_id != tool.declaration.id
            || record.lock_file != ctx.scope.lock_file
            || record.scope != ctx.scope.kind
            || !is_executable(&record.real)
        {
            return None;
        }
        let directories: Vec<PathBuf> =
            bin_search_dirs(tool, ctx.scope, ctx.env, &extra_dirs(ctx), channel_bin);
        if !directories
            .first()
            .is_some_and(|directory| return record.real.starts_with(directory))
        {
            return None;
        }
        return Some(record.real);
    }
    if existing.file_name().and_then(|file| return file.to_str()) != Some(primary)
        || !is_executable(&existing)
    {
        return None;
    }
    let directories: Vec<PathBuf> =
        bin_search_dirs(tool, ctx.scope, ctx.env, &extra_dirs(ctx), channel_bin);
    if directories
        .iter()
        .any(|directory| return existing.starts_with(directory))
    {
        return Some(existing);
    }
    return None;
}
