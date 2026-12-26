//! The four 16-bit numbers Windows VERSIONINFO carries as the binary file version.
//!
//! A plain version keeps suffix 99 and `-alpha.N` takes N,
//! so an alpha is below its version and the next patch or alpha
//! is above both.
//! The suffix matches Android's versionCode and the installer's `VersionInfoVersion`.

/// The suffix a plain version carries,
/// leaving 0 through 98 for alphas.
pub const STABLE_SUFFIX: u16 = 99;

/// The largest alpha number a version may carry,
/// below the plain version's suffix.
pub const MAXIMUM_ALPHA_NUMBER: u16 = STABLE_SUFFIX - 1;

/// Parses one 16-bit version word.
///
/// @param text - the decimal word text
/// @param name - the word's name for the error message
/// @returns the parsed word
fn parse_word(
    text: &str,
    name: &str,
) -> Result<u16, String> {
    // What:     `let Ok(word) = .. else` takes the number out, or leaves with the message.
    // Why:      The caller needs to know which part of the version cannot stand in a 16-bit field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const word = Number(text); if (!(word >= 0 && word <= 65535)) throw new Error(`${name} ...`);
    // ```
    let Ok(word) = text.parse::<u16>() else {
        return Err(format!(
            "{name} '{text}' is not a number from 0 to 65535 for the Windows file version"
        ));
    };
    return Ok(word);
}

/// Parses Cargo's `CARGO_PKG_VERSION_PRE` value into an alpha number,
/// or none for a plain version.
///
/// @param pre - the Cargo prerelease text
/// @returns the alpha number, or none for a plain version
fn alpha_number(pre: &str) -> Result<Option<u16>, String> {
    if pre.is_empty() {
        return Ok(None);
    }
    // What:     `strip_prefix` gives the text after "alpha.", or nothing when it does not start with it.
    // Why:      Another prerelease word has no agreed number here.
    let Some(digits) = pre.strip_prefix("alpha.") else {
        return Err(format!(
            "prerelease '{pre}' is not alpha.N for the Windows file version"
        ));
    };
    let number: u16 = parse_word(digits, "alpha number")?;
    if number > MAXIMUM_ALPHA_NUMBER {
        return Err(format!(
            "alpha number {number} is above the maximum {MAXIMUM_ALPHA_NUMBER} for the Windows file version"
        ));
    }
    return Ok(Some(number));
}

/// Builds the four 16-bit words of the Windows file version from Cargo's package version parts.
///
/// @param major - `CARGO_PKG_VERSION_MAJOR`
/// @param minor - `CARGO_PKG_VERSION_MINOR`
/// @param patch - `CARGO_PKG_VERSION_PATCH`
/// @param pre - `CARGO_PKG_VERSION_PRE`, either empty or `alpha.N`
/// @returns `[major, minor, patch, suffix]`, suffix 99 for a plain version and N for an alpha
/// @throws String when a word is not a number in range or the prerelease is not an accepted alpha
pub fn windows_version_words(
    major: &str,
    minor: &str,
    patch: &str,
    pre: &str,
) -> Result<[u16; 4], String> {
    let alpha: Option<u16> = alpha_number(pre)?;
    return Ok([
        parse_word(major, "major version")?,
        parse_word(minor, "minor version")?,
        parse_word(patch, "patch version")?,
        alpha.unwrap_or(STABLE_SUFFIX),
    ]);
}

/// Packs four 16-bit words into the integer `winresource::WindowsResource::set_version_info` takes.
///
/// @param words - `[major, minor, patch, suffix]`
/// @returns the packed 64-bit version value
pub fn packed_version(words: [u16; 4]) -> u64 {
    return (u64::from(words[0]) << 48)
        | (u64::from(words[1]) << 32)
        | (u64::from(words[2]) << 16)
        | u64::from(words[3]);
}

/// Unit tests of this module,
/// in its sidecar file.
#[cfg(test)]
#[path = "windows_version_resource_tests.rs"]
mod tests;
