//! What:
//!     Formats a moment as ISO 8601 with the local offset,
//!     as today's
//!     `isoWithOffset` writes a record's `createdAt`.
//! Why:
//!     A provider record names the moment its create began in the machine's local time,
//!     and a later sweep parses that text back.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/iso-with-offset.ts
//! ```

/// A moment in time.
use jiff::Timestamp;
/// The time zone this computer is set to.
use jiff::tz::TimeZone;

/// Format one moment as ISO 8601 with the local offset.
/// What:
///     `pub(crate) fn iso_with_offset(moment: Timestamp) -> String {
    return moment
        .to_zoned(TimeZone::system())
        .strftime("%Y-%m-%dT%H:%M:%S%:z")
        .to_string();
}
