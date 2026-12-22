//! The append-only event log shared by the recording module and its reader.
//!
//! The recording module runs as a child of `speech-dispatcher` and cannot write into the
//!  session's memory.
//! It therefore appends one line per event to a file under the private speech directory,
//!  and `SpeechCapture` reads that file while it waits for quiet.
//! Every line is plain ASCII with a hex-encoded text field,
//!  so client text with spaces,
//!  newlines,
//!  or non-ASCII bytes cannot split or forge a record.

/// The line prefix written when the recording module has loaded its configuration.
///
/// What:
///      `pub(crate) const READY_EVENT: &str = "ready";`.
/// Why:
///       The session waits for this line before it hands out the server address,
///  proving the module started and knows where to record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const READY = 'ready';
/// ```
pub(crate) const READY_EVENT: &str = "ready";

/// The line prefix written when the recording module starts speaking a message.
///
/// What:
///      `pub(crate) const BEGIN_EVENT: &str = "begin";`.
/// Why:
///       A begin without a matching end or stop tells the reader that speech is still active.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEGIN = 'begin';
/// ```
pub(crate) const BEGIN_EVENT: &str = "begin";

/// The line prefix written when a message reached its end naturally.
///
/// What:
///      `pub(crate) const END_EVENT: &str = "end";`.
/// Why:
///       The reader marks that message as spoken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const END = 'end';
/// ```
pub(crate) const END_EVENT: &str = "end";

/// The line prefix written when a message was stopped before its end.
///
/// What:
///      `pub(crate) const STOP_EVENT: &str = "stop";`.
/// Why:
///       The reader marks that message as interrupted or cancelled after it sees no replacement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STOP = 'stop';
/// ```
pub(crate) const STOP_EVENT: &str = "stop";

/// The line prefix written when forwarding to the user's speech service failed.
///
/// What:
///      `pub(crate) const ERROR_EVENT: &str = "error";`.
/// Why:
///       A forwarding failure must surface to startup,
///  the session poll,
///  and `speech` reads with the service name instead of looking like silence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ERROR = 'error';
/// ```
pub(crate) const ERROR_EVENT: &str = "error";

/// One event line from the recording module's append-only log.
///
/// What:
///      `pub(crate) enum SpeechLogEvent { ... }` is a closed set of event records.
///  Each variant carries the process number or the message sequence number,
///  the wall-clock time in Unix milliseconds,
///  the spoken text for `Begin`,
///  or the failure message for `Error`.
/// Why:
///       Both writer and reader share this shape,
///  so the field order and the hex-encoded text cannot drift between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SpeechLogEvent =
///   | { kind: 'ready'; pid: number; atMs: number }
///   | { kind: 'begin'; sequence: number; atMs: number; text: string }
///   | { kind: 'end' | 'stop'; sequence: number; atMs: number }
///   | { kind: 'error'; message: string };
/// ```
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum SpeechLogEvent {
    /// The module started and reports its process number.
    Ready {
        /// Process number of the module that owns the log.
        pid: u32,
        /// Wall-clock time of the line in Unix milliseconds.
        at_ms: u64,
    },
    /// A message started speaking.
    Begin {
        /// Monotonic-in-session message number assigned by the module.
        sequence: u64,
        /// Wall-clock time of the line in Unix milliseconds.
        at_ms: u64,
        /// The text the client asked to speak,
        /// cleaned of server markup.
        text: String,
    },
    /// A message reached its natural end.
    End {
        /// Message number the module reported at its begin.
        sequence: u64,
        /// Wall-clock time of the line in Unix milliseconds.
        at_ms: u64,
    },
    /// A message was stopped before its natural end.
    Stop {
        /// Message number the module reported at its begin.
        sequence: u64,
        /// Wall-clock time of the line in Unix milliseconds.
        at_ms: u64,
    },
    /// Forwarding to the user's speech service failed.
    Error {
        /// Failure text naming the unreachable or refusing speech service.
        message: String,
    },
}

/// Formats one event as one line ending in a newline.
///
/// What:
///      `pub(crate) fn encode_event(event: &SpeechLogEvent) -> String`.
///  Converts the event to one ASCII line with hex-encoded text for `Begin`.
/// Why:
///       The module writes each line with one append call,
///  and the reader parses exactly this shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function encodeEvent(event: SpeechLogEvent): string { ... }
/// ```
pub(crate) fn encode_event(event: &SpeechLogEvent) -> String {
    // What: `match event` handles each variant; the `return` keeps implicit_return's explicit shape.
    // Why:  Each variant has a different field order, and the text field needs hex encoding.
    return match event {
        SpeechLogEvent::Ready {
            pid,
            at_ms,
        } => format!("{READY_EVENT} {pid} {at_ms}\n"),
        SpeechLogEvent::Begin {
            sequence,
            at_ms,
            text,
        } => format!(
            "{BEGIN_EVENT} {sequence} {at_ms} {}\n",
            encode_hex(text.as_bytes())
        ),
        SpeechLogEvent::End {
            sequence,
            at_ms,
        } => format!("{END_EVENT} {sequence} {at_ms}\n"),
        SpeechLogEvent::Stop {
            sequence,
            at_ms,
        } => format!("{STOP_EVENT} {sequence} {at_ms}\n"),
        SpeechLogEvent::Error {
            message,
        } => format!("{ERROR_EVENT} {}\n", encode_hex(message.as_bytes())),
    };
}

/// Parses one complete log line without its newline.
///
/// What:
///      `pub(crate) fn parse_event_line(line: &str) -> Result<SpeechLogEvent, String>`.
///  Returns the event that line names,
///      or an error with the malformed line.
/// Why:
///       A torn or corrupt line must not be silently read as a different utterance.
///
/// # Errors
///
/// Fails when the prefix is unknown,
///  a number is not an unsigned decimal,
///  or the hex text is malformed.
pub(crate) fn parse_event_line(line: &str) -> Result<SpeechLogEvent, String> {
    let mut parts = line.splitn(4, ' ');
    let kind = parts.next().unwrap_or("");
    let second = parts.next();
    let third = parts.next();
    let fourth = parts.next();
    return match kind {
        READY_EVENT => {
            let pid = parse_u32(second, "ready process number")?;
            let at_ms = parse_u64(third, "ready time")?;
            require_no_fourth(fourth, READY_EVENT)?;
            Ok(SpeechLogEvent::Ready {
                pid,
                at_ms,
            })
        }
        BEGIN_EVENT => {
            let sequence = parse_u64(second, "begin sequence number")?;
            let at_ms = parse_u64(third, "begin time")?;
            let hex = fourth.ok_or_else(|| return "begin event has no text field".to_string())?;
            let text = decode_hex(hex)?;
            let decoded = String::from_utf8(text)
                .map_err(|error| format!("begin text is not UTF-8: {error}"))?;
            Ok(SpeechLogEvent::Begin {
                sequence,
                at_ms,
                text: decoded,
            })
        }
        END_EVENT => {
            let sequence = parse_u64(second, "end sequence number")?;
            let at_ms = parse_u64(third, "end time")?;
            require_no_fourth(fourth, END_EVENT)?;
            Ok(SpeechLogEvent::End {
                sequence,
                at_ms,
            })
        }
        STOP_EVENT => {
            let sequence = parse_u64(second, "stop sequence number")?;
            let at_ms = parse_u64(third, "stop time")?;
            require_no_fourth(fourth, STOP_EVENT)?;
            Ok(SpeechLogEvent::Stop {
                sequence,
                at_ms,
            })
        }
        ERROR_EVENT => {
            let Some(hex) = second else {
                return Err("error event has no message field".to_string());
            };
            require_no_third(third, ERROR_EVENT)?;
            require_no_fourth(fourth, ERROR_EVENT)?;
            let text = decode_hex(hex)?;
            let decoded = String::from_utf8(text)
                .map_err(|error| format!("error text is not UTF-8: {error}"))?;
            Ok(SpeechLogEvent::Error {
                message: decoded,
            })
        }
        other => Err(format!("unknown speech log event {other:?} in {line:?}")),
    };
}

/// Refuses a third field for an event that has only two.
///
/// What:
///      `fn require_no_third(third: Option<&str>, kind: &str) -> Result<(), String>`.
/// Why:
///       An error line has only a kind and one hex message field;
///  extra fields mean writer and reader disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requireNoThird(third: string | undefined, kind: string): void {
///   if (third !== undefined) throw new Error(`...`);
/// }
/// ```
fn require_no_third(
    third: Option<&str>,
    kind: &str,
) -> Result<(), String> {
    if third.is_some() {
        return Err(format!("{kind} event has an unexpected third field"));
    }
    return Ok(());
}

/// Refuses a fourth field for an event that has only three.
///
/// What:
///      `fn require_no_fourth(fourth: Option<&str>, kind: &str) -> Result<(), String>`.
/// Why:
///       Extra fields mean the writer and reader disagree about the format;
///  refusing the line is safer than ignoring bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requireNoFourth(fourth: string | undefined, kind: string): void {
///   if (fourth !== undefined) throw new Error(`...`);
/// }
/// ```
fn require_no_fourth(
    fourth: Option<&str>,
    kind: &str,
) -> Result<(), String> {
    if fourth.is_some() {
        return Err(format!("{kind} event has an unexpected fourth field"));
    }
    return Ok(());
}

/// Parses an unsigned 64-bit decimal field with a message naming its role.
///
/// What:
///      `fn parse_u64(field: Option<&str>, what: &str) -> Result<u64, String>`.
/// Why:
///       Sequence numbers and times are non-negative decimal integers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseU64(field: string | undefined, what: string): number {
///   if (field === undefined) throw new Error(`missing ${what}`);
///   if (!/^[0-9]+$/.test(field)) throw new Error(`bad ${what}`);
///   return Number(field);
/// }
/// ```
fn parse_u64(
    field: Option<&str>,
    what: &str,
) -> Result<u64, String> {
    let Some(text) = field else {
        return Err(format!("missing {what}"));
    };
    if text.is_empty() || !text.bytes().all(|byte| return byte.is_ascii_digit()) {
        return Err(format!("invalid {what} {text:?}"));
    }
    return text
        .parse::<u64>()
        .map_err(|error| format!("invalid {what} {text:?}: {error}"));
}

/// Parses an unsigned 32-bit decimal field with a message naming its role.
///
/// What:
///      `fn parse_u32(field: Option<&str>, what: &str) -> Result<u32, String>`.
/// Why:
///       Linux process numbers fit in an unsigned 32-bit integer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseU32(field: string | undefined, what: string): number {
///   const value = parseU64(field, what);
///   if (value > 0xffffffff) throw new Error(`bad ${what}`);
///   return value;
/// }
/// ```
fn parse_u32(
    field: Option<&str>,
    what: &str,
) -> Result<u32, String> {
    let value = parse_u64(field, what)?;
    return u32::try_from(value).map_err(|error| format!("invalid {what}: {error}"));
}

/// Encodes bytes as lowercase hexadecimal text.
///
/// What:
///      `pub(crate) fn encode_hex(bytes: &[u8]) -> String`.
///  Each byte becomes two hexadecimal digits.
/// Why:
///       Hex has no separator or escape character inside the text field,
///  so any client text survives one line of the log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function encodeHex(bytes: Buffer): string { return bytes.toString('hex'); }
/// ```
pub(crate) fn encode_hex(bytes: &[u8]) -> String {
    /// What:
    ///      `const HEX: &[u8; 16] = b"0123456789abcdef";` is the table of lowercase
    ///  hexadecimal digits,
    ///  one byte per nibble value `0` to `15`.
    /// Why:
    ///       Indexing this fixed table writes each nibble without formatting an integer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const HEX = '0123456789abcdef';
    /// ```
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        // What: `byte >> 4` picks the high nibble; appending its hex digit and the low nibble's digit
        //       writes two characters per byte. Both `push(char)` calls cannot fail.
        // Why:  Building the String directly avoids allocating a temporary String per byte.
        text.push(char::from(HEX[usize::from(byte >> 4)]));
        text.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    return text;
}

/// Decodes hexadecimal text into bytes.
///
/// What:
///      `pub(crate) fn decode_hex(hex: &str) -> Result<Vec<u8>, String>`.
///  Requires an even number of ASCII hex digits.
/// Why:
///       The reader turns the text field back into the exact client bytes.
///
/// # Errors
///
/// Fails for an odd length or any byte outside `0-9`,
/// `a-f`,
/// `A-F`.
pub(crate) fn decode_hex(hex: &str) -> Result<Vec<u8>, String> {
    let bytes = hex.as_bytes();
    if bytes.len() % 2 != 0 {
        return Err(format!("hex text has odd length {}", bytes.len()));
    }
    let mut decoded = Vec::with_capacity(bytes.len() / 2);
    let mut index = 0;
    while index < bytes.len() {
        let high = hex_value(bytes[index])?;
        let low = hex_value(bytes[index + 1])?;
        decoded.push((high << 4) | low);
        index += 2;
    }
    return Ok(decoded);
}

/// Converts one ASCII hex digit to its four-bit value.
///
/// What:
///      `fn hex_value(byte: u8) -> Result<u8, String>`.
/// Why:
///       Shared by both nibbles of `decode_hex`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hexValue(byte: number): number {
///   if (byte >= 48 && byte <= 57) return byte - 48;
///   if (byte >= 97 && byte <= 102) return byte - 97 + 10;
///   if (byte >= 65 && byte <= 70) return byte - 65 + 10;
///   throw new Error('not hex');
/// }
/// ```
fn hex_value(byte: u8) -> Result<u8, String> {
    if byte.is_ascii_digit() {
        return Ok(byte - b'0');
    }
    if (b'a'..=b'f').contains(&byte) {
        return Ok(byte - b'a' + 10);
    }
    if (b'A'..=b'F').contains(&byte) {
        return Ok(byte - b'A' + 10);
    }
    return Err(format!("non-hex byte {byte:#04x}"));
}

/// Removes speech-dispatcher's wrapper and index marks from delivered text,
/// and decodes its text-mode escapes.
///
/// What:
///      `pub(crate) fn clean_delivered_text(delivered: &str) -> String`.
///  `speech-dispatcher` 0.12.1 wraps every plain `SPEAK` message in `<speak>...</speak>`
///  and inserts `<mark name="__spd_N"/>` at sentence boundaries,
///  while escaping `&`,
///      `<`,
///      and `>` in text mode.
///  A record should hold the utterance a reader would compare with Orca's speech,
///  not those wire markers.
/// Why:
///       Tests assert on what Orca spoke (`Screen reader on.`),
///  and the wrapper and marker never come from the client.
pub(crate) fn clean_delivered_text(delivered: &str) -> String {
    let without_wrapper = strip_outer_speak(delivered);
    let without_marks = remove_speechd_marks(without_wrapper);
    return unescape_text_mode_entities(&without_marks);
}

/// Removes one outer `<speak>` and `</speak>` pair when both are present.
///
/// What:
///      `fn strip_outer_speak(text: &str) -> &str`.
/// Why:
///       `speech-dispatcher` adds this pair for every plain-text message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stripOuterSpeak(text: string): string {
///   return text.startsWith('<speak>') && text.endsWith('</speak>')
///     ? text.slice(7, -8) : text;
/// }
/// ```
fn strip_outer_speak(text: &str) -> &str {
    if text.len() >= "<speak></speak>".len()
        && text.starts_with("<speak>")
        && text.ends_with("</speak>")
    {
        return &text["<speak>".len()..text.len() - "</speak>".len()];
    }
    return text;
}

/// Removes every `<mark name="..."/>` index marker in one left-to-right pass.
///
/// What:
///      `fn remove_speechd_marks(text: &str) -> String`.
/// Why:
///       `speech-dispatcher` inserts `<mark name="__spd_N"/>` at sentence boundaries,
///  and a client speaking SSML such as Orca inserts its own `<mark name="offset"/>` tags;
///  neither is a spoken word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeIndexMarks(text: string): string {
///   let out = ''; let pos = 0;
///   while ((i = text.indexOf('<mark name="', pos)) !== -1) {
///     out += text.slice(pos, i);
///     const end = text.indexOf('/>', i);
///     if (end === -1) return out + text.slice(i);
///     pos = end + 2;
///   }
///   return out + text.slice(pos);
/// }
/// ```
fn remove_speechd_marks(text: &str) -> String {
    /// What:
    ///      `const MARKER: &str = "<mark name=\"";` is the opening bytes of every
    ///  speech-dispatcher index marker tag.
    /// Why:
    ///       Searching for this fixed prefix finds each marker without parsing markup.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const MARKER = '<mark name="';
    /// ```
    const MARKER: &str = "<mark name=\"";
    let mut cleaned = String::with_capacity(text.len());
    let mut position = 0;
    loop {
        let Some(relative) = text[position..].find(MARKER) else {
            cleaned.push_str(&text[position..]);
            return cleaned;
        };
        let start = position + relative;
        cleaned.push_str(&text[position..start]);
        let Some(tag_end_relative) = text[start..].find("/>") else {
            cleaned.push_str(&text[start..]);
            return cleaned;
        };
        position = start + tag_end_relative + "/>".len();
    }
}

/// Decodes the three entities `speech-dispatcher` uses in plain-text mode.
///
/// What:
///      `fn unescape_text_mode_entities(text: &str) -> String`.
/// Why:
///       `insert_index_marks` in `speech-dispatcher` escapes literal `&`,
///      `<`,
///      and `>` when the
///  message is not SSML;
///      decoding restores the client's characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unescapeEntities(text: string): string {
///   return text.replaceAll('&lt;', '<').replaceAll('&gt;', '>').replaceAll('&amp;', '&');
/// }
/// ```
fn unescape_text_mode_entities(text: &str) -> String {
    let mut decoded = String::with_capacity(text.len());
    let mut position = 0;
    loop {
        let Some(relative) = text[position..].find('&') else {
            decoded.push_str(&text[position..]);
            return decoded;
        };
        let start = position + relative;
        decoded.push_str(&text[position..start]);
        let rest = &text[start..];
        if rest.starts_with("&lt;") {
            decoded.push('<');
            position = start + "&lt;".len();
        } else if rest.starts_with("&gt;") {
            decoded.push('>');
            position = start + "&gt;".len();
        } else if rest.starts_with("&amp;") {
            decoded.push('&');
            position = start + "&amp;".len();
        } else {
            decoded.push('&');
            position = start + 1;
        }
    }
}

/// Tests for the shared event log encoding and cleanup.
#[cfg(test)]
#[path = "speech_record_log_tests.rs"]
mod tests;
