//! A Pants project's `BUILD` files get no Bazel or Buck server.
//!
//! Helix reads every file named `BUILD` as Starlark and configures `starpls` (Bazel) and `buck2` for it.
//!  Neither knows the targets of Pants:
//!  `starpls` answered `package/ide/app/BUILD` with 95 errors of the form `"adhoc_tool" is not defined`
//!  (measured on 2027-01-02),
//!  and Pants has no language server.
//!  Asking the reader to install one of them would be wrong advice,
//!  so these files have no server configured,
//!  and a file without a configured server shows no notice.

/// Helix's typed configuration.
use helix_core::syntax::config::Configuration;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// The file that makes a folder the root of a Pants project.
const PROJECT_FILE: &str = "pants.toml";

/// Helix's name of the language of `BUILD` files.
const LANGUAGE: &str = "starlark";

/// What:
///  Take the servers away from Starlark files when `root` lies in a Pants project.
///  The project file may lie in a folder above,
///  because a folder inside the repository can be opened as the project.
/// Why:
///  The configured servers are for Bazel and Buck.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leaveBuildFilesWithoutServers(configuration: Configuration, root: string): void
/// ```
pub(super) fn leave_build_files_without_servers(
    configuration: &mut Configuration,
    root: &Path,
) {
    let mut inside = false;
    for folder in root.ancestors() {
        if folder.join(PROJECT_FILE).is_file() {
            inside = true;
            break;
        }
    }
    if !inside {
        return;
    }
    for language in configuration.language.iter_mut() {
        if language.language_id == LANGUAGE {
            language.language_servers.clear();
        }
    }
    tracing::debug!(root = %root.display(), "a Pants project: BUILD files have no language server");
}
