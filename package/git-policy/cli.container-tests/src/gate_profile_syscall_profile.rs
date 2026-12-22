//! What:
//!  Choosing the container seccomp profile and the `podman run` arguments and lines for one gate run.
//! Why:
//!  The gate containers get the host's own seccomp profile with the sweep's
//!  two mount-number calls added,
//!  or the host profile as it is when it already allows them,
//!  and the run's evidence folder keeps the profile it ran under.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // syscallProfileForTheGateContainers({ evidenceDirectory, environment })
//! ```

/// Import the constants the printed lines and argument arrays name.
///
/// What:
///     `STATMOUNT_ALLOWED_VARIABLE` and `THE_CALLS_AS_ONE_LINE_NAMES_THEM` are the shared words.
///     Its sibling typing each sentence separately would let them drift.
/// Why:
///     Every arm states the same environment variable and mentions the same calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const statement = ['--env', `${statmountAllowedVariable}=1`];
/// ```
use crate::gate_profile_constants::{
    STATMOUNT_ALLOWED_VARIABLE,
    THE_CALLS_AS_ONE_LINE_NAMES_THEM,
};
/// Import the derivation this function calls.
///
/// What:
///     `derived_seccomp_profile` adds the sweep's calls to the host's profile.
///     Its sibling duplicating the edit would repeat the profile rules.
/// Why:
///     The container profile comes from the shared derivation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // derivedSeccompProfile({ profileText, profilePath })
/// ```
use crate::gate_profile_derivation::derived_seccomp_profile;
/// Import the refusal type and the profile writer's report types.
///
/// What:
///     `GateProfileError`,
///     `DerivedSeccompProfile` and `GateSyscallProfile` are the exchanged values.
///     Its sibling raw JSON values would lose the typed fields.
/// Why:
///     The gate runner reads arguments and lines and writes the derived profile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type DerivedSeccompProfile = { text: string; added: string[] };
/// ```
use crate::gate_profile_error::GateProfileError;
/// Import the reported security reader and its seam.
///
/// What:
///     `reported_security` and `PodmanSecurityReporter` answer podman's reported settings.
///     Its sibling calling `PlainPodmanSecurity` directly would make tests spawn podman.
/// Why:
///     The container profile writer depends on the injectable reporter seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { reportedSecurity } from './native-gate-syscall-profile.ts';
/// ```
use crate::gate_profile_podman_report::{
    PodmanSecurityReporter,
    reported_security,
};
/// Import the derived and container profile records.
///
/// What:
///     `DerivedSeccompProfile` and `GateSyscallProfile` hold the artifact text,
///     calls,
///     arguments and lines.
///     Its sibling untyped lists would let arguments and printed lines be swapped.
/// Why:
///     The gate spreads arguments and prints lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type GateSyscallProfile = { arguments: string[]; lines: string[] };
/// ```
use crate::gate_profile_records::{
    DerivedSeccompProfile,
    GateSyscallProfile,
};
/// Import the shared Node-compatible lexical path resolver.
///
/// What:
///     `resolve_path` makes a path absolute and normalizes `.` and `..` lexically.
///     Its sibling `std::fs::canonicalize` would require the file to exist and follow symlinks.
/// Why:
///     The TypeScript passes profile paths through `path.resolve`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // path.resolve(evidenceDirectory, 'gate-container-seccomp.json')
/// ```
use crate::release_smoke_paths::resolve_path;
/// Import the path types used to join evidence names.
///
/// What:
///     `Path` borrows a path and `PathBuf` owns a joined path.
///     Its sibling building strings with `/` would miss platform separators.
/// Why:
///     Evidence file names join the evidence directory with `Path::join`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // join(evidenceDirectory, 'gate-container-seccomp.json')
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The copy of the host's own profile kept beside the derived profile.
///
/// What:
///     `HOST_PROFILE_COPY_NAME` is the evidence file name of the host profile copy.
///     `&str` is a borrowed static name;
///     its sibling `String` would allocate for every call.
/// Why:
///     The run's evidence folder keeps both profiles for auditing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const name = 'host-seccomp.json';
/// ```
const HOST_PROFILE_COPY_NAME: &str = "host-seccomp.json";

/// The derived profile file name the containers are given.
///
/// What:
///     `DERIVED_PROFILE_NAME` is the evidence file name of the derived profile.
///     `&str` is a borrowed static name;
///     its sibling `String` would allocate for every call.
/// Why:
///     The pods receive the resolved path of this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const name = 'gate-container-seccomp.json';
/// ```
const DERIVED_PROFILE_NAME: &str = "gate-container-seccomp.json";

/// Turn one borrowed path into its absolute lexical text.
///
/// What:
///     resolves the path with the shared helper and converts it to losses-owned text;
///     its sibling returning `PathBuf` would leave the caller formatting the path.
/// Why:
///     The podman argument array holds path text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(path)
/// ```
fn resolve_path_text(path: &Path) -> Result<String, GateProfileError> {
    match resolve_path(path) {
        Ok(resolved) => {
            return Ok(resolved.to_string_lossy().into_owned());
        }
        Err(error) => {
            // What: `Err` wraps the host error in the path-naming I/O refusal.
            // Why:  resolution can fail only when the current directory is gone.
            return Err(GateProfileError::HostIo {
                message: format!("resolve {}: {}", path.to_string_lossy(), error),
            });
        }
    }
}

/// Build the environment arguments every arm carries.
///
/// What:
///     returns `--env` and `CLI_GIT_STATMOUNT_ALLOWED_IN_CONTAINERS=1`.
///     Its sibling a constant array would allocate the variable value once.
/// Why:
///     Every container arm states the allowance so a skipped control fails instead of skipping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const statement = ['--env', `${statmountAllowedVariable}=1`];
/// ```
fn statement_arguments() -> Vec<String> {
    // What: `Vec::new` starts an empty owned argument list.
    // Why:  the caller spreads it into either argument array.
    let mut arguments: Vec<String> = Vec::new();
    // What: `to_string` allocates the borrowed `--env` word.
    // Why:  the argument list owns every element.
    arguments.push("--env".to_string());
    // What: `format!` builds the variable assignment text.
    // Why:  podman reads the variable and the value as one argument.
    arguments.push(format!("{}=1", STATMOUNT_ALLOWED_VARIABLE));
    return arguments;
}

/// Choose the seccomp profile and arguments for the gate's containers.
///
/// What:
///     reads podman's reported security settings,
///     states only the allowance when podman applies no filter,
///     returns the host profile as it is when it already allows both calls,
///     otherwise copies the host profile and writes the derived profile into the evidence folder;
///     its sibling writing a checked-in profile would drift from the host's containers-common rules.
/// Why:
///     The gate tests the product where it runs and keeps the profile delta auditable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function syscallProfileForTheGateContainers({ evidenceDirectory, environment = process.env, reporter = realPodman }) {
///   const reported = await reportedSecurity({ environment });
///   const statement = ['--env', `${statmountAllowedVariable}=1`];
///   if (reported.seccompEnabled !== true) return { arguments: statement, lines: [`This host's podman applies no seccomp profile, so the gate's containers already allow ${theCallsAsOneLineNamesThem}.`] };
///   const hostProfilePath = reported.seccompProfilePath ?? '';
///   if (hostProfilePath === '') throw new NativeVerificationError(`podman reports that it applies a seccomp filter and names no profile file, ...`);
///   const hostProfileText = await readFile(hostProfilePath, 'utf8');
///   const derived = derivedSeccompProfile({ profileText: hostProfileText, profilePath: hostProfilePath });
///   await copyFile(hostProfilePath, join(evidenceDirectory, 'host-seccomp.json'));
///   if (derived.added.length === 0) return { arguments: ['--security-opt', `seccomp=${resolve(hostProfilePath)}`, ...statement], lines: [`The host's seccomp profile ${hostProfilePath} already allows ${theCallsAsOneLineNamesThem}, so the gate's containers are given it as it is.`] };
///   const profilePath = resolve(join(evidenceDirectory, 'gate-container-seccomp.json'));
///   await writeFile(profilePath, derived.text);
///   return { arguments: ['--security-opt', `seccomp=${profilePath}`, ...statement], lines: [`The gate's containers allow ${theCallsAsOneLineNamesThem} through ${profilePath}, which is the host's seccomp profile ${hostProfilePath} with ${derived.added.join(' and ')} added to the rule that names mount.`] };
/// }
/// ```
pub fn syscall_profile_for_the_gate_containers(
    evidence_directory: &str,
    reporter: &dyn PodmanSecurityReporter,
    environment: Option<&[(String, String)]>,
) -> Result<GateSyscallProfile, GateProfileError> {
    let reported = reported_security(reporter, environment)?;
    if reported.seccomp_enabled != Some(true) {
        let lines: Vec<String> = vec![format!(
            "This host's podman applies no seccomp profile, so the gate's containers already allow {}.",
            THE_CALLS_AS_ONE_LINE_NAMES_THEM
        )];
        // What: `Ok` wraps the allowance arguments and the no-filter line.
        // Why:  a host without a seccomp filter needs no profile file.
        return Ok(GateSyscallProfile {
            arguments: statement_arguments(),
            lines,
        });
    }
    // What: `unwrap_or_default` turns an absent path into an empty `String`.
    // Why:  the TypeScript treats absent and empty paths alike as no profile file.
    let host_profile_path: String = reported.seccomp_profile_path.unwrap_or_default();
    if host_profile_path.is_empty() {
        // What: `Err` returns the refusal for a filter with no profile path.
        // Why:  the gate cannot derive a profile it cannot locate.
        return Err(GateProfileError::PodmanAppliesFilterWithoutProfile);
    }
    let host_profile_bytes: Vec<u8> = match std::fs::read(host_profile_path.as_str()) {
        Ok(bytes) => bytes,
        Err(error) => {
            // What: `Err` wraps the read failure naming the host profile path.
            // Why:  the TypeScript lets the filesystem error propagate with its path.
            return Err(GateProfileError::HostIo {
                message: format!("read {}: {}", host_profile_path, error),
            });
        }
    };
    // What: `from_utf8_lossy` decodes the bytes as Node's UTF-8 reader does; `into_owned` owns it.
    // Why:  the profile text outlives the byte buffer.
    let host_profile_text: String =
        String::from_utf8_lossy(host_profile_bytes.as_slice()).into_owned();
    let derived: DerivedSeccompProfile =
        derived_seccomp_profile(host_profile_text.as_str(), host_profile_path.as_str())?;
    let host_copy_path: PathBuf = Path::new(evidence_directory).join(HOST_PROFILE_COPY_NAME);
    match std::fs::copy(host_profile_path.as_str(), host_copy_path.as_path()) {
        Ok(_bytes) => {}
        Err(error) => {
            // What: `Err` wraps the copy failure naming both profiles and evidence path.
            // Why:  the run's evidence copy must stay auditable or the step must refuse.
            return Err(GateProfileError::HostIo {
                message: format!(
                    "copy {} to {}: {}",
                    host_profile_path,
                    host_copy_path.to_string_lossy(),
                    error
                ),
            });
        }
    }
    let added: Vec<String> = derived.added;
    if added.is_empty() {
        let resolved_host: String = resolve_path_text(Path::new(host_profile_path.as_str()))?;
        let mut arguments: Vec<String> = Vec::new();
        // What: `to_string` allocates the borrowed `--security-opt` word.
        // Why:  podman takes the option word and value as separate arguments.
        arguments.push("--security-opt".to_string());
        // What: `format!` builds the seccomp option the container receives.
        // Why:  podman reads a profile file path after `seccomp=`.
        arguments.push(format!("seccomp={}", resolved_host));
        for argument in statement_arguments() {
            // What: `push` appends one shared allowance argument.
            // Why:  every arm carries the allowance statement.
            arguments.push(argument);
        }
        let lines: Vec<String> = vec![format!(
            "The host's seccomp profile {} already allows {}, so the gate's containers are given it as it is.",
            host_profile_path, THE_CALLS_AS_ONE_LINE_NAMES_THEM
        )];
        // What: `Ok` wraps the host-profile arguments and the as-is line.
        // Why:  an already-allowing profile needs no derived file.
        return Ok(GateSyscallProfile {
            arguments,
            lines,
        });
    }
    let profile_path_buf: PathBuf = Path::new(evidence_directory).join(DERIVED_PROFILE_NAME);
    let profile_path: String = resolve_path_text(profile_path_buf.as_path())?;
    match std::fs::write(profile_path.as_str(), derived.text.as_bytes()) {
        Ok(()) => {}
        Err(error) => {
            // What: `Err` wraps the write failure naming the derived profile path.
            // Why:  a run that cannot write its evidence profile must refuse.
            return Err(GateProfileError::HostIo {
                message: format!("write {}: {}", profile_path, error),
            });
        }
    }
    let added_as_one_line: String = added.join(" and ");
    let mut arguments: Vec<String> = Vec::new();
    // What: `to_string` allocates the borrowed `--security-opt` word.
    // Why:  the derived profile is passed through this option.
    arguments.push("--security-opt".to_string());
    // What: `format!` builds the seccomp option with the derived profile path.
    // Why:  podman reads the evidence file this option names.
    arguments.push(format!("seccomp={}", profile_path));
    for argument in statement_arguments() {
        // What: `push` appends one shared allowance argument.
        // Why:  the derived arm also carries the statement.
        arguments.push(argument);
    }
    let lines: Vec<String> = vec![format!(
        "The gate's containers allow {} through {}, which is the host's seccomp profile {} with {} added to the rule that names mount.",
        THE_CALLS_AS_ONE_LINE_NAMES_THEM, profile_path, host_profile_path, added_as_one_line
    )];
    // What: `Ok` wraps the derived-profile arguments and its printed line.
    // Why:  the gate runner spreads the arguments and prints the line.
    return Ok(GateSyscallProfile {
        arguments,
        lines,
    });
}
