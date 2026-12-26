//! The key's name must be one key of this app and never the list of all apps.

/// What:
///     `key_path` is the registry key of an app's id.
/// Why:
///     The guard under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { keyPath } from './registration';
/// ```
use super::{
    activator_command,
    key_path,
};

/// What:
///     `#[test]` marks a function the test runner calls;
///     the test fails when it panics.
/// Why:
///     The key that `unregister` deletes must be one app's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('name', () => {});
/// ```
#[test]
fn an_empty_id_or_one_with_a_backslash_names_no_key() {
    // What:
    //     `assert_eq!(a, b)` fails the test when the two differ; `assert!(x)` when `x` is false.
    // Why:
    //     An empty id names the list of all apps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(a).toEqual(b);
    // ```
    assert!(key_path("").is_err());
    assert!(key_path("Company\\Product").is_err());
    assert!(key_path("Company.Product").is_ok());
}

#[test]
fn the_activator_command_runs_this_program_as_an_embedding_server() {
    let command = activator_command().expect("the current program path is readable");
    assert!(command.starts_with('"'), "{command}");
    assert!(command.ends_with("\" -Embedding"), "{command}");
}
