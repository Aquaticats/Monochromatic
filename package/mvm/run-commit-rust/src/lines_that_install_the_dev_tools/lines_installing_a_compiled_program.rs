//! What:
//!     The POSIX shell lines that install Git or OpenSSH from a finished
//!     archive a local bake carries,
//!     verifying its recorded sha256 before extracting it.
//! Why:
//!     A bake that built the program already hands back its archive,
//!     and the recipe installs that archive with these lines instead of
//!     building the source again.
//!     This file only builds text;
//!     no file is read and no program is started.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // dev-tools-recipe-compiled-lines.ts
//! ```

/// Import the pins shape of the folder's earlier release file,
/// because both line builders read the release words from one pins record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DevToolsRecipePins } from './dev-tools-recipe-pins.ts';
/// ```
use super::dev_tools_release_pins::DevToolsRecipePins;

/// Import the paths the folder's paths file owns,
/// because the download and OpenSSH prefix appear in the generated lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEV_TOOLS_DOWNLOAD_PATH, DEV_TOOLS_OPENSSH_PREFIX } from './dev-tools-recipe-paths.ts';
/// ```
use super::paths_inside_a_dev_tools_image::{
    DEV_TOOLS_DOWNLOAD_PATH,
    DEV_TOOLS_OPENSSH_PREFIX,
};

/// What:
///     The folder inside a baked image where the recipe reads the finished
///     archives.
/// Why:
///     Both compiled line builders name this delivery folder,
///     and the image baker copies the archives there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMPILED_PROGRAM_GUEST_DIR = '/root/mvm-dev-tools-compiled';
/// ```
const COMPILED_PROGRAM_GUEST_DIR: &str = "/root/mvm-dev-tools-compiled";

/// What:
///     `git_compiled_lines_of` returns the lines that verify and extract the
///     finished Git archive and its manual pages.
/// Why:
///     A bake that built Git hands back this archive,
///     and the recipe installs it with the recorded digest check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gitCompiledLinesOf({ pins, sha256 }): readonly string[]
/// ```
pub fn git_compiled_lines_of(
    pins: &DevToolsRecipePins,
    sha256: &str,
) -> Vec<String> {
    // What:     `let delivery = COMPILED_PROGRAM_GUEST_DIR;` borrows the
    //           static folder path for the lines below.
    // Why:      Every git archive line names the same delivery folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const delivery = COMPILED_PROGRAM_GUEST_DIR;
    // ```
    let delivery = COMPILED_PROGRAM_GUEST_DIR;
    // What:     `vec![ ... ]` builds the owned list of lines; `format!`
    //           fills the release word, digest, folder and addresses in.
    // Why:      The recipe joins these lines into the shell script in this
    //           order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [ `echo ...`, `printf ...`, /* ... */ ];
    // ```
    return vec![
        // The line naming the release that is installed.
        format!(
            "echo 'mvm dev tools: installing git {} from its finished archive'",
            pins.git.release
        ),
        // The line checking the archive's digest.
        format!("printf '%s  %s\\n' {sha256} {delivery}/git.tar.gz | sha256sum --check --strict -"),
        // The line extracting the archive over the tool root.
        format!("tar --extract --gzip --file {delivery}/git.tar.gz --directory /opt/mvm-dev-tools"),
        // The line removing the archive and its checksum file.
        format!("rm --force {delivery}/git.tar.gz {delivery}/git.tar.gz.sha256"),
        // The line creating the manual pages folder.
        String::from("mkdir --parents /usr/local/share/man"),
        // The line downloading the manual pages tarball.
        format!(
            "curl --fail --location --retry 2 --max-time 600 --output {DEV_TOOLS_DOWNLOAD_PATH} {}",
            pins.git_manpages.url
        ),
        // The line checking the manual pages digest.
        format!(
            "printf '%s  %s\\n' {} {DEV_TOOLS_DOWNLOAD_PATH} | sha256sum --check --strict -",
            pins.git_manpages.sha256
        ),
        // The line extracting the manual pages.
        format!(
            "tar --extract --xz --file {DEV_TOOLS_DOWNLOAD_PATH} --directory /usr/local/share/man"
        ),
        // The line removing the downloaded manual pages tarball.
        format!("rm --force {DEV_TOOLS_DOWNLOAD_PATH}"),
    ];
}

/// What:
///     `openssh_compiled_lines_of` returns the lines that verify and extract
///     the finished OpenSSH archive.
/// Why:
///     A bake that built OpenSSH hands back this archive,
///     and the recipe installs it with the recorded digest check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// opensshCompiledLinesOf({ pins, sha256 }): readonly string[]
/// ```
pub fn openssh_compiled_lines_of(
    pins: &DevToolsRecipePins,
    sha256: &str,
) -> Vec<String> {
    // The delivery folder reused from the git builder.
    let delivery = COMPILED_PROGRAM_GUEST_DIR;
    // What:     `vec![ ... ]` builds the owned OpenSSH lines in the order the
    //           recipe joins them; `format!` fills the release, digest and
    //           folders.
    // Why:      The recipe installs the finished OpenSSH archive from here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [ `echo ...`, `printf ...`, /* ... */ ];
    // ```
    return vec![
        // The line naming the OpenSSH release installed.
        format!(
            "echo 'mvm dev tools: installing OpenSSH {} from its finished archive'",
            pins.openssh.release
        ),
        // The line checking the OpenSSH archive digest.
        format!(
            "printf '%s  %s\\n' {sha256} {delivery}/openssh.tar.gz | sha256sum --check --strict -"
        ),
        // The line extracting the OpenSSH archive over the tool root.
        format!(
            "tar --extract --gzip --file {delivery}/openssh.tar.gz --directory /opt/mvm-dev-tools"
        ),
        // The line removing the archive and its checksum file.
        format!("rm --force {delivery}/openssh.tar.gz {delivery}/openssh.tar.gz.sha256"),
        // The line creating the privilege separation folder.
        format!("install --directory --mode=0755 {DEV_TOOLS_OPENSSH_PREFIX}/var/empty"),
    ];
}
