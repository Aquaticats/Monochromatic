//! What:
//!  Build the run image holding only the instrumented binaries,
//!  seed corpus and dictionaries.
//! Why:
//!  Fuzz execution needs no compiler or host mount,
//!  and the run image starts from the same resolved base as the build image.
//!  Captured from `package/git-policy/cli.fuzz/bin/container.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await buildRunImage({ source, context, base });
//! ```

/// Import the resolved base image record.
use crate::fuzz_command_base_image::FuzzBaseImage;
/// Import the campaign's rendered container bounds.
use crate::fuzz_command_bounds::FuzzCommandBounds;
/// Import the run Containerfile text and its base-instruction guard.
use crate::fuzz_command_containerfile::{
    refuse_containerfile,
    run_image_containerfile_text,
};
/// Import the typed refusal.
use crate::fuzz_command_error::FuzzCommandError;
/// Import command execution and capture controls.
use crate::fuzz_command_process::{
    CaptureMode,
    NO_DEADLINE,
    run_command,
};
/// Import the shared runner context.
use crate::fuzz_command_runtime::FuzzCommandRuntime;
/// Import the existing recursive copy helper for the seed and dictionary folders.
use crate::fuzz_options_copy_entry::copy_tree;
/// Import the pair of image names.
use crate::fuzz_options_images::FuzzImages;
/// Import filesystem writing for the run Containerfile.
use std::fs;
/// Import borrowed path type.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Map a copy failure to the plain Node error sentence the TypeScript copy would throw.
/// Why:
///  The runner does not wrap the seed or dictionary copy in a verification error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await cp(join(source, 'seed'), join(context, 'corpus'), { recursive: true });
/// ```
fn copy_failure(error: crate::fuzz_options_copy_entry::CopyProblem) -> FuzzCommandError {
    return FuzzCommandError::Named {
        name: String::from("Error"),
        message: error.message(),
    };
}

/// What:
///  Copy the seed and dictionary folders and build the run image.
/// Why:
///  The run image copies `bin`,
///  `corpus` and `dictionary`,
///  creates every artifact directory and ends offline from the resolved base.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function buildRunImage({ source, context, base }): Promise<void> { ... }
/// ```
pub fn build_run_image(
    runtime: &mut FuzzCommandRuntime<'_>,
    source: &Path,
    context: &Path,
    base: &FuzzBaseImage,
    images: &FuzzImages,
    bounds: &FuzzCommandBounds,
) -> Result<(), FuzzCommandError> {
    copy_tree(
        source.join("seed").as_path(),
        context.join("corpus").as_path(),
        false,
    )
    .map_err(copy_failure)?;
    copy_tree(
        source.join("dictionary").as_path(),
        context.join("dictionary").as_path(),
        false,
    )
    .map_err(copy_failure)?;
    let text: String = run_image_containerfile_text();
    refuse_containerfile("Run.Containerfile", text.as_str())?;
    let containerfile_path: PathBuf = context.join("Run.Containerfile");
    if let Err(error) = fs::write(&containerfile_path, text.as_bytes()) {
        return Err(FuzzCommandError::Named {
            name: String::from("Error"),
            message: error.to_string(),
        });
    }
    let mut arguments: Vec<String> = vec![
        String::from("build"),
        String::from("--network=none"),
        String::from("--http-proxy=false"),
        String::from("--pull=never"),
    ];
    arguments.extend(base.build_arguments.clone());
    arguments.extend(bounds.build_command_limits.clone());
    arguments.extend([
        String::from("--tag"),
        images.run_image.clone(),
        String::from("--file"),
        containerfile_path.to_string_lossy().into_owned(),
        context.to_string_lossy().into_owned(),
    ]);
    let _built = run_command(
        runtime,
        "podman",
        arguments.as_slice(),
        CaptureMode::Forward,
        false,
        NO_DEADLINE,
    )?;
    return Ok(());
}
