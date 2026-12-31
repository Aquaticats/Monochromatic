//! What:
//! The `archive` route:
//! download the artifact of the host's platform,
//! verify its SHA-256 against the lock,
//!           and unpack it (or copy the single file) into the tool's install directory.
//! Why:
//! Node,
//! uv,
//! cmake,
//! zig,
//! the JDK and `bin` itself come this way;
//! the hash check is what makes the bootstrap of a prebuilt `chromapm` archive safe to run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // install-archive.ts
//! export function installArchive(ctx: Context, tool: LockedTool): void
//! ```

/// Imports `GzDecoder` from `flate2::read`.
use flate2::read::GzDecoder;
/// Imports what this module uses from `std::fs`.
use std::fs::{
    self,
    File,
};
/// Imports `io` from `std`.
use std::io;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports what this module uses from `super::archive_staging`.
use super::archive_staging::{
    WHAT_A_LATER_INSTALL_DOES_WITH_THE_COPY,
    discard_path,
    publish_staged,
    staging_dir_of,
    write_complete_marker,
};
/// Imports `Context` from `super::context`.
use super::context::Context;
/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports what this module uses from `super::install_support`.
use super::install_support::{
    ARCHIVE_SUFFIXES,
    artifact_for_host,
    atomic_symlink,
    download_verified,
    extract_archive,
    extract_conda,
    make_executable,
    restore_exec_bits,
};
/// Imports what this module uses from `super::layout`.
use super::layout::{
    find_bin_under,
    install_dir_name,
    tool_downloads_dir,
    tool_install_dir,
};
/// Imports `LockedTool` from `super::model`.
use super::model::LockedTool;
/// Imports what this module uses from `super::published_archive`.
use super::published_archive::{
    first_bin_of_tool,
    is_published_archive,
    point_current_at_newest_archive,
    program_that_finishes_the_install,
    remove_older_archives_with_kept,
};
/// Imports the record of the programs an unpacking placed,
/// the question what a fresh copy holds,
/// and the write of both.
use super::the_programs_a_finished_install_recorded::{
    the_programs_the_fresh_copy_holds,
    write_the_programs_the_install_placed,
};
/// Imports the record of the released program target the install placed.
use super::use_program::record_the_released_program;
/// Imports the suffix check.
use super::util::ends_with_any;

/// The step that says a failed download left a finished copy of the version on disk,
/// which this build never publishes.
mod a_failed_download_names_the_copy_it_cannot_publish;

/// Imports that step,
/// which `install_archive_files` runs when the download failed.
use self::a_failed_download_names_the_copy_it_cannot_publish::adding_the_copy_this_build_cannot_publish;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The last path segment of a URL (query and fragment removed) made safe as a file name:
/// characters outside letters,
/// digits,
/// `.`,
/// `_`,
/// `-` are replaced,
/// and an empty segment,
/// `.` or `..` becomes `download`.
/// Why:
/// The name is joined onto a local directory,
/// so a hostile URL must not be able to name a parent directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function safeFileName(url: string): string
/// ```
pub fn safe_file_name(url: &str) -> String {
    let without_query: &str = url.split(['?', '#']).next().unwrap_or(url);
    let segment: &str = without_query.rsplit('/').next().unwrap_or("");
    let cleaned: String = install_dir_name(segment);
    if cleaned.is_empty() || cleaned == "." || cleaned == ".." {
        return "download".to_string();
    }
    return cleaned;
}

/// The program an alias names:
/// the second half of a `binAliases` entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function primaryOfAlias(entry: [string, string]): string
/// ```
fn primary_of_alias(entry: &(String, String)) -> String {
    return entry.1.clone();
}

/// What:
/// Every program name the plan declares for `tool`:
/// its `bins` and the program side of every `binAliases` entry,
/// sorted and without repeats.
/// Why:
/// An alias names another program of the same archive,
/// so a stable link is made once per program,
/// never for the alias's own name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programNames(tool: LockedTool): string[]
/// ```
fn program_names(tool: &LockedTool) -> Vec<String> {
    let mut names: Vec<String> = tool.declaration.bins.clone();
    if let Some(aliases) = &tool.declaration.options.bin_aliases {
        names.extend(aliases.iter().map(primary_of_alias));
    }
    names.sort();
    names.dedup();
    return names;
}

/// The target a stable link gets:
/// the program's path relative to the version directory,
/// so the link stays right when the whole toolchain root moves.
#[cfg(unix)]
fn stable_link_target(
    version_dir: &Path,
    program: &Path,
) -> PathBuf {
    return match program.strip_prefix(version_dir) {
        Ok(relative) => relative.to_path_buf(),
        Err(_) => program.to_path_buf(),
    };
}

/// A platform without symbolic links makes a hard link,
/// whose relative target would resolve against the working directory.
#[cfg(not(unix))]
fn stable_link_target(
    _version_dir: &Path,
    program: &Path,
) -> PathBuf {
    return program.to_path_buf();
}

/// What:
/// Gives every declared program of a release archive of this repository a path that names no version:
/// `<version directory>/<program name>`,
/// linked to the program inside the folder the archive unpacks into,
/// so the program is `<tool directory>/current/<program name>`.
/// Why:
/// A release archive unpacks into a folder whose name carries the version,
/// so the program below `current` is `current/<version folder>/<program>`,
/// and every launcher record that named it went stale the moment any tree installed a newer version.
/// A launcher does repair such a record by following `current`,
/// but only once it runs;
/// a link of the program's own name inside the version directory makes the program reachable at
/// `current/<program name>`,
/// the shape a `cargo-binstall` tool already has,
/// so a record written through `current` names a program that is there after every version move.
/// A directory an earlier release unpacked in place carries no such link,
/// and its program is still found below `current`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function linkStablePrograms(tool: LockedTool, versionDir: string): void  // throws
/// ```
pub fn link_stable_programs(
    tool: &LockedTool,
    version_dir: &Path,
) -> Result<(), ToolchainError> {
    if !is_published_archive(tool) {
        return Ok(());
    }
    for name in program_names(tool) {
        let link: PathBuf = version_dir.join(&name);
        let Some(program) = find_bin_under(version_dir, &name) else {
            continue;
        };
        if program == link {
            continue;
        }
        let target: PathBuf = stable_link_target(version_dir, &program);
        record_the_released_program(version_dir, &name, &target)?;
        atomic_symlink(&link, &target)?;
    }
    return Ok(());
}

/// Writes the gunzipped contents of `source` to `target`.
fn gunzip_to(
    source: &Path,
    target: &Path,
) -> Result<(), ToolchainError> {
    let input: File = match File::open(source) {
        Ok(opened) => opened,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot open {}: {error}",
                shown_in_a_sentence(source)
            )));
        }
    };
    let mut output: File = match File::create(target) {
        Ok(created) => created,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot create {}: {error}",
                shown_in_a_sentence(target)
            )));
        }
    };
    let mut decoder: GzDecoder<File> = GzDecoder::new(input);
    if let Err(error) = io::copy(&mut decoder, &mut output) {
        return Err(ToolchainError::failure(format!(
            "cannot decompress {}: {error}",
            shown_in_a_sentence(source)
        )));
    }
    return Ok(());
}

/// What:
/// Installs one archive-route tool,
/// and for a tool this repository publishes points its `current` link at the newest finished version
/// and deletes every older one.
/// Why:
/// Older repository-published tools are never kept once a newer one is installed,
/// and every tree's exposed link goes through `current`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function installArchive(ctx: Context, tool: LockedTool): void
/// ```
pub fn install_archive(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<Vec<String>, ToolchainError> {
    install_archive_files(ctx, tool)?;
    let mut warnings: Vec<String> = Vec::new();
    if is_published_archive(tool) {
        let first_bin: &str = first_bin_of_tool(tool);
        point_current_at_newest_archive(
            &ctx.scope.toolchain_root,
            &tool.declaration.id,
            first_bin,
        )?;
        let (_removed, kept) = remove_older_archives_with_kept(
            &ctx.scope.toolchain_root,
            &tool.declaration.id,
            first_bin,
        )?;
        warnings.extend(kept);
    }
    return Ok(warnings);
}

/// The program the install must hold for it to count as finished:
/// the first declared bin of a tool this repository publishes,
/// or `None` for any other tool (a program missing from a third-party archive is reported by the sync as a missing
/// bin,
/// as it always was,
/// and never fails the install).
fn required_program(tool: &LockedTool) -> Option<&str> {
    let program: &str = program_that_finishes_the_install(tool);
    if program.is_empty() {
        return None;
    }
    return Some(program);
}

/// What:
/// Unpacks the verified download of one archive-route tool into `into`,
/// then checks that a tool this repository publishes holds its first program as an executable file.
/// Why:
/// A URL ending in an archive suffix is unpacked and its launchers get their execute bits back;
/// any other URL is a single binary (gunzipped when it ends in `.gz`) saved under the tool's first bin name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unpackInto(ctx: Context, tool: LockedTool, url: string, download: string, into: string): void
/// ```
fn unpack_into(
    ctx: &Context,
    tool: &LockedTool,
    url: &str,
    download_path: &Path,
    into: &Path,
) -> Result<(), ToolchainError> {
    let is_archive: bool = ends_with_any(url, &ARCHIVE_SUFFIXES);
    if is_archive || url.ends_with(".conda") {
        if url.ends_with(".conda") {
            extract_conda(ctx, download_path, into)?;
        } else {
            extract_archive(ctx, download_path, into)?;
        }
        let mut names: Vec<String> = tool.declaration.bins.clone();
        if let Some(aliases) = &tool.declaration.options.bin_aliases {
            for (alias, _) in aliases {
                names.push(alias.clone());
            }
        }
        restore_exec_bits(into, &names);
    } else {
        let binary_name: String = match tool.declaration.bins.first() {
            Some(first) => first.clone(),
            None => safe_file_name(url),
        };
        let target: PathBuf = into.join(binary_name);
        if url.ends_with(".gz") {
            gunzip_to(download_path, &target)?;
        } else if let Err(error) = fs::copy(download_path, &target) {
            return Err(ToolchainError::failure(format!(
                "cannot copy {} to {}: {error}",
                shown_in_a_sentence(download_path),
                shown_in_a_sentence(&target)
            )));
        }
        make_executable(&target)?;
    }
    if let Some(program) = required_program(tool)
        && find_bin_under(into, program).is_none()
    {
        return Err(ToolchainError::failure(format!(
            "the archive {url} for {} {} holds no executable file named {program}, so nothing was installed from it; \
             the plan's bins for {} must name a program the release contains",
            tool.declaration.id, tool.version, tool.declaration.id
        )));
    }
    return Ok(());
}

/// Unpacks the verified download into `staging`,
/// gives a release archive of this repository its version-independent program paths,
/// and writes the completion marker last,
/// recording the archive's SHA-256 that the download matched.
fn unpack_and_mark(
    ctx: &Context,
    tool: &LockedTool,
    url: &str,
    download_path: &Path,
    staging: &Path,
    archive_sha256: &str,
) -> Result<(), ToolchainError> {
    unpack_into(ctx, tool, url, download_path, staging)?;
    link_stable_programs(tool, staging)?;
    // What: the declared programs this unpacking actually holds, recorded before the marker.
    // Why: a program the archive never held is not drift, while one it held and a later change removed is,
    //  and only the install knows which is which (`the_programs_a_finished_install_recorded`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const placed = tool.bins.filter((name) => findBinUnder(staging, name) !== undefined);
    // writeTheProgramsTheInstallPlaced(staging, placed);
    // ```
    let mut placed: Vec<String> = Vec::new();
    for name in &tool.declaration.bins {
        if find_bin_under(staging, name).is_some() {
            placed.push(name.clone());
        }
    }
    write_the_programs_the_install_placed(staging, &placed)?;
    return write_complete_marker(staging, &tool.declaration.id, &tool.version, archive_sha256);
}

/// What:
/// Downloads,
/// verifies and unpacks the archive of one archive-route tool into its version directory.
/// Why:
/// The archive is unpacked into a hidden staging directory,
/// checked,
/// marked complete and only then renamed to the version's name (`archive_staging.rs`),
/// so a download that fails to unpack,
/// or a release that lacks its program,
/// leaves no directory at the version's name and touches no copy that was already there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installArchiveFiles(ctx: Context, tool: LockedTool): void
/// ```
fn install_archive_files(
    ctx: &Context,
    tool: &LockedTool,
) -> Result<(), ToolchainError> {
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
    // What: the download's failure is passed on with a second sentence when a finished copy of the version is on disk.
    // Why: an offline machine then has the version's bytes and no word about them, which reads as a bare network fault.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { downloadVerified(ctx, artifact.url, downloadPath, artifact.sha256); } catch (error) { throw addingTheCopyThisBuildCannotPublish(error, tool, installDir); }
    // ```
    if let Err(error) = download_verified(ctx, &artifact.url, &download_path, &artifact.sha256) {
        return Err(adding_the_copy_this_build_cannot_publish(
            error,
            tool,
            &install_dir,
        ));
    }
    let staging: PathBuf = staging_dir_of(&install_dir);
    // A leftover of a killed run that had this process id would be unpacked over.
    discard_path(&staging);
    if let Err(error) = fs::create_dir_all(&staging) {
        return Err(ToolchainError::failure(format!(
            "cannot create {}: {error}",
            shown_in_a_sentence(&staging)
        )));
    }
    if let Err(error) = unpack_and_mark(
        ctx,
        tool,
        &artifact.url,
        &download_path,
        &staging,
        &artifact.sha256,
    ) {
        discard_path(&staging);
        return Err(error);
    }
    // What: the publish; its answer says whether this run gave the version's name the copy, which the install report
    //  reads only for a recovery.
    // Why: an install that published the copy has nothing else to record here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const required: string[] = requiredProgram(tool) === undefined ? [] : [requiredProgram(tool)];
    // publishStaged(staging, installDir, required);
    // ```
    let required: Vec<String> =
        the_programs_the_fresh_copy_holds(&staging, required_program(tool).unwrap_or(""));
    if let Err(error) = publish_staged(&staging, &install_dir, &required) {
        // What: the failure's own words, followed by what a later install does with the finished copy they name.
        // Why: no install of this tool follows such a failure in this run, so a person reading it has only that later
        //  install to wait for, and the sentence says what that one does and which run does not.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new ToolchainError(`${error.message}. ${WHAT_A_LATER_INSTALL_DOES_WITH_THE_COPY}`);
        // ```
        return Err(ToolchainError::failure(format!(
            "{}. {WHAT_A_LATER_INSTALL_DOES_WITH_THE_COPY}",
            error.text()
        )));
    }
    return Ok(());
}
