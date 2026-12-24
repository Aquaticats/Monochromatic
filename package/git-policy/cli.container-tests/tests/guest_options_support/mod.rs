//! Shared test helpers for the captured guest option fixture tests.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { fixture, stringList, objectOf } from './support.ts';
//! ```

// Import backend record builders for command line tests.
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackend,
    guest_backend_of,
    kind_of,
};
// Import the name-check enum for detached script cases.
use git_policy_cli_container_tests::guest_options_command_line::GuestNameCheck;
// Import Value for semantic JSON comparisons against fixtures.
use serde_json::Value;

/// Parse one committed fixture by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(join(fixtureDir, name), 'utf8'));
/// ```
pub fn fixture(name: &str) -> Value {
    // Select the embedded fixture text by its file name.
    let text: &str = match name {
        "constants.json" => include_str!("../../fixtures/mvm-guest-options/constants.json"),
        "options.json" => include_str!("../../fixtures/mvm-guest-options/options.json"),
        "listing.json" => include_str!("../../fixtures/mvm-guest-options/listing.json"),
        "backend.json" => include_str!("../../fixtures/mvm-guest-options/backend.json"),
        "command-line.json" => include_str!("../../fixtures/mvm-guest-options/command-line.json"),
        "reboot-request.json" => {
            include_str!("../../fixtures/mvm-guest-options/reboot-request.json")
        }
        "error.json" => include_str!("../../fixtures/mvm-guest-options/error.json"),
        "recipe-step.json" => include_str!("../../fixtures/mvm-guest-options/recipe-step.json"),
        _ => panic!("unknown fixture {name}"),
    };
    // Parse the embedded JSON and fail loudly on a corrupt fixture.
    return serde_json::from_str(text).expect("committed fixture must parse");
}

/// Copy a JSON string array into owned Strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (value as string[]).map((word) => word);
/// ```
pub fn string_array(value: &Value) -> Vec<String> {
    // Borrow the array or fail loudly on a fixture shape error.
    let items: &Vec<Value> = match value.as_array() {
        Some(items) => items,
        None => panic!("expected a JSON array"),
    };
    // Own one String per array element.
    return items
        .iter()
        .map(|item| return item.as_str().expect("word").to_owned())
        .collect();
}

/// Build a JSON string array from borrowed Strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...words];
/// ```
pub fn string_list(words: &[String]) -> Value {
    // Turn each borrowed word into a JSON string value.
    return Value::Array(
        words
            .iter()
            .map(|word| return Value::from(word.as_str()))
            .collect(),
    );
}

/// Build a JSON object from field pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(pairs);
/// ```
pub fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    // Start with an empty JSON object.
    let mut map: serde_json::Map<String, Value> = serde_json::Map::new();
    // Insert each field.
    for (key, value) in pairs {
        map.insert(key.to_owned(), value);
    }
    // Return the JSON object value.
    return Value::Object(map);
}

/// Convert an optional word list into a JSON array or null.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// words ?? null;
/// ```
pub fn option_words(words: &Option<Vec<String>>) -> Value {
    // Present lists compare as arrays; absent lists as null.
    return match words {
        Some(list) => string_list(list),
        None => Value::Null,
    };
}

/// Convert an optional boolean into a JSON bool or null.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value ?? null;
/// ```
pub fn option_bool(value: Option<bool>) -> Value {
    // Present booleans compare as bools; absent ones as null.
    return match value {
        Some(flag) => Value::Bool(flag),
        None => Value::Null,
    };
}

/// Build one backend record from its captured kind word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const backend = GUEST_BACKENDS[kind];
/// ```
pub fn backend_of_word(word: &str) -> GuestBackend {
    // Parse the closed kind and build the backend record.
    let kind = kind_of(word).expect("known backend kind");
    return guest_backend_of(kind);
}

/// Parse a captured name-check word into the typed choice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const check = input.nameCheck;
/// ```
pub fn name_check_of(word: &str) -> GuestNameCheck {
    // Map the captured spelling to the closed enum.
    return match word {
        "launcher" => GuestNameCheck::Launcher,
        "step" => GuestNameCheck::Step,
        "none" => GuestNameCheck::None,
        _ => panic!("unknown name check {word}"),
    };
}

/// Normalize repository-root argument words to the fixture's `<repo>` prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// word.startsWith(`${repoRoot}/`) ? `<repo>${word.slice(repoRoot.length)}` : word;
/// ```
pub fn normalize_recipe_words(
    words: Vec<String>,
    repo_root: &str,
) -> Vec<String> {
    // Replace only words that begin with the repository root path.
    let prefix: String = format!("{repo_root}/");
    return words
        .into_iter()
        .map(|word| {
            return match word.strip_prefix(prefix.as_str()) {
                Some(rest) => format!("<repo>/{rest}"),
                None => word,
            };
        })
        .collect();
}

/// Create a disposable folder under the package target for a test fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtemp(join(packageTarget, 'guest-options-'));
/// ```
pub fn disposable_folder() -> tempfile::TempDir {
    // Ensure the target parent exists, then make a unique folder in it.
    let parent = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&parent).expect("test target folder");
    return tempfile::tempdir_in(parent).expect("disposable fixture folder");
}
