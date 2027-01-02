//! What:
//!     Words today's `validateGcloudName` refusal for one machine name.
//! Why:
//!     Podman refuses an invalid name in these words before Podman is asked,
//!     and the provider-record path validates the same rule,
//!     so the rule lives below both callers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/machine-name-rules.ts: validateGcloudName
//! ```

/// Prefix mvm gives every machine name it owns,
/// copied from `VM_PREFIX` in `package/mvm/cli/src/config.ts:14`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VM_PREFIX = 'mvm-';
/// ```
const VM_PREFIX: &str = "mvm-";

/// Longest Compute Engine instance name the provider-record path validator accepts,
/// copied from `MAX_GCLOUD_NAME_LENGTH` in `package/mvm/cli/src/backend/machine-name-rules.ts:147`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_GCLOUD_NAME_LENGTH = 63;
/// ```
const GCLOUD_NAME_MAX_LENGTH: usize = 63;

/// Word today's `validateGcloudName` refusal gives for one name,
/// or nothing when it accepts it.
/// What:
///     `pub(crate) fn gcloud_name_error(name: &str) -> Option<String>` checks non-emptiness,
///     the 63-character full-name limit,
///     a lowercase ASCII first letter,
///     a last character that is not a hyphen,
///     and the lowercase letters,
/// digits and hyphens alphabet,
///     answering the first failing sentence.
///     Its sibling is today's `validateGcloudName`.
/// Why:
///     Podman refuses an invalid name in these words before Podman is asked,
///     and the provider-record path validates the same rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gcloudNameError(name: string): string | undefined { const fullName = `mvm-${name}`; if (name.length === 0) return 'invalid VM name: must not be empty'; if (fullName.length > 63) return `invalid VM name "${name}": machine name ${fullName} exceeds 63 characters`; const first = name[0] ?? ''; if (!(first >= 'a' && first <= 'z')) return `invalid VM name "${name}": Google Compute Engine names must begin with a lowercase letter after the mvm- prefix`; if (name.endsWith('-')) return `invalid VM name "${name}": Google Compute Engine names must end with a letter or digit, not a hyphen`; for (const c of name) if (!/[a-z0-9-]/.test(c)) return `invalid VM name "${name}": only lowercase letters, digits and hyphens are allowed for Google Compute Engine machine names`; return undefined; }
/// ```
pub(crate) fn gcloud_name_error(name: &str) -> Option<String> {
    if name.is_empty() {
        return Some(String::from("invalid VM name: must not be empty"));
    }
    // What: the full machine name mvm would pass to the provider.
    // Why:  today's limit counts the full name in UTF-16 code units, as JavaScript does.
    let full_name: String = format!("{VM_PREFIX}{name}");
    if full_name.encode_utf16().count() > GCLOUD_NAME_MAX_LENGTH {
        return Some(format!(
            "invalid VM name \"{name}\": machine name {full_name} exceeds {GCLOUD_NAME_MAX_LENGTH} characters"
        ));
    }
    // What: the first character of the caller's name, or nothing when it has none.
    // Why:  the first character must be a lowercase ASCII letter.
    let Some(first) = name.chars().next() else {
        return Some(String::from("invalid VM name: must not be empty"));
    };
    if !first.is_ascii_lowercase() {
        return Some(format!(
            "invalid VM name \"{name}\": Google Compute Engine names must begin with a lowercase letter after the mvm- prefix"
        ));
    }
    if name.ends_with('-') {
        return Some(format!(
            "invalid VM name \"{name}\": Google Compute Engine names must end with a letter or digit, not a hyphen"
        ));
    }
    for character in name.chars() {
        if !(character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-') {
            return Some(format!(
                "invalid VM name \"{name}\": only lowercase letters, digits and hyphens are allowed for Google Compute Engine machine names"
            ));
        }
    }
    return None;
}
