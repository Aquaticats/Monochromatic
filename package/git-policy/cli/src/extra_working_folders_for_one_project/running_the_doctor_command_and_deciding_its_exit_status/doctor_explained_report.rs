//! What:
//!  The four parts of the doctor's standard-error explanation,
//!  and the one byte stream they are assembled into.
//! Why:
//!  The shims' explanation names pathnames,
//!  which are bytes,
//!  while each other section is text,
//!  so the report is assembled where the shapes meet rather than spelling a pathname as text.
//!  One struct keeps the four parts in the order the report prints them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ExplainedReport = { shims: Buffer; notes: string; discarded: string; section: string };
//! Buffer.concat([report.shims, Buffer.from(report.notes + report.discarded + report.section)]);
//! ```

/// What:
///  The four parts of the doctor's standard-error explanation.
/// Why:
///  The shims' explanation names pathnames,
///  which are bytes,
///  while each other section is text;
///  one struct keeps the four parts in the order the report prints them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ExplainedReport = { shims: Buffer; notes: string; discarded: string; section: string };
/// ```
pub(super) struct ExplainedReport<'a> {
    /// The shim explanation,
    /// already the bytes of each pathname it names.
    pub(super) shims: Vec<u8>,
    /// The notes about the configuration the report read.
    pub(super) notes: &'a str,
    /// What became of the earlier release's names in the directory.
    pub(super) discarded: &'a str,
    /// The informational filesystem section,
    /// when the caller supplies one.
    pub(super) section: &'a str,
}

/// What:
///  The doctor's standard-error explanation as one byte stream.
/// Why:
///   The shims' explanation names pathnames,
/// which are bytes,
/// and every section after it is text,
/// so the report is assembled where the shapes meet rather than spelling a pathname as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.concat([report.shims, Buffer.from(report.notes + report.discarded + report.section)]);
/// ```
pub(super) fn explained_shim_report(report: ExplainedReport<'_>) -> Vec<u8> {
    let mut explained: Vec<u8> = report.shims;
    for text in [report.notes, report.discarded, report.section] {
        explained.extend_from_slice(text.as_bytes());
    }
    return explained;
}
