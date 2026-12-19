//! What:
//!     Finds the one value this package needs in what `df` and `diskutil` print,
//!     and the drive in a Windows path.
//! Why:
//!     These are plain text functions,
//!     so the macOS and Windows ones are tested on every computer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function mountedDevice(output: string): string; // throws
//! export function volumeUuid(output: string): string; // throws
//! export function windowsDrive(path: string): string; // throws
//! export function withoutVerbatimPrefix(path: string): string;
//! ```

/// What:
///     The device in the table `df -P` prints:
///     the first word of the last row that starts with `/dev/`.
///     `Result<&str, &'static str>` is either a piece of `output`,
///     lent rather than copied,
///     or a fixed message.
/// Why:
///     The heading is translated and a mount point may hold spaces,
///     so only the first word of a data row can be relied on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountedDevice(output: string): string // throws
/// ```
pub(crate) fn mounted_device(output: &str) -> Result<&str, &'static str> {
    // `.rev()` walks the rows from the last one, which is where the data stands.
    for row in output.lines().rev() {
        let trimmed: &str = row.trim();
        // `.next()` gives the first piece, and `.unwrap_or(trimmed)` the whole row when there is none.
        let device: &str = trimmed.split([' ', '\t']).next().unwrap_or(trimmed);
        if device.starts_with("/dev/") && device.chars().all(is_device_path_character) {
            // `Ok` is the success side of `Result`.
            return Ok(device);
        }
    }
    // `Err` is the failure side, in place of `throw`.
    return Err("df named no device under /dev");
}

/// What:
///     Whether a character may stand in a device path.
/// Why:
///     The path becomes an argument of `diskutil`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isDevicePathCharacter = (character: string) => /^[a-zA-Z0-9/_.-]$/.test(character);
/// ```
fn is_device_path_character(character: char) -> bool {
    return character.is_ascii_alphanumeric() || matches!(character, '/' | '_' | '-' | '.');
}

/// What:
///     The text of the `VolumeUUID` entry in what `diskutil info -plist` prints.
/// Why:
///     The key is the same in every display language.
///     The value must follow it directly:
///     the next text further on belongs to another key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function volumeUuid(output: string): string // throws
/// ```
pub(crate) fn volume_uuid(output: &str) -> Result<&str, &'static str> {
    // `split_once` cuts the text at the first match into the part before and the part after it, or gives `None`.
    // `.ok_or(message)` turns `None` into an error, and `?` returns that error from this function at once.
    let (_, after_key) = output
        .split_once("<key>VolumeUUID</key>")
        .ok_or("diskutil named no VolumeUUID")?;
    let value_onward: &str = after_key
        .trim_start()
        .strip_prefix("<string>")
        .ok_or("diskutil gave a VolumeUUID that is not text")?;
    let (value, _) = value_onward
        .split_once("</string>")
        .ok_or("diskutil stopped inside the VolumeUUID")?;
    return Ok(value);
}

/// What:
///     The drive of a Windows path,
///     such as `C:`.
/// Why:
///     After resolution only a path on a volume of this computer starts with a drive:
///     a mapped network drive resolves to `\\server\share`.
///     A drive is one letter and a colon and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsDrive(path: string): string // throws
/// ```
pub(crate) fn windows_drive(path: &str) -> Result<String, &'static str> {
    let mut characters: std::str::Chars<'_> = path.chars();
    // `Some(x)` is a character and `None` the end of the text, so a short path fails to match.
    if let (Some(letter), Some(':'), Some('\\' | '/')) =
        (characters.next(), characters.next(), characters.next())
        && letter.is_ascii_alphabetic()
    {
        return Ok(format!("{}:", letter.to_ascii_uppercase()));
    }
    return Err("the resolved path has no drive letter, as a path on a network share has none");
}

/// What:
///     A Windows path without the `\\?\` that Rust puts before every path it has resolved:
///     `\\?\C:\repo` becomes `C:\repo`,
///     and `\\?\UNC\server\share` becomes `\\server\share`.
///     `r"..."` is text in which a backslash is an ordinary character,
///     like `String.raw`.
/// Why:
///     With the prefix,
///     no resolved path would start with a drive letter.
///     Node removes it too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's `realpath` already does this.
/// ```
// Only Windows calls it, and every computer tests it.
#[cfg_attr(
    not(windows),
    allow(
        dead_code,
        reason = "only the Windows build resolves paths that carry the prefix"
    )
)]
pub(crate) fn without_verbatim_prefix(path: &str) -> String {
    if let Some(share) = path.strip_prefix(r"\\?\UNC\") {
        return format!(r"\\{share}");
    }
    // `.unwrap_or(path)` keeps the path as it was when it has no prefix.
    return path.strip_prefix(r"\\?\").unwrap_or(path).to_string();
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "reading_command_output_tests.rs"]
mod tests;
