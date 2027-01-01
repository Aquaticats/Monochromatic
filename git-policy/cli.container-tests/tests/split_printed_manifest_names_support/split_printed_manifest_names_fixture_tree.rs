//! What:
//!  Disposable fixture trees and value normalization for the committed reference corpus.
//! Why:
//!  Every case materializes its own tree under the package build directory,
//!  strips `.fixture` from sample sources and replaces the root path in compared values.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const root = await makeFixtureTree({ caseName });
//! ```

/// Import map values for normalized objects.
use serde_json::Map;
/// Import JSON values for case files and compared outcomes.
use serde_json::Value;
/// Import permissions for a case that makes its published list unreadable.
use std::fs;
/// Import file permission bits for the unreadable-list case.
use std::os::unix::fs::PermissionsExt;
/// Import path types for the roots and fixture files.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The directory holding the captured split printed manifest names fixtures.
/// Why:
///  Every fixture path is resolved from the package folder the test runs in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(manifestDir, 'fixtures/split-printed-manifest-names');
/// ```
pub fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/split-printed-manifest-names");
}

/// What:
///  Read one captured JSON file.
/// Why:
///  Case requests,
///  expected outcomes and the fixture index are all JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFixture(path));
/// ```
pub fn read_fixture_json(path: &Path) -> Value {
    let text: String = fs::read_to_string(path).expect("fixture JSON file is readable");
    return serde_json::from_str(text.as_str()).expect("fixture JSON file is valid JSON");
}

/// What:
///  One fresh disposable folder under the package build directory.
/// Why:
///  A case needs a tree of its own and the scratch parent is never `/tmp`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtemp(join(packageTarget, 'split-printed-manifest-names-cases-'));
/// ```
pub fn disposable_dir() -> tempfile::TempDir {
    // The scratch parent inside the package build directory.
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("split-printed-manifest-names-cases");
    fs::create_dir_all(parent.as_path()).expect("fixture scratch parent is created");
    return tempfile::tempdir_in(parent.as_path()).expect("disposable fixture folder is created");
}

/// What:
///  Copy one fixture folder,
///  stripping `.fixture` from each file name.
/// Why:
///  Sample Rust sources and manifests keep their bytes unchanged in the corpus
///  and take their real names in the disposable tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// copyFixtureTree({ from, to });
/// ```
fn copy_fixture_tree(
    from: &Path,
    to: &Path,
) {
    fs::create_dir_all(to).expect("fixture target folder is created");
    let entries = fs::read_dir(from).expect("fixture folder is readable");
    for listed in entries {
        let entry = listed.expect("fixture entry is readable");
        // The fixture entry's own name.
        let name: String = entry.file_name().to_string_lossy().into_owned();
        // The name the disposable copy takes.
        let target_name: String = match name.strip_suffix(".fixture") {
            Some(stripped) => stripped.to_string(),
            None => name,
        };
        let source: PathBuf = entry.path();
        let target: PathBuf = to.join(target_name.as_str());
        let kind = entry.file_type().expect("fixture entry type is readable");
        if kind.is_dir() {
            copy_fixture_tree(source.as_path(), target.as_path());
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).expect("fixture parent folder is created");
        }
        let bytes: Vec<u8> = fs::read(source.as_path()).expect("fixture file reads");
        fs::write(target.as_path(), bytes).expect("fixture file is written");
    }
}

/// What:
///  One materialized case tree with its temp folder and parsed case file.
/// Why:
///  The runner needs the disposable owner kept alive while the reading runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MaterializedCase = { temporary: TempDir; root: string; caseJson: unknown };
/// ```
pub struct MaterializedCase {
    /// The disposable folder that owns the materialized tree.
    pub temporary: tempfile::TempDir,
    /// The materialized repository root.
    pub root: PathBuf,
    /// The parsed case file.
    pub case_json: Value,
}

/// What:
///  Materialize one case over the base tree with its overlay,
///  removals and modes applied.
/// Why:
///  A case is its committed fixture bytes and nothing from the host checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function materializeCase(caseName) { ... }
/// ```
pub fn materialize_case(case_name: &str) -> MaterializedCase {
    // The folder that holds this case's request and overlay files.
    let case_dir: PathBuf = fixture_root().join("cases").join(case_name);
    // The parsed request and expected outcome.
    let case_json: Value = read_fixture_json(case_dir.join("case.json").as_path());
    let temporary: tempfile::TempDir = disposable_dir();
    // The repository root the case reads.
    let root: PathBuf = temporary.path().join("tree");
    copy_fixture_tree(fixture_root().join("trees/base").as_path(), root.as_path());
    let overlay: PathBuf = case_dir.join("files");
    if overlay.is_dir() {
        copy_fixture_tree(overlay.as_path(), root.as_path());
    }
    let request: &Value = &case_json["request"];
    if let Some(remove_list) = request["remove"].as_array() {
        for item in remove_list {
            let relative: &str = item.as_str().expect("remove path is text");
            fs::remove_file(root.join(relative)).expect("removed fixture file stands");
        }
    }
    if let Some(chmod_list) = request["chmod"].as_array() {
        for item in chmod_list {
            let relative: &str = item["path"].as_str().expect("chmod path is text");
            let mode: u32 = item["mode"].as_u64().expect("chmod mode is a number") as u32;
            fs::set_permissions(
                root.join(relative).as_path(),
                fs::Permissions::from_mode(mode),
            )
            .expect("fixture file mode is set");
        }
    }
    return MaterializedCase {
        temporary,
        root,
        case_json,
    };
}

/// What:
///  One string with the disposable root and the unreadable-list detail normalized.
/// Why:
///  A reader compares the stable sentence and not the machine's scratch path or OS wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizeText(text: string, root: string): string
/// ```
fn normalize_text(
    text: &str,
    root: &Path,
) -> String {
    // The disposable root as the materialized tree spells it.
    let root_text: String = root.to_string_lossy().into_owned();
    // The text with the root replaced by its marker.
    let mut result: String = text.replace(root_text.as_str(), "<root>");
    // The marker whose operating-system detail is normalized away.
    let marker: &str = "items_nameable_from_outside_release.txt could not be read";
    if let Some(at) = result.find(marker) {
        // Where the stable sentence ends.
        let end: usize = at + marker.len();
        // What follows the stable sentence.
        let suffix: &str = &result[end..];
        if suffix.starts_with(": ") {
            result = format!("{}: <os-error>", &result[..end]);
        }
    }
    return result;
}

/// What:
///  One JSON value with every string normalized against the disposable root.
/// Why:
///  Cases compare values,
///  so every nested sentence and path needs the same normalization.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizeValue(value: unknown, root: string): unknown
/// ```
pub fn normalize_value(
    value: &Value,
    root: &Path,
) -> Value {
    return match value {
        Value::String(text) => Value::String(normalize_text(text.as_str(), root)),
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| return normalize_value(item, root))
                .collect(),
        ),
        Value::Object(map) => {
            let mut out: Map<String, Value> = Map::new();
            for (key, held) in map {
                let _ = out.insert(key.clone(), normalize_value(held, root));
            }
            Value::Object(out)
        }
        other => other.clone(),
    };
}
