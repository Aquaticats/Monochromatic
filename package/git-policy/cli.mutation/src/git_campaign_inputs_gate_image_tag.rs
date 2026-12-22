//! What:
//!  The gate image repository and tag the native wrapper reads from its environment.
//! Why:
//!  The gate builds `localhost/git-policy-native-test:<tag>`,
//!  and the campaign and parallel launcher take the same tag from one reader.
//!  Captured from `package/git-policy/cli/bin/native-gate-image-tag.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { gateImageTagOf, launcherImageArguments, nativeTestImageRepository } from './native-gate-image-tag.ts';
//! ```

/// Import the existing gate image record this module reuses for typed callers.
use crate::git_mutation_gate_image_arguments::GitMutationGateImage;
/// Import the sorted environment map the wrapper reads variables from.
/// Its sibling `HashMap` has no stable order,
/// while callers here read only named variables and tests inject exact maps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateEnvironment = { readonly GIT_POLICY_NATIVE_IMAGE_TAG?: string };
/// ```
use std::collections::BTreeMap;

/// What:
///  `NATIVE_TEST_IMAGE_REPOSITORY` is the repository part of every tested image reference.
/// Why:
///  The gate builds those images and the campaign units run them from this one name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const nativeTestImageRepository = 'localhost/git-policy-native-test';
/// ```
pub const NATIVE_TEST_IMAGE_REPOSITORY: &str = "localhost/git-policy-native-test";

/// What:
///  `GATE_IMAGE_TAG_VARIABLE` names the environment variable carrying the tested image tag.
/// Why:
///  Concurrent worktrees set it so one snapshot never runs another's image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const gateImageTagVariable = 'GIT_POLICY_NATIVE_IMAGE_TAG';
/// ```
pub const GATE_IMAGE_TAG_VARIABLE: &str = "GIT_POLICY_NATIVE_IMAGE_TAG";

/// What:
///  `DEFAULT_GATE_IMAGE_TAG` is the tag used when the gate tag variable is absent.
/// Why:
///  The gate and the controls-only task agree on the development image when nothing overrides it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const defaultGateImageTag = 'development';
/// ```
pub const DEFAULT_GATE_IMAGE_TAG: &str = "development";

/// What:
///  `gate_image_tag_of(environment)` returns the tag named by the gate image variable,
///  or `DEFAULT_GATE_IMAGE_TAG` when the variable is absent.
/// Why:
///  An empty variable value stays the empty string as TypeScript's `??` does,
///  and tests hand in the environment instead of reading process state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gateImageTagOf(environment);
/// ```
pub fn gate_image_tag_of(environment: &BTreeMap<String, String>) -> &str {
    // What: Read the tag variable from the injected environment map.
    // Why:  Absence selects the default, while a present value including an empty one is returned.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return environment[gateImageTagVariable] ?? defaultGateImageTag;
    // ```
    return match environment.get(GATE_IMAGE_TAG_VARIABLE) {
        Some(value) => value.as_str(),
        None => DEFAULT_GATE_IMAGE_TAG,
    };
}

/// What:
///  `gate_image_of(environment)` builds the existing gate image record from the environment.
/// Why:
///  Existing typed callers take `GitMutationGateImage`,
///  so the new environment reader hands them one borrowed record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ repository: nativeTestImageRepository, fromTag: gateImageTagOf(environment) });
/// ```
pub fn gate_image_of(environment: &BTreeMap<String, String>) -> GitMutationGateImage<'_> {
    // What: Build the gate image record with the shared repository and the environment tag.
    // Why:  The record's methods build both image references and the launcher flags.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { repository: nativeTestImageRepository, fromTag: gateImageTagOf(environment) };
    // ```
    return GitMutationGateImage {
        repository: NATIVE_TEST_IMAGE_REPOSITORY,
        from_tag: gate_image_tag_of(environment),
    };
}

/// What:
///  `launcher_image_arguments(environment)` returns the two leading launcher options for the gate image.
/// Why:
///  They go before the person's own arguments,
///  so a later `--from-tag` still overrides the tag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// launcherImageArguments(environment);
/// ```
pub fn launcher_image_arguments(environment: &BTreeMap<String, String>) -> Vec<String> {
    // What: Build the shared gate image record and ask it for its launcher flags.
    // Why:  The record already owns the flag names and argument order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ['--image-repository', nativeTestImageRepository, '--from-tag', gateImageTagOf(environment)];
    // ```
    return gate_image_of(environment).launcher_arguments();
}
