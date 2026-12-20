//! What:
//! The systemd user unit files that name an exposure link's path,
//! and the sentence a run prints when a unit's naming keeps such a link in the farm.
//! Why:
//! chromapm `0.3.0-alpha.10` removed `.cache/chromapm-bin/node` while installed user units still named it
//! (`doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`,
//! section "No link for a tool chromapm takes from the distribution"),
//! and `pi-plugins-refresh.service` failed with status 203 at 20:08:55.
//! So before removing an exposure link the tool reads the units the account has:
//! `${XDG_CONFIG_HOME:-$HOME/.config}/systemd/user`,
//! `/etc/systemd/user`,
//! and the transient units under `$XDG_RUNTIME_DIR/systemd/transient`,
//! resolving `%h` to the home folder.
//! A link a unit names stays,
//! the line names the link,
//! the unit file,
//! the line and what fixes the unit,
//! and `list` reports that kept link as drift with the same reason.
//! Nothing here reloads the service manager.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-systemd-units-that-name-a-link.ts
//! type UnitMention = { unitFile: string; lineNumber: number; line: string };
//! export function theUnitThatNames(ctx: Context, link: string): UnitMention | undefined;
//! export function theLineThatKeepsTheLink(link: string, mention: UnitMention, program: string, distributionPath?: string): string;
//! export function theDriftReason(link: string, mention: UnitMention, program: string, distributionPath?: string): string;
//! ```

/// Imports `fs` from `std`,
/// which reads the unit folders and files.
use std::fs;
/// Imports `OsStrExt` from `std::os::unix::ffi`,
/// which lends an operating-system text's bytes so a path is spelled without a lossy loss of bytes.
use std::os::unix::ffi::OsStrExt;
/// Imports `Path` and `PathBuf` from `std::path`,
/// where `PathBuf` is the owning sibling of the borrowed `Path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `Context` from `super::context`,
/// which carries the injected environment and the scope's home folder.
use super::context::Context;
/// Imports `user_unit_directory` from `super::scope`,
/// which is the folder `chromapm setup` already writes a user unit into.
use super::scope::user_unit_directory;
/// Imports `primary` from `super::system_packages`,
/// which says which program a declared alias runs.
use super::system_packages::primary;
/// Imports `shown_in_a_sentence` from `crate::a_path_in_a_printed_line`,
/// which shows a path or text with its invisible characters escaped.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The most bytes of one unit file this tool reads.
/// Why:
/// Installed user units are a few lines each and the crate's lock bound is 4 MiB,
/// so a unit larger than the same bound is not read at all rather than read without end
/// (owner's rule `LQM`; the bound mirrors `THE_LOCK_BYTES` of `links_and_launchers`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_UNIT_BYTES = 4 * 1024 * 1024;
/// ```
const THE_UNIT_BYTES: u64 = 4 * 1024 * 1024;

/// What:
/// The system-wide folder a user manager also reads unit files from.
/// Why:
/// The task names `/etc/systemd/user` beside the account's own folder,
/// because a unit installed there by the distribution can also name an exposure link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SYSTEM_USER_UNIT_FOLDER = '/etc/systemd/user';
/// ```
const THE_SYSTEM_USER_UNIT_FOLDER: &str = "/etc/systemd/user";

/// What:
/// One unit file and the line of it that names a link's path.
/// Why:
/// The line a run prints says which file and which line a person must change,
/// so the number and the line's text travel together with the file's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnitMention = { unitFile: string; lineNumber: number; line: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct UnitMention {
    /// The unit file that names the link.
    pub(super) unit_file: PathBuf,
    /// The line number in that file, counted from one.
    pub(super) line_number: usize,
    /// The line's own text.
    pub(super) line: String,
}

/// What:
/// The failure sentence for a folder or unit file this run could not read.
/// Why:
/// Every read in this module answers the same sentence shape,
/// and one builder keeps the shown folder and the kernel's words together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aReadingFailure(path: string, error: Error): string { return `cannot read ${path}: ${error}`; }
/// ```
fn a_reading_failure(
    path: &Path,
    error: &std::io::Error,
) -> String {
    return format!("cannot read {}: {error}", shown_in_a_sentence(path));
}

/// What:
/// The exact text of a path's bytes,
/// with no byte replaced.
/// Why:
/// A unit names bytes and the link's path may hold bytes that are no text;
/// lossy text would spell a different path and miss the unit that names the link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathText(path: string): string { return path; }
/// ```
fn path_text(path: &Path) -> String {
    // What: `.as_os_str().as_bytes()` lends the path's bytes and `String::from_utf8_lossy` makes text;
    // `.into_owned()` makes that text owned, since the borrow cannot outlive the call.
    // Why: The list of spellings outlives this conversion.
    let bytes: &[u8] = path.as_os_str().as_bytes();
    return String::from_utf8_lossy(bytes).into_owned();
}

/// What:
/// Shows text that is no path under the rule a printed path obeys.
/// Why:
/// A unit's line is the account's own text and could hold a terminal escape,
/// and a printed line must keep it from adding a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shownText(text: string): string { return shownInASentence(text); }
/// ```
fn shown_text(text: &str) -> String {
    // What: `Path::new(text)` borrows the text as a path for the one rule that takes a path.
    // Why: That rule only reads bytes, so reusing it shows a unit's line the same way as a path.
    return shown_in_a_sentence(Path::new(text));
}

/// What:
/// The folders this tool reads unit files from.
/// Why:
/// The task names the account's user folder, the system user folder and the runtime's transient folder;
/// only the runtime folder needs the environment variable that names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theUnitFolders(ctx: Context): string[] { ... }
/// ```
fn the_unit_folders(ctx: &Context) -> Vec<PathBuf> {
    // What: the list begins with the account's own user unit folder, then the system-wide one.
    // Why: Every installed private unit lives there, and a distribution unit lives under the system path.
    let mut folders: Vec<PathBuf> = vec![user_unit_directory(ctx.env, &ctx.scope.home)];
    folders.push(PathBuf::from(THE_SYSTEM_USER_UNIT_FOLDER));
    // What: the runtime's transient folder, when the environment names the runtime directory.
    // Why: A transient unit of this account lives there rather than in the config folder.
    if let Some(runtime) = ctx.env.get("XDG_RUNTIME_DIR") {
        folders.push(PathBuf::from(runtime).join("systemd").join("transient"));
    }
    return folders;
}

/// What:
/// The unit files directly in `folder`, and the files of a `*.d` drop-in folder inside it.
/// Why:
/// A manager reads unit files from the folder and drop-in overrides from a `.d` folder beside them,
/// and a folder that is not there answers no files rather than a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theUnitFilesIn(folder: string): string[] { ... }
/// ```
fn the_unit_files_in(folder: &Path) -> Result<Vec<PathBuf>, String> {
    // What: `fs::read_dir(folder)` lists the folder, and `NotFound` means no unit folder exists there.
    // Why: A fresh account has no `systemd/user` folder and that is not a fault.
    let entries = match fs::read_dir(folder) {
        Ok(read) => read,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(a_reading_failure(folder, &error)),
    };
    // What: the files collected from this folder and its drop-in folders.
    // Why: They are sorted before the caller walks them, so the report reads the same on every run.
    let mut files: Vec<PathBuf> = Vec::new();
    for listed in entries {
        // What: one directory entry, or the unreadable-folder sentence.
        // Why: An iterator error is the same unreadable folder as the open above.
        let entry = listed.map_err(|error| return a_reading_failure(folder, &error))?;
        // What: the entry's full path and whether its name ends in `.d`.
        // Why: Metadata follows a unit file that is a symbolic link, and the name finds a drop-in folder.
        let path: PathBuf = entry.path();
        let is_drop_in: bool = entry.file_name().as_bytes().ends_with(b".d");
        let metadata = match fs::metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(a_reading_failure(&path, &error)),
        };
        if metadata.is_file() {
            files.push(path);
            continue;
        }
        if !metadata.is_dir() || !is_drop_in {
            continue;
        }
        // What: the drop-in folder's entries, or nothing when it vanished between the two reads.
        // Why: A `.d` folder holds override files, and a vanished one is no file to read.
        let inner = match fs::read_dir(&path) {
            Ok(read) => read,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(a_reading_failure(&path, &error)),
        };
        for child in inner {
            let child = child.map_err(|error| return a_reading_failure(&path, &error))?;
            let child_path: PathBuf = child.path();
            if fs::metadata(&child_path).is_ok_and(|found| return found.is_file()) {
                files.push(child_path);
            }
        }
    }
    files.sort();
    return Ok(files);
}

/// What:
/// One unit file's text, read under the file-size bound.
/// Why:
/// A unit file a person or another program can write still must not be read without end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theUnitText(path: string): string { ... }
/// ```
fn the_unit_text(path: &Path) -> Result<String, String> {
    let metadata = match fs::metadata(path) {
        Ok(found) => found,
        Err(error) => return Err(a_reading_failure(path, &error)),
    };
    if metadata.len() > THE_UNIT_BYTES {
        return Err(format!(
            "{} is larger than {THE_UNIT_BYTES} bytes, so its lines are not read",
            shown_in_a_sentence(path)
        ));
    }
    let bytes: Vec<u8> = match fs::read(path) {
        Ok(read) => read,
        Err(error) => return Err(a_reading_failure(path, &error)),
    };
    // What: `String::from_utf8_lossy` turns the bytes into text and `.into_owned()` makes it owned.
    // Why: A unit's lines are compared as text, and a byte that is no text still leaves the rest readable.
    return Ok(String::from_utf8_lossy(&bytes).into_owned());
}

/// What:
/// Every spelling of a link's path this tool compares a unit's line against:
/// the path as it was given and, when its parent resolves elsewhere through a symbolic link,
/// the parent's physical spelling.
/// Why:
/// This account's `/home` may be a link to `var/home`,
/// so a unit naming the physical path and a link stored under the given path are the same link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLinkSpellings(link: string): string[] { ... }
/// ```
fn the_link_spellings(link: &Path) -> Vec<String> {
    // What: the given spelling of the link's path.
    // Why: That is the spelling an install's own line prints and most units use.
    let mut spellings: Vec<String> = vec![path_text(link)];
    // What: the parent folder's physical spelling joined with the link's own name.
    // Why: A unit can name one link two ways across a symlink, and both name this link.
    if let Some(parent) = link.parent()
        && let Ok(physical_parent) = fs::canonicalize(parent)
        && let Some(name) = link.file_name()
    {
        let physical: String = path_text(&physical_parent.join(name));
        if !spellings.contains(&physical) {
            spellings.push(physical);
        }
    }
    return spellings;
}

/// What:
/// The home folder's spellings this tool expands `%h` to.
/// Why:
/// A unit's `%h` is the home folder, and a home that is a symbolic link has a second physical spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theHomeSpellings(home: string): string[] { ... }
/// ```
fn the_home_spellings(home: &Path) -> Vec<String> {
    // What: the home folder as the environment gave it.
    // Why: That is what systemd expands `%h` to for this run's account.
    let mut homes: Vec<String> = vec![path_text(home)];
    if let Ok(physical) = fs::canonicalize(home) {
        let text: String = path_text(&physical);
        if !homes.contains(&text) {
            homes.push(text);
        }
    }
    return homes;
}

/// What:
/// One line with every `%h` replaced by `home`, and `%%` read as one literal `%`.
/// Why:
/// Systemd expands `%h` to the home folder and `%%` to one percent sign,
/// and a reader that compared the raw line would miss a unit naming the link through `%h`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expandedByHome(line: string, home: string): string { ... }
/// ```
fn expanded_by_home(
    line: &str,
    home: &str,
) -> String {
    let mut expanded: String = String::new();
    let mut characters = line.chars();
    while let Some(character) = characters.next() {
        if character != '%' {
            expanded.push(character);
            continue;
        }
        match characters.next() {
            Some('%') => expanded.push('%'),
            Some('h') => expanded.push_str(home),
            Some(other) => {
                expanded.push('%');
                expanded.push(other);
            }
            None => expanded.push('%'),
        }
    }
    return expanded;
}

/// What:
/// Whether `text` holds `path` as one whole path,
/// never as a prefix or a part of a longer name.
/// Why:
/// A unit naming `.../node-extra` does not name the link `.../node`,
/// and keeping a link on a prefix match would keep every link whose name begins another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aWholePathIn(text: string, path: string): boolean { ... }
/// ```
fn a_whole_path_in(
    text: &str,
    path: &str,
) -> bool {
    if path.is_empty() {
        return false;
    }
    for (at, _) in text.match_indices(path) {
        let before: Option<char> = text[..at].chars().next_back();
        let after: Option<char> = text[at + path.len()..].chars().next();
        let before_is_boundary = before.is_none_or(|character| {
            return !(character.is_alphanumeric()
                || character == '_'
                || character == '.'
                || character == '/');
        });
        let after_is_boundary = after.is_none_or(|character| {
            return !(character.is_alphanumeric()
                || character == '_'
                || character == '.'
                || character == '-'
                || character == '/');
        });
        if before_is_boundary && after_is_boundary {
            return true;
        }
    }
    return false;
}

/// What:
/// Whether any spelling of the link's path, after any home expansion of the line, stands as a whole path in `line`.
/// Why:
/// One unit line is compared against the spellings of both the link and `%h`,
/// and one answer says whether they meet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLineNamesTheLink(line: string, spellings: string[], homes: string[]): boolean { ... }
/// ```
fn the_line_names_the_link(
    line: &str,
    spellings: &[String],
    homes: &[String],
) -> bool {
    for home in homes {
        let expanded: String = expanded_by_home(line, home);
        for spelling in spellings {
            if a_whole_path_in(&expanded, spelling) {
                return true;
            }
        }
    }
    return false;
}

/// What:
/// The first unit file and line of the account's unit folders that names `link`,
/// or nothing when no unit names it,
/// or the reason the unit folders could not be read.
/// Why:
/// A removal asks this immediately before it takes a link away,
/// so no unit the account has can be broken by the removal,
/// and an unreadable folder is a refusal to guess rather than a green light.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theUnitThatNames(ctx: Context, link: string): UnitMention | undefined { ... }
/// ```
pub(super) fn the_unit_that_names(
    ctx: &Context,
    link: &Path,
) -> Result<Option<UnitMention>, String> {
    let spellings: Vec<String> = the_link_spellings(link);
    let homes: Vec<String> = the_home_spellings(&ctx.scope.home);
    for folder in the_unit_folders(ctx) {
        let files: Vec<PathBuf> = the_unit_files_in(&folder)?;
        for file in files {
            let text: String = the_unit_text(&file)?;
            for (index, line) in text.lines().enumerate() {
                if the_line_names_the_link(line, &spellings, &homes) {
                    return Ok(Some(UnitMention {
                        unit_file: file,
                        line_number: index + 1,
                        line: line.to_string(),
                    }));
                }
            }
        }
    }
    return Ok(None);
}

/// What:
/// The repair a printed line names for a unit that names an exposure link:
/// call the program by name,
/// or name the distribution's own path of it,
/// in that unit.
/// Why:
/// The owner's answer is that callers naming such a link call the tool by name,
/// and a distribution tool whose link chromapm no longer makes is found on `PATH` under its name or its distribution path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRepair(program: string, distributionPath?: string): string { ... }
/// ```
fn the_repair(
    program: &str,
    distribution_path: Option<&Path>,
) -> String {
    return match distribution_path {
        Some(path) => format!(
            "name the program {program} by name or by the distribution's path {} in that unit",
            shown_in_a_sentence(path)
        ),
        None => format!("name the program {program} by name in that unit"),
    };
}

/// What:
/// The line a rebuild prints for an exposure link it keeps because a unit names it.
/// Why:
/// The line names the link, the unit file, the line's number and text, and what fixes the unit,
/// which is what a person needs to change the unit and let the next install remove the link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theLineThatKeepsTheLink(link: string, mention: UnitMention, program: string, distributionPath?: string): string
/// ```
pub(super) fn the_line_that_keeps_the_link(
    link: &Path,
    mention: &UnitMention,
    program: &str,
    distribution_path: Option<&Path>,
) -> String {
    return format!(
        "left the exposure link {} alone because the unit file {} names it on line {} ({}); {}",
        shown_in_a_sentence(link),
        shown_in_a_sentence(&mention.unit_file),
        mention.line_number,
        shown_text(&mention.line),
        the_repair(program, distribution_path)
    );
}

/// What:
/// The reason a `list` drift line gives for a link that stays because a unit names it.
/// Why:
/// `list` reports the kept link as drift with the same unit file, line and fix,
/// or a person sees drift without the place to change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theDriftReason(link: string, mention: UnitMention, program: string, distributionPath?: string): string
/// ```
pub(super) fn the_drift_reason(
    link: &Path,
    mention: &UnitMention,
    program: &str,
    distribution_path: Option<&Path>,
) -> String {
    return format!(
        "the exposure link {} stays because the unit file {} names it on line {} ({}); {}",
        shown_in_a_sentence(link),
        shown_in_a_sentence(&mention.unit_file),
        mention.line_number,
        shown_text(&mention.line),
        the_repair(program, distribution_path)
    );
}

/// What:
/// The line a rebuild prints for an exposure link it keeps because the unit folders could not be read.
/// Why:
/// A folder this run cannot read proves no unit names no link,
/// so the link stays and the line says why rather than removing on a guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theLineForUnitsThisRunCannotRead(link: string, why: string): string
/// ```
pub(super) fn the_line_for_units_this_run_cannot_read(
    link: &Path,
    why: &str,
) -> String {
    return format!(
        "left the exposure link {} alone: its systemd user unit files could not be read: {why}",
        shown_in_a_sentence(link)
    );
}

/// What:
/// The program name a link called `name` runs and, when a selected system tool declares it,
/// the distribution's own path of that program.
/// Why:
/// The repair line tells a person to name the program by name or by the distribution's path,
/// and a link for an alias such as `pn` runs its primary `pnpm` rather than its own name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theProgramAndDistributionPath(ctx: Context, name: string): [string, string | undefined]
/// ```
pub(super) fn the_program_and_distribution_path(
    ctx: &Context,
    name: &str,
) -> (String, Option<PathBuf>) {
    for tool in ctx.tools {
        if !tool.declaration.bins.iter().any(|bin| return bin == name) {
            continue;
        }
        let program: String = primary(tool, name).to_string();
        if let Some(directory) = ctx.scope.system_tools.get(&tool.declaration.id) {
            return (program.clone(), Some(directory.join(&program)));
        }
        return (program, None);
    }
    return (name.to_string(), None);
}
