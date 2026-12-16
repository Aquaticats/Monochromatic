//! Finds every mount namespace that holds a clone folder by reading one mount table per namespace a live thread stands in,
//! matches the ZFS source rather than a slot's spelling,
//! writes that answer as text carrying a version,
//! the dataset's GUID and the scan's own nonce,
//! reads it back line by line,
//! and refuses a result written for another dataset or for an earlier request.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `holder_scan.rs`:
//!   the scan itself,
//!   its two bounds and the value it answers.
//! - `holder_scan_text.rs`:
//!   the result's text,
//!   its escaping and the bound its reader shares.
//! - `holder_scan_parse_line_fields.rs`:
//!   the fields one mount line and one holder line carry.
//! - `holder_scan_parse_incomplete_reads.rs`:
//!   one incomplete read,
//!   read by the cause its own word names.
//! - `holder_scan_parse.rs`:
//!   reading that text back,
//!   its sections and its whole result.
//! - `holder_scan_acceptance.rs`:
//!   whether a result answers the request at hand.
//! - `podman_idle_pause_process.rs`:
//!   whether one task is the idle process a rootless Podman leaves running.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const scan = scanHolders({ procRoot: '/proc', source: clone, ownNamespace, readersRoot, dataset, nonce, time });
//! const read = parseHolderScan(scan.text()); read.accept({ dataset, nonce });
//! ```
/// The scan,
/// its bounds and the value it answers.
pub mod holder_scan;

/// The result's text and the bound its reader shares.
pub mod holder_scan_text;

/// Reading that text back.
pub mod holder_scan_parse;

/// One incomplete read,
/// read by the cause its own word names.
pub mod holder_scan_parse_incomplete_reads;

/// The fields one mount line and one holder line carry.
pub mod holder_scan_parse_line_fields;

/// Whether a result answers the request at hand.
pub mod holder_scan_acceptance;

/// Whether one task is the idle process a rootless Podman leaves running.
pub(crate) mod podman_idle_pause_process;

/// The scan,
/// its request,
/// its bounds and its value.
pub use holder_scan::{
    HolderScan,
    HolderScanRequest,
    MAXIMUM_DETAIL_LINES,
    MAXIMUM_MOUNT_NAMESPACES,
    MAXIMUM_MOUNTS_PER_NAMESPACE,
    MAXIMUM_REASON_BYTES,
    scan_holders,
};

/// Whether a result answers the request at hand.
pub use holder_scan_acceptance::{
    ScanExpectation,
    StaleResult,
};

/// Reading that text back.
pub use holder_scan_parse::parse_holder_scan;

/// The result's text,
/// its escaping and its bound.
pub use holder_scan_text::{
    MAXIMUM_RESULT_BYTES,
    RESULT_KIND,
    RESULT_VERSION,
    escape_path,
    escape_text,
    unescape_path,
    unescape_text,
};
