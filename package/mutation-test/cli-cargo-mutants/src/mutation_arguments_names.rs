//! What:
//!  Pure builders for unit names,
//!  log paths and image tags of one campaign file.
//! Why:
//!  Every file gets names derived from its path,
//!  sanitized so hostile characters cannot escape the log directory or break systemd.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { stemOf, buildUnitName, buildLogBase, buildImageTag } from './names.ts';
//! ```

/// Import the one-pass character replacement used by unit and log names.
use crate::mutation_arguments_character_sets::{
    hyphenate_outside,
    starts_then_uses,
};
/// Import the placeholders,
/// limits and accepted character sets.
use crate::mutation_arguments_constants::{
    IMAGE_TAG_CHARACTERS,
    IMAGE_TAG_FIRST_CHARACTERS,
    LOG_NAME_CHARACTERS,
    MAXIMUM_IMAGE_TAG_LENGTH,
    MAXIMUM_UNIT_NAME_LENGTH,
    TAG_INDEX_PLACEHOLDER,
    TAG_LABEL_PLACEHOLDER,
    UNIT_NAME_CHARACTERS,
};
/// Import the tooling error returned by name rejections.
use crate::mutation_arguments_error::CargoMutantsToolingError;
/// Import JavaScript-compatible quoting for rejected names.
use crate::mutation_arguments_json_text::javascript_json_string;
/// Import the pure POSIX join used by the log path builder.
use crate::mutation_arguments_paths::join_posix;

/// What:
///  Remove a trailing `.rs` suffix from a source scope name.
/// Why:
///  Unit and log names use the file stem without the Rust extension.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stemOf('lock.rs');
/// ```
pub fn stem_of(file: &str) -> String {
    // What: `strip_suffix` returns `Option<&str>` because the suffix may be absent.
    // Why: A name without `.rs` stays unchanged.
    return match file.strip_suffix(".rs") {
        Some(stem) => String::from(stem),
        None => String::from(file),
    };
}

/// What:
///  Build the systemd unit name that runs one file's campaign.
/// Why:
///  Characters outside letters,
///  digits and hyphens become hyphens,
///  and the systemd length limit is checked before any unit starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// buildUnitName({ prefix: 'mutpar', label: 'w5', file: 'lock.rs' });
/// ```
pub fn build_unit_name(
    prefix: &str,
    label: &str,
    file: &str,
) -> Result<String, CargoMutantsToolingError> {
    let stem: String = stem_of(file);
    // What: Build the unsanitized `prefix-label-stem` text before hyphenation.
    // Why: The TypeScript template interpolates all three parts with hyphens between.
    let raw_name: String = format!("{prefix}-{label}-{stem}");
    let unit: String = hyphenate_outside(raw_name.as_str(), UNIT_NAME_CHARACTERS);
    // What: Count characters in the sanitized name.
    // Why: Sanitized unit names are ASCII, so this equals JavaScript's string length.
    let length: usize = unit.chars().count();
    if length > MAXIMUM_UNIT_NAME_LENGTH {
        let shown: String = javascript_json_string(file);
        return Err(CargoMutantsToolingError::new(format!(
            "The unit name for {shown} is {length} characters, over the limit of {MAXIMUM_UNIT_NAME_LENGTH}; use a shorter label or prefix."
        )));
    }
    return Ok(unit);
}

/// What:
///  Build the directory and file-name prefix of one file's attempt logs.
/// Why:
///  Attempt logs append an attempt number to this base,
///  and the sanitized stem stays directly below the log directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// buildLogBase({ directory: '/logs', prefix: 'mutpar', label: 'w5', file: 'lock.rs' });
/// ```
pub fn build_log_base(
    directory: &str,
    prefix: &str,
    label: &str,
    file: &str,
) -> String {
    let stem: String = stem_of(file);
    let sanitized_stem: String = hyphenate_outside(stem.as_str(), LOG_NAME_CHARACTERS);
    // What: Assemble the log file name from prefix,
    //  label and sanitized stem.
    // Why: The dot before `log` stays outside the sanitized stem.
    let file_name: String = format!("{prefix}-{label}-{sanitized_stem}.log");
    return join_posix(&[directory, file_name.as_str()]);
}

/// What:
///  Build the image tag of one file's campaign from a template.
/// Why:
///  The template must carry the file index so concurrent files never share a tag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// buildImageTag({ template: '{label}{index}', label: 'w5', index: 2 });
/// ```
pub fn build_image_tag(
    template: &str,
    label: &str,
    index: u64,
) -> Result<String, CargoMutantsToolingError> {
    if !template.contains(TAG_INDEX_PLACEHOLDER) {
        let shown: String = javascript_json_string(template);
        return Err(CargoMutantsToolingError::new(format!(
            "The tag template {shown} must contain {TAG_INDEX_PLACEHOLDER}, or concurrent campaigns would share one image tag."
        )));
    }
    // What: Replace every label placeholder first,
    //  then every index placeholder.
    // Why: A label is validated to contain no braces, so the order matches TypeScript.
    let with_label: String = template.replace(TAG_LABEL_PLACEHOLDER, label);
    let index_text: String = index.to_string();
    let tag: String = with_label.replace(TAG_INDEX_PLACEHOLDER, index_text.as_str());
    let too_long: bool = tag.chars().count() > MAXIMUM_IMAGE_TAG_LENGTH;
    if too_long
        || !starts_then_uses(
            tag.as_str(),
            IMAGE_TAG_FIRST_CHARACTERS,
            IMAGE_TAG_CHARACTERS,
        )
    {
        let shown: String = javascript_json_string(tag.as_str());
        return Err(CargoMutantsToolingError::new(format!(
            "The image tag {shown} is not valid: use up to {MAXIMUM_IMAGE_TAG_LENGTH} letters, digits, underscores, dots and hyphens, not starting with a dot or hyphen."
        )));
    }
    return Ok(tag);
}
