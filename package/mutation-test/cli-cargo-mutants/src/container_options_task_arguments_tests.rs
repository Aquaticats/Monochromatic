//! What:
//!  Unit controls for the campaign task argument builder.
//! Why:
//!  The TypeScript suite checks forwarding order,
//!  quoting,
//!  repeated examine patterns and optional limits and passes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(buildTaskArguments({ scopeFlag: '--file', scope: 's', timeoutSeconds: 900 })).toEqual([...]);
//! ```

/// Import the parent builder and its types.
use super::{
    CampaignPasses,
    TaskArgumentsInput,
    build_task_arguments,
};
/// Import the flag constants for ordering checks.
use crate::container_options_constants::{
    BUILD_TIMEOUT_FLAG,
    CPUS_FLAG,
    EXAMINE_FLAG,
    MEMORY_FLAG,
    PASSES_FLAG,
    TIMEOUT_FLAG,
};

/// Builds minimal input with a scope and timeout.
fn base_input<'text>(
    scope_flag: &'text str,
    scope: &'text str,
    timeout_seconds: u64,
    examine: &'text [String],
) -> TaskArgumentsInput<'text> {
    return TaskArgumentsInput {
        scope_flag,
        scope,
        timeout_seconds,
        build_timeout_seconds: None,
        examine,
        memory: None,
        cpus: None,
        passes: None,
    };
}

/// Finds the index of one argument that every case requires.
fn position_of(
    arguments: &[String],
    item: &str,
) -> usize {
    let position: Option<usize> = arguments
        .iter()
        .position(|argument| return argument == item);
    return position.expect("argument is present");
}

/// Neither container limit is forwarded when neither is given.
#[test]
fn forwards_no_limits_by_default() {
    let examine: Vec<String> = Vec::<String>::new();
    let input: TaskArgumentsInput<'_> =
        base_input("--file", "src/native/a.rs", 900, examine.as_slice());
    assert_eq!(
        build_task_arguments(&input),
        vec![
            "--timeout".to_string(),
            "900".to_string(),
            "--file".to_string(),
            "src/native/a.rs".to_string(),
        ]
    );
}

/// Each limit forwards only when named,
/// memory before CPUs.
#[test]
fn forwards_named_container_limits() {
    let examine: Vec<String> = Vec::<String>::new();
    let mut memory_only: TaskArgumentsInput<'_> =
        base_input("--file", "s", 900, examine.as_slice());
    memory_only.memory = Some("4g");
    assert_eq!(
        build_task_arguments(&memory_only),
        ["--timeout", "900", "--file", "s", "--memory", "4g"]
            .iter()
            .map(|item| return item.to_string())
            .collect::<Vec<String>>()
    );
    let mut cpus_only: TaskArgumentsInput<'_> = base_input("--file", "s", 900, examine.as_slice());
    cpus_only.cpus = Some("3");
    assert_eq!(
        build_task_arguments(&cpus_only),
        ["--timeout", "900", "--file", "s", "--cpus", "3"]
            .iter()
            .map(|item| return item.to_string())
            .collect::<Vec<String>>()
    );
    let mut both: TaskArgumentsInput<'_> = base_input("--file", "s", 900, examine.as_slice());
    both.memory = Some("4g");
    both.cpus = Some("2.5");
    assert_eq!(
        build_task_arguments(&both),
        [
            "--timeout",
            "900",
            "--file",
            "s",
            "--memory",
            "4g",
            "--cpus",
            "2.5"
        ]
        .iter()
        .map(|item| return item.to_string())
        .collect::<Vec<String>>()
    );
}

/// Hostile text stays a single untouched argument.
#[test]
fn forwards_quoting_text_unchanged_as_single_arguments() {
    let examine: Vec<String> = Vec::<String>::new();
    let mut input: TaskArgumentsInput<'_> =
        base_input("--file", "src/native/a b.rs", 900, examine.as_slice());
    input.memory = Some("1 g; rm -rf 'x'");
    input.cpus = Some("$(id)\n2");
    assert_eq!(
        build_task_arguments(&input),
        vec![
            "--timeout".to_string(),
            "900".to_string(),
            "--file".to_string(),
            "src/native/a b.rs".to_string(),
            "--memory".to_string(),
            "1 g; rm -rf 'x'".to_string(),
            "--cpus".to_string(),
            "$(id)\n2".to_string(),
        ]
    );
}

/// Build timeout and examine patterns appear only when given.
#[test]
fn forwards_build_timeout_and_patterns_in_order() {
    let examine: Vec<String> = Vec::<String>::new();
    let plain: TaskArgumentsInput<'_> = base_input("--file", "s", 7, examine.as_slice());
    let plain_arguments: Vec<String> = build_task_arguments(&plain);
    assert!(
        !plain_arguments
            .iter()
            .any(|item| return item == BUILD_TIMEOUT_FLAG)
    );
    assert!(
        !plain_arguments
            .iter()
            .any(|item| return item == EXAMINE_FLAG)
    );
    let mut with_build: TaskArgumentsInput<'_> = base_input("--file", "s", 7, examine.as_slice());
    with_build.build_timeout_seconds = Some(11);
    let built: Vec<String> = build_task_arguments(&with_build);
    assert_eq!(built[position_of(&built, BUILD_TIMEOUT_FLAG) + 1], "11");
    assert_eq!(built[position_of(&built, TIMEOUT_FLAG) + 1], "7");
    let patterns: Vec<String> = vec![
        "replace foo|bar::baz".to_string(),
        "read_.*file".to_string(),
    ];
    let mut with_patterns: TaskArgumentsInput<'_> =
        base_input("--file", "s", 7, patterns.as_slice());
    with_patterns.memory = Some("4g");
    with_patterns.cpus = Some("3");
    let built_patterns: Vec<String> = build_task_arguments(&with_patterns);
    let mut found: Vec<String> = Vec::<String>::new();
    for (index, argument) in built_patterns.iter().enumerate() {
        if argument == EXAMINE_FLAG {
            found.push(built_patterns[index + 1].clone());
        }
    }
    assert_eq!(found, patterns);
    assert!(position_of(&built_patterns, EXAMINE_FLAG) < position_of(&built_patterns, MEMORY_FLAG));
    assert!(position_of(&built_patterns, MEMORY_FLAG) < position_of(&built_patterns, CPUS_FLAG));
}

/// A repeated identical pattern is forwarded once per occurrence.
#[test]
fn forwards_repeated_patterns_per_occurrence() {
    let patterns: Vec<String> = vec![
        "replace foo|bar::baz".to_string(),
        "replace foo|bar::baz".to_string(),
    ];
    let input: TaskArgumentsInput<'_> = base_input("--file", "s", 7, patterns.as_slice());
    let built: Vec<String> = build_task_arguments(&input);
    let count: usize = built
        .iter()
        .filter(|item| return *item == EXAMINE_FLAG)
        .count();
    assert_eq!(count, patterns.len());
}

/// Passes forward last only when named,
/// and the scope flag is the caller's.
#[test]
fn forwards_pass_count_last_and_uses_given_scope_flag() {
    let examine: Vec<String> = Vec::<String>::new();
    let plain: TaskArgumentsInput<'_> = base_input("--file", "s", 7, examine.as_slice());
    assert!(
        !build_task_arguments(&plain)
            .iter()
            .any(|item| return item == PASSES_FLAG)
    );
    let mut with_passes: TaskArgumentsInput<'_> = base_input("--file", "s", 7, examine.as_slice());
    with_passes.memory = Some("4g");
    with_passes.cpus = Some("3");
    with_passes.passes = Some(CampaignPasses::Two);
    let built: Vec<String> = build_task_arguments(&with_passes);
    assert_eq!(
        built[built.len() - 2..].to_vec(),
        vec![PASSES_FLAG.to_string(), "2".to_string()]
    );
    let mut pass_one: TaskArgumentsInput<'_> = base_input("--file", "s", 7, examine.as_slice());
    pass_one.passes = Some(CampaignPasses::One);
    let one_built: Vec<String> = build_task_arguments(&pass_one);
    assert_eq!(one_built[one_built.len() - 1], "1");
    let custom_flag: TaskArgumentsInput<'_> = base_input("--only", "x", 5, examine.as_slice());
    assert_eq!(
        build_task_arguments(&custom_flag),
        ["--timeout", "5", "--only", "x"]
            .iter()
            .map(|item| return item.to_string())
            .collect::<Vec<String>>()
    );
}
