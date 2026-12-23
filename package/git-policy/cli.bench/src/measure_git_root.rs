//! What:
//!  The scratch root of one latency run:
//!  the copied wrapper that runs,
//!  the empty home directory and the tools its repository hooks need.
//! Why:
//!  every fixture lives outside the repository in one private tree,
//!  and samples run the copied release rather than a binary a rebuild can replace.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { makeRoot } from './native-perf-root.ts';
//! ```

/// What:
///  `MeasureGitError` is the shared failure returned by root creation.
/// Why:
///  copy,
///  link and directory failures propagate through one typed error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw error;
/// ```
use crate::measure_git_error::MeasureGitError;
/// What:
///  `resolve_path` resolves each tool path the way the reference `resolve` does.
/// Why:
///  a tool link targets the absolute tool path regardless of the current directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use crate::measure_git_paths::resolve_path;
/// What:
///  `Path` and `PathBuf` name the scratch parent,
///  the new root and its files.
/// Why:
///  the root is returned as an owned path for later fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  `PermissionsExt` sets the copied wrapper's executable mode explicitly.
/// Why:
///  the copied wrapper must be executable regardless of the process's file mask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await chmod(wrapperBinary, 0o755);
/// ```
use std::os::unix::fs::PermissionsExt;

/// What:
///  `EXECUTABLE_MODE` is the permission mode of the copied wrapper binary.
/// Why:
///  everyone may execute the copy while its owner may write it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXECUTABLE_MODE = 0o755;
/// ```
const EXECUTABLE_MODE: u32 = 0o755;

/// What:
///  Make the scratch root with `bin`,
///  `home` and `tools` and the wrapper copy and links.
/// Why:
///  the measurement never races a rebuild of the original binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function makeRoot({ scratchParent, binary, tools }): Promise<string>
/// ```
pub fn make_root(
    scratch_parent: &Path,
    binary: &Path,
    tools: &[PathBuf],
) -> Result<PathBuf, MeasureGitError> {
    // What: `temporary` creates one new unique `native-perf-` directory under the private parent.
    // Why:  each run gets its own scratch root without colliding with another run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = await mkdtemp(join(scratchParent, 'native-perf-'));
    // ```
    let temporary = tempfile::Builder::new()
        .prefix("native-perf-")
        .rand_bytes(6)
        .tempdir_in(scratch_parent)?;
    // What: Keep the new directory path for the whole run.
    // Why:  the program removes it explicitly after the services stop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = ...;
    // ```
    // Leave cleanup to the directory guard until every link and copy has succeeded.
    let root = temporary.path();
    // What: Create the three root directories.
    // Why:  bin holds the wrapper copy, home isolates samples and tools holds hook executables.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of ['bin', 'home', 'tools']) await mkdir(join(root, name));
    // ```
    std::fs::create_dir(root.join("bin"))?;
    std::fs::create_dir(root.join("home"))?;
    std::fs::create_dir(root.join("tools"))?;
    for tool in tools {
        // What: Resolve this tool path and read the link name from its last segment.
        // Why:  the scratch `tools` directory exposes tools by their basename.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const target = resolve(tool); const name = basename(tool);
        // ```
        let target: PathBuf = resolve_path(tool.as_path())?;
        let Some(name) = target.file_name() else {
            // What: Refuse a tool path without a final name.
            // Why:  a symlink in `tools` needs one file name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`tool path has no name: ${tool}`);
            // ```
            let message: String = format!("the tool path {} has no file name", tool.to_string_lossy());
            return Err(MeasureGitError::message(message));
        };
        // What: Link the tool into `root/tools` under its own name.
        // Why:  sample PATH entries then find the tool beside the standard directories.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await symlink(target, join(root, 'tools', name));
        // ```
        std::os::unix::fs::symlink(target.as_path(), root.join("tools").join(name))?;
    }
    // What: Copy the measured wrapper binary into the root's `bin` directory.
    // Why:  every sample runs a stable copy that a rebuild cannot replace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrapperBinary = join(root, 'bin', 'monochromatic-git-policy-cli');
    // await copyFile(binary, wrapperBinary);
    // ```
    let wrapper_binary: PathBuf = root.join("bin").join("monochromatic-git-policy-cli");
    let _copied: u64 = std::fs::copy(binary, wrapper_binary.as_path())?;
    // What: Set the wrapper copy to the recorded executable mode.
    // Why:  the copied file must be executable by the sample processes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await chmod(wrapperBinary, EXECUTABLE_MODE);
    // ```
    std::fs::set_permissions(
        wrapper_binary.as_path(),
        std::fs::Permissions::from_mode(EXECUTABLE_MODE),
    )?;
    // What: Add the `git` link to the wrapper copy in the same directory.
    // Why:  a wrapped sample's PATH resolves `git` to that copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await symlink(wrapperBinary, join(root, 'bin', 'git'));
    // ```
    std::os::unix::fs::symlink(
        wrapper_binary.as_path(),
        root.join("bin").join("git"),
    )?;
    return Ok(temporary.keep());
}
