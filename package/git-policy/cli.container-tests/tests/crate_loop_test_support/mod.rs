//! What:
//!  Shared disposable-fixture helpers for the crate-loop integration tests.
//! Why:
//!  Every test builds its own tree in a temporary folder from the committed
//!  fixture JSON and reads nothing from the live repository sources.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const tree = await makeFixture({ name, sources, rows });
//! ```

/// Import serde's JSON value type.
use git_policy_cli_container_tests::crate_loop_graph_sets::Graph;
use git_policy_cli_container_tests::crate_loop_use_shapes::Use;
use serde_json::{Map, Value};
/// Import path types.
use std::path::{Path, PathBuf};

/// Convert one parsed fixture value into the order-preserving JSON tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value as OrderedJson;
/// ```
pub fn ordered_of(value: &Value) -> git_policy_cli_container_tests::crate_loop_json_order::OrderedJson {
    use git_policy_cli_container_tests::crate_loop_json_order::OrderedJson;
    return match value {
        Value::Null => OrderedJson::Null,
        Value::Bool(flag) => OrderedJson::Bool(*flag),
        Value::Number(number) => OrderedJson::Number(number.as_f64().unwrap_or_default()),
        Value::String(text) => OrderedJson::String(text.clone()),
        Value::Array(items) => OrderedJson::Array(items.iter().map(ordered_of).collect()),
        Value::Object(map) => OrderedJson::Object(
            map.iter()
                .map(|(key, item)| return (key.clone(), ordered_of(item)))
                .collect(),
        ),
    };
}

/// The directory holding the captured crate-loop fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(manifestDir, 'fixtures/crate-loop-graph');
/// ```
pub fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/crate-loop-graph");
}

/// Read one captured fixture JSON file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFixture(path));
/// ```
pub fn read_fixture_json(relative: &str) -> Value {
    let full: PathBuf = fixture_root().join(relative);
    let text: String = std::fs::read_to_string(&full).expect("fixture file is readable");
    return serde_json::from_str(&text).expect("fixture file is valid JSON");
}

/// Write one fixture file,
/// creating its parent folders first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFixtureFile({ root, path, text });
/// ```
pub fn write_fixture_file(root: &Path, relative: &str, text: &str) {
    write_file(root, relative, text);
}

// Write one file, creating its parent folders first.
fn write_file(root: &Path, relative: &str, text: &str) {
    let full: PathBuf = root.join(relative);
    if let Some(parent) = full.parent() {
        std::fs::create_dir_all(parent).expect("fixture parent folder is created");
    }
    std::fs::write(&full, text).expect("fixture file is written");
}

// Pretty-print one JSON value with a trailing newline.
fn json_text(value: &Value) -> String {
    let mut text: String =
        serde_json::to_string_pretty(value).expect("fixture value serializes as JSON");
    text.push('\n');
    return text;
}

// The target-folder group file path under one tree.
const GROUP_FILE: &str =
    "package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json";

/// Build one disposable tree from a captured tree JSON and an optional group
/// file value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await makeFixture({ name, sources, rows });
/// ```
pub fn write_tree(
    tree_name: &str,
    group_override: Option<&Value>,
) -> (tempfile::TempDir, PathBuf) {
    let target: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&target).expect("crate target folder exists");
    let temporary = tempfile::tempdir_in(&target).expect("disposable fixture folder is created");
    let root: PathBuf = temporary.path().join("tree");
    let tree: Value = read_fixture_json(&format!("trees/{tree_name}.json"));
    let manifest: &str = tree["manifest"]
        .as_str()
        .expect("tree manifest is a string");
    write_file(&root, "package/git-policy/cli/Cargo.toml", manifest);
    let lifted: &str = tree["lifted"]
        .as_str()
        .expect("lifted libraries text is a string");
    write_file(
        &root,
        "package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json",
        lifted,
    );
    let mut after: Map<String, Value> = Map::new();
    after.insert(
        "placements".to_string(),
        tree["placements"].clone(),
    );
    after.insert(
        "folder_placement".to_string(),
        Value::Object(Map::new()),
    );
    let mut plan: Map<String, Value> = Map::new();
    plan.insert(
        "after_the_reformat".to_string(),
        Value::Object(after),
    );
    write_file(
        &root,
        "doc/planning/cli-git-source-layout-groups.json",
        &json_text(&Value::Object(plan)),
    );
    let sources: &Vec<Value> = tree["sources"]
        .as_array()
        .expect("tree sources are a list");
    for source in sources {
        let path: &str = source["path"].as_str().expect("source path is a string");
        let text: &str = source["text"].as_str().expect("source text is a string");
        let relative: String = format!("package/git-policy/cli/src/{path}");
        write_file(&root, &relative, text);
    }
    if let Some(group) = group_override {
        write_file(&root, GROUP_FILE, &json_text(group));
    } else if let Some(group) = tree.get("group") {
        write_file(&root, GROUP_FILE, &json_text(group));
    }
    return (temporary, root);
}

/// Read one fixture case with its tree and optional group data,
/// returning its root so the caller can run both the reading and the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = await makeFixture(...);
/// const reading = await readLoops({ root: fixture.root });
/// ```
pub fn group_override_for(case: &str) -> Option<Value> {
    return match case {
        "group-stands" => {
            let mut map: Map<String, Value> = Map::new();
            map.insert(
                "cli/ex".to_string(),
                Value::String("the_two_folders_that_use_each_other".to_string()),
            );
            map.insert(
                "cli/why".to_string(),
                Value::String("the_two_folders_that_use_each_other".to_string()),
            );
            Some(Value::Object(map))
        }
        "group-target" => {
            let mut rows: Map<String, Value> = Map::new();
            let mut ex: Map<String, Value> = Map::new();
            ex.insert(
                "stands_under".to_string(),
                Value::String("shelf_one".to_string()),
            );
            rows.insert("cli/ex".to_string(), Value::Object(ex));
            let mut why: Map<String, Value> = Map::new();
            why.insert(
                "stands_under".to_string(),
                Value::String("shelf_one".to_string()),
            );
            rows.insert("cli/why".to_string(), Value::Object(why));
            let mut map: Map<String, Value> = Map::new();
            map.insert("target_folders".to_string(), Value::Object(rows));
            Some(Value::Object(map))
        }
        _ => None,
    };
}

// Read one text field.
pub fn text_field(value: &Value, field: &str) -> String {
    return value[field].as_str().expect("field is text").to_string();
}

// Read one index field.
pub fn index_field(value: &Value, field: &str) -> usize {
    return value[field].as_u64().expect("field is a number") as usize;
}

// Read one string list.
pub fn strings_of(value: &Value) -> Vec<String> {
    return value
        .as_array()
        .expect("string list")
        .iter()
        .map(|item| return item.as_str().expect("text").to_string())
        .collect();
}

// Read one edge list.
pub fn edges_of(value: &Value) -> Vec<git_policy_cli_container_tests::crate_loop_graph_sets::Edge> {
    return value
        .as_array()
        .expect("edge list")
        .iter()
        .map(|item| {
            return git_policy_cli_container_tests::crate_loop_graph_sets::Edge {
                from: text_field(item, "from"),
                to: text_field(item, "to"),
            };
        })
        .collect();
}

// Read one use list.
pub fn uses_of_value(value: &Value) -> Vec<Use> {
    return value
        .as_array()
        .expect("use list")
        .iter()
        .map(|item| {
            return Use {
                from: text_field(item, "from"),
                written: text_field(item, "written"),
                item: text_field(item, "item"),
                to: text_field(item, "to"),
            };
        })
        .collect();
}

// Build the captured graph record from a Rust graph.
pub fn graph_value(graph: &Graph) -> Value {
    let nodes: Vec<Value> = graph
        .nodes
        .iter()
        .map(|node| return Value::String(node.clone()))
        .collect();
    let mut edge_items: Vec<Value> = Vec::new();
    for key in &graph.edge_order {
        if let Some(targets) = graph.edges.get(key) {
            let target_values: Vec<Value> = targets
                .iter()
                .map(|target| return Value::String(target.clone()))
                .collect();
            edge_items.push(Value::Array(vec![
                Value::String(key.clone()),
                Value::Array(target_values),
            ]));
        }
    }
    let mut map: Map<String, Value> = Map::new();
    map.insert("nodes".to_string(), Value::Array(nodes));
    map.insert("edges".to_string(), Value::Array(edge_items));
    return Value::Object(map);
}

// Render mutual pairs as arrays of two strings.
pub fn pairs_value(pairs: &[(String, String)]) -> Value {
    return Value::Array(
        pairs
            .iter()
            .map(|(one, other)| {
                return Value::Array(vec![
                    Value::String(one.clone()),
                    Value::String(other.clone()),
                ]);
            })
            .collect(),
    );
}
