//! What:
//!  The exported constants of the gate syscall profile module.
//! Why:
//!  The sweep's two mount-number calls,
//!  the variable a container states,
//!  the podman query bound and the file name in refusals are one source each
//!  so the profile derivation and the gate runner cannot drift apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export const theCallsTheMountSweepAsks = ['listmount', 'statmount'];
//! ```

/// What:
///  `THE_CALLS_THE_MOUNT_SWEEP_ASKS` lists the kernel calls the standing-mount sweep asks
///  by a mount's number.
///  `&[&str]` is a borrowed slice of borrowed string literals;
///  its sibling `Vec<String>` would allocate on every read.
/// Why:
///  The derivation adds every call in this list to the mount family's rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const theCallsTheMountSweepAsks: readonly string[] = ['listmount', 'statmount'];
/// ```
pub const THE_CALLS_THE_MOUNT_SWEEP_ASKS: &[&str] = &["listmount", "statmount"];

/// What:
///  `STATMOUNT_ALLOWED_VARIABLE` is the environment variable a container carries when
///  its seccomp profile allows the two calls.
///  `&str` is a borrowed static literal;
///  its sibling `String` would allocate each time the argument array is built.
/// Why:
///  The gate runner states this variable on every container arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const statmountAllowedVariable = 'CLI_GIT_STATMOUNT_ALLOWED_IN_CONTAINERS';
/// ```
pub const STATMOUNT_ALLOWED_VARIABLE: &str = "CLI_GIT_STATMOUNT_ALLOWED_IN_CONTAINERS";

/// What:
///  `THE_CALLS_AS_ONE_LINE_NAMES_THEM` is the sweep's calls joined with ` and `
///  for the printed lines and refusals.
///  `&str` is a borrowed static literal;
///  its sibling `String` would allocate for every sentence.
/// Why:
///  Every printed line and refusal names both calls the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const theCallsAsOneLineNamesThem = theCallsTheMountSweepAsks.join(' and ');
/// ```
pub const THE_CALLS_AS_ONE_LINE_NAMES_THEM: &str = "listmount and statmount";

/// What:
///  `PODMAN_QUERY_DEADLINE_MILLISECONDS` is the bound one short podman query may take.
///  `u64` holds non-negative milliseconds;
///  its sibling `u32` would be narrower than a long deadline.
/// Why:
///  A podman store another session holds must not hold the gate open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const podmanQueryDeadlineMilliseconds = 60_000;
/// ```
pub const PODMAN_QUERY_DEADLINE_MILLISECONDS: u64 = 60_000;

/// What:
///  `THIS_FILE` is the source file a refusal points a reader at.
///  `&str` is a borrowed static literal;
///  its sibling `String` would allocate on every refusal.
/// Why:
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const thisFile = 'bin/native-gate-syscall-profile.ts';
/// ```
pub const THIS_FILE: &str =
    "package/git-policy/cli.container-tests/src/gate_profile_syscall_profile.rs";

/// What:
///  `PODMAN_PROGRAM` is the word `podman`,
///  found through the caller's search path.
///  `&str` is a borrowed static literal;
///  its sibling `String` would allocate for every runner.
/// Why:
///  The TypeScript query names this one program word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const command = 'podman';
/// ```
pub const PODMAN_PROGRAM: &str = "podman";

/// What:
///  `PODMAN_INFO_STEP` names the query in start and failure refusals.
///  `&str` is a borrowed static literal;
///  its sibling `String` would allocate for each failure.
/// Why:
///  The TypeScript step name is the command and its first argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const step = 'podman info';
/// ```
pub const PODMAN_INFO_STEP: &str = "podman info";

/// What:
///  `PODMAN_SECURITY_ARGUMENTS` is the complete argument array the query passes.
///  `&[&str]` is a borrowed slice of borrowed static literals;
///  its sibling `Vec<String>` would allocate for every query.
/// Why:
///  The query asks podman for its security settings as JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const args = ['info', '--format', '{{json .Host.Security}}'];
/// ```
pub const PODMAN_SECURITY_ARGUMENTS: &[&str] = &["info", "--format", "{{json .Host.Security}}"];

/// What:
///  `CAPTURE_LIMIT_BYTES` is the largest output one captured stream may produce.
///  `usize` matches slice and allocation lengths;
///  its sibling `u64` would need conversions at the snapshot call.
/// Why:
///  The TypeScript runner refuses any output stream past 64 MiB.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const captureLimitBytes = 67_108_864;
/// ```
pub const CAPTURE_LIMIT_BYTES: usize = 67_108_864;
