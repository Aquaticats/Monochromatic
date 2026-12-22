//! Removal of the gate image one build replaced.
//!
//! What:
//!  Chooses the replaced unnamed image,
//!  asks podman to remove it,
//!  and prints whether the image was removed or kept with the reason.
//! Why:
//!  A gate build leaves one untagged image behind and must not remove an image another tag or container holds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { removeReplacedImage } from './native-gate-replaced-image.ts';
//! ```

/// Import the image retention records and runner.
///
/// What:
///     `ImageName`,
///     `ImageStoreRunner`,
///     `SharedPodmanRunner`,
///     `images_to_remove` and `local_image_names_with` decide and run the removal.
/// Why:
///     this module only adds the printed result of the decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { imagesToRemove, localImageNames } from './native-image-retention.ts';
/// ```
use crate::gate_scope_image_retention::{
    ImageName,
    ImageStoreRunner,
    SharedPodmanRunner,
    images_to_remove,
    local_image_names_with,
};
/// Import the JavaScript whitespace trimmer.
///
/// What:
///     `trim_javascript_whitespace` trims podman's standard error as JavaScript's `trim` does.
/// Why:
///     the kept-image line carries the trimmed standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// removal.stderr.trim()
/// ```
use crate::rented_options_javascript_text::trim_javascript_whitespace;

/// Remove the gate image a build replaced through one injected runner.
///
/// What:
///     reads the after listing through the runner,
///     takes the first removable image,
///     runs `podman image rm <id>`,
///     and prints the removed or kept sentence through `print`.
/// Why:
///     the runner is injectable so tests read the exact calls without touching a real image store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function removeReplacedImage({ before, name }): Promise<void>
/// ```
pub fn remove_replaced_image_with<R: ImageStoreRunner>(
    runner: &mut R,
    before: &[ImageName],
    name: &str,
    print: &mut dyn FnMut(&str),
) {
    let after: Vec<ImageName> = local_image_names_with(runner);
    let replaceable: Vec<String> = images_to_remove(before, after.as_slice(), name);
    let Some(replaced_image) = replaceable.first() else {
        return;
    };
    let arguments: Vec<String> = vec![
        String::from("image"),
        String::from("rm"),
        replaced_image.clone(),
    ];
    let removal = runner.run(arguments.as_slice());
    if removal.status == 0 {
        print(
            format!("Removed the gate image this build replaced: {replaced_image}").as_str(),
        );
    } else {
        let reason: &str = trim_javascript_whitespace(removal.stderr.as_str());
        print(
            format!("Kept the gate image this build replaced: {replaced_image} ({reason})")
                .as_str(),
        );
    }
}

/// Remove the gate image a build replaced through the production podman runner.
///
/// What:
///     calls `remove_replaced_image_with` with the shared production runner.
/// Why:
///     a caller with no injection reads the real local store with the gate's external bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await removeReplacedImage({ before, name });
/// ```
pub fn remove_replaced_image(
    before: &[ImageName],
    name: &str,
    print: &mut dyn FnMut(&str),
) {
    let mut runner: SharedPodmanRunner = SharedPodmanRunner::production();
    remove_replaced_image_with(&mut runner, before, name, print);
}
