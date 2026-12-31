//! What:
//!  The gate image repository,
//!  the environment variable naming its tag and the launcher arguments that select it.
//! Why:
//!  The gate builds `localhost/git-policy-native-test:<tag>`,
//!  and every reader of the last gate image takes the tag from one function so concurrent worktrees name one image.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-gate-image-tag.ts
//! ```

/// What:
///  `std::collections::BTreeMap` is the standard ordered string map;
///  its sibling `HashMap` has no stable iteration order.
/// Why:
///  The tag reader looks up one named environment variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateEnvironment = { readonly GIT_POLICY_NATIVE_IMAGE_TAG?: string };
/// ```
use std::collections::BTreeMap;

/// What:
///  Repository of the tested gate images.
/// Why:
///  The gate builds them and the campaign units run them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nativeTestImageRepository = 'localhost/git-policy-native-test';
/// ```
pub const NATIVE_TEST_IMAGE_REPOSITORY: &str = "localhost/git-policy-native-test";
/// What:
///  Environment variable naming the tag of the tested image.
/// Why:
///  Concurrent worktrees set it so one snapshot never runs another's image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gateImageTagVariable = 'GIT_POLICY_NATIVE_IMAGE_TAG';
/// ```
pub const GATE_IMAGE_TAG_VARIABLE: &str = "GIT_POLICY_NATIVE_IMAGE_TAG";
/// What:
///  Tag of the tested image when the variable is not set.
/// Why:
///  An unset variable names the development image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const defaultGateImageTag = 'development';
/// ```
pub const DEFAULT_GATE_IMAGE_TAG: &str = "development";

/// What:
///  `gate_image_tag_of(environment)` returns the tag the last gate built,
///  borrowed from the environment map or the default tag constant.
///  `environment` borrows the ordered map (sibling `HashMap` has no stable order),
///  and `&str` borrows the answer (sibling `String` would copy it on every call).
/// Why:
///  The gate,
///  the campaign task and the launcher all name the same image tag,
///  and the campaign's image record borrows it from the environment it was given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateImageTagOf(environment): string {
///   return environment[gateImageTagVariable] ?? defaultGateImageTag;
/// }
/// ```
pub fn gate_image_tag_of(environment: &BTreeMap<String, String>) -> &str {
    // What: `environment.get(GATE_IMAGE_TAG_VARIABLE)` reads the optional tag text and `.map(String::as_str)` borrows it.
    // Why:
    //  `??` treats only an absent value as absent,
    //  so an explicitly empty value stays empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return gateImageTagOfValue(environment[gateImageTagVariable]);
    // ```
    return gate_image_tag_of_value(environment.get(GATE_IMAGE_TAG_VARIABLE).map(String::as_str));
}

/// What:
///  `gate_image_tag_of_value(environment_value)` returns an optional tag value or the default tag.
///  `environment_value` borrows the optional tag text (sibling `String` would own a copy),
///  and `&str` borrows the answer (sibling `String` would copy it on every call).
/// Why:
///  The rented gate program receives its tag as an optional environment value rather than a map,
///  and still names the same tag as the launcher and the campaign.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateImageTagOfValue(environmentValue: string | undefined): string {
///   return environmentValue ?? defaultGateImageTag;
/// }
/// ```
pub fn gate_image_tag_of_value(environment_value: Option<&str>) -> &str {
    // What: `environment_value.unwrap_or(DEFAULT_GATE_IMAGE_TAG)` borrows the tag text when present and the default otherwise.
    // Why:
    //  `??` treats only an absent value as absent,
    //  so an explicitly empty value stays empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return environmentValue ?? defaultGateImageTag;
    // ```
    return environment_value.unwrap_or(DEFAULT_GATE_IMAGE_TAG);
}

/// What:
///  `launcher_image_arguments(environment)` names the gate image repository and tag for the parallel launcher.
/// Why:
///  The arguments go before a person's own arguments,
///  so a later `--from-tag` can name another gate image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function launcherImageArguments(environment): readonly string[] {
///   return [
///     '--image-repository',
///     nativeTestImageRepository,
///     '--from-tag',
///     gateImageTagOf(environment),
///   ];
/// }
/// ```
pub fn launcher_image_arguments(environment: &BTreeMap<String, String>) -> Vec<String> {
    // What: `tag` is the selected gate image tag, copied out because the returned list owns its words.
    // Why:
    //  The `--from-tag` option carries this value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tag = gateImageTagOf(environment);
    // ```
    let tag: String = gate_image_tag_of(environment).to_owned();
    // What: `vec![...]` builds the ordered launcher option list.
    // Why:
    //  The launcher reads the repository option before the tag option.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ['--image-repository', nativeTestImageRepository, '--from-tag', tag];
    // ```
    return vec![
        "--image-repository".to_string(),
        NATIVE_TEST_IMAGE_REPOSITORY.to_string(),
        "--from-tag".to_string(),
        tag,
    ];
}
