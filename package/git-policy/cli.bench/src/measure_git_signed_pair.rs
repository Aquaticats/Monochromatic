//! The signed commit pair alone needs an SSH key.
//! The two repositories share one temporary identity and never read personal signing configuration.

/// What:
///  `MeasureGitError` is the benchmark's one failure type:
///  a built message,
///  a command failure,
///  an operating-system error,
///  a sample-set refusal or a JSON error.
/// Why:
///  both functions here return `Result<_, MeasureGitError>`,
///  so a failed key or repository setup reaches the caller in the shared shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MeasureGitError } from './native-perf-error.ts';
/// ```
use crate::measure_git_error::MeasureGitError;
/// What:
///  `enable_ssh_signing` writes into one repository the Git configuration that signs commits with a given key and allowed-signers file.
/// Why:
///  each of the two fixture repositories must sign with the disposable key and read no personal signing configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { enableSshSigning } from './native-perf-git.ts';
/// ```
use crate::measure_git_git::enable_ssh_signing;
/// What:
///  `ProgramOptions` is the parsed command line of one measurement run,
///  holding the wanted scenarios,
///  the fixture shape and the hook folders.
/// Why:
///  the fixtures here are built with the same shape and hooks the rest of the run asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramOptions } from './native-perf-options.ts';
/// ```
use crate::measure_git_options::ProgramOptions;
/// What:
///  `make_signing_key_with_program` asks the measured program to make a disposable SSH key and its allowed-signers file.
/// Why:
///  the signed pair must use keys the program itself produces,
///  so no key pair from a person or a system store is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { makeSigningKeyWithProgram } from './native-perf-service-checks.ts';
/// ```
use crate::measure_git_service_checks::make_signing_key_with_program;
/// What:
///  `make_fixture` creates one fixture repository under a root folder with the asked shape and hooks.
/// Why:
///  the direct and the wrapped signed scenarios each need their own repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { makeFixture } from './native-perf-shape.ts';
/// ```
use crate::measure_git_shape::make_fixture;
/// What:
///  `Path` is a borrowed filesystem path view and `PathBuf` is an owned,
///  growable path.
///  Their sibling `&str` is a text slice and cannot be handled component by component.
/// Why:
///  the root and the key folder are borrowed while the Cargo build folder is assembled as an owned path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, isAbsolute } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The workstation permits disposable signing keys under Cargo's build directory.
/// The guest and portable command may have no Cargo installation.
/// In that case use the disposable directory of this measurement.
fn key_folder(root: &Path) -> Result<tempfile::TempDir, MeasureGitError> {
    let build = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .filter(|path| return path.is_absolute())
        .map(|cargo| return cargo.join("build"));
    let parent = build
        .as_deref()
        .filter(|folder| return folder.is_dir())
        .unwrap_or(root);
    let keys = tempfile::Builder::new()
        .prefix("git-benchmark-signing-")
        .tempdir_in(parent)?;
    return Ok(keys);
}

/// Keep the private directory alive until both sides have finished signing.
/// Any failure during preparation releases the identity immediately.
pub(crate) async fn prepare_signed_pair(
    options: &ProgramOptions,
    root: &Path,
    program: &str,
) -> Result<tempfile::TempDir, MeasureGitError> {
    let keys = key_folder(root)?;
    let signing = make_signing_key_with_program(keys.path(), program).await?;
    for name in ["direct-signed-repo", "wrapped-signed-repo"] {
        let repository = make_fixture(
            root,
            name,
            options.shape.as_deref(),
            options.hooks_from.as_deref(),
        )
        .await?;
        enable_ssh_signing(
            root,
            repository.as_path(),
            signing.key.as_path(),
            signing.allowed_signers.as_path(),
        )
        .await?;
    }
    return Ok(keys);
}
