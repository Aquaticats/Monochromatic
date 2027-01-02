//! What:
//!     The name checks and refusal sentences a place's rules use.
//! Why:
//!     The caller hands in the place's limit,
//!     provider word and mvm prefix;
//!     the crate itself names no provider.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/machine-name-rules.ts
//! ```

/// Import the UTF-16 length helper.
use super::words::js_utf16_len;

/// What:
///     `fn name_limit_sentence(limit: usize, provider_word: &str, prefix: &str) -> String`
///     words how a place's full-name limit counts mvm's prefix.
/// Why:
///     Both validation and a translated provider refusal print this sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beamNameLimitSentence(limit: number): string
/// ```
pub fn name_limit_sentence(
    limit: usize,
    provider_word: &str,
    prefix: &str,
) -> String {
    let available = limit as i64 - js_utf16_len(prefix) as i64;
    return format!(
        "{provider_word} allows at most {limit} characters for the full machine name including mvm's {prefix} prefix; mvm adds the {prefix} prefix before asking {provider_word}. Use at most {available} characters for the name you give mvm, using lowercase letters, digits or hyphens with no leading or trailing hyphen"
    );
}

/// What:
///     `fn is_hostname_char(character: char) -> bool` accepts ASCII letters,
///     digits and hyphen.
/// Why:
///     One machine name rule shares the RFC 1123 label body characters.
fn is_hostname_char(character: char) -> bool {
    return character.is_ascii_alphanumeric() || character == '-';
}

/// What:
///     `fn validate_rfc1123_machine_name(name, full_name_max_chars, provider_word, prefix) -> Result<(), String>`
///     checks one machine name as one RFC 1123 label after mvm's prefix.
/// Why:
///     The place refuses a name with an empty body,
///     wrong length,
///     edge hyphen or other character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validateBeamName(name: string): void
/// ```
pub fn validate_rfc1123_machine_name(
    name: &str,
    full_name_max_chars: usize,
    provider_word: &str,
    prefix: &str,
) -> Result<(), String> {
    let full_name = format!("{prefix}{name}");
    if name.is_empty() {
        return Err(String::from("invalid VM name: must not be empty"));
    }
    if js_utf16_len(full_name.as_str()) > full_name_max_chars {
        return Err(format!(
            "invalid VM name \"{name}\": machine name {full_name} exceeds {provider_word}'s name limit: {}",
            name_limit_sentence(full_name_max_chars, provider_word, prefix)
        ));
    }
    if name.starts_with('-') || name.ends_with('-') {
        return Err(format!(
            "invalid VM name \"{name}\": must not start or end with a hyphen"
        ));
    }
    for character in name.chars() {
        if !is_hostname_char(character) {
            return Err(format!(
                "invalid VM name \"{name}\": only letters, digits, and hyphens are allowed (no underscores or periods) for {provider_word} machine names"
            ));
        }
    }
    return Ok(());
}

/// What:
///     `fn validate_rfc1123_template_name(name, max_chars, provider_word) -> Result<(), String>`
///     checks one template name within a place's limit.
/// Why:
///     A template name carries no mvm prefix and must still be a valid label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validateBeamTemplateName(name: string): void
/// ```
pub fn validate_rfc1123_template_name(
    name: &str,
    max_chars: usize,
    provider_word: &str,
) -> Result<(), String> {
    if name.is_empty() {
        return Err(String::from("invalid template name: must not be empty"));
    }
    if js_utf16_len(name) > max_chars {
        return Err(format!(
            "invalid template name \"{name}\": template name exceeds {max_chars} characters"
        ));
    }
    if name.starts_with('-') || name.ends_with('-') {
        return Err(format!(
            "invalid template name \"{name}\": must not start or end with a hyphen"
        ));
    }
    for character in name.chars() {
        if !is_hostname_char(character) {
            return Err(format!(
                "invalid template name \"{name}\": only letters, digits, and hyphens are allowed for {provider_word} template names"
            ));
        }
    }
    return Ok(());
}

/// What:
///     `fn validate_lowercase_machine_name(name, full_name_max_chars, provider_word, prefix) -> Result<(), String>`
///     checks one machine name that must open with a lowercase letter and use no uppercase.
/// Why:
///     One place refuses uppercase,
///     a leading digit and a trailing hyphen in its names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validateGcloudName(name: string): void
/// ```
pub fn validate_lowercase_machine_name(
    name: &str,
    full_name_max_chars: usize,
    provider_word: &str,
    prefix: &str,
) -> Result<(), String> {
    let full_name = format!("{prefix}{name}");
    if name.is_empty() {
        return Err(String::from("invalid VM name: must not be empty"));
    }
    if js_utf16_len(full_name.as_str()) > full_name_max_chars {
        return Err(format!(
            "invalid VM name \"{name}\": machine name {full_name} exceeds {full_name_max_chars} characters"
        ));
    }
    let first = name.chars().next().unwrap_or('\0');
    if !first.is_ascii_lowercase() {
        return Err(format!(
            "invalid VM name \"{name}\": {provider_word} names must begin with a lowercase letter after the {prefix} prefix"
        ));
    }
    if name.ends_with('-') {
        return Err(format!(
            "invalid VM name \"{name}\": {provider_word} names must end with a letter or digit, not a hyphen"
        ));
    }
    for character in name.chars() {
        if !(character.is_ascii_lowercase()
            || character.is_ascii_digit()
            || character == '-')
        {
            return Err(format!(
                "invalid VM name \"{name}\": only lowercase letters, digits and hyphens are allowed for {provider_word} machine names"
            ));
        }
    }
    return Ok(());
}
