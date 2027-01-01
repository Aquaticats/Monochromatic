//! What:
//! Reads a package version from `gradle.properties`'s `version = ...` line,
//! or else from `build.gradle` and then `build.gradle.kts`'s version assignment,
//! as Starship 1.28.0's package module does.
//! Why:
//! A Gradle project states its version either in the properties file or in one of the two build scripts,
//! and Starship tries those three files in that order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readTheGradleManifestVersion(folder: string): string | undefined;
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
/// Starship finds each version with one multiline regular expression.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: new RegExp(pattern, 'm').
/// ```
use regex::Regex;

/// Import the current-folder file reader.
/// What:
/// `read_a_current_folder_file` reads a named direct file after Starship's folder scan sees it.
/// Why:
/// Starship reads all three files through `read_file_from_pwd`.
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
/// The matched version passes through Starship's shared package formatter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { starshipPackageVersion } from './cleaning_a_package_version.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::cleaning_a_package_version::starship_package_version;

/// What:
/// The properties file name Starship tries first,
/// from Starship v1.28.0 `src/modules/package.rs:176-183`.
/// Why:
/// Its `version = ...` line is the preferred source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GRADLE_PROPERTIES_FILE_NAME = 'gradle.properties';
/// ```
const GRADLE_PROPERTIES_FILE_NAME: &str = "gradle.properties";

/// What:
/// The Groovy build script name Starship tries second,
/// from Starship v1.28.0 `src/modules/package.rs:184-191`.
/// Why:
/// A version assignment there serves when the properties file has none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_GRADLE_FILE_NAME = 'build.gradle';
/// ```
const BUILD_GRADLE_FILE_NAME: &str = "build.gradle";

/// What:
/// The Kotlin build script name Starship tries third,
/// from Starship v1.28.0 `src/modules/package.rs:184-191`.
/// Why:
/// A version assignment there serves when the properties file and Groovy script have none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_GRADLE_KTS_FILE_NAME = 'build.gradle.kts';
/// ```
const BUILD_GRADLE_KTS_FILE_NAME: &str = "build.gradle.kts";

/// What:
/// The pattern for a `version = ...` line in `gradle.properties`,
/// from Starship v1.28.0 `src/modules/package.rs:178`.
/// Why:
/// The named `version` group captures the text after the equals sign.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GRADLE_PROPERTIES_VERSION_PATTERN = /^\s*version\s*=\s*(?<version>.*)/m;
/// ```
const GRADLE_PROPERTIES_VERSION_PATTERN: &str = r"(?m)^\s*version\s*=\s*(?P<version>.*)";

/// What:
/// The pattern for a version assignment in a Gradle build script,
/// from Starship v1.28.0 `src/modules/package.rs:187`.
/// Why:
/// It accepts `version '...'`,
/// `version = '...'`,
/// and the same with double quotes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GRADLE_BUILD_VERSION_PATTERN = /^version( |\s*=\s*)['"](?<version>[^'"]+)['"]$/m;
/// ```
const GRADLE_BUILD_VERSION_PATTERN: &str = r#"(?m)^version( |\s*=\s*)['"](?P<version>[^'"]+)['"]$"#;

/// What:
/// Reads the version from `gradle.properties` or else the two Gradle build scripts.
/// Why:
/// This getter sits after `composer.json` and before `Project.toml` in Starship's package order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheGradleManifestVersion(folder: string): string | undefined
/// ```
pub fn read_the_gradle_manifest_version(working_folder: &Path) -> Option<String> {
    // What:
    // `read_a_current_folder_file` returns `Option<String>`,
    // and `.and_then(|contents| { ... })` runs the closure only when the file was read;
    // inside the closure `?` returns `None` from the closure.
    // Why:
    // A missing properties file lets the closure give `None` and the `or_else` try the build scripts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fromProperties = readACurrentFolderFile(working_folder, 'gradle.properties')?.(contents => { ... });
    // ```
    let properties_version: Option<String> =
        read_a_current_folder_file(working_folder, GRADLE_PROPERTIES_FILE_NAME).and_then(
            |contents| {
                // What:
                // `Regex::new` compiles the fixed pattern; `.ok()?` gives `None` on failure.
                // Why:
                // A compile failure must not panic.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const pattern = new RegExp(GRADLE_PROPERTIES_VERSION_PATTERN, 'm');
                // ```
                let pattern = Regex::new(GRADLE_PROPERTIES_VERSION_PATTERN).ok()?;
                // What:
                // `.captures(&contents)?` gives the first match or `None`,
                // and `["version"]` indexes its named capture group.
                // Why:
                // The named group holds the version text.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const version = pattern.exec(contents)?.groups?.version;
                // if (version === undefined) return undefined;
                // ```
                let captures = pattern.captures(&contents)?;
                let version_text: &str = captures.name("version")?.as_str();
                // What:
                // `clean_a_package_version` returns the cleaned owned text,
                // and `Some(...)` wraps it as present.
                // Why:
                // The closure answers with the cleaned version.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return starshipPackageVersion(version);
                // ```
                return Some(starship_package_version(version_text));
            },
        );
    // What:
    // `.or_else(|| { ... })` runs the closure only when the properties file gave no version.
    // Why:
    // Starship tries the build scripts second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return fromProperties ?? readBuildScriptVersion(working_folder);
    // ```
    return properties_version.or_else(|| {
        // What:
        // The first readable of `build.gradle` and `build.gradle.kts` supplies the contents;
        // `?` returns `None` from this closure when neither can be read.
        // Why:
        // Starship tries the Groovy script first and the Kotlin script second.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const contents = readACurrentFolderFile(working_folder, 'build.gradle') ?? readACurrentFolderFile(working_folder, 'build.gradle.kts');
        // if (contents === undefined) return undefined;
        // ```
        let build_contents: String =
            read_a_current_folder_file(working_folder, BUILD_GRADLE_FILE_NAME).or_else(|| {
                return read_a_current_folder_file(working_folder, BUILD_GRADLE_KTS_FILE_NAME);
            })?;
        // What:
        // `Regex::new` compiles the fixed build-script pattern; `.ok()?` gives `None` on failure.
        // Why:
        // A compile failure must not panic.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pattern = new RegExp(GRADLE_BUILD_VERSION_PATTERN, 'm');
        // ```
        let pattern = Regex::new(GRADLE_BUILD_VERSION_PATTERN).ok()?;
        // What:
        // `.captures(&build_contents)?` gives the first match, and the named group holds the version.
        // Why:
        // A script without a matching assignment gives no version.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const version = pattern.exec(buildContents)?.groups?.version;
        // if (version === undefined) return undefined;
        // ```
        let captures = pattern.captures(&build_contents)?;
        let version_text: &str = captures.name("version")?.as_str();
        // What:
        // `Some(starship_package_version(version_text))` returns the cleaned owned version.
        // Why:
        // The closure answers with the value Starship's shared formatter prints.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return starshipPackageVersion(version);
        // ```
        return Some(starship_package_version(version_text));
    });
}
