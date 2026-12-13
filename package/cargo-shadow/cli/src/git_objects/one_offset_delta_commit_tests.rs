//! What:
//! The controls of the one delta shape this reader confirms,
//! and of the refusal it gives every other delta.
//! Why:
//! A real packed commit is the end-to-end control (`git_fallback_tests`),
//! and these are the cheaper half:
//! the wording a person reads in the command's log,
//! and the delta format's own refusals.
//! Every delta below is built here from the format Git's `gitformat-pack` describes,
//! not captured from a program's output,
//! and it is the unit under test rather than a stand-in for one.

/// What:
/// `PACK_TYPE_OFS_DELTA` is the entry type whose base is named by an offset in the same pack.
/// Why:
/// The other control requires the refusal to name this encoding.
use crate::git_objects::PACK_TYPE_OFS_DELTA;
/// What:
/// `PACK_TYPE_REF_DELTA` is the entry type whose base is named by object instead of by offset.
/// Why:
/// One control requires the refusal to name this encoding,
/// and the parent file only needs the offset kind.
use crate::git_objects::PACK_TYPE_REF_DELTA;

/// What:
/// `apply_delta` rebuilds an object from its base and a delta.
/// Why:
/// The controls below hand it deltas this file builds,
/// so the format's own checks are what fail when it accepts a wrong one.
use super::apply_delta;
/// What:
/// `delta_delegation` words the refusal a delta this reader does not confirm is answered with.
/// Why:
/// The warning a declined choice prints carries that text,
/// and these controls read the sentence it builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { deltaDelegation } from './one_offset_delta_commit.ts';
/// ```
use super::delta_delegation;

/// What:
/// `fn insert_delta(base_size: usize, bytes: &[u8]) -> Vec<u8>` builds a delta that inserts its bytes and states a base size.
/// Why:
/// One byte each way is the whole of an insert instruction,
/// so a control can build one without a pack.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function insertDelta(baseSize: number, bytes: number[]): number[] {
///   return [...varint(baseSize), ...varint(bytes.length), bytes.length, ...bytes];
/// }
/// ```
fn insert_delta(
    base_size: usize,
    bytes: &[u8],
) -> Vec<u8> {
    // What: `Vec::new()` builds an empty owned list (siblings: `&[T]`, a borrowed view; `[T; N]`, a fixed-size array).
    // Why: The delta is built one group at a time.
    let mut delta: Vec<u8> = Vec::new();
    // What: `varint(base_size)` writes the first stated size, the base's length.
    // Why: A delta states its base's length before anything else.
    delta.extend_from_slice(&varint(base_size));
    // What: `varint(bytes.len())` writes the second stated size, the result's length.
    // Why: The result's length is the number every instruction must add up to.
    delta.extend_from_slice(&varint(bytes.len()));
    // What: `u8::try_from(bytes.len())` makes the instruction byte, which carries the literal count itself.
    // Why: An insert instruction of fewer than 128 bytes needs no second byte.
    delta.push(u8::try_from(bytes.len()).expect("a short insert instruction"));
    // What: `extend_from_slice(bytes)` appends the literal bytes the instruction inserts.
    // Why: The result is exactly these bytes.
    delta.extend_from_slice(bytes);
    return delta;
}

/// What:
/// `fn varint(value: usize) -> Vec<u8>` writes one delta size the way Git's format states it:
/// seven bits per byte,
/// the low bits first,
/// and the high bit set on every byte but the last.
/// Why:
/// Both stated sizes use this encoding,
/// and a control must build the same bytes the format defines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function varint(value: number): number[] {
///   const out: number[] = [];
///   for (;;) { const group = value & 0x7f; value >>= 7; out.push(value === 0 ? group : group | 0x80); if (value === 0) return out; }
/// }
/// ```
fn varint(value: usize) -> Vec<u8> {
    // What: `Vec::new()` builds the empty byte list the groups are pushed into.
    // Why: The number of bytes a value needs is not known before the loop.
    let mut out: Vec<u8> = Vec::new();
    // What: `let mut rest: usize = value;` is the part of the number not yet written.
    // Why: Each pass writes the lowest seven bits and shifts the rest down.
    let mut rest: usize = value;
    loop {
        // What: `rest & 0x7f` takes the seven lowest bits of what is left.
        // Why: They are the next group, low first.
        let group: u8 = (rest & 0x7f) as u8;
        // What: `rest >>= 7;` moves the number down past the group just taken.
        // Why: The next pass writes the bits above it.
        rest >>= 7;
        if rest == 0 {
            // What: `out.push(group)` writes the last group with its high bit clear.
            // Why: A clear high bit tells the reader the number ended.
            out.push(group);
            // What: `return out;` hands back the groups written.
            // Why: Every bit of the value has been written.
            return out;
        }
        // What: `out.push(group | 0x80)` writes a group with its high bit set.
        // Why: A set high bit tells the reader another group follows.
        out.push(group | 0x80);
    }
}

/// What:
/// A control that a refused entry names its byte offset and its encoding,
/// for both encodings,
/// in the same words the command's warning prints.
/// Why:
/// The warning is the only account a run gives of why it started Git,
/// and a person repairing a repository reads the encoding there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the refusal names the offset and the encoding', () => {
///   expect(deltaDelegation(OFS_DELTA, 2692)).toContain('byte offset 2692');
/// });
/// ```
#[test]
fn the_refusal_names_the_offset_and_the_encoding() {
    // What: `let offset: u64 = 2692;` is the byte offset one control above saw in a real pack; any number would do here.
    // Why: The sentence must carry the number it is given, not one of its own.
    let offset: u64 = 2692;
    // What: `delta_delegation(PACK_TYPE_OFS_DELTA, offset)` words the refusal for a base named by offset.
    // Why: The control reads the two parts this sentence must carry.
    let offset_delta: String = delta_delegation(PACK_TYPE_OFS_DELTA, offset);
    // What: `assert!` checks a condition and stops the test when it does not hold.
    // Why: The warning's own words are what this control exists to keep.
    assert!(
        offset_delta.contains("OFS_DELTA") && offset_delta.contains(&format!("{offset}")),
        "{offset_delta}"
    );
    // What: `delta_delegation(PACK_TYPE_REF_DELTA, offset)` words the refusal for a base named by object.
    // Why: The other encoding is repaired differently, so its word must be the other one.
    let named_delta: String = delta_delegation(PACK_TYPE_REF_DELTA, offset);
    assert!(
        named_delta.contains("REF_DELTA") && named_delta.contains(&format!("{offset}")),
        "{named_delta}"
    );
    // What: `assert!` checks that the shared sentence names what Git must do.
    // Why: The reader is told the object is reconstructed by Git rather than refused as a non-commit.
    assert!(
        offset_delta.contains("Git must reconstruct the object to check whether it is a commit"),
        "{offset_delta}"
    );
}

/// What:
/// A control that a delta whose stated base size is not its base's length is refused,
/// and that a well-formed insert delta is applied.
/// Why:
/// The first number a delta states is the base it was built against,
/// and building the result from another base would produce bytes no name can confirm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a delta states its base length', () => {
///   expect(applyDelta(new Uint8Array(3), insertDelta(2, [1]), 16)).toBeUndefined();
///   expect(applyDelta(new Uint8Array(3), insertDelta(3, [1]), 16)).toEqual(new Uint8Array([1]));
/// });
/// ```
#[test]
fn a_delta_is_applied_only_over_the_base_length_it_states() {
    // What: `let base: [u8; 3] = [0, 0, 0];` is a fixed-size array of three bytes (siblings: `Vec<u8>`, a growable list; `&[u8]`, a borrowed view).
    // Why: The base only has to have a length for this control.
    let base: [u8; 3] = [0, 0, 0];
    // What: `let too_short: Vec<u8> = insert_delta(2, &[1]);` builds a delta that claims a two-byte base.
    // Why: It must be refused, because the base handed to it is three bytes long.
    let too_short: Vec<u8> = insert_delta(2, &[1]);
    // What: `assert_eq!(..., None)` requires the refusal.
    // Why: Applying it would be reading a delta built against another object.
    assert_eq!(apply_delta(&base, &too_short, 16), None);
    // What: `let right: Vec<u8> = insert_delta(3, &[1]);` builds a delta that claims the base it is handed.
    // Why: This is the positive control, without which the refusal above would pass for a broken applier.
    let right: Vec<u8> = insert_delta(3, &[1]);
    // What: `Some(vec![1])` is the present variant of `Option` holding the one byte the delta inserts.
    // Why: A last group of `1` is an insert instruction for one byte.
    assert_eq!(apply_delta(&base, &right, 16), Some(vec![1]));
}

/// What:
/// A control that a result larger than the limit the caller names is refused before it is built.
/// Why:
/// The limit is the reader's bound on one object's bytes,
/// and an entry above it is Git's to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a result above the limit is refused', () => {
///   expect(applyDelta(new Uint8Array(0), insertDelta(0, [1, 1]), 1)).toBeUndefined();
///   expect(applyDelta(new Uint8Array(0), insertDelta(0, [1]), 1)).toEqual(new Uint8Array([1]));
/// });
/// ```
#[test]
fn a_result_above_the_limit_is_refused() {
    // What: `let base: [u8; 0] = [];` is the empty base an all-insert delta names.
    // Why: An insert-only delta needs no bytes from its base.
    let base: [u8; 0] = [];
    // What: `insert_delta(0, &[1, 1])` builds a delta whose result is two bytes.
    // Why: A limit of one must refuse it.
    let too_long: Vec<u8> = insert_delta(0, &[1, 1]);
    assert_eq!(apply_delta(&base, &too_long, 1), None);
    // What: `insert_delta(0, &[1])` builds the same shape one byte long.
    // Why: The positive control proves the limit refuses on size and not on the delta's shape.
    let fitting: Vec<u8> = insert_delta(0, &[1]);
    assert_eq!(apply_delta(&base, &fitting, 1), Some(vec![1]));
}

/// Attempting to decode a distance wider than Git's file offset must
/// delegate.
/// The readable bytes after the prefix are not a substitute for
/// the high bits.
/// The short form also checks where the stream begins.
#[test]
fn an_offset_distance_must_fit_before_looking_up_its_base() {
    use std::io::Write as _;
    let mut pack =
        tempfile::tempfile_in(crate::test_scratch::scratch_root()).expect("a disposable pack");
    let group_bits = 7;
    let full_groups = u64::BITS.div_ceil(group_bits);
    let mut encoded = vec![0x80; usize::try_from(full_groups).expect("offset width")];
    encoded.push(1);
    let short = u64::try_from(encoded.len()).expect("offset after the long distance");
    encoded.extend_from_slice(&[0x80, 1]);
    pack.write_all(&encoded).expect("both distance encodings");
    assert_eq!(
        super::base_distance(&pack, short),
        Some(((1 << group_bits) + 1, short + 2))
    );
    assert_eq!(super::base_distance(&pack, 0), None);
}

/// Both instructions can refer to valid bytes and exceed the declared
/// result.
/// Accept exactly the same input once the stated size agrees.
#[test]
fn both_copy_and_insert_obey_the_remaining_result_size() {
    let base = b"ab";
    // Each instruction puts two bytes in the result. The copy uses offset
    // zero and the first length byte. The insert carries its own contents.
    for instruction in [b"\x90\x02".as_slice(), b"\x02ab".as_slice()] {
        let mut delta = vec![2, 1];
        delta.extend_from_slice(instruction);
        assert_eq!(apply_delta(base, &delta, base.len()), None);
        delta[1] = 2;
        assert_eq!(
            apply_delta(base, &delta, base.len()).as_deref(),
            Some(base.as_slice())
        );
    }
}
