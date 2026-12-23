//! What:
//! Cleans one raw package version the way Starship 1.28.0's shared package formatter does:
//! removing every double quote,
//! trimming surrounding whitespace,
//! and stripping a leading `v`.
//! Why:
//! Every package manifest reader passes its raw version through this one step before formatting,
//! so quotes left by a pattern and a leading `v` in a manifest never reach the shown value.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function cleanAPackageVersion(version: string): string;
//! ```


/// What:
/// Cleans one raw package version into the value Starship formats.
/// `String` is the owned result that outlives the manifest text;
/// its sibling `&str` could not keep a new cleaned text.
/// Why:
/// Starship v1.28.0 `src/modules/package.rs:441-453` applies exactly this cleanup before its version format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cleanAPackageVersion(version: string): string {
///   return version.replaceAll('"', '').trim().replace(/^v/, '');
/// }
/// ```
pub fn clean_a_package_version(version: &str) -> String {
    // What:
    // `.replace('"', "")` returns a new owned text with every double quote removed.
    // Why:
    // Starship's formatter removes all double quotes from the raw version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const withoutQuotes = version.replaceAll('"', '');
    // ```
    let without_quotes: String = version.replace('"', "");
    // What:
    // `.trim()` borrows the text with leading and trailing whitespace removed,
    // `.trim_start_matches('v')` strips any leading `v`,
    // and `.to_string()` copies the borrowed slice into an owned `String`.
    // Why:
    // The caller keeps a text that has neither surrounding space nor a leading `v`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return withoutQuotes.trim().replace(/^v/, '');
    // ```
    return without_quotes.trim().trim_start_matches('v').to_string();
}

/// What:
/// Builds the text Starship's default package version format shows for a raw version.
/// Why:
/// The default `version_format` is `v${raw}`,
/// so every manifest getter answers with one leading `v`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function starshipPackageVersion(version: string): string {
///   return `v${cleanAPackageVersion(version)}`;
/// }
/// ```
pub fn starship_package_version(version: &str) -> String {
    // What:
    // `format!` builds the owned shown text from Starship's default `v${raw}` version format.
    // Why:
    // The caller receives exactly the version value Starship's package module prints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `v${cleanAPackageVersion(version)}`;
    // ```
    return format!("v{}", clean_a_package_version(version));
}
