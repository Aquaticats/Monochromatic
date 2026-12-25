//! What:
//!  Fallible validators for launcher option values and environment entries.
//! Why:
//!  Every option is checked before anything starts,
//!  and each rejection names the option and the accepted text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { plainName, systemdValue, positiveWholeNumber, ... } from './validate.ts';
//! ```

/// Import the character-set checks shared by the validators.
use crate::mutation_arguments_character_sets::{
    is_positive_whole_number,
    starts_then_uses,
    uses_only,
};
/// Import the accepted character sets and launcher number limit.
use crate::mutation_arguments_constants::{
    ALPHANUMERIC_CHARACTERS,
    ENVIRONMENT_NAME_CHARACTERS,
    IMAGE_REPOSITORY_CHARACTERS,
    IMAGE_TAG_CHARACTERS,
    IMAGE_TAG_FIRST_CHARACTERS,
    MAXIMUM_IMAGE_TAG_LENGTH,
    MAXIMUM_WHOLE_NUMBER_DIGITS,
    PLAIN_NAME_CHARACTERS,
    SYSTEMD_VALUE_CHARACTERS,
    WORD_START_CHARACTERS,
};
/// Import the tooling error returned by every rejection.
use crate::mutation_arguments_error::CargoMutantsToolingError;
/// Import JavaScript-compatible quoting for the rejected value.
use crate::mutation_arguments_json_text::javascript_json_string;

/// What:
///  Accept a name of letters,
///  digits,
///  underscores and hyphens that starts with a letter or digit.
/// Why:
///  Labels and unit prefixes become parts of unit and file names,
///  so a slash or blank must fail early.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plainName({ option: 'label', value: 'w5' });
/// ```
pub fn plain_name(
    option: &str,
    value: &str,
) -> Result<String, CargoMutantsToolingError> {
    if !starts_then_uses(
        value,
        ALPHANUMERIC_CHARACTERS,
        PLAIN_NAME_CHARACTERS,
    ) {
        // What: Quote the rejected value the way the TypeScript message does.
        // Why: The fixture pins punctuation and newline escaping byte for byte.
        let shown: String = javascript_json_string(value);
        return Err(CargoMutantsToolingError::new(format!(
            "{option} must start with a letter or digit and use only letters, digits, underscores and hyphens, got {shown}."
        )));
    }
    return Ok(String::from(value));
}

/// What:
///  Accept a systemd resource value such as `12G`,
///  `500%` or `infinity`.
/// Why:
///  Unit memory and CPU caps reach systemd properties and must stay to plain characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// systemdValue({ option: '--unit-memory-max', value: '12G' });
/// ```
pub fn systemd_value(
    option: &str,
    value: &str,
) -> Result<String, CargoMutantsToolingError> {
    if !uses_only(value, SYSTEMD_VALUE_CHARACTERS) {
        let shown: String = javascript_json_string(value);
        return Err(CargoMutantsToolingError::new(format!(
            "{option} must be a systemd value such as 12G or 500%, got {shown}."
        )));
    }
    return Ok(String::from(value));
}

/// What:
///  Accept a positive whole number written without a sign,
///  leading zero or fraction,
///  and return it as an unsigned 64-bit integer.
///  `u64` is chosen over `u32` because ten digits exceed `u32`;
///  it is chosen over `f64` because option counts are whole numbers.
/// Why:
///  Timeouts,
///  attempts and task limits are numbers,
///  and the accepted text is bounded to ten digits so conversion is exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// positiveWholeNumber({ option: '--timeout', value: '900' });
/// ```
pub fn positive_whole_number(
    option: &str,
    value: &str,
) -> Result<u64, CargoMutantsToolingError> {
    if !is_positive_whole_number(value, Some(MAXIMUM_WHOLE_NUMBER_DIGITS)) {
        let shown: String = javascript_json_string(value);
        return Err(CargoMutantsToolingError::new(format!(
            "{option} must be a positive whole number, got {shown}."
        )));
    }
    // What: Parse the validated decimal digits into `u64`.
    // Why: Ten digits always fit, and a parse failure still reports the same sentence.
    return match value.parse::<u64>() {
        Ok(number) => Ok(number),
        Err(_) => {
            let shown: String = javascript_json_string(value);
            Err(CargoMutantsToolingError::new(format!(
                "{option} must be a positive whole number, got {shown}."
            )))
        }
    };
}

/// What:
///  Accept text that is non-empty and holds no NUL character.
/// Why:
///  Tasks,
///  markers and container limits reach process arguments that cannot hold NUL.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// nonEmptyText({ option: '--task', value: '//p:t' });
/// ```
pub fn non_empty_text(
    option: &str,
    value: &str,
) -> Result<String, CargoMutantsToolingError> {
    if value.is_empty() || value.contains('\0') {
        let shown: String = javascript_json_string(value);
        return Err(CargoMutantsToolingError::new(format!(
            "{option} must be non-empty text without NUL, got {shown}."
        )));
    }
    return Ok(String::from(value));
}

/// What:
///  Accept an environment entry of the form `NAME=value`.
/// Why:
///  `--setenv` passes each entry to one unit and the name must be a shell-style identifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// environmentEntry('NATIVE_MUTATION_SKIP_PLANTED=1');
/// ```
pub fn environment_entry(entry: &str) -> Result<String, CargoMutantsToolingError> {
    // What: `Option<usize>` holds the byte position of the first equals sign, or absence.
    // Why: The name ends at that separator while the value may hold anything except NUL.
    let separator: Option<usize> = entry.find('=');
    // What: Match the optional separator to extract the name slice.
    // Why: An entry without an equals sign has no name to validate.
    let valid_separator: bool = match separator {
        Some(position) => {
            let name: &str = &entry[..position];
            starts_then_uses(
                name,
                WORD_START_CHARACTERS,
                ENVIRONMENT_NAME_CHARACTERS,
            )
        }
        None => false,
    };
    if !valid_separator || entry.contains('\0') {
        let shown: String = javascript_json_string(entry);
        return Err(CargoMutantsToolingError::new(format!(
            "--setenv must look like NAME=value, got {shown}."
        )));
    }
    return Ok(String::from(entry));
}

/// What:
///  Accept the repository part of an image reference,
///  such as `localhost/product-test`.
/// Why:
///  The launcher builds `<repository>:<tag>` and passes it to Podman,
///  so a digest or blank must be rejected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// imageRepositoryName({ option: '--image-repository', value: 'localhost/product-test' });
/// ```
pub fn image_repository_name(
    option: &str,
    value: &str,
) -> Result<String, CargoMutantsToolingError> {
    if !starts_then_uses(
        value,
        ALPHANUMERIC_CHARACTERS,
        IMAGE_REPOSITORY_CHARACTERS,
    ) {
        let shown: String = javascript_json_string(value);
        return Err(CargoMutantsToolingError::new(format!(
            "{option} must start with a letter or digit and use only letters, digits, underscores, dots, hyphens, slashes and colons, got {shown}."
        )));
    }
    return Ok(String::from(value));
}

/// What:
///  Accept an image tag by itself,
///  the part after the colon of an image reference.
/// Why:
///  `--from-tag` is read from the command line and validated before any Podman call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// imageTagName({ option: '--from-tag', value: 'development' });
/// ```
pub fn image_tag_name(
    option: &str,
    value: &str,
) -> Result<String, CargoMutantsToolingError> {
    // What: Count Unicode scalar values once for the length ceiling.
    // Why: The accepted tag is ASCII so this matches JavaScript's length for valid tags.
    let too_long: bool = value.chars().count() > MAXIMUM_IMAGE_TAG_LENGTH;
    if too_long
        || !starts_then_uses(
            value,
            IMAGE_TAG_FIRST_CHARACTERS,
            IMAGE_TAG_CHARACTERS,
        )
    {
        let shown: String = javascript_json_string(value);
        return Err(CargoMutantsToolingError::new(format!(
            "{option} must be an image tag of up to {MAXIMUM_IMAGE_TAG_LENGTH} letters, digits, underscores, dots and hyphens that does not start with a dot or hyphen, got {shown}."
        )));
    }
    return Ok(String::from(value));
}
