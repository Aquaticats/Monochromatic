//! What:
//!  Disposable fixture trees for the split program dependencies corpus.
//! Why:
//!  Each case copies only its committed files,
//!  strips `.fixture` from sample names and applies its recorded removals and
//!  modes,
//!  so tests never read the host checkout or a Node runtime.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const root = await makeFixture({ where, manifest, plant });
//! ```

/// Import JSON values for case records.
use serde_json::Value;
/// Import filesystem operations for copies and modes.
use std::fs;
/// Import Unix permission bits for recorded modes.
use std::os::unix::fs::PermissionsExt;
/// Import path types for the fixture root and disposable tree.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The directory holding the captured split program dependencies fixtures.
/// Why:
///  Tests resolve every fixture path from the package folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(manifestDir, 'fixtures/split-program-dependencies');
/// ```
pub fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("split-program-dependencies");
}

/// What:
///  Read one captured JSON file.
/// Why:
///  Case requests and expected outcomes are both JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFixture(path));
/// ```
pub fn read_fixture_json(relative: &str) -> Value {
    let full: PathBuf = fixture_root().join(relative);
    let text: String =
        fs::read_to_string(full.as_path()).expect("fixture JSON file is readable");
    return serde_json::from_str(text.as_str()).expect("fixture JSON file is valid JSON");
}

/// What:
///  One fresh disposable folder under the package build directory.
/// Why:
///  A case needs a tree of its own and the scratch parent is never `/tmp`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtemp(join(packageTarget, 'split-program-dependencies-cases-'));
/// ```
pub fn disposable_dir() -> tempfile::TempDir {
    // The scratch parent inside the package build directory.
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("split-program-dependencies-cases");
    fs::create_dir_all(parent.as_path()).expect("fixture scratch parent is created");
    return tempfile::Builder::new()
        .prefix("split-program-dependencies-")
        .tempdir_in(parent.as_path())
        .expect("disposable fixture folder is created");
}

/// What:
///  Copy one fixture tree,
///  stripping `.fixture` from each file name.
/// Why:
///  Sample Rust sources and manifests keep their bytes unchanged in the corpus
///  and take their real names in the disposable tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// copyFixtureTree({ from, to });
/// ```
pub fn copy_fixture_tree(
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
///  The runner keeps the disposable owner alive while the reading runs.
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

// Remove one path named by a case request.
fn remove_path(path: &Path) {
    let metadata = match fs::metadata(path) {
        Ok(found) => found,
        Err(_) => return,
    };
    if metadata.is_dir() {
        fs::remove_dir_all(path).expect("fixture directory is removed");
    } else {
        fs::remove_file(path).expect("fixture file is removed");
    }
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
    let case_json: Value = read_fixture_json(
        format!("cases/{case_name}/case.json").as_str(),
    );
    let temporary: tempfile::TempDir = disposable_dir();
    // The repository root the case reads.
    let root: PathBuf = temporary.path().join("tree");
    copy_fixture_tree(
        fixture_root().join("trees").join("base").as_path(),
        root.as_path(),
    );
    let overlay: PathBuf = case_dir.join("files");
    if overlay.is_dir() {
        copy_fixture_tree(overlay.as_path(), root.as_path());
    }
    // The request object,
    // or empty when the case carries none.
    let request: &Value = match case_json.get("request") {
        Some(found) => found,
        None => &Value::Null,
    };
    if let Some(remove_list) = request.get("remove").and_then(Value::as_array) {
        for item in remove_list {
            let relative: &str = item.as_str().expect("remove path is text");
            remove_path(root.join(relative).as_path());
        }
    }
    if let Some(chmod_list) = request.get("chmod").and_then(Value::as_array) {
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
///  Restore readable modes on files a case made unreadable.
/// Why:
///  The disposable folder removes every file it created when the case ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const change of request.chmod ?? []) await chmod(path, 0o600);
/// ```
pub fn restore_modes(
    root: &Path,
    case_json: &Value,
) {
    let request: &Value = match case_json.get("request") {
        Some(found) => found,
        None => return,
    };
    let chmod_list = match request.get("chmod").and_then(Value::as_array) {
        Some(found) => found,
        None => return,
    };
    for item in chmod_list {
        let relative: &str = match item["path"].as_str() {
            Some(found) => found,
            None => continue,
        };
        let target: PathBuf = root.join(relative);
        if target.is_file() {
            fs::set_permissions(
                target.as_path(),
                fs::Permissions::from_mode(0o600),
            )
            .expect("fixture file mode is restored");
        }
    }
}
