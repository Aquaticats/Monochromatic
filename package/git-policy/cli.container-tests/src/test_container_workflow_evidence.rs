//! What:
//!  Creating one gate run's evidence directory and writing its manifest and passed records.
//! Why:
//!  The manifest carries the image ID,
//!  limits and both container IDs,
//!  and is rewritten when each ID arrives and when the run ends;
//!  the passed record is written only after both checks exit zero.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // mkdir(evidenceRoot) -> mkdtemp('native-') -> writeManifest -> passed.json
//! ```

/// Import filesystem creation for the evidence root and passed file.
use std::fs;
/// Import path types for evidence paths.
use std::path::Path;

/// Import the fixture root constants and record records.
use crate::gate_manifest::GateFixtureRoot;
/// Import the prefix a printed evidence path line carries.
///
/// What:
///     `GATE_EVIDENCE_LINE_PREFIX` is the text that opens each printed evidence line;
///     its sibling a bare path would leave a reader guessing what the line names.
/// Why:
///     the workflow's logged evidence line is matched by this prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GATE_EVIDENCE_LINE_PREFIX } from './gate-manifest-evidence-directory.ts';
/// ```
use crate::gate_manifest_evidence_directory::GATE_EVIDENCE_LINE_PREFIX;
/// Import the fixture root record and its mount options reader.
///
/// What:
///     `gate_fixture_root` answers the fixture root the gate's manifest names,
///     and `gate_fixture_root_mount_options` reads the mount options of that root;
///     their sibling a literal path would miss the repository's own root record.
/// Why:
///     the evidence line names the fixture root the run's containers mount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateFixtureRoot, gateFixtureRootMountOptions } from './gate-manifest-fixture-root.ts';
/// ```
use crate::gate_manifest_fixture_root::{
    gate_fixture_root,
    gate_fixture_root_mount_options,
};
/// Import the manifest run container records and run manifest builder.
use crate::gate_manifest_run_containers::GateRunContainers;
/// Import the run manifest,
/// its fields and the builder from them.
///
/// What:
///     `GateRunManifest` is one gate run's manifest and its writer,
///     `GateRunManifestFields` the fields it is built from,
///     and `gate_run_manifest_of` the builder from those fields;
///     their sibling hand-building the manifest here would drift from the shared writer.
/// Why:
///     the workflow records its container IDs and evidence path in this manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateRunManifestOf, type GateRunManifest, type GateRunManifestFields } from './gate-manifest-run-manifest.ts';
/// ```
use crate::gate_manifest_run_manifest::{
    GateRunManifest,
    GateRunManifestFields,
    gate_run_manifest_of,
};
/// Import the passed record shape.
use crate::gate_proof_records::gate_passed_record;
/// Import the base image outcome record.
use crate::gate_checks_test_base_image::TestBase;
/// Import the workflow refusal type.
use crate::test_container_workflow_error::TestContainerWorkflowError;

/// The user and group every gate container runs as.
pub const TEST_CONTAINER_WORKFLOW_USER: &str = "1000:1000";
/// The prefix one run's evidence directory carries.
const EVIDENCE_DIRECTORY_PREFIX: &str = "native-";

/// Create one unique evidence directory under the root and keep it.
///
/// What:
///  creates the evidence root recursively,
///  makes one `native-` child with `tempfile`,
///  and keeps it past the guard so a person can inspect the evidence.
/// Why:
///  The evidence directory outlives the run whether the gate passed or refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(evidenceRoot, { recursive: true });
/// const evidence = await mkdtemp(join(evidenceRoot, 'native-'));
/// ```
pub fn create_test_container_workflow_evidence(
    evidence_root: &Path,
) -> Result<String, TestContainerWorkflowError> {
    if let Err(error) = fs::create_dir_all(evidence_root) {
        return Err(TestContainerWorkflowError::Io {
            message: error.to_string(),
        });
    }
    let directory = match tempfile::Builder::new()
        .prefix(EVIDENCE_DIRECTORY_PREFIX)
        .tempdir_in(evidence_root)
    {
        Ok(created) => created,
        Err(error) => {
            return Err(TestContainerWorkflowError::Io {
                message: error.to_string(),
            });
        }
    };
    let kept = directory.keep();
    return Ok(kept.to_string_lossy().into_owned());
}

/// What:
///  The run manifest inputs the workflow has after building the test image.
/// Why:
///  One record joins the base identity,
///  image ID,
///  bounds and manifest run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ManifestInput = { evidence; base; image; limits; clippyLimits; run };
/// ```
pub struct TestContainerWorkflowManifestInput<'a> {
    /// Evidence directory receiving `manifest.json`.
    pub evidence_directory: &'a str,
    /// Derived base image descriptor.
    pub base: &'a TestBase,
    /// Content-addressed ID of the tested image.
    pub image: &'a str,
    /// Suite container bounds.
    pub limits: &'a [String],
    /// Clippy container bounds.
    pub clippy_limits: &'a [String],
    /// The run whose container IDs are recorded through this manifest.
    pub run: GateRunContainers,
}

/// Build one run manifest from the workflow fields.
///
/// What:
///  fills the fixed fixture root,
///  user and base fields around the caller's run containers through the existing manifest builder.
/// Why:
///  Manifest writes keep the captured key order and record IDs as they arrive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeManifest(input): GateRunManifest {
///   return gateRunManifestOf({ ...input, fixtureRoot: { path: gateFixtureRoot, mount: gateFixtureRootMountOptions }, user: '1000:1000' });
/// }
/// ```
pub fn make_test_container_workflow_manifest(
    input: TestContainerWorkflowManifestInput<'_>,
) -> GateRunManifest {
    let fields = GateRunManifestFields {
        evidence_directory: input.evidence_directory.to_string(),
        base: input.base.id.clone(),
        base_tag: input.base.tag.clone(),
        cachyos_image: input.base.cachyos_image.clone(),
        cachyos_image_id: input.base.cachyos_image_id.clone(),
        image: input.image.to_string(),
        fixture_root: GateFixtureRoot {
            path: gate_fixture_root(),
            mount: gate_fixture_root_mount_options(),
        },
        limits: input.limits.to_vec(),
        clippy_limits: input.clippy_limits.to_vec(),
        run: input.run,
        user: TEST_CONTAINER_WORKFLOW_USER.to_string(),
    };
    return gate_run_manifest_of(fields);
}

/// Write the manifest once and map its refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await evidenceManifest.writeManifest();
/// ```
pub fn write_test_container_workflow_manifest(
    manifest: &GateRunManifest,
) -> Result<(), TestContainerWorkflowError> {
    match manifest.write_manifest() {
        Ok(()) => return Ok(()),
        Err(error) => {
            return Err(TestContainerWorkflowError::Manifest(error));
        }
    };
}

/// Build the evidence line the run prints after its first manifest write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `Native wrapper verification evidence: ${evidence}`
/// ```
pub fn evidence_line(evidence_directory: &str) -> String {
    return format!("{GATE_EVIDENCE_LINE_PREFIX}{evidence_directory}");
}

/// Write `passed.json` beside the manifest after both checks passed.
///
/// What:
///  serializes `gate_passed_record(image)` compactly and appends the trailing newline the TypeScript template adds.
/// Why:
///  The mutation campaign accepts this record only with the tested image ID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(join(evidence, 'passed.json'), `${JSON.stringify(gatePassedRecord(image))}\n`);
/// ```
pub fn write_test_container_workflow_passed(
    evidence_directory: &str,
    image: &str,
) -> Result<(), TestContainerWorkflowError> {
    let record = gate_passed_record(image);
    let serialized: String = match serde_json::to_string(&record) {
        Ok(text) => text,
        Err(error) => {
            return Err(TestContainerWorkflowError::Io {
                message: error.to_string(),
            });
        }
    };
    let path = Path::new(evidence_directory).join("passed.json");
    if let Err(error) = fs::write(path.as_path(), format!("{serialized}\n").as_bytes()) {
        return Err(TestContainerWorkflowError::Io {
            message: error.to_string(),
        });
    }
    return Ok(());
}
