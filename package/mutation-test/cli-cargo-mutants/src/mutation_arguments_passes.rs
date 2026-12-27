//! What:
//!  The two-pass campaign value carried by `--passes`.
//! Why:
//!  Launcher options,
//!  task arguments and the campaign option parser all need one typed one-or-two value,
//!  and the captured JSON corpus spells it as the number 1 or 2.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // type Passes = 1 | 2;
//! ```

/// Import the flag name in the rejection sentence.
use crate::mutation_arguments_constants::PASSES_FLAG;
/// Import the message helper that prints an absent value as `undefined`.
use crate::mutation_arguments_error::CargoMutantsToolingError;
/// Import the optional-text renderer used by the exact error message.
use crate::mutation_arguments_json_text::optional_text;
/// Import the serializer trait so this enum writes as the number 1 or 2.
use serde::Serializer;

/// What:
///  Whether a campaign runs one pass or two.
///  The variants hold no payload because the only accepted values are one and two.
/// Why:
///  `--passes` accepts exactly `1` or `2`,
///  and the task arguments forward the chosen value as one string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Passes = 1 | 2;
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Passes {
    /// One pass over every mutant.
    One,
    /// Two passes:
    /// filtered tests first,
    /// then the whole suite for survivors.
    Two,
}

/// What:
///  Helpers for reading and spelling the pass count.
/// Why:
///  Task arguments and JSON fixtures need its numeric or text spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(passes)
/// ```
impl Passes {
    /// The integer spelling of this pass count.
    pub fn as_number(self) -> u8 {
        return match self {
            Passes::One => 1,
            Passes::Two => 2,
        };
    }

    /// The decimal text forwarded on a command line.
    pub fn as_text(self) -> &'static str {
        return match self {
            Passes::One => "1",
            Passes::Two => "2",
        };
    }

    /// Read the exact `--passes` value,
    /// accepting only `1` or `2`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// passesOf(value)
    /// ```
    pub fn from_value(value: Option<&str>) -> Result<Passes, CargoMutantsToolingError> {
        // What: Match the optional text against the only two accepted spellings.
        // Why: Every other value, including an absent one, reports the same sentence.
        match value {
            Some("1") => return Ok(Passes::One),
            Some("2") => return Ok(Passes::Two),
            _ => {
                let shown: &str = optional_text(value);
                return Err(CargoMutantsToolingError::new(format!(
                    "{PASSES_FLAG} must be 1 or 2, got {shown}."
                )));
            }
        }
    }
}

/// What:
///  Serialize the pass count as the JSON number 1 or 2.
/// Why:
///  The captured launcher options fixture and the TypeScript value use numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(passes)
/// ```
impl serde::Serialize for Passes {
    /// Write the numeric pass count into the serializer.
    fn serialize<S>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        return serializer.serialize_u8(self.as_number());
    }
}
