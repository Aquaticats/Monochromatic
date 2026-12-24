//! What:
//!  Typed conversions between launcher,
//!  shared unit and planted evidence failures.
//! Why:
//!  The executable keeps tooling refusals separate from unexpected class-named failures,
//!  while the compatibility trait carries the shared tooling error only.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // error instanceof CargoMutantsToolingError ? error.message : `${error.name}: ${error.message}`
//! ```

/// Import the launcher failure record.
use crate::git_mutation_parallel_launch::GitMutationLauncherError;
/// Import the planted evidence refusal type.
use crate::planted_evidence_error::PlantedEvidenceError;
/// Import the shared operational tooling refusal.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError;
/// Import the shared unit failure carrier.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_failure::MutationUnitsError;

/// What:
///  Convert a shared unit failure into the launcher's typed failure.
/// Why:
///  Tooling refusals stay actionable while unexpected failures keep their class name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error instanceof CargoMutantsToolingError ? error : new Error(error.message)
/// ```
pub(crate) fn units_error_to_launcher_error(error: MutationUnitsError) -> GitMutationLauncherError {
    return match error {
        MutationUnitsError::Tooling(inner) => GitMutationLauncherError::Tooling(inner),
        MutationUnitsError::Unexpected {
            name,
            message,
        } => unexpected_launcher_error(name.as_str(), message.as_str()),
    };
}

/// What:
///  Convert a planted evidence failure into the launcher's typed failure.
/// Why:
///  Tooling refusals keep their message while filesystem and verification failures keep their names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error instanceof CargoMutantsToolingError ? error : error
/// ```
pub(crate) fn planted_error_to_launcher_error(
    error: PlantedEvidenceError
) -> GitMutationLauncherError {
    return match error {
        PlantedEvidenceError::Tooling {
            message,
        } => GitMutationLauncherError::Tooling(CargoMutantsToolingError::new(message)),
        other => {
            let name: &'static str = other.name();
            let message: String = String::from(other.message());
            unexpected_launcher_error(name, message.as_str())
        }
    };
}

/// What:
///  Build the launcher failure for an unexpected JavaScript-style error name.
/// Why:
///  Plain `Error` prints with the `Error:` prefix while other classes keep their own name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name === 'Error' ? new Error(error.message) : new NamedError(error.name, error.message)
/// ```
fn unexpected_launcher_error(
    name: &str,
    message: &str,
) -> GitMutationLauncherError {
    if name == "Error" {
        return GitMutationLauncherError::Unexpected {
            message: String::from(message),
        };
    }
    return GitMutationLauncherError::UnexpectedNamed {
        name: String::from(name),
        message: String::from(message),
    };
}

/// What:
///  Convert a shared unit failure into a planted evidence error.
/// Why:
///  Program start failures for image inspection and controls starts keep their diagnostic text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw error;
/// ```
pub(crate) fn units_error_to_planted_error(error: MutationUnitsError) -> PlantedEvidenceError {
    return match error {
        MutationUnitsError::Tooling(inner) => PlantedEvidenceError::tooling(inner.message()),
        MutationUnitsError::Unexpected {
            name: _name,
            message,
        } => PlantedEvidenceError::run(message),
    };
}

/// What:
///  Convert any launcher failure back into the shared tooling error for the compatibility trait.
/// Why:
///  The existing synchronous integration point only carries tooling errors,
///  while the executable uses the detailed route that keeps failure classes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error instanceof CargoMutantsToolingError ? error : new CargoMutantsToolingError(error.message)
/// ```
pub(crate) fn launcher_error_to_tooling(
    error: GitMutationLauncherError
) -> CargoMutantsToolingError {
    return match error {
        GitMutationLauncherError::Tooling(inner) => inner,
        other => CargoMutantsToolingError::new(other.process_report()),
    };
}
