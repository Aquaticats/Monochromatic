//! What:
//!  Finds the shared `pacman` mirror-retry wrapper writer of `package/test-harness/core-matrix`,
//!  and turns its answer into the `--volume` argument one derived base build mounts it with.
//! Why:
//!  The wrapper belongs to `package/test-harness/core-matrix`,
//!  so this crate asks that package's program to write the file into a build context
//!  and never copies the wrapper script text into Rust.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node package/test-harness/core-matrix/src/bin/pacman-mirror-retry-wrapper.ts --directory <context>
//! ```

/// Import borrow and ownership for the repository root and the derived paths.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` owns one;
///     their sibling `String` would lose path joining.
/// Why:
///     the writer's path is derived from the repository root and lent to command arguments.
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
///  `WRAPPER_PROGRAM_NAME` is the program word that runs the TypeScript wrapper writer.
/// Why:
///  the shared owner's bin is a Node program,
///  as the CachyOS resolver bin already is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wrapperProgramName = 'node';
/// ```
pub const WRAPPER_PROGRAM_NAME: &str = "node";

/// What:
///  `WRAPPER_PROGRAM_RELATIVE_PATH` is the writer program's path below the repository root.
/// Why:
///  one constant keeps every base image build naming the owner's same bin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wrapperProgramRelativePath = 'package/test-harness/core-matrix/src/bin/pacman-mirror-retry-wrapper.ts';
/// ```
pub const WRAPPER_PROGRAM_RELATIVE_PATH: &str =
    "package/test-harness/core-matrix/src/bin/pacman-mirror-retry-wrapper.ts";

/// What:
///  `MOUNT_VOLUME_FLAG` is the Podman build option word that takes the wrapper mount.
/// Why:
///  every mounting build spells the flag once from this constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mountVolumeFlag = '--volume';
/// ```
pub const MOUNT_VOLUME_FLAG: &str = "--volume";

/// What:
///  `TAG_OPTION` is the Podman build option word a mounting build places the mount before.
/// Why:
///  every derived build carries its `--tag` pair,
///  and its recorded arguments keep the mount just before that pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tagOption = '--tag';
/// ```
pub const TAG_OPTION: &str = "--tag";

/// What:
///  `wrapper_program_path` answers the shared wrapper writer bin below one repository root.
/// Why:
///  production reads the real checkout while fixture mirrors read their copied repository root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wrapperProgramPath(repositoryRoot: string): string {
///   return join(repositoryRoot, wrapperProgramRelativePath);
/// }
/// ```
pub fn wrapper_program_path(repository_root: &Path) -> PathBuf {
    // What: returns `repositoryRoot/package/test-harness/core-matrix/src/bin/pacman-mirror-retry-wrapper.ts`.
    // Why:  the command runner takes an owned program path argument.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(repositoryRoot, wrapperProgramRelativePath);
    // ```
    return repository_root.join(WRAPPER_PROGRAM_RELATIVE_PATH);
}

/// What:
///  `wrapper_program_arguments` builds the complete argument array of one wrapper writer run.
/// Why:
///  the owner's bin parses `--directory <dir>` and writes its wrapper file there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wrapperProgramArguments(wrapperProgram: string, directory: string): string[] {
///   return [wrapperProgram, '--directory', directory];
/// }
/// ```
pub fn wrapper_program_arguments(
    wrapper_program: &Path,
    directory: &Path,
) -> Vec<String> {
    // What: `vec![...]` owns the program path text, the option and the directory text for the runner.
    // Why:  the command request borrows one slice for the whole writer run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [wrapperProgram, '--directory', directory];
    // ```
    return vec![
        wrapper_program.to_string_lossy().into_owned(),
        String::from("--directory"),
        directory.to_string_lossy().into_owned(),
    ];
}

/// What:
///  `mount_argument_from_answer` reads the two lines the writer prints
///  and answers the `--volume` value that mounts that file read-only over `/usr/local/bin/pacman`.
/// Why:
///  the writer owns the wrapper's file name and mount destination,
///  so Rust only joins the context directory with the names the owner printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountArgumentFromAnswer(answer: string, directory: string): string {
///   const [fileName, destination] = answer.trimEnd().split('\n');
///   if (!fileName || !destination) throw new Error('...');
///   return `${join(directory, fileName)}:${destination}:ro`;
/// }
/// ```
pub fn mount_argument_from_answer(
    answer: &str,
    directory: &Path,
) -> Result<String, String> {
    // What: `lines` is the iterator over the writer's non-empty output lines.
    // Why:  the writer prints the file name on its first line and the mount destination on its second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = answer.split('\n');
    // ```
    let mut lines = answer.lines();
    // What: `file_name` borrows the first line, or an error sentence says none was printed.
    // Why:  a malformed answer cannot form a mount path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileName = lines.next();
    // if (!fileName) throw new Error(`the pacman mirror retry wrapper program printed no file name: ${JSON.stringify(answer)}`);
    // ```
    let file_name: &str = match lines.next() {
        Some(line) if !line.is_empty() => line,
        _ => {
            return Err(format!(
                "the pacman mirror retry wrapper program printed no first line naming its wrapper file: {answer:?}; expected the owner's wrapper file name and mount destination on two lines."
            ));
        }
    };
    // What: `destination` borrows the second line, or an error sentence says no mount path arrived.
    // Why:  a mount without its destination would put the wrapper where pacman never looks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const destination = lines.next();
    // if (!destination) throw new Error(`... mount destination ...`);
    // ```
    let destination: &str = match lines.next() {
        Some(line) if !line.is_empty() => line,
        _ => {
            return Err(format!(
                "the pacman mirror retry wrapper program printed no second line naming its mount destination: {answer:?}; expected the owner's wrapper file name and mount destination on two lines."
            ));
        }
    };
    // What: `extra` is any non-empty line past the two names.
    // Why:  an answer from another program must not silently mount a wrong path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (lines.some((line) => line !== '')) throw new Error('...');
    // ```
    if lines.any(|line| return !line.is_empty()) {
        return Err(format!(
            "the pacman mirror retry wrapper program printed more than the two lines naming its wrapper file and mount destination: {answer:?}."
        ));
    }
    // What: `script_path` joins the build context folder with the file name the writer printed.
    // Why:  the bin wrote the wrapper file beside the Containerfile's empty context.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scriptPath = join(directory, fileName);
    // ```
    let script_path: PathBuf = directory.join(file_name);
    // What: returns the read-only Podman volume word for that file and destination.
    // Why:  the build container keeps its own `/usr/local/bin/pacman` untouched and runs the wrapper first on PATH.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${scriptPath}:${destination}:ro`;
    // ```
    return Ok(format!(
        "{}:{}:ro",
        script_path.to_string_lossy(),
        destination
    ));
}

/// What:
///  `add_shared_wrapper_mount` turns the writer's answer into the mount pair and inserts it before `--tag`.
/// Why:
///  one function keeps every derived base build's mount word and placement the same as the shared builder's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addSharedWrapperMount(argumentWords: string[], answer: string, directory: string): void {
///   const volume = mountArgumentFromAnswer(answer, directory);
///   const tagIndex = argumentWords.indexOf('--tag');
///   if (tagIndex < 0) throw new Error('...');
///   argumentWords.splice(tagIndex, 0, '--volume', volume);
/// }
/// ```
pub fn add_shared_wrapper_mount(
    argument_words: &mut Vec<String>,
    answer: &str,
    directory: &Path,
) -> Result<(), String> {
    // What: `volume_argument` owns the volume word the writer's answer yields.
    // Why:  the same word goes straight into the build argument array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const volumeArgument = mountArgumentFromAnswer(answer, directory);
    // ```
    let volume_argument: String = mount_argument_from_answer(answer, directory)?;
    // What: `tag_index` is the position of the `--tag` option in the build arguments.
    // Why:  the mount pair stands before the tag pair as the shared builder's does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tagIndex = argumentWords.indexOf('--tag');
    // if (tagIndex < 0) throw new Error('...');
    // ```
    let tag_index: usize = match argument_words
        .iter()
        .position(|word| return word == TAG_OPTION)
    {
        Some(index) => index,
        None => {
            return Err(String::from(
                "the podman build arguments carry no --tag option to place the pacman mirror retry wrapper mount before.",
            ));
        }
    };
    // What: inserts the flag and its value at the tag position, moving the tag and what follows right.
    // Why:  Podman reads the option and its value as two adjacent words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // argumentWords.splice(tagIndex, 0, '--volume', volumeArgument);
    // ```
    argument_words.insert(tag_index, String::from(MOUNT_VOLUME_FLAG));
    argument_words.insert(tag_index + 1, volume_argument);
    // What: returns success after the mount pair is inserted.
    // Why:  callers then start the build request with the complete array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// Sidecar controls for the wrapper writer path,
/// answer reading and mount insertion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // wrapper mount helper cases
/// ```
#[cfg(test)]
#[path = "pacman_mirror_retry_wrapper_mount_tests.rs"]
mod tests;
