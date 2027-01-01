//! What:
//!  The one question `chromapm cache-folders --folder <folder>`
//!  and the reading of its answer into the owner,
//!  kind and path of each folder.
//! Why:
//!  The worktree guard and the doctor both read chromapm's cache-folder answer,
//!  and neither spells a package manager's folder or answer format itself.
//!  Each caller keeps its own sentence about what it does not know when chromapm cannot answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const folders = cacheFolders(folder, searchPath, startDirectory);
//! ```

/// Import the borrowed operating-system text the search path is.
use std::ffi::OsStr;
/// Import the owned operating-system text and its byte constructor.
use std::ffi::OsString;
/// Import the byte-to-`OsString` constructor for a decoded non-UTF-8 path.
use std::os::unix::ffi::OsStringExt;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the child process builder and the null standard input.
use std::process::{
    Command,
    Stdio,
};
/// Import the shared ceiling for one plumbing question a program answers.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::PLUMBING_STEP_CEILING;
/// Import the one lookup of the chromapm program the wrapper uses everywhere.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_toolchain::install::find_chromapm_for_folder;
/// Import the bounded capture of another program's output.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;

/// What:
///  One folder chromapm named,
///  with the owner and kind it printed.
/// Why:
///  The guard exempts every folder chromapm names,
///  and the doctor picks the one whose kind is `store`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CacheFolder = { owner: string; kind: string; path: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct CacheFolder {
    /// The package manager or tool that owns the folder.
    pub owner: String,
    /// What the folder holds,
    ///  such as `cache`,
    ///  `store` or `build`.
    pub kind: String,
    /// The folder's path with chromapm's percent encoding decoded.
    pub path: PathBuf,
}

/// What:
///  Ask `chromapm cache-folders --folder <folder>` and read its answer.
/// Why:
///  Chromapm owns every package manager's folder rule and answer format,
///  so one reader serves both the guard and the doctor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cacheFolders(folder: string, searchPath?: string, startDirectory: { path?: string; error?: string }): CacheFolder[];
/// ```
///
/// # Errors
/// Chromapm was not found,
/// refused the question,
/// failed,
/// or answered a shape this reader refuses.
pub(crate) fn cache_folders(
    folder: &Path,
    search_path: Option<&OsStr>,
    start_directory: &Result<PathBuf, String>,
) -> Result<Vec<CacheFolder>, String> {
    let Some(program): Option<PathBuf> =
        find_chromapm_for_folder(folder, search_path, start_directory)
    else {
        return Err(String::from("chromapm was not found"));
    };
    let mut command: Command = Command::new(program.as_path());
    command
        .arg("cache-folders")
        .arg("--folder")
        .arg(folder)
        .stdin(Stdio::null());
    if let Ok(directory) = start_directory {
        command.current_dir(directory.as_path());
    }
    let output: std::process::Output =
        match output_of_within_bound(&mut command, PLUMBING_STEP_CEILING) {
            Ok(output) => output,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Err(String::from("chromapm was not found"));
            }
            Err(error) => {
                return Err(format!(
                    "chromapm cache-folders --folder {} could not be run ({error})",
                    folder.display()
                ));
            }
        };
    if output.status.success() {
        return folders_from_answer(folder, output.stdout.as_slice());
    }
    if output.status.code() == Some(2) {
        return Err(String::from(
            "chromapm is too old to answer cache-folders; update chromapm and run the command again",
        ));
    }
    let reason: String = failure_line(output.stderr.as_slice(), output.stdout.as_slice());
    let status: String = match output.status.code() {
        Some(code) => code.to_string(),
        None => String::from("signal"),
    };
    return Err(format!(
        "chromapm cache-folders --folder {} failed ({status}): {reason}",
        folder.display()
    ));
}

/// What:
///  One failure line from chromapm's standard error or standard output with breaks turned into spaces.
/// Why:
///  Every caller's notice is one complete line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reason = failureLine(stderr, stdout).trim().replace(/\s+/g, ' ');
/// ```
fn failure_line(
    stderr: &[u8],
    stdout: &[u8],
) -> String {
    let bytes: &[u8] = if stderr.iter().all(u8::is_ascii_whitespace) {
        stdout
    } else {
        stderr
    };
    let text: String = String::from_utf8_lossy(bytes).into_owned();
    return text.split_whitespace().collect::<Vec<&str>>().join(" ");
}

/// What:
///  The folders of chromapm's tab-separated answer,
///  with each path's percent encoding decoded.
/// Why:
///  Chromapm writes one line per folder with its owner,
///  kind and percent-encoded path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function foldersFromAnswer(folder: string, answer: Buffer): CacheFolder[];
/// ```
fn folders_from_answer(
    folder: &Path,
    answer: &[u8],
) -> Result<Vec<CacheFolder>, String> {
    let mut folders: Vec<CacheFolder> = Vec::new();
    for line in answer.split(is_answer_line_break) {
        if line.is_empty() {
            continue;
        }
        let mut fields = line.split(is_tab);
        let (Some(owner), Some(kind), Some(encoded), None) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            return Err(format!(
                "chromapm cache-folders --folder {} answered a line that is not owner, kind and path",
                folder.display()
            ));
        };
        let decoded: Vec<u8> = match percent_decoded(encoded) {
            Ok(found) => found,
            Err(reason) => {
                return Err(format!(
                    "chromapm cache-folders --folder {} answered {reason}",
                    folder.display()
                ));
            }
        };
        folders.push(CacheFolder {
            owner: String::from_utf8_lossy(owner).into_owned(),
            kind: String::from_utf8_lossy(kind).into_owned(),
            path: PathBuf::from(OsString::from_vec(decoded)),
        });
    }
    return Ok(folders);
}

/// What:
///  Whether one byte ends a line of chromapm's answer.
/// Why:
///  The answer is one tab-separated line for each folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAnswerLineBreak = (byte: number): boolean => byte === 0x0a;
/// ```
fn is_answer_line_break(byte: &u8) -> bool {
    return *byte == b'\n';
}

/// What:
///  Whether one byte separates the fields of one answer line.
/// Why:
///  Chromapm puts the owner,
///  kind and path in three tab-separated fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isTab = (byte: number): boolean => byte === 0x09;
/// ```
fn is_tab(byte: &u8) -> bool {
    return *byte == b'\t';
}

/// What:
///  One percent-encoded path from chromapm's answer,
///  as its original bytes.
/// Why:
///  A path may hold a space or a byte that is no UTF-8,
///  and chromapm encodes those.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytes = percentDecoded(encoded);
/// ```
fn percent_decoded(encoded: &[u8]) -> Result<Vec<u8>, String> {
    let mut decoded: Vec<u8> = Vec::new();
    let mut index: usize = 0;
    while index < encoded.len() {
        if encoded[index] != b'%' {
            decoded.push(encoded[index]);
            index += 1;
            continue;
        }
        let Some((first, second)) = encoded.get(index + 1).zip(encoded.get(index + 2)) else {
            return Err(String::from("a path with an incomplete percent escape"));
        };
        decoded.push((hex_digit(*first)? << 4) | hex_digit(*second)?);
        index += 3;
    }
    return Ok(decoded);
}

/// What:
///  The value of one hexadecimal digit byte.
/// Why:
///  Percent-decoding refuses a byte that is not a hexadecimal digit instead of guessing a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value = hexDigit(byte); // throws when not [0-9a-fA-F]
/// ```
fn hex_digit(byte: u8) -> Result<u8, String> {
    return match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        _ => Err(String::from(
            "a path with a percent escape that is not hexadecimal",
        )),
    };
}
