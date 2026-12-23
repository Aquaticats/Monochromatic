//! What:
//!  Pass 1 of a two-pass native mutation campaign:
//!  the tests that can reach the mutated files.
//! Why:
//!  Pass 1 runs only the tests whose module,
//!  or an importing module,
//!  reaches the mutated file,
//!  while the slow binary suite stays for pass 2.
//!  Captured from `package/git-policy/cli/bin/native-pass-one.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { passOneFor, slowTestTargets } from './native-pass-one.ts';
//! ```

/// Import the shared test-command selection helper.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_files_build::select_tests_arguments as shared_select_tests_arguments;
/// Import the shared tooling error returned by the argument parsers.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError;
/// Import the shared module scanner's tooling error,
/// a sibling record with the same TypeScript class name.
use monochromatic_mutation_test_cli_cargo_mutants::rust_module_error::CargoMutantsToolingError as ScannerToolingError;
/// Import the shared test-scope record and its two pure functions.
use monochromatic_mutation_test_cli_cargo_mutants::rust_module_test_scope::{
    TestScope,
    scope_filterset,
    test_scope,
};
/// Import the serializer so tests compare the pass-one record as JSON.
use serde::Serialize;
/// Import formatting for the pass-one error display.
use std::fmt;

/// Test targets that never take part in pass 1,
/// the slow binary-level suite that exercises everything.
pub const SLOW_TEST_TARGETS: &[&str] = &["native_binary"];
/// Characters that make a `--file` scope a glob rather than one file.
const GLOB_CHARACTERS: &str = "*?[]{}";

/// What:
///  A failure of pass-one preparation,
///  from a rejected option or from the shared module scanner.
/// Why:
///  The shared Rust crate keeps two tooling error records with the same TypeScript class name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PassOneError = CargoMutantsToolingError;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitMutationPassOneError {
    /// A rejected option or selector failure.
    Tooling(
        /// What:
        /// `CargoMutantsToolingError` is the shared crate's typed refusal for pass-one options and selectors;
        /// its sibling `ScannerToolingError` holds scan and filterset refusals instead.
        /// Why:
        /// a rejected option or selector keeps its own tooling refusal type.
        CargoMutantsToolingError,
    ),
    /// A scanner or filterset rejection.
    Scanner(
        /// What:
        /// `ScannerToolingError` is the shared crate's typed refusal for module scans and filtersets;
        /// its sibling `CargoMutantsToolingError` holds option refusals instead.
        /// Why:
        /// a rejected scan or filterset name keeps its own scanner refusal type.
        ScannerToolingError,
    ),
}

/// Helpers that expose the TypeScript class name.
impl GitMutationPassOneError {
    /// The stable TypeScript error class name.
    pub fn name(&self) -> &'static str {
        return "CargoMutantsToolingError";
    }
}

/// Render either contained tooling error as its sentence.
impl fmt::Display for GitMutationPassOneError {
    /// Write the contained error's message.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return match self {
            GitMutationPassOneError::Tooling(error) => write!(formatter, "{error}"),
            GitMutationPassOneError::Scanner(error) => write!(formatter, "{error}"),
        };
    }
}

/// Mark the pass-one error as a standard error.
impl std::error::Error for GitMutationPassOneError {}

/// Wrap an argument tooling error.
impl From<CargoMutantsToolingError> for GitMutationPassOneError {
    /// Place the argument error in its variant.
    fn from(error: CargoMutantsToolingError) -> Self {
        return GitMutationPassOneError::Tooling(error);
    }
}

/// Wrap a scanner tooling error.
impl From<ScannerToolingError> for GitMutationPassOneError {
    /// Place the scanner error in its variant.
    fn from(error: ScannerToolingError) -> Self {
        return GitMutationPassOneError::Scanner(error);
    }
}

/// What:
///  Pass 1 of a campaign.
/// Why:
///  The campaign command carries the nextest filterset and the scope names what it selected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PassOne = { readonly command: readonly string[]; readonly scope: TestScope; readonly filterset: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitMutationPassOne {
    /// Campaign command with the test selection added.
    pub command: Vec<String>,
    /// Tests and targets the selection covers.
    pub scope: TestScope,
    /// Nextest filterset the command carries.
    pub filterset: String,
}

/// What:
///  Typed integration point for the shared `selectTestsArguments` helper.
/// Why:
///  The shared Rust engine owns how a command receives a filterset,
///  and pass one calls this trait so callers can inject selection while the shared implementation is available below.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// selectTestsArguments({ command, filterset });
/// ```
pub trait GitMutationSelectTestsArguments {
    /// Add the test selection to one campaign command.
    fn select_tests_arguments(
        &self,
        command: &[String],
        filterset: &str,
    ) -> Result<Vec<String>, CargoMutantsToolingError>;
}

/// What:
///  Add the filterset and `--no-tests=pass` to a campaign command through the shared Rust helper.
/// Why:
///  The shared `campaign_files_build` helper owns insertion before the first bare `--`
///  and the empty-filterset refusal,
///  while callers keep the shared tooling error shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// selectTestsArguments({ command, filterset });
/// ```
pub fn select_tests_arguments(
    command: &[String],
    filterset: &str,
) -> Result<Vec<String>, CargoMutantsToolingError> {
    // What: Call the shared helper and translate its refusal into the argument tooling error.
    // Why:  The shared campaign files error renders the same name and message,
    //       while the pass-one error channel expects the argument tooling error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return selectTestsArguments({ command, filterset });
    // ```
    return match shared_select_tests_arguments(command, filterset) {
        Ok(selected_command) => Ok(selected_command),
        Err(error) => Err(CargoMutantsToolingError::new(error.to_string())),
    };
}

/// What:
///  The shared-engine selector for pass-one test selection.
/// Why:
///  Existing callers keep their trait objects,
///  and this type reaches the shared Rust helper without a custom stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const selector = ({ command, filterset }) => selectTestsArguments({ command, filterset });
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct GitMutationSharedSelectTestsArguments;

/// Implement the selector integration point through the shared Rust helper.
impl GitMutationSelectTestsArguments for GitMutationSharedSelectTestsArguments {
    /// Select tests through the shared helper.
    fn select_tests_arguments(
        &self,
        command: &[String],
        filterset: &str,
    ) -> Result<Vec<String>, CargoMutantsToolingError> {
        return crate::git_mutation_pass_one::select_tests_arguments(command, filterset);
    }
}

/// What:
///  Whether a scope contains any glob character.
/// Why:
///  Pass 1 must name literal files so every mutated file has one module to start from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// globCharacters.split('').some((character) => scope.includes(character));
/// ```
fn is_glob_scope(scope: &str) -> bool {
    for character in scope.chars() {
        if GLOB_CHARACTERS.contains(character) {
            return true;
        }
    }
    return false;
}

/// What:
///  Work out pass 1 for the files a campaign mutates.
/// Why:
///  The command extends the campaign command with the shared selector,
///  and bad scopes or scopes outside the library refuse before any test runs.
///  The caller supplies a resolved `crate_directory` and the typed selector integration point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await passOneFor({ crateDirectory, scopes: ['src/lock.rs'], command });
/// ```
pub fn pass_one_for(
    crate_directory: &str,
    scopes: &[String],
    command: &[String],
    select_tests: &dyn GitMutationSelectTestsArguments,
) -> Result<GitMutationPassOne, GitMutationPassOneError> {
    if scopes.is_empty() {
        return Err(GitMutationPassOneError::Tooling(
            CargoMutantsToolingError::new(
                "--passes 2 needs at least one --file scope, because the tests that reach a file are found from the file.",
            ),
        ));
    }
    for scope in scopes {
        if is_glob_scope(scope.as_str()) {
            return Err(GitMutationPassOneError::Tooling(
                CargoMutantsToolingError::new(format!(
                    "--passes 2 needs literal --file paths, but {scope} is a glob; name each file, or run one pass."
                )),
            ));
        }
    }
    // What: Convert the product's slice of names into the scanner's excluded-target list.
    // Why: The shared scanner takes owned strings while the constant stays a borrowed slice.
    let excluded_targets: Vec<String> = SLOW_TEST_TARGETS
        .iter()
        .map(|name| return String::from(*name))
        .collect();
    // What: Ask the shared scanner for the scopes,
    //  whose only element is the one scope TypeScript destructures.
    // Why: No element means no mutated file is a library module.
    let scope: Option<TestScope> =
        test_scope(crate_directory, scopes, excluded_targets.as_slice())?
            .into_iter()
            .next();
    let found_scope: TestScope = match scope {
        Some(found) => found,
        None => {
            return Err(GitMutationPassOneError::Tooling(
                CargoMutantsToolingError::new(format!(
                    "--passes 2 found no library module for {}; the file is not declared by the library, so run one pass.",
                    scopes.join(", ")
                )),
            ));
        }
    };
    let filterset: String = scope_filterset(&found_scope)?;
    if filterset.is_empty() {
        return Err(GitMutationPassOneError::Tooling(
            CargoMutantsToolingError::new(format!(
                "--passes 2 found no tests that reach {}.",
                scopes.join(", ")
            )),
        ));
    }
    let selected_command: Vec<String> =
        select_tests.select_tests_arguments(command, filterset.as_str())?;
    return Ok(GitMutationPassOne {
        command: selected_command,
        scope: found_scope,
        filterset,
    });
}

/// What:
///  Work out pass 1 with the real shared test-selection binding.
/// Why:
///  Callers that do not inject a selector get the shared Rust helper's result directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await passOneFor({ crateDirectory, scopes, command });
/// ```
pub fn pass_one_for_with_shared_selection(
    crate_directory: &str,
    scopes: &[String],
    command: &[String],
) -> Result<GitMutationPassOne, GitMutationPassOneError> {
    // What: Run pass one with the shared selector implementation.
    // Why:  The selection adds the computed filterset through the shared Rust helper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return passOneFor({ crateDirectory, scopes, command });
    // ```
    return pass_one_for(
        crate_directory,
        scopes,
        command,
        &GitMutationSharedSelectTestsArguments,
    );
}
