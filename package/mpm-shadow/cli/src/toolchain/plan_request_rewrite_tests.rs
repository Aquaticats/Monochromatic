//! Unit tests of setting one plan entry's request to another request:
//! the text it writes,
//! what it refuses,
//! and the two shapes a plan can hold that it must not touch.
//! Each test works on its own text in memory;
//! nothing here reads or writes a real file.

use super::super::plan::parse_plan;
use super::super::scope::ScopeKind;
use super::plan_with_the_request_of;

/// What:
/// A plan the way people write one:
/// a comment above the file,
/// a comment beside the entry it changes,
/// a comment after it,
/// trailing commas,
/// and an order of its own that no alphabetical sort would give.
/// Why:
/// The write under test keeps every one of these bytes,
/// so the fixture has to hold all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLAN = `// The plan of this fixture ...`;
/// ```
const PLAN: &str = r#"// The plan of this fixture: people write these comments.
{
  "schemaVersion": 1,
  "tools": {
    // tokei counts lines; the numbers are compared while it is pinned.
    "tokei": {"request": "cargo:tokei@latest", "route": "cargo-binstall", "bins": ["tokei"]},
    "llama.cpp": {
      // The build this pin names; it moves only when a release is compared against it.
      "request": "github:ggml-org/llama.cpp@b9829",
      "route": "archive",
      "bins": [
        "llama-cli"
      ]
    },
    // Nothing follows this note; it is here to be kept.
  },
}
"#;

/// The one pair a test changes when it says nothing else.
fn the_one_request() -> Vec<(String, String)> {
    return vec![(
        String::from("llama.cpp"),
        String::from("github:ggml-org/llama.cpp@b9830"),
    )];
}

#[test]
fn the_request_moves_and_every_other_byte_stays() {
    let written = plan_with_the_request_of(
        ScopeKind::Repo,
        PLAN,
        "the fixture's plan",
        &the_one_request(),
    )
    .expect("the plan is written");
    let expected: String = PLAN.replace("llama.cpp@b9829", "llama.cpp@b9830");
    assert_eq!(
        written, expected,
        "every byte but the request's version is the person's"
    );
    // What: the plan reads back with the new request on that one row and the old one elsewhere.
    // Why: a written text that does not parse is refused by the writer, and the check that the version
    //  reached the right row is what tells this test the span was that entry's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plan = parsePlan('repo', written, 'label');
    // expect(plan.tools.find((t) => t.id === 'llama.cpp')?.request.text()).toBe('github:ggml-org/llama.cpp@b9830');
    // expect(plan.tools.find((t) => t.id === 'tokei')?.request.text()).toBe('cargo:tokei@latest');
    // ```
    let parsed = parse_plan(ScopeKind::Repo, &written, "the written plan").expect("it parses");
    let llama = parsed
        .tools
        .iter()
        .find(|tool| return tool.id == "llama.cpp")
        .expect("the row is there");
    assert_eq!(llama.request.text(), "github:ggml-org/llama.cpp@b9830");
    let tokei = parsed
        .tools
        .iter()
        .find(|tool| return tool.id == "tokei")
        .expect("the other row is there");
    assert_eq!(tokei.request.text(), "cargo:tokei@latest");
}

#[test]
fn a_request_the_entry_already_names_leaves_the_file_alone() {
    let requests: Vec<(String, String)> = vec![(
        String::from("llama.cpp"),
        String::from("github:ggml-org/llama.cpp@b9829"),
    )];
    let written = plan_with_the_request_of(ScopeKind::Repo, PLAN, "the fixture's plan", &requests)
        .expect("the plan is written");
    assert_eq!(written, PLAN, "nothing changed, so nothing is written");
}

#[test]
fn two_requests_of_one_plan_are_written_at_once() {
    let requests: Vec<(String, String)> = vec![
        (
            String::from("llama.cpp"),
            String::from("github:ggml-org/llama.cpp@b9830"),
        ),
        (String::from("tokei"), String::from("cargo:tokei@12.1.2")),
    ];
    let written = plan_with_the_request_of(ScopeKind::Repo, PLAN, "the fixture's plan", &requests)
        .expect("the plan is written");
    let expected: String = PLAN
        .replace("llama.cpp@b9829", "llama.cpp@b9830")
        .replace("cargo:tokei@latest", "cargo:tokei@12.1.2");
    assert_eq!(written, expected);
}

#[test]
fn a_tool_the_plan_does_not_hold_is_refused_by_name() {
    let requests: Vec<(String, String)> =
        vec![(String::from("cargo:nope"), String::from("cargo:nope@1.0.0"))];
    let refused = plan_with_the_request_of(ScopeKind::Repo, PLAN, "the fixture's plan", &requests)
        .expect_err("a tool the plan does not hold is refused");
    assert!(
        refused.message.contains("holds no tool named cargo:nope"),
        "{}",
        refused.message
    );
}

#[test]
fn a_request_after_a_nested_object_of_the_same_entry_is_the_one_written() {
    // What: a plan whose entry holds an object of objects before its `request`.
    // Why: the walk pairs each key span with the value span that follows it, so an entry whose
    //  `options` holds a nested object is what shows the pairing did not slip by one value:
    //  a walker that did would write the new request into a value of the options.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plan = '{ "tools": { "x": { "options": { "postinstall": { "when": "always", "link": { "sourceBin": "b", "linkName": "git", "linkDir": ".cache/b-bin" } } }, "route": "archive", "request": "github:a/b@1.0.0", "bins": ["b"] } } }';
    // ```
    let plan: &str = r#"{
  "schemaVersion": 1,
  "tools": {
    "x": {
      "options": {"postinstall": {"when": "always", "link": {"sourceBin": "b", "linkName": "git", "linkDir": ".cache/b-bin"}}},
      "route": "cargo-binstall",
      "request": "cargo:x@1.0.0",
      "bins": ["b"]
    }
  }
}
"#;
    let requests: Vec<(String, String)> = vec![(String::from("x"), String::from("cargo:x@2.0.0"))];
    let written = plan_with_the_request_of(ScopeKind::Repo, plan, "the fixture's plan", &requests)
        .expect("the plan is written");
    let expected: String = plan.replace(
        "      \"request\": \"cargo:x@1.0.0\",",
        "      \"request\": \"cargo:x@2.0.0\",",
    );
    assert_eq!(written, expected);
}

#[test]
fn a_plan_that_is_not_jsonc_is_refused_naming_the_file() {
    let refused = plan_with_the_request_of(
        ScopeKind::Repo,
        "{ \"tools\": ",
        "the broken plan",
        &the_one_request(),
    )
    .expect_err("a broken plan is refused");
    assert!(
        refused
            .message
            .contains("the broken plan is not valid JSONC"),
        "{}",
        refused.message
    );
}
