//! What:
//!  Compare two semantic versions and choose the patch bump that makes a package's
//!  version higher than its first parent's.
//! Why:
//!  A hand-written higher version stays;
//!  an equal or lower version rises.
//!  When a branch raised a package to the version the first parent already holds,
//!  the landing commit must choose the next patch above the first parent instead of
//!  writing the same number again.
//!  Only a plain `major.minor.patch` release can be bumped automatically;
//!  anything else is reported for a bump by hand,
//!  as the dependent rule does.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // compareSemver(candidate, base); chooseVersionRise({ name, candidate, base });
//! ```

/// What:
///  The existing patch bump and its unsupported-version record.
/// Why:
///  A chosen bump is written in the same exact form the dependent rule uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ReleaseBump, UnsupportedVersion, patch_bump_version } from './dependent_version_release.ts';
/// ```
use crate::planning_version_bumps_of_dependents::dependent_version_release::{
    ReleaseBump,
    UnsupportedVersion,
    patch_bump_version,
};
/// The ordering of two versions.
use std::cmp::Ordering;

/// What:
///  A semver value split into its precedence parts.
/// Why:
///  Build metadata is ignored by precedence,
///  prerelease identifiers compare one by one,
///  and numeric core parts compare as numbers of any size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ParsedVersion = { major: string; minor: string; patch: string; prerelease: string[] };
/// ```
struct ParsedVersion {
    /// Major component digits.
    major: String,
    /// Minor component digits.
    minor: String,
    /// Patch component digits.
    patch: String,
    /// Dot-separated prerelease identifiers;
    /// empty for a release.
    prerelease: Vec<String>,
}

/// What:
///  Whether one string is a numeric identifier without a leading zero.
/// Why:
///  SemVer forbids leading zeroes and only allows digits in a numeric component.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isNumericIdentifier = (text) => /^(0|[1-9][0-9]*)$/.test(text);
/// ```
fn is_numeric_identifier(text: &str) -> bool {
    if text.is_empty() {
        return false;
    }
    for byte in text.bytes() {
        if !byte.is_ascii_digit() {
            return false;
        }
    }
    return text == "0" || !text.starts_with('0');
}

/// What:
///  Whether one prerelease identifier is valid SemVer text.
/// Why:
///  A prerelease part is dot-separated identifiers of digits,
///  letters or hyphens;
///  numeric identifiers keep no leading zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isPrereleaseIdentifier = (text) => text.length > 0 && /^[0-9A-Za-z-]+$/.test(text) && (!/^[0-9]+$/.test(text) || isNumericIdentifier(text));
/// ```
fn is_prerelease_identifier(text: &str) -> bool {
    if text.is_empty() {
        return false;
    }
    let mut all_digits: bool = true;
    for byte in text.bytes() {
        let allowed: bool = byte.is_ascii_alphanumeric() || byte == b'-';
        if !allowed {
            return false;
        }
        if !byte.is_ascii_digit() {
            all_digits = false;
        }
    }
    if all_digits {
        return is_numeric_identifier(text);
    }
    return true;
}

/// What:
///  Whether one build identifier is valid SemVer text.
/// Why:
///  Build identifiers are alphanumeric and hyphens,
///  and leading zeroes are allowed there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isBuildIdentifier = (text) => text.length > 0 && /^[0-9A-Za-z-]+$/.test(text);
/// ```
fn is_build_identifier(text: &str) -> bool {
    if text.is_empty() {
        return false;
    }
    for byte in text.bytes() {
        if !(byte.is_ascii_alphanumeric() || byte == b'-') {
            return false;
        }
    }
    return true;
}

/// What:
///  Parse one semantic version string.
/// Why:
///  Returns nothing for anything that is not SemVer,
///  so the caller reports the manifest version for a bump by hand instead of guessing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseSemver(text): ParsedVersion | undefined;
/// ```
fn parse_semver(text: &str) -> Option<ParsedVersion> {
    let without_build: &str = text.split_once('+').map_or(text, |(left, _)| return left);
    let (without_prerelease, prerelease_text): (&str, Option<&str>) = without_build
        .split_once('-')
        .map_or((without_build, None), |(left, right)| {
            return (left, Some(right));
        });
    let components: Vec<&str> = without_prerelease.split('.').collect();
    let [major, minor, patch] = components.as_slice() else {
        return None;
    };
    if !(is_numeric_identifier(major)
        && is_numeric_identifier(minor)
        && is_numeric_identifier(patch))
    {
        return None;
    }
    let mut prerelease: Vec<String> = Vec::new();
    if let Some(identifiers) = prerelease_text {
        for identifier in identifiers.split('.') {
            if !is_prerelease_identifier(identifier) {
                return None;
            }
            prerelease.push(String::from(identifier));
        }
    }
    if let Some((_, build)) = text.split_once('+') {
        for identifier in build.split('.') {
            if !is_build_identifier(identifier) {
                return None;
            }
        }
    }
    return Some(ParsedVersion {
        major: String::from(*major),
        minor: String::from(*minor),
        patch: String::from(*patch),
        prerelease,
    });
}

/// What:
///  Compare two numeric digit strings of arbitrary size.
/// Why:
///  Components have no leading zero after validation,
///  so the longer string is the larger number and equal lengths compare lexically.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const compareDigits = (left, right) => left.length < right.length ? -1 : left.length > right.length ? 1 : left < right ? -1 : left > right ? 1 : 0;
/// ```
fn compare_digits(
    left: &str,
    right: &str,
) -> Ordering {
    let length_order: Ordering = left.len().cmp(&right.len());
    if length_order != Ordering::Equal {
        return length_order;
    }
    return left.cmp(right);
}

/// What:
///  Compare two prerelease identifier lists.
/// Why:
///  A version without prerelease is higher than one with;
///  numeric identifiers compare numerically and rank below alphanumeric ones;
///  a shorter equal prefix ranks lower.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function comparePrerelease(left: string[], right: string[]): number;
/// ```
fn compare_prerelease(
    left: &[String],
    right: &[String],
) -> Ordering {
    if left.is_empty() && right.is_empty() {
        return Ordering::Equal;
    }
    if left.is_empty() {
        return Ordering::Greater;
    }
    if right.is_empty() {
        return Ordering::Less;
    }
    let count: usize = left.len().min(right.len());
    for index in 0..count {
        let ordering: Ordering = compare_identifier(&left[index], &right[index]);
        if ordering != Ordering::Equal {
            return ordering;
        }
    }
    return left.len().cmp(&right.len());
}

/// What:
///  Compare two prerelease identifiers.
/// Why:
///  SemVer gives numeric identifiers lower precedence than alphanumeric ones
///  and compares digits numerically.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compareIdentifier(left, right): number;
/// ```
fn compare_identifier(
    left: &str,
    right: &str,
) -> Ordering {
    let left_numeric: bool = left.bytes().all(|byte: u8| return byte.is_ascii_digit());
    let right_numeric: bool = right.bytes().all(|byte: u8| return byte.is_ascii_digit());
    if left_numeric && right_numeric {
        return compare_digits(left, right);
    }
    if left_numeric {
        return Ordering::Less;
    }
    if right_numeric {
        return Ordering::Greater;
    }
    return left.cmp(right);
}

/// What:
///  Compare two semantic versions by precedence.
/// Why:
///  Returns nothing when either version is not SemVer,
///  so an unparsable hand-written version is never silently lowered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compare_semver(left: string, right: string): number | undefined;
/// ```
pub fn compare_semver(
    left: &str,
    right: &str,
) -> Option<Ordering> {
    let parsed_left: ParsedVersion = parse_semver(left)?;
    let parsed_right: ParsedVersion = parse_semver(right)?;
    let core_left: [&str; 3] = [
        parsed_left.major.as_str(),
        parsed_left.minor.as_str(),
        parsed_left.patch.as_str(),
    ];
    let core_right: [&str; 3] = [
        parsed_right.major.as_str(),
        parsed_right.minor.as_str(),
        parsed_right.patch.as_str(),
    ];
    for index in 0..3 {
        let ordering: Ordering = compare_digits(core_left[index], core_right[index]);
        if ordering != Ordering::Equal {
            return Some(ordering);
        }
    }
    return Some(compare_prerelease(
        parsed_left.prerelease.as_slice(),
        parsed_right.prerelease.as_slice(),
    ));
}

/// What:
///  Whether a candidate version is higher than its first parent's.
/// Why:
///  An unparsable candidate or base is not proven higher,
///  so the caller reaches the bump attempt and reports it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const candidateIsHigher = (candidate: string, base: string) => compare_semver(candidate, base) === 1;
/// ```
pub fn candidate_is_higher(
    candidate: &str,
    base: &str,
) -> bool {
    return compare_semver(candidate, base) == Some(Ordering::Greater);
}

/// What:
///  What the rule does with one package's candidate and parent versions.
/// Why:
///  The caller either keeps the manifest,
///  rewrites it with the chosen bump,
///  or reports the version for a hand bump.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type VersionRise = { kind: 'keep' } | { kind: 'bump'; bump: ReleaseBump } | { kind: 'unsupported'; error: UnsupportedVersion };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum VersionRise {
    /// The candidate version is already higher than the first parent's.
    Keep,
    /// The candidate version rises to this value.
    Bump(
        /// The version before and after.
        ReleaseBump,
    ),
    /// The version cannot be bumped automatically.
    Unsupported(
        /// The package and its current version.
        UnsupportedVersion,
    ),
}

/// What:
///  Decide whether a content-changing package needs a patch rise.
/// Why:
///  A candidate version higher than its first parent's stays exactly as written.
///  Otherwise the target is one patch above the higher of the two when that version
///  is a plain release,
///  so the landed number is always higher than the first parent's
///  even after two branches chose the same next number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function choose_version_rise({ name, candidate, base }): VersionRise;
/// ```
pub fn choose_version_rise(
    name: &str,
    candidate: &str,
    base: &str,
) -> VersionRise {
    if candidate_is_higher(candidate, base) {
        return VersionRise::Keep;
    }
    let unsupported = || {
        return VersionRise::Unsupported(UnsupportedVersion {
            name: String::from(name),
            version: candidate.encode_utf16().collect(),
        });
    };
    let ordering: Option<Ordering> = compare_semver(candidate, base);
    if ordering == Some(Ordering::Less) {
        let base_units: Vec<u16> = base.encode_utf16().collect();
        return match patch_bump_version(name, base_units.as_slice()) {
            Ok(base_bump) => VersionRise::Bump(ReleaseBump {
                from: String::from(candidate),
                to: base_bump.to,
            }),
            Err(_) => unsupported(),
        };
    }
    let candidate_units: Vec<u16> = candidate.encode_utf16().collect();
    return match patch_bump_version(name, candidate_units.as_slice()) {
        Ok(candidate_bump) => {
            let target: String = if ordering == Some(Ordering::Equal) {
                candidate_bump.to
            } else {
                return unsupported();
            };
            VersionRise::Bump(ReleaseBump {
                from: String::from(candidate),
                to: target,
            })
        }
        Err(_) => unsupported(),
    };
}

/// Version precedence and target selection.
#[cfg(test)]
#[path = "dependent_version_semver_tests.rs"]
mod tests;
