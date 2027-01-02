//! What:
//!  The two containers one gate run starts,
//!  the ID file each writes and the records the run's manifest keeps.
//! Why:
//!  The run id is the evidence directory's random name,
//!  so two concurrent gates never name a container the same way,
//!  and each reported ID is recorded under the role whose client reported it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const run = gateRunContainersOf({ evidenceDirectory });
//! run.recorded('clippy')(id); run.records();
//! ```

/// Import the naming hook that produces the run id and identities.
use crate::gate_child_naming_hook::GateChildContainerNaming;
/// Import the typed container records.
use crate::gate_child_types::GateChildContainerIdentity;
/// Import the role and record types.
use crate::gate_child_types::GateChildContainerRecord;
/// Import the role enum.
use crate::gate_child_types::GateChildContainerRole;
/// Import the container beside its ID file.
use crate::gate_child_types::GateChildRunContainer;
/// Import Node POSIX path joining for the ID file path.
use git_policy_rented_try::guest_script_host_paths::join_posix;
/// Import interior mutability for the two reported IDs.
use std::cell::RefCell;

/// What one gate run's containers are and how their IDs are recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateRunContainers = { runId: string; label: string; suite: GateRunContainer; clippy: GateRunContainer; recorded: (role) => (id) => void; records: () => Record<string,string>[] };
/// ```
pub struct GateChildRunContainers {
    /// The run id every container of this run carries.
    pub run_id: String,
    /// The label every container of this run carries.
    pub label: String,
    /// The container the whole suite runs in.
    pub suite: GateChildRunContainer,
    /// The container Clippy runs in.
    pub clippy: GateChildRunContainer,
    /// The reported ID for each role,
    /// indexed as suite then clippy.
    ids: RefCell<[Option<String>; 2]>,
}

/// The index one role occupies in the two ID slots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// role === 'suite' ? 0 : 1;
/// ```
fn role_index(role: GateChildContainerRole) -> usize {
    return match role {
        GateChildContainerRole::Suite => 0,
        GateChildContainerRole::Clippy => 1,
    };
}

/// The containers of one gate run,
/// named from its evidence directory through the naming hook.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateRunContainersOf({ evidenceDirectory }): GateRunContainers
/// ```
pub fn gate_run_containers_of(
    evidence_directory: &str,
    naming: &dyn GateChildContainerNaming,
) -> GateChildRunContainers {
    let run_id: String = naming.run_id_of(evidence_directory);
    let suite_identity: GateChildContainerIdentity =
        naming.identity_of(run_id.as_str(), GateChildContainerRole::Suite);
    let clippy_identity: GateChildContainerIdentity =
        naming.identity_of(run_id.as_str(), GateChildContainerRole::Clippy);
    let suite_cid: String = join_posix(&[
        evidence_directory.to_owned(),
        GateChildContainerRole::Suite.cid_file_name(),
    ]);
    let clippy_cid: String = join_posix(&[
        evidence_directory.to_owned(),
        GateChildContainerRole::Clippy.cid_file_name(),
    ]);
    let label: String = suite_identity.label.clone();
    return GateChildRunContainers {
        run_id,
        label,
        suite: GateChildRunContainer {
            identity: suite_identity,
            cid_file: suite_cid,
        },
        clippy: GateChildRunContainer {
            identity: clippy_identity,
            cid_file: clippy_cid,
        },
        ids: RefCell::new([None, None]),
    };
}

/// Methods recording IDs and reading the manifest-facing records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// run.recorded(role)(id); run.records();
/// ```
impl GateChildRunContainers {
    /// Record one container's ID under the role whose client reported it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ids.set(role, id);
    /// ```
    pub fn record(
        &self,
        role: GateChildContainerRole,
        id: String,
    ) {
        let mut slots = self.ids.borrow_mut();
        slots[role_index(role)] = Some(id);
    }

    /// The callback one container's client reports its ID to.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// run.recorded(role)(id);
    /// ```
    pub fn recorded(
        &self,
        role: GateChildContainerRole,
    ) -> impl Fn(&str) + '_ {
        return move |id: &str| {
            self.record(role, id.to_owned());
        };
    }

    /// One container as the run's manifest records it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// recordOf(container);
    /// ```
    fn record_of(
        &self,
        container: &GateChildRunContainer,
    ) -> GateChildContainerRecord {
        let slots = self.ids.borrow();
        let id: Option<String> = slots[role_index(container.identity.role)].clone();
        return GateChildContainerRecord {
            role: container.identity.role,
            name: container.identity.name.clone(),
            label: container.identity.label.clone(),
            cid_file: container.cid_file.clone(),
            id,
        };
    }

    /// Every container of this run in suite-then-clippy order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [recordOf(suite), recordOf(clippy)];
    /// ```
    pub fn records(&self) -> Vec<GateChildContainerRecord> {
        return vec![self.record_of(&self.suite), self.record_of(&self.clippy)];
    }
}
