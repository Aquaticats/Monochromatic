//! What:
//! The `deb` route:
//! download the Debian package of the host's platform,
//! verify its SHA-256 against the lock,
//! read the one program the row names out of its `data.tar`,
//! and publish it into the tool's version directory through the same staging and completion marker
//! an archive install uses.
//! Why:
//! Amazon publishes the Session Manager plugin only as `.deb` and `.rpm`;
//! the project decided it comes through `chromapm`,
//! pinned and with its sum,
//! unpacked into the toolchain folder and with nothing installed into the system,
//! no `dpkg` run and no package script run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // install-deb.ts
//! export function installDeb(ctx: Context, tool: LockedTool): string[]
//! ```

/// Imports `fs` from `std`,
/// the module that creates the staging directory.
use std::fs;
/// Imports `Path` and `PathBuf` from `std::path`,
/// the borrowed and owned paths this module builds.
use std::path::PathBuf;

/// Imports `WHAT_A_LATER_INSTALL_DOES_WITH_THE_COPY`,
/// `discard_path`,
/// `publish_staged`,
/// `staging_dir_of` and `write_complete_marker` from `super::archive_staging`.
use super::archive_staging::{
    WHAT_A_LATER_INSTALL_DOES_WITH_THE_COPY,
    discard_path,
    publish_staged,
    staging_dir_of,
    write_complete_marker,
};
/// Imports `Context` from `super::context`.
use super::context::Context;
/// Imports `unpack_deb` from `super::deb_archive`,
/// the reader of the package's `ar` and `data.tar`.
use super::deb_archive::unpack_deb;
/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports `artifact_for_host`,
/// `download_verified` and `safe_file_name`-like download naming from the archive route and install support.
use super::install_archive::safe_file_name;
/// Imports the artifact row and the verified download every installer shares.
use super::install_support::{
    artifact_for_host,
    download_verified,
};
/// Imports `find_bin_under`,
/// `tool_downloads_dir` and `tool_install_dir` from `super::layout`.
use super::layout::{
    find_bin_under,
    tool_downloads_dir,
    tool_install_dir,
};
/// Imports `LockedTool` from `super::model`.
use super::model::LockedTool;
/// Imports the record of the programs an unpacking placed,
/// the question what a fresh copy holds,
/// and the write of both.
use super::the_programs_a_finished_install_recorded::{
    the_programs_the_fresh_copy_holds,
    write_the_programs_the_install_placed,
};
/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// Installs one `deb` route tool:
/// downloads the locked package,
/// checks its SHA-256,
/// reads out the one file `options.debProgram` names,
/// and publishes it as the bin of the same file name.
/// Why:
/// The staging directory and marker are the archive route's,
/// so a package cut short during unpacking never sits at the version's name,
/// and only the named program is written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function installDeb(ctx: Context, tool: LockedTool): string[]
/// ```
pub fn install_deb(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<Vec<String>, ToolchainError> {
    let Some(program) = tool.declaration.options.deb_program.as_deref() else {
        return Err(ToolchainError::failure(format!(
            "the deb route row {} names no options.debProgram, so there is no program to remove from its package",
            tool.declaration.id
        )));
    };
    let bin_name: &str = program.rsplit('/').next().unwrap_or(program);
    let artifact = artifact_for_host(ctx.scope, ctx.tools, tool, &ctx.host.platform)?;
    let file_name: String = safe_file_name(&artifact.url);
    let download_path: PathBuf = tool_downloads_dir(
        &ctx.scope.toolchain_root,
        &tool.declaration.id,
        &tool.version,
    )?
    .join(&file_name);
    let install_dir: PathBuf = tool_install_dir(
        &ctx.scope.toolchain_root,
        &tool.declaration.id,
        &tool.version,
    )?;
    download_verified(ctx, &artifact.url, &download_path, &artifact.sha256)?;
    let staging: PathBuf = staging_dir_of(&install_dir);
    // A leftover of a killed run that had this process id would be unpacked over.
    discard_path(&staging);
    if let Err(error) = fs::create_dir_all(&staging) {
        return Err(ToolchainError::failure(format!(
            "cannot create {}: {error}",
            shown_in_a_sentence(&staging)
        )));
    }
    if let Err(error) = unpack_deb(&download_path, &staging, program, bin_name) {
        discard_path(&staging);
        return Err(error);
    }
    let mut placed: Vec<String> = Vec::new();
    for name in &tool.declaration.bins {
        if find_bin_under(&staging, name).is_some() {
            placed.push(name.clone());
        }
    }
    if let Err(error) = write_the_programs_the_install_placed(&staging, &placed) {
        discard_path(&staging);
        return Err(error);
    }
    if let Err(error) = write_complete_marker(
        &staging,
        &tool.declaration.id,
        &tool.version,
        &artifact.sha256,
    ) {
        discard_path(&staging);
        return Err(error);
    }
    let required: Vec<String> = the_programs_the_fresh_copy_holds(&staging, bin_name);
    if let Err(error) = publish_staged(&staging, &install_dir, &required) {
        return Err(ToolchainError::failure(format!(
            "{}. {WHAT_A_LATER_INSTALL_DOES_WITH_THE_COPY}",
            error.text()
        )));
    }
    return Ok(Vec::new());
}
