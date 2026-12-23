//! Select between GNU builds of the same release file for the repository's oldest supported glibc.
//! The lock is shared across machines,
//! so the resolver host's installed version cannot decide.
//! A different program with an otherwise equally good score must still produce the normal tie error.

/// Imports the borrowed-or-owned string type.
/// `Cow` keeps a borrowed asset name unless the glibc suffix must be trimmed into an owned one;
/// its siblings `&str` and `String` can only borrow or only own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string is always a value.
/// ```
use std::borrow::Cow;

/// Imports the platform checks.
/// `is_macos` and `is_musl` say whether the target platform is macOS or musl,
/// where a glibc requirement says nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isMacos, isMusl } from '../update_resolve.ts';
/// ```
use super::{
    is_macos,
    is_musl,
};

/// Major and minor components compare numerically,
/// so 2.9 comes before 2.36.
type Version = (u32, u32);

/// The owner's Linux baseline in `doc/decision/container-base-distro.md`,
/// December 21, 2026.
const SUPPORTED_GLIBC: Version = (2, 39);

/// The original asset name with just its optional glibc requirement separated out.
pub(super) struct Variant<'a> {
    /// Plain and versioned builds of one archive have the same base name and extension.
    archive: Cow<'a, str>,
    /// A plain build is the fallback when no compatible versioned build exists.
    requirement: Option<Version>,
}

/// Read the `-glibc2.36` suffix used by cargo-binstall v1.31.0.
/// A numeric requirement outside the baseline or one we cannot parse is ineligible.
/// Other names,
/// including a plain `-glibc` label,
/// retain their existing scores.
pub(super) fn compatible<'a>(
    name: &'a str,
    platform: &str,
) -> Option<Variant<'a>> {
    let Some((stem, version)) = name.rsplit_once("-glibc").filter(|(_, version)| {
        return !is_macos(platform)
            && !is_musl(platform)
            && version.starts_with(|c: char| return c.is_ascii_digit());
    }) else {
        return Some(Variant {
            archive: Cow::Borrowed(name),
            requirement: None,
        });
    };
    let (major, tail) = version.split_once('.')?;
    let (minor, extension) = tail.split_once('.').unwrap_or((tail, ""));
    let requirement: Version = (major.parse().ok()?, minor.parse().ok()?);
    if requirement > SUPPORTED_GLIBC || extension.starts_with(|c: char| return c.is_ascii_digit()) {
        return None;
    }
    let archive = if extension.is_empty() {
        stem.to_string()
    } else {
        format!("{stem}.{extension}")
    };
    return Some(Variant {
        archive: Cow::Owned(archive),
        requirement: Some(requirement),
    });
}

/// Narrow only a set of otherwise identical names.
/// Equal requirements remain a tie.
pub(super) fn prefer_compatible<T>(choices: &mut Vec<(Variant<'_>, T)>) {
    let Some((first, _)) = choices.first() else {
        return;
    };
    if choices
        .iter()
        .any(|(variant, _)| return variant.archive != first.archive)
    {
        return;
    }
    if let Some(highest) = choices
        .iter()
        .filter_map(|(variant, _)| return variant.requirement)
        .max()
    {
        choices.retain(|(variant, _)| return variant.requirement == Some(highest));
    }
}
