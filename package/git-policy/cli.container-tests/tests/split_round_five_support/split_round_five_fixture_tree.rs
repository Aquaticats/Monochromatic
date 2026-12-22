//! What:
//!  Disposable fixture trees for the split round five corpus.
//! Why:
//!  Each case copies only its committed files,
//!  strips `.fixture` from sample names,
//!  creates recorded links and applies recorded modes,
//!  so tests never read the host checkout or Node.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const tree = await materializeTree(caseName);
//! ```

/// Import JSON values for case records.
use serde_json::Value;
/// Import filesystem operations for fixture copies.
use std::fs;
/// Import Unix permission bits for recorded modes.
use std::os::unix::fs::PermissionsExt;
/// Import path types for roots and relative files.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The root holding the committed split-round-five fixtures.
/// Why:
///  Tests resolve every fixture path from the package folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(manifestDir, 'fixtures/split-round-five');
/// ```
pub fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("split-round-five");
}

/// What:
///  One fresh disposable folder under the package build directory.
/// Why:
///  A case needs a tree of its own and never uses `/tmp`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtemp(join(packageTarget, 'split-round-five-cases-'));
/// ```
pub fn disposable_dir() -> tempfile::TempDir {
    // The scratch parent inside the package build directory.
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("split-round-five-cases");
    fs::create_dir_all(parent.as_path()).expect("fixture scratch parent is created");
    return tempfile::tempdir_in(parent.as_path()).expect("disposable fixture folder is created");
}

/// What:
///  Read one captured JSON file.
/// Why:
///  Case requests,
///  expected outcomes and the fixture index are JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile(path, 'utf8'));
/// ```
pub fn read_fixture_json(relative: &str) -> Value {
    let full: PathBuf = fixture_root().join(relative);
    let text: String = fs::read_to_string(full.as_path()).expect("fixture JSON file is readable");
    return serde_json::from_str(text.as_str()).expect("fixture JSON file is valid JSON");
}

// Copy one fixture folder into a disposable tree, dropping case.json and the
// sample suffix from stored names.
fn copy_tree(
    from: &Path,
    to: &Path,
    top_level: bool,
) {
    fs::create_dir_all(to).expect("fixture target folder is created");
    let entries = fs::read_dir(from).expect("fixture folder is readable");
    for listed in entries {
        let entry = listed.expect("fixture entry is readable");
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if top_level && name == "case.json" {
            continue;
        }
        // The materialized name with the stored `.fixture` suffix removed.
        let target_name: String = match name.strip_suffix(".fixture") {
            Some(stripped) => stripped.to_string(),
            None => name,
        };
        let source_path: PathBuf = entry.path();
        let target_path: PathBuf = to.join(target_name.as_str());
        let kind = entry.file_type().expect("fixture entry type is readable");
        if kind.is_dir() {
            copy_tree(source_path.as_path(), target_path.as_path(), false);
            continue;
        }
        if kind.is_file() {
            let bytes: Vec<u8> = fs::read(source_path.as_path()).expect("fixture file reads");
            fs::write(target_path.as_path(), bytes).expect("fixture file is written");
        }
    }
}

/// What:
///  Materialize one case tree with its links and recorded modes.
/// Why:
///  The runner reads only the disposable tree and never the frozen fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { temporary, root, caseJson } = materializeCase(caseName);
/// ```
pub fn materialize_case(case_name: &str) -> (tempfile::TempDir, PathBuf, Value) {
    // The committed case folder and its parsed case record.
    let case_directory: PathBuf = fixture_root()
        .join("trees")
        .join(case_name);
    let case_json: Value = read_fixture_json(
        format!("trees/{case_name}/case.json").as_str(),
    );
    let temporary: tempfile::TempDir = disposable_dir();
    // The repository root this case reads.
    let root: PathBuf = temporary.path().join("tree");
    copy_tree(case_directory.as_path(), root.as_path(), true);
    if let Some(links) = case_json["links"].as_array() {
        for link in links {
            // The link's path under the fixture root.
            let at: &str = link["at"].as_str().expect("link path is text");
            // The link target recorded in the corpus.
            let to: &str = link["to"].as_str().expect("link target is text");
            let link_path: PathBuf = root.join(at);
            if let Some(parent) = link_path.parent() {
                fs::create_dir_all(parent).expect("link parent is created");
            }
            std::os::unix::fs::symlink(to, link_path.as_path()).expect("fixture link is created");
        }
    }
    if let Some(modes) = case_json["chmod"].as_array() {
        for entry in modes {
            // The path whose recorded mode is applied.
            let relative: &str = entry["path"].as_str().expect("chmod path is text");
            // The Unix mode the capture recorded.
            let mode: u32 = entry["mode"].as_u64().expect("chmod mode is a number") as u32;
            fs::set_permissions(
                root.join(relative).as_path(),
                fs::Permissions::from_mode(mode),
            )
            .expect("fixture mode is set");
        }
    }
    return (temporary, root, case_json);
}

/// What:
///  Every regular file below one folder,
///  as relative slash paths in sorted order.
/// Why:
///  The index check verifies every committed data file is listed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await walkFiles(root)).sort();
/// ```
pub fn all_files_under(root: &Path) -> Vec<String> {
    // Files found so far, relative to the root.
    let mut found: Vec<String> = Vec::new();
    collect_files(root, root, &mut found);
    found.sort();
    return found;
}

// Walk one folder and record each regular file's relative slash path.
fn collect_files(
    root: &Path,
    folder: &Path,
    found: &mut Vec<String>,
) {
    let entries = fs::read_dir(folder).expect("fixture folder is readable");
    for listed in entries {
        let entry = listed.expect("fixture entry is readable");
        let path: PathBuf = entry.path();
        let kind = entry.file_type().expect("fixture entry type is readable");
        if kind.is_dir() {
            collect_files(root, path.as_path(), found);
            continue;
        }
        if kind.is_file() {
            let relative = path
                .strip_prefix(root)
                .expect("walked file is below the root");
            // The slash-separated relative text recorded in the index.
            let text: String = relative
                .components()
                .map(|part| return part.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<String>>()
                .join("/");
            found.push(text);
        }
    }
}
