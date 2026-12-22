//! What:
//!  Pass one of a two-pass native mutation campaign:
//!  the tests that can reach the mutated files.
//! Why:
//!  The selection comes from the crate's own sources:
//!  the mutated file's top-level module,
//!  every module that reaches it,
//!  and the test targets that refer to those modules.
//!  Captured from `package/git-policy/cli/bin/native-pass-one.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { passOneFor, slowTestTargets } from './native-pass-one.ts';
//! ```

/// Import the message-carrying tooling error shared by campaign commands.
///
/// What:
///  `CargoMutantsToolingError` holds the exact refusal sentence and class name;
///  its sibling the scanner enum cannot carry the pass-one sentences.
/// Why:
///  every refusal here names `CargoMutantsToolingError` with an exact message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CargoMutantsToolingError } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError;
/// Import the shared module scanner's refusal type to translate into the tooling error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CargoMutantsToolingError } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::rust_module_error::CargoMutantsToolingError as ModuleScannerError;
/// Import the workspace module scanner and filterset builder.
///
/// What:
///  `test_scope` and `scope_filterset` read the crate's module graph and
///  produce the nextest filterset;
///  its sibling a second scanner here would drift from the mutation engine.
/// Why:
///  pass one selects tests with the shared mutation tooling's own analysis.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scopeFilterset, testScope, type TestScope } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::rust_module_test_scope::{
    TestScope,
    scope_filterset,
    test_scope,
};
/// Import serde serialization so the wrapper can print one pass-one answer.
use serde::Serialize;

/// Test targets that never take part in pass one.
///
/// What:
///  a slice of borrowed target names,
///  holding only the slow binary-level suite;
///  its sibling a fixed-length array would need a hand-counted length.
/// Why:
///  the binary suite is slow and exercises everything,
///  so pass two runs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const slowTestTargets: readonly string[] = ['native_binary'];
/// ```
pub const SLOW_TEST_TARGETS: &[&str] = &["native_binary"];

/// Characters that make a `--file` scope a glob rather than one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const globCharacters = '*?[]{}';
/// ```
const GLOB_CHARACTERS: &str = "*?[]{}";

/// The result of working out pass one for one campaign.
///
/// What:
///  `PassOne` owns the extended command,
///  the scanned `TestScope` and its filterset text;
///  its sibling a tuple would hide which value is which.
/// Why:
///  the campaign launcher reads all three from one answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PassOne = { command: readonly string[]; scope: TestScope; filterset: string };
/// ```
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PassOne {
    /// The campaign command with the test selection added.
    pub command: Vec<String>,
    /// The scope the scanner found.
    pub scope: TestScope,
    /// The nextest filterset the command carries.
    pub filterset: String,
}

/// What pass one needs from the caller.
///
/// What:
///  `PassOneInput` borrows the crate directory,
///  the `--file` scopes and the campaign command;
///  its sibling owned fields would copy the command on every call.
/// Why:
///  one record states every input without positional confusion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PassOneInput = { crateDirectory: string; scopes: readonly string[]; command: readonly string[] };
/// ```
#[derive(Debug)]
pub struct PassOneInput<'a> {
    /// Directory of the crate under test,
    /// which holds `Cargo.toml`.
    pub crate_directory: &'a str,
    /// The campaign's `--file` scopes,
    /// as paths relative to the crate directory.
    pub scopes: &'a [String],
    /// The campaign command pass one extends.
    pub command: &'a [String],
}

/// The shared test-selection adapter pass one calls.
///
/// What:
///  `TestSelectionArguments` exposes `select_tests_arguments`,
///  the shared mutation helper that inserts the filterset options into a command;
///  its sibling a hardcoded local copy would duplicate shared engine code.
/// Why:
///  the Rust port of `selectTestsArguments` is not yet exposed by the shared mutation crate,
///  so the engine owner binds this typed integration point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { selectTestsArguments } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';
/// ```
pub trait TestSelectionArguments {
    /// Insert the nextest filterset and no-tests option into one command.
    fn select_tests_arguments(
        &self,
        command: &[String],
        filterset: &str,
    ) -> Result<Vec<String>, CargoMutantsToolingError>;
}

/// Convert one module scanner refusal into the campaign tooling error.
fn scanner_error(error: ModuleScannerError) -> CargoMutantsToolingError {
    return CargoMutantsToolingError::new(error.to_string());
}

/// Whether one scope word holds a glob character.
fn holds_glob_character(scope: &str) -> bool {
    for character in scope.chars() {
        if GLOB_CHARACTERS.contains(character) {
            return true;
        }
    }
    return false;
}

/// Work out pass one for the files a campaign mutates.
///
/// What:
///  refuses empty and glob scopes,
///  runs the shared scope scan without the slow targets,
///  builds the filterset and asks the selection adapter to extend the command.
/// Why:
///  pass one's command and filterset must name every test that can reach the mutated files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function passOneFor({ crateDirectory, scopes, command }): Promise<PassOne>
/// ```
pub fn pass_one_for<S: TestSelectionArguments + ?Sized>(
    input: &PassOneInput<'_>,
    selection: &S,
) -> Result<PassOne, CargoMutantsToolingError> {
    if input.scopes.is_empty() {
        return Err(CargoMutantsToolingError::new(
            "--passes 2 needs at least one --file scope, because the tests that reach a file are found from the file.",
        ));
    }
    for scope in input.scopes {
        if holds_glob_character(scope.as_str()) {
            return Err(CargoMutantsToolingError::new(format!(
                "--passes 2 needs literal --file paths, but {scope} is a glob; name each file, or run one pass."
            )));
        }
    }
    // The slow binary targets left out of pass one.
    let mut excluded_targets: Vec<String> = Vec::new();
    for target in SLOW_TEST_TARGETS {
        excluded_targets.push(String::from(*target));
    }
    // The mutated files as the scanner takes them.
    let mutated_files: Vec<String> = input.scopes.to_vec();
    let scopes = match test_scope(
        input.crate_directory,
        mutated_files.as_slice(),
        excluded_targets.as_slice(),
    ) {
        Ok(found) => found,
        Err(error) => {
            return Err(scanner_error(error));
        }
    };
    // The first scanned scope, or no library module when the scanner found none.
    let scope: TestScope = match scopes.into_iter().next() {
        Some(found_scope) => found_scope,
        None => {
            return Err(CargoMutantsToolingError::new(format!(
                "--passes 2 found no library module for {}; the file is not declared by the library, so run one pass.",
                input.scopes.join(", ")
            )));
        }
    };
    // The nextest filterset that selects the scope.
    let filterset: String = match scope_filterset(&scope) {
        Ok(text) => text,
        Err(error) => {
            return Err(scanner_error(error));
        }
    };
    if filterset.is_empty() {
        return Err(CargoMutantsToolingError::new(format!(
            "--passes 2 found no tests that reach {}.",
            input.scopes.join(", ")
        )));
    }
    // The campaign command extended with the shared selection helper.
    let extended_command: Vec<String> =
        selection.select_tests_arguments(input.command, filterset.as_str())?;
    return Ok(PassOne {
        command: extended_command,
        scope,
        filterset,
    });
}

/// Sidecar controls for the captured pass-one cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // native-pass-one.unit.test.ts.
/// ```
#[cfg(test)]
#[path = "gate_checks_pass_one_tests.rs"]
mod tests;
