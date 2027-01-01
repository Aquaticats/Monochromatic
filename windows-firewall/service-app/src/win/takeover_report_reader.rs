//! What:
//!     Reading the private takeover report through the same trust checks its journal uses.
//! Why:
//!     The service alone may read the data folder,
//!     and a missing,
//!     unreadable or made-up report must leave the service running with no reasons shown.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function loadTakeoverKept(): TakeoverKeptView
//! ```

/// What:
///     `TAKEOVER_REPORT_FILE` is the report file name the take-over writes.
/// Why:
///     The loader reads the one report the take-over left beside its journal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TAKEOVER_REPORT_FILE } from 'crate::takeover_files';
/// ```
use crate::takeover_files::TAKEOVER_REPORT_FILE;
/// What:
///     `trusted_takeover_kept` turns trusted report text into the read reply values.
/// Why:
///     Trust and parsing stay in one pure function tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { trustedTakeoverKept } from 'crate::takeover_kept';
/// ```
use crate::takeover_kept::trusted_takeover_kept;
/// What:
///     `WatchFileTrust` holds the file and folder trust facts the pure decision reads.
/// Why:
///     The Windows loader fills these facts by inspection before any report text is parsed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WatchFileTrust } from 'crate::takeover_trust';
/// ```
use crate::takeover_trust::WatchFileTrust;
/// What:
///     `data_folder` names the protected folder the service owns.
/// Why:
///     The report lives beside the state and journal inside that folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { data_folder } from 'crate::win::acl';
/// ```
use crate::win::acl::data_folder;
/// What:
///     `inspect_takeover_record_trust` and `read_trusted_record` inspect and read a trusted report without links.
/// Why:
///     The report passes the same owner,
///     rights and link rules as the take-over journal before it counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { inspectTakeoverRecordTrust, readTrustedRecord } from 'crate::win::takeover_check';
/// ```
use crate::win::takeover_check::{
    inspect_takeover_record_trust,
    read_trusted_record,
};
/// What:
///     `PathBuf` is an owned file path under the protected data folder.
/// Why:
///     The report sits beside the journal in the data folder the service already checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PathBuf } from 'std::path';
/// ```
use std::path::PathBuf;
/// What:
///     `TakeoverKeptView` is the read reply value the service core stores.
/// Why:
///     A failed read returns an empty view without stopping service start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverKeptView } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::TakeoverKeptView;

/// What:
///     `load_takeover_kept` reads the trusted report when its owner and rights pass,
///     and otherwise returns empty reasons.
/// Why:
///     A missing,
///     unreadable or made-up report never breaks the service or the rules command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadTakeoverKept(): TakeoverKeptView
/// ```
pub(crate) fn load_takeover_kept() -> TakeoverKeptView {
    let data: PathBuf = data_folder();
    let report_path: PathBuf = data.join(TAKEOVER_REPORT_FILE);
    // `match` turns any inspection failure or missing folder into empty reasons.
    let trust: WatchFileTrust =
        match inspect_takeover_record_trust(data.as_path(), report_path.as_path()) {
            Ok(Some(value)) => value,
            Ok(None) | Err(_) => return TakeoverKeptView::default(),
        };
    // `match` turns a missing, unreadable or link report into absent text.
    let text: Option<String> = match read_trusted_record(report_path.as_path()) {
        Ok(value) => Some(value),
        Err(_) => None,
    };
    // `.as_deref()` lends the text as `Option<&str>` without moving the owned string.
    return trusted_takeover_kept(&trust, text.as_deref());
}
