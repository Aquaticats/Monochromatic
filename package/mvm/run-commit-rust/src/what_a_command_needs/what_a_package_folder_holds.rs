//! What:
//!     What one named package folder holds:
//!     a Rust crate,
//!     a JavaScript manifest or a task of the workspace,
//!     and the files that make it need the Android SDK and Java.
//! Why:
//!     Today's program checks these manifests and marker files to decide each need.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // run-commit-package-needs.ts and run-commit-need-reasons.ts: packageKindOf and packageNeedsAndroidSdk
//! ```

/// What:
///     Bring in the handed-in disk answers and the shared path joiner.
///     Its siblings would be direct file calls,
///     which this folder must not make;
///     the answers hold what the caller read.
/// Why:
///     Every check here is a lookup in the answers by path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { access, readFile } from 'node:fs/promises';
/// import { join } from 'node:path';
/// ```
use super::what_the_disk_answered::{
    WhatTheDiskAnswered,
    joined_path,
};

/// What:
///     Package-root files whose text tells that a package runs Gradle or Android work.
///     The sibling would be one file name,
///     which would miss a Gradle project written in Kotlin or a `BUILD` root;
///     all five names are checked.
/// Why:
///     Any of them naming an Android marker makes the package need the SDK and Java.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANDROID_PACKAGE_FILE_NAMES = ['build.gradle', 'build.gradle.kts', 'BUILD', 'settings.gradle', 'settings.gradle.kts'];
/// ```
pub(crate) const ANDROID_PACKAGE_FILE_NAMES: [&str; 5] = [
    "build.gradle",
    "build.gradle.kts",
    "BUILD",
    "settings.gradle",
    "settings.gradle.kts",
];

/// What:
///     Text that tells a command or package root needs the Android SDK or a JDK.
///     The sibling would be a regular expression,
///     which would need escaping of the dots;
///     seven exact texts are looked for as they stand.
/// Why:
///     A command line and a package file both name one of these when they use Android tools.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANDROID_MARKERS = ['ANDROID_HOME', 'ANDROID_NDK_HOME', 'ANDROID_SDK_ROOT', 'android-sdk', 'com.android.application', 'com.android.library', 'gradlew'];
/// ```
pub(crate) const ANDROID_MARKERS: [&str; 7] = [
    "ANDROID_HOME",
    "ANDROID_NDK_HOME",
    "ANDROID_SDK_ROOT",
    "android-sdk",
    "com.android.application",
    "com.android.library",
    "gradlew",
];

/// What:
///     Text that tells a package root builds native code with the Android NDK.
///     The sibling would be the Android marker list,
///     which also names tools that need only the SDK or JDK;
///     these three texts name the NDK itself.
/// Why:
///     A package whose root files mention one of them needs the NDK group as well as the SDK.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANDROID_NDK_MARKERS = ['ANDROID_NDK_HOME', 'cargo-ndk', 'ndk-build'];
/// ```
pub(crate) const ANDROID_NDK_MARKERS: [&str; 3] = [
    "ANDROID_NDK_HOME",
    "cargo-ndk",
    "ndk-build",
];

/// What:
///     How a package's `BUILD` file names a program that comes from the workspace's JavaScript dependencies.
///     Its sibling would be the bare program name,
///     which a task's description could mention too;
///     each target is quoted as the `BUILD` attribute writes it.
/// Why:
///     A Rust package that checks its TypeScript with `tsrs` has no `package.json`,
///     and its task still needs the workspace dependencies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORKSPACE_PROGRAM_TARGETS = ['"//:oxlint"', '"//:playwright"', '"//:rolldown"', '"//:tsrs"'];
/// ```
const WORKSPACE_PROGRAM_TARGETS: [&str; 4] = [
    "\"//:oxlint\"",
    "\"//:playwright\"",
    "\"//:rolldown\"",
    "\"//:tsrs\"",
];

/// What:
///     Whether one named package holds a Rust crate or a JavaScript manifest.
///     Its siblings would be one enum of three kinds or two booleans;
///     both booleans can be true at once,
///     so two booleans say it best.
/// Why:
///     A package holding both manifests asks the machine for both Rust and npm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PackageKind = { readonly javascript: boolean; readonly rust: boolean };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct PackageKind {
    /// Whether the folder holds a `package.json` or a task of the workspace.
    pub(crate) javascript: bool,
    /// Whether the folder holds a `Cargo.toml`.
    pub(crate) rust: bool,
}

/// What:
///     Whether one named package folder runs Gradle or Android work.
/// Why:
///     Such a package needs the Android SDK and Java prepared on the machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await packageNeedsAndroidSdk({ packagePath: 'package/linter/kotlin', root: '/work' });
/// ```
pub(crate) fn package_needs_android_sdk(
    package_path: &str,
    lock_root: &str,
    answers: &WhatTheDiskAnswered,
) -> bool {
    // What: the package path lowercased and cut into its folder segments.
    // Why: a folder named `android` or `android-app` anywhere in the path says the package is Android work.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const segments = packagePath.toLowerCase().split('/');
    // ```
    let lowercase = package_path.to_lowercase();
    for segment in lowercase.split('/') {
        if segment.contains("android") {
            return true;
        }
    }
    let gradlew = joined_path(&[lock_root, package_path, "gradlew"]);
    if answers.exists(gradlew.as_str()) {
        return true;
    }
    for file_name in ANDROID_PACKAGE_FILE_NAMES {
        if file_mentions_android(lock_root, package_path, file_name, answers) {
            return true;
        }
    }
    return false;
}

/// What:
///     Whether one package-root file mentions an Android marker in the text the caller read.
/// Why:
///     Any one of these files naming a marker makes the package need the SDK and Java.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await fileMentionsAndroid(join(root, packagePath, fileName));
/// ```
fn file_mentions_android(
    lock_root: &str,
    package_path: &str,
    file_name: &str,
    answers: &WhatTheDiskAnswered,
) -> bool {
    let path = joined_path(&[lock_root, package_path, file_name]);
    let Some(text) = answers.file_text(path.as_str()) else {
        return false;
    };
    for marker in ANDROID_MARKERS {
        if text.contains(marker) {
            return true;
        }
    }
    return false;
}

/// What:
///     Whether one package folder builds native code with the Android NDK.
///     The sibling is `package_needs_android_sdk`,
///     which also asks for the SDK and JDK;
///     this checks only the NDK markers so a Gradle-only package stays without the NDK.
/// Why:
///     A named package with native Android code gets the NDK group installed on its machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await packageNeedsAndroidNdk({ packagePath: 'package/music-player/android-app', root: '/work' });
/// ```
pub(crate) fn package_needs_android_ndk(
    package_path: &str,
    lock_root: &str,
    answers: &WhatTheDiskAnswered,
) -> bool {
    for file_name in ANDROID_PACKAGE_FILE_NAMES {
        if file_mentions_ndk_marker(lock_root, package_path, file_name, answers) {
            return true;
        }
    }
    return false;
}

/// What:
///     Whether one package-root file mentions an Android NDK marker in the text the caller read.
///     Its sibling is `file_mentions_android`,
///     which looks for the wider Android marker list.
/// Why:
///     Any one of these files naming an NDK marker makes the package need the NDK.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await fileMentionsNdkMarker(join(root, packagePath, fileName));
/// ```
fn file_mentions_ndk_marker(
    lock_root: &str,
    package_path: &str,
    file_name: &str,
    answers: &WhatTheDiskAnswered,
) -> bool {
    let path = joined_path(&[lock_root, package_path, file_name]);
    let Some(text) = answers.file_text(path.as_str()) else {
        return false;
    };
    for marker in ANDROID_NDK_MARKERS {
        if text.contains(marker) {
            return true;
        }
    }
    return false;
}

/// What:
///     Whether one package's `BUILD` file names a task of the workspace.
/// Why:
///     A task of the workspace needs the workspace's JavaScript dependencies even without a `package.json`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await hasTasksOfTheWorkspace('/work/package/zfs/request-to-openzfs-kernel-device');
/// ```
fn has_tasks_of_the_workspace(
    package_folder: &str,
    answers: &WhatTheDiskAnswered,
) -> bool {
    let build_file = joined_path(&[package_folder, "BUILD"]);
    if !answers.exists(build_file.as_str()) {
        return false;
    }
    // What: the `BUILD` file's text, when the caller read it.
    // Why: a file that exists as a file was read; an absent text answers no task of the workspace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = await readFile(buildFile, 'utf8');
    // ```
    let Some(text) = answers.file_text(build_file.as_str()) else {
        return false;
    };
    for target in WORKSPACE_PROGRAM_TARGETS {
        if text.contains(target) {
            return true;
        }
    }
    return false;
}

/// What:
///     Whether one package folder holds a Rust crate or a JavaScript manifest.
/// Why:
///     The need calculation adds the folder as a Rust reason,
///     an npm reason or both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await packageKindOf({ lockRoot: '/work', path: 'package/logger/core' });
/// ```
pub(crate) fn package_kind_of(
    lock_root: &str,
    path: &str,
    answers: &WhatTheDiskAnswered,
) -> PackageKind {
    let package_folder = joined_path(&[lock_root, path]);
    let package_json = joined_path(&[package_folder.as_str(), "package.json"]);
    let cargo_toml = joined_path(&[package_folder.as_str(), "Cargo.toml"]);
    return PackageKind {
        javascript: answers.exists(package_json.as_str())
            || has_tasks_of_the_workspace(package_folder.as_str(), answers),
        rust: answers.exists(cargo_toml.as_str()),
    };
}
