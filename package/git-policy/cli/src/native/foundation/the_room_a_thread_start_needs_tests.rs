//! What:
//!  The room's two answers and the sentence a refused start says:
//!  whether a start fits,
//!  and every figure of the words the person reads.
//! Why:
//!   The sentence is the whole answer to "what could not be got and under which limit",
//!  so each figure in it is checked against the input that produced it rather than against a copy of the text.
//!  The room itself is not held to a limit here:
//!  a test process that lowered its own `RLIMIT_AS` could not run the assertions that follow,
//!  and the end under a real limit is what the executable's own controls hold
//!  (`fault_limits::a_memory_limit_close_to_exhaustion_on_the_wrapper_leaves_a_recoverable_repository`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(aStartFits(room)).toBe(room === undefined || room >= threadVirtualBytes);
//! ```

use super::{
    a_start_fits,
    kibibytes,
    the_text_of_a_measured_limit,
};
use crate::runtime_plan::THREAD_VIRTUAL_BYTES;

/// One mebibyte, the unit a person sets an address-space limit by.
const MEBIBYTE: u64 = 1 << 20;

/// One kibibyte, the unit `ulimit -v` takes.
const KIBIBYTE: u64 = 1024;

/// What a limit a person might set is,
/// named for the case that reads it.
fn a_limit_of_mebibytes(count: u64) -> u64 {
    return count * MEBIBYTE;
}

/// What:
///  No limit leaves every start to the system,
///  and a limit is enough exactly from the size one start takes.
/// Why:
///  One byte under the size of a start is the case that ends the process:
///  the kernel maps the stack and the signal stack does not fit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const limit of [0, need - 1, need, need + 1, undefined]) { expect(aStartFits(limit)); }
/// ```
#[test]
fn a_start_fits_exactly_from_the_size_one_start_takes() {
    assert!(
        a_start_fits(None),
        "a run with no address-space limit may start every thread it asks for"
    );
    assert!(!a_start_fits(Some(0)), "no room at all holds no start");
    assert!(
        !a_start_fits(Some(THREAD_VIRTUAL_BYTES - 1)),
        "one byte under the size one start takes is the case that ends the process inside the standard library"
    );
    assert!(
        a_start_fits(Some(THREAD_VIRTUAL_BYTES)),
        "the size one start takes holds that start"
    );
    assert!(
        a_start_fits(Some(u64::MAX)),
        "a room larger than any limit holds a start"
    );
}

/// What:
///  Every figure of the sentence is the figure the limit and the mapping give,
///  and the sentence names what could not be got.
/// Why:
///   A person acts on the limit and on what is left of it,
///  and a figure copied from another case would send them to the wrong one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = theTextOfAMeasuredLimit('wait for the step', 64 << 20, 63 << 20);
/// expect(text).toContain('wait for the step'); expect(text).toContain('65536 KiB');
/// ```
#[test]
fn the_sentence_names_the_limit_the_mapping_the_room_and_the_need() {
    let limit: u64 = a_limit_of_mebibytes(64);
    let mapped: u64 = a_limit_of_mebibytes(63);
    let text: String = the_text_of_a_measured_limit("wait for the step", limit, mapped);
    assert!(
        text.contains("wait for the step"),
        "the sentence says what could not be got: {text}"
    );
    assert!(
        text.contains(format!("is {} KiB", kibibytes(limit)).as_str()),
        "the sentence names the limit in the unit `ulimit -v` takes ({} KiB): {text}",
        kibibytes(limit)
    );
    assert!(
        text.contains(format!("maps {} KiB", kibibytes(mapped)).as_str()),
        "the sentence names what of the limit is already mapped ({} KiB): {text}",
        kibibytes(mapped)
    );
    assert!(
        text.contains(format!("leaves {} KiB", kibibytes(limit - mapped)).as_str()),
        "the sentence names what is left ({} KiB): {text}",
        kibibytes(limit - mapped)
    );
    assert!(
        text.contains(
            format!(
                "the {} KiB one thread's stack and its alternate signal stack take",
                THREAD_VIRTUAL_BYTES.div_ceil(KIBIBYTE)
            )
            .as_str()
        ),
        "the sentence names the size one start takes: {text}"
    );
    assert!(
        text.contains("`ulimit -v`"),
        "the sentence names the limit's own switch for the person: {text}"
    );
}

/// What:
///  A limit smaller than what is already mapped leaves no room rather than a negative one.
/// Why:
///  The subtraction is a `u64`,
///  and a wrap would report a room larger than the whole limit,
///  which reads as a start that fits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theTextOfAMeasuredLimit('x', 1 << 20, 2 << 20)).toContain('leaves 0 KiB');
/// ```
#[test]
fn a_mapping_beyond_the_limit_leaves_no_room() {
    let text: String =
        the_text_of_a_measured_limit("x", a_limit_of_mebibytes(1), a_limit_of_mebibytes(2));
    assert!(
        text.contains("leaves 0 KiB"),
        "a limit under the size already mapped leaves no room: {text}"
    );
}

/// What:
///  The need the sentence states is the size one start takes,
///  which is the one figure the sentence must not round down.
/// Why:
///  A person who closes a program to free exactly the stated figure must be freed enough.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(Math.ceil(threadVirtualBytes / 1024) * 1024).toBeGreaterThanOrEqual(threadVirtualBytes);
/// ```
#[test]
fn the_need_stated_is_never_under_the_size_one_start_takes() {
    let stated: u64 = THREAD_VIRTUAL_BYTES.div_ceil(KIBIBYTE) * KIBIBYTE;
    assert!(
        stated >= THREAD_VIRTUAL_BYTES,
        "the stated need ({stated} bytes) holds one start ({} bytes)",
        THREAD_VIRTUAL_BYTES
    );
    assert!(
        stated.saturating_sub(THREAD_VIRTUAL_BYTES) < KIBIBYTE,
        "the stated need ({stated} bytes) is the size one start takes ({} bytes) rounded up to its own unit and no more",
        THREAD_VIRTUAL_BYTES
    );
}
