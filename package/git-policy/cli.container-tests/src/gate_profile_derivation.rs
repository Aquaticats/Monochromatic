//! What:
//!  Deriving the gate's seccomp profile from the host's own profile.
//! Why:
//!  The gate containers carry the host's seccomp rules with the sweep's two
//!  mount-number calls added to the mount family's rule,
//!  and a profile that already allows both is returned unchanged.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // derivedSeccompProfile({ profileText, profilePath })
//! ```

/// Import the sweep's calls constant.
///
/// What:
///     `THE_CALLS_THE_MOUNT_SWEEP_ASKS` is the ordered call list the derivation checks and adds.
///     Its sibling duplicating the two names here would let the list drift.
/// Why:
///     Both missing-call detection and the added list use this one source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { theCallsTheMountSweepAsks } from './native-gate-syscall-profile-the-profile-rules.ts';
/// ```
use crate::gate_profile_constants::THE_CALLS_THE_MOUNT_SWEEP_ASKS;
/// Import the refusal type the profile reader returns.
///
/// What:
///     `GateProfileError` carries the named refusal branches.
///     Its sibling a plain message would lose the TypeScript class name.
/// Why:
///     malformed profiles and missing rules refuse through this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw new NativeVerificationError(...)
/// ```
use crate::gate_profile_error::GateProfileError;
/// Import the derived profile record.
///
/// What:
///     `DerivedSeccompProfile` holds the exact text and the calls added.
///     Its sibling a pair would hide which field is the artifact.
/// Why:
///     the gate writes the text and prints the added calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type DerivedSeccompProfile = { readonly text: string; readonly added: readonly string[] };
/// ```
use crate::gate_profile_records::DerivedSeccompProfile;
/// Import the checked profile and selected rule records.
///
/// What:
///     `ProfileText` and `ProfileRule` are the values those steps exchange.
///     Its sibling raw JSON values would skip the shape checks.
/// Why:
///     the derivation works on a checked profile and its mount rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { ProfileRule, ProfileText } from './native-gate-syscall-profile-the-profile-rules.ts';
/// ```
use crate::gate_profile_records::{
    ProfileRule,
    ProfileText,
};
/// Import the profile and rule lookup and editor.
///
/// What:
///     `parsed_profile`,
///     `mount_family_rule` and `added_to_rule` are the steps of the derivation,
///     and `in_alphabetical_order` inserts each missing call.
///     Its sibling one large function would make each validation branch untestable alone.
/// Why:
///     each step's refusal branch and ordering rule is checked by the fixture corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { addedToRule, inAlphabeticalOrder, mountFamilyRule, parsedProfile } from './native-gate-syscall-profile-the-profile-rules.ts';
/// ```
use crate::gate_profile_rule_editing::{
    added_to_rule,
    in_alphabetical_order,
    mount_family_rule,
    parsed_profile,
};

/// Derive the host profile with the sweep's calls added to the mount family's rule.
///
/// What:
///     parses the host's text,
///     selects the unconditional mount rule,
///     adds each missing call in alphabetical order,
///     and returns the profile text with tab indentation and newline;
///     its sibling writing the parsed value always would change an already-allowing host profile's bytes.
/// Why:
///     The gate containers get the host's own rules plus the two calls the sweep asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function derivedSeccompProfile({ profileText, profilePath }) {
///   const parsed = parsedProfile({ profileText, profilePath });
///   const rule = mountFamilyRule({ profileText: parsed, profilePath });
///   const missing = theCallsTheMountSweepAsks.filter((call) => !(rule.names ?? []).includes(call));
///   if (missing.length === 0) return { text: profileText, added: [] };
///   const names = missing.reduce((soFar, call) => inAlphabeticalOrder({ names: soFar, name: call }), rule.names ?? []);
///   return { text: `${JSON.stringify(addedToRule({ parsed, replaced: rule, names }), undefined, '\t')}\n`, added: missing };
/// }
/// ```
pub fn derived_seccomp_profile(
    profile_text: &str,
    profile_path: &str,
) -> Result<DerivedSeccompProfile, GateProfileError> {
    let parsed: ProfileText = parsed_profile(profile_text, profile_path)?;
    let rule: ProfileRule = mount_family_rule(&parsed, profile_path)?;
    let held: Vec<String> = rule.names();
    // What: `Vec::new` starts the ordered list of calls the rule lacks.
    // Why:  the sweep's call order must reach the result's added list.
    let mut missing: Vec<String> = Vec::new();
    for call in THE_CALLS_THE_MOUNT_SWEEP_ASKS {
        let mut is_held: bool = false;
        for name in &held {
            if name.as_str() == *call {
                is_held = true;
            }
        }
        if !is_held {
            // What: `to_string` allocates the missing call as an owned result element.
            // Why:  the returned added list owns its strings.
            missing.push((*call).to_string());
        }
    }
    if missing.is_empty() {
        // What: `Ok` wraps the unchanged profile text and an empty added list.
        // Why:  a host profile that already allows both calls is given as the host wrote it.
        return Ok(DerivedSeccompProfile {
            // What: `to_string` copies the borrowed profile text into the owned artifact.
            // Why:  the caller owns the derived text.
            text: profile_text.to_string(),
            // What: `Vec::new` makes the empty added list.
            // Why:  nothing was added.
            added: Vec::new(),
        });
    }
    let mut names: Vec<String> = held;
    for call in &missing {
        // What: `in_alphabetical_order` returns a new sorted list with this call inserted.
        // Why:  the TypeScript reduce inserts each missing call in turn.
        names = in_alphabetical_order(names.as_slice(), call.as_str());
    }
    let updated: ProfileText = added_to_rule(&parsed, &rule, names.as_slice());
    // What: `Ok` wraps the edited profile's serialized text and the added calls.
    // Why:  the gate writes that text into its evidence folder.
    return Ok(DerivedSeccompProfile {
        text: updated.json_text(),
        added: missing,
    });
}
