//! What:
//!  Direct Rust controls for the quoted-run and nested source-move path cases.
//! Why:
//!  the TypeScript suite asserts four spelling-disagreement answers and one `#[path]` rewrite
//!  that the committed corpus lacked as inputs,
//!  so each control selects the captured input and
//!  compares the Rust answer with the original TypeScript assertion.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // spellingsThatDisagree(input); pathAttributeRewritesOf({ source, placements }); rewriteText({ ... });
//! ```

/// Import the fixture support helpers for the five controls.
///
/// What:
///  `spellings_for` runs the spelling check on a selected fixture input;
///  `path_attribute_rewrites_for_source` returns its `#[path]` rewrite pairs;
///  `rewrite_text_for` rewrites one selected file text.
/// Why:
///  each control reuses the committed fixture input rather than copying its text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { spellingsFor, pathAttributeRewritesForSource, rewriteTextFor } from './fixtureSupport';
/// ```
mod assert_quoted_and_nested_move_paths_support;

/// Import the spelling fixture call.
///
/// What:
///  `spellings_for` calls `spellingsThatDisagree` with one captured input.
/// Why:
///  four controls assert its empty or refusal answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spellingsThatDisagree(input);
/// ```
use assert_quoted_and_nested_move_paths_support::path_attribute_rewrites_for_source;
/// Import the path-attribute fixture call.
///
/// What:
///  `path_attribute_rewrites_for_source` calls `pathAttributeRewritesOf` with one captured input.
/// Why:
///  the fifth control checks the bare sibling name pair is present.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await pathAttributeRewritesOf({ source, placements });
/// ```
use assert_quoted_and_nested_move_paths_support::rewrite_text_for;
/// Import the text rewrite fixture call.
///
/// What:
///  `rewrite_text_for` calls `rewriteText` with one captured input.
/// Why:
///  the fifth control compares the exact rewritten file text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // rewriteText(input);
/// ```
use assert_quoted_and_nested_move_paths_support::spellings_for;
/// Import the path rewrite record for the expected attribute pair.
///
/// What:
///  `PathRewrite` carries the `from` and `to` strings the control expects;
///  its sibling `CarriedFolder` names a whole folder move instead.
/// Why:
///  comparing the pair with the library's record type keeps both fields checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const expected: PathRewrite = { from: '...', to: '...' };
/// ```
use git_policy_cli_container_tests::source_move_path_types::PathRewrite;
/// Import the JSON value type for fixture selectors.
///
/// What:
///  `Value` is one JSON value in the captured case file;
///  its sibling `Map` is one JSON object inside it.
/// Why:
///  selectors inspect fixture fields to pick the exact input each control covers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // (input: unknown) => (input as { path?: string }).path === '...'
/// ```
use serde_json::Value;

/// A command argument array's absolute path beside flags is no folder path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(spellingsThatDisagree({ path: 'bin/a_git_stand_in.ts', ... })).toEqual([]);
/// ```
#[test]
fn reads_no_command_argument_array_as_path_folders_with_an_absolute_path_beside_flags() {
    // `refused` holds every refusal sentence for the captured argument-array input.
    let refused: Vec<String> = spellings_for(
        "spellings-that-disagree",
        "a command argument array holding an absolute path beside --flags",
        |input: &Value| {
            // `path` borrows the input's file path field.
            let path: Option<&str> = input["path"].as_str();
            // `before` borrows the pre-move text field.
            let before: Option<&str> = input["before"].as_str();
            // `return` selects the flags case by its unique --no-pager word.
            return path == Some("bin/a_git_stand_in.ts")
                && before.is_some_and(|text| return text.contains("--no-pager"));
        },
    );
    // `Vec::new` is the empty answer the TypeScript assertion expects.
    let expected: Vec<String> = Vec::new();
    // `assert_eq` checks no command argument array was read as a path's folders.
    assert_eq!(refused, expected);
}

/// An argument array's absolute path beside the command word is no folder path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(spellingsThatDisagree({ path: 'bin/a_git_stand_in.ts', ... })).toEqual([]);
/// ```
#[test]
fn reads_an_argument_array_absolute_path_beside_the_folder_name_as_no_path() {
    // `refused` holds every refusal sentence for the beside-the-command-word input.
    let refused: Vec<String> = spellings_for(
        "spellings-that-disagree",
        "an argument array's absolute path beside the folder's own name",
        |input: &Value| {
            // `path` borrows the input's file path field.
            let path: Option<&str> = input["path"].as_str();
            // `before` borrows the pre-move text field.
            let before: Option<&str> = input["before"].as_str();
            // `return` selects the input with no --no-pager flag before the command word.
            return path == Some("bin/a_git_stand_in.ts")
                && before.is_some_and(|text| return !text.contains("--no-pager"));
        },
    );
    // `Vec::new` is the empty answer the TypeScript assertion expects.
    let expected: Vec<String> = Vec::new();
    // `assert_eq` checks the absolute path beside "push" joins into no path of the crate.
    assert_eq!(refused, expected);
}

/// A literal and a deeper quoted run naming one file are refused once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(refused.length).toBe(1);
/// expect(refused[0]).toContain("a run's 'source_folder'");
/// ```
#[test]
fn refuses_a_literal_and_a_deeper_run_whose_file_stands_two_names_after_the_folder() {
    // `refused` holds the refusal sentences for the deeper-run input.
    let refused: Vec<String> = spellings_for(
        "spellings-that-disagree",
        "a literal and a run whose file stands two names after the folder",
        |input: &Value| {
            // `return` selects the deeper-run input by its unique file path.
            return input["path"].as_str() == Some("bin/two_spellings_of_a_deeper_path.ts");
        },
    );
    // `assert_eq` checks the TypeScript assertion of exactly one refusal.
    assert_eq!(refused.len(), 1);
    // `sentence` borrows that single refusal sentence.
    let sentence: &String = &refused[0];
    // `assert` checks the refusal names the run spelling the move left standing.
    assert!(
        sentence.contains("a run's 'source_folder'"),
        "refusal does not name the run's folder: {sentence}"
    );
}

/// A crate path inside the carried folder is read only when no child folder is named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(spellingsThatDisagree({ ..., childFolders: new Set(['typed_network_command_relay']) })).toEqual([]);
/// expect(spellingsThatDisagree({ ..., childFolders: new Set() }).length).toBe(1);
/// ```
#[test]
fn reads_no_crate_path_of_a_source_folder_standing_inside_the_carried_folder() {
    // `with_child` holds the answer when the inner folder is named as a child folder.
    let with_child: Vec<String> = spellings_for(
        "spellings-that-disagree",
        "the relay path with its child folder named",
        |input: &Value| {
            // `path` borrows the input's file path field.
            let path: Option<&str> = input["path"].as_str();
            // `folders` borrows the childFolder array of the input.
            let folders: &Vec<Value> = input["childFolders"]
                .as_array()
                .expect("childFolders field is a list");
            // `return` selects the call that names typed_network_command_relay as a child.
            return path == Some("bin/a_reader_of_the_relay.ts")
                && folders
                    .iter()
                    .any(|folder| return folder.as_str() == Some("typed_network_command_relay"));
        },
    );
    // `Vec::new` is the empty answer the first TypeScript assertion expects.
    let no_refusals: Vec<String> = Vec::new();
    // `assert_eq` checks the child folder's own path is no disagreement of this move.
    assert_eq!(with_child, no_refusals);
    // `without_child` holds the answer when no child folder is named.
    let without_child: Vec<String> = spellings_for(
        "spellings-that-disagree",
        "the relay path with no child folder named",
        |input: &Value| {
            // `path` borrows the input's file path field.
            let path: Option<&str> = input["path"].as_str();
            // `folders` borrows the childFolder array of the input.
            let folders: &Vec<Value> = input["childFolders"]
                .as_array()
                .expect("childFolders field is a list");
            // `return` selects the call whose childFolder list is empty.
            return path == Some("bin/a_reader_of_the_relay.ts") && folders.is_empty();
        },
    );
    // `assert_eq` checks the TypeScript assertion of exactly one refusal.
    assert_eq!(without_child.len(), 1);
}

/// A cross-folder `#[path]` value becomes the sibling's bare name in one target,
/// and the same value in file text is rewritten the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await pathAttributeRewritesOf({ source: 'src/transaction/transaction_owner.rs', placements }))
///   .toContainEqual({ from: '#[path = "../landing/held_push_holder_and_verdict_tests.rs"]',
///     to: '#[path = "held_push_holder_and_verdict_tests.rs"]' });
/// expect(rewriteText({ text, folder: 'transaction', placements, paths: [], pathAttributes, bareFolder: true }))
///   .toBe('#[path = "held_push_holder_and_verdict_tests.rs"]\nmod held_record_tests;\n');
/// ```
#[test]
fn rewrites_a_path_attribute_from_the_old_folder_to_the_sibling_bare_name_in_one_target() {
    // `rewrites` owns the longest-first `#[path]` pairs for the transaction owner source.
    let rewrites: Vec<PathRewrite> = path_attribute_rewrites_for_source(
        "path-attribute-rewrites",
        "src/transaction/transaction_owner.rs",
    );
    // `expected` is the TypeScript toContainEqual pair; `None` marks no whole-path or target-list flag.
    let expected: PathRewrite = PathRewrite {
        from: "#[path = \"../landing/held_push_holder_and_verdict_tests.rs\"]".to_string(),
        to: "#[path = \"held_push_holder_and_verdict_tests.rs\"]".to_string(),
        a_whole_path: None,
        a_list_of_every_target_folder: None,
    };
    // `assert` checks the pair is present, as the TypeScript assertion does.
    assert!(
        rewrites.contains(&expected),
        "path attribute pairs do not hold the bare sibling name: {rewrites:?}"
    );
    // `rewritten` owns the file text after applying the attribute rewrites.
    let rewritten: String = rewrite_text_for("rewrite-text", "transaction", "held_record_tests");
    // `expected_text` is the exact TypeScript output text.
    let expected_text: String =
        "#[path = \"held_push_holder_and_verdict_tests.rs\"]\nmod held_record_tests;\n".to_string();
    // `assert_eq` checks the file text carries the bare sibling name.
    assert_eq!(rewritten, expected_text);
}
