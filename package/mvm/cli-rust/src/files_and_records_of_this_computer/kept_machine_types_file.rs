//! What:
//!     Reads the kept machine-types list a backend keeps on disk for a day:
//!     the file named by the digest of its key,
//!     the zones it holds and whether one zone's answer is young enough.
//! Why:
//!     `sizes` answers from that file without starting Node,
//!     and later backends read their kept machine types through the same module.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/kept-answer-file.ts and a backend's kept-machine-types-file.ts
//! ```

/// Import the filesystem and path calls that read one kept file and name it.
/// What:
///     `std::fs::read` reads a file's whole bytes and `Path`/`PathBuf` borrow and own paths.
///     Their siblings are `fs::read_to_string`,
/// which refuses bytes outside UTF-8,
/// and `String`,
/// which cannot join path segments.
/// Why:
///     Node's `readFile(path, 'utf8')` replaces invalid bytes and returns no answer when the file is absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile } from 'node:fs/promises';
/// import { join } from 'node:path';
/// ```
use std::{
    collections::BTreeMap,
    fs,
    path::{
        Path,
        PathBuf,
    },
};

/// Import `serde_json::Value`,
/// the parsed JSON tree the kept file is read into.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed struct deriving `Deserialize`,
///which refuses an unknown field shape with its own error.
/// Why:
///     Today's reader checks each field by hand and throws away a file holding one bad zone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Import the SHA-256 digest that names one kept file.
/// What:
///     `Sha256` is a stateful digest and `Digest` is the trait giving `new`,
///`update` and `finalize`.
///     Their sibling is `std::hash::Hash`,
///which is not stable between runs and so cannot name a file read tomorrow.
/// Why:
///     Today's file name is the hex digest of the key,
/// so no project id stands in clear.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use sha2::{
    Digest,
    Sha256,
};

/// Import the shared RFC 3339 moment reader.
/// What:
///     `parse_moment` parses one timestamp text into milliseconds since 1970.
///     Its sibling `format_iso_millis` writes moments back as text.
/// Why:
///     The kept file's read time is compared with the current moment in milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.parse(text).
/// ```
use crate::files_and_records_of_this_computer::spot_machine_log::parse_moment;

/// Longest a zone's kept answer is used,
/// in milliseconds:
/// one day.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEPT_MACHINE_TYPES_MAX_AGE_MS = 86_400_000;
/// ```
pub(crate) const KEPT_ANSWER_MAX_AGE_MS: i64 = 86_400_000;

/// One machine type read out of a kept list.
/// What:
///     `KeptMachineType` holds the type's name,
/// the accelerator types built into it,
/// its architecture when the list named one,
/// its vCPUs and GiB of memory,
/// and the zone and region it is offered in.
///     Its sibling is a record whose fields are not whole,
///which the reader skips by throwing the whole file away.
/// Why:
///     A `sizes` listing filters and prices these fields without asking the provider again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GcloudMachineType = { name: string; accelerators: string[]; architecture?: string; vcpus: number; memoryGiB: number; zone: string; region: string };
/// ```
pub(crate) struct KeptMachineType {
    /// Machine type name.
    pub(crate) name: String,
    /// Accelerator types built into the machine itself,
    /// empty when it carries none.
    pub(crate) accelerators: Vec<String>,
    /// Architecture the provider reported,
    /// absent when the list omitted it.
    pub(crate) architecture: Option<String>,
    /// Virtual CPUs the type has.
    pub(crate) vcpus: f64,
    /// Memory the type has,
    /// in gibibytes.
    pub(crate) memory_gib: f64,
    /// Zone the listing offered the type in.
    pub(crate) zone: String,
    /// Region the zone belongs to.
    pub(crate) region: String,
}

/// One zone's kept answer:
/// when it was read and which types it offered.
/// What:
///     `KeptZone` holds the original `readAt` text,
/// its parsed milliseconds when readable,
/// and the types the zone offered.
///     Its sibling is a zone record that failed a field check,
///which makes the whole file read as holding nothing.
/// Why:
///     The listing prints the original time text and judges its age in milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeptZone = { readAt: string; types: readonly GcloudMachineType[] };
/// ```
pub(crate) struct KeptZone {
    /// The `readAt` text as the writer wrote it.
    pub(crate) read_at: String,
    /// The same moment in milliseconds,
    /// absent when the text is not a moment.
    pub(crate) read_at_ms: Option<i64>,
    /// Types offered in this zone.
    pub(crate) types: Vec<KeptMachineType>,
}

/// Build the file path one key's kept answer is named by.
/// What:
///     `fn kept_answer_path(dir: &Path, key: &str, shape: u32, stem: &str) -> PathBuf` hashes the key with SHA-256
///     and joins `<stem><hex>.shape-<shape>.json` onto the folder.
///     Its sibling is the reading of that file,
/// which takes the path this builds.
/// Why:
///     No project id or account is written into the file name,
/// and a file is told apart by its stem and the shape of what it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keptAnswerPath({ dir, key, shape, stem = '' }) {
///   return join(dir, `${stem}${createHash('sha256').update(key).digest('hex')}.shape-${shape}.json`);
/// }
/// ```
pub(crate) fn kept_answer_path(
    dir: &Path,
    key: &str,
    shape: u32,
    stem: &str,
) -> PathBuf {
    // What: `Sha256::new()` starts a digest over the key's bytes.
    // Why:  the digest is the whole file name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hash = createHash('sha256').update(key);
    // ```
    let mut digest = Sha256::new();
    digest.update(key.as_bytes());
    // What: `.finalize()` returns the 32 digest bytes.
    // Why:  they are written as hex text.
    //
    // In TS you'd write (pseudocode):
    // const bytes = hash.digest();
    let bytes = digest.finalize();
    // What: `String::with_capacity(64)` leaves room for two hex digits per byte.
    // Why:  every byte becomes two characters.
    //
    // In TS you'd write (pseudocode):
    // let hex = '';
    let mut hex: String = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        // What: `format!("{byte:02x}")` writes one byte as two lowercase hex digits.
        // Why:  Node's `digest('hex')` does the same.
        //
        // In TS you'd write (pseudocode):
        // hex += byte.toString(16).padStart(2, '0');
        hex.push_str(format!("{byte:02x}").as_str());
    }
    return dir.join(format!("{stem}{hex}.shape-{shape}.json"));
}

/// Read the zones one kept machine-types file holds.
/// What:
///     `fn read_kept_zones(path: &Path) -> Option<BTreeMap<String, KeptZone>>` reads and parses the file,
///     takes each zone whose record and every type are whole,
///     and answers none when the file is missing,
///     unreadable,
///     not JSON or holds any record that fails a field check.
///     Its sibling is the per-zone freshness check.
/// Why:
///     Today's reader throws the whole file away on one bad record and asks the provider again,
/// so this reader hands the call over instead of answering from part of a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readKeptZones(path: string): Promise<Map<string, KeptZone> | undefined> { ... }
/// ```
pub(crate) fn read_kept_zones(path: &Path) -> Option<BTreeMap<String, KeptZone>> {
    // What: `fs::read` gives the file's bytes, or an error when it is absent or unreadable.
    // Why:  today's reader treats any read failure as holding no zone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let bytes;
    // try { bytes = await readFile(path); } catch { return undefined; }
    // ```
    let bytes: Vec<u8> = fs::read(path).ok()?;
    // What: `String::from_utf8_lossy` decodes the bytes and replaces invalid sequences.
    // Why:  Node's `readFile(path, 'utf8')` does the same before `JSON.parse`.
    //
    // In TS you'd write (pseudocode):
    // const text = bytes.toString('utf8');
    let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
    // What: `serde_json::from_str` parses the text into a JSON value, or an error for torn text.
    // Why:  a file that is not JSON holds no zone.
    //
    // In TS you'd write (pseudocode):
    // let file;
    // try { file = JSON.parse(text); } catch { return undefined; }
    let file: Value = serde_json::from_str(text.as_str()).ok()?;
    // What: `.as_object()` borrows the top-level object's fields, or gives nothing for any other shape.
    // Why:  today's reader needs an object holding a `zones` object.
    //
    // In TS you'd write (pseudocode):
    // if (typeof file !== 'object' || file === null || Array.isArray(file)) return undefined;
    let top = file.as_object()?;
    // What: `.get("zones").and_then(Value::as_object)` requires `zones` to be a JSON object.
    // Why:  the zones map is keyed by zone name.
    //
    // In TS you'd write (pseudocode):
    // if (typeof file.zones !== 'object' || file.zones === null || Array.isArray(file.zones)) return undefined;
    let zones_value = top.get("zones").and_then(Value::as_object)?;
    // What: `BTreeMap::new()` starts the empty map of zone names to kept answers.
    // Why:  the caller looks each selected zone up by name.
    //
    // In TS you'd write (pseudocode):
    // const zones = new Map();
    let mut zones: BTreeMap<String, KeptZone> = BTreeMap::new();
    for (zone_name, kept_value) in zones_value {
        // What: `kept_zone_of(kept_value)?` reads one zone's record, or ends the whole read with none.
        // Why:  one bad zone makes today's reader throw the file away.
        //
        // In TS you'd write (pseudocode):
        // const kept = keptZoneOf(keptValue); if (kept === undefined) return undefined;
        let kept: KeptZone = kept_zone_of(kept_value)?;
        zones.insert(zone_name.clone(), kept);
    }
    return Some(zones);
}

/// Whether a kept answer is young enough to use at one moment.
/// What:
///     `fn kept_answer_is_fresh(read_at_ms: Option<i64>, now_ms: i64) -> bool` answers true when the answer was read
///     after or at `now_ms` less than a day,
///     and false for an unreadable time or one in the future.
///     Its sibling is the reading of the file that holds the answer.
/// Why:
///     Today's program asks the provider again for an old answer and never uses a future time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isKeptAnswerFresh({ readAt, now, maxAgeMs }) {
///   const age = now.getTime() - Date.parse(readAt);
///   return age >= 0 && age < maxAgeMs;
/// }
/// ```
pub(crate) fn kept_answer_is_fresh(
    read_at_ms: Option<i64>,
    now_ms: i64,
) -> bool {
    // What: `Some(read_moment_ms)` is the answer's read moment when its text was readable.
    // Why:  an unreadable time is never fresh.
    //
    // In TS you'd write (pseudocode):
    // const readAtMs = Date.parse(readAt); if (!Number.isFinite(readAtMs)) return false;
    let Some(read_moment_ms) = read_at_ms else {
        return false;
    };
    // What: `now_ms - read_moment_ms` is the answer's age, negative for a moment in the future.
    // Why:  only ages from zero up to a day count as fresh.
    //
    // In TS you'd write (pseudocode):
    // const age = now.getTime() - readAtMs;
    let age_ms: i64 = now_ms.saturating_sub(read_moment_ms);
    return (0..KEPT_ANSWER_MAX_AGE_MS).contains(&age_ms);
}

/// Read one zone's kept record from its parsed JSON value.
/// What:
///     `fn kept_zone_of(value: &Value) -> Option<KeptZone>` checks `readAt` is text
///     and `types` is a list of whole machine-type records,
///     answering the zone or nothing when any field is wrong.
///     Its sibling is `kept_type_of`,
///which checks one type record.
/// Why:
///     Today's `isKeptZone` rejects a zone whose time or any type is not whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isKeptZone(value: unknown): value is KeptZone {
///   return isRecord(value) && typeof value.readAt === 'string' && Array.isArray(value.types) && value.types.every(isKeptType);
/// }
/// ```
fn kept_zone_of(value: &Value) -> Option<KeptZone> {
    let object = value.as_object()?;
    // What: `.get("readAt").and_then(Value::as_str)` requires a text read time.
    // Why:  the list prints that text and judges the zone's age from it.
    //
    // In TS you'd write (pseudocode):
    // const readAt = object.readAt; if (typeof readAt !== 'string') return undefined;
    let read_at: &str = object.get("readAt").and_then(Value::as_str)?;
    // What: `.get("types").and_then(Value::as_array)` requires a list of type records.
    // Why:  every type of the zone is checked and kept.
    //
    // In TS you'd write (pseudocode):
    // const types = object.types; if (!Array.isArray(types)) return undefined;
    let types_value = object.get("types").and_then(Value::as_array)?;
    // What: `Vec::with_capacity` leaves room for one entry per type record.
    // Why:  every type is kept in file order.
    //
    // In TS you'd write (pseudocode):
    // const types = [];
    let mut types: Vec<KeptMachineType> = Vec::with_capacity(types_value.len());
    for type_value in types_value {
        // What: `kept_type_of(type_value)?` reads one type, or ends the zone with none.
        // Why:  one bad type makes the whole zone bad.
        //
        // In TS you'd write (pseudocode):
        // const type = keptTypeOf(typeValue); if (type === undefined) return undefined;
        let machine_type: KeptMachineType = kept_type_of(type_value)?;
        types.push(machine_type);
    }
    return Some(KeptZone {
        read_at: read_at.to_owned(),
        read_at_ms: parse_moment(read_at),
        types,
    });
}

/// Read one machine type record from its parsed JSON value.
/// What:
///     `fn kept_type_of(value: &Value) -> Option<KeptMachineType>` requires text `name`,
///`zone` and `region`,
///     numbers `vcpus` and `memoryGiB`,
///     a list of text `accelerators`,
///     and text `architecture` when present.
///     Its sibling is the zone record holding these types.
/// Why:
///     Today's `isKeptType` accepts exactly those fields and no other shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isKeptType(value: unknown): value is GcloudMachineType { ... }
/// ```
fn kept_type_of(value: &Value) -> Option<KeptMachineType> {
    let object = value.as_object()?;
    let name: &str = object.get("name").and_then(Value::as_str)?;
    let zone: &str = object.get("zone").and_then(Value::as_str)?;
    let region: &str = object.get("region").and_then(Value::as_str)?;
    let vcpus: f64 = object.get("vcpus").and_then(Value::as_f64)?;
    let memory_gib: f64 = object.get("memoryGiB").and_then(Value::as_f64)?;
    // What: `accelerators` must be a list of text names; any other shape makes the type bad.
    // Why:  a type with cards built in is refused, and an old record without this list is not trusted.
    //
    // In TS you'd write (pseudocode):
    // const accelerators = object.accelerators;
    // if (!Array.isArray(accelerators) || !accelerators.every((name) => typeof name === 'string')) return undefined;
    let accelerators_value = object.get("accelerators").and_then(Value::as_array)?;
    // What: `Vec::with_capacity` leaves room for one accelerator name per entry.
    // Why:  every name is kept in file order.
    //
    // In TS you'd write (pseudocode):
    // const accelerators = [];
    let mut accelerators: Vec<String> = Vec::with_capacity(accelerators_value.len());
    for accelerator_value in accelerators_value {
        // What: `.as_str()?` requires this entry to be text, or ends the record with none.
        // Why:  a non-text entry makes the whole record unknown.
        //
        // In TS you'd write (pseudocode):
        // if (typeof entry !== 'string') return undefined;
        let accelerator: &str = accelerator_value.as_str()?;
        accelerators.push(accelerator.to_owned());
    }
    // What: `architecture` is absent or text; any other value makes the type bad.
    // Why:  the listing uses it to leave ARM64 types out of amd64 images.
    //
    // In TS you'd write (pseudocode):
    // const architecture = object.architecture;
    // if (architecture !== undefined && typeof architecture !== 'string') return undefined;
    let architecture: Option<String> = match object.get("architecture") {
        // Absent architecture stands for an X86_64 type.
        None => None,
        // Text architecture is kept as written.
        Some(Value::String(text)) => Some(text.clone()),
        // Any other JSON shape makes the record unknown.
        _ => return None,
    };
    return Some(KeptMachineType {
        name: name.to_owned(),
        accelerators,
        architecture,
        vcpus,
        memory_gib,
        zone: zone.to_owned(),
        region: region.to_owned(),
    });
}
