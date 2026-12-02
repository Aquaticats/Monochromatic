//! Unit tests of `bin`:
//! the output shape the IDE launcher pins,
//! built from a disposable scope.

use serde_json::{
    Map,
    Value,
};
use std::fs;

use super::bin_paths::{
    bin_paths_output,
    document_fields,
    render_bin_paths,
};
use super::fixtures::{
    SAMPLE_PLAN,
    sample_plan,
};
use super::plan::parse_plan;
use super::scope::ScopeKind;
use super::scope::{
    EXPOSURE_DIR_RELATIVE,
    EnvMap,
    global_scope,
    repo_scope,
};
use crate::test_scratch::scratch;

#[test]
fn the_output_has_the_three_keys_the_ide_parser_requires_and_lists_only_existing_links() {
    let directory = scratch();
    let home = directory.path().join("home");
    let root = directory.path().join("work");
    fs::create_dir_all(&home).expect("make home");
    let env = EnvMap::from_pairs(&[("HOME", home.to_str().expect("utf-8"))]);
    let scope = repo_scope(&root, &env).expect("a scope");
    fs::create_dir_all(&scope.exposure_dir).expect("make the exposure directory");
    fs::write(scope.exposure_dir.join("node"), "").expect("write a link stand-in");
    fs::write(scope.exposure_dir.join("uv"), "").expect("write a link stand-in");

    let document = bin_paths_output(&sample_plan(), &scope, &env).expect("an output");
    let object = document.as_object().expect("an object");
    let declared_keys: Vec<&str> = document_fields("", Vec::new(), Map::new())
        .iter()
        .map(|(key, _)| return *key)
        .collect();
    assert_eq!(
        object.keys().map(String::as_str).collect::<Vec<_>>(),
        declared_keys
    );
    assert_eq!(document["exposureDir"], EXPOSURE_DIR_RELATIVE);
    let bins = document["bins"].as_object().expect("an object");
    assert_eq!(bins.keys().collect::<Vec<_>>(), vec!["uv", "node"]);
    assert_eq!(
        bins["node"],
        scope.exposure_dir.join("node").to_str().expect("utf-8")
    );
    let dirs = document["pathDirs"].as_array().expect("an array");
    assert_eq!(dirs.len(), 1, "only the exposure directory exists");
    assert_eq!(dirs[0], scope.exposure_dir.to_str().expect("utf-8"));
    for entry in dirs {
        assert!(std::path::Path::new(entry.as_str().expect("text")).is_absolute());
    }
}

#[test]
fn a_binary_declared_twice_is_refused() {
    let source = SAMPLE_PLAN.replace("\"bins\": [\"fd\"]", "\"bins\": [\"slopo\"]");
    assert!(
        parse_plan(ScopeKind::Repo, &source, "plan").is_err(),
        "the plan reader already refuses the duplicate"
    );
    let mut plan = sample_plan();
    let conflicting = plan
        .tools
        .iter_mut()
        .find(|tool| return tool.id == "cargo:fd-find")
        .expect("the sample plan holds cargo:fd-find");
    conflicting.bins = vec!["slopo".to_string()];
    let env = EnvMap::from_pairs(&[("HOME", "/h")]);
    let scope = repo_scope(std::path::Path::new("/w"), &env).expect("a scope");
    let error = bin_paths_output(&plan, &scope, &env).expect_err("a duplicate name");
    assert!(error.message.contains("\"slopo\""), "{error}");
}

#[test]
fn the_rendered_text_is_pretty_json_with_a_trailing_newline() {
    let directory = scratch();
    let env = EnvMap::from_pairs(&[("HOME", directory.path().to_str().expect("utf-8"))]);
    let scope = global_scope(&env).expect("a scope");
    let document = bin_paths_output(&sample_plan(), &scope, &env).expect("an output");
    let text = render_bin_paths(&document);
    let declared_keys: Vec<&str> = document_fields("", Vec::new(), Map::new())
        .iter()
        .map(|(key, _)| return *key)
        .collect();
    let prefix: String = format!(
        "{{\n  \"{}\": \"{}\",\n  \"{}\": [",
        declared_keys[0], scope.exposure_dir_relative, declared_keys[1]
    );
    assert!(
        text.starts_with(&prefix),
        "the rendered document starts with the declaration order: {prefix:?}"
    );
    assert!(text.ends_with("}\n"));
    let parsed: Value = serde_json::from_str(&text).expect("JSON");
    assert_eq!(parsed, document);
}
