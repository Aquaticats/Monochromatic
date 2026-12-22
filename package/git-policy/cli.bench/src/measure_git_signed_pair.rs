//! The signed commit pair alone needs an SSH key.
//! The two repositories share one temporary identity and never read personal signing configuration.

use crate::measure_git_error::MeasureGitError;
use crate::measure_git_git::enable_ssh_signing;
use crate::measure_git_options::ProgramOptions;
use crate::measure_git_service_checks::make_signing_key_with_program;
use crate::measure_git_shape::make_fixture;
use std::path::{Path, PathBuf};

/// The workstation permits disposable signing keys under Cargo's build directory.
/// The guest and portable command may have no Cargo installation.
/// In that case use the disposable directory of this measurement.
fn key_folder(root: &Path) -> Result<tempfile::TempDir, MeasureGitError> {
    let build = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .filter(|path| return path.is_absolute())
        .map(|cargo| return cargo.join("build"));
    let parent = build.as_deref().filter(|folder| return folder.is_dir()).unwrap_or(root);
    let keys = tempfile::Builder::new().prefix("git-benchmark-signing-").tempdir_in(parent)?;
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
