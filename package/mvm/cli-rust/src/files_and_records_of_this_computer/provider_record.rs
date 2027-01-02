//! What:
//!     Holds one provider record with every field today's program writes,
//!     reads a parsed JSON value into it as today's `isProviderRecord` decides,
//!     and writes the record's text in today's key order.
//! Why:
//!     A record written by one program is read,
//!     completed and removed by the other with the same bytes,
//!     so the writer and the reader hold one type between them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/provider-record-types.ts
//! ```

/// Import the derive macros that read and write the record as JSON.
/// What:
///     `Serialize` writes the fields in declaration order,
///     which is today's `recordText` order.
///     Its sibling `Deserialize` reads a JSON object into the same fields.
/// Why:
///     One declaration gives the record both directions with one key order.
use serde::{
    Deserialize,
    Serialize,
};

/// Import the JSON value type a record file parses into.
/// What:
///     `Value` is one JSON value of any shape,
///     validated by hand before the typed read.
///     Its sibling is a typed read alone,
/// which would refuse a shape today's reader accepts with its own error.
/// Why:
///     Today's `isProviderRecord` checks each field by hand and ignores extra fields.
use serde_json::Value;

//region Constants

/// Record format version today's reader accepts and a written record carries,
/// copied from `PROVIDER_RECORD_VERSION` in `package/mvm/cli/src/backend/provider-record-types.ts:24`.
const PROVIDER_RECORD_VERSION: f64 = 1.0;

/// Record format version a written record carries in its `version` field.
pub(crate) const RECORD_VERSION: u32 = 1;

/// Provider words a record may carry and today's reader accepts,
/// copied from `RECORD_PROVIDER_NAMES` in `package/mvm/cli/src/backend/provider-record-types.ts:138`.
const RECORD_PROVIDER_NAMES: [&str; 11] = [
    "libvirt",
    "beam",
    "gcloud",
    "aws",
    "podman",
    "beam-container",
    "gcloud-run",
    "hetzner",
    "ovh",
    "hyper-v",
    "utm",
];

/// Optional record fields `isProviderRecord` requires to be text,
/// copied from the checks in `package/mvm/cli/src/backend/provider-record-types.ts:490`.
const OPTIONAL_TEXT_FIELDS: [&str; 4] = ["computer", "processNamespace", "worktree", "host"];

/// State words a record may carry and today's reader accepts,
/// copied from the checks in `package/mvm/cli/src/backend/provider-record-types.ts:507`.
const RECORD_STATE_NAMES: [&str; 3] = ["creating", "ready", "refused"];

//endregion Constants

//region Record

/// What a record says about the machine it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProviderRecordState = 'creating' | 'ready' | 'refused';
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum RecordState {
    /// A create is in progress or left a record behind.
    Creating,
    /// The provider answered and the machine stands.
    Ready,
    /// A create was refused and the note says why.
    Refused,
}

/// What owned the machine:
/// present only for a machine a run made for itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readonly owner?: 'run';
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum RunOwned {
    /// A run made the machine for itself and ends it when its owner is gone.
    #[serde(rename = "run")]
    Run,
}

/// One machine's provider record with every field today's program writes,
/// in the key order today's `recordText` writes them.
/// What:
///     `ProviderRecord` holds every field,
///     so completing a record written by the other program loses none.
///     Its sibling is today's full `ProviderRecord`.
/// Why:
///     The reader and the writer share this one type and its text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProviderRecord = { readonly version: number; readonly name: string; readonly provider: RecordProviderName; readonly rental?: RentalKind; readonly owner?: 'run'; readonly computer?: string; readonly worktree?: string; readonly state: ProviderRecordState; readonly attempt: string; readonly createdAt: string; readonly pid: number; readonly processStart: string; readonly processNamespace?: string; readonly zone?: string; readonly project?: string; readonly providerName?: string; readonly host?: string; readonly note?: string };
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProviderRecord {
    /// Random identifier of one create attempt.
    pub(crate) attempt: String,
    /// ISO 8601 timestamp with offset when this record was written.
    pub(crate) created_at: String,
    /// Machine name without mvm's prefix.
    pub(crate) name: String,
    /// Process that owns this record.
    pub(crate) pid: i64,
    /// Start time of the owner process.
    pub(crate) process_start: String,
    /// Provider holding the machine.
    pub(crate) provider: String,
    /// Whether a create is in progress,
    /// finished,
    /// or refused.
    pub(crate) state: RecordState,
    /// Record format version.
    pub(crate) version: u32,
    /// Compute Engine zone of a Google Cloud machine,
    /// when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) zone: Option<String>,
    /// Compute Engine project of a Google Cloud machine,
    /// when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) project: Option<String>,
    /// Provider's own name for the machine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) provider_name: Option<String>,
    /// Sentence written for the owner.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) note: Option<String>,
    /// Whether a run made the machine for itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) owner: Option<RunOwned>,
    /// Computer the record was written on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) computer: Option<String>,
    /// Worktree words that named the machine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) worktree: Option<String>,
    /// Process namespace of the owner.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) process_namespace: Option<String>,
    /// SSH alias of the host computer a host backend made the machine on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) host: Option<String>,
    /// Whether the machine was rented as spot or on-demand.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) rental: Option<String>,
}

/// What reading one parsed JSON value answered.
/// What:
///     `Plain` is one record every read field has the plain shape this reader knows,
///     `NotARecord` is a value `isProviderRecord` refuses,
///     and `Uncertain` is a valid record in a shape this reader will not judge.
/// Why:
///     A skipped non-record keeps today's listing while an uncertain record hands the call over.
pub(crate) enum RecordReading {
    /// One record with every field in the plain shape.
    Plain {
        /// The record fields,
        /// boxed because the two other answers hold nothing.
        record: Box<ProviderRecord>,
    },
    /// A value today's `isProviderRecord` refuses silently.
    NotARecord,
    /// A valid record whose value this reader cannot judge safely.
    Uncertain,
}

//endregion Record

//region Reading

/// Turn one parsed JSON value into a record reading,
/// as today's `isProviderRecord` decides.
/// What:
///     `pub(crate) fn record_of_value` checks the same required and optional fields as today,
///     keeps every field,
///     and calls a valid record uncertain when its process number is not a whole number in `i32` range
///     or an unchecked text field holds another JSON type.
/// Why:
///     A non-record is skipped like today's reader while an uncertain record hands the call over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordOfValue(value) { if (!isProviderRecord(value)) return { kind: 'not-a-record' }; const pid = toWholeI32(value.pid); if (pid === undefined) return { kind: 'uncertain' }; return { kind: 'plain', record: { ... } }; }
/// ```
pub(crate) fn record_of_value(value: &Value) -> RecordReading {
    let Some(object) = value.as_object() else {
        return RecordReading::NotARecord;
    };
    if object.get("version").and_then(Value::as_f64) != Some(PROVIDER_RECORD_VERSION) {
        return RecordReading::NotARecord;
    }
    let Some(provider) = object.get("provider").and_then(Value::as_str) else {
        return RecordReading::NotARecord;
    };
    if !RECORD_PROVIDER_NAMES.contains(&provider) {
        return RecordReading::NotARecord;
    }
    if object.contains_key("owner") && object.get("owner").and_then(Value::as_str) != Some("run") {
        return RecordReading::NotARecord;
    }
    if let Some(rental) = object.get("rental") {
        let text: Option<&str> = rental.as_str();
        if text != Some("spot") && text != Some("on-demand") {
            return RecordReading::NotARecord;
        }
    }
    for field in OPTIONAL_TEXT_FIELDS {
        if let Some(found) = object.get(field)
            && found.as_str().is_none()
        {
            return RecordReading::NotARecord;
        }
    }
    let Some(state) = object.get("state").and_then(Value::as_str) else {
        return RecordReading::NotARecord;
    };
    if !RECORD_STATE_NAMES.contains(&state) {
        return RecordReading::NotARecord;
    }
    if object.get("processStart").and_then(Value::as_str).is_none()
        || object.get("name").and_then(Value::as_str).is_none()
        || object.get("attempt").and_then(Value::as_str).is_none()
        || object.get("createdAt").and_then(Value::as_str).is_none()
    {
        return RecordReading::NotARecord;
    }
    let Some(pid_value) = object.get("pid") else {
        return RecordReading::NotARecord;
    };
    if !pid_value.is_number() {
        return RecordReading::NotARecord;
    }
    let Some(pid) = pid_value.as_i64() else {
        return RecordReading::Uncertain;
    };
    if i32::try_from(pid).is_err() {
        return RecordReading::Uncertain;
    }
    return match serde_json::from_value::<ProviderRecord>(value.clone()) {
        Ok(record) => RecordReading::Plain {
            record: Box::new(record),
        },
        Err(_) => RecordReading::Uncertain,
    };
}

//endregion Reading

//region Text

/// Serialize a record with a trailing newline,
/// dropping absent optional fields.
/// What:
///     `pub(crate) fn record_text` writes the same bytes today's `recordText` does,
///     with the same keys in the same order and two-space indentation.
/// Why:
///     A record written by one program must read back from the other unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordText(record) { return `${JSON.stringify(plain, null, 2)}\n`; }
/// ```
pub(crate) fn record_text(record: &ProviderRecord) -> String {
    let text: String =
        serde_json::to_string_pretty(record).expect("a provider record always serializes as JSON");
    return format!("{text}\n");
}

//endregion Text
