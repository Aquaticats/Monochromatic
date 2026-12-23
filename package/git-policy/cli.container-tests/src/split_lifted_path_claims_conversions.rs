//! What:
//!  The conversions from the shared reading path types into the tree facts
//!  and declaration maps the existing source readers consume.
//! Why:
//!  The shared crate-split readers key source walks by `PathBuf`,
//!  while the older declaration reader keys strings,
//!  so one small conversion serves every lifted path reading without copying either reader.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The TS maps share one string key type, so no conversion is needed there.
//! ```

/// Import the lifted library source record.
use crate::split_library_source_rounds::LiftedLibrarySources;
/// Import the source walk record from the reader inputs.
use crate::split_placement_inputs::CrateSources as InputCrateSources;
/// Import the source walk record the declaration reader takes.
use crate::split_rust_source_paths::CrateSources as TreeCrateSources;
/// Import the declaration reader.
use crate::split_rust_source_paths::declared_files_of;
/// Import ordered maps.
use std::collections::BTreeMap;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};

/// Import the map shape that names each declared file's declaring files.
///
/// What:
///     `DeclaredFilesByFile` is a map from each source file to the files declaring it;
///     its sibling a plain `Vec` would lose which file each declaration came from.
/// Why:
///     a file declared under two `#[path]` names is looked up by its file path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DeclaredFilesByFile } from './split-lifted-path-claims-types.ts';
/// ```
use crate::split_lifted_path_claims_types::DeclaredFilesByFile;

/// What:
///  Convert the reader inputs' source walk into the tree facts' source record.
/// Why:
///  The placement tree and declaration reader read one string-keyed walk,
///  and the injected inputs carry paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// treeSourcesOf(sources);
/// ```
pub fn tree_sources_from_inputs(sources: &InputCrateSources) -> TreeCrateSources {
    return tree_sources_from_parts(
        sources.files.as_slice(),
        sources.sources.as_slice(),
        &sources.texts,
    );
}

/// What:
///  Convert one lifted library's own sources into the tree facts' source record.
/// Why:
///  A package's own declarations are read from the same walk helper the program crate's declarations use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// treeSourcesOfPackage(ownPackage);
/// ```
pub fn tree_sources_from_lifted(own_package: &LiftedLibrarySources) -> TreeCrateSources {
    return tree_sources_from_parts(
        own_package.files.as_slice(),
        own_package.sources.as_slice(),
        &own_package.texts,
    );
}

/// Convert paths and their text map into the string-keyed tree source record.
///
/// What:
///     turns each path into its lossy text and keys each source text by its path text;
///     its sibling handing the path buffers on would make the tree record hold two key types.
/// Why:
///     the placement tree and declaration reader read one string-keyed source walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function treeSourcesFromParts(files: string[], sources: string[], texts: Map<string, string>): TreeCrateSources {
///   return { files: [...files], sources: [...sources], texts: new Map(texts) };
/// }
/// ```
fn tree_sources_from_parts(
    files: &[PathBuf],
    sources: &[PathBuf],
    texts: &BTreeMap<PathBuf, String>,
) -> TreeCrateSources {
    // The file paths as the tree record spells them.
    let mut file_paths: Vec<String> = Vec::new();
    for path in files {
        file_paths.push(path.to_string_lossy().into_owned());
    }
    // The source paths as the tree record spells them.
    let mut source_paths: Vec<String> = Vec::new();
    for path in sources {
        source_paths.push(path.to_string_lossy().into_owned());
    }
    // Each source text keyed by its path text.
    let mut source_texts: BTreeMap<String, String> = BTreeMap::new();
    for (path, text) in texts {
        let _ = source_texts.insert(
            path.to_string_lossy().into_owned(),
            text.clone(),
        );
    }
    return TreeCrateSources {
        files: file_paths,
        sources: source_paths,
        texts: source_texts,
    };
}

/// What:
///  Read a tree's declarations keyed by owned paths.
/// Why:
///  The shared declaration reader keys by path text,
///  and this group's public records use `PathBuf` throughout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// declaredFilesByPath(sources);
/// ```
pub fn declared_files_by_path(sources: &TreeCrateSources) -> DeclaredFilesByFile {
    // Each declaration list keyed by the declaring file's path.
    let mut declarations: DeclaredFilesByFile = BTreeMap::new();
    for (file, declared) in declared_files_of(sources) {
        let _ = declarations.insert(PathBuf::from(file), declared);
    }
    return declarations;
}

/// What:
///  Name one file relative to the repository root with forward slashes.
/// Why:
///  Messages,
///  manifest fields and missing paths all use the same tree spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// nameInTree({ root, path });
/// ```
pub fn tree_name_of(
    root: &Path,
    path: &Path,
) -> String {
    return crate::split_syntax_in_code_lines::name_in_tree(root, path);
}
