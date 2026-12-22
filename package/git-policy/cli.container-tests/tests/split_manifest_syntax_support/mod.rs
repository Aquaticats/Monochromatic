//! What:
//!  Fixture readers and assertions for the manifest dependency syntax corpus.
//! Why:
//!  Every captured TypeScript vector and named test case is compared against the same typed Rust records
//!  without reading live repository sources at test time.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const cases = JSON.parse(await readFile(fixtureRoot + '/cases.json', 'utf8'));
//! ```

/// Import the manifest grammar public API.
use git_policy_cli_container_tests::split_manifest_syntax::{
    WalkedLine,
    crate_of_dependency_line,
    dependency_lines_in,
    dependency_on,
    dependency_table_of,
    entries_walked,
    fields_of_value,
    is_quoted,
    name_length_of,
    names_of_path,
    package_name_of,
    package_of,
    path_dependency_of,
    section_of,
    unquoted,
};
/// Import serde's JSON value and serializer support.
use serde::Serialize;
use serde_json::{
    Map,
    Value,
};
/// Import path types for fixture files and disposable materialization.
use std::path::{
    Path,
    PathBuf,
};
/// Import a lazily loaded shared fixture value.
use std::sync::OnceLock;

/// The folder holding the committed reference corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixtureRoot = join(crateRoot, 'fixtures/split-manifest-syntax');
/// ```
pub fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("split-manifest-syntax");
}

// Read one fixture file as text without changing its line endings.
fn read_text(relative: &str) -> String {
    let full: PathBuf = fixture_root().join(relative);
    return std::fs::read_to_string(&full).expect("fixture file is readable");
}

/// The parsed captured cases value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cases = JSON.parse(readFileSync('cases.json', 'utf8'));
/// ```
pub fn cases() -> &'static Value {
    static CASES: OnceLock<Value> = OnceLock::new();
    return CASES.get_or_init(|| {
        let text: String = read_text("cases.json");
        return serde_json::from_str(&text).expect("cases.json is valid JSON");
    });
}

/// One named section of the captured cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// cases[section] as readonly Case[];
/// ```
pub fn section(name: &str) -> &'static Vec<Value> {
    return cases()[name]
        .as_array()
        .expect("captured section is an array");
}

/// One named case inside a section.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// cases[section].find((one) => one.name === name)!;
/// ```
pub fn case_of(
    section_name: &str,
    case_name: &str,
) -> &'static Value {
    let found: Option<&Value> = section(section_name)
        .iter()
        .find(|one| return one["name"] == case_name);
    return match found {
        Some(value) => value,
        None => panic!("missing captured case {section_name}/{case_name}"),
    };
}

/// Read one string field from a captured JSON value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// case.value[key] as string;
/// ```
pub fn str_of<'a>(
    value: &'a Value,
    key: &str,
) -> &'a str {
    return value[key].as_str().expect("captured field is text");
}

// Convert one string array JSON value into a Rust string vector.
pub fn strings_of(value: &Value) -> Vec<String> {
    return value
        .as_array()
        .expect("captured field is an array")
        .iter()
        .map(|one| return one.as_str().expect("array item is text").to_string())
        .collect();
}

/// Serialize one typed record into a JSON value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(JSON.stringify(record));
/// ```
pub fn json_of<T: Serialize>(value: T) -> Value {
    return serde_json::to_value(value).expect("typed record serializes as JSON");
}

/// Build the captured optional-object shape around one present or absent value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value === undefined ? {} : { [key]: value };
/// ```
pub fn optional_object(
    key: &str,
    value: Option<Value>,
) -> Value {
    let mut map: Map<String, Value> = Map::new();
    if let Some(present) = value {
        let _ = map.insert(key.to_string(), present);
    }
    return Value::Object(map);
}

// Read the manifest text one captured manifest case names.
fn manifest_of(case: &Value) -> String {
    return read_text(str_of(case, "manifest"));
}

/// Check one captured dependency-lines case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(dependencyLinesIn({ text })).toEqual(testCase.expected);
/// ```
pub fn check_dependency_lines(name: &str) {
    let case: &Value = case_of("dependencyLines", name);
    let text: String = manifest_of(case);
    let actual: Value = json_of(dependency_lines_in(&text));
    assert_eq!(actual, case["expected"], "dependencyLines {name}");
}

/// Check one captured package-name case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(packageNameOf({ text })).toEqual(testCase.expected);
/// ```
pub fn check_package_name(name: &str) {
    let case: &Value = case_of("packageNames", name);
    let text: String = manifest_of(case);
    let actual: Value = optional_object("name", package_name_of(&text).map(Value::String));
    assert_eq!(actual, case["expected"], "packageNames {name}");
}

/// Check one captured path-dependency case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(pathDependencyOf({ text, crate })).toEqual(testCase.expected);
/// ```
pub fn check_path_dependency(name: &str) {
    let case: &Value = case_of("pathDependencies", name);
    let text: String = manifest_of(case);
    let asked: &str = str_of(case, "crate");
    let actual: Value = json_of(path_dependency_of(&text, asked));
    assert_eq!(actual, case["expected"], "pathDependencies {name}");
}

/// Check one captured dependency-on case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(dependencyOn({ line, libraries })).toEqual(testCase.expected);
/// ```
pub fn check_dependency_on(name: &str) {
    let case: &Value = case_of("dependencyOns", name);
    let line: &str = str_of(case, "line");
    let libraries: Vec<String> = strings_of(&case["libraries"]);
    let actual: Value = optional_object(
        "library",
        dependency_on(line, &libraries).map(Value::String),
    );
    assert_eq!(actual, case["expected"], "dependencyOns {name}");
}

/// Check one manifest case carrying both dependency lines and its declared package name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// check(dependencyLinesIn); check(packageNameOf);
/// ```
pub fn check_manifest_case(name: &str) {
    check_dependency_lines(name);
    check_package_name(name);
}

// Check every captured name-length vector.
pub fn check_all_name_lengths() {
    for case in section("nameLength") {
        let name: &str = str_of(case, "name");
        let input: &str = str_of(case, "input");
        let actual: Value = Value::from(name_length_of(input) as u64);
        assert_eq!(actual, case["expected"], "nameLength {name}");
    }
}

// Check every captured path-name split vector.
pub fn check_all_names_of_path() {
    for case in section("namesOfPath") {
        let name: &str = str_of(case, "name");
        let input: &str = str_of(case, "input");
        let actual: Value = json_of(names_of_path(input));
        assert_eq!(actual, case["expected"], "namesOfPath {name}");
    }
}

// Check every captured quote predicate and quote-stripping vector.
pub fn check_all_quote_helpers() {
    for case in section("isQuoted") {
        let name: &str = str_of(case, "name");
        let input: &str = str_of(case, "input");
        let actual: Value = Value::Bool(is_quoted(input));
        assert_eq!(actual, case["expected"], "isQuoted {name}");
    }
    for case in section("unquoted") {
        let name: &str = str_of(case, "name");
        let input: &str = str_of(case, "input");
        let actual: Value = Value::String(unquoted(input));
        assert_eq!(actual, case["expected"], "unquoted {name}");
    }
}

// Check every captured inline-table field vector.
pub fn check_all_fields_of_value() {
    for case in section("fieldsOfValue") {
        let name: &str = str_of(case, "name");
        let input: &str = str_of(case, "input");
        let actual: Value = json_of(fields_of_value(input));
        assert_eq!(actual, case["expected"], "fieldsOfValue {name}");
    }
}

// Check every captured section header vector.
pub fn check_all_sections() {
    for case in section("sections") {
        let name: &str = str_of(case, "name");
        let line: &str = str_of(case, "input");
        let actual: Value = optional_object("name", section_of(line).map(Value::String));
        assert_eq!(actual, case["expected"], "sections {name}");
    }
}

// Check every captured dependency table vector.
pub fn check_all_dependency_tables() {
    for case in section("dependencyTables") {
        let name: &str = str_of(case, "name");
        let input: &str = str_of(case, "input");
        let actual: Value = optional_object(
            "table",
            dependency_table_of(input).map(|table| return json_of(table)),
        );
        assert_eq!(actual, case["expected"], "dependencyTables {name}");
    }
}

// Check every captured entry line crate vector.
pub fn check_all_crate_of_lines() {
    for case in section("crateOfLines") {
        let name: &str = str_of(case, "name");
        let line: &str = str_of(case, "input");
        let actual: Value =
            optional_object("crate", crate_of_dependency_line(line).map(Value::String));
        assert_eq!(actual, case["expected"], "crateOfLines {name}");
    }
}

// Check every captured dependency-on vector.
pub fn check_all_dependency_ons() {
    for case in section("dependencyOns") {
        let name: &str = str_of(case, "name");
        check_dependency_on(name);
    }
}

// Check every captured walked-entry vector.
pub fn check_all_entries_walked() {
    for case in section("entriesWalked") {
        let name: &str = str_of(case, "name");
        let lines: Vec<String> = strings_of(&case["lines"]);
        let shared: bool = case["shared"].as_bool().expect("shared is a bool");
        let mut collected: Vec<WalkedLine> = Vec::new();
        entries_walked(&lines, shared, |entry| {
            collected.push(entry);
        });
        let actual: Value = json_of(collected);
        assert_eq!(actual, case["expected"], "entriesWalked {name}");
    }
}

// Check every captured package-of vector.
pub fn check_all_package_ofs() {
    for case in section("packageOfs") {
        let name: &str = str_of(case, "name");
        let entry: WalkedLine = serde_json::from_value(case["entry"].clone())
            .expect("captured walked entry deserializes");
        let actual: Value = Value::String(package_of(&entry));
        assert_eq!(actual, case["expected"], "packageOfs {name}");
    }
}

// Check every captured dependency-lines vector.
pub fn check_all_dependency_lines() {
    for case in section("dependencyLines") {
        check_dependency_lines(str_of(case, "name"));
    }
}

// Check every captured package-name vector.
pub fn check_all_package_names() {
    for case in section("packageNames") {
        check_package_name(str_of(case, "name"));
    }
}

// Check every captured path-dependency vector.
pub fn check_all_path_dependencies() {
    for case in section("pathDependencies") {
        check_path_dependency(str_of(case, "name"));
    }
}

/// Check that every captured manifest fixture materializes into a disposable folder byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const file of manifests) { await writeFile(tmp + file, bytes); expect(await readFile(tmp + file)).toEqual(bytes); }
/// ```
pub fn check_manifest_fixtures_materialize() {
    let target: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&target).expect("fixture scratch parent exists");
    let temporary = tempfile::Builder::new()
        .prefix("split-manifest-syntax-")
        .tempdir_in(&target)
        .expect("disposable fixture folder is created");
    let root: &Path = temporary.path();
    // What: Collect each manifest path named by the captured sections.
    // Why: One input may be shared by dependency lines, package name and path dependency sections.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = new Set(sections.flatMap((one) => one.map((testCase) => testCase.manifest)));
    // ```
    let mut relative_paths: Vec<String> = Vec::new();
    for section_name in ["dependencyLines", "packageNames", "pathDependencies"] {
        for case in section(section_name) {
            let relative: String = str_of(case, "manifest").to_string();
            if !relative_paths.contains(&relative) {
                relative_paths.push(relative);
            }
        }
    }
    relative_paths.sort();
    for relative in &relative_paths {
        let text: String = read_text(relative);
        let destination: PathBuf = root.join(relative);
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent).expect("fixture parent is created");
        }
        std::fs::write(&destination, text.as_bytes()).expect("fixture manifest is written");
        let read_back: Vec<u8> = std::fs::read(&destination).expect("fixture manifest is readable");
        assert_eq!(read_back, text.as_bytes(), "materialized {relative}");
    }
}
