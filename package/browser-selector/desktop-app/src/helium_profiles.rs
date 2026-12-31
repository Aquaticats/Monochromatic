//! Reads the profiles of the browser Helium.

/// Imports the file,
/// path,
/// and native argument types used by Helium's profile store.
use std::{
    ffi::OsString,
    fs,
    path::Path,
};

/// What a profile and a followed folder are,
/// and the test of a directory key.
/// What:
///     `Profile` is one row's name and arguments,
///     `SourceFolder` the role of a folder the list is read from,
///     and `single_component` tells a plain name from a path.
/// Why:
///     The picker and the watching server treat every browser's profiles the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Profile, singleComponent, type SourceFolder } from './profiles.ts';
/// ```
use crate::profiles::{
    Profile,
    SourceFolder,
    single_component,
};

/// What:
/// Reads display names and directory keys from Helium's `Local State` file,
/// telling `follow` of the folder before reading it.
/// Why:
/// Passing a name in place of the directory key can create a new Chromium profile.
pub(crate) fn helium_profiles_following(
    root: &Path,
    follow: &mut dyn FnMut(&Path, SourceFolder),
) -> Vec<Profile> {
    follow(root, SourceFolder::HeliumRoot);
    let Ok(canonical_root) = fs::canonicalize(root) else {
        return Vec::new();
    };
    follow(&canonical_root, SourceFolder::HeliumRoot);
    let Ok(content) = fs::read(canonical_root.join("Local State")) else {
        return Vec::new();
    };
    let Ok(state) = serde_json::from_slice::<serde_json::Value>(&content) else {
        return Vec::new();
    };
    let Some(entries) = state
        .pointer("/profile/info_cache")
        .and_then(serde_json::Value::as_object)
    else {
        return Vec::new();
    };

    let mut profiles = Vec::new();
    // Supply the exact root explicitly so Helium cannot resolve the key under a different root.
    // Its links are kept: what they lead to can move while this list is held in memory.
    let mut data_argument = OsString::from("--user-data-dir=");
    data_argument.push(root);
    for (key, details) in entries {
        if !single_component(key)
            || details["is_omitted"].as_bool() == Some(true)
            || matches!(key.as_str(), "Guest Profile" | "System Profile")
        {
            continue;
        }
        let directory = root.join(key);
        if !directory.is_dir() {
            continue;
        }
        let name = details["name"]
            .as_str()
            .filter(|text| return !text.is_empty())
            .unwrap_or(key);
        let arguments = vec![
            data_argument.clone(),
            format!("--profile-directory={key}").into(),
        ];
        profiles.push(Profile {
            name: name.to_owned(),
            directory,
            arguments,
        });
    }
    return profiles;
}
