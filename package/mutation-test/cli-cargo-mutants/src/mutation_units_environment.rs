//! What:
//!  Environment entries and image references for one campaign unit.
//! Why:
//!  A unit starts with a bare environment,
//!  so the launcher forwards its image tag,
//!  extra entries and its own TMPDIR,
//!  PATH and HOME,
//!  and Podman inspection uses the same assignments.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { buildUnitEnvironment } from './unit-environment.ts';
//! // import { inspectionEnvironment, imageReferenceOf } from './unit-images.ts';
//! ```

/// Import the ordered environment map type for inspection results.
use std::collections::BTreeMap;

/// Import the validated launcher options that hold every entry.
use crate::mutation_arguments_launcher_options::LauncherOptions;

/// What:
///  Build the `NAME=value` entries every unit of a launch runs with,
///  in the order they are applied.
///  `String` owns each entry because the plan stores the list after planning returns.
/// Why:
///  The tag comes first,
///  then the person's entries,
///  then TMPDIR,
///  PATH and HOME so the launcher's values win for those names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [
///   `${options.tagEnvironmentVariable}=${tag}`,
///   ...options.extraEnvironment,
///   `TMPDIR=${options.temporaryDirectory}`,
///   ...(options.path === undefined ? [] : [`PATH=${options.path}`]),
///   `HOME=${options.home}`,
/// ]
/// ```
pub fn build_unit_environment(
    options: &LauncherOptions,
    tag: &str,
) -> Vec<String> {
    // What: Start an empty list of ordered environment assignments.
    // Why: systemd-run applies the entries in this order.
    let mut entries: Vec<String> = Vec::<String>::new();
    // What: Put the unit image tag first.
    // Why: A caller's --setenv of the tag variable still wins over this first entry.
    entries.push(format!("{}={tag}", options.tag_environment_variable));
    // What: Append every person-supplied entry in order.
    // Why: These follow the tag and precede the launcher-owned names.
    for entry in &options.extra_environment {
        entries.push(entry.clone());
    }
    // What: Add the launcher's temporary directory assignment.
    // Why: Every unit starts with a bare environment.
    entries.push(format!("TMPDIR={}", options.temporary_directory));
    // What: Add PATH only when the launcher has one.
    // Why: An absent PATH must stay unset rather than become an empty assignment.
    if let Some(path) = options.path.as_ref() {
        entries.push(format!("PATH={path}"));
    }
    // What: Add HOME last.
    // Why: The launcher sets HOME for every unit.
    entries.push(format!("HOME={}", options.home));
    return entries;
}

/// What:
///  Split one validated `NAME=value` entry at its first equals sign.
///  `String` owns both halves because the map stores owned names and values.
/// Why:
///  `inspectionEnvironment` turns the ordered entries into an environment map,
///  and the TypeScript slice behavior is kept for an entry with no equals sign.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const separator = entry.indexOf('=');
/// [entry.slice(0, separator), entry.slice(separator + 1)]
/// ```
fn split_environment_entry(entry: &str) -> (String, String) {
    // What: Find the first equals sign that ends the variable name.
    // Why: Later equals signs belong to the value.
    return match entry.find('=') {
        Some(separator) => {
            let name: &str = &entry[..separator];
            let value: &str = &entry[separator + 1..];
            (String::from(name), String::from(value))
        }
        None => {
            // What: Match JavaScript's negative-index slice behavior for an impossible entry.
            // Why: Validated entries always hold an equals sign,
            //  while a hand-built options record should still not panic.
            let mut name_end: usize = entry.len();
            if let Some(last_character) = entry.chars().next_back() {
                name_end = entry.len() - last_character.len_utf8();
            }
            (String::from(&entry[..name_end]), String::from(entry))
        }
    };
}

/// What:
///  Build the environment Podman inspection calls see for one image tag.
///  `BTreeMap` owns the assignments and replaces a repeated name with its later value,
///  as the TypeScript object did.
/// Why:
///  Inspections must find the same container storage the units use,
///  with the tag,
///  extra entries and launcher values,
///  and only the runtime directory inherited when present.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries([
///   ...(runtimeDirectory === undefined ? [] : [`XDG_RUNTIME_DIR=${runtimeDirectory}`]),
///   ...buildUnitEnvironment({ options, tag }),
/// ].map(pairOf))
/// ```
pub fn inspection_environment(
    options: &LauncherOptions,
    tag: &str,
    runtime_directory: Option<&str>,
) -> BTreeMap<String, String> {
    // What: Start an empty map of variable names to values.
    // Why: The map is the whole environment of each inspection call.
    let mut environment: BTreeMap<String, String> = BTreeMap::<String, String>::new();
    // What: Add the runtime directory first when the launcher has one.
    // Why: Rootless Podman needs the same runtime directory the user manager gives a unit.
    if let Some(directory) = runtime_directory {
        environment.insert(String::from("XDG_RUNTIME_DIR"), String::from(directory));
    }
    // What: Add every unit environment assignment in order.
    // Why: Later entries replace earlier values of the same name.
    for entry in build_unit_environment(options, tag) {
        let (name, value) = split_environment_entry(entry.as_str());
        environment.insert(name, value);
    }
    return environment;
}

/// What:
///  Build the image reference of one tag in a repository.
/// Why:
///  Unit tags and the source tag are both addressed as `<repository>:<tag>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${repository}:${tag}`
/// ```
pub fn image_reference_of(
    repository: &str,
    tag: &str,
) -> String {
    // What: Join the repository and tag with one colon.
    // Why: Podman reads that full reference for inspect and tag calls.
    return format!("{repository}:{tag}");
}
