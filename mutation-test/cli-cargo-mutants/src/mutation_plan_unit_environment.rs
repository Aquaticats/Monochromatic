//! What:
//!  Builds the `NAME=value` environment entries every unit of one launch runs with.
//! Why:
//!  The image tag comes first,
//!  the person's entries follow,
//!  and the launcher's own TMPDIR,
//!  PATH and HOME win at the end.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { buildUnitEnvironment } from './unit-environment.ts';
//! ```

/// What:
///  `LauncherOptions` is the validated options record with every default and fallback applied.
///       It owns its `String` fields (sibling borrowed `&str` would tie the result to the parser's storage),
///  and this module borrows it read-only.
/// Why:
///  The environment builder reads the tag variable,
///  extra entries,
///  temporary directory,
///  optional PATH and home from one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { LauncherOptions } from './options.ts';
/// ```
use crate::mutation_arguments_launcher_options::LauncherOptions;

/// What:
///  `UnitEnvironmentInput` holds the launcher options and this unit's image tag.
///       `&LauncherOptions` borrows options (sibling owned value would move them),
///  and `&str` borrows the tag text.
/// Why:
///  One typed request keeps the tag beside the options it fills from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnitEnvironmentInput = { readonly options: LauncherOptions; readonly tag: string };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct UnitEnvironmentInput<'options> {
    /// Validated options of the launch.
    pub options: &'options LauncherOptions,
    /// Image tag of this unit.
    pub tag: &'options str,
}

/// What:
///  `build_unit_environment(input: &UnitEnvironmentInput<'_>) -> Vec<String>` builds the setenv entries in order.
///       `Vec<String>` owns the entries because the systemd argument builder processes them after this call returns.
/// Why:
///  A caller's setenv of the tag variable still wins because the tag entry comes first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// buildUnitEnvironment({ options, tag });
/// ```
pub fn build_unit_environment(input: &UnitEnvironmentInput<'_>) -> Vec<String> {
    let options: &LauncherOptions = input.options;
    // What: Create the output list with the tag entry first.
    // Why:  The tag variable comes before every person-supplied entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = [`${options.tagEnvironmentVariable}=${tag}`];
    // ```
    let mut entries: Vec<String> = vec![format!(
        "{}={}",
        options.tag_environment_variable, input.tag
    )];
    for entry in &options.extra_environment {
        // What: Push one person-supplied entry unchanged.
        // Why:  Its order after the tag and before the launcher values is captured behavior.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // entries.push(entry);
        // ```
        entries.push(entry.clone());
    }
    // What: Append the launcher's TMPDIR entry.
    // Why:  Units start with a bare environment and need scratch under the launcher's chosen path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // entries.push(`TMPDIR=${options.temporaryDirectory}`);
    // ```
    entries.push(format!("TMPDIR={}", options.temporary_directory));
    // What: Check whether the launcher inherited a PATH value.
    // Why:  An absent PATH stays absent while an empty PATH is forwarded as an empty value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (options.path !== undefined) entries.push(`PATH=${options.path}`);
    // ```
    if let Some(path) = &options.path {
        // What: Append the launcher's PATH entry.
        // Why:  The tools the campaign needs come from the launcher's search path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // entries.push(`PATH=${path}`);
        // ```
        entries.push(format!("PATH={path}"));
    }
    // What: Append the launcher's HOME entry last.
    // Why:  HOME wins over every earlier entry and is the final captured element.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // entries.push(`HOME=${options.home}`);
    // ```
    entries.push(format!("HOME={}", options.home));
    // What: Return the owned list of environment entries.
    // Why:  The systemd argument builder turns each entry into one setenv option.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return entries;
    // ```
    return entries;
}
