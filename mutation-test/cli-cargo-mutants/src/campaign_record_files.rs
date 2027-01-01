//! What:
//!  Text and JSON record reading shared by the campaign record modules.
//! Why:
//!  Node's `readFile(path, 'utf8')` and `JSON.parse` are used on several record kinds,
//!  and each reader needs the same failure classification.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await readFile(path, 'utf8'); JSON.parse(text);
//! ```

/// What:
///  `CampaignRecordError` is the shared failure type for record reads.
/// Why:
///  Missing files,
///  torn JSON and other errors must keep their JavaScript class names and codes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw error;
/// ```
use crate::campaign_record_error::CampaignRecordError;
/// What:
///  `JsValue` is the ordered JSON tree a parsed record file returns.
/// Why:
///  Record readers need object key order preserved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse(text)
/// ```
use crate::campaign_record_json::JsValue;
/// What:
///  `parse_json` turns record text into the ordered JSON tree.
/// Why:
///  Torn JSON must fail as a `SyntaxError` with a normalized message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse(text)
/// ```
use crate::campaign_record_json_parse::parse_json;
/// What:
///  `std::fs` supplies the file read call.
/// Why:
///  Record readers load their file from disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { readFile } from 'node:fs/promises';
/// ```
use std::fs;

/// What:
///  `read_text_lossy(path: &str) -> Result<String, CampaignRecordError>` reads a file as UTF-8 text.
///       `&str` borrows the path and `String` owns the decoded text.
/// Why:
///  List,
///  identity and outcome files are text records the reader keeps after the file bytes are gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readFile(path, 'utf8');
/// ```
pub fn read_text_lossy(path: &str) -> Result<String, CampaignRecordError> {
    // What: Read the complete file as bytes,
    //  propagating any operating-system failure with its code.
    // Why:  UTF-8 decoding happens after a successful read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = await readFile(path);
    // ```
    let bytes = fs::read(path)?;
    // What: Borrow the bytes as text and replace any invalid UTF-8 sequence.
    // Why:  Node's UTF-8 file reader replaces invalid bytes rather than failing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = new TextDecoder().decode(bytes);
    // ```
    let text = String::from_utf8_lossy(&bytes);
    // What: `into_owned` allocates the owned decoded text.
    // Why:  The byte buffer is dropped when this function returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return String(text);
    // ```
    return Ok(text.into_owned());
}

/// What:
///  `read_json_value(path: &str) -> Result<JsValue, CampaignRecordError>` reads and parses one JSON record file.
/// Why:
///  Identity,
///  outcome and mutant-list readers all parse one complete JSON document from a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile(path, 'utf8'));
/// ```
pub fn read_json_value(path: &str) -> Result<JsValue, CampaignRecordError> {
    // What: Read the file text first.
    // Why:  A missing or unreadable file fails before parsing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = await readFile(path, 'utf8');
    // ```
    let text = read_text_lossy(path)?;
    // What: Parse the complete text into the ordered JSON tree.
    // Why:  Torn JSON returns a `SyntaxError` value to the caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(text);
    // ```
    return parse_json(&text);
}
