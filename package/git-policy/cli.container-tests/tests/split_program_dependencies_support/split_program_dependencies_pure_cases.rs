//! What:
//!  Direct vectors for the crate path helpers and line list readers.
//! Why:
//!  The captured TypeScript vectors pin word boundaries,
//!  comments in raw code,
//!  non-ASCII prefixes,
//!  empty paths,
//!  map insertion order and lost line records.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(writesCratePath({ code, path })).toBe(expected);
//! ```

/// Import the fixture JSON reader.
use super::split_program_dependencies_fixture_tree::read_fixture_json;
/// Import the insertion-ordered map matching TypeScript `Map`.
use git_policy_cli_container_tests::source_move_allow_collections::OrderedStringMap;
/// Import the shared manifest dependency entry record.
use git_policy_cli_container_tests::split_manifest_syntax::DependencyEntry;
/// Import the two sides record and source records.
use git_policy_cli_container_tests::split_program_dependencies::{
    LibraryFile,
    ProgramFile,
};
/// Import the public program dependency helpers.
use git_policy_cli_container_tests::split_program_dependencies::{
    library_crates_of,
    lines_to_lose,
    took_crates_of,
    writes_crate_path,
    written_crate_path_of,
    written_crate_path_of_a_library,
};
/// Import JSON values.
use serde_json::Value;
/// Import owned path types for source file records.
use std::path::PathBuf;

// Read one string list from a captured JSON array.
fn strings_of(value: &Value) -> Vec<String> {
    return value
        .as_array()
        .expect("captured field is an array")
        .iter()
        .map(|item| return item.as_str().expect("array item is text").to_string())
        .collect();
}

// Read an ordered map of string lists from captured pairs.
fn string_list_map_of(value: &Value) -> OrderedStringMap<Vec<String>> {
    // The map built from captured pairs.
    let mut map: OrderedStringMap<Vec<String>> = OrderedStringMap::new();
    for pair in value.as_array().expect("map pairs are an array") {
        let key: String = pair[0].as_str().expect("map key is text").to_string();
        map.insert(key, strings_of(&pair[1]));
    }
    return map;
}

// Read an ordered map of strings from captured pairs.
fn string_map_of(value: &Value) -> OrderedStringMap<String> {
    // The map built from captured pairs.
    let mut map: OrderedStringMap<String> = OrderedStringMap::new();
    for pair in value.as_array().expect("map pairs are an array") {
        let key: String = pair[0].as_str().expect("map key is text").to_string();
        let held: String = pair[1].as_str().expect("map value is text").to_string();
        map.insert(key, held);
    }
    return map;
}

// One dependency entry from a captured line object.
fn entry_of(value: &Value) -> DependencyEntry {
    return DependencyEntry {
        line: value["line"].as_str().unwrap_or("").to_string(),
        table: String::new(),
        crate_name: value["crate"].as_str().expect("crate is text").to_string(),
        package: String::new(),
        spans_lines: false,
    };
}

/// Captured `writtenCratePathOf` vectors.
#[test]
fn written_crate_path_vectors_match_capture() {
    let pure: Value = read_fixture_json("pure-cases.json");
    for item in pure["writtenCratePath"]
        .as_array()
        .expect("writtenCratePath is an array")
    {
        let crate_name: &str = item["crate"].as_str().expect("crate is text");
        assert_eq!(
            &Value::String(written_crate_path_of(crate_name)),
            &item["expected"]
        );
    }
}

/// Captured `writtenCratePathOfALibrary` vectors.
#[test]
fn written_crate_path_of_a_library_vectors_match_capture() {
    let pure: Value = read_fixture_json("pure-cases.json");
    for item in pure["writtenCratePathOfALibrary"]
        .as_array()
        .expect("writtenCratePathOfALibrary is an array")
    {
        let library: &str = item["library"].as_str().expect("library is text");
        assert_eq!(
            &Value::String(written_crate_path_of_a_library(library)),
            &item["expected"]
        );
    }
}

/// Captured `writesCratePath` vectors.
#[test]
fn writes_crate_path_vectors_match_capture() {
    let pure: Value = read_fixture_json("pure-cases.json");
    for item in pure["writesCratePath"]
        .as_array()
        .expect("writesCratePath is an array")
    {
        let code: &str = item["code"].as_str().expect("code is text");
        let path: &str = item["path"].as_str().expect("path is text");
        let expected: bool = item["expected"].as_bool().expect("expected is a bool");
        assert_eq!(
            writes_crate_path(code, path),
            expected,
            "code {code:?} path {path:?}"
        );
    }
}

/// Captured `libraryCratesOf` vectors.
#[test]
fn library_crates_of_vectors_match_capture() {
    let pure: Value = read_fixture_json("pure-cases.json");
    for item in pure["libraryCratesOf"]
        .as_array()
        .expect("libraryCratesOf is an array")
    {
        let lifted: Vec<String> = strings_of(&item["lifted"]);
        let map: OrderedStringMap<String> = library_crates_of(lifted.as_slice());
        let mut pairs: Vec<Value> = Vec::new();
        for (key, value) in map.iter() {
            pairs.push(Value::Array(vec![
                Value::String(key.clone()),
                Value::String(value.clone()),
            ]));
        }
        assert_eq!(&Value::Array(pairs), &item["expected"]);
    }
}

/// Captured `tookCratesOf` vectors.
#[test]
fn took_crates_of_vectors_match_capture() {
    let pure: Value = read_fixture_json("pure-cases.json");
    for item in pure["tookCratesOf"]
        .as_array()
        .expect("tookCratesOf is an array")
    {
        let input: &Value = &item["input"];
        let lines: Vec<DependencyEntry> = input["lines"]
            .as_array()
            .expect("lines are an array")
            .iter()
            .map(entry_of)
            .collect();
        let mut libraries: Vec<LibraryFile> = Vec::new();
        for one in input["libraries"]
            .as_array()
            .expect("libraries are an array")
        {
            libraries.push(LibraryFile {
                library: one["library"]
                    .as_str()
                    .expect("library is text")
                    .to_string(),
                file: PathBuf::from(one["file"].as_str().expect("file is text")),
                code: one["code"].as_str().expect("code is text").to_string(),
            });
        }
        let library_crates: OrderedStringMap<String> = string_map_of(&input["libraryCrates"]);
        let map = took_crates_of(lines.as_slice(), libraries.as_slice(), &library_crates);
        let mut pairs: Vec<Value> = Vec::new();
        for (key, value) in map.iter() {
            pairs.push(Value::Array(vec![
                Value::String(key.clone()),
                Value::Array(
                    value
                        .iter()
                        .map(|library| return Value::String(library.clone()))
                        .collect(),
                ),
            ]));
        }
        assert_eq!(&Value::Array(pairs), &item["expected"]);
    }
}

/// Captured `linesToLose` vectors.
#[test]
fn lines_to_lose_vectors_match_capture() {
    let pure: Value = read_fixture_json("pure-cases.json");
    for item in pure["linesToLose"]
        .as_array()
        .expect("linesToLose is an array")
    {
        let input: &Value = &item["input"];
        let lines: Vec<DependencyEntry> = input["lines"]
            .as_array()
            .expect("lines are an array")
            .iter()
            .map(entry_of)
            .collect();
        let mut program: Vec<ProgramFile> = Vec::new();
        for one in input["program"].as_array().expect("program is an array") {
            program.push(ProgramFile {
                file: PathBuf::from(one["file"].as_str().expect("file is text")),
                under: one["under"].as_str().expect("under is text").to_string(),
                code: one["code"].as_str().expect("code is text").to_string(),
            });
        }
        let held: Vec<String> = strings_of(&input["held"]);
        let library_crates: OrderedStringMap<String> = string_map_of(&input["libraryCrates"]);
        let took: OrderedStringMap<Vec<String>> = string_list_map_of(&input["took"]);
        let result = lines_to_lose(
            lines.as_slice(),
            program.as_slice(),
            held.as_slice(),
            &library_crates,
            &took,
        );
        let actual: Value = serde_json::to_value(result).expect("lost lines serialize as JSON");
        assert_eq!(&actual, &item["expected"]);
    }
}
