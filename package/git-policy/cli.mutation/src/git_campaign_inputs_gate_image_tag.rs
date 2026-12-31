//! What:
//!  The gate image record the mutation campaign reads from the shared gate image constants and tag reader.
//! Why:
//!  The gate builds `localhost/git-policy-native-test:<tag>`,
//!  and the campaign and parallel launcher take the same tag from the shared constants and reader.
//!  Captured from `package/git-policy/cli/bin/native-gate-image-tag.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { gateImageTagOf, launcherImageArguments, nativeTestImageRepository } from './native-gate-image-tag.ts';
//! ```

/// Import the existing gate image record this module reuses for typed callers.
use crate::git_mutation_gate_image_arguments::GitMutationGateImage;
/// Import the shared constants and tag reader of the gate image.
use git_policy_cli_container_tests::gate_manifest_image_tag::{
    GATE_IMAGE_TAG_VARIABLE,
    NATIVE_TEST_IMAGE_REPOSITORY,
    gate_image_tag_of,
};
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
        from_tag: gate_image_tag_of(environment.get(GATE_IMAGE_TAG_VARIABLE).map(String::as_str)),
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
