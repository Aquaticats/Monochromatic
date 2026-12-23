//! What:
//!  Round six of the crate split:
//!  re-export lines outside a folder's `mod.rs`,
//!  counted over the crate and every standing lifted package.
//! Why:
//!  A re-export that left the crate with its file stays a finding in the package's own files,
//!  and a package folder with no declared manifest is read as not there.
//!  Captured from `package/git-policy/cli/bin/the-crate-split-rounds-left-code-readings.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { roundSix } from './the-crate-split-rounds-left-code-readings.ts';
//! ```

/// Import the lifted-package names reader.
use crate::split_lifted_crate_names_library_names::library_manifest_path_of;
/// Import the shared reading records and predicates.
use crate::split_placement_inputs::{
    CrateSources,
    ReadReading,
    ReadingContext,
    RoundReading,
    SplitPlacementInputsError,
    is_directory,
    manifest_stands,
    source_root_of,
};
/// Import the re-export line counter.
use crate::split_library_source_rounds_re_export_lines::re_export_lines_of;
/// Import the lifted source reader and file filter.
use crate::split_library_source_rounds_lifted_sources::{
    lifted_library_files_of,
    read_lifted_library_sources,
};
/// Import the shared line and path helpers.
use crate::split_syntax_in_code_lines::{
    first_few,
    last_segment_of,
    name_in_tree,
};

/// The sentence every round six line ends with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNREAD_RE_EXPORTS = 'it reads a pub use in a lib.rs, ...';
/// ```
pub const UNREAD_RE_EXPORTS: &str = "it reads a pub use in a lib.rs, the crate's root or a lifted package's, and not one inside a mod.rs";
/// The one file name a re-export is left alone in.
///
/// What:
///     `mod.rs`,
///     the file name of a folder's index;
///     its sibling `lib.rs` is the crate root the round does read.
/// Why:
///     a folder's index may re-export its children,
///     so a file with this last segment is skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reExportsLeftAloneIn = 'mod.rs';
/// ```
const RE_EXPORTS_LEFT_ALONE_IN: &str = "mod.rs";

/// What:
///  One file of a place round six counts,
///  named as the printed line names it.
/// Why:
///  Crate files are named under the source folder and package files under the repository root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FileOfAPlace = { readonly named: string; readonly text: string };
/// ```
struct FileOfAPlace {
    /// The file's printed name.
    named: String,
    /// The file's whole text.
    text: String,
}

/// What:
///  One place's re-export lines and the files that hold one.
/// Why:
///  The printed reason names each place's counts and first few holding files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReExportsOfAPlace = { readonly lines: number; readonly files: readonly string[] };
/// ```
struct ReExportsOfAPlace {
    /// How many re-export lines the place holds.
    lines: usize,
    /// The holding files in walk order.
    files: Vec<String>,
}

/// Count the re-export lines of one place and collect its holding files.
///
/// What:
///     sums the `pub use` lines of every file
///     and lists the files that hold at least one;
///     its sibling a crate-wide total would lose which files carry the re-exports.
/// Why:
///     the round's printed reason names each place's count and its first few holding files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reExportsOfAPlace(files: FileOfAPlace[]): ReExportsOfAPlace {
///   const holding = files.filter((file) => reExportLinesOf(file.text) > 0);
///   return { lines: holding.reduce((total, file) => total + reExportLinesOf(file.text), 0), files: holding.map((file) => file.named) };
/// }
/// ```
fn re_exports_of_a_place(files: &[FileOfAPlace]) -> ReExportsOfAPlace {
    // The count and holding files found so far.
    let mut lines: usize = 0;
    let mut holding: Vec<String> = Vec::new();
    for file in files {
        let here: usize = re_export_lines_of(file.text.as_str());
        if here == 0 {
            continue;
        }
        lines += here;
        holding.push(file.named.clone());
    }
    return ReExportsOfAPlace {
        lines,
        files: holding,
    };
}

/// Whether one file's last segment names a folder index the round leaves alone.
///
/// What:
///     compares the path's last segment with `mod.rs`;
///     its sibling a full-path check would also skip a folder named `mod.rs`.
/// Why:
///     a folder's index may re-export its children,
///     while any other file may not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isLeftAlone(path: string): boolean { return lastSegmentOf(path) === 'mod.rs'; }
/// ```
fn is_left_alone(path: &std::path::Path) -> bool {
    return last_segment_of(path) == RE_EXPORTS_LEFT_ALONE_IN;
}

/// What:
///  Round six,
///  `refactor/git-policy-cli-split-flat-re-exports`:
///  step 6's deletion of flat re-exports.
/// Why:
///  Done means no file but a folder's `mod.rs` re-exports another file's name in the crate or any lifted package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reading = await roundSix({ ...context, sources });
/// ```
pub fn round_six(
    context: &ReadingContext,
    sources: &CrateSources,
) -> Result<RoundReading, SplitPlacementInputsError> {
    // The folder the crate's sources sit in.
    let source_root = source_root_of(context);
    // Every lifted library's own sources,
    // read where the decision names them.
    let libraries = read_lifted_library_sources(context)?;
    // Every file those packages hold,
    // with its library and text.
    let package_files = lifted_library_files_of(&libraries);
    // The crate files the round counts, in walk order.
    let mut crate_place_files: Vec<FileOfAPlace> = Vec::new();
    for path in &sources.sources {
        if is_left_alone(path) {
            continue;
        }
        let text: String = sources
            .texts
            .get(path)
            .cloned()
            .unwrap_or_default();
        crate_place_files.push(FileOfAPlace {
            named: name_in_tree(&source_root, path),
            text,
        });
    }
    // The package files the round counts, in lift and walk order.
    let mut package_place_files: Vec<FileOfAPlace> = Vec::new();
    for file in &package_files {
        if is_left_alone(&file.file) {
            continue;
        }
        package_place_files.push(FileOfAPlace {
            named: name_in_tree(&context.root, &file.file),
            text: file.text.clone(),
        });
    }
    // Each place's counts and holding files.
    let crate_place = re_exports_of_a_place(&crate_place_files);
    let package_place = re_exports_of_a_place(&package_place_files);
    // The package folders that stand with no manifest declaring a package.
    let mut folders_no_package_declares: Vec<String> = Vec::new();
    for one in &libraries {
        if !one.sources.is_empty() || !is_directory(&one.package_folder) {
            continue;
        }
        let manifest = library_manifest_path_of(&context.root, one.library.as_str());
        if !manifest_stands(&manifest)? {
            folders_no_package_declares
                .push(name_in_tree(&context.root, &one.package_folder));
        }
    }
    // The counts the sentence prints.
    let lines: usize = crate_place.lines + package_place.lines;
    let holding: usize = crate_place.files.len() + package_place.files.len();
    // The clauses of the printed reason.
    let mut said: Vec<String> = Vec::new();
    if lines == 0 {
        if package_files.is_empty() {
            said.push("no re-export stands outside a mod.rs".to_string());
        } else {
            said.push(format!(
                "no re-export stands outside a mod.rs, in {} files of the crate and {} files of the lifted packages",
                sources.sources.len(),
                package_files.len()
            ));
        }
    } else if package_files.is_empty() {
        said.push(format!(
            "{lines} re-export lines in {holding} files stand outside a mod.rs"
        ));
    } else {
        said.push(format!(
            "{lines} re-export lines in {holding} files stand outside a mod.rs: {} in {} files of the crate and {} in {} files of the lifted packages",
            crate_place.lines,
            crate_place.files.len(),
            package_place.lines,
            package_place.files.len()
        ));
        if !crate_place.files.is_empty() {
            said.push(format!(
                "first in the crate: {}",
                first_few(&crate_place.files)
            ));
        }
        if !package_place.files.is_empty() {
            said.push(format!(
                "first in the lifted packages: {}",
                first_few(&package_place.files)
            ));
        }
    }
    if !folders_no_package_declares.is_empty() {
        said.push(format!(
            "a package folder that holds no manifest declaring a package is read as not there: {}",
            first_few(&folders_no_package_declares)
        ));
    }
    return Ok(RoundReading {
        number: 6,
        round: "split-flat-re-exports".to_string(),
        done: lines == 0,
        read: ReadReading {
            count: sources.sources.len() + package_files.len(),
            noun: "source files".to_string(),
        },
        reason: format!("{}; {UNREAD_RE_EXPORTS}", said.join("; ")),
        tool_failure: None,
    });
}
