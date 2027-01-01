//! What:
//! The installed program of one tool that `chromapm use` switches:
//! the lock row,
//! the one program it declares,
//! the winning version across both toolchain roots,
//! the version folder's path and the program link inside it.
//! Why:
//! Both `--program` and `--released` need the same checks before anything is written,
//! and every required one-line refusal comes before any copy or link write:
//! a tool the lock does not name,
//! a tool with several programs,
//! a tool no version has installed.
//! A tool this repository does not publish as a release archive keeps no program link to switch,
//! and is refused in the same one line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-installed-program.ts
//! export function anInstalledProgram(scope: Scope, toolId: string): InstalledProgram | ToolchainError
//! ```

/// Imports the file-system module that checks the program link is a symbolic link.
use std::fs;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the winning copy across both toolchain roots.
use super::super::across_roots::winning_copy;
/// Imports the toolchain error type.
use super::super::error::ToolchainError;
/// Imports the artifact row this host installs the tool from.
use super::super::install_support::artifact_for_host;
/// Imports the layout builders and checks of one version's install directory.
use super::super::layout::{
    current_platform_id,
    is_executable,
    tool_install_dir,
};
/// Imports the plan and lock reader that refuses a disagreement.
use super::super::load::load_agreeing;
/// Imports the locked tool type.
use super::super::model::LockedTool;
/// Imports the rule that says a tool is a release archive this repository publishes.
use super::super::published_archive::is_published_archive;
/// Imports the scope type.
use super::super::scope::Scope;
/// Imports the builder of the command a remedy prints.
use super::super::the_command_a_remedy_prints::the_command;

/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The installed program a switch acts on.
/// Why:
/// The two verbs share every name a switch writes,
/// and one value keeps them from resolving different versions or links.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InstalledProgram = { version: string; program: string; programLink: string; releasedTarget: string };
/// ```
pub(super) struct InstalledProgram {
    /// The version of the winning copy across both toolchain roots.
    pub(super) version: String,
    /// The one program the tool declares and the link is named.
    pub(super) program: String,
    /// The version directory of the winning copy.
    pub(super) version_dir: PathBuf,
    /// The program link inside the version directory.
    pub(super) program_link: PathBuf,
    /// The relative target of the released program the lock's archive names.
    pub(super) released_target: PathBuf,
}

/// What:
/// Resolves the installed program of `tool_id` in `scope`,
/// refusing every state no switch can act on in one line.
/// Why:
/// Every refusal comes before any write,
/// and the cases the brief names are answered here in one sentence each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function anInstalledProgram(scope: Scope, toolId: string): InstalledProgram  // throws ToolchainError
/// ```
pub(super) fn an_installed_program(
    scope: &Scope,
    tool_id: &str,
) -> Result<InstalledProgram, ToolchainError> {
    let (_plan, lock) = load_agreeing(scope)?;
    let Some(tool) = lock.tool(tool_id) else {
        return Err(ToolchainError::failure(format!(
            "use: {tool_id} is not named in {}; run `{}` to see the tools the lock names",
            shown_in_a_sentence(&scope.lock_file),
            the_command(scope.kind, "list", "")
        )));
    };
    check_one_program(tool_id, tool)?;
    if !is_published_archive(tool) {
        return Err(ToolchainError::failure(format!(
            "use: {tool_id} is not a release archive this repository publishes, so it keeps no program link to \
             switch"
        )));
    }
    let Some(winner) = winning_copy(scope, tool) else {
        return Err(ToolchainError::failure(format!(
            "use: {tool_id} has no installed version, so no program link exists to switch; run `{}` first",
            the_command(scope.kind, "install", "--frozen-lockfile")
        )));
    };
    let version_dir: PathBuf = tool_install_dir(&winner.root, tool_id, &winner.version)?;
    let Some(program) = tool.declaration.bins.first() else {
        return Err(ToolchainError::failure(format!(
            "use: {tool_id} declares no program, so chromapm use has no one program to switch"
        )));
    };
    let program_link: PathBuf = version_dir.join(program);
    let is_link: bool = match fs::symlink_metadata(&program_link) {
        Ok(metadata) => metadata.file_type().is_symlink(),
        Err(_) => false,
    };
    if !is_link {
        return Err(ToolchainError::failure(format!(
            "use: {} holds no program link named {program} to switch",
            shown_in_a_sentence(&version_dir)
        )));
    }
    let platform: String = current_platform_id();
    let released_target: PathBuf = match artifact_for_host(scope, &lock.tools, tool, &platform)
        .ok()
        .and_then(|artifact| return released_target_from_archive(&artifact.url, program))
    {
        Some(found) if is_executable(&version_dir.join(&found)) => found,
        _ => {
            return Err(ToolchainError::failure(format!(
                "use: {tool_id} {} has no released {program} where the lock's archive names it, so chromapm \
                 cannot tell the released program from a build placed by hand",
                winner.version
            )));
        }
    };
    return Ok(InstalledProgram {
        version: winner.version,
        program: program.clone(),
        version_dir,
        program_link,
        released_target,
    });
}

/// What:
/// The relative target of `program` inside the folder the archive at `url` unpacks into:
/// the archive file's name without `.tar.gz` or `.zip`,
/// then the program's name.
/// Why:
/// Every release archive this repository publishes unpacks to one folder named as the archive file,
/// so the released program lies at that path without any record written at install time.
pub(super) fn released_target_from_archive(
    url: &str,
    program: &str,
) -> Option<PathBuf> {
    let name: &str = url.split(['?', '#']).next()?.rsplit('/').next()?;
    let folder: &str = name
        .strip_suffix(".tar.gz")
        .or_else(|| return name.strip_suffix(".zip"))?;
    if folder.is_empty() || folder == "." || folder == ".." {
        return None;
    }
    return Some(Path::new(folder).join(program));
}

/// What:
/// Refuses a tool that declares no program or several,
/// naming the programs it declares.
/// Why:
/// One command switches one program link,
/// and which of several programs a person meant is not a decision the command can make.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkOneProgram(toolId: string, tool: LockedTool): void  // throws
/// ```
fn check_one_program(
    tool_id: &str,
    tool: &LockedTool,
) -> Result<(), ToolchainError> {
    let bins: &Vec<String> = &tool.declaration.bins;
    if bins.len() == 1 {
        return Ok(());
    }
    if bins.is_empty() {
        return Err(ToolchainError::failure(format!(
            "use: {tool_id} declares no program, so chromapm use has no one program to switch"
        )));
    }
    return Err(ToolchainError::failure(format!(
        "use: {tool_id} declares {} programs ({}), so chromapm use cannot choose one program to switch; only a tool \
         with one program can be switched",
        bins.len(),
        bins.join(", ")
    )));
}
