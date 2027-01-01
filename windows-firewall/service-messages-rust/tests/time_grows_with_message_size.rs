//! What:
//!  Times reading one service reply body that carries a list of refused programs,
//!  at two list sizes,
//!  and fails when the time grows much faster than the list.
//! Why:
//!  A command waits for a reply whose length is the service's number of refused programs today,
//!  which the command does not choose;
//!  a decoder that read the body again for each entry would pass every correctness test
//!  and only slow down on the busiest day.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // time-grows-with-message-size.unit.test.ts
//! ```

// What:     `#![cfg(unix)]` keeps this whole file out of other systems' builds,
//           because the measuring crate reads the thread's processor clock, which Unix has.
// Why:      The repository's growth helper is compiled on Unix only.
//
// In TS you'd write (pseudocode):
// ```ts
// if (process.platform !== 'win32') { /* ... */ }
// ```
#![cfg(unix)]

use monochromatic_empty_home as _;

/// Import the repository's growth measurement.
/// What:
///     `assert_time_grows_linearly` times one function at two input sizes,
///     four times apart,
///     in turns on the thread's processor clock,
///     and fails the test when the larger size takes more than eight times the smaller.
/// Why:
///     The number of entries one reply carries is the input size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertTimeGrowsLinearly } from '@monochromatic-dev/time-growth-with-input-size';
/// ```
use monochromatic_time_growth_with_input_size::assert_time_grows_linearly;
/// Import the hiding of a value from the optimiser.
/// What:
///     `black_box(x)` returns `x` while telling the compiler to assume the value is used.
/// Why:
///     The decoded reply must not be skipped as unread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::hint::black_box;
/// Import the Windows path and direction the refused entries carry.
/// What:
///     `Direction` says whether traffic left or arrived at this PC,
///     and `WindowsPath` is a Windows path whose equality ignores letter case.
/// Why:
///     Every refused entry names a program path and a direction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Direction, WindowsPath } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::{
    Direction,
    WindowsPath,
};
/// Import the reply types,
/// encoder and decoder at the crate root.
/// What:
///     `ServerMessage` wraps one reply with the protocol version,
///     `Reply::Stopped` carries `StoppedView` and its `StoppedEntry` rows,
///     `RefusalProtocol` names TCP or UDP,
///     `PROTOCOL_VERSION` is the version this build speaks,
///     and `encode_server_message` and `decode_server_message` turn between the value and bounded JSON bytes.
/// Why:
///     The test encodes a materially sized reply once and times decoding the same bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PROTOCOL_VERSION, RefusalProtocol, Reply, ServerMessage, StoppedEntry, StoppedView, decodeServerMessage, encodeServerMessage } from '../src/index.ts';
/// ```
use wfwc_service_messages::{
    PROTOCOL_VERSION,
    RefusalProtocol,
    Reply,
    ServerMessage,
    StoppedEntry,
    StoppedView,
    decode_server_message,
    encode_server_message,
};

/// What:
///     The first number of refused entries the measurement starts from.
///     `usize` is the whole number type for counts (its siblings are `u32` and `u64`).
/// Why:
///     The helper doubles it until the quickest run takes long enough to time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_ENTRY_COUNT = 500;
/// ```
const FIRST_ENTRY_COUNT: usize = 500;

/// What:
///     One sized input:
///     the encoded reply bytes and the entry count they carry.
/// Why:
///     The timed closure decodes the bytes and checks the entry count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MessageInput = { bytes: Uint8Array; count: number };
/// ```
struct MessageInput {
    /// The JSON body of one server message.
    bytes: Vec<u8>,
    /// How many refused entries the body carries.
    count: usize,
}

/// What:
///     Builds one stopped-list reply with `count` distinct refused entries and encodes it.
/// Why:
///     A reply carries as many entries as the service found today,
///     which is a size the caller does not choose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function messageInput(count: number): MessageInput
/// ```
fn message_input(count: usize) -> MessageInput {
    // What:     `(0..count).map(...).collect()` builds one owned entry per index.
    // Why:      Every entry has a distinct program path so the body does not collapse by repetition.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries: StoppedEntry[] = Array.from({ length: count }, (_, index) => entry(index));
    // ```
    let entries: Vec<StoppedEntry> = (0..count)
        .map(|index: usize| {
            // `format!` builds the distinct program path for this index.
            let program: String = format!(r"C:\programs\app{index:05}.exe");
            return StoppedEntry {
                program: WindowsPath::new(program.as_str()),
                direction: Direction::Outgoing,
                port: 443,
                protocol: RefusalProtocol::Tcp,
                ports: vec![443],
                ports_truncated: false,
                refused_count: 1,
                last_time: String::from("2026-12-25T12:00:00Z"),
                remote_address: String::from("192.0.2.1"),
                blocked_by_rule: None,
                nobody_answered: false,
            };
        })
        .collect();
    // `ServerMessage` wraps the stopped list with this build's protocol version.
    let message: ServerMessage = ServerMessage {
        version: PROTOCOL_VERSION,
        reply: Reply::Stopped {
            list: StoppedView {
                recording: false,
                today: String::from("2026-12-25"),
                entries,
                left_out_count: 0,
            },
        },
    };
    // `encode_server_message` checks the size limit and serializes the reply.
    let bytes: Vec<u8> =
        encode_server_message(&message).expect("the stopped list fits one message");
    return MessageInput {
        bytes,
        count,
    };
}

/// What:
///     Times reading one stopped-list reply,
///     at one entry count and at four times that count.
/// Why:
///     A decoder that did work for every pair of entries would show here.
///     On 2026-12-25,
///     five runs on a rented Google Cloud machine (4 vCPUs,
///     c3-standard-4,
///     16 GiB,
///     Intel Xeon Platinum 8481C CPU @ 2.70 GHz) measured growth of 3.97 to 4.01 times for four times the entries;
///     the helper's shared limit is eight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('reading a stopped list grows with the entries it carries', () => { ... });
/// ```
#[test]
fn reading_a_stopped_list_grows_with_the_entries_it_carries() {
    assert_time_grows_linearly(
        "many refused programs, one stopped-list message body",
        FIRST_ENTRY_COUNT,
        message_input,
        |input: &mut MessageInput| {
            // What:     `decode_server_message` checks the body's size and version and parses its JSON.
            // Why:      That is the read the command waits for on its reply.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const decoded = decodeServerMessage(input.bytes);
            // ```
            let decoded: ServerMessage =
                decode_server_message(input.bytes.as_slice()).expect("the stopped list decodes");
            // What:     `match` reads the reply kind and binds the stopped list.
            // Why:      The decoded body must carry every entry the builder encoded.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (decoded.reply.kind !== 'stopped') throw new Error('wrong reply kind');
            // ```
            match &decoded.reply {
                Reply::Stopped {
                    list,
                } => {
                    assert_eq!(list.entries.len(), input.count);
                }
                _ => panic!("the decoded reply is not a stopped list"),
            }
            // `black_box` keeps the reply alive so the compiler cannot skip decoding.
            black_box(decoded);
        },
    );
}
