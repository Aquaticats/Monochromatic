//! What:
//!  The manifest of one gate run,
//!  built from the fields the run knows and written
//!  again as each container ID arrives.
//! Why:
//!  A container's ID exists only while its `--rm` container does,
//!  so the run records one as soon as its client reports it.
//!  Every ID reaches the file through the serialized manifest writer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-gate-run-manifest.ts
//! ```

/// What:
///  `std::sync::Arc` is the standard thread-safe shared-ownership pointer;
///  its sibling `Rc` does not cross threads.
/// Why:
///  The run state is shared by the caller's record calls and the writer's
///  manifest-building closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const state = { fixed, run };
/// ```
use std::sync::Arc;

/// What:
///  `GateManifestError` is the refusal of a manifest write.
/// Why:
///  The run manifest's write and record calls return the writer's error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { GateManifestError } from './native-gate-manifest.ts';
/// ```
use crate::gate_manifest::GateManifestError;
/// What:
///  `write_run_manifest` writes the record in the run builder's captured key order.
/// Why:
///  The run builder spreads fixed fields including `user` and appends `run`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // writeGateManifest called with the manifestOf object from gateRunManifestOf.
/// ```
use crate::gate_manifest::write_run_manifest;
/// What:
///  `GateFixtureRoot`,
///  `GateManifest`,
///  `GateRun` and `GateContainerRole` are the
///  manifest record types.
/// Why:
///  The run manifest builds a `GateManifest` from its fixed fields and run containers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GateManifest } from './native-gate-manifest.ts';
/// ```
use crate::gate_manifest::{
    GateContainerRole,
    GateFixtureRoot,
    GateManifest,
    GateRun,
};
/// What:
///  `GateRunContainers` holds the run ID,
///  label,
///  containers and recorded IDs.
/// Why:
///  The manifest's run field is built from those containers on every write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GateRunContainers } from './native-gate-run-containers.ts';
/// ```
use crate::gate_manifest_run_containers::GateRunContainers;
/// What:
///  `GateManifestWriter` and `gate_manifest_writer_with` are the serialized writer
///  and its injected-step constructor.
/// Why:
///  The run manifest reuses the one writer that orders writes and rebuilds a record,
///  with the run-record write step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateManifestWriterOf } from './native-gate-manifest-writer.ts';
/// ```
use crate::gate_manifest_writer::{
    GateManifestWriter,
    gate_manifest_writer_with,
};

/// What:
///  Every field one gate run's manifest is built from.
/// Why:
///  The record fixes every field except the run's current container IDs,
///  which the manifest rebuilds on each write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateRunManifestFields = {
///   evidenceDirectory: string;
///   base: string;
///   baseTag: string;
///   cachyosImage: string;
///   cachyosImageId: string;
///   image: string;
///   fixtureRoot: { path: string; mount: string };
///   limits: readonly string[];
///   clippyLimits: readonly string[];
///   run: GateRunContainers;
///   user: string;
/// };
/// ```
#[derive(Debug, Clone)]
pub struct GateRunManifestFields {
    /// What:
    ///  `evidence_directory: String` is where the manifest file is written.
    /// Why:
    ///  The writer uses it as the directory and omits it from the record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// evidenceDirectory: string;
    /// ```
    pub evidence_directory: String,
    /// What:
    ///  `base: String` is the content-addressed ID of the base image.
    /// Why:
    ///  The manifest records which base the gate image was built from.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// base: string;
    /// ```
    pub base: String,
    /// What:
    ///  `base_tag: String` is the tag of the derived base image.
    /// Why:
    ///  The manifest records the base tag beside its ID.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// baseTag: string;
    /// ```
    pub base_tag: String,
    /// What:
    ///  `cachyos_image: String` is the pulled CachyOS reference.
    /// Why:
    ///  The manifest records the host base reference.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cachyosImage: string;
    /// ```
    pub cachyos_image: String,
    /// What:
    ///  `cachyos_image_id: String` is the host's ID for that pull.
    /// Why:
    ///  The manifest records the pulled image ID.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cachyosImageId: string;
    /// ```
    pub cachyos_image_id: String,
    /// What:
    ///  `image: String` is the modeled image ID whose tests and Clippy ran.
    /// Why:
    ///  The passed record names the same image for proof matching.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// image: string;
    /// ```
    pub image: String,
    /// What:
    ///  `fixture_root: GateFixtureRoot` is the fixture path and mount options.
    /// Why:
    ///  The manifest records both as one fixture root record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fixtureRoot: { path: string; mount: string };
    /// ```
    pub fixture_root: GateFixtureRoot,
    /// What:
    ///  `limits: Vec<String>` is the suite container's argument list.
    /// Why:
    ///  The gate proof reader compares these recorded bounds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// limits: readonly string[];
    /// ```
    pub limits: Vec<String>,
    /// What:
    ///  `clippy_limits: Vec<String>` is Clippy's argument list.
    /// Why:
    ///  Clippy carries its own measured memory bound.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clippyLimits: readonly string[];
    /// ```
    pub clippy_limits: Vec<String>,
    /// What:
    ///  `run: GateRunContainers` holds the run ID,
    ///  label and current container IDs.
    /// Why:
    ///  The manifest reads the run's current records on every write.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// run: GateRunContainers;
    /// ```
    pub run: GateRunContainers,
    /// What:
    ///  `user: String` is the user and group the containers run as.
    /// Why:
    ///  The manifest records the container account.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// user: string;
    /// ```
    pub user: String,
}

/// What:
///  The fixed fields one run manifest keeps for every write.
/// Why:
///  The state sits behind an `Arc` so the writer closure and the run share it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixed = { evidenceDirectory, base, ... , user };
/// const { run } = fields;
/// ```
#[derive(Debug)]
struct GateRunManifestState {
    /// What:
    ///  `fields` holds every field the run was built from.
    /// Why:
    ///  Each write clones the fixed fields and reads the run's current records.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fields
    /// ```
    fields: GateRunManifestFields,
}

/// What:
///  Building the manifest as the run stands now.
/// Why:
///  Every write and `manifest_of` call reads the run's current container IDs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function manifestOf(): GateManifest { ... }
/// ```
impl GateRunManifestState {
    /// What:
    ///  `manifest()` builds the manifest from fixed fields and current run records.
    /// Why:
    ///  The written file must carry every container ID read before the write.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function manifestOf(): GateManifest {
    ///   return { ...fixed, run: { id: run.runId, label: run.label, containers: run.records() } };
    /// }
    /// ```
    fn manifest(&self) -> GateManifest {
        // What: `.clone()` copies each fixed field text into the manifest record;
        //  its sibling moving the field would consume the run state.
        // Why:
        //  The state stays reusable for later writes and reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // base: fields.base,
        // ```
        return GateManifest {
            evidence_directory: self.fields.evidence_directory.clone(),
            base: self.fields.base.clone(),
            base_tag: self.fields.base_tag.clone(),
            cachyos_image: self.fields.cachyos_image.clone(),
            cachyos_image_id: self.fields.cachyos_image_id.clone(),
            image: self.fields.image.clone(),
            fixture_root: self.fields.fixture_root.clone(),
            limits: self.fields.limits.clone(),
            clippy_limits: self.fields.clippy_limits.clone(),
            run: GateRun {
                id: self.fields.run.run_id.clone(),
                label: self.fields.run.label.clone(),
                containers: self.fields.run.records(),
            },
            user: self.fields.user.clone(),
        };
    }
}

/// What:
///  One gate run's manifest,
///  its writer and the callbacks that record container IDs.
/// Why:
///  A runner records each container ID under its role and writes the manifest before
///  the callback answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateRunManifest = {
///   manifestOf: () => GateManifest;
///   writeManifest: () => Promise<void>;
///   recorded: (role: GateContainerRole) => (id: string) => Promise<void>;
/// };
/// ```
pub struct GateRunManifest {
    /// What:
    ///  `state` is the shared fixed fields and run containers.
    /// Why:
    ///  The writer closure and this handle read the same current IDs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const fixed = ...; const run = fields.run;
    /// ```
    state: Arc<GateRunManifestState>,
    /// What:
    ///  `writer` orders every write step this run asks for.
    /// Why:
    ///  The suite and Clippy IDs never interleave their writes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const writeManifest = gateManifestWriterOf({ manifestOf });
    /// ```
    writer: GateManifestWriter,
}

/// What:
///  The run manifest's read,
///  write and record operations.
/// Why:
///  A gate runner asks for the current manifest and writes it as IDs arrive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await evidenceManifest.writeManifest();
/// await evidenceManifest.recorded('clippy')(id);
/// evidenceManifest.manifestOf();
/// ```
impl GateRunManifest {
    /// What:
    ///  `manifest_of()` builds the manifest as the run stands now.
    /// Why:
    ///  A caller or fixture can read the current record without writing a file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// evidenceManifest.manifestOf();
    /// ```
    pub fn manifest_of(&self) -> GateManifest {
        return self.state.manifest();
    }

    /// What:
    ///  `write_manifest()` writes the current manifest through the ordered writer.
    /// Why:
    ///  The file carries every container ID read so far before the call answers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await evidenceManifest.writeManifest();
    /// ```
    pub fn write_manifest(&self) -> Result<(), GateManifestError> {
        return self.writer.write_manifest();
    }

    /// What:
    ///  `record_container(role, id)` records one ID and writes the manifest.
    /// Why:
    ///  the container ID exists only while its container runs,
    ///  so the record lands before the client's callback answers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// run.recorded(role)(id);
    /// await writeManifest();
    /// ```
    pub fn record_container(
        &self,
        role: GateContainerRole,
        id: &str,
    ) -> Result<(), GateManifestError> {
        self.state.fields.run.record(role, id);
        return self.write_manifest();
    }

    /// What:
    ///  `recorded(role)` returns the callback one container's client reports its ID to.
    /// Why:
    ///  A client hands its ID to the role's callback and awaits the manifest write.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const callback = evidenceManifest.recorded('clippy');
    /// await callback(id);
    /// ```
    pub fn recorded(
        &self,
        role: GateContainerRole,
    ) -> impl Fn(&str) -> Result<(), GateManifestError> + '_ {
        // What: `move` closure captures the borrowed manifest and the role;
        //  its sibling a function pointer cannot capture `self`.
        // Why:
        //  Each role's client receives a callback that records into this run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return async (id) => { run.recorded(role)(id); await writeManifest(); };
        // ```
        return move |id: &str| -> Result<(), GateManifestError> {
            return self.record_container(role, id);
        };
    }
}

/// What:
///  `gate_run_manifest_of(fields)` builds one gate run's manifest handle.
/// Why:
///  The returned handle shares its state with the writer's manifest closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateRunManifestOf(fields): GateRunManifest {
///   const fixed = { ... }; const { run } = fields;
///   function manifestOf(): GateManifest { ... }
///   const writeManifest = gateManifestWriterOf({ manifestOf });
///   return { manifestOf, writeManifest, recorded };
/// }
/// ```
pub fn gate_run_manifest_of(fields: GateRunManifestFields) -> GateRunManifest {
    // What: `state` owns the fixed fields and the run containers.
    // Why:
    //  The writer closure and the returned handle both read this one state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixed = { ...fields };
    // ```
    let state: Arc<GateRunManifestState> = Arc::new(GateRunManifestState {
        fields,
    });
    // What: `manifest_state` is the second shared handle for the writer closure.
    // Why:
    //  The closure must own its handle while the returned struct keeps the first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const manifestState = state;
    // ```
    let manifest_state: Arc<GateRunManifestState> = Arc::clone(&state);
    // What: `writer` is the ordered writer whose step rebuilds the manifest.
    // Why:
    //  Each write builds the record after the lock is held so late IDs appear,
    //  and writes the run builder's captured key order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const writeManifest = gateManifestWriterOf({ manifestOf, write });
    // ```
    let writer: GateManifestWriter = gate_manifest_writer_with(
        move || {
            return manifest_state.manifest();
        },
        |manifest| {
            return write_run_manifest(&manifest);
        },
    );
    return GateRunManifest {
        state,
        writer,
    };
}
