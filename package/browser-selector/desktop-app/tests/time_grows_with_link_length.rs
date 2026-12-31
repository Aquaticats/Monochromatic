//! What:
//!  A link is text a web page chooses,
//!  and the picker's shared message format and request carry it between the client and the server.
//!  This test times writing and reading one such request at two lengths of the link,
//!  and fails when the time grows much faster than the link does.
//! Why:
//!  One pass over the bytes grows with the link's length,
//!  while work that walks the link for each byte grows with its square and only meets the longest links.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // time_grows_with_link_length.unit.test.ts
//! ```

// The measured clock exists on Unix only, so this file is empty elsewhere.
#![cfg(unix)]

use monochromatic_empty_home as _;

/// What:
///     `#[path = "..."] mod time_growth;` compiles the named file as a module of this test program,
///     as if its text stood here.
///     It is the one source file of `package/time-growth-with-input-size/core-rust`.
/// Why:
///     The shared test helper lives in its own package and is included from its source file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as timeGrowth from '../../../time-growth-with-input-size/core-rust/src/lib.ts';
/// ```
#[path = "../../../time-growth-with-input-size/core-rust/src/lib.rs"]
mod time_growth;

/// Import reading a message from memory.
/// What:
///     `read_message` of the shared message format.
/// Why:
///     The timed work reads the request back as the server does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readMessage } from '@monochromatic-dev/browser-selector-shared/messages';
/// ```
use browser_selector_shared_by_client_and_server::messages_between_client_and_server::read_message;
/// Import writing a message into memory.
/// What:
///     `write_message` of the shared message format.
/// Why:
///     The timed work writes the request as the client does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeMessage } from '@monochromatic-dev/browser-selector-shared/messages';
/// ```
use browser_selector_shared_by_client_and_server::messages_between_client_and_server::write_message;
/// Import the request's representation.
/// What:
///     `Request` of the shared crate.
/// Why:
///     The link travels as the request's argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Request } from '@monochromatic-dev/browser-selector-shared/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Request;
/// Import the operating system's text.
/// What:
///     `OsString` is owned text that need not be valid Unicode.
/// Why:
///     A request's fields hold operating-system text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsString;
/// Import the hiding of a value from the optimiser.
/// What:
///     `black_box(x)` returns `x` while telling the compiler to assume it is used.
/// Why:
///     The timed work must not be skipped because nobody reads its result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::hint::black_box;
/// Import reading from a byte slice.
/// What:
///     `Cursor` reads over a slice of bytes like a file.
/// Why:
///     `read_message` reads through `Read`,
/// and the buffer is memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Buffer` has a position.
/// ```
use std::io::Cursor;

/// What:
///     One request holding a link of some length,
///     and the bytes its message is written into.
///     `Vec<u8>` is an owned list of bytes.
/// Why:
///     Building the request is outside the timed call,
///     and the buffer keeps its capacity between runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LinkMessage = { request: Request; written: Uint8Array };
/// ```
struct LinkMessage {
    /// The request whose only argument is the link.
    request: Request,
    /// The buffer the request is written into.
    written: Vec<u8>,
}

/// What:
///     The link's fixed start.
///     `&str` is borrowed text built into this test.
/// Why:
///     The varying part is what a web page chooses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LINK_START = 'https://example.test/';
/// ```
const LINK_START: &str = "https://example.test/";

/// What:
///     The number of bytes of the link to start timing at,
///     which the helper doubles until one run is long enough to time.
///     `usize` is the whole number type for lengths.
/// Why:
///     The helper's shortest trusted time is a quarter of a millisecond,
///     and all passes over a link of this length take longer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_LINK_LENGTH = 65536;
/// ```
const FIRST_LINK_LENGTH: usize = 64 * 1_024;

/// How often one measured run writes and reads its link.
/// What:
///     A whole number,
///     the count of passes over the same link.
/// Why:
///     One pass over the first link takes about a hundredth of a millisecond,
///     too short for the growth helper,
///     which would double the link until a pass took a quarter of one:
///     links of 4 and 16 MiB.
///     Their copies do not both fit the processor's cache,
///     so copying memory alone takes 9 to 12 times as long for four times the bytes
///     (measured 2026-12-26 with nothing but `memcpy`),
///     and the test failed on GitHub's machines with code that makes one pass.
///     Many passes over the first link are long enough,
///     and both lengths stay inside the cache,
///     where the same copying takes 4.3 times as long.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PASSES_OVER_ONE_LINK = 64;
/// ```
const PASSES_OVER_ONE_LINK: usize = 64;

/// What:
///     Builds the request whose link has `link_length` bytes and an empty write buffer.
///     `usize` is the whole number type for lengths.
/// Why:
///     `make_input` asks for a fresh input outside the timed call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linkMessageOf(linkLength: number): LinkMessage
/// ```
fn link_message_of(link_length: usize) -> LinkMessage {
    // What:     `str::repeat` copies the text `link_length` times; `format!` joins the start and the repeated
    //           part; `OsString::from` turns it into a request argument.
    // Why:      The link's length is the size the growth helper doubles.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const link = LINK_START + 'a'.repeat(linkLength);
    // ```
    let link: OsString = OsString::from(format!("{}{}", LINK_START, "a".repeat(link_length)));
    // The request with the link as its one argument.
    let request = Request {
        build_id: b"a build".to_vec(),
        desktop_session: OsString::from("/run/user/1000/wayland-0"),
        focus_permission: OsString::new(),
        current_folder: OsString::from("/home/person"),
        arguments: vec![link],
    };
    // `Vec::new()` is an empty byte buffer; with the request it is the input of the measurement.
    return LinkMessage {
        request,
        written: Vec::new(),
    };
}

/// What:
///     A link of a length a web page chooses,
///     written as a request message and read back as the server reads it,
///     takes time that grows with the link's length.
/// Why:
///     The link is the one part of a request whose length a web page controls,
///     so this work must stay one pass over its bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('writes and reads a link in time that grows with its length', () => { });
/// ```
#[test]
fn writing_and_reading_a_link_grows_with_its_length() {
    // What:     `time_growth::assert_time_grows_linearly` measures the closure at two sizes, one four times the
    //           other, and fails when the time grows faster than the helper allows.
    // Why:      The shared helper owns the sizes, the rounds and the bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assertTimeGrowsLinearly('a link through the picker request and message', FIRST_LINK_LENGTH, linkMessageOf, run);
    // ```
    time_growth::assert_time_grows_linearly(
        "a link written into a picker request message and read back",
        FIRST_LINK_LENGTH,
        link_message_of,
        |message: &mut LinkMessage| {
            // What:     `for _pass in 0..PASSES_OVER_ONE_LINK` runs the block that many times.
            // Why:      The passes together are long enough to time while the link stays short.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let pass = 0; pass < PASSES_OVER_ONE_LINK; pass += 1) { ... }
            // ```
            for _pass in 0..PASSES_OVER_ONE_LINK {
                // What:     `.clear()` keeps the buffer's memory and sets its length to zero; `to_fields()` lends the
                //           request's fields; `write_message` writes them into the buffer.
                // Why:      Writing the request is one of the two passes over the link.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // message.written.clear();
                // writeMessage(message.written, message.request.toFields());
                // ```
                message.written.clear();
                let lent_fields = message.request.to_fields();
                write_message(&mut message.written, &lent_fields)
                    .expect("the request fits a message");
                // What:     `Cursor::new(&message.written[..])` reads over the bytes just written; `read_message`
                //           reads the fields; `Request::from_fields` turns them back into a request.
                // Why:      Reading the request is the other pass, and the server does it for every link.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const received = readMessage(new Cursor(message.written));
                // const request = Request.fromFields(received);
                // blackBox(request);
                // ```
                let mut reader = Cursor::new(message.written.as_slice());
                let received_fields = read_message(&mut reader)
                    .expect("the message reads")
                    .expect("the message is complete");
                let request =
                    Request::from_fields(received_fields).expect("the request fields decode");
                black_box(request);
            }
        },
    );
}
