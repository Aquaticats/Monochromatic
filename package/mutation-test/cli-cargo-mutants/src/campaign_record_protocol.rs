//! What:
//!  The started-marker protocol record of one attempt directory.
//! Why:
//!  A later reader may take a missing container-started marker beside this record as proof
//!  that no container started in that attempt.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await writeFile(join(attemptDirectory, attemptProtocolFile), evidenceJson({ version: 1 }));
//! ```

/// What:
///  `CampaignRecordError` is returned when the protocol file cannot be written.
/// Why:
///  A missing or non-directory attempt path must keep its Node error code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw error;
/// ```
use crate::campaign_record_error::CampaignRecordError;
/// What:
///  `JsObject`,
///  `JsValue` and `evidence_json` build and render the protocol record.
/// Why:
///  The file text is two-space indented JSON with one final newline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // evidenceJson({ version: startedMarkerProtocolVersion })
/// ```
use crate::campaign_record_json::{
    JsObject,
    JsValue,
};
/// Import the evidence writer that adds the trailing newline.
use crate::campaign_record_json_write::evidence_json;
/// What:
///  `ATTEMPT_PROTOCOL_FILE_NAME` names the file inside the attempt directory,
///  and `STARTED_MARKER_PROTOCOL_VERSION` is the version value it records.
/// Why:
///  Readers recognize the record by this name and version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // attemptProtocolFile, startedMarkerProtocolVersion
/// ```
use crate::campaign_record_constants::{
    ATTEMPT_PROTOCOL_FILE_NAME,
    STARTED_MARKER_PROTOCOL_VERSION,
};
/// What:
///  `join_path` builds the protocol file path inside the attempt directory.
/// Why:
///  The record lives beside the attempt's report files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // join(attemptDirectory, attemptProtocolFile)
/// ```
use crate::campaign_record_path::join_path;
/// What:
///  `std::fs` writes the protocol file and reports its operating-system failure.
/// Why:
///  The protocol record is a persistent evidence file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { writeFile } from 'node:fs/promises';
/// ```
use std::fs;

/// What:
///  `record_started_marker_protocol(attempt_directory: &str) -> Result<(), CampaignRecordError>` writes the protocol record into a new attempt directory.
///       `&str` borrows the attempt directory path,
///  and `Result` carries a write failure or success with no value.
/// Why:
///  A later reader learns that this attempt's runner writes the container-started marker before every start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recordStartedMarkerProtocol('/e/native-mutation-0123456789ab/attempt-001');
/// ```
pub fn record_started_marker_protocol(attempt_directory: &str) -> Result<(), CampaignRecordError> {
    // What: Create the empty ordered JSON object that will hold the version field.
    // Why:  The protocol record carries one named number field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = {};
    // ```
    let mut record = JsObject::new();
    // What: Convert the small protocol version to the JSON integer type.
    // Why:  Whole JSON numbers in the ordered tree use signed integers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const version = startedMarkerProtocolVersion;
    // ```
    let version = JsValue::number_from_integer(i64::from(STARTED_MARKER_PROTOCOL_VERSION));
    // What: Store the version field under its JSON name.
    // Why:  Readers compare this field with the known protocol version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // record.version = version;
    // ```
    record.set("version".to_string(), version);
    // What: Render the record as evidence JSON with one final newline.
    // Why:  Captured protocol files use two-space indentation and end in a newline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = evidenceJson(record);
    // ```
    let text = evidence_json(&JsValue::object(record));
    // What: Build the protocol file path beside the attempt's report files.
    // Why:  The record belongs to this attempt directory only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join(attemptDirectory, attemptProtocolFile);
    // ```
    let path = join_path(attempt_directory, ATTEMPT_PROTOCOL_FILE_NAME);
    // What: Write the protocol text, replacing any stale record.
    // Why:  An attempt directory is fresh,
    //  and a stale record must not decide what its runner did.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(path, text);
    // ```
    fs::write(path, text)?;
    // What: `Ok(())` reports the record was written.
    // Why:  The caller continues to seed and start the attempt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}
