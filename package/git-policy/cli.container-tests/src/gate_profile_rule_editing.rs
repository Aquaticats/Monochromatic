//! What:
//!  Parsing a profile,
//!  selecting its mount family rule and editing one rule's name list.
//! Why:
//!  The derivation reads the host's profile through these steps
//!  and writes the edited profile back in the host's field order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // parsedProfile, mountFamilyRule, addedToRule, inAlphabeticalOrder
//! ```

/// Import the refusal type and its input names.
///
/// What:
///     `GateProfileError` carries one named refusal branch.
///     Its sibling returning a raw string would lose the TypeScript class name.
/// Why:
///     every malformed profile and missing mount rule refuses in the TypeScript words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw new NativeVerificationError(...)
/// ```
use crate::gate_profile_error::GateProfileError;
/// Import the ordered JSON value the rule lookup walks.
///
/// What:
///     `GateProfileJson` holds the profile's object entries in order.
///     Its sibling `serde_json::Value` would lose the order.
/// Why:
///     selection inspects each rule and editing preserves every field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { ProfileRule, ProfileText } from './native-gate-syscall-profile-the-profile-rules.ts';
/// ```
use crate::gate_profile_ordered_json::GateProfileJson;
/// Import the profile and rule records and the parse answer.
///
/// What:
///     `ProfileText`,
///     `ProfileRule` and `ParsedJson` are the shapes these functions exchange.
///     Its sibling untyped JSON values would let callers skip validation.
/// Why:
///     the derivation holds a checked profile and selected rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { ParsedJson, ProfileRule, ProfileText } from './native-gate-syscall-profile-the-profile-rules.ts';
/// ```
use crate::gate_profile_records::{
    ParsedJson,
    ProfileRule,
    ProfileText,
};
/// Import the rule shape checks used by selection and parsing.
///
/// What:
///     `is_profile_text`,
///     `names_the_mount_call` and `unconditional_rule` decide a profile and its rule.
///     Its sibling duplicating the checks in this file would let them drift.
/// Why:
///     parsing and selection share one definition of a valid profile and mount rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { isProfileText, namesTheMountCall, unconditionalRule } from './native-gate-syscall-profile-the-profile-rules.ts';
/// ```
use crate::gate_profile_rule_shapes::{
    is_profile_text,
    names_the_mount_call,
    parsed_json,
    unconditional_rule,
};
/// Import the shared locale collation comparator.
///
/// What:
///     `compare_collated` compares two strings in the captured ICU English order.
///     Its sibling Rust byte order would place `A` after `_` and differ from localeCompare.
/// Why:
///     The TypeScript sorts rule names with `localeCompare(..., 'en')`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // left.localeCompare(right, 'en')
/// ```
use crate::sidecar_locks_collation::compare_collated;
/// Put one call name into a sorted list of existing names.
///
/// What:
///     copies the names,
///     appends the new name and sorts the result by the captured locale order;
///     its sibling mutating the input slice would change a borrowed list.
/// Why:
///     The TypeScript `toSorted` returns a new list with duplicates kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inAlphabeticalOrder({ names, name }) {
///   return [...names, name].toSorted((one, two) => one.localeCompare(two, 'en'));
/// }
/// ```
pub fn in_alphabetical_order(
    names: &[String],
    name: &str,
) -> Vec<String> {
    // What: `to_vec` clones the borrowed names into a new owned list.
    // Why:  the sorted result must not mutate the caller's names.
    let mut together: Vec<String> = names.to_vec();
    // What: `to_string` allocates an owned copy of the borrowed call name.
    // Why:  the result list owns every element.
    together.push(name.to_string());
    together.sort_by(|left, right| {
        return compare_collated(left.as_str(), right.as_str());
    });
    return together;
}

/// Parse a profile's text,
/// refusing in words that name the file.
///
/// What:
///     parses the text and checks the profile shape;
///     its sibling trusting the parsed value would pass malformed rules to selection.
/// Why:
///     Every caller that reads a host profile refuses malformed text with its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parsedProfile({ profileText, profilePath }) {
///   const read = parsedJson(profileText);
///   if (read.kind === 'unread') throw new NativeVerificationError(`The seccomp profile ${profilePath} is not JSON this gate can read: ${read.said ?? ''}`);
///   if (!isProfileText(read.value)) throw new NativeVerificationError(`The seccomp profile ${profilePath} is not a seccomp profile this gate can read`);
///   return read.value;
/// }
/// ```
pub fn parsed_profile(
    profile_text: &str,
    profile_path: &str,
) -> Result<ProfileText, GateProfileError> {
    let read: ParsedJson = parsed_json(profile_text);
    let value: GateProfileJson = match read {
        ParsedJson::Read(found) => found,
        ParsedJson::Unread(said) => {
            // What: `Err` returns the not-JSON refusal naming the file and parser message.
            // Why:  the caller stops before selecting any rule.
            return Err(GateProfileError::SeccompProfileNotJson {
                profile_path: profile_path.to_string(),
                said,
            });
        }
    };
    if !is_profile_text(&value) {
        // What: `Err` returns the wrong-shape refusal naming the file.
        // Why:  a malformed profile is refused before rule lookup.
        return Err(GateProfileError::SeccompProfileNotProfile {
            profile_path: profile_path.to_string(),
        });
    }
    // What: `Ok` wraps the checked profile value in its success variant.
    // Why:  the caller receives a profile only after shape validation.
    return Ok(ProfileText {
        value,
    });
}

/// Select the unconditional `SCMP_ACT_ALLOW` rule that names mount.
///
/// What:
///     scans `syscalls` in order and returns the first rule that allows mount unconditionally;
///     its sibling accepting a narrowed rule would allow the calls only with a capability.
/// Why:
///     The sweep's calls must be added to the rule that always applies to gate containers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountFamilyRule({ profileText, profilePath }) {
///   const rules = profileText.syscalls ?? [];
///   const rule = rules.find((c) => c.action === 'SCMP_ACT_ALLOW' && namesTheMountCall({ rule: c }) && unconditionalRule({ rule: c }));
///   if (rule === undefined) throw new NativeVerificationError(`The seccomp profile ${profilePath} holds no unconditional SCMP_ACT_ALLOW rule that names mount, ...`);
///   return rule;
/// }
/// ```
pub fn mount_family_rule(
    profile_text: &ProfileText,
    profile_path: &str,
) -> Result<ProfileRule, GateProfileError> {
    let syscalls: &[GateProfileJson] = match profile_text.value.member("syscalls") {
        Some(GateProfileJson::Array(items)) => items.as_slice(),
        _ => &[],
    };
    for (index, candidate) in syscalls.iter().enumerate() {
        let allows: bool = match candidate.member("action") {
            Some(GateProfileJson::String(action)) => action.as_str() == "SCMP_ACT_ALLOW",
            _ => false,
        };
        if allows && names_the_mount_call(candidate) && unconditional_rule(candidate) {
            // What: `Ok` wraps the selected rule value and its index.
            // Why:  the editor replaces exactly this rule's names.
            return Ok(ProfileRule {
                index,
                // What: `clone` owns a copy of the selected rule's ordered object.
                // Why:  the returned rule outlives the profile borrow.
                value: candidate.clone(),
            });
        }
    }
    // What: `Err` names the file in the missing-mount-rule refusal.
    // Why:  the TypeScript refuses when no unconditional mount rule exists.
    return Err(GateProfileError::NoUnconditionalMountRule {
        profile_path: profile_path.to_string(),
    });
}

/// Return a profile with one rule's `names` replaced.
///
/// What:
///     clones the profile and replaces the selected rule's name list in place;
///     its sibling rebuilding the object would lose unknown fields and key order.
/// Why:
///     Every other rule and field of the host profile must stay as parsed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addedToRule({ parsed, replaced, names }) {
///   const syscalls = (parsed.syscalls ?? []).map((candidate) =>
///     candidate === replaced ? { ...candidate, names } : candidate);
///   return { ...parsed, syscalls };
/// }
/// ```
pub fn added_to_rule(
    parsed: &ProfileText,
    replaced: &ProfileRule,
    names: &[String],
) -> ProfileText {
    // What: `Vec::new` starts the ordered JSON array of rule names.
    // Why:  the new names become one JSON string array.
    let mut name_values: Vec<GateProfileJson> = Vec::new();
    for name in names {
        // What: `clone` makes each borrowed name an owned JSON string.
        // Why:  the updated profile owns its array.
        name_values.push(GateProfileJson::String(name.clone()));
    }
    let mut syscalls: Vec<GateProfileJson> = match parsed.value.member("syscalls") {
        Some(GateProfileJson::Array(items)) => items.clone(),
        _ => Vec::new(),
    };
    if replaced.index < syscalls.len() {
        let candidate: &mut GateProfileJson = &mut syscalls[replaced.index];
        // What: `set_member` replaces the rule's names at the existing key position.
        // Why:  the TypeScript spread keeps every other field and key order.
        candidate.set_member("names", GateProfileJson::Array(name_values));
    }
    let mut updated: GateProfileJson = parsed.value.clone();
    // What: `set_member` replaces the profile's syscalls list at its existing key position.
    // Why:  the TypeScript spread keeps top-level key order and unknown fields.
    updated.set_member("syscalls", GateProfileJson::Array(syscalls));
    // What: `ProfileText` wraps the updated ordered value as the success answer.
    // Why:  the caller serializes this profile into the derived text.
    return ProfileText {
        value: updated,
    };
}
