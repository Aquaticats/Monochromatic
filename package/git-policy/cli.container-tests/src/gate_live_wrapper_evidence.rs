//! What:
//!  The evidence directory,
//!  container bounds and line printing shared by the assembled gate entry point.
//! Why:
//!  The TypeScript creates `target/verification/native-<random>` under its working
//!  directory and mounts the seccomp profile from there;
//!  these helpers keep those paths and arguments in one place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const evidenceRoot = resolve('target/verification');
//! const evidence = await mkdtemp(join(evidenceRoot, 'native-'));
//! ```

/// Import both path types:
/// `Path` lends a path for reading,
/// while `PathBuf` owns the new evidence directory handed back to the caller.
use std::path::{
    Path,
    PathBuf,
};

/// Import the parsed syscall profile record whose prebuilt `arguments` the shared limits append to every podman command.
use crate::gate_profile_records::GateSyscallProfile;
/// Import the gate run's configuration record that names the working directory the evidence directory is created under.
use crate::gate_live_wrapper_configuration::LiveWrapperConfiguration;
/// Import the gate's refusal type,
/// answered when the evidence directories cannot be created.
use crate::gate_live_wrapper_error::GateLiveWrapperError;

/// Prefix of one gate run's evidence directory name.
const EVIDENCE_PREFIX: &str = "native-";

/// Create the run's evidence directory under the working directory's `target/verification`.
pub fn create_evidence_directory(
    configuration: &LiveWrapperConfiguration
) -> Result<PathBuf, GateLiveWrapperError> {
    let parent: PathBuf = configuration.evidence_parent();
    std::fs::create_dir_all(parent.as_path())?;
    let directory = tempfile::Builder::new()
        .prefix(EVIDENCE_PREFIX)
        .tempdir_in(parent.as_path())?;
    let kept: PathBuf = directory.keep();
    return Ok(kept);
}

/// Answer the path text of one directory exactly as the passed path spells it.
pub fn path_text(path: &Path) -> String {
    return path.to_string_lossy().into_owned();
}

/// Build the shared `podman run` limits before the per-role resource bounds.
///
/// What:
///  starts with removal on exit,
///  init and no network,
///  then appends the seccomp profile arguments and the allowance statement;
///  its sibling rebuilding the profile arguments would duplicate that module.
/// Why:
///  both gate containers receive the same shared limits.
pub fn shared_container_limits(profile: &GateSyscallProfile) -> Vec<String> {
    let mut limits: Vec<String> = vec![
        String::from("--rm"),
        String::from("--init"),
        String::from("--network=none"),
    ];
    for argument in &profile.arguments {
        limits.push(argument.clone());
    }
    return limits;
}
