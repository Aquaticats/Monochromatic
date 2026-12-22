//! What:
//!  The byte-test reading of round eight and the clauses its printed line carries.
//! Why:
//!  Every declaration of the eight names is sorted into one of the three excuses
//!  the round named or into the declarations that count against done.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { byteTestReadingOf, libraryClause, publishedClause, sharedClause } from './the-crate-split-rounds-left-round-eight-the-byte-test-reading.ts';
//! ```

/// Import the existing crate-source record.
use crate::source_layout_repair_placement::RepairCrateSources;
/// Import the byte-test declaration reader and its records.
use crate::split_printed_manifest_names_byte_test_declarations::{
    ByteTestDeclaration,
    byte_test_declarations_in,
};
/// Import the published list reader and key builder.
use crate::split_printed_manifest_names_published_names::{
    PublishedNames,
    THE_ROOT,
    module_names_of,
    published_key_of,
    published_names_of,
};
/// Import the reading refusal type.
use crate::split_printed_manifest_names_reading_error::SplitPrintedManifestNamesReadError;
/// Import the lifted library file filter.
use crate::split_printed_manifest_names_round_eight_libraries::{
    LiftedLibraryFiles,
    libraries_of,
};
/// Import the path naming helper.
use crate::split_printed_manifest_names_text_and_paths::name_in_tree;
/// Import the ordered set of list entries.
use std::collections::BTreeSet;
/// Import path types for the files and the source root.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  How many declarations one file must hold to be the shared home round eight asks for.
/// Why:
///  The shared file declares one test for each of the four bodies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BYTE_TESTS = 4;
/// ```
const BYTE_TESTS: usize = 4;

/// What:
///  One file that declares a byte test,
///  with the file's path and every declaration it holds.
/// Why:
///  The shared home and the counting files are each named by this record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DeclaringFile = { readonly path: string; readonly named: string; readonly declarations: readonly ByteTestDeclaration[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ByteTestDeclaringFile {
    /// The file's absolute path.
    pub path: PathBuf,
    /// The file as a line of the command names it,
    /// under the repository root.
    pub named: String,
    /// Each declaration the file holds,
    /// in the order it writes them.
    pub declarations: Vec<ByteTestDeclaration>,
}

/// What:
///  One declaration the round excuses,
///  named by the file it stands in and the name it declares.
/// Why:
///  The printed clause names every excused declaration by file and name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Excused = { readonly file: string; readonly name: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExcusedByteTestDeclaration {
    /// The file the declaration stands in,
    /// as the command names it.
    pub file: String,
    /// The name the declaration declares.
    pub name: String,
}

/// What:
///  What one byte-test reading found:
///  every declaration and the kinds it sorts them into.
/// Why:
///  Round eight prints these counts and clauses and decides done from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ByteTestReading = { declarations: number; files: number; shared?: DeclaringFile; sharedFiles: readonly DeclaringFile[]; published: readonly Excused[]; library: readonly Excused[]; counting: readonly Excused[]; publishedProblem?: string; liftedProblem?: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ByteTestReading {
    /// How many byte-test declarations stand in the crate.
    pub declarations: usize,
    /// How many files declare at least one of them.
    pub files: usize,
    /// The one file that declares the four bodies,
    /// when one such file stands.
    pub shared: Option<ByteTestDeclaringFile>,
    /// Every file that declares the four bodies.
    pub shared_files: Vec<ByteTestDeclaringFile>,
    /// The published declarations that are one line calling the shared file.
    pub published: Vec<ExcusedByteTestDeclaration>,
    /// The declarations that stand in a file the placement gives a lifted library.
    pub library: Vec<ExcusedByteTestDeclaration>,
    /// The declarations that count against done.
    pub counting: Vec<ExcusedByteTestDeclaration>,
    /// Why no published list could be read,
    /// absent when it answered.
    pub published_problem: Option<String>,
    /// Why no library's placement could be read,
    /// absent when it answered.
    pub lifted_problem: Option<String>,
}

/// What:
///  Whether one declaration's body is exactly one call of a function the shared file declares.
/// Why:
///  A published name is excused only when its one line calls the shared test
///  through the shared file's own module path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isOneLineCallingTheShared({ declaration, shared, sources, sourceRoot }): boolean
/// ```
fn is_one_line_calling_the_shared(
    declaration: &ByteTestDeclaration,
    shared: &ByteTestDeclaringFile,
    sources: &RepairCrateSources,
    source_root: &Path,
) -> bool {
    // The call the declaration's body holds, when it holds one.
    let call = match &declaration.call {
        Some(found) => found,
        None => return false,
    };
    // The names the call writes, the function it calls last.
    let names: &Vec<String> = &call.path;
    // The name the call gives the function it calls.
    let called: String = names.last().cloned().unwrap_or_default();
    if !shared
        .declarations
        .iter()
        .any(|declared| return declared.name == called)
    {
        return false;
    }
    // The path the shared file's own function takes from the crate root.
    let mut expected: Vec<String> = vec![THE_ROOT.to_string()];
    expected.extend(module_names_of(sources, source_root, shared.path.as_path()));
    expected.push(called);
    if names.len() != expected.len() {
        return false;
    }
    return names
        .iter()
        .zip(expected.iter())
        .all(|(at, wanted)| return at == wanted);
}

/// What:
///  Read every declaration of a byte test the crate holds and sort each into its kind.
/// Why:
///  Round eight prints the counts and clauses from this one reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function byteTestReadingOf({ root, sources }: { root: string; sources: CrateSources }): ByteTestReading
/// ```
pub fn byte_test_reading_of(
    root: &Path,
    sources: &RepairCrateSources,
) -> Result<ByteTestReading, SplitPrintedManifestNamesReadError> {
    // The folder the crate's sources sit in.
    let source_root: PathBuf = root.join("package/git-policy/cli/src");
    // Every file that declares one of the names, with what it declares.
    let mut declaring: Vec<ByteTestDeclaringFile> = Vec::new();
    for (path, text) in &sources.texts {
        // What this file declares.
        let declarations: Vec<ByteTestDeclaration> = byte_test_declarations_in(text.as_str());
        if declarations.is_empty() {
            continue;
        }
        // The file as the command names it.
        let named: String = name_in_tree(root, Path::new(path.as_str()));
        declaring.push(ByteTestDeclaringFile {
            path: PathBuf::from(path.as_str()),
            named,
            declarations,
        });
    }
    // Every file that declares the four bodies.
    let shared_files: Vec<ByteTestDeclaringFile> = declaring
        .iter()
        .filter(|file| return file.declarations.len() >= BYTE_TESTS)
        .cloned()
        .collect();
    // The one file every declaration may stand in, when one file holds the four bodies.
    let shared: Option<ByteTestDeclaringFile> = if shared_files.len() == 1 {
        shared_files.first().cloned()
    } else {
        None
    };
    // Every declaring file that is no shared home.
    let others: Vec<&ByteTestDeclaringFile> = declaring
        .iter()
        .filter(|file| match &shared {
            Some(shared_file) => return shared_file.path != file.path,
            None => return true,
        })
        .collect();
    // The paths of the declaring files that are no shared home.
    let other_paths: Vec<PathBuf> = others.iter().map(|file| return file.path.clone()).collect();
    // Which files the placement gives a lifted library.
    let placed: LiftedLibraryFiles =
        libraries_of(root, sources, source_root.as_path(), &other_paths)?;
    // The declarations in lifted libraries and the ones that need the published list.
    let mut library: Vec<ExcusedByteTestDeclaration> = Vec::new();
    let mut needing_the_list: Vec<(&ByteTestDeclaringFile, &ByteTestDeclaration)> = Vec::new();
    for file in others.iter().copied() {
        let in_library: bool = placed.in_libraries.contains(&file.path);
        for declaration in &file.declarations {
            if in_library {
                library.push(ExcusedByteTestDeclaration {
                    file: file.named.clone(),
                    name: declaration.name.clone(),
                });
            } else {
                needing_the_list.push((file, declaration));
            }
        }
    }
    // The list the release publishes, read only where a declaration needs it.
    let published_names: PublishedNames = if needing_the_list.is_empty() {
        PublishedNames {
            entries: BTreeSet::new(),
            problem: None,
        }
    } else {
        published_names_of(root, sources)
    };
    // The declarations a release publishes as one line calling the shared file.
    let mut published: Vec<ExcusedByteTestDeclaration> = Vec::new();
    // The declarations that count against done.
    let mut counting: Vec<ExcusedByteTestDeclaration> = Vec::new();
    for (file, declaration) in &needing_the_list {
        // The file and name this declaration is excused or counted under.
        let excused: ExcusedByteTestDeclaration = ExcusedByteTestDeclaration {
            file: file.named.clone(),
            name: declaration.name.clone(),
        };
        // Whether the release publishes this function from the module the file publishes.
        let is_published: bool = published_names.entries.contains(&published_key_of(
            sources,
            source_root.as_path(),
            file.path.as_path(),
            declaration.name.as_str(),
        ));
        // Whether the declaration's one line calls the shared file.
        let calls_the_shared: bool = match &shared {
            Some(shared_file) => is_one_line_calling_the_shared(
                declaration,
                shared_file,
                sources,
                source_root.as_path(),
            ),
            None => false,
        };
        if is_published && calls_the_shared {
            published.push(excused);
            continue;
        }
        counting.push(excused);
    }
    // How many declarations every declaring file holds together.
    let declarations: usize = declaring
        .iter()
        .map(|file| return file.declarations.len())
        .sum();
    return Ok(ByteTestReading {
        declarations,
        files: declaring.len(),
        shared,
        shared_files,
        published,
        library,
        counting,
        published_problem: published_names.problem,
        lifted_problem: placed.lifted_problem,
    });
}

/// What:
///  One clause naming the published names that keep one line calling the shared file.
/// Why:
///  The printed line says how many published names stay and which they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function publishedClause({ excused }: { excused: readonly Excused[] }): string
/// ```
pub fn published_clause(excused: &[ExcusedByteTestDeclaration]) -> String {
    if excused.is_empty() {
        return "no published name keeps one line that calls it".to_string();
    }
    // Each excused published declaration by file and name.
    let named: Vec<String> = excused
        .iter()
        .map(|one| return format!("{} {}", one.file, one.name))
        .collect();
    // The singular or plural word the count takes.
    let keeps: &str = if excused.len() == 1 {
        "name keeps"
    } else {
        "names keep"
    };
    return format!(
        "{} published {keeps} one line that calls it: {}",
        excused.len(),
        named.join(", ")
    );
}

/// What:
///  One clause naming the declarations that stand in a file the placement gives a lifted library.
/// Why:
///  The printed line says how many library declarations stay and which they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function libraryClause({ excused }: { excused: readonly Excused[] }): string
/// ```
pub fn library_clause(excused: &[ExcusedByteTestDeclaration]) -> String {
    if excused.is_empty() {
        return "no declaration stands in a file the placement gives a library the split lifts"
            .to_string();
    }
    // Each excused library declaration by file and name.
    let named: Vec<String> = excused
        .iter()
        .map(|one| return format!("{} {}", one.file, one.name))
        .collect();
    // The singular or plural words the count takes.
    let stands: &str = if excused.len() == 1 {
        "declaration stands"
    } else {
        "declarations stand"
    };
    return format!(
        "{} {stands} in a file the placement gives a library the split lifts: {}",
        excused.len(),
        named.join(", ")
    );
}

/// What:
///  One clause naming the shared file,
///  or saying why no one file is it.
/// Why:
///  The printed line says where the four bodies stand or that they have no one home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sharedClause({ reading }: { reading: ByteTestReading }): string
/// ```
pub fn shared_clause(reading: &ByteTestReading) -> String {
    if let Some(shared) = &reading.shared {
        return format!(
            "{} byte tests stand in one shared file, {}",
            shared.declarations.len(),
            shared.named
        );
    }
    if reading.shared_files.is_empty() {
        return "no file of the crate declares the four bodies of a shared home".to_string();
    }
    // The names of every file that declares the four bodies.
    let named: Vec<String> = reading
        .shared_files
        .iter()
        .map(|file| return file.named.clone())
        .collect();
    return format!(
        "{} files declare the four bodies of a shared home, {}, so none of them is the one shared file",
        reading.shared_files.len(),
        named.join(", ")
    );
}
