//! What:
//!  Constants and pure readers of the tool lock check command,
//!  including the first cargo error line and the metadata argument array.
//! Why:
//!  The command asks cargo whether each recorded manifest still resolves from its lockfile,
//!  names its manifest and cargo's own first error line,
//!  and keeps the deployed TypeScript report width and JavaScript string semantics.
//!  Captured from `package/git-policy/cli/bin/native-lock-check.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { firstErrorLine, metadataArguments, recordedManifestDirectories } from './native-lock-check.ts';
//! ```

/// What:
///  `u64` is an unsigned 64-bit count of milliseconds;
///  its siblings `u32` and `i32` are narrower than long gate deadlines.
/// Why:
///  One locked metadata run of this package took 2.4 seconds on 2026-11-10,
///  and ten minutes covers a host under load.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const metadataDeadlineMilliseconds = 600_000;
/// ```
pub const METADATA_DEADLINE_MILLISECONDS: u64 = 600_000;

/// What:
///  `&str` is a borrowed immutable text view;
///  its sibling `String` would allocate a new copy for each comparison.
/// Why:
///  Every cargo run starts the same program name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cargoProgram = 'cargo';
/// ```
pub const CARGO_PROGRAM: &str = "cargo";

/// What:
///  `usize` is an unsigned integer wide enough to index memory on this platform;
///  its siblings `u32` and `u64` would need casts at string operations.
/// Why:
///  A report keeps this many characters of cargo's first error line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const detailCharacters = 110;
/// ```
pub const DETAIL_CHARACTERS: usize = 110;

/// What:
///  `&str` is the prefix that marks cargo's error line;
///  its sibling `char` would compare one character at a time.
/// Why:
///  `firstErrorLine` selects the first trimmed line starting with this text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const errorPrefix = 'error';
/// ```
pub const ERROR_PREFIX: &str = "error";

/// What:
///  `&str` names the option that holds the checkout path;
///  its sibling `String` would allocate a copy.
/// Why:
///  The option parser,
///  refusal list and value reader share one spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkoutOption = '--checkout';
/// ```
pub const CHECKOUT_OPTION: &str = "--checkout";

/// What:
///  `&str` names the flag that asks for an unlocked resolution before the locked check;
///  its sibling `String` would allocate a copy.
/// Why:
///  The option parser and its refusal list share one spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refreshOption = '--refresh';
/// ```
pub const REFRESH_OPTION: &str = "--refresh";

/// What:
///  `&str` is the usage sentence printed by a refusal about an empty manifest list;
///  its sibling `String` would allocate on every print.
/// Why:
///  A caller who reaches the refusal learns the accepted command shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const usage = 'usage: native:lock:check [--checkout <path>] [--refresh] [<directory>...]';
/// ```
pub const USAGE: &str = "usage: native:lock:check [--checkout <path>] [--refresh] [<directory>...]";

/// What:
///  `&str` is the program name clap prints in its usage text;
///  its sibling `String` would allocate a copy.
/// Why:
///  The Rust binary is named `check_tool_locks`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const programName = 'check-tool-locks';
/// ```
pub const COMMAND_NAME: &str = "check-tool-locks";

/// What:
///  `[&str; 7]` is a fixed-size array of borrowed static strings;
///  its siblings `Vec<String>` and `&[&str]` would allocate or hide the fixed length.
/// Why:
///  The recorded manifest directories are a fixed ordered table the gate builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordedManifestDirectories: readonly string[] = [
///   'package/git-policy/cli',
///   'package/git-policy/cli.fuzz',
///   'package/linter/monochromatic-lint',
///   'package/linter/monochromatic-lint.fuzz',
///   'package/forbidden-strings/cli',
///   'package/forbidden-strings/core',
///   'package/jsonc-edit/core-rust',
/// ];
/// ```
pub const RECORDED_MANIFEST_DIRECTORIES: [&str; 7] = [
    "package/git-policy/cli",
    "package/git-policy/cli.fuzz",
    "package/linter/monochromatic-lint",
    "package/linter/monochromatic-lint.fuzz",
    "package/forbidden-strings/cli",
    "package/forbidden-strings/core",
    "package/jsonc-edit/core-rust",
];

/// What:
///  Removes surrounding JavaScript whitespace,
///  including a byte-order mark,
///  from one line.
/// Why:
///  `String.prototype.trim` trims U+FEFF while Rust's `str::trim` does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trimmed(line: string): string { return line.trim(); }
/// ```
fn javascript_trim(text: &str) -> &str {
    return text.trim_matches(|character: char| -> bool {
        return character.is_whitespace() || character == '\u{feff}';
    });
}

/// What:
///  Cuts one text to at most `limit` UTF-16 code units,
///  replacing a split surrogate pair with U+FFFD.
/// Why:
///  JavaScript's `String.prototype.slice` counts UTF-16 code units,
///  and Node writes a lone surrogate as the replacement character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clip(text: string, limit: number): string { return text.slice(0, limit); }
/// ```
fn clip_code_units(
    text: &str,
    limit: usize,
) -> String {
    let mut units: usize = 0;
    let mut clipped: String = String::new();
    for character in text.chars() {
        let width: usize = character.len_utf16();
        if units + width <= limit {
            clipped.push(character);
            units += width;
            continue;
        }
        if units < limit {
            clipped.push('\u{fffd}');
        }
        break;
    }
    return clipped;
}

/// What:
///  The first trimmed line of cargo's standard error that starts with `error`,
///  cut to 110 UTF-16 code units,
///  or empty text when no line starts that way.
/// Why:
///  Cargo prints warnings before its refusal,
///  and a failing lock report names only cargo's own first refusal line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstErrorLine({ stderr }): string {
///   return stderr.split('\n').map((line) => line.trim())
///     .find((line) => line.startsWith('error'))?.slice(0, 110) ?? '';
/// }
/// ```
pub fn first_error_line(stderr: &str) -> String {
    for line in stderr.split('\n') {
        let trimmed: &str = javascript_trim(line);
        if trimmed.starts_with(ERROR_PREFIX) {
            return clip_code_units(trimmed, DETAIL_CHARACTERS);
        }
    }
    return String::new();
}

/// What:
///  The argument array after the program name for one `cargo metadata` run.
/// Why:
///  The locked check asks cargo to answer from the lockfile alone,
///  while a refresh first resolves without `--locked`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function metadataArguments({ locked }): readonly string[] {
///   return ['metadata', ...(locked ? ['--locked'] : []), '--offline', '--format-version', '1'];
/// }
/// ```
pub fn metadata_arguments(locked: bool) -> Vec<String> {
    let mut arguments: Vec<String> = vec![String::from("metadata")];
    if locked {
        arguments.push(String::from("--locked"));
    }
    arguments.push(String::from("--offline"));
    arguments.push(String::from("--format-version"));
    arguments.push(String::from("1"));
    return arguments;
}

/// What:
///  The manifest directories the gate and its sidecars build,
///  in the order the two scratch scripts listed them.
/// Why:
///  When the caller names no positional directory the command checks every one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordedManifestDirectories(): string[] { return [...RECORDED]; }
/// ```
pub fn recorded_manifest_directories() -> Vec<String> {
    return RECORDED_MANIFEST_DIRECTORIES
        .iter()
        .map(|directory| -> String {
            return (*directory).to_string();
        })
        .collect();
}

/// Sidecar tests for the captured pure reader cases.
#[cfg(test)]
#[path = "tool_lock_check_options_tests.rs"]
mod tests;
