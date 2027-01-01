//! What:
//! Reads a Rust version from an installed toolchain's `rustc(1)` manual page,
//! when its `.TH` header carries the full version form.
//! Why:
//! Starship reads the header instead of starting the compiler when it can
//! (Starship 1.28.0 `src/modules/rust.rs:626-666`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function versionFromToolchainDirectory(toolchainDirectory: string): string | undefined;
//! ```

/// Import the bounded file reader.
/// What:
/// `read_small_file` reads a regular file without blocking and within a size bound.
/// Why:
/// Starship reads the manual page through its bounded `read_file`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The helper reads a text file with a size check.
/// ```
use crate::reading_the_tool_versions_of_rust_python_and_java::reading_a_small_file::read_small_file;

/// Import the borrowed path type.
/// What:
/// `Path` is a file path lent to a function;
/// its sibling `PathBuf` owns its text.
/// Why:
/// The reader only joins relative names below the borrowed toolchain folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// The compiler program's name inside a toolchain's `bin` folder.
const RUSTC_PROGRAM_NAME: &str = "rustc";

/// The folder inside a toolchain directory that holds its binaries.
const TOOLCHAIN_BINARY_FOLDER_NAME: &str = "bin";

/// The manual page's path inside an installed toolchain folder.
const RUSTC_MANUAL_PAGE_PATH: &str = "share/man/man1/rustc.1";

/// The header prefix the manual page's version line carries.
const RUSTC_MANUAL_HEADER_PREFIX: &str = ".TH RUSTC";

/// The phrase inside the header that starts the version text.
const RUSTC_MANUAL_VERSION_MARKER: &str = "\"rustc ";

/// What:
/// Reads a version from an installed toolchain's `rustc` manual page.
/// Why:
/// An installed toolchain folder can answer without starting a compiler,
/// provided its `bin/rustc` still exists and its header has the full version form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function getVersionFromToolchainDir(toolchainDir: string): string | undefined {
///   const rustc = join(toolchainDir, 'bin', 'rustc');
///   if (!isFile(rustc)) return undefined;
///   const man = tryReadFile(join(toolchainDir, 'share/man/man1/rustc.1'));
///   if (man === undefined) return undefined;
///   const version = scanManPageRustVersion(man);
///   return version === undefined ? undefined : `rustc ${version}`;
/// }
/// ```
pub(crate) fn get_version_from_toolchain_dir(toolchain_directory: &Path) -> Option<String> {
    // What:
    // `join("bin").join(format!("rustc{EXE_SUFFIX}"))` builds the compiler's path,
    // and `.is_file()` tests that it exists as a regular file.
    // Why:
    // Starship requires the binary before trusting a leftover manual page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const compilerPath = join(toolchainDir, 'bin', 'rustc' + suffix);
    // if (!isFile(compilerPath)) return undefined;
    // ```
    let compiler_path = toolchain_directory
        .join(TOOLCHAIN_BINARY_FOLDER_NAME)
        .join(format!(
            "{RUSTC_PROGRAM_NAME}{}",
            std::env::consts::EXE_SUFFIX
        ));
    if !compiler_path.is_file() {
        return None;
    }
    // What:
    // `read_small_file` reads the manual page without blocking and within its size bound;
    // `?` turns a missing or unreadable page into `None`.
    // Why:
    // Starship's `read_file(&man_path).ok()?` ignores any read failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const man = tryReadFile(join(toolchainDir, 'share/man/man1/rustc.1'));
    // if (man === undefined) return undefined;
    // ```
    let man_page_text: String = read_small_file(&toolchain_directory.join(RUSTC_MANUAL_PAGE_PATH))?;
    // What:
    // `scan_man_page_rust_version` extracts the version from the `.TH` header;
    // `?` ends the search when the page has no usable header.
    // Why:
    // An old page with a placeholder or bare version falls back to the compiler.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const version = scanManPageRustVersion(man);
    // if (version === undefined) return undefined;
    // ```
    let version: &str = scan_man_page_rust_version(&man_page_text)?;
    // What:
    // `format!("rustc {version}")` builds the standard version line and `Some(...)` wraps it.
    // Why:
    // The caller treats this text the same as `rustc --version` output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `rustc ${version}`;
    // ```
    return Some(format!("{RUSTC_PROGRAM_NAME} {version}"));
}

/// What:
/// Extracts the version text from a `rustc(1)` manual page's `.TH RUSTC` header.
/// Why:
/// Starship accepts only a version that starts with a digit,
/// contains ` (`,
/// and ends with `)`,
/// so older placeholders and bare versions are rejected
/// (`src/modules/rust.rs:658-666`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanManPageRustVersion(content: string): string | undefined {
///   const line = content.split('\n').find((l) => l.startsWith('.TH RUSTC'));
///   if (line === undefined) return undefined;
///   const markerIndex = line.indexOf('"rustc ');
///   if (markerIndex < 0) return undefined;
///   const rest = line.slice(markerIndex + '"rustc '.length);
///   const quote = rest.indexOf('"');
///   if (quote < 0) return undefined;
///   const version = rest.slice(0, quote);
///   return /^\d/.test(version) && version.includes(' (') && version.endsWith(')') ? version : undefined;
/// }
/// ```
fn scan_man_page_rust_version(content: &str) -> Option<&str> {
    // What:
    // `.lines()` yields each line; `.find(|line| line.starts_with(".TH RUSTC"))`
    // takes the first line beginning with the header prefix.
    // Why:
    // The manual page's header line carries the version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = content.split('\n').find((l) => l.startsWith('.TH RUSTC'));
    // if (line === undefined) return undefined;
    // ```
    let header_line: &str = content
        .lines()
        .find(|line| return line.starts_with(RUSTC_MANUAL_HEADER_PREFIX))?;
    // What:
    // `.find("\"rustc ")` answers the byte offset of the marker or `None`;
    // `?` ends with no version when the header has no marker.
    // Why:
    // Only the `"rustc <version>"` field holds the version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const markerIndex = line.indexOf('"rustc ');
    // if (markerIndex < 0) return undefined;
    // ```
    let marker_offset: usize = header_line.find(RUSTC_MANUAL_VERSION_MARKER)?;
    // What:
    // `&header_line[marker_offset + RUSTC_MANUAL_VERSION_MARKER.len()..]` borrows
    // the text after the marker.
    // Why:
    // The version starts right after `"rustc `.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rest = line.slice(markerIndex + '"rustc '.length);
    // ```
    let after_marker: &str = &header_line[marker_offset + RUSTC_MANUAL_VERSION_MARKER.len()..];
    // What:
    // `.find('"')` answers the closing quote's offset or `None`;
    // `?` ends with no version when there is no closing quote.
    // Why:
    // The version text ends at that quote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quote = rest.indexOf('"');
    // if (quote < 0) return undefined;
    // ```
    let closing_quote_offset: usize = after_marker.find('"')?;
    // What:
    // `&after_marker[..closing_quote_offset]` borrows the version before the quote.
    // Why:
    // That is the text checked for the full version form.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const version = rest.slice(0, quote);
    // ```
    let version: &str = &after_marker[..closing_quote_offset];
    // What:
    // `.starts_with(|character: char| character.is_ascii_digit())` checks a digit first;
    // `.contains(" (")` requires the hash-and-date opening; `.ends_with(')')` closes it.
    // Why:
    // Only the full `<version> (<hash> <date>)` form is accepted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ok = /^\d/.test(version) && version.includes(' (') && version.endsWith(')');
    // ```
    let is_full_version: bool = version
        .starts_with(|character: char| return character.is_ascii_digit())
        && version.contains(" (")
        && version.ends_with(')');
    // What:
    // `.then_some(version)` returns `Some(version)` when the check is true and `None` otherwise.
    // Why:
    // The caller falls back to a compiler command on `None`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ok ? version : undefined;
    // ```
    return is_full_version.then_some(version);
}
