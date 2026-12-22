//! Shared readers,
//! disposable roots and artifact snapshots for the planted guard fixtures.
//!
//! What:
//!  Loads the committed fixture files,
//!  materializes their directory and file inputs under the package build directory,
//!  and converts port results and errors into the captured JSON shapes.
//! Why:
//!  Every replay test compares the Rust answer with the captured TypeScript behavior.

/// Import filesystem calls for fixture inputs and artifact snapshots.
use std::fs;
/// Import owned and borrowed path types for scratch and fixture paths.
use std::path::{
    Path,
    PathBuf,
};
/// Import parsed JSON values and insertion-ordered maps.
use serde_json::{
    Map,
    Value,
};
/// Import the disposable directory builder that creates under the package build root.
use tempfile::TempDir;
/// Import the shared planted-evidence refusal type.
use git_policy_cli_mutation::planted_evidence_error::PlantedEvidenceError;
/// Import the shared control record and result record.
use git_policy_cli_mutation::planted_evidence_record::PlantedControl;
use git_policy_cli_mutation::planted_guards_result::PlantedControlResult;

/// Load one committed fixture case file.
///
/// What:
///     Reads the JSON document from `fixtures/planted-guards/<name>.json` with an owned `Value`.
///     Its sibling reading from an environment path would let the oracle move silently.
/// Why:
///     tests read the durable captured oracle directly from the repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile(`${fixtureDir}/${name}.json`, 'utf8'))
/// ```
pub fn load_fixture(name: &str) -> Value {
    // What: `path` joins the package directory, fixture directory and case file name.
    // Why:  The committed JSON files sit beside this test package.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join(import.meta.dirname, '..', 'fixtures', 'planted-guards', `${name}.json`);
    // ```
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("planted-guards")
        .join(format!("{name}.json"));
    // What: `text` owns the fixture file's UTF-8 text.
    // Why:  The JSON parser reads the whole document.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = await readFile(path, 'utf8');
    // ```
    let text: String = fs::read_to_string(path.as_path()).expect("fixture file is readable");
    // What: Return the parsed JSON document.
    // Why:  Cases read their inputs and expected values from this tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(text);
    // ```
    return serde_json::from_str(text.as_str()).expect("fixture file is JSON");
}

/// Borrow the fixture's ordered cases array.
///
/// What:
///     `fixture_cases` returns the `cases` array value.
///     Its sibling returning an owned vector would copy every case.
/// Why:
///     each case operation iterates its JSON cases in file order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fixture.cases
/// ```
pub fn fixture_cases(fixture: &Value) -> &Vec<Value> {
    // What: Return the cases array or panic naming its shape.
    // Why:  Every case fixture holds one cases list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return fixture.cases;
    // ```
    return fixture["cases"]
        .as_array()
        .expect("fixture holds a cases array");
}

/// Read a required string field from a JSON object.
///
/// What:
///     `string_field` borrows the text at `key` and panics if it is not a string.
///     Its sibling `as_str` would force callers to repeat the panic message.
/// Why:
///     fixture inputs always hold the captured field types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value[key] as string
/// ```
pub fn string_field(
    value: &Value,
    key: &str,
) -> String {
    // What: Return the field's text as an owned string.
    // Why:  Callers store it in records that outlive the fixture borrow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value[key];
    // ```
    return value[key]
        .as_str()
        .unwrap_or_else(|| panic!("field {key} is a string"))
        .to_string();
}

/// Read a required string list from one JSON array field.
///
/// What:
///     `string_list` maps every array element's text into an owned list.
///     Its sibling borrowing slices would tie callers to the JSON value's lifetime.
/// Why:
///     container limits and expected console lines are string arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.map((entry) => String(entry))
/// ```
pub fn string_list(value: &Value) -> Vec<String> {
    // What: Borrow the array or panic naming its expected shape.
    // Why:  Only array fields reach this reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = value;
    // ```
    let entries: &Vec<Value> = value.as_array().expect("expected string array");
    // What: `texts` collects each string in array order.
    // Why:  Order is significant for limits and call arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const texts: string[] = [];
    // ```
    let mut texts: Vec<String> = Vec::new();
    // What: Visit each element and copy its text.
    // Why:  The caller receives an owned list independent of the fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of entries) texts.push(entry);
    // ```
    for entry in entries.iter() {
        texts.push(
            entry
                .as_str()
                .expect("entry is a string")
                .to_string(),
        );
    }
    // What: Return the owned string list.
    // Why:  Callers store or compare the list after this call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return texts;
    // ```
    return texts;
}

/// Read one planted control from a fixture JSON object.
///
/// What:
///     `control_of_value` parses the five text fields into `PlantedControl`.
///     Its sibling accepting missing fields would hide malformed fixtures.
/// Why:
///     single-control cases and synthetic stale cases name one control object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value as PlantedControl
/// ```
pub fn control_of_value(value: &Value) -> PlantedControl {
    // What: Construct the control record from the five captured fields.
    // Why:  The runner takes the shared `PlantedControl` type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { name: value.name, file: value.file, from: value.from, to: value.to, failing: value.failing };
    // ```
    return PlantedControl {
        name: string_field(value, "name"),
        file: string_field(value, "file"),
        from: string_field(value, "from"),
        to: string_field(value, "to"),
        failing: string_field(value, "failing"),
    };
}

/// Read one planted control table from a fixture JSON array.
///
/// What:
///     `controls_of_value` parses every array entry as one `PlantedControl`.
///     Its sibling reading only names would lose file and edit fields.
/// Why:
///     table and stale cases supply complete control slices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.map(controlOf)
/// ```
pub fn controls_of_value(value: &Value) -> Vec<PlantedControl> {
    // What: Borrow the array or panic naming its expected shape.
    // Why:  Control tables arrive as JSON arrays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = value;
    // ```
    let entries: &Vec<Value> = value.as_array().expect("controls is an array");
    // What: `controls` collects every parsed control in array order.
    // Why:  Report and run order follow this list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const controls: PlantedControl[] = [];
    // ```
    let mut controls: Vec<PlantedControl> = Vec::new();
    // What: Parse each object into one control record.
    // Why:  The runner consumes the typed records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of entries) controls.push(controlOf(entry));
    // ```
    for entry in entries.iter() {
        controls.push(control_of_value(entry));
    }
    // What: Return the parsed control list.
    // Why:  The caller runs or checks every row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return controls;
    // ```
    return controls;
}

/// Build the captured JSON object of one planted control.
///
/// What:
///     `control_value` inserts name,
///     file,
///     from,
///     to and failing in order.
///     Its sibling serializing the struct directly would depend on field declaration order.
/// Why:
///     table fixtures compare complete control objects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name, file, from, to, failing }
/// ```
pub fn control_value(control: &PlantedControl) -> Value {
    // What: `object` receives the five control fields in captured order.
    // Why:  The fixture uses this object shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const object = {};
    // ```
    let mut object: Map<String, Value> = Map::new();
    object.insert(
        "name".to_string(),
        Value::String(control.name.clone()),
    );
    object.insert(
        "file".to_string(),
        Value::String(control.file.clone()),
    );
    object.insert(
        "from".to_string(),
        Value::String(control.from.clone()),
    );
    object.insert("to".to_string(), Value::String(control.to.clone()));
    object.insert(
        "failing".to_string(),
        Value::String(control.failing.clone()),
    );
    // What: Return the JSON object of this control.
    // Why:  A table converted to values compares with the fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return object;
    // ```
    return Value::Object(object);
}

/// Convert a control list into one JSON array value.
///
/// What:
///     `controls_value` maps each control through `control_value`.
///     Its sibling comparing structs would need a parallel expected representation.
/// Why:
///     fixture tables are JSON arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// controls.map(controlValue)
/// ```
pub fn controls_value(controls: &[PlantedControl]) -> Value {
    // What: `items` collects each control value in table order.
    // Why:  Order is part of the captured table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const items = [];
    // ```
    let mut items: Vec<Value> = Vec::new();
    // What: Visit each control and append its object.
    // Why:  The caller receives the whole array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const control of controls) items.push(controlValue(control));
    // ```
    for control in controls.iter() {
        items.push(control_value(control));
    }
    // What: Return the JSON array.
    // Why:  It compares directly with the fixture array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return items;
    // ```
    return Value::Array(items);
}

/// Build the captured JSON object of one planted result.
///
/// What:
///     `result_value` inserts control fields,
///     optional status,
///     noticed and optional build failure.
///     Its sibling an untyped map would lose the optional omission rules.
/// Why:
///     run fixture cases compare returned results.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ...control, ...(status === undefined ? {} : { status }), noticed, ...(buildFailure === undefined ? {} : { buildFailure }) }
/// ```
pub fn result_value(result: &PlantedControlResult) -> Value {
    // What: Borrow the control's five fields into a JSON object.
    // Why:  Every result spread includes the full control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const object = { ...result.control };
    // ```
    let base: Value = control_value(&result.control);
    // What: `object` owns a mutable map initialized from the control fields.
    // Why:  Optional status, noticed and build failure are added after them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const object = { ...result.control };
    // ```
    let mut object: Map<String, Value> = match base {
        Value::Object(map) => map,
        _other => Map::new(),
    };
    // What: Add status only when the container exited with a number.
    // Why:  Signal-ended runs omit the status key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (result.status !== undefined) object.status = result.status;
    // ```
    if let Some(status) = result.status {
        object.insert(
            "status".to_string(),
            Value::Number(serde_json::Number::from(i64::from(status))),
        );
    }
    // What: Add the noticed boolean.
    // Why:  The case compares whether the named test failed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // object.noticed = result.noticed;
    // ```
    object.insert("noticed".to_string(), Value::Bool(result.noticed));
    // What: Add buildFailure only when the source did not compile.
    // Why:  Successful compiles leave the key absent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (result.buildFailure !== undefined) object.buildFailure = result.buildFailure;
    // ```
    if let Some(detail) = result.build_failure.as_ref() {
        object.insert(
            "buildFailure".to_string(),
            Value::String(detail.clone()),
        );
    }
    // What: Return the assembled result object.
    // Why:  The test compares it with the captured expected result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return object;
    // ```
    return Value::Object(object);
}

/// Create a disposable root below the package target directory.
///
/// What:
///     Makes one unique temporary directory below `target/planted-guards-fixture-tests`.
///     Its sibling `tempfile::TempDir::new` would create under the system temporary directory.
/// Why:
///     scratch stays inside the build directory and is removed when the guard drops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtemp(join(packageRoot, 'target/planted-guards-fixture-tests/run-'))
/// ```
pub fn scratch(prefix: &str) -> TempDir {
    // What: `base` is the shared scratch parent below the package target directory.
    // Why:  Every fixture test keeps its disposable inputs there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = join(packageRoot, 'target', 'planted-guards-fixture-tests');
    // ```
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("planted-guards-fixture-tests");
    // What: Create the shared parent if it does not exist.
    // Why:  `tempdir_in` requires an existing parent directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(base, { recursive: true });
    // ```
    fs::create_dir_all(base.as_path()).expect("fixture scratch base exists");
    // What: Sanitize the prefix so a case name is one path component.
    // Why:  Case names can contain spaces and punctuation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const safePrefix = prefix.replace('/', '-');
    // ```
    let safe_prefix: String = prefix.replace('/', "-");
    // What: Create and return the unique disposable directory under the base.
    // Why:  Each replay case has isolated input and output files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await mkdtemp(join(base, safePrefix));
    // ```
    return tempfile::Builder::new()
        .prefix(safe_prefix.as_str())
        .tempdir_in(base.as_path())
        .expect("fixture scratch directory is made under the package target");
}

/// Materialize one fixture input's listed directories and files under a root.
///
/// What:
///     `materialize` creates every listed directory and writes every file text after creating parents.
///     Its sibling assuming parents exist would fail on nested fixture paths.
/// Why:
///     File-based cases drive the Rust runner from the same inputs the capture materialized.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const directory of input.directories ?? []) await mkdir(join(root, directory), { recursive: true });
/// for (const [file, text] of Object.entries(input.files ?? {})) await writeFile(join(root, file), text);
/// ```
pub fn materialize(
    root: &Path,
    input: &Value,
) {
    // What: Read the optional directories list.
    // Why:  Some cases pre-create a directory where a file write must fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directories = input.directories ?? [];
    // ```
    if let Some(directories) = input["directories"].as_array() {
        for directory in directories.iter() {
            // What: Join the relative directory text under the disposable root.
            // Why:  Fixture inputs are relative to the case root.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const target = join(root, directory);
            // ```
            let relative: &str = directory.as_str().expect("input directory is text");
            fs::create_dir_all(root.join(relative)).expect("input directory is made");
        }
    }
    // What: Read the optional files map.
    // Why:  Synthetic sources and prepared directories are input data.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files = input.files ?? {};
    // ```
    if let Some(files) = input["files"].as_object() {
        for (relative, text_value) in files.iter() {
            // What: Borrow the file text and join its target under the root.
            // Why:  Every fixture file is UTF-8 text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const text = files[relative];
            // ```
            let text: &str = text_value.as_str().expect("input file text is text");
            // What: `path` is the joined absolute target path.
            // Why:  The parent directory may need creation before writing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const path = join(root, relative);
            // ```
            let path: PathBuf = root.join(relative);
            // What: Create the target's parent folder when it has one.
            // Why:  `fs::write` does not create missing parents.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await mkdir(dirname(path), { recursive: true });
            // ```
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("input file parent exists");
            }
            // What: Write the exact fixture bytes to the target.
            // Why:  The runner reads the source text from this file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await writeFile(path, text);
            // ```
            fs::write(path.as_path(), text).expect("input file is written");
        }
    }
}

/// Replace the disposable root path with `<root>` in captured text.
///
/// What:
///     `normalize_root` performs the one documented root-path normalization.
///     Its sibling leaving absolute paths would make fixtures machine-specific.
/// Why:
///     captured paths and error messages contain no disposable root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split(root).join('<root>')
/// ```
pub fn normalize_root(
    root: &Path,
    text: &str,
) -> String {
    // What: `root_text` owns the root's path text.
    // Why:  The search text must be a borrowed string for replace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rootText = String(root);
    // ```
    let root_text: String = root.to_string_lossy().into_owned();
    // What: Return the text with every root occurrence replaced.
    // Why:  This is the documented normalization limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text.replaceAll(rootText, '<root>');
    // ```
    return text.replace(root_text.as_str(), "<root>");
}

/// Build one captured error object and normalize its runtime detail.
///
/// What:
///     `error_value` emits name,
///     optional code and normalized message,
///     replacing detail after a Node filesystem code with `<runtime-error>`.
///     Its sibling comparing raw OS wording would differ between Node and Rust.
/// Why:
///     rejected cases compare class name,
///     Node code and the stable message prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: error.name, ...(error.code ? { code: error.code } : {}), message: normalizedMessage }
/// ```
pub fn error_value(
    root: &Path,
    error: &PlantedEvidenceError,
) -> Value {
    // What: `object` receives the error name and optional Node code.
    // Why:  Fixtures compare these two fields exactly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const object = { name: error.name };
    // ```
    let mut object: Map<String, Value> = Map::new();
    object.insert(
        "name".to_string(),
        Value::String(error.name().to_string()),
    );
    if let Some(code) = error.code() {
        object.insert("code".to_string(), Value::String(code.to_string()));
    }
    // What: Normalize the disposable root in the message text.
    // Why:  Captured messages use `<root>` instead of a machine path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let message = message.replaceAll(root, '<root>');
    // ```
    let mut message: String = normalize_root(root, error.message());
    // What: Replace filesystem detail after a Node code with the captured placeholder.
    // Why:  Node and Rust word the operating-system detail differently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (error.code) message = message.replace(new RegExp(`^${error.code}: .*$`), `${error.code}: <runtime-error>`);
    // ```
    if let Some(code) = error.code() {
        let marker: String = format!("{code}: ");
        if let Some(position) = message.find(marker.as_str()) {
            let end: usize = position + marker.len();
            let prefix: String = String::from(&message[..end]);
            message = format!("{prefix}<runtime-error>");
        }
    }
    object.insert("message".to_string(), Value::String(message));
    // What: Return the captured error descriptor.
    // Why:  The case compares it with the expected error object.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return object;
    // ```
    return Value::Object(object);
}

/// Snapshot one artifact directory as entries and file contents.
///
/// What:
///     `tree_snapshot` returns `{ entries, files }` or null when the directory is absent.
///     Its sibling listing only names would not verify written text.
/// Why:
///     cases compare copied sources,
///     planted sources,
///     logs and the results file byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { entries: string[]; files: Record<string, string> } | null
/// ```
pub fn tree_snapshot(directory: &Path) -> Value {
    // What: Check whether the directory exists before reading entries.
    // Why:  An absent context or evidence directory is captured as null.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!existsSync(directory)) return null;
    // ```
    let read = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Value::Null,
        Err(error) => panic!("artifact directory read failed: {error}"),
    };
    // What: Drop the initial read handle after confirming the directory exists.
    // Why:  The recursive helper re-reads each folder in sorted order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readdirSync(directory);
    // ```
    drop(read);
    // What: `entries` collects relative paths with trailing slashes on directories.
    // Why:  Directory fixtures distinguish a planted path directory from a file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries: string[] = [];
    // ```
    let mut entries: Vec<String> = Vec::new();
    // What: `files` maps each relative file path to its lossy UTF-8 text.
    // Why:  Artifact content verifies planted replacement and logs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files: Record<string, string> = {};
    // ```
    let mut files: Map<String, Value> = Map::new();
    // What: Walk the directory recursively from an empty relative prefix.
    // Why:  Context and evidence folders are flat in captured cases but nested folders stay supported.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // walk(directory, '');
    // ```
    walk_snapshot(directory, "", &mut entries, &mut files);
    // What: Build the two-field artifact object.
    // Why:  Expected cases compare this exact shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { entries, files };
    // ```
    let mut object: Map<String, Value> = Map::new();
    object.insert(
        "entries".to_string(),
        Value::Array(entries.into_iter().map(Value::String).collect()),
    );
    object.insert("files".to_string(), Value::Object(files));
    return Value::Object(object);
}

/// Walk one artifact directory and collect sorted entries and file contents.
///
/// What:
///     `walk_snapshot` reads each child,
///     pushes its relative path,
///     recurses into real directories and stores file text.
///     Its sibling following symlinks would loop on linked folders.
/// Why:
///     artifact snapshots stay deterministic and finite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const child of sorted(readdirSync(current, { withFileTypes: true }))) { ... }
/// ```
fn walk_snapshot(
    current: &Path,
    prefix: &str,
    entries: &mut Vec<String>,
    files: &mut Map<String, Value>,
) {
    // What: Read the current folder's entries into a vector for sorting.
    // Why:  Filesystem iteration order is not guaranteed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const children = [...readdirSync(current, { withFileTypes: true })];
    // ```
    let mut children: Vec<(String, fs::DirEntry)> = Vec::new();
    let read = fs::read_dir(current).expect("artifact folder is readable");
    for entry_result in read {
        let entry = entry_result.expect("artifact entry is readable");
        children.push((
            entry.file_name().to_string_lossy().into_owned(),
            entry,
        ));
    }
    // What: Sort children by file name before visiting them.
    // Why:  The captured listing uses JavaScript code-unit order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // children.sort((a, b) => a.name < b.name ? -1 : a.name > b.name ? 1 : 0);
    // ```
    children.sort_by(|left: &(String, fs::DirEntry), right: &(String, fs::DirEntry)| {
        return left.0.cmp(&right.0);
    });
    // What: Visit each sorted child and record its relative entry.
    // Why:  Entries and file contents follow the same sorted order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const child of children) { ... }
    // ```
    for (name, entry) in children {
        // What: `relative` prefixes the child name with the parent's relative path.
        // Why:  Artifact keys stay relative to the snapshot root.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const relative = prefix === '' ? name : `${prefix}/${name}`;
        // ```
        let relative: String = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        // What: `path` is the child's filesystem path.
        // Why:  File content and recursion read it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = join(current, name);
        // ```
        let path: PathBuf = entry.path();
        // What: Check the entry's own type without following a symlink.
        // Why:  Directories receive trailing slashes and recursion.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (entry.isDirectory()) { ... }
        // ```
        let kind = entry.file_type().expect("artifact entry type is readable");
        if kind.is_dir() {
            // What: Record the directory entry with a trailing slash.
            // Why:  The captured snapshot distinguishes directories from files.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // entries.push(`${relative}/`);
            // ```
            entries.push(format!("{relative}/"));
            // What: Recurse into the directory with the extended prefix.
            // Why:  Nested artifacts keep their relative paths.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // walk(path, relative);
            // ```
            walk_snapshot(path.as_path(), relative.as_str(), entries, files);
            continue;
        }
        // What: Record a regular file entry.
        // Why:  The listing names every file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // entries.push(relative);
        // ```
        entries.push(relative.clone());
        // What: Read the file bytes and decode lossily as UTF-8 text.
        // Why:  Expected artifact content compares the exact written text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // files[relative] = await readFile(path, 'utf8');
        // ```
        let bytes: Vec<u8> = fs::read(path.as_path()).expect("artifact file is readable");
        files.insert(
            relative,
            Value::String(String::from_utf8_lossy(bytes.as_slice()).into_owned()),
        );
    }
}
