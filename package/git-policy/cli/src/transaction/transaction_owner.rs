//! What:
//!  The owner record of one commit-transaction directory (`owner.json`,
//!  schema version 2)
//!       and the liveness rule that decides whether recovery may touch the transaction.
//! Why:
//!  The owner record is written before the directory is published,
//!  so recovery can skip a
//!      live owner's transaction at every phase.
//!  The record is read by a later run of this wrapper,
//!  so its schema version is exact:
//!  a record of another version is refused rather than misread.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const owner = parseTransactionOwner(bytes); const liveness = await classifyTransactionOwner(owner);
//! ```

/// Record field readers,
///  the fatal decoder and the ordered writer.
use crate::foundation::json_record::{
    ObjectWriter,
    decode_fatal,
    number_equals,
    parse_object,
    safe_integer_field,
    string_field,
};
/// The namespace an owner record names and the rule for an owner of another one.
use crate::process::pid_namespace::{
    ForeignStanding,
    current_pid_namespace,
    foreign_owner_standing,
};
/// The boot a holder text names,
/// which tells a live command from one of an earlier boot.
use crate::process::holder_identity_parts_and_the_readers_own_facts::current_boot_id;
/// Birth identities and the existence probe.
use crate::process::process_identity::{
    ProcessIdentityError,
    current_birth_identity,
    process_birth_identity,
};
/// The fields of one record, as the holding is read from its bytes.
use serde_json::{
    Map,
    Value,
};

/// Owner record schema;
///  version 2 marks the per-transaction directory layout.
pub const TRANSACTION_OWNER_SCHEMA_VERSION: i64 = 2;

/// What:
///  The durable owner of one transaction directory.
/// Why:
///   The PID and birth identity prove liveness;
///  `created_at`,
///  the invocation start time
///       as ISO-8601 text,
///  orders dead transactions for recovery and grants the reservation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TransactionOwnerRecord = { schemaVersion: 2; transactionId: string; ownerPid: number; ownerIdentity: string; createdAt: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransactionOwner {
    /// Transaction ID,
    ///  equal to the directory name.
    pub transaction_id: String,
    /// Wrapper process owning the transaction.
    pub owner_pid: i64,
    /// Process-birth identity of the owner.
    pub owner_identity: String,
    /// ISO-8601 invocation start time.
    pub created_at: String,
    /// PID namespace of the owner,
    /// or nothing for a record written before the field existed.
    ///  Optional on disk;
    /// readers that do not know the field ignore it.
    pub owner_pid_namespace: Option<String>,
}

/// What:
///  Whether a recorded owner still runs.
/// Why:
///   Only a dead owner's transaction may be recovered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TransactionOwnerLiveness = 'alive' | 'dead';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OwnerLiveness {
    /// The PID names the original process.
    Alive,
    /// The process exited or its PID was reused.
    Dead,
}

/// What:
///  Why an owner's liveness could not be decided.
/// Why:
///   A refused probe (for example another account's process) must not let recovery touch a transaction that may be
///  live;
/// the caller decides whether the refusal means "alive" (permission) or stops recovery (anything else).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CommitTransactionRecoveryError extends Error {}
/// ```
#[derive(Debug)]
pub enum OwnerLivenessError {
    /// The existence probe was refused.
    Probe(std::io::Error),
    /// The birth identity could not be read.
    Identity(ProcessIdentityError),
    /// The record names another PID namespace and is neither alive nor dead:
    /// its measured age is past the patience,
    /// or its own time cannot be trusted.
    /// The text is the error to
    ///  stop with (`pid_namespace.rs`,
    /// `RefusedForeignRecord`).
    ForeignRecordRefused(String),
}

/// What:
///  The current process's owner record for a fresh transaction.
/// Why:
///   Written into the staging directory before publication.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function createTransactionOwnerRecord({ transactionId, createdAt }): Promise<TransactionOwnerRecord>;
/// ```
pub fn current_transaction_owner(
    transaction_id: &str,
    created_at: &str,
) -> Result<TransactionOwner, ProcessIdentityError> {
    return Ok(TransactionOwner {
        transaction_id: String::from(transaction_id),
        owner_pid: i64::from(std::process::id()),
        owner_identity: current_birth_identity()?,
        created_at: String::from(created_at),
        owner_pid_namespace: current_pid_namespace(),
    });
}

/// What:
///  Encode an owner record as compact JSON in the incumbent's field order,
///  with a newline.
/// Why:
///   `encodeTransactionOwner` writes exactly these bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${JSON.stringify({ schemaVersion, transactionId, ownerPid, ownerIdentity, createdAt })}\n`
/// ```
pub fn encode_transaction_owner(owner: &TransactionOwner) -> String {
    // `mut` allows appending one field at a time.
    let mut writer: ObjectWriter = ObjectWriter::new();
    writer
        .integer("schemaVersion", TRANSACTION_OWNER_SCHEMA_VERSION)
        .string("transactionId", owner.transaction_id.as_str())
        .integer("ownerPid", owner.owner_pid)
        .string("ownerIdentity", owner.owner_identity.as_str())
        .string("createdAt", owner.created_at.as_str());
    if let Some(namespace) = &owner.owner_pid_namespace {
        writer.string("ownerPidNamespace", namespace.as_str());
    }
    return format!("{}\n", writer.finish());
}

/// What:
///  Parse owner record bytes,
///  or nothing when they are not a valid record.
/// Why:
///   The incumbent's `parseTransactionOwner` decodes with a fatal UTF-8 decoder and accepts
///       schema version 2,
///  text `transactionId` (possibly empty,
///  which the directory-name check
///       then rejects),
///  a safe-integer PID of at least 1,
///  a non-empty identity and text
///       `createdAt`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseTransactionOwner(bytes: Uint8Array): TransactionOwnerRecord; // throws when malformed
/// ```
pub fn parse_transaction_owner(bytes: &[u8]) -> Option<TransactionOwner> {
    let map: serde_json::Map<String, serde_json::Value> = parse_object(decode_fatal(bytes)?)?;
    if !number_equals(&map, "schemaVersion", TRANSACTION_OWNER_SCHEMA_VERSION) {
        return None;
    }
    let transaction_id: &str = string_field(&map, "transactionId")?;
    let owner_pid: i64 = safe_integer_field(&map, "ownerPid")?;
    let owner_identity: &str = string_field(&map, "ownerIdentity")?;
    let created_at: &str = string_field(&map, "createdAt")?;
    if owner_pid < 1 || owner_identity.is_empty() {
        return None;
    }
    return Some(TransactionOwner {
        transaction_id: String::from(transaction_id),
        owner_pid,
        owner_identity: String::from(owner_identity),
        created_at: String::from(created_at),
        // A present field must be non-empty text; anything else leaves the PID to decide, as before the field.
        owner_pid_namespace: match string_field(&map, "ownerPidNamespace") {
            Some(namespace) if !namespace.is_empty() => Some(String::from(namespace)),
            _ => None,
        },
    });
}

/// What:
///  Whether the process `pid` exists,
///  as the incumbent's `processIsAlive` asks first.
///       On systems without signals,
///  existence is left to the identity probe.
/// Why:
///   `kill(pid, 0)` answering `ESRCH` is a dead owner;
///  any other refusal is reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processIsAlive(pid: number): boolean;
/// ```
fn process_exists(pid: i64) -> Result<bool, OwnerLivenessError> {
    #[cfg(unix)]
    {
        return crate::process::process_identity::signal_probe(pid)
            .map_err(OwnerLivenessError::Probe);
    }
    // UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
    #[cfg(not(unix))]
    {
        let _ = pid;
        return Ok(true);
    }
}

/// What:
///  Classify a recorded owner:
///  alive only while its PID still names the same process birth.
/// Why:
///   An exited process,
///  a zombie,
///  or a younger process reusing the PID is a dead owner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function classifyTransactionOwner({ ownerPid, ownerIdentity }): Promise<'alive' | 'dead'>;
/// ```
pub fn classify_transaction_owner(
    owner_pid: i64,
    owner_identity: &str,
) -> Result<OwnerLiveness, OwnerLivenessError> {
    if !process_exists(owner_pid)? {
        return Ok(OwnerLiveness::Dead);
    }
    match process_birth_identity(owner_pid).map_err(OwnerLivenessError::Identity)? {
        Some(current) if current == owner_identity => return Ok(OwnerLiveness::Alive),
        Some(_) | None => return Ok(OwnerLiveness::Dead),
    }
}

/// What:
///  Classify a parsed owner record,
/// trusting its PID only inside the PID namespace that wrote it.
/// Why:
///   An owner of another namespace has a PID this process cannot interpret (issues 1781 and 1784),
/// so it counts as
///  alive until its record file `owner_path` outlives the patience;
/// the same rule serves recovery,
/// the lease check
///  and the reservation queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await classifyTransactionOwnerRecord(owner, ownerPath);
/// ```
pub fn classify_transaction_owner_record(
    owner: &TransactionOwner,
    owner_path: &std::path::Path,
) -> Result<OwnerLiveness, OwnerLivenessError> {
    match foreign_owner_standing(owner.owner_pid_namespace.as_deref(), owner_path) {
        Some(ForeignStanding::Standing) => return Ok(OwnerLiveness::Alive),
        // The record of another namespace that its owner removed is a finished owner's: nothing of it holds anything, and a
        //  command that read the parsed copy before it went on is not stopped over a file that is not there
        //  (cross-vendor review of 2026-11-09, finding 3).
        Some(ForeignStanding::Finished) => return Ok(OwnerLiveness::Dead),
        Some(ForeignStanding::Refused(refused)) => {
            return Err(OwnerLivenessError::ForeignRecordRefused(
                refused.describe(owner.owner_pid),
            ));
        }
        None => {}
    }
    return classify_transaction_owner(owner.owner_pid, owner.owner_identity.as_str());
}

/// The record field naming the command that will decide the commit's checks.
pub const HOLDER_FIELD: &str = "holder";

/// The record field naming what that command decided.
pub const VERDICT_FIELD: &str = "verdict";

/// The record field holding the gate's own words when it refused the commit.
pub const REASON_FIELD: &str = "reason";

/// What a command decided about the landed commit's post-commit checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Verdict = 'undecided' | 'passed' | 'blocked';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Verdict {
    /// No command has decided yet,
    /// or the record is one an earlier release wrote.
    Undecided,
    /// The post-commit gate approved the backup,
    /// so the push may run.
    Passed,
    /// The post-commit gate refused the backup,
    /// so the commit stays local.
    Blocked,
}

impl Verdict {
    /// The word the record holds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// verdictName(verdict) // 'undecided' | 'passed' | 'blocked'
    /// ```
    pub fn name(self) -> &'static str {
        return match self {
            Verdict::Undecided => "undecided",
            Verdict::Passed => "passed",
            Verdict::Blocked => "blocked",
        };
    }

    /// The verdict a record's word names;
    /// a word this release does not know is no verdict,
    /// which keeps the record held and named.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// verdictOf('passed') // Verdict.Passed
    /// ```
    pub fn of(word: &str) -> Verdict {
        return match word {
            "passed" => Verdict::Passed,
            "blocked" => Verdict::Blocked,
            _ => Verdict::Undecided,
        };
    }
}

/// What:
///  The holding one held record states:
/// who will decide,
/// what was decided,
/// and the gate's words when it refused.
/// Why:
///   A record an earlier release wrote states none of this,
/// and reads as undecided with no holder,
/// which is exactly
///  what its silence means.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Holding = { holder: string; verdict: Verdict; reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Holding {
    /// The command that will decide the commit's checks,
    /// or empty when no record names one.
    pub holder: String,
    /// What that command decided.
    pub verdict: Verdict,
    /// The gate's own words when it refused the commit.
    pub reason: String,
}

impl Holding {
    /// A record that says nothing about its command or its verdict.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const undecided = { holder: '', verdict: 'undecided', reason: '' };
    /// ```
    pub fn undecided() -> Holding {
        return Holding {
            holder: String::new(),
            verdict: Verdict::Undecided,
            reason: String::new(),
        };
    }
}

/// What:
///  This command's own holder text,
/// the one a record it writes names.
/// Why:
///   The hold is written before the answer reaches the command,
/// so only the command itself can say who will decide the checks;
/// a
///  reading that fails leaves the field empty,
/// which never releases a record and never hides it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holder = `${bootId()}/${process.pid}/${birthIdentity()}`;
/// ```
pub fn this_command() -> String {
    let Ok(birth) = current_birth_identity() else {
        return String::new();
    };
    return format!("{}/{}/{}", current_boot_id(), std::process::id(), birth);
}

/// What:
///  The holding a record's text states,
/// with every field it does not state left as [`Holding::undecided`] leaves it.
/// Why:
///   The record is one JSON object per held push,
/// so the item and the holding are read from the same bytes and cannot disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holding = holdingIn(text); // { holder: '', verdict: 'undecided', reason: '' } when absent
/// ```
/// The text one field of a record holds,
/// or empty when it holds none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fieldText = (fields, name) => fields[name] ?? '';
/// ```
fn field_text(
    fields: &Map<String, Value>,
    name: &str,
) -> String {
    return fields
        .get(name)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
}

pub fn holding_in(text: &str) -> Holding {
    let Ok(value) = serde_json::from_str::<Value>(text) else {
        return Holding::undecided();
    };
    let Some(fields) = value.as_object() else {
        return Holding::undecided();
    };
    let verdict: String = field_text(fields, VERDICT_FIELD);
    return Holding {
        holder: field_text(fields, HOLDER_FIELD),
        verdict: Verdict::of(verdict.as_str()),
        reason: field_text(fields, REASON_FIELD),
    };
}

/// What:
///  The same record with the holding written into it,
/// or nothing when the text is not one JSON object.
/// Why:
///   The holding is published by replacing the record whole,
/// so a reader sees the item it already knew and the new words together,
/// never one
///  without the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// withHolding(text, 'boot/pid/linux:42', 'passed', '') // one JSON line
/// ```
pub fn with_holding(
    text: &str,
    holding: &Holding,
) -> Option<String> {
    let value: Value = serde_json::from_str(text).ok()?;
    let mut fields: Map<String, Value> = value.as_object()?.clone();
    fields.insert(
        String::from(HOLDER_FIELD),
        Value::from(holding.holder.as_str()),
    );
    fields.insert(
        String::from(VERDICT_FIELD),
        Value::from(holding.verdict.name()),
    );
    fields.insert(
        String::from(REASON_FIELD),
        Value::from(holding.reason.as_str()),
    );
    return Some(format!("{}\n", Value::Object(fields)));
}

/// What:
///  The process number a holder text names,
/// for words that ask the person to look at that command.
/// Why:
///   The number is part of the text,
/// and a text this release cannot read names no command,
/// which the words say instead of
///  inventing one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pid = pidOf(holder); // undefined for an unreadable text
/// ```
pub fn pid_of(holder: &str) -> Option<i64> {
    let mut parts = holder.split('/');
    let _boot: &str = parts.next()?;
    let pid: &str = parts.next()?;
    let Ok(number) = pid.parse::<i64>() else {
        return None;
    };
    // Zero names no process, so a text that holds it names no command.
    return (number > 0).then_some(number);
}

/// What:
///  Whether the command a holder text names is provably gone,
/// so nothing it would have decided can be expected.
/// Why:
///   Only a proof settles a record:
/// a text this release cannot read,
/// a `/proc` that refuses an answer,
/// and a process of another boot
///  number all keep the record as it is.
/// A process of an earlier boot cannot be running now;
/// a PID that names a process
///  with another birth identity was reused;
/// and a PID that names no process is the command's own end,
/// whether
///  it finished,
/// crashed or was killed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gone = holder.slice(0, holder.indexOf('/')) !== bootId() || birthIdentityOf(pid) !== birth;
/// ```
pub fn proven_gone(holder: &str) -> bool {
    if holder.is_empty() {
        return false;
    }
    let mut parts = holder.split('/');
    let (Some(boot), Some(pid), Some(birth)) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    if boot != current_boot_id() {
        return true;
    }
    let Ok(number) = pid.parse::<i64>() else {
        return false;
    };
    // Zero names no process, so a text that holds it names no command and proves nothing.
    if number <= 0 {
        return false;
    }
    return match process_birth_identity(number) {
        // No process has this number now.
        Ok(None) => true,
        // The number names a process born at another instant: this one reused it.
        Ok(Some(now)) => now != birth,
        // The process table could not be read, so nothing is proven.
        Err(_unreadable) => false,
    };
}

/// Owner record and liveness controls stay out of the release executable.
#[cfg(test)]
#[path = "transaction_owner_tests.rs"]
mod tests;
