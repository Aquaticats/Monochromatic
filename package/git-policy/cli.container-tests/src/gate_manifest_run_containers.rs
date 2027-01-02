//! What:
//!  The two containers one gate run starts,
//!  their identities,
//!  ID files and manifest records.
//! Why:
//!  The run ID is the evidence directory's random name,
//!  so two gates of one package never name containers the same way,
//!  and each container's ID exists only while its `--rm` container does.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-gate-run-containers.ts
//! // and package/git-policy/cli/bin/native-gate-container-identity.ts
//! ```

//! What:
//!  `std::sync::{Arc, Mutex}` are the standard shared-ownership pointer and mutual-exclusion lock;
//!  their siblings `Rc` and `RefCell` do not cross threads.
//! Why:
//!  One run's recorded IDs are shared with the manifest writer and may be updated from both container clients.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const ids = new Map<GateContainerRole, string>();
//! ```
/// Import the shared pointer and lock:
/// the record of container IDs the run writes sits in an `Arc<Mutex<...>>` so the manifest builder and the running pair read it at different times.
use std::sync::{
    Arc,
    Mutex,
};

/// What:
///  `Serialize` is the derive macro writing a struct as a JSON object in field order;
///  its sibling `Deserialize` would read one back.
/// Why:
///  Container identities keep the captured role,
///  name and label order when serialized.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(identity)
/// ```
use serde::Serialize;

/// What:
///  `GateContainerRecord`,
///  `GateContainerRole` and `GateRun` are the manifest record types.
/// Why:
///  The run container list produces the manifest's typed container records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GateContainerRecord, GateContainerRole } from './native-gate-manifest.ts';
/// ```
use crate::gate_manifest::{
    GateContainerRecord,
    GateContainerRole,
};
/// What:
///  `basename_posix(value)` is Node's POSIX base-name helper;
///  its sibling `basename` of the standard path type follows host rules.
/// Why:
///  The run ID is the evidence directory's last path segment as Node spells it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { basename } from 'node:path';
/// ```
use git_policy_rented_try::guest_script_host_paths::basename_posix;
/// What:
///  `join_posix(parts)` joins path parts with Node's POSIX rules.
/// Why:
///  The CID file path is joined under the evidence directory exactly as Node joins it,
///  including an empty directory and a trailing slash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use git_policy_rented_try::guest_script_host_paths::join_posix;

/// What:
///  The label key every container of one gate run carries.
/// Why:
///  A reverse-domain key names this gate rather than an image's own labels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gateRunLabelName = 'dev.monochromatic.git-policy.gate-run';
/// ```
pub const GATE_RUN_LABEL_NAME: &str = "dev.monochromatic.git-policy.gate-run";
/// What:
///  Prefix of every gate container name.
/// Why:
///  A `podman ps` listing and a unit listing are read with one word in hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gateContainerNamePrefix = 'gpc-gate';
/// ```
const GATE_CONTAINER_NAME_PREFIX: &str = "gpc-gate";

/// What:
///  What one container of a gate run is called and what proves it belongs to that run.
/// Why:
///  Podman refuses a name another container holds,
///  so names and labels carry the run ID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateContainerIdentity = { role: GateContainerRole; name: string; label: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GateContainerIdentity {
    /// What:
    ///  `role` is the check this container runs.
    /// Why:
    ///  The role is part of the name and label.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// role: GateContainerRole;
    /// ```
    pub role: GateContainerRole,
    /// What:
    ///  `name: String` is the podman `--name` value;
    ///  its sibling `&str` would borrow a temporary string.
    /// Why:
    ///  A person stops the container by this name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// name: string;
    /// ```
    pub name: String,
    /// What:
    ///  `label: String` is the `key=value` label;
    ///  its sibling `&str` would not own the label.
    /// Why:
    ///  A podman filter matches the run label.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// label: string;
    /// ```
    pub label: String,
}

/// What:
///  One container beside the evidence file its client writes the ID to.
/// Why:
///  The run holds both containers and reads each ID file for its manifest record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateRunContainer = { identity: GateContainerIdentity; cidFile: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateRunContainer {
    /// What:
    ///  `identity` is the role,
    ///  name and label of the container.
    /// Why:
    ///  The manifest records these fields from the identity.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// identity: GateContainerIdentity;
    /// ```
    pub identity: GateContainerIdentity,
    /// What:
    ///  `cid_file: String` is the ID file path;
    ///  its sibling `&str` would borrow the evidence directory text.
    /// Why:
    ///  The client writes the container ID to this file while it runs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cidFile: string;
    /// ```
    pub cid_file: String,
}

/// What:
///  The IDs one run has recorded,
///  one optional text per role.
/// Why:
///  The lock guards one small record shared by both container clients.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ids = new Map<'suite' | 'clippy', string>();
/// ```
#[derive(Debug, Default)]
struct RecordedContainerIds {
    /// What:
    ///  `suite: Option<String>` is the suite ID when recorded.
    /// Why:
    ///  The suite record omits `id` until the client writes it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// let suiteId: string | undefined;
    /// ```
    suite: Option<String>,
    /// What:
    ///  `clippy: Option<String>` is the Clippy ID when recorded.
    /// Why:
    ///  The Clippy record omits `id` until the client writes it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// let clippyId: string | undefined;
    /// ```
    clippy: Option<String>,
}

/// What:
///  What one gate run's containers are and how the run records IDs for its manifest.
/// Why:
///  Clones of the run share one recorded-ID state while its manifest reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateRunContainers = {
///   runId: string;
///   label: string;
///   suite: GateRunContainer;
///   clippy: GateRunContainer;
///   recorded(role): (id: string) => void;
///   records(): readonly Record<string, string>[];
/// };
/// ```
#[derive(Debug, Clone)]
pub struct GateRunContainers {
    /// What:
    ///  `run_id: String` is the evidence directory's last path segment;
    ///  its sibling `&str` would borrow the directory text.
    /// Why:
    ///  Every container name and label carries this run ID.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly runId: string;
    /// ```
    pub run_id: String,
    /// What:
    ///  `label: String` is the run label both containers carry;
    ///  its sibling `&str` would borrow the suite identity's label.
    /// Why:
    ///  The manifest records the label beside the run ID.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly label: string;
    /// ```
    pub label: String,
    /// What:
    ///  `suite` is the suite container's identity and ID file.
    /// Why:
    ///  The suite is the first record in the manifest container list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly suite: GateRunContainer;
    /// ```
    pub suite: GateRunContainer,
    /// What:
    ///  `clippy` is the Clippy container's identity and ID file.
    /// Why:
    ///  Clippy is the second record in the manifest container list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly clippy: GateRunContainer;
    /// ```
    pub clippy: GateRunContainer,
    /// What:
    ///  `recorded_ids` is shared between clones of this run.
    /// Why:
    ///  The manifest writer and the caller both observe one recorded-ID state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const ids = new Map<GateContainerRole, string>();
    /// ```
    recorded_ids: Arc<Mutex<RecordedContainerIds>>,
}

/// What:
///  `gate_run_id_of(evidence_directory)` returns the run ID of one evidence folder.
/// Why:
///  The evidence folder's random name is the run ID every container carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateRunIdOf({ evidenceDirectory }): string {
///   return basename(evidenceDirectory);
/// }
/// ```
pub fn gate_run_id_of(evidence_directory: &str) -> String {
    return basename_posix(evidence_directory);
}

/// What:
///  `gate_container_identity_of(run_id, role)` builds one container's name and label.
/// Why:
///  The role is part of the container name and the run ID is part of both name and label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateContainerIdentityOf({ runId, role }): GateContainerIdentity {
///   return {
///     role,
///     name: `gpc-gate-${runId}-${role}`,
///     label: `dev.monochromatic.git-policy.gate-run=${runId}`,
///   };
/// }
/// ```
pub fn gate_container_identity_of(
    run_id: &str,
    role: GateContainerRole,
) -> GateContainerIdentity {
    // What: `name` is the podman container name carrying prefix, run ID and role.
    // Why:
    //  A person stops the container by this name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = `gpc-gate-${runId}-${role}`;
    // ```
    let name: String = format!("{GATE_CONTAINER_NAME_PREFIX}-{run_id}-{}", role.as_str());
    // What: `label` is the `key=value` run label carrying the run ID.
    // Why:
    //  A podman filter lists exactly this run's containers by the label.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const label = `${gateRunLabelName}=${runId}`;
    // ```
    let label: String = format!("{GATE_RUN_LABEL_NAME}={run_id}");
    return GateContainerIdentity {
        role,
        name,
        label,
    };
}

/// What:
///  `container_of(evidence_directory, run_id, role)` builds one run container.
/// Why:
///  Both containers share the identity builder and the CID file join.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function containerOf(role): GateRunContainer {
///   return {
///     identity: gateContainerIdentityOf({ runId, role }),
///     cidFile: join(evidenceDirectory, `${role}.cid`),
///   };
/// }
/// ```
fn container_of(
    evidence_directory: &str,
    run_id: &str,
    role: GateContainerRole,
) -> GateRunContainer {
    // What: `identity` is the role, name and label of this container.
    // Why:
    //  The manifest record copies these three fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const identity = gateContainerIdentityOf({ runId, role });
    // ```
    let identity: GateContainerIdentity = gate_container_identity_of(run_id, role);
    // What: `file_name` is `${role}.cid`, the ID file's name.
    // Why:
    //  Each container's client writes its ID to its role's file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileName = `${role}.cid`;
    // ```
    let file_name: String = format!("{}.cid", role.as_str());
    // What: `parts` holds the evidence folder and file name for the POSIX join;
    //  its sibling `Vec::new` plus pushes would be flagged as init-then-push.
    // Why:
    //  Node's `join` normalizes the CID path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cidFile = join(evidenceDirectory, fileName);
    // ```
    let parts: Vec<String> = vec![evidence_directory.to_string(), file_name];
    let cid_file: String = join_posix(&parts);
    return GateRunContainer {
        identity,
        cid_file,
    };
}

/// What:
///  `gate_run_containers_of(evidence_directory)` builds the two containers of one run.
/// Why:
///  The runner names both containers from its evidence directory and records IDs through the returned handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateRunContainersOf({ evidenceDirectory }): GateRunContainers {
///   const runId = gateRunIdOf({ evidenceDirectory });
///   const ids = new Map<GateContainerRole, string>();
///   const suite = containerOf('suite');
///   const clippy = containerOf('clippy');
///   return {
///     runId,
///     label: suite.identity.label,
///     suite,
///     clippy,
///     recorded: (role) => (id) => { ids.set(role, id); },
///     records: () => [recordOf(suite), recordOf(clippy)],
///   };
/// }
/// ```
pub fn gate_run_containers_of(evidence_directory: &str) -> GateRunContainers {
    // What: `run_id` is the evidence directory's last path segment.
    // Why:
    //  The run ID names both containers and their label.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runId = gateRunIdOf({ evidenceDirectory });
    // ```
    let run_id: String = gate_run_id_of(evidence_directory);
    // What: `suite` is the suite container named from the run ID.
    // Why:
    //  The suite record is first in the manifest list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const suite = containerOf('suite');
    // ```
    let suite: GateRunContainer = container_of(
        evidence_directory,
        run_id.as_str(),
        GateContainerRole::Suite,
    );
    // What: `clippy` is the Clippy container named from the run ID.
    // Why:
    //  The Clippy record is second in the manifest list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clippy = containerOf('clippy');
    // ```
    let clippy: GateRunContainer = container_of(
        evidence_directory,
        run_id.as_str(),
        GateContainerRole::Clippy,
    );
    // What: `label` is the shared run label both identities agree on.
    // Why:
    //  The manifest reads the label from the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const label = suite.identity.label;
    // ```
    let label: String = suite.identity.label.clone();
    // What: `RecordedContainerIds::default()` builds two absent IDs.
    // Why:
    //  A run starts with no container ID read yet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ids = new Map();
    // ```
    let recorded_ids: Arc<Mutex<RecordedContainerIds>> =
        Arc::new(Mutex::new(RecordedContainerIds::default()));
    return GateRunContainers {
        run_id,
        label,
        suite,
        clippy,
        recorded_ids,
    };
}

/// What:
///  Record reading and writing for one run containers handle.
/// Why:
///  The container clients record IDs and the manifest reads the ordered records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// run.recorded(role)(id); run.records();
/// ```
impl GateRunContainers {
    /// What:
    ///  `record(role, id)` stores one container ID under its role.
    /// Why:
    ///  A later manifest write carries every ID read so far.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ids.set(role, id);
    /// ```
    pub fn record(
        &self,
        role: GateContainerRole,
        id: &str,
    ) {
        // What: `guard` is the lock guard for the recorded-ID map.
        // Why:
        //  The map is shared by both container clients and read by manifest writes;
        //  the lock covers only this map update and no file I/O.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ids.set(role, id);
        // ```
        let mut guard: std::sync::MutexGuard<'_, RecordedContainerIds> =
            match self.recorded_ids.lock() {
                Ok(held) => held,
                Err(poisoned) => poisoned.into_inner(),
            };
        // What: `.to_string()` allocates the ID for the map entry.
        // Why:
        //  The stored ID outlives the caller's borrowed text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // storedId = id;
        // ```
        let stored: String = id.to_string();
        match role {
            GateContainerRole::Suite => {
                guard.suite = Some(stored);
            }
            GateContainerRole::Clippy => {
                guard.clippy = Some(stored);
            }
        }
        drop(guard);
    }

    /// What:
    ///  `records()` builds the ordered manifest records for both containers.
    /// Why:
    ///  The manifest always lists the suite and then Clippy,
    ///  with an ID only when one was recorded.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// records() {
    ///   return [recordOf(suite), recordOf(clippy)];
    /// }
    /// ```
    pub fn records(&self) -> Vec<GateContainerRecord> {
        // What: `guard` is the lock guard for the recorded-ID map.
        // Why:
        //  Reading both IDs and making the records uses one snapshot;
        //  the lock covers only the map reads and no file I/O.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ids = recordedIds;
        // ```
        let guard: std::sync::MutexGuard<'_, RecordedContainerIds> = match self.recorded_ids.lock()
        {
            Ok(held) => held,
            Err(poisoned) => poisoned.into_inner(),
        };
        // What: `suite_record` is the suite container record with its optional ID.
        // Why:
        //  The suite is always the first container in the manifest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const suiteRecord = recordOf(suite);
        // ```
        let suite_record: GateContainerRecord = record_of(&self.suite, guard.suite.as_deref());
        // What: `clippy_record` is the Clippy container record with its optional ID.
        // Why:
        //  Clippy is always the second container in the manifest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const clippyRecord = recordOf(clippy);
        // ```
        let clippy_record: GateContainerRecord = record_of(&self.clippy, guard.clippy.as_deref());
        drop(guard);
        // What: `vec![suite_record, clippy_record]` builds the ordered container list.
        // Why:
        //  The manifest serializes suite then Clippy in this order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [suiteRecord, clippyRecord];
        // ```
        return vec![suite_record, clippy_record];
    }
}

/// What:
///  `record_of(container, id)` builds one manifest record from a run container.
/// Why:
///  Both the suite and Clippy records share the same field copy and optional ID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordOf(container): Record<string, string> {
///   return { role, name, label, cidFile, ...(id === undefined ? {} : { id }) };
/// }
/// ```
fn record_of(
    container: &GateRunContainer,
    id: Option<&str>,
) -> GateContainerRecord {
    // What: `record_id` is the owned optional ID for the record.
    // Why:
    //  The record owns its fields past the lock guard and container borrow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recordId = id;
    // ```
    let record_id: Option<String> = id.map(|value| {
        // What: `.to_string()` allocates the borrowed ID text.
        // Why:
        //  The record owns its ID field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return String(value);
        // ```
        return value.to_string();
    });
    return GateContainerRecord {
        role: container.identity.role,
        name: container.identity.name.clone(),
        label: container.identity.label.clone(),
        cid_file: container.cid_file.clone(),
        id: record_id,
    };
}
