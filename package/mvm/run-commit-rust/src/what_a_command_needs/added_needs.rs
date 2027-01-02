//! What:
//!     What `--needs` adds to what the words of a `run-commit` command asked for:
//!     simple names directly and a package folder through what that folder holds.
//! Why:
//!     A command that hides its programs needs a way to name what the machine must carry.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // run-commit-added-needs.ts
//! ```

/// What:
///     Bring in the handed-in disk answers and the shared path joiner.
///     Its siblings would be direct filesystem calls,
///     which this folder must not make.
/// Why:
///     Whether a named package folder exists and what it holds come from the answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { access } from 'node:fs/promises';
/// import { join } from 'node:path';
/// ```
use super::what_the_disk_answered::{
    WhatTheDiskAnswered,
    joined_path,
};

/// What:
///     Bring in the package folder readers.
///     Its sibling would be reading the folder's files here,
///     which would duplicate the marker lists.
/// Why:
///     A package folder named by `--needs` adds the same reasons a package named by the words adds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { packageKindOf } from './run-commit-need-reasons.ts';
/// import { packageNeedsAndroidSdk } from './run-commit-package-needs.ts';
/// ```
use super::what_a_package_folder_holds::{
    PackageKind,
    package_kind_of,
    package_needs_android_ndk,
    package_needs_android_sdk,
};

/// What:
///     Bring in the reason lists,
///     the known name test and the refusal.
///     Its sibling would be adding reasons by string key,
///     which would lose the compiler's check of the field.
/// Why:
///     `--needs` names become reasons and an unknown value is refused with the same sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isKnownNeedName, unknownNeedError, type MutableNeedReasons } from './run-commit-need-reasons.ts';
/// ```
use super::need_reasons::{
    NeedReasons,
    UnknownNeed,
    is_known_need_name,
    unknown_need_error,
};

/// What:
///     What one package folder named by `--needs` adds:
///     whether it needs the Android SDK and Java and which manifests it holds.
///     Its siblings would be one tuple of three fields or the kind and a separate boolean;
///     one record keeps the folder's value beside what it holds.
/// Why:
///     The folder's value is added as the reason to each list the folder asks for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AddedPackage = { readonly android: boolean; readonly kind: PackageKind; readonly value: string };
/// ```
struct AddedPackage {
    /// Whether the folder needs the Android SDK and Java.
    android: bool,
    /// Whether the folder builds native code with the Android NDK.
    android_ndk: bool,
    /// Which manifests the folder holds.
    kind: PackageKind,
    /// The folder value as `--needs` spelled it.
    value: String,
}

/// What:
///     Read what one package folder named by `--needs` adds.
/// Why:
///     A named folder that does not exist is not one of this repository's package folders,
///     so it is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await addedPackageOf({ lockRoot: '/work', value: 'package/music-player/android-app' });
/// ```
fn added_package_of(
    lock_root: &str,
    value: &str,
    answers: &WhatTheDiskAnswered,
) -> Result<AddedPackage, UnknownNeed> {
    let package_folder = joined_path(&[lock_root, value]);
    if !answers.exists(package_folder.as_str()) {
        return Err(unknown_need_error(value));
    }
    return Ok(AddedPackage {
        android: package_needs_android_sdk(value, lock_root, answers),
        android_ndk: package_needs_android_ndk(value, lock_root, answers),
        kind: package_kind_of(lock_root, value, answers),
        value: String::from(value),
    });
}

/// What:
///     Add the reasons `--needs` names to the reasons the command's words gave.
/// Why:
///     A named need asks for the same preparation as a need the command's words ask for,
///     and an unknown value is refused before any folder is added.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await applyAddedNeeds({ addedNeeds: ['android'], lockRoot: '/work', reasons });
/// ```
pub(crate) fn apply_added_needs(
    added_needs: &[String],
    lock_root: &str,
    reasons: &mut NeedReasons,
    answers: &WhatTheDiskAnswered,
) -> Result<(), UnknownNeed> {
    for value in added_needs {
        // What: match the four names `--needs` knows and add their reason to the list they name.
        // Why: each known name adds the same reason text the words would name for that preparation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (value === 'rust') reasons.rust.add(`--needs ${value}`); ...
        // ```
        match value.as_str() {
            "rust" => reasons.add_rust(format!("--needs {value}")),
            "npm" => reasons.add_npm(format!("--needs {value}")),
            "android" => reasons.add_android(format!("--needs {value}")),
            "android-ndk" => {
                reasons.add_android(format!("--needs {value}"));
                reasons.add_android_ndk(format!("--needs {value}"));
            }
            "pinned-tools" => reasons.add_pinned_tool(format!("--needs {value}")),
            "java" => reasons.add_java(format!("--needs {value}")),
            "windows-target" => reasons.add_windows_target(format!("--needs {value}")),
            "qml" => reasons.add_qml(format!("--needs {value}")),
            "desktop" => reasons.add_desktop(format!("--needs {value}")),
            _ => {
                // What: refuse any other value that is not a `package/` folder path.
                // Why: the four known names were taken above, so only a package folder is left to accept.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // else if ((!value.startsWith('package/')) && (!isKnownNeedName(value))) throw unknownNeedError(value);
                // ```
                if !value.starts_with("package/") && !is_known_need_name(value.as_str()) {
                    return Err(unknown_need_error(value));
                }
            }
        }
    }
    // What: the `--needs` values that name a package folder, in the order given.
    // Why: only these need a folder read after the simple names were added.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packageValues = addedNeeds.filter((value) => value.startsWith('package/'));
    // ```
    let mut package_values: Vec<&str> = Vec::new();
    for value in added_needs {
        if value.starts_with("package/") {
            package_values.push(value.as_str());
        }
    }
    let mut packages: Vec<AddedPackage> = Vec::new();
    for value in package_values {
        packages.push(added_package_of(lock_root, value, answers)?);
    }
    for added in packages {
        if added.kind.rust {
            reasons.add_rust(added.value.clone());
        }
        if added.kind.javascript {
            reasons.add_npm(added.value.clone());
        }
        if added.android {
            reasons.add_android(added.value.clone());
        }
        if added.android_ndk {
            reasons.add_android(added.value.clone());
            reasons.add_android_ndk(added.value.clone());
        }
        if !added.kind.rust && !added.kind.javascript && !added.android && !added.android_ndk {
            reasons.add_pinned_tool(added.value.clone());
        }
    }
    return Ok(());
}
