//! The stale-target check the planted-controls unit test runs over a crate source tree.
//!
//! What:
//!  Reports every control whose file is outside a crate's `src/`,
//!  absent,
//!  matched other than once,
//!  or whose named test function is absent from the Rust sources.
//! Why:
//!  A stale entry can no longer be planted and must be reported instead of silently skipped.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-controls.unit.test.ts: staleReasons
//! ```

/// Import the shared planted-evidence refusal type.
///
/// What:
///     `PlantedEvidenceError` keeps Node-style IO name and code for unreadable files.
///     Its sibling a bare string would lose those fields.
/// Why:
///     an unreadable source is thrown rather than taken for an absent one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw error;
/// ```
use crate::planted_evidence_error::PlantedEvidenceError;
/// Import the control record the check reads.
///
/// What:
///     `PlantedControl` owns the name,
///     relative file,
///     matched text and failing test name.
///     Its sibling a bare file list would lose the test name.
/// Why:
///     each stale reason names the control and the field that disagrees with the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// control: PlantedControl;
/// ```
use crate::planted_evidence_record::PlantedControl;
/// Import the typed edit refusal carrying the counted occurrences.
///
/// What:
///     `PlantedEditError::MatchesWrongCount` carries the plant name,
///     file and occurrence count.
///     Its sibling a string error would need parsing to recover the count.
/// Why:
///     the stale check reports the exact count apply_plant_edit observed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlantedEditError = { kind: 'matches-wrong-count'; occurrences: number };
/// ```
use git_policy_cli_container_tests::fuzz_controls_plant::PlantedEditError;
/// Import the reused occurrence counter and replacement rule.
///
/// What:
///     `apply_plant_edit` counts non-overlapping JavaScript split matches and applies replacement semantics.
///     Its sibling a second split counter would duplicate the port's generator rule.
/// Why:
///     the stale occurrence count must stay the same count the planting runner uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split(control.from).length - 1;
/// ```
use git_policy_cli_container_tests::fuzz_controls_plant::apply_plant_edit;
/// Import the shared no-link source tree walk.
///
/// What:
///     `source_tree_files` lists every regular `.rs` file without following `uses/` links.
///     Its sibling `std::fs::read_dir` recursion would follow links and loop.
/// Why:
///     the test sources are joined from one walk of the crate's source folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sourceTreeFiles } from './source-tree-files.ts';
/// ```
use git_policy_cli_container_tests::source_layout::source_tree_files;
/// Import the lifted libraries reader.
///
/// What:
///     `read_lifted_library_sources` returns each lifted library's package folder,
///     its sources,
///     and its texts;
///     it reads the one list in `layout-placement/the-libraries-the-split-lifts.json`.
///     Its sibling a list typed here would drift from the lift decision.
/// Why:
///     a control may name a file of a lifted package,
///     and its named test may stand there too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readLiftedLibrarySources } from './the-crate-split-rounds-left-sources-of-the-lifted-libraries.ts';
/// ```
use git_policy_cli_container_tests::source_layout_lifted_library_sources::read_lifted_library_sources;
/// Import filesystem reads and error kinds.
///
/// What:
///     `fs` provides direct file reads and `io` the missing-file error kind.
///     Its sibling `read_to_string` would treat invalid UTF-8 as an error instead of Node's replacement.
/// Why:
///     the check reads sources and control files as UTF-8 like the TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile } from 'node:fs/promises';
/// ```
use std::fs;
/// Import borrowed and owned path types.
///
/// What:
///     `Path` borrows the package root and `PathBuf` owns one joined file path.
///     Its sibling `String` paths would depend on the platform separator.
/// Why:
///     the check joins the package folder with each control's relative file.
use std::path::{
    Path,
    PathBuf,
};

/// List every stale target of one control table in control order.
///
/// What:
///     `stale_reasons` walks the package's `src` files,
///     joins their text with newlines,
///     and checks each control's file prefix,
///     presence,
///     match count and test function.
///     Its sibling returning only a boolean would hide which control and reason failed.
/// Why:
///     the unit test requires an empty list and reports every reason together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stale = controls.flatMap(control => staleReasonsFor(control));
/// ```
pub fn stale_reasons(
    package_directory: &Path,
    controls: &[PlantedControl],
) -> Result<Vec<String>, PlantedEvidenceError> {
    // What: `repository_root` is the repository root three folders above the program crate.
    // Why:  A control's file or test may stand in a lifted package at `package/<job>/core-rust`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const repositoryRoot = resolve(packageDirectory, '..', '..', '..');
    // ```
    let repository_root: PathBuf = package_directory.join("..").join("..").join("..");
    // What: Read every lifted library's sources through the shared decision-list reader.
    // Why:  The same list the split's own readers use finds the package a moved control names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lifted = await readLiftedLibrarySources({ root: repositoryRoot });
    // ```
    let lifted = match read_lifted_library_sources(repository_root.as_path()) {
        Ok(found) => found,
        Err(error) => {
            return Err(PlantedEvidenceError::verification(format!(
                "the lifted libraries could not be read: {error}"
            )));
        }
    };
    // What: `lifted_source_roots` holds the absolute `src` folder of every standing lifted package.
    // Why:  A repository-relative control file must lie below one of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const liftedSourceRoots = lifted.map((library) => library.sourceFolder);
    // ```
    let mut lifted_source_roots: Vec<PathBuf> = Vec::new();
    for library in lifted.iter() {
        lifted_source_roots.push(PathBuf::from(library.source_folder.as_str()));
    }
    // What: `source_root` is the package's `src` folder.
    // Why:  The TypeScript walk starts at `join(packageDirectory, 'src')`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = join(packageDirectory, 'src');
    // ```
    let source_root: PathBuf = package_directory.join("src");
    // What: Walk every regular file under the source root without links.
    // Why:  The linked uses folders would otherwise repeat every module many times.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files = await sourceTreeFiles({ root });
    // ```
    let files: Vec<PathBuf> = match source_tree_files(source_root.as_path()) {
        Ok(walked) => walked,
        Err(error) => return Err(PlantedEvidenceError::from_io(&error)),
    };
    // What: `sources` accumulates every Rust source file's text in walk order.
    // Why:  The test-function check searches this combined text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sources = (await Promise.all(files.filter(...).map(readFile))).join('\n');
    // ```
    let mut sources: String = String::new();
    let mut first_source: bool = true;
    for file in files.iter() {
        // What: `file_text` borrows the file path text to test its `.rs` suffix.
        // Why:  Only Rust source files join the searchable text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // files.filter((path) => path.endsWith('.rs'))
        // ```
        let file_text: String = file.to_string_lossy().into_owned();
        if !file_text.ends_with(".rs") {
            continue;
        }
        // What: Read one Rust source file as lossy UTF-8.
        // Why:  Node's UTF-8 decoding replaces invalid bytes instead of failing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await readFile(path, 'utf8');
        // ```
        let bytes: Vec<u8> = match fs::read(file.as_path()) {
            Ok(content) => content,
            Err(error) => return Err(PlantedEvidenceError::from_io(&error)),
        };
        // What: Insert the newline separator between files as JavaScript's join does.
        // Why:  A test function name must not accidentally span two file boundaries.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!first) sources += '\n';
        // ```
        if !first_source {
            sources.push('\n');
        }
        sources.push_str(String::from_utf8_lossy(bytes.as_slice()).as_ref());
        first_source = false;
    }
    // What: Append every lifted library's Rust source text to `sources`.
    // Why:  A control whose guard moved into a lifted package may name a test that stands there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const library of lifted) for (const source of library.sources) sources += `\n${library.texts.get(source)}`;
    // ```
    for library in lifted.iter() {
        for source in library.sources.iter() {
            let text: &str = match library.texts.get(source) {
                Some(found) => found.as_str(),
                None => "",
            };
            if !first_source {
                sources.push('\n');
            }
            sources.push_str(text);
            first_source = false;
        }
    }
    // What: `stale` collects every reason in control table order.
    // Why:  The unit test compares the whole list with an empty array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stale: string[] = [];
    // ```
    let mut stale: Vec<String> = Vec::new();
    for control in controls.iter() {
        // What: Resolve the control's file in the program crate or in a lifted package.
        // Why:  A control names a file under this crate's `src/`
        //       or one repository-relative path under a lifted package's `src/`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const controlPath = control.file.startsWith('package/') ? join(repositoryRoot, control.file) : join(packageDirectory, control.file);
        // ```
        let lifted_file: bool = control.file.starts_with("package/");
        let control_path: PathBuf = if lifted_file {
            repository_root.join(control.file.as_str())
        } else {
            package_directory.join(control.file.as_str())
        };
        // What: Reject a path that stands under neither this crate's `src/` nor a lifted package's.
        // Why:  A control edits only a source a crate in the tested image compiles.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!allowedSource(control.file, controlPath)) return [`${control.name}: ...`];
        // ```
        let mut allowed: bool = control.file.starts_with("src/");
        if lifted_file {
            allowed = false;
            for root in lifted_source_roots.iter() {
                if control_path.starts_with(root.as_path()) {
                    allowed = true;
                }
            }
        }
        if !allowed {
            stale.push(format!(
                "{}: its file {} is not under src/ of this crate or a lifted package",
                control.name, control.file
            ));
            continue;
        }
        // What: Read the control's file,
        //  treating only a missing file as a stale reason.
        // Why:
        //  An unreadable existing file throws instead of hiding its failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { text = await readFile(path, 'utf8'); }
        // catch (error) { if (isMissing(error)) return [`${control.name}: its file ...`]; throw error; }
        // ```
        let text: String = match fs::read(control_path.as_path()) {
            Ok(bytes) => String::from_utf8_lossy(bytes.as_slice()).into_owned(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                stale.push(format!(
                    "{}: its file {} does not stand in this crate or a lifted package",
                    control.name, control.file
                ));
                continue;
            }
            Err(error) => return Err(PlantedEvidenceError::from_io(&error)),
        };
        // What: Count the control's text matches through the shared edit rule.
        // Why:  The stale count and the planting runner share one occurrence definition.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const occurrences = text.split(control.from).length - 1;
        // ```
        let occurrences: i64 = match apply_plant_edit(
            control.name.as_str(),
            control.file.as_str(),
            text.as_str(),
            control.from.as_str(),
            "",
        ) {
            Ok(_replaced) => 1,
            Err(PlantedEditError::MatchesWrongCount {
                occurrences,
                ..
            }) => occurrences,
        };
        // What: Report a match count other than one.
        // Why:  A control must replace exactly one occurrence in the tested image.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (occurrences !== 1) stale.push(`${control.name}: its text occurs ${String(occurrences)} times in ${control.file}`);
        // ```
        if occurrences != 1 {
            stale.push(format!(
                "{}: its text occurs {} times in {}",
                control.name, occurrences, control.file
            ));
        }
        // What: Take the last test name segment after the final `::`.
        // Why:  Sources are searched for the function declaration by its leaf name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const test = control.failing.split('::').at(-1) ?? control.failing;
        // ```
        let test: &str = match control.failing.rsplit_once("::") {
            Some((_prefix, last)) => last,
            None => control.failing.as_str(),
        };
        // What: Form the declaration substring the Rust sources must contain.
        // Why:  The test looks up `fn <test>(` anywhere in the joined source text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sources.includes(`fn ${test}(`);
        // ```
        let declaration: String = format!("fn {test}(");
        // What: Report a missing test function when the joined sources lack its declaration.
        // Why:  A planted removal that names no running test can never be noticed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!sources.includes(`fn ${test}(`)) stale.push(`${control.name}: no test named ${control.failing}`);
        // ```
        if !sources.contains(declaration.as_str()) {
            stale.push(format!(
                "{}: no test named {}",
                control.name, control.failing
            ));
        }
    }
    // What: Return every collected stale reason in order.
    // Why:  The caller compares the whole list against no reasons.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return stale;
    // ```
    return Ok(stale);
}
