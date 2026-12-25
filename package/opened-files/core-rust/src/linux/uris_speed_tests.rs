//! What:
//!  The reader of `file:` addresses is timed at two lengths of one address and at two
//!  numbers of addresses in an `Open` call,
//!  and each test fails when the time grows much faster than the input.
//! Why:
//!  A later start waits while the holder decodes the addresses it sent,
//!  and a name whose every byte is written as `%XX` is the longest address for that name.
//!  A reader that rescans the address or the list for every byte or address would pass every
//!  correctness test and only slow down on the largest selection a person opens.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // uris-speed.unit.test.ts
//! ```

/// Imports the decoding of the whole address list of one `Open` call.
/// What:
///     `open_of` turns the call's addresses into paths and reads its activation token.
/// Why:
///     The number test times the reader of many addresses through this call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openOf } from './application_service';
/// ```
use super::super::application_service::open_of;
/// Imports the reader of one address.
/// What:
///     `path_of_file_uri` turns one `file:` address into the path it names.
/// Why:
///     The length test times this reader alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pathOfFileUri } from './uris';
/// ```
use super::path_of_file_uri;
/// Imports the shared growth measurement.
/// What:
///     `assert_time_grows_linearly` times a function at two input sizes in turns on the thread's
///     processor clock and fails when the larger input took more than eight times the smaller
///     for four times the input.
/// Why:
///     It is the repository's helper for a function over large input;
///     `package/time-growth-with-input-size/core-rust/README.md` records its measured spread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { expectLinearTimeGrowth } from '@monochromatic-dev/test-harness-core-expect';
/// ```
use monochromatic_time_growth_with_input_size::assert_time_grows_linearly;
/// Imports the unordered map of the call's platform data.
/// What:
///     `HashMap` is an unordered map from keys to values,
///     the sibling of the sorted `BTreeMap`.
/// Why:
///     `open_of` reads the activation token from such a map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HashMap<K, V> = Map<K, V>;
/// ```
use std::collections::HashMap;
/// Imports the hide-from-the-optimiser function.
/// What:
///     `black_box(value)` returns its argument while telling the compiler to assume the value
///     is observed,
/// so the timed work is not removed as unused.
/// Why:
///     A decoded address nobody reads could be skipped and look infinitely fast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::hint::black_box;
/// Imports the borrowed path type.
/// What:
///     `PathBuf` is an owned file path,
///     the sibling of the borrowed `Path`.
/// Why:
///     Each decoded address arrives as a `PathBuf`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;
/// Imports the owned variant type of a received platform-data value.
/// What:
///     `OwnedVariant` is one D-Bus value of any type that owns its data.
/// Why:
///     The platform-data map of `open_of` holds such values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OwnedVariant = string | number | boolean | unknown[];
/// ```
use zbus::OwnedVariant;

/// What:
///     How many `%C3%BC` escapes the length test starts with.
///     `usize` is the whole number type sized for counting,
///     the sibling of `u32` and `u64`.
/// Why:
///     The helper doubles a first size until the quickest run takes at least 250 microseconds.
///     One thousand escaped letters is already near that length in an unoptimised build
///     and keeps the timed addresses small enough for the processor's nearer memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_ESCAPE_COUNT = 1000;
/// ```
const FIRST_ESCAPE_COUNT: usize = 1_000;

/// What:
///     How many addresses the number test starts with.
/// Why:
///     The helper doubles it until one run of `open_of` takes at least 250 microseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_ADDRESS_COUNT = 200;
/// ```
const FIRST_ADDRESS_COUNT: usize = 200;

/// What:
///     One address whose whole file name is escaped,
///     `%C3%BC` being the UTF-8 bytes of `ü` written as two percent escapes.
/// Why:
///     It makes every address of the number test take the escape-reading path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ESCAPED_ADDRESS = "file:///music/%C3%BC.flac";
/// ```
const ESCAPED_ADDRESS: &str = "file:///music/%C3%BC.flac";

/// What:
///     Times `path_of_file_uri` on addresses of one repeated all-escaped name,
///     at one length and at four times that length.
/// Why:
///     A name of only characters that are written escaped is the longest address for one name,
///     and every three bytes of it go through the hex reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test("reads a longer escaped address in proportion to its length", () => { ... });
/// ```
#[test]
fn the_address_reader_time_grows_with_the_length_of_an_all_escaped_name() {
    assert_time_grows_linearly(
        "a file address whose whole name is percent escapes",
        FIRST_ESCAPE_COUNT,
        // `escapes` is the number of `%C3%BC` groups; `repeat` builds the all-escaped name.
        |escapes: usize| return format!("file:///{}", "%C3%BC".repeat(escapes)),
        // What:     The timed closure borrows the address mutably as the helper requires,
        //           reads it once and hands the decoded value to `black_box`.
        // Why:      The result must not be thrown away by the compiler.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // (address) => { blackBox(pathOfFileUri(address)); }
        // ```
        |address: &mut String| {
            let decoded: Option<PathBuf> = path_of_file_uri(address.as_str());
            black_box(decoded);
        },
    );
}

/// What:
///     Times `open_of` on a list of all-escaped addresses,
///     at one number of addresses and at four times that number.
/// Why:
///     The holder decodes every address of one `Open` call;
///     work done per address against the whole list would show here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test("reads more escaped addresses in proportion to their number", () => { ... });
/// ```
#[test]
fn the_address_reader_time_grows_with_the_number_of_addresses() {
    // What:     An empty platform-data map, lent to every timed call.
    //           The type annotation names the map `open_of` expects.
    // Why:      No activation token is part of the number under test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const platform = new Map<string, OwnedVariant>();
    // ```
    let platform: HashMap<String, OwnedVariant> = HashMap::new();
    assert_time_grows_linearly(
        "a list of file addresses whose names are percent escapes",
        FIRST_ADDRESS_COUNT,
        // `count` addresses are all the same all-escaped address;
        // `to_string` gives each list entry its own owned string.
        |count: usize| {
            return vec![ESCAPED_ADDRESS.to_string(); count];
        },
        // What:     `open_of` takes ownership of the address list, so the closure clones the
        //           lent list before the timed call; the clone copies the list linearly.
        // Why:      The decode of the list is what may grow faster than the list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // (addresses) => { blackBox(openOf([...addresses], platform)); }
        // ```
        |addresses: &mut Vec<String>| {
            let opened = open_of(addresses.clone(), &platform);
            black_box(opened);
        },
    );
}
