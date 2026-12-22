//! What:
//!  Small readers that spell one fixture outcome the way the TypeScript assertions did.
//! Why:
//!  The move tests assert path pairs,
//!  widened lines,
//!  commit words and tree text
//!  without repeating the same JSON walking code in every test.

/// Import JSON values.
use serde_json::Value;

/// Map placement records to the TypeScript assertion's `source -> target` strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// placements.map((placement) => `${placement.source} -> ${placement.target}`);
/// ```
pub fn placement_pairs(report: &Value) -> Vec<String> {
    return report["placements"]
        .as_array()
        .expect("report placements are an array")
        .iter()
        .map(|placement| {
            return format!(
                "{} -> {}",
                placement["source"].as_str().expect("source"),
                placement["target"].as_str().expect("target")
            );
        })
        .collect();
}

/// Map moved path pairs to the TypeScript assertion's `from -> to` strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// moved.map((path) => `${path.from} -> ${path.to}`);
/// ```
pub fn moved_pairs(report: &Value) -> Vec<String> {
    return report["moved"]
        .as_array()
        .expect("report moved paths are an array")
        .iter()
        .map(|moved| {
            return format!(
                "{} -> {}",
                moved["from"].as_str().expect("from"),
                moved["to"].as_str().expect("to")
            );
        })
        .collect();
}

/// Map widened items to the TypeScript assertion's `file: item` strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// widened.map((wide) => `${wide.file}: ${wide.item}`);
/// ```
pub fn widened_lines(report: &Value) -> Vec<String> {
    return report["widened"]
        .as_array()
        .expect("report widened items are an array")
        .iter()
        .map(|wide| {
            return format!(
                "{}: {}",
                wide["file"].as_str().expect("file"),
                wide["item"].as_str().expect("item")
            );
        })
        .collect();
}

/// Read one text field from a tree snapshot value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// tree[path]?.text ?? '';
/// ```
pub fn tree_text(
    tree: &Value,
    path: &str,
) -> String {
    return tree[path]["text"]
        .as_str()
        .unwrap_or("")
        .to_string();
}

/// Assert one report names every expected path in its commit list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const wanted of expected) expect(commitPaths).toContain(wanted);
/// ```
pub fn assert_commit_names(
    report: &Value,
    expected: &[&str],
) {
    // The commit path list as strings.
    let paths: Vec<&str> = report["commit"]["paths"]
        .as_array()
        .expect("commit paths are an array")
        .iter()
        .map(|path| return path.as_str().expect("path is text"))
        .collect();
    for wanted in expected {
        assert!(
            paths.contains(wanted),
            "commit paths do not name {wanted}: {paths:?}"
        );
    }
}
