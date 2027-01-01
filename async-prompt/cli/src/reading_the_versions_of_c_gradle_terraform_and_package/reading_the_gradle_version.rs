//! What:
//! Reads the Gradle wrapper version from `gradle/wrapper/gradle-wrapper.properties` the way Starship 1.28.0's Gradle module does,
//! checking the working folder's `gradle` child folder first and,
//! when `recursive` is true,
//! each ancestor folder's wrapper file in turn.
//! Why:
//! Starship runs no command for Gradle,
//! and the evidence record notes that the wrapper properties line alone gives the version.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readTheGradleVersion(folder: string, recursive: boolean): string | undefined;
//! ```

/// Import the borrowed path type.
/// What:
/// `Path` is a file path that belongs to someone else.
/// Its sibling `PathBuf` owns its text and can grow.
/// Why:
/// The working folder and its ancestors are lent in,
/// and each wrapper path is joined from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the folder scan.
/// What:
/// `read_what_the_working_folder_holds` reads direct entries into the name sets Starship's scan uses.
/// Why:
/// Starship checks for a direct child folder named `gradle` before reading the wrapper file in the working folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readWhatTheWorkingFolderHolds } from './what_the_working_folder_holds.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::what_the_working_folder_holds::read_what_the_working_folder_holds;

/// Import the bounded file reader.
/// What:
/// `read_a_file_with_starships_bounds` reads one file with Starship's open and size precautions.
/// Why:
/// The wrapper properties file is read with the same precautions as every file this piece opens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readAFileWithStarshipsBounds } from './reading_a_file_with_starships_bounds.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_a_file_with_starships_bounds::read_a_file_with_starships_bounds;

/// What:
/// The direct child folder name Starship's Gradle module checks before reading the wrapper file in the working folder,
/// from Starship v1.28.0 `src/modules/gradle.rs:93-97`.
/// Why:
/// A folder without a `gradle` child skips its own wrapper file even if one exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GRADLE_FOLDER_NAME = 'gradle';
/// ```
const GRADLE_FOLDER_NAME: &str = "gradle";

/// What:
/// The wrapper properties path relative to a folder,
/// from Starship v1.28.0 `src/modules/gradle.rs:86-89`.
/// Why:
/// Both the working folder and each ancestor use this one relative path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WRAPPER_PROPERTIES_PATH = 'gradle/wrapper/gradle-wrapper.properties';
/// ```
const GRADLE_WRAPPER_PROPERTIES_PATH: &str = "gradle/wrapper/gradle-wrapper.properties";

/// What:
/// The prefix of the properties line that holds the distribution URL,
/// from Starship v1.28.0 `src/modules/gradle.rs:71-76`.
/// Why:
/// The version is taken from the line starting with this text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DISTRIBUTION_URL_PREFIX = 'distributionUrl=';
/// ```
const DISTRIBUTION_URL_PREFIX: &str = "distributionUrl=";

/// What:
/// The prefix before the version inside the distribution file name,
/// from Starship v1.28.0 `src/modules/gradle.rs:76-77`.
/// Why:
/// A distribution name is `gradle-<version>-bin.zip`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DISTRIBUTION_NAME_PREFIX = 'gradle-';
/// ```
const DISTRIBUTION_NAME_PREFIX: &str = "gradle-";

/// What:
/// Parses one wrapper properties text into its Gradle version.
/// `Option<String>` is either the owned version or nothing;
/// its siblings are `Result<String, Error>` for a failure with a reason,
/// and a plain `String` that cannot say "no distribution URL".
/// Why:
/// The file may lack the distribution line or carry a malformed file name,
/// and Starship then shows the symbol alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseGradleVersionFromProperties(properties: string): string | undefined
/// ```
pub fn parse_gradle_version_from_properties(properties: &str) -> Option<String> {
    // What:
    // `.lines()` borrows each line of the text,
    // and `.find(...)` returns the first line whose closure returns true.
    // Why:
    // Starship looks for the first line starting with `distributionUrl=`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = properties.split('\n').find(line => line.startsWith(DISTRIBUTION_URL_PREFIX));
    // ```
    let distribution_line: &str = properties
        .lines()
        .find(|candidate| return candidate.starts_with(DISTRIBUTION_URL_PREFIX))?;
    // What:
    // `.rsplit_once('/')` splits at the last slash into the part before and the part after as `Option<(&str, &str)>`;
    // the tuple pattern takes the part after,
    // and `?` returns `None` when no slash exists.
    // Why:
    // Starship takes the file name after the last slash of the URL.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [, fileName] = line.split('/').slice(-2);
    // ```
    let (_before_last_slash, file_name) = distribution_line.rsplit_once('/')?;
    // What:
    // `.strip_prefix(DISTRIBUTION_NAME_PREFIX)` returns the rest of the text after `gradle-` as `Option<&str>`,
    // and `?` returns `None` when the prefix is absent.
    // Why:
    // A file name without the prefix gives no version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!fileName.startsWith(DISTRIBUTION_NAME_PREFIX)) return undefined;
    // ```
    let after_prefix: &str = file_name.strip_prefix(DISTRIBUTION_NAME_PREFIX)?;
    // What:
    // `.rsplit_once('-')` splits the rest at its last hyphen;
    // the tuple pattern keeps the version part,
    // and `?` returns `None` when no hyphen exists.
    // Why:
    // Starship takes everything before the last `-`,
    // which removes `-bin.zip` and similar suffixes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [version] = afterPrefix.split('-').reverse();
    // ```
    let (version, _suffix) = after_prefix.rsplit_once('-')?;
    // What:
    // `.to_string()` copies the borrowed version into an owned `String`,
    // and `Some(...)` wraps it as present.
    // Why:
    // The caller keeps the version after the properties text is dropped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return version;
    // ```
    return Some(version.to_string());
}

/// What:
/// Reads the Gradle wrapper version from the working folder or its ancestors.
/// Why:
/// Starship's module runs no command and reads only the wrapper properties file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheGradleVersion(folder: string, recursive: boolean): string | undefined
/// ```
pub fn read_the_gradle_version(
    working_folder: &Path,
    recursive: bool,
) -> Option<String> {
    // What:
    // `read_what_the_working_folder_holds(working_folder)` reads the working folder's direct entries,
    // and `?` returns `None` when the folder cannot be listed.
    // Why:
    // Starship's `try_begin_scan()?` fails the whole lookup when the working folder is unreadable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const contents = readWhatTheWorkingFolderHolds(working_folder);
    // if (contents === undefined) return undefined;
    // ```
    let contents = read_what_the_working_folder_holds(working_folder)?;
    if contents.has_folder_named(GRADLE_FOLDER_NAME) {
        // What:
        // `.join(...)` builds the wrapper properties path,
        // and `read_a_file_with_starships_bounds` returns `Result`;
        // `if let Ok(properties)` runs only when the file was read.
        // Why:
        // Starship tries the working folder's wrapper file only when a `gradle` folder exists there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (contents.hasFolderNamed('gradle')) {
        //   const properties = tryRead(join(working_folder, WRAPPER_PROPERTIES_PATH));
        //   if (properties !== undefined) return parseGradleVersionFromProperties(properties);
        // }
        // ```
        let properties_path = working_folder.join(GRADLE_WRAPPER_PROPERTIES_PATH);
        if let Ok(properties) = read_a_file_with_starships_bounds(&properties_path) {
            let raw_version = parse_gradle_version_from_properties(&properties)?;
            return Some(format!("v{raw_version}"));
        }
    }
    if recursive {
        // What:
        // `.ancestors().skip(1)` walks the folders above the working folder,
        // skipping the working folder itself that was just tried.
        // Why:
        // With `recursive = true`,
        // Starship checks each ancestor's same relative wrapper path in turn.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const directory of ancestorsOf(working_folder).slice(1)) {
        // ```
        for directory in working_folder.ancestors().skip(1) {
            let properties_path = directory.join(GRADLE_WRAPPER_PROPERTIES_PATH);
            if let Ok(properties) = read_a_file_with_starships_bounds(&properties_path) {
                let raw_version = parse_gradle_version_from_properties(&properties)?;
                return Some(format!("v{raw_version}"));
            }
        }
    }
    return None;
}
