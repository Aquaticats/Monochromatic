//! What a campaign that deferred its planted controls owes and whether it is met.
//!
//! What:
//!  Holds the typed validation record and the finalization refusal that joins failed obligations.
//! Why:
//!  A campaign whose controls unit ended without a matching record must never pass as validated.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-controls-obligation.ts: Validation, describeValidation, assertNotUnmet
//! ```

/// What:
/// `PlantedEvidenceError` is this crate's typed refusal for evidence inspection,
/// filesystem and parse failures;
/// its sibling a plain `String` would lose the error class name.
/// Why:
/// the finalization refusal here answers in this error type.
use crate::planted_evidence_error::PlantedEvidenceError;
/// What:
/// `PlantedObligation` is the typed record of one deferred obligation and `obligation_identity` renders its canonical identity text;
/// their sibling the raw manifest JSON would keep untyped fields.
/// Why:
/// the validation variants carry this obligation record and finalization names obligations by this identity.
use crate::planted_evidence_manifest::{
    PlantedObligation,
    obligation_identity,
};

/// How a directory's obligation stands.
///
/// What:
///  `Validation` has one variant per accepted state with its typed payload.
/// Why:
///  Finalization and descriptions branch on the state without parsing strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Validation =
///   | { directory: string; state: 'validated'; obligation: PlantedObligation; record: string }
///   | { directory: string; state: 'pending' | 'unvalidated'; obligation: PlantedObligation }
///   | { directory: string; state: 'invalid'; reason: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Validation {
    /// A matching record proves the obligation.
    Validated {
        /// Directory whose manifest holds the obligation.
        directory: String,
        /// The obligation that was validated.
        obligation: PlantedObligation,
        /// Path of the proving record.
        record: String,
    },
    /// The deferred invocation still runs and left no record yet.
    Pending {
        /// Directory whose manifest holds the obligation.
        directory: String,
        /// The obligation that is pending.
        obligation: PlantedObligation,
    },
    /// The deferred invocation ended without a matching record.
    Unvalidated {
        /// Directory whose manifest holds the obligation.
        directory: String,
        /// The obligation that was not validated.
        obligation: PlantedObligation,
    },
    /// The directory or its manifest cannot establish an obligation.
    Invalid {
        /// Directory whose manifest could not be used.
        directory: String,
        /// The refusal sentence.
        reason: String,
    },
}

/// Methods that read a validation's directory,
/// state name and optional payloads.
///
/// What:
///  Keeps state names and field access in one place.
/// Why:
///  Tests and reports print the same words the TypeScript state names use.
impl Validation {
    /// Borrow the directory this validation describes.
    ///
    /// What:
    ///  Returns the directory text stored by every variant.
    /// Why:
    ///  Descriptions and failure lines name the directory.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// validation.directory
    /// ```
    pub fn directory(&self) -> &str {
        match self {
            Validation::Validated {
                directory,
                ..
            }
            | Validation::Pending {
                directory,
                ..
            }
            | Validation::Unvalidated {
                directory,
                ..
            }
            | Validation::Invalid {
                directory,
                ..
            } => return directory.as_str(),
        }
    }

    /// Answer the state word the reference records.
    ///
    /// What:
    ///  Returns validated,
    ///  pending,
    ///  unvalidated or invalid.
    /// Why:
    ///  Captured validation records compare this word.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// validation.state
    /// ```
    pub fn state_name(&self) -> &'static str {
        match self {
            Validation::Validated {
                ..
            } => return "validated",
            Validation::Pending {
                ..
            } => return "pending",
            Validation::Unvalidated {
                ..
            } => return "unvalidated",
            Validation::Invalid {
                ..
            } => return "invalid",
        }
    }

    /// Borrow the obligation when this validation holds one.
    ///
    /// What:
    ///  Returns the obligation for validated,
    ///  pending and unvalidated states and nothing for invalid.
    /// Why:
    ///  Finalization compares expected obligations only with non-invalid validations.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// validation.state !== 'invalid' ? validation.obligation : undefined
    /// ```
    pub fn obligation(&self) -> Option<&PlantedObligation> {
        match self {
            Validation::Validated {
                obligation,
                ..
            }
            | Validation::Pending {
                obligation,
                ..
            }
            | Validation::Unvalidated {
                obligation,
                ..
            } => return Some(obligation),
            Validation::Invalid {
                ..
            } => return None,
        }
    }

    /// Borrow the proving record path when this validation is validated.
    ///
    /// What:
    ///  Returns the record path for validated and nothing otherwise.
    /// Why:
    ///  Tests and descriptions name the record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// validation.state === 'validated' ? validation.record : undefined
    /// ```
    pub fn record(&self) -> Option<&str> {
        match self {
            Validation::Validated {
                record,
                ..
            } => return Some(record.as_str()),
            Validation::Pending {
                ..
            }
            | Validation::Unvalidated {
                ..
            }
            | Validation::Invalid {
                ..
            } => return None,
        }
    }

    /// Borrow the invalid reason when this validation is invalid.
    ///
    /// What:
    ///  Returns the reason for invalid and nothing otherwise.
    /// Why:
    ///  Descriptions and failure lines quote the reason.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// validation.state === 'invalid' ? validation.reason : undefined
    /// ```
    pub fn reason(&self) -> Option<&str> {
        match self {
            Validation::Invalid {
                reason,
                ..
            } => return Some(reason.as_str()),
            Validation::Validated {
                ..
            }
            | Validation::Pending {
                ..
            }
            | Validation::Unvalidated {
                ..
            } => return None,
        }
    }
}

/// Say how one directory's obligation stands with where its proof lives.
///
/// What:
///  Renders the exact one-line description the reference logs.
/// Why:
///  Logs name the record or the unit,
///  invocation and log of an unmet obligation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// describeValidation(validation): string
/// ```
pub fn describe_validation(validation: &Validation) -> String {
    match validation {
        Validation::Invalid {
            directory,
            reason,
        } => {
            return format!("Planted controls of {directory}: invalid, {reason}.");
        }
        Validation::Validated {
            directory,
            record,
            ..
        } => {
            return format!("Planted controls of {directory}: validated by {record}.");
        }
        Validation::Pending {
            directory,
            obligation,
        }
        | Validation::Unvalidated {
            directory,
            obligation,
        } => {
            let where_text: String = format!(
                "unit {} (invocation {}), log {}",
                obligation.unit, obligation.invocation, obligation.log
            );
            if matches!(validation, Validation::Pending { .. }) {
                return format!(
                    "Planted controls of {directory}: no record yet; {where_text} still runs, so the mutant results hold only once it leaves a record."
                );
            }
            return format!(
                "Planted controls of {directory}: unvalidated; {where_text} ended without a matching record."
            );
        }
    }
}

/// Fail when obligations are unreadable,
/// lost or unmet.
///
/// What:
///  Joins every failed validation description and every lost expected obligation into one NativeVerificationError.
/// Why:
///  A campaign whose controls failed must never pass finalization.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assertNotUnmet({ validations, expected })
/// ```
pub fn assert_not_unmet(
    validations: &[Validation],
    expected: &[PlantedObligation],
) -> Result<(), PlantedEvidenceError> {
    let mut failed: Vec<String> = Vec::new();
    for validation in validations.iter() {
        if matches!(
            validation,
            Validation::Invalid { .. } | Validation::Unvalidated { .. }
        ) {
            failed.push(describe_validation(validation));
        }
    }
    let mut lost: Vec<&PlantedObligation> = Vec::new();
    for obligation in expected.iter() {
        let wanted_identity: String = obligation_identity(obligation);
        let mut held: bool = false;
        for validation in validations.iter() {
            let held_obligation: Option<&PlantedObligation> = validation.obligation();
            if let Some(found) = held_obligation
                && obligation_identity(found) == wanted_identity
            {
                held = true;
            }
        }
        if !held {
            lost.push(obligation);
        }
    }
    if failed.is_empty() && lost.is_empty() {
        return Ok(());
    }
    let mut message: String = String::from(
        "The mutants of this campaign were scored while a controls unit was to prove the planted controls, and that is not established. ",
    );
    message.push_str(failed.join(" ").as_str());
    for obligation in lost.iter() {
        message.push_str(
            format!(
                " The manifest no longer holds the obligation on unit {} (log {}).",
                obligation.unit, obligation.log
            )
            .as_str(),
        );
    }
    message.push_str(
        " The results are not validated; inspect the controls unit's log, then start this campaign again (it resumes) once a record exists.",
    );
    return Err(PlantedEvidenceError::verification(message));
}
