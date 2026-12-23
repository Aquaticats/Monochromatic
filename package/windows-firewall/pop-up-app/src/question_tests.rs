//! What:
//!     Tests for parsing and validating the question JSON line.
//! Why:
//!     The pop-up must accept the service's exact shape and print no answer for malformed input.
//! 
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('question', () => { ... });
//! ```

/// Import the connection and question types under test.
/// What:
///     `crate::question` holds `Question`,
/// `Connection` and `parse_line` from this crate's question module.
/// Why:
///     Tests construct expected values and parse fixture lines with them.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Question, Connection, parse_line } from './question';
/// ```
use crate::question::{
    Connection,
    Protocol,
    Question,
    parse_line,
};

/// What:
///     `const OUTGOING_LINE` is one complete outgoing question line used by tests.
/// Why:
///     It names every field exactly as the service sends it.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// const outgoingLine = '{"name":"cargo.exe",...}';
/// ```
const OUTGOING_LINE: &str = r#"{"name":"cargo.exe","path":"C:\\Users\\user\\.cargo\\bin\\cargo.exe","signer":"Rust Foundation","connection":{"protocol":"tcp","port":443,"address":"static.rust-lang.org"}}"#;

/// What:
///     `const INCOMING_LINE` is one complete visitor question line used by tests.
/// Why:
///     It has no signer and no address,
///     exercising both Optional/default paths.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// const incomingLine = '{"name":"javaw.exe",...}';
/// ```
const INCOMING_LINE: &str = r#"{"name":"javaw.exe","path":"C:\\Program Files\\Java\\bin\\javaw.exe","connection":{"direction":"incoming","port":25565}}"#;

/// What:
///     Checks that a question line parses with signer,
///     protocol,
///     address and port.
/// Why:
///     This is the main shape the service sends for a refused internet attempt.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// test('outgoing line parses', () => { ... });
/// ```
#[test]
fn outgoing_line_parses_every_field() {
    // What: Parse the fixture line into the typed question.
    // Why: The assertions read each field from the parsed value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const question = parseLine(outgoingLine);
    // ```
    let question = parse_line(OUTGOING_LINE).expect("outgoing line should parse");
    // What: Compare every field with the known fixture values.
    // Why: A swapped or dropped field would change the window and answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(question.name).toBe('cargo.exe');
    // ```
    assert_eq!(question.name, "cargo.exe");
    assert_eq!(question.path, r"C:\Users\user\.cargo\bin\cargo.exe");
    assert_eq!(question.signer.as_deref(), Some("Rust Foundation"));
    assert_eq!(
        question.connection,
        Connection {
            protocol: Protocol::Tcp,
            port: 443,
            address: "static.rust-lang.org".to_string(),
        }
    );
}

/// What:
///     Checks that a null signer parses as no signer.
/// Why:
///     JSON services often send an explicit null instead of omitting the field.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// test('null signer', () => { ... });
/// ```
#[test]
fn null_signer_parses_as_none() {
    // What: Build a line with an explicit null signer.
    // Why: Both absent and null must mean "Not signed.".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = '{"name":"a.exe","path":"C:\\\\a.exe","signer":null,...}';
    // ```
    let line = r#"{"name":"a.exe","path":"C:\\a.exe","signer":null,"connection":{"protocol":"tcp","port":80,"address":"1.2.3.4"}}"#;
    // What: Parse the line and inspect the signer field.
    // Why: The window uses the absent signer to show "Not signed.".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(parseLine(line).signer).toBeUndefined();
    // ```
    let question = parse_line(line).expect("null signer should parse");
    assert_eq!(question.signer, None);
}

/// What:
///     Checks that a question round-trips through its JSON form unchanged.
/// Why:
///     Tests and future tools rely on the field names staying stable.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// test('round trip', () => { ... });
/// ```
#[test]
fn question_round_trips_through_json() {
    // What: Parse the outgoing fixture and serialize it back.
    // Why: The second parse must produce the same value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = parseLine(outgoingLine); const text = JSON.stringify(first);
    // ```
    let first = parse_line(OUTGOING_LINE).expect("outgoing line should parse");
    // What: Serialize the question value into JSON text.
    // Why: The round trip checks field names and optional handling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = JSON.stringify(first);
    // ```
    let text = serde_json::to_string(&first).expect("a question serializes");
    // What: Parse the serialized text again.
    // Why: The result must equal the original typed value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const second = parseLine(text);
    // ```
    let second: Question = parse_line(&text).expect("serialized question should parse");
    // What: Compare the two typed questions.
    // Why: Any rename or dropped field would break equality.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(second).toEqual(first);
    // ```
    assert_eq!(second, first);
}

/// What:
///     Checks that empty and malformed lines are refused without a question.
/// Why:
///     The run must exit with the no-answer status instead of opening a window.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// test('malformed lines refused', () => { ... });
/// ```
#[test]
fn empty_and_malformed_lines_are_refused() {
    // What: Feed an empty line, a blank line and a broken object.
    // Why: All three must fail before the window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of ['', '\r\n', '{', '{"name":1}']) expect(() => parseLine(line)).toThrow();
    // ```
    assert!(parse_line("").is_err());
    assert!(parse_line("\r\n").is_err());
    assert!(parse_line("{").is_err());
    assert!(parse_line(r#"{"name":1}"#).is_err());
}

/// What:
///     Checks that semantic validation refuses empty names,
///     empty paths,
///     port zero and blank outgoing addresses.
/// Why:
///     These values cannot produce a meaningful window or firewall rule.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// test('semantic validation', () => { ... });
/// ```
#[test]
fn invalid_field_values_are_refused() {
    // What: Use one fixture with each field replaced by an impossible value.
    // Why: Each rejection is its own promise about the input contract.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(parseLine(emptyName)).toThrow(); ...
    // ```
    let empty_name = r#"{"name":"","path":"C:\\a.exe","connection":{"protocol":"tcp","port":80,"address":"1.2.3.4"}}"#;
    let empty_path = r#"{"name":"a.exe","path":"","connection":{"protocol":"tcp","port":80,"address":"1.2.3.4"}}"#;
    let zero_port = r#"{"name":"a.exe","path":"C:\\a.exe","connection":{"protocol":"tcp","port":0,"address":"1.2.3.4"}}"#;
    let blank_address = r#"{"name":"a.exe","path":"C:\\a.exe","connection":{"protocol":"tcp","port":80,"address":""}}"#;
    assert!(parse_line(empty_name).is_err());
    assert!(parse_line(empty_path).is_err());
    assert!(parse_line(zero_port).is_err());
    assert!(parse_line(blank_address).is_err());
}

/// What:
///     Checks that an outgoing line with a trailing newline is accepted.
/// Why:
///     Standard input lines end with a line ending that is not part of JSON.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// test('newline trimmed', () => { ... });
/// ```
#[test]
fn trailing_line_ending_is_ignored() {
    // What: Append a Windows line ending to the fixture line.
    // Why: The service writes one line and standard input keeps the ending.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = outgoingLine + '\r\n';
    // ```
    let line = format!("{OUTGOING_LINE}\r\n");
    // What: Parse the line and check the name survived.
    // Why: Trimming the ending must not cut any JSON content.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(parseLine(line).name).toBe('cargo.exe');
    // ```
    let question = parse_line(&line).expect("line with line ending should parse");
    assert_eq!(question.name, "cargo.exe");
}

/// What:
///     Checks that the question carries the connection protocol tcp or udp.
/// Why:
///     A rule narrowed to a port needs the protocol it applies to.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// test('question carries protocol', () => { ... });
/// ```
#[test]
fn question_carries_the_connection_protocol() {
    // What: Parse a final-form question with protocol tcp.
    // Why: The protocol must survive parsing and serialize back under its name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const q = parseLine(tcpJson); const text = JSON.stringify(q);
    // ```
    let line = r#"{"name":"cargo.exe","path":"C:\\cargo.exe","connection":{"protocol":"tcp","port":443,"address":"20.42.65.92"}}"#;
    let question = parse_line(line).expect("tcp question parses");
    let text = serde_json::to_string(&question).expect("a question serializes");
    assert!(text.contains(r#""protocol":"tcp""#));
}

/// What:
///     Checks that the incoming visitor form is refused.
/// Why:
///     The pop-up asks only about outgoing attempts;
///     visitors belong to the list and wfwc open.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// test('incoming form refused', () => { ... });
/// ```
#[test]
fn incoming_visitor_question_is_refused() {
    // What: Feed the old visitor question form to the parser.
    // Why: No window should open for a stranger's incoming attempt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(() => parseLine(incomingLine)).toThrow();
    // ```
    assert!(parse_line(INCOMING_LINE).is_err());
}

/// What:
///     Checks that the removed waiting field is refused.
/// Why:
///     One question at a time means no program waits behind this one.
/// 
/// In TS you'd write (pseudocode):
/// ```ts
/// test('waiting field refused', () => { ... });
/// ```
#[test]
fn waiting_field_is_refused() {
    // What: Feed a question that still carries a waiting count.
    // Why: The removed field must not slip into the new protocol unnoticed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(() => parseLine(lineWithWaiting)).toThrow();
    // ```
    let line = r#"{"name":"a.exe","path":"C:\\a.exe","connection":{"direction":"outgoing","protocol":"tcp","port":443,"address":"1.2.3.4"},"waiting":2}"#;
    assert!(parse_line(line).is_err());
}
