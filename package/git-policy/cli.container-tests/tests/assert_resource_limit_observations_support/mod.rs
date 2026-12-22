//! What:
//!  Shared readers and disposable fixture writers for the resource-limit observation controls.
//! Why:
//!  Both controls read one committed TypeScript capture and build their own fixture trees below
//!  the package target folder,
//!  so neither touches host control groups or another test's files.

/// Import the JSON value type used to read cases and write fixture scope files.
use serde_json::Value;
/// Import filesystem calls for the fixture trees.
use std::fs;
/// Import path types for the fixture root and scope paths.
use std::path::{
    Path,
    PathBuf,
};

/// The evidence directory name the captured fixture log names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const evidenceDirectoryName = 'native-HZPg8O';
/// ```
const EVIDENCE_DIRECTORY_NAME: &str = "native-HZPg8O";

/// Read the committed observation cases captured from the TypeScript modules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('fixtures/assert-resource-limit-observations/cases.json', 'utf8'))
/// ```
pub fn fixture_cases() -> Value {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/assert-resource-limit-observations/cases.json");
    let text: String = fs::read_to_string(path).expect("observation fixture cases are readable");
    return serde_json::from_str(text.as_str()).expect("observation fixture cases are valid JSON");
}

/// Make one disposable directory under the package target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtemp(join(packageRoot, 'target/assert-resource-limit-observations-tests', prefix))
/// ```
pub fn target_scratch(prefix: &str) -> tempfile::TempDir {
    let base: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("target/assert-resource-limit-observations-tests");
    fs::create_dir_all(base.as_path()).expect("observation scratch base exists");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("observation scratch directory is made");
}

/// Replace the fixture root token in one scope path and return the resulting path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.replace('<root>', fixtureRoot)
/// ```
pub fn materialize_path(
    text: &str,
    root: &Path,
) -> PathBuf {
    let root_text: String = root.to_string_lossy().into_owned();
    return PathBuf::from(text.replace("<root>", root_text.as_str()));
}

/// Write every named scope file under one fixture scope directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdir(scope, { recursive: true }); for (const [name, text] of Object.entries(files)) writeFile(join(scope, name), text)
/// ```
pub fn write_scope_files(
    scope: &Path,
    files: &Value,
) {
    fs::create_dir_all(scope).expect("fixture scope directory exists");
    let entries = files.as_object().expect("fixture scope files are an object");
    for (name, text) in entries {
        let content: &str = text.as_str().expect("fixture scope file text is a string");
        fs::write(scope.join(name), content).expect("fixture scope file is written");
    }
}

/// Write a gate log and both container ID files under one fixture tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const evidence = join(tree, 'evidence', 'native-HZPg8O');
/// await mkdir(evidence, { recursive: true });
/// await writeFile(join(evidence, 'suite.cid'), `${suiteId}\n`);
/// await writeFile(join(evidence, 'clippy.cid'), `${clippyId}\n`);
/// await writeFile(join(tree, 'gate.log'), `Native wrapper verification evidence: ${evidence}\n`);
/// ```
pub fn write_fixture_run(
    tree: &Path,
    suite_id: &str,
    clippy_id: &str,
) -> PathBuf {
    let evidence: PathBuf = tree.join("evidence").join(EVIDENCE_DIRECTORY_NAME);
    fs::create_dir_all(&evidence).expect("fixture evidence directory is made");
    fs::write(evidence.join("suite.cid"), format!("{suite_id}\n"))
        .expect("fixture suite ID file writes");
    fs::write(evidence.join("clippy.cid"), format!("{clippy_id}\n"))
        .expect("fixture clippy ID file writes");
    let log_path: PathBuf = tree.join("gate.log");
    fs::write(
        &log_path,
        format!(
            "Native wrapper verification evidence: {}\n",
            evidence.to_string_lossy()
        ),
    )
    .expect("fixture gate log writes");
    return log_path;
}

/// Parse every JSON line one recording wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync(outPath, 'utf8').trim().split('\n').map((line) => JSON.parse(line))
/// ```
pub fn parsed_lines(out_path: &Path) -> Vec<Value> {
    let bytes: Vec<u8> = fs::read(out_path).expect("recording output is readable");
    let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
    let mut lines: Vec<Value> = Vec::new();
    for raw_line in text.trim().split('\n') {
        lines.push(serde_json::from_str(raw_line).expect("recording line is valid JSON"));
    }
    return lines;
}
