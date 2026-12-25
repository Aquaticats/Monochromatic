//! What:
//! Reads the package version from `Project.toml`,
//! `mix.exs`,
//! `meson.build`,
//! `v.mod`,
//! `build.sbt`,
//! `DESCRIPTION` and `build.zig.zon`,
//! each with the pattern Starship 1.28.0's package module uses.
//! Why:
//! These manifests state their version in one line or assignment,
//! and Starship reads each with its own pattern over the whole text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readTheJuliaProjectVersion(folder: string): string | undefined;
//! function readTheMixVersion(folder: string): string | undefined;
//! function readTheMesonBuildVersion(folder: string): string | undefined;
//! function readTheVmodVersion(folder: string): string | undefined;
//! function readTheSbtVersion(folder: string): string | undefined;
//! function readTheRlangVersion(folder: string): string | undefined;
//! function readTheZigVersion(folder: string): string | undefined;
//! ```

/// Import the borrowed path type.
/// What:
/// `Path` is a file path that belongs to someone else.
/// Its sibling `PathBuf` owns its text and can grow.
/// Why:
/// The working folder is lent in to the current-folder file reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the pattern matching library.
/// What:
/// `regex` is the usual pattern library for Rust,
/// kept by the Rust project itself;
/// `Regex` is one compiled pattern.
/// Why:
/// Starship finds each of these versions with one multiline regular expression.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: new RegExp(pattern, 'mu').
/// ```
use regex::Regex;

/// Import the TOML parser.
/// What:
/// `toml` is the Rust ecosystem's TOML library;
/// `Table` is one parsed TOML table whose keys map to `Value`s.
/// Why:
/// `Project.toml` holds its top-level `version` as TOML text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parse } from 'smol-toml';
/// ```
use toml::Table;

/// Import the current-folder file reader.
/// What:
/// `read_a_current_folder_file` reads a named direct file after Starship's folder scan sees it.
/// Why:
/// Starship reads each of these manifests through `read_file_from_pwd`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readACurrentFolderFile } from './reading_a_current_folder_file.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_a_current_folder_file::read_a_current_folder_file;

/// Import the shared version cleaner.
/// What:
/// `clean_a_package_version` removes quotes,
/// trims whitespace and strips a leading `v`.
/// Why:
/// Every matched version passes through Starship's shared package formatter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { starshipPackageVersion } from './cleaning_a_package_version.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::cleaning_a_package_version::starship_package_version;

/// What:
/// Reads the top-level `version` string from `Project.toml`.
/// Why:
/// This getter sits after the Gradle build scripts and before `mix.exs` in Starship's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheJuliaProjectVersion(folder: string): string | undefined
/// ```
pub fn read_the_julia_project_version(working_folder: &Path) -> Option<String> {
    // What:
    // The current-folder read returns `Option<String>`, and `?` ends with `None` when `Project.toml` is absent or unreadable.
    // Why:
    // Starship's `read_file_from_pwd("Project.toml")?` gives no version without the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileContents = readACurrentFolderFile(working_folder, 'Project.toml');
    // if (fileContents === undefined) return undefined;
    // ```
    let file_contents: String =
        read_a_current_folder_file(working_folder, "Project.toml")?;
    // What:
    // `toml::from_str(&file_contents).ok()?` parses the file into a `Table` or returns `None`.
    // Why:
    // A malformed TOML file gives no version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const projectToml = parseOk(fileContents) ?? return undefined;
    // ```
    let project_toml: Table = toml::from_str(&file_contents).ok()?;
    // What:
    // `.get("version")?.as_str()?` takes the top-level version only when it is a string.
    // Why:
    // Starship reads that key directly from the top table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rawVersion = projectToml.version;
    // if (typeof rawVersion !== 'string') return undefined;
    // ```
    let raw_version: &str = project_toml.get("version")?.as_str()?;
    // What:
    // `Some(starship_package_version(raw_version))` returns the cleaned owned version.
    // Why:
    // The caller receives the value Starship's shared formatter prints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return starshipPackageVersion(rawVersion);
    // ```
    return Some(starship_package_version(raw_version));
}

/// What:
/// The pattern that finds `version: "..."` in `mix.exs`,
/// from Starship v1.28.0 `src/modules/package.rs:218`.
/// Why:
/// The named group captures the text between double quotes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MIX_VERSION_PATTERN = /version: "(?<version>[^"]+)"/m;
/// ```
const MIX_VERSION_PATTERN: &str = r#"(?m)version: "(?P<version>[^"]+)""#;

/// What:
/// Reads the version from `mix.exs` in the working folder.
/// Why:
/// Starship reads the Elixir project's version with one pattern over the file text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheMixVersion(folder: string): string | undefined
/// ```
pub fn read_the_mix_version(working_folder: &Path) -> Option<String> {
    // What:
    // The current-folder read returns `Option<String>`, and `?` ends with `None` when the file is absent or unreadable.
    // Why:
    // Starship's `read_file_from_pwd("mix.exs")?` gives no version without the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileContents = readACurrentFolderFile(working_folder, 'mix.exs');
    // if (fileContents === undefined) return undefined;
    // ```
    let file_contents: String = read_a_current_folder_file(working_folder, "mix.exs")?;
    // What:
    // `Regex::new(MIX_VERSION_PATTERN).ok()?` compiles the fixed pattern or returns `None`.
    // Why:
    // A compile failure must not panic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pattern = new RegExp(MIX_VERSION_PATTERN, 'm');
    // ```
    let pattern = Regex::new(MIX_VERSION_PATTERN).ok()?;
    // What:
    // `.captures(&file_contents)?` gives the first match, and the named group is the version.
    // Why:
    // A file without the assignment gives no version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const version = pattern.exec(fileContents)?.groups?.version;
    // if (version === undefined) return undefined;
    // ```
    let captures = pattern.captures(&file_contents)?;
    let version_text: &str = captures.name("version")?.as_str();
    // What:
    // `Some(starship_package_version(version_text))` returns the cleaned owned version.
    // Why:
    // The caller receives the value Starship's shared formatter prints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return starshipPackageVersion(version);
    // ```
    return Some(starship_package_version(version_text));
}

/// What:
/// The pattern that finds a `project(... version: '...')` call in `meson.build`,
/// from Starship v1.28.0 `src/modules/package.rs:267`.
/// Why:
/// The build file's whitespace is removed first,
/// so the pattern matches without whitespace between tokens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MESON_VERSION_PATTERN = /project\([^())]*,version:'(?<version>[^']+)'[^())]*\)/;
/// ```
const MESON_VERSION_PATTERN: &str =
    r"project\([^())]*,version:'(?P<version>[^']+)'[^())]*\)";

/// What:
/// Reads the version from `meson.build` in the working folder.
/// Why:
/// Starship removes every ASCII space from the file before applying its pattern.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheMesonBuildVersion(folder: string): string | undefined
/// ```
pub fn read_the_meson_build_version(working_folder: &Path) -> Option<String> {
    // What:
    // The current-folder read returns `Option<String>`, and `?` ends with `None` when the file is absent or unreadable.
    // Why:
    // Starship's `read_file_from_pwd("meson.build")?` gives no version without the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileContents = readACurrentFolderFile(working_folder, 'meson.build');
    // if (fileContents === undefined) return undefined;
    // ```
    let file_contents: String =
        read_a_current_folder_file(working_folder, "meson.build")?;
    // What:
    // `.split_ascii_whitespace().collect::<String>()` splits the text on ASCII whitespace and joins the pieces,
    // removing every such whitespace character.
    // Why:
    // Starship removes the file's whitespace before matching its pattern.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const squeezed = fileContents.replace(/\s+/g, '');
    // ```
    let squeezed: String = file_contents
        .split_ascii_whitespace()
        .collect::<String>();
    // What:
    // `Regex::new(MESON_VERSION_PATTERN).ok()?` compiles the fixed pattern or returns `None`.
    // Why:
    // A compile failure must not panic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pattern = new RegExp(MESON_VERSION_PATTERN);
    // ```
    let pattern = Regex::new(MESON_VERSION_PATTERN).ok()?;
    // What:
    // `.captures(&squeezed)?` gives the first match, and the named group is the version.
    // Why:
    // A build file without the call gives no version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const version = pattern.exec(squeezed)?.groups?.version;
    // if (version === undefined) return undefined;
    // ```
    let captures = pattern.captures(&squeezed)?;
    let version_text: &str = captures.name("version")?.as_str();
    // What:
    // `Some(starship_package_version(version_text))` returns the cleaned owned version.
    // Why:
    // The caller receives the value Starship's shared formatter prints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return starshipPackageVersion(version);
    // ```
    return Some(starship_package_version(version_text));
}

/// What:
/// The pattern that finds a single-quoted `version: '...'` line in `v.mod`,
/// from Starship v1.28.0 `src/modules/package.rs:278`.
/// Why:
/// The named group captures the text between single quotes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VMOD_VERSION_PATTERN = /^\s*version\s*:\s*'(?<version>[^']+)'/m;
/// ```
const VMOD_VERSION_PATTERN: &str = r"(?m)^\s*version\s*:\s*'(?P<version>[^']+)'";

/// What:
/// Reads the version from `v.mod` in the working folder.
/// Why:
/// Starship reads the V language module's version with one pattern.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheVmodVersion(folder: string): string | undefined
/// ```
pub fn read_the_vmod_version(working_folder: &Path) -> Option<String> {
    // What:
    // The current-folder read returns `Option<String>`, and `?` ends with `None` when the file is absent or unreadable.
    // Why:
    // Starship's `read_file_from_pwd("v.mod")?` gives no version without the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileContents = readACurrentFolderFile(working_folder, 'v.mod');
    // if (fileContents === undefined) return undefined;
    // ```
    let file_contents: String = read_a_current_folder_file(working_folder, "v.mod")?;
    // What:
    // `Regex::new(VMOD_VERSION_PATTERN).ok()?` compiles the fixed pattern or returns `None`.
    // Why:
    // A compile failure must not panic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pattern = new RegExp(VMOD_VERSION_PATTERN, 'm');
    // ```
    let pattern = Regex::new(VMOD_VERSION_PATTERN).ok()?;
    // What:
    // `.captures(&file_contents)?` gives the first match, and the named group is the version.
    // Why:
    // A file without the line gives no version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const version = pattern.exec(fileContents)?.groups?.version;
    // if (version === undefined) return undefined;
    // ```
    let captures = pattern.captures(&file_contents)?;
    let version_text: &str = captures.name("version")?.as_str();
    // What:
    // `Some(starship_package_version(version_text))` returns the cleaned owned version.
    // Why:
    // The caller receives the value Starship's shared formatter prints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return starshipPackageVersion(version);
    // ```
    return Some(starship_package_version(version_text));
}

/// What:
/// The pattern that finds a `version := <digits>` line in `build.sbt`,
/// from Starship v1.28.0 `src/modules/package.rs:293`.
/// Why:
/// The named group captures the dotted digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SBT_VERSION_PATTERN = /^(.*\/)*\s*version\s*:=\s*.(?<version>[\d\.]+)/m;
/// ```
const SBT_VERSION_PATTERN: &str = r"(?m)^(.*/)*\s*version\s*:=\s*.(?P<version>[\d\.]+)";

/// What:
/// Reads the version from `build.sbt` in the working folder.
/// Why:
/// Starship reads the Scala build's version with one pattern.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheSbtVersion(folder: string): string | undefined
/// ```
pub fn read_the_sbt_version(working_folder: &Path) -> Option<String> {
    // What:
    // The current-folder read returns `Option<String>`, and `?` ends with `None` when the file is absent or unreadable.
    // Why:
    // Starship's `read_file_from_pwd("build.sbt")?` gives no version without the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileContents = readACurrentFolderFile(working_folder, 'build.sbt');
    // if (fileContents === undefined) return undefined;
    // ```
    let file_contents: String = read_a_current_folder_file(working_folder, "build.sbt")?;
    // What:
    // `Regex::new(SBT_VERSION_PATTERN).ok()?` compiles the fixed pattern or returns `None`.
    // Why:
    // A compile failure must not panic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pattern = new RegExp(SBT_VERSION_PATTERN, 'm');
    // ```
    let pattern = Regex::new(SBT_VERSION_PATTERN).ok()?;
    // What:
    // `.captures(&file_contents)?` gives the first match, and the named group is the version.
    // Why:
    // A file without the assignment gives no version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const version = pattern.exec(fileContents)?.groups?.version;
    // if (version === undefined) return undefined;
    // ```
    let captures = pattern.captures(&file_contents)?;
    let version_text: &str = captures.name("version")?.as_str();
    // What:
    // `Some(starship_package_version(version_text))` returns the cleaned owned version.
    // Why:
    // The caller receives the value Starship's shared formatter prints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return starshipPackageVersion(version);
    // ```
    return Some(starship_package_version(version_text));
}

/// What:
/// The pattern that finds a `Version:` line in `DESCRIPTION`,
/// from Starship v1.28.0 `src/modules/package.rs:390`.
/// Why:
/// The named group captures everything after the colon on that line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RLANG_VERSION_PATTERN = /^Version:\s*(?<version>.*$)/m;
/// ```
const RLANG_VERSION_PATTERN: &str = r"(?m)^Version:\s*(?P<version>.*$)";

/// What:
/// Reads the version from `DESCRIPTION` in the working folder.
/// Why:
/// Starship reads the R package's version with one pattern.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheRlangVersion(folder: string): string | undefined
/// ```
pub fn read_the_rlang_version(working_folder: &Path) -> Option<String> {
    // What:
    // The current-folder read returns `Option<String>`, and `?` ends with `None` when the file is absent or unreadable.
    // Why:
    // Starship's `read_file_from_pwd("DESCRIPTION")?` gives no version without the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileContents = readACurrentFolderFile(working_folder, 'DESCRIPTION');
    // if (fileContents === undefined) return undefined;
    // ```
    let file_contents: String =
        read_a_current_folder_file(working_folder, "DESCRIPTION")?;
    // What:
    // `Regex::new(RLANG_VERSION_PATTERN).ok()?` compiles the fixed pattern or returns `None`.
    // Why:
    // A compile failure must not panic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pattern = new RegExp(RLANG_VERSION_PATTERN, 'm');
    // ```
    let pattern = Regex::new(RLANG_VERSION_PATTERN).ok()?;
    // What:
    // `.captures(&file_contents)?` gives the first match, and the named group is the version.
    // Why:
    // A file without the line gives no version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const version = pattern.exec(fileContents)?.groups?.version;
    // if (version === undefined) return undefined;
    // ```
    let captures = pattern.captures(&file_contents)?;
    let version_text: &str = captures.name("version")?.as_str();
    // What:
    // `Some(starship_package_version(version_text))` returns the cleaned owned version.
    // Why:
    // The caller receives the value Starship's shared formatter prints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return starshipPackageVersion(version);
    // ```
    return Some(starship_package_version(version_text));
}

/// What:
/// The pattern that finds a double-quoted `.version = "..."` line in `build.zig.zon`,
/// from Starship v1.28.0 `src/modules/package.rs:405`.
/// Why:
/// The named group captures the text between double quotes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ZIG_VERSION_PATTERN = /^\s*\.version\s*=\s*"(?<version>[^"]+)"/m;
/// ```
const ZIG_VERSION_PATTERN: &str = r#"(?m)^\s*\.version\s*=\s*"(?P<version>[^"]+)""#;

/// What:
/// Reads the version from `build.zig.zon` in the working folder.
/// Why:
/// Starship reads the Zig package manifest's version with one pattern.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheZigVersion(folder: string): string | undefined
/// ```
pub fn read_the_zig_version(working_folder: &Path) -> Option<String> {
    // What:
    // The current-folder read returns `Option<String>`, and `?` ends with `None` when the file is absent or unreadable.
    // Why:
    // Starship's `read_file_from_pwd("build.zig.zon")?` gives no version without the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileContents = readACurrentFolderFile(working_folder, 'build.zig.zon');
    // if (fileContents === undefined) return undefined;
    // ```
    let file_contents: String =
        read_a_current_folder_file(working_folder, "build.zig.zon")?;
    // What:
    // `Regex::new(ZIG_VERSION_PATTERN).ok()?` compiles the fixed pattern or returns `None`.
    // Why:
    // A compile failure must not panic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pattern = new RegExp(ZIG_VERSION_PATTERN, 'm');
    // ```
    let pattern = Regex::new(ZIG_VERSION_PATTERN).ok()?;
    // What:
    // `.captures(&file_contents)?` gives the first match, and the named group is the version.
    // Why:
    // A file without the line gives no version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const version = pattern.exec(fileContents)?.groups?.version;
    // if (version === undefined) return undefined;
    // ```
    let captures = pattern.captures(&file_contents)?;
    let version_text: &str = captures.name("version")?.as_str();
    // What:
    // `Some(starship_package_version(version_text))` returns the cleaned owned version.
    // Why:
    // The caller receives the value Starship's shared formatter prints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return starshipPackageVersion(version);
    // ```
    return Some(starship_package_version(version_text));
}
