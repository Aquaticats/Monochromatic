//! What:
//!  The manifest one gate run leaves in its evidence directory,
//!  and the atomic partial-file write that publishes it.
//! Why:
//!  A reader sees the manifest as it stood before or after one write and never a half-written file,
//!  because the writer writes `manifest.json.partial` and renames it into place.
//!  The record omits the evidence directory that holds it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-gate-manifest.ts
//! ```

/// What:
///  `std::fmt` is Rust's formatting module,
///  with `Formatter` as the destination a `Display` implementation writes into.
/// Why:
///  The manifest write error prints the underlying JSON or operating-system failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error);
/// ```
use std::fmt;
/// What:
///  `std::fs` is the standard library's synchronous file-system module.
/// Why:
///  The writer writes the partial manifest and renames it with the same steps the
///  TypeScript `writeFile` and `rename` calls take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rename, writeFile } from 'node:fs/promises';
/// ```
use std::fs;
/// What:
///  `std::path::Path` is Rust's borrowed file-system path type;
///  its sibling `PathBuf` owns its buffer.
/// Why:
///  The writer joins the manifest and partial names onto the evidence directory without taking ownership of that text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::Path;

/// What:
///  `Serialize` is the derive macro used above a struct whose fields become a JSON object in declaration order;
///  its sibling `Deserialize` would read a record.
/// Why:
///  The manifest key order is fixed by the captured fixture bytes,
///  so a struct with `camelCase` renames keeps that order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(recorded, null, 2)
/// ```
use serde::Serialize;
/// What:
///  `SerializeMap` and `Serializer` are serde's interfaces for writing an object field by field in chosen order;
///  their sibling derive `Serialize` fixes the order by struct fields.
/// Why:
///  Two captured writers put the `run` and `user` fields in different orders,
///  so one serializer writes the object with the chosen order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // object literal key insertion order decides JSON.stringify order.
/// ```
use serde::ser::{
    SerializeMap,
    Serializer,
};

/// What:
///  `GateManifestIoError` wraps an operating-system error with Node error name and code readers.
/// Why:
///  Write and rename failures report the same name and code the fixtures captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { GateManifestIoError } from './gate-manifest-io-error.ts';
/// ```
use crate::gate_manifest_io_error::GateManifestIoError;

/// What:
///  The one container role a gate run names,
///  either the whole suite or Clippy.
/// Why:
///  The role is part of a container's name and chooses its ID file and record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateContainerRole = 'suite' | 'clippy';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum GateContainerRole {
    /// What:
    ///  `Suite` runs the whole wrapper test suite.
    /// Why:
    ///  Its container record and CID file carry the role name `suite`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'suite'
    /// ```
    Suite,
    /// What:
    ///  `Clippy` runs the Clippy step beside the suite.
    /// Why:
    ///  Its container record and CID file carry the role name `clippy`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'clippy'
    /// ```
    Clippy,
}

/// What:
///  The lowercase role text used in container names and CID file names.
/// Why:
///  Names,
///  labels and file names all spell the role exactly as TypeScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// role // 'suite' | 'clippy'
/// ```
impl GateContainerRole {
    /// What:
    ///  `as_str()` returns `"suite"` or `"clippy"`.
    /// Why:
    ///  Formatting a container name or CID file needs the role's own text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// String(role);
    /// ```
    pub fn as_str(&self) -> &'static str {
        // What: `match self` selects the text of the role variant.
        // Why:  Each role has one fixed spelling shared by every name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this === 'suite' ? 'suite' : 'clippy';
        // ```
        return match self {
            Self::Suite => "suite",
            Self::Clippy => "clippy",
        };
    }
}

/// What:
///  The path and mount options of the tmpfs the suite's containers mount.
/// Why:
///  The mount and path are recorded together so a reader can tell what the run used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateFixtureRoot = { readonly path: string; readonly mount: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GateFixtureRoot {
    /// What:
    ///  `path: String` is the absolute path inside the container;
    ///  its sibling `&str` would borrow a caller's value.
    /// Why:
    ///  The manifest owns its recorded values past the write call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly path: string;
    /// ```
    pub path: String,
    /// What:
    ///  `mount: String` is the tmpfs mount options text;
    ///  its sibling `&str` would not own the text.
    /// Why:
    ///  The manifest records the options exactly as `podman run --tmpfs` took them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly mount: string;
    /// ```
    pub mount: String,
}

/// What:
///  One container record inside a manifest's `run.containers` list.
/// Why:
///  The typed field order keeps the captured JSON key order,
///  with `id` present only after the run read one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { role: string; name: string; label: string; cidFile: string; id?: string }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GateContainerRecord {
    /// What:
    ///  `role` is the check this container runs.
    /// Why:
    ///  The manifest reader tells the suite and Clippy records apart by role.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// role: GateContainerRole;
    /// ```
    pub role: GateContainerRole,
    /// What:
    ///  `name: String` is the podman `--name` value;
    ///  its sibling `&str` would borrow a temporary name.
    /// Why:
    ///  A person stops one container by this name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// name: string;
    /// ```
    pub name: String,
    /// What:
    ///  `label: String` is the `key=value` run label;
    ///  its sibling `&str` would not own the label.
    /// Why:
    ///  A `podman ps --filter label=...` query lists this run's containers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// label: string;
    /// ```
    pub label: String,
    /// What:
    ///  `cid_file: String` is the evidence file holding the container ID;
    ///  its sibling `&str` would borrow the path text.
    /// Why:
    ///  The manifest names where a client writes the ID while the container runs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cidFile: string;
    /// ```
    #[serde(rename = "cidFile")]
    pub cid_file: String,
    /// What:
    ///  `id: Option<String>` is the container ID when the run read one;
    ///  its sibling `String` would always write an ID.
    /// Why:
    ///  The record omits `id` before the client writes the ID file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// id?: string;
    /// ```
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

/// What:
///  The run id,
///  label and container records a manifest carries.
/// Why:
///  The manifest lets a person prove which containers belong to one gate run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateRun = {
///   readonly id: string;
///   readonly label: string;
///   readonly containers: readonly Readonly<Record<string, string>>[];
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GateRun {
    /// What:
    ///  `id: String` is the run's evidence-directory name;
    ///  its sibling `&str` would borrow that text.
    /// Why:
    ///  The ID names one run among several running on the host.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// id: string;
    /// ```
    pub id: String,
    /// What:
    ///  `label: String` is the run label every container carries;
    ///  its sibling `&str` would not own the text.
    /// Why:
    ///  The label filters one run's containers in podman.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// label: string;
    /// ```
    pub label: String,
    /// What:
    ///  `containers: Vec<GateContainerRecord>` is the ordered container list;
    ///  its sibling `&[GateContainerRecord]` would borrow the records.
    /// Why:
    ///  The manifest owns the records it serializes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// containers: readonly Record<string, string>[];
    /// ```
    pub containers: Vec<GateContainerRecord>,
}

/// What:
///  Everything one gate's manifest records,
///  as the run observed it.
/// Why:
///  The writer serializes every field but the evidence directory itself,
///  in the captured TypeScript key order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateManifest = {
///   evidenceDirectory: string;
///   base: string;
///   baseTag: string;
///   cachyosImage: string;
///   cachyosImageId: string;
///   image: string;
///   fixtureRoot: { path: string; mount: string };
///   limits: readonly string[];
///   clippyLimits: readonly string[];
///   run: { id: string; label: string; containers: readonly Record<string, string>[] };
///   user: string;
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GateManifest {
    /// What:
    ///  `evidence_directory: String` is where the manifest file is written;
    ///  its sibling `&str` would borrow a caller's path.
    /// Why:
    ///  The directory is not a field of the file and is skipped by the serializer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const { evidenceDirectory, ...recorded } = manifest;
    /// ```
    #[serde(skip_serializing)]
    pub evidence_directory: String,
    /// What:
    ///  `base: String` is the content-addressed ID of the base image;
    ///  its sibling `&str` would not own the record.
    /// Why:
    ///  A rebuilt base gives another ID and must not share this evidence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// base: string;
    /// ```
    pub base: String,
    /// What:
    ///  `base_tag: String` is the tag of the derived base image;
    ///  its sibling `&str` would borrow the tag.
    /// Why:
    ///  The tag names the image the gate image was built from.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// baseTag: string;
    /// ```
    pub base_tag: String,
    /// What:
    ///  `cachyos_image: String` is the pulled CachyOS reference;
    ///  its sibling `&str` would not own the reference.
    /// Why:
    ///  The record states which base host image the pull named.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cachyosImage: string;
    /// ```
    pub cachyos_image: String,
    /// What:
    ///  `cachyos_image_id: String` is the host's ID for that pull;
    ///  its sibling `&str` would borrow the ID.
    /// Why:
    ///  The ID proves which bytes the pull produced.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cachyosImageId: string;
    /// ```
    pub cachyos_image_id: String,
    /// What:
    ///  `image: String` is the modeled image ID whose tests and Clippy ran;
    ///  its sibling `&str` would not own the ID.
    /// Why:
    ///  The passed record names the same image for proof matching.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// image: string;
    /// ```
    pub image: String,
    /// What:
    ///  `fixture_root: GateFixtureRoot` holds the path and tmpfs options;
    ///  its sibling a pair of strings would lose the field names.
    /// Why:
    ///  Both values belong together in the manifest record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fixtureRoot: { path: string; mount: string };
    /// ```
    pub fixture_root: GateFixtureRoot,
    /// What:
    ///  `limits: Vec<String>` is the suite container's argument list;
    ///  its sibling `&[String]` would borrow the list.
    /// Why:
    ///  The gate proof reader compares these recorded bounds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// limits: readonly string[];
    /// ```
    pub limits: Vec<String>,
    /// What:
    ///  `clippy_limits: Vec<String>` is Clippy's argument list;
    ///  its sibling `&[String]` would borrow the list.
    /// Why:
    ///  Clippy has its own measured memory bound beside the suite's.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clippyLimits: readonly string[];
    /// ```
    pub clippy_limits: Vec<String>,
    /// What:
    ///  `run: GateRun` is the run ID,
    ///  label and container records;
    ///  its sibling three loose fields would lose their grouping.
    /// Why:
    ///  The run identifies every container one gate started.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// run: { id: string; label: string; containers: readonly Record<string, string>[] };
    /// ```
    pub run: GateRun,
    /// What:
    ///  `user: String` is the user and group the containers run as;
    ///  its sibling `&str` would not own the text.
    /// Why:
    ///  The manifest records the container account beside its limits.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// user: string;
    /// ```
    pub user: String,
}

/// What:
///  The failures `writeGateManifest` can report.
/// Why:
///  JSON serialization and the two file-system steps are separate branches whose causes callers can inspect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateManifestError =
///   | { kind: 'serialize'; error: Error }
///   | { kind: 'write'; error: NodeJS.ErrnoException }
///   | { kind: 'rename'; error: NodeJS.ErrnoException };
/// ```
#[derive(Debug)]
pub enum GateManifestError {
    /// What:
    ///  `Serialize` wraps a JSON serialization failure.
    /// Why:
    ///  The writer never panics on an unrenderable record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'serialize', error }
    /// ```
    Serialize(
        /// The JSON writer failure that kept the manifest from being rendered as text.
        serde_json::Error,
    ),
    /// What:
    ///  `Write` wraps a failed partial-file write.
    /// Why:
    ///  A missing or wrong-shaped evidence directory refuses before the rename.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'write', error }
    /// ```
    Write(
        /// The failed write of the temporary partial manifest file.
        GateManifestIoError,
    ),
    /// What:
    ///  `Rename` wraps a failed partial-to-manifest rename.
    /// Why:
    ///  A manifest target that is a directory leaves the partial file behind.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'rename', error }
    /// ```
    Rename(
        /// The failed rename of the partial file onto the manifest path.
        GateManifestIoError,
    ),
}

/// What:
///  Accessors for the manifest write error's name,
///  code and message.
/// Why:
///  Fixtures compare the Node error name and code,
///  and a writer test reads the injected error message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name; error.code; error.message;
/// ```
impl GateManifestError {
    /// What:
    ///  `name()` returns `"Error"` for both file-system failures and `"SyntaxError"`
    ///  for serialization.
    /// Why:
    ///  The captured refused writes observe the Node `Error` name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        // What: `match self` selects the error class name.
        // Why:  File-system errors are `Error` and a JSON failure is a syntax failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.kind === 'serialize' ? 'SyntaxError' : 'Error';
        // ```
        return match self {
            Self::Serialize(_) => "SyntaxError",
            Self::Write(inner) | Self::Rename(inner) => inner.name(),
        };
    }

    /// What:
    ///  `code()` returns the Node error code for a file-system failure.
    /// Why:
    ///  The fixtures record `ENOENT`,
    ///  `ENOTDIR` and `EISDIR` for refused writes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.code;
    /// ```
    pub fn code(&self) -> Option<&'static str> {
        // What: `match self` reads the code only from the operating-system variants.
        // Why:  A serialization failure has no Node file-system code.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.kind === 'serialize' ? undefined : this.error.code;
        // ```
        return match self {
            Self::Serialize(_) => None,
            Self::Write(inner) | Self::Rename(inner) => inner.code(),
        };
    }

    /// What:
    ///  `message()` returns the underlying error text.
    /// Why:
    ///  An injected writer failure compares its fixed message in the fixture test.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> String {
        // What: `match self` formats each variant's own inner error.
        // Why:  The JSON parser and operating system each own their wording.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return String(this.error);
        // ```
        return match self {
            Self::Serialize(inner) => inner.to_string(),
            Self::Write(inner) | Self::Rename(inner) => inner.message(),
        };
    }
}

/// What:
///  `Display for GateManifestError` writes the underlying failure message.
/// Why:
///  Callers report the error through the standard display form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// formatter.write(this.error.message);
/// ```
impl fmt::Display for GateManifestError {
    /// What:
    ///  Writes the selected variant's message.
    /// Why:
    ///  Formatting the error includes the JSON parser or operating-system text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// formatter.write(this.message());
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What: `match self` formats each variant's error.
        // Why:  Each inner error already prints its own sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // formatter.write(this.message);
        // ```
        return match self {
            Self::Serialize(inner) => write!(formatter, "{inner}"),
            Self::Write(inner) | Self::Rename(inner) => write!(formatter, "{inner}"),
        };
    }
}

/// What:
///  Marks `GateManifestError` as a standard error value.
/// Why:
///  Callers propagate it through `Result` with `?`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Error subclass already carries the prototype.
/// ```
impl std::error::Error for GateManifestError {
    /// What:
    ///  Lends the underlying error as the source.
    /// Why:
    ///  Error reporting can reach the underlying cause.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.cause
    /// ```
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        // What: `match self` returns a source where one exists.
        // Why:  Serialization exposes its serde error and file variants expose the wrapper.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.error;
        // ```
        return match self {
            Self::Serialize(inner) => Some(inner),
            Self::Write(inner) | Self::Rename(inner) => Some(inner),
        };
    }
}

/// What:
///  Which of `run` and `user` is written first in a manifest object.
/// Why:
///  The standalone writer keeps the record order with `run` before `user`,
///  while the run manifest builder spreads its fixed fields and appends `run`
///  after `user`,
///  as the captured proof fixtures record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ManifestFieldOrder = 'run-before-user' | 'user-before-run';
/// ```
#[derive(Debug, Clone, Copy)]
enum ManifestFieldOrder {
    /// What:
    ///  `RunBeforeUser` writes `run` then `user`.
    /// Why:
    ///  The standalone writer record has that captured key order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { ...manifest, run, user }
    /// ```
    RunBeforeUser,
    /// What:
    ///  `UserBeforeRun` writes `user` then `run`.
    /// Why:
    ///  The run manifest builder spreads fixed fields including `user` then adds `run`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { ...fixed, run }
    /// ```
    UserBeforeRun,
}

/// What:
///  `OrderedManifest` serializes a manifest with one chosen order of `run` and `user`.
/// Why:
///  The two captured writers differ only in those two adjacent keys,
///  and this wrapper keeps every other field in the shared order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serializeManifest(manifest, order): string
/// ```
struct OrderedManifest<'manifest> {
    /// What:
    ///  `manifest` borrows the record being written;
    ///  its sibling an owned `GateManifest` would copy the whole record.
    /// Why:
    ///  The wrapper only reorders keys while serializing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// manifest
    /// ```
    manifest: &'manifest GateManifest,
    /// What:
    ///  `order` chooses whether `run` or `user` comes first.
    /// Why:
    ///  One writer call site fixes each captured artifact order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// order
    /// ```
    order: ManifestFieldOrder,
}

/// What:
///  `Serialize for OrderedManifest` writes the manifest object field by field.
/// Why:
///  Serde writes map entries in call order,
///  so the two captured key orders both come from one field list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.stringify of an object writes its keys in insertion order.
/// ```
impl Serialize for OrderedManifest<'_> {
    /// What:
    ///  Writes the manifest map with the chosen last two keys.
    /// Why:
    ///  The pretty JSON layout then matches the captured text byte for byte.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// serializer.serializeMap(...)
    /// ```
    fn serialize<S>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        // What: `map` is the serde map writer for this object.
        // Why:
        //  It accepts entries in the exact key order the fixtures record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const map = serializer.serializeMap(10);
        // ```
        let mut map = serializer.serialize_map(Some(10))?;
        map.serialize_entry("base", &self.manifest.base)?;
        map.serialize_entry("baseTag", &self.manifest.base_tag)?;
        map.serialize_entry("cachyosImage", &self.manifest.cachyos_image)?;
        map.serialize_entry("cachyosImageId", &self.manifest.cachyos_image_id)?;
        map.serialize_entry("image", &self.manifest.image)?;
        map.serialize_entry("fixtureRoot", &self.manifest.fixture_root)?;
        map.serialize_entry("limits", &self.manifest.limits)?;
        map.serialize_entry("clippyLimits", &self.manifest.clippy_limits)?;
        // What: Match the chosen order of `run` and `user`.
        // Why:
        //  The standalone writer and the run manifest builder captured opposite orders.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (order === 'run-before-user') { map.set('run', ...); map.set('user', ...); }
        // else { map.set('user', ...); map.set('run', ...); }
        // ```
        match self.order {
            ManifestFieldOrder::RunBeforeUser => {
                map.serialize_entry("run", &self.manifest.run)?;
                map.serialize_entry("user", &self.manifest.user)?;
            }
            ManifestFieldOrder::UserBeforeRun => {
                map.serialize_entry("user", &self.manifest.user)?;
                map.serialize_entry("run", &self.manifest.run)?;
            }
        }
        return map.end();
    }
}

/// What:
///  `write_gate_manifest_in_order(manifest, order)` writes one manifest atomically.
/// Why:
///  The standalone writer and the run manifest builder share the partial-file write
///  and rename while keeping their captured key orders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeManifestInOrder(manifest, order): Promise<void> {
///   const partial = join(manifest.evidenceDirectory, 'manifest.json.partial');
///   await writeFile(partial, `${JSON.stringify(recorded, null, 2)}\n`);
///   await rename(partial, join(manifest.evidenceDirectory, 'manifest.json'));
/// }
/// ```
fn write_gate_manifest_in_order(
    manifest: &GateManifest,
    order: ManifestFieldOrder,
) -> Result<(), GateManifestError> {
    // What: `ordered` wraps the record with the chosen last-key order.
    // Why:
    //  Serde writes the wrapper's map entries in its own order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ordered = new OrderedManifest(manifest, order);
    // ```
    let ordered = OrderedManifest {
        manifest,
        order,
    };
    // What: `mut text` is the formatted manifest text.
    // Why:  The serializer returns the body and a trailing newline is appended after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = JSON.stringify(recorded, null, 2);
    // ```
    let mut text: String = match serde_json::to_string_pretty(&ordered) {
        Ok(formatted) => formatted,
        Err(serialize_error) => {
            return Err(GateManifestError::Serialize(serialize_error));
        }
    };
    text.push('\n');
    // What: `directory` borrows the evidence directory path.
    // Why:  Both the partial and final manifest paths are joined below it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = manifest.evidenceDirectory;
    // ```
    let directory: &Path = Path::new(manifest.evidence_directory.as_str());
    // What: `partial` is the path the complete JSON is written to first.
    // Why:  The rename publishes it only after the write finished.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const partial = join(evidenceDirectory, 'manifest.json.partial');
    // ```
    let partial = directory.join("manifest.json.partial");
    if let Err(write_error) = fs::write(&partial, text.as_bytes()) {
        return Err(GateManifestError::Write(GateManifestIoError::new(
            write_error,
        )));
    }
    // What: `target` is the final manifest path.
    // Why:  The rename replaces it in one step so readers never see partial bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = join(evidenceDirectory, 'manifest.json');
    // ```
    let target = directory.join("manifest.json");
    if let Err(rename_error) = fs::rename(&partial, &target) {
        return Err(GateManifestError::Rename(GateManifestIoError::new(
            rename_error,
        )));
    }
    return Ok(());
}

/// What:
///  `write_gate_manifest(manifest)` writes one manifest atomically into its evidence directory.
/// Why:
///  A reader sees either the previous manifest or the new one,
///  and the written bytes match TypeScript's two-space JSON with a trailing newline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeGateManifest(manifest: GateManifest): Promise<void> {
///   const { evidenceDirectory, ...recorded } = manifest;
///   const partial = join(evidenceDirectory, 'manifest.json.partial');
///   await writeFile(partial, `${JSON.stringify(recorded, null, 2)}\n`);
///   await rename(partial, join(evidenceDirectory, 'manifest.json'));
/// }
/// ```
pub fn write_gate_manifest(manifest: &GateManifest) -> Result<(), GateManifestError> {
    return write_gate_manifest_in_order(manifest, ManifestFieldOrder::RunBeforeUser);
}

/// What:
///  `write_run_manifest(manifest)` writes the run manifest builder's record atomically.
/// Why:
///  The TypeScript run builder appends `run` after the fixed fields including `user`,
///  and the captured proof fixture holds that key order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // gateRunManifestOf writes the object from { ...fixed, run }.
/// ```
pub(crate) fn write_run_manifest(manifest: &GateManifest) -> Result<(), GateManifestError> {
    return write_gate_manifest_in_order(manifest, ManifestFieldOrder::UserBeforeRun);
}
