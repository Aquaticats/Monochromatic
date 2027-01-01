//! What:
//! The launcher records that stand beside a toolchain launcher:
//! a JSON object whose `real` field names the program the launcher starts.
//! Why:
//! A launcher can start either a shadow or a regular tool.
//! The program its record names determines which one will run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function shadowBehind(candidate: string): string | undefined { /* follow .launch records up to MAX_LAUNCHER_HOPS */ }
//! ```
/// Imports the owned operating-system text type,
/// which carries a marker value that need not be valid UTF-8.
use std::ffi::OsString;
/// Imports the file-system module that reads the record.
use std::fs;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the reader for the identity section.
use super::elf_section::identity_of_open_file;

/// The suffix of the record the toolchain writes beside a launcher (`package/chromapm/cli/README.md`,
/// section "The launcher").
pub const LAUNCH_RECORD_SUFFIX: &str = ".launch";

/// How many launchers in a row are followed before the chain counts as one that never reaches a program.
/// The toolchain makes one launcher per tool and a launcher names a program,
/// so a chain of two is already unusual;
/// a longer one is a loop of records.
/// Delegated pick under the owner's rule that nothing waits without end;
/// not a measurement.
pub const MAX_LAUNCHER_HOPS: usize = 8;

/// What:
/// `fn record_target(program: &Path) -> Option<PathBuf>` is the program that the launcher record beside `program` names,
/// when there is one,
/// and a `real` field written as a relative path names a file in the folder the record lies in.
/// Why:
/// The toolchain puts a launcher between a link and a tool.
/// The record beside it,
/// a JSON object with a `real` field,
/// names what it starts.
/// A launcher is judged by where it leads,
/// not by what it is.
/// The folder the record lies in is the only folder a relative name in it can mean:
/// the alternative is the folder this process happens to stand in,
/// which made the resolve fail and the launcher be started by its path (issue 6768).
/// An unreadable or unparsable record is not a launcher record.
fn record_target(program: &Path) -> Option<PathBuf> {
    let mut record_name: OsString = program.as_os_str().to_os_string();
    record_name.push(LAUNCH_RECORD_SUFFIX);
    let text: String = fs::read_to_string(PathBuf::from(record_name)).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    // What: `value.get("real")?` is the record's target field as a `serde_json::Value`, and `?` hands back `None`
    // when the record holds no such field; `.as_str()?` is that value as text, `None` when it is any other JSON type,
    // and `PathBuf::from(named)` copies the text into the owning path type.
    // Why: The record names a program as text, and a record whose field is missing or not text is no launcher record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = record.real;
    // if (typeof named !== 'string') return undefined;
    // const written: string = named;
    // ```
    let named: &str = value.get("real")?.as_str()?;
    let written: PathBuf = PathBuf::from(named);
    // What: `.is_absolute()` asks whether the written path starts at the file system's root (`/pnpm-shadow`), as opposed
    // to starting anywhere else (`pnpm-shadow`, `../pnpm-shadow`).
    // Why: A path written from the root means the same thing in every folder, so it is handed on as it stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isAbsolute(written)) return written;
    // ```
    if written.is_absolute() {
        // What: `return Some(written)` hands the whole path back inside the present variant of `Option`.
        // Why: The name needs no folder put in front of it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return written;
        // ```
        return Some(written);
    }
    // What: `program.parent()` is the folder holding the program this record lies beside, or `None` when the path has no
    // folder in it at all; `?` turns that `None` into this function's `None`.
    // Why: The record's name is the launcher's name plus `.launch`, so the folder the record lies in is the launcher's
    // own folder, and `parent()` is how that folder is named here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = dirnameOrUndefined(program);
    // if (folder === undefined) return undefined;
    // ```
    let folder: &Path = program.parent()?;
    // What: `folder.join(written)` puts the relative name at the end of that folder and adds the separator.
    // Why: A relative name in a record can only mean a file beside that record, and joining the two makes the path
    // the next resolve reads, whatever folder this process stands in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(folder, written);
    // ```
    return Some(folder.join(written));
}

/// What:
/// `pub fn shadow_behind(candidate: &Path) -> Option<String>` is the identity of the shadow that starting `candidate` would start,
/// when it would:
/// the candidate itself,
/// or the program a launcher record leads to,
/// through further launchers up to `MAX_LAUNCHER_HOPS`.
/// Why:
/// A path or a version says nothing about what a file is.
/// A candidate that leads to a shadow is skipped without being started.
/// A chain of records that never ends counts as leading to a shadow (it would start launchers without end).
/// A file that cannot be opened or a record that names a missing file is "cannot tell":
/// the arrival marker is the backstop for what this cannot see.
pub fn shadow_behind(candidate: &Path) -> Option<String> {
    let (identity, _) = shadow_at(fs::canonicalize(candidate).ok()?)?;
    return Some(identity);
}

/// What:
/// `shadow_at` starts with the resolved PATH entry.
/// The identity comes with the final resolved path when a file supplied it.
/// An overlong chain has a reason to skip it and no final program.
/// Why:
/// A second copy reports the same name and version as the running shadow.
/// Only a launcher that leads to this executable deserves the advice to keep the entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shadowAt(resolved: string): [string, string | undefined] | undefined
/// ```
pub(crate) fn shadow_at(mut resolved: PathBuf) -> Option<(String, Option<PathBuf>)> {
    for hop in 0..=MAX_LAUNCHER_HOPS {
        let Some(target) = record_target(&resolved) else {
            let file: fs::File = fs::File::open(&resolved).ok()?;
            return Some((identity_of_open_file(&file)?, Some(resolved)));
        };
        // Count records followed. At the bound the next record already proves the chain too long.
        if hop == MAX_LAUNCHER_HOPS {
            break;
        }
        resolved = fs::canonicalize(target).ok()?;
    }
    return Some((
        format!("a chain of more than {MAX_LAUNCHER_HOPS} launchers that never reaches a program"),
        None,
    ));
}

/// Whether a launcher record stands beside the program once its path is resolved,
/// which makes the program a launcher whose own bytes name no tool.
pub(super) fn has_launcher_record(program: &Path) -> bool {
    return match fs::canonicalize(program) {
        Ok(resolved) => record_target(&resolved).is_some(),
        Err(_) => false,
    };
}

/// What:
/// `pub fn identity_of_open_file_unless_launcher(file: &fs::File, program: &Path) -> Option<String>` is the identity of the shadow that
/// starting `program` would start,
/// judged on the open file when no launcher record stands beside the path and by where the record leads when one does.
/// Why:
/// A launcher is a copy of `chromapm`.
/// Its record identifies the tool it starts.
/// Without a record the open file is the whole answer,
/// and it is the file that is about to be started.
///
/// `has_record` is the answer of `has_launcher_record` for `program`,
/// which the caller asks once and also needs itself,
/// so that a start looks for the record one time.
pub fn identity_of_open_file_unless_launcher(
    file: &fs::File,
    program: &Path,
    has_record: bool,
) -> Option<String> {
    if has_record {
        return shadow_behind(program);
    }
    return identity_of_open_file(file);
}
