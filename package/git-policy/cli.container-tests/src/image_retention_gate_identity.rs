//! What:
//!  The name and label every container of one gate run carries,
//!  and the log lines that identify its containers.
//! Why:
//!  Several sessions run gates beside each other,
//!  so a container's name and label must belong to exactly one run id,
//!  and a printed line must name the filter that lists only that run's containers.
//!  Captured from `package/git-policy/cli/bin/native-gate-container-identity.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! gateContainerIdentityOf({ runId, role }); // { role, name, label }
//! ```

/// Import the existing POSIX base-name helper so run ids follow Node's `path.basename`.
///
/// What:
///     `basename_posix` returns the last path component with Node's trailing-slash rules;
///     its sibling `Path::file_name` would answer `None` for `.` and root differently.
/// Why:
///     the run id is the last segment of the evidence directory path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { basename } from 'node:path';
/// ```
use git_policy_rented_try::guest_script_host_paths::basename_posix;

/// Label every container of one gate run carries.
///
/// What:
///     the reverse-domain label key whose value is the run id.
/// Why:
///     `podman ps --filter label=<name>=<run id>` lists one run and no other session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const gateRunLabelName = 'dev.monochromatic.git-policy.gate-run';
/// ```
pub const GATE_RUN_LABEL_NAME: &str = "dev.monochromatic.git-policy.gate-run";

/// Prefix of every gate container's name.
///
/// What:
///     the shared word before the run id and role.
/// Why:
///     a container listing shows the same gate word its systemd unit carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gateContainerNamePrefix = 'gpc-gate';
/// ```
const GATE_CONTAINER_NAME_PREFIX: &str = "gpc-gate";

/// The two checks one gate runs,
/// each in a container of its own.
///
/// What:
///     `GateContainerRole` has variants `Suite` and `Clippy`;
///     its sibling a raw string would admit spellings no TypeScript role accepts.
/// Why:
///     the role is part of the container's name and printed lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateContainerRole = 'suite' | 'clippy';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateContainerRole {
    /// The test suite check.
    Suite,
    /// The Clippy check.
    Clippy,
}

/// Reads the role word in names and printed lines and the container identity and printed lines of one run.
impl GateContainerRole {
    /// The role word used in names and printed lines.
    ///
    /// What:
    ///     maps each variant to `suite` or `clippy`.
    /// Why:
    ///     names and log lines spell the TypeScript union values exactly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// role // 'suite' | 'clippy'
    /// ```
    pub fn as_str(&self) -> &'static str {
        // What: Match the two variants to their lowercase words.
        // Why:  the role appears in `--name` and every printed line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.role;
        // ```
        match self {
            GateContainerRole::Suite => {
                return "suite";
            }
            GateContainerRole::Clippy => {
                return "clippy";
            }
        }
    }
}

/// The name and label of one container in a gate run.
///
/// What:
///     `GateContainerIdentity` owns the role and the strings podman reads from `--name` and `--label`.
///     Its siblings would be separate variables that callers could swap.
/// Why:
///     one container's printed lines and arguments must carry the same identity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateContainerIdentity = { role: GateContainerRole; name: string; label: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateContainerIdentity {
    /// The check this container runs.
    pub role: GateContainerRole,
    /// The value `podman --name` receives.
    pub name: String,
    /// The `key=value` text `podman --label` receives.
    pub label: String,
}

/// The run id of one gate run,
/// taken from the last segment of its evidence directory.
///
/// What:
///     delegates to the Node-compatible POSIX base-name helper.
/// Why:
///     the id comes from the evidence directory's random name and never from a clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateRunIdOf({ evidenceDirectory }) { return basename(evidenceDirectory); }
/// ```
pub fn gate_run_id_of(evidence_directory: &str) -> String {
    return basename_posix(evidence_directory);
}

/// Build the name and label of one gate container.
///
/// What:
///     joins the gate prefix,
///     the run id and the role for `--name`,
///     and joins the label key and run id for `--label`.
/// Why:
///     both checks share one label and have distinct names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateContainerIdentityOf({ runId, role }) {
///   return { role, name: `${prefix}-${runId}-${role}`, label: `${labelName}=${runId}` };
/// }
/// ```
pub fn gate_container_identity_of(
    run_id: &str,
    role: GateContainerRole,
) -> GateContainerIdentity {
    return GateContainerIdentity {
        role,
        name: format!(
            "{}-{}-{}",
            GATE_CONTAINER_NAME_PREFIX,
            run_id,
            role.as_str()
        ),
        label: format!("{}={}", GATE_RUN_LABEL_NAME, run_id),
    };
}

/// The Podman command-line options that give a container its identity.
///
/// What:
///     returns `--name` and its value followed by `--label` and its value.
/// Why:
///     podman reads options before the image and keeps their order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateContainerArgumentsOf({ identity }) {
///   return ['--name', identity.name, '--label', identity.label];
/// }
/// ```
pub fn gate_container_arguments_of(identity: &GateContainerIdentity) -> Vec<String> {
    return vec![
        String::from("--name"),
        identity.name.clone(),
        String::from("--label"),
        identity.label.clone(),
    ];
}

/// The line a gate prints once before any container starts.
///
/// What:
///     names the run id and the copied `podman ps --filter` command that lists only this run.
/// Why:
///     a person reading the log can prove which containers belong to this session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateRunLineOf({ runId }) {
///   return `Gate run id ${runId}: every container this gate starts carries the label ${gateRunLabelName}=${runId}, so \`podman ps --filter label=${gateRunLabelName}=${runId}\` lists exactly this run's containers and no other session's.`;
/// }
/// ```
pub fn gate_run_line_of(run_id: &str) -> String {
    return format!(
        "Gate run id {}: every container this gate starts carries the label {}={}, so `podman ps --filter label={}={}` lists exactly this run's containers and no other session's.",
        run_id, GATE_RUN_LABEL_NAME, run_id, GATE_RUN_LABEL_NAME, run_id
    );
}

/// The line a gate prints before starting one container.
///
/// What:
///     names the role,
///     the `--name`,
///     the `--label` and the ID file path.
/// Why:
///     the line reaches the log before the container's own output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateContainerLineOf({ identity, cidFile }) {
///   return `Gate container ${identity.role}: name ${identity.name}, label ${identity.label}, ID file ${cidFile}`;
/// }
/// ```
pub fn gate_container_line_of(
    identity: &GateContainerIdentity,
    cid_file: &str,
) -> String {
    return format!(
        "Gate container {}: name {}, label {}, ID file {}",
        identity.role.as_str(),
        identity.name,
        identity.label,
        cid_file
    );
}

/// The line a gate prints once a client writes its container ID.
///
/// What:
///     names the role,
///     the ID,
///     the container name and its label.
/// Why:
///     a person stopping the gate gets the name beside the ID in one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateContainerIdLineOf({ identity, id }) {
///   return `Gate container ${identity.role}: ID ${id} (name ${identity.name}, label ${identity.label})`;
/// }
/// ```
pub fn gate_container_id_line_of(
    identity: &GateContainerIdentity,
    id: &str,
) -> String {
    return format!(
        "Gate container {}: ID {} (name {}, label {})",
        identity.role.as_str(),
        id,
        identity.name,
        identity.label
    );
}

/// The line a gate prints when its client ended before writing an ID.
///
/// What:
///     says the client created no container and podman's failure is the refusal.
/// Why:
///     the log tells a person the container never existed instead of leaving them a missing line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateContainerNotCreatedLineOf({ identity, cidFile }) {
///   return `Gate container ${identity.role}: its client ended before writing an ID to ${cidFile}, so it created no container, and podman's own failure is what the gate refuses with.`;
/// }
/// ```
pub fn gate_container_not_created_line_of(
    identity: &GateContainerIdentity,
    cid_file: &str,
) -> String {
    return format!(
        "Gate container {}: its client ended before writing an ID to {}, so it created no container, and podman's own failure is what the gate refuses with.",
        identity.role.as_str(),
        cid_file
    );
}

/// The line a gate prints when no ID reached its file before the wait bound.
///
/// What:
///     names the waited milliseconds,
///     the container name and its label left to identify it by.
/// Why:
///     the log still says how to stop a container whose ID never arrived.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateContainerNoIdLineOf({ identity, cidFile, waitedMilliseconds }) {
///   return `Gate container ${identity.role}: no ID reached ${cidFile} in ${String(waitedMilliseconds)} ms, so this container is known by its name ${identity.name} and its label ${identity.label} alone.`;
/// }
/// ```
pub fn gate_container_no_id_line_of(
    identity: &GateContainerIdentity,
    cid_file: &str,
    waited_milliseconds: u64,
) -> String {
    return format!(
        "Gate container {}: no ID reached {} in {} ms, so this container is known by its name {} and its label {} alone.",
        identity.role.as_str(),
        cid_file,
        waited_milliseconds,
        identity.name,
        identity.label
    );
}
