//! What:
//!  The typed gate image values the Git mutation runners name.
//! Why:
//!  The parallel launcher prepends the gate repository and tag as two options,
//!  and the container campaign names the tested and campaign images from the same tag.
//!  The TypeScript module that reads the tag from the environment is outside this group,
//!  so callers hand in these values through one typed record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { launcherImageArguments, nativeTestImageRepository } from './native-gate-image-tag.ts';
//! ```

/// What:
///  The repository and tag of the tested gate image.
/// Why:
///  Both launchers build flags or image references from the same two texts,
///  and keeping the dependency as an input avoids a second environment reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateImage = { readonly repository: string; readonly fromTag: string };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GitMutationGateImage<'text> {
    /// Repository part of every tested image reference.
    pub repository: &'text str,
    /// Gate tag every unit tag is made from.
    pub from_tag: &'text str,
}

/// What:
///  The launcher arguments that name the gate image as the unit tags' source.
/// Why:
///  They go before the caller's own arguments,
///  so a later `--from-tag` still wins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// launcherImageArguments(environment); // ['--image-repository', repository, '--from-tag', tag]
/// ```
impl GitMutationGateImage<'_> {
    /// Build the two leading launcher options.
    pub fn launcher_arguments(&self) -> Vec<String> {
        return vec![
            String::from("--image-repository"),
            String::from(self.repository),
            String::from("--from-tag"),
            String::from(self.from_tag),
        ];
    }

    /// Build the tested image reference `<repository>:<tag>`.
    pub fn test_image_reference(&self) -> String {
        return format!("{}:{}", self.repository, self.from_tag);
    }

    /// Build the campaign image reference used by the container campaign.
    pub fn mutation_image_reference(&self) -> String {
        return format!("localhost/git-policy-native-mutation:{}", self.from_tag);
    }
}
