//! What:
//!     Tests of the collection's scaling rule,
//!     stored bytes,
//!     width and length readers and every refusal.
//! Why:
//!     The bytes are what the caller keeps and reloads,
//!     and each refusal must leave the collection unchanged.

/// What:
///     `crate::{Error, Vectors}` are the refusal type and the collection under test,
///     imported through the crate root as a consumer does.
/// Why:
///     The tests exercise the same public names a caller uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Error, Vectors } from "./index.ts";
/// ```
use crate::{
    Error,
    Vectors,
};

/// What:
///     `#[test] fn scaling_to_bytes_divides_by_the_largest_absolute_number_multiplies_by_127_and_rounds_and_keeps_half_away_from_zero()` checks the brief's quantization.
/// Why:
///     The exact bytes a caller stores and reloads depend on this one formula.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it("scales to signed bytes", () => { /* exact byte expectations */ });
/// ```
#[test]
fn scaling_to_bytes_divides_by_the_largest_absolute_number_multiplies_by_127_and_rounds_half_away_from_zero()
 {
    // What:     `let mut vectors: Vectors = Vectors::new(4).expect("width four is valid");` makes an empty collection of width four.
    //     `expect(...)` unwraps the `Ok` value and panics with the message on `Err`.
    // Why:      The four-number cases below need a valid collection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const vectors = Vectors.new(4);
    // ```
    let mut vectors: Vectors = Vectors::new(4).expect("width four is valid");
    // What:     Adds [1.0, -0.5, 0.0, 0.25], whose largest absolute number is 1.0.
    // Why:      -0.5 * 127 is -63.5, and rounding halfway away from zero gives -64; 0.25 * 127 is 31.75 and rounds to 32.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // vectors.addF32([1.0, -0.5, 0.0, 0.25]);
    // ```
    let first: usize = vectors
        .add_f32(&[1.0, -0.5, 0.0, 0.25])
        .expect("a finite nonzero vector is accepted");
    // What:     Asserts the new vector got index zero.
    // Why:      The first added vector is at position zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(first).toBe(0);
    // ```
    assert_eq!(first, 0);
    // What:     Asserts the stored bytes are exactly 127, -64, 0 and 32.
    // Why:      These values show the division, times 127 and halfway rounding together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(vectors.bytesOf(0)).toEqual(new Int8Array([127, -64, 0, 32]));
    // ```
    assert_eq!(vectors.bytes_of(0), Some(&[127i8, -64, 0, 32][..]));
    // What:     Adds [-2.0, 1.0, 0.0, -0.5], whose largest absolute number is 2.0.
    // Why:      1.0 / 2.0 * 127 is 63.5 and -0.5 / 2.0 * 127 is -31.75, testing the negative maximum and another half.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const second = vectors.addF32([-2.0, 1.0, 0.0, -0.5]);
    // ```
    let second: usize = vectors
        .add_f32(&[-2.0, 1.0, 0.0, -0.5])
        .expect("the second finite nonzero vector is accepted");
    // What:     Asserts the second vector got index one.
    // Why:      Indices count additions from zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(second).toBe(1);
    // ```
    assert_eq!(second, 1);
    // What:     Asserts the second vector's stored bytes are -127, 64, 0 and -32.
    // Why:      This case shows a negative largest magnitude scales the sign as expected and rounds 63.5 up to 64.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(vectors.bytesOf(1)).toEqual(new Int8Array([-127, 64, 0, -32]));
    // ```
    assert_eq!(vectors.bytes_of(1), Some(&[-127i8, 64, 0, -32][..]));
}

/// What:
///     `#[test] fn stored_bytes_can_be_read_back_and_added_again_unchanged()` checks the round trip through `bytes_of` and `add_bytes`.
/// Why:
///     A caller's store keeps the bytes and reloads them without re-quantizing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it("reads bytes back and adds them again", () => { /* bytes -> bytes */ });
/// ```
#[test]
fn stored_bytes_can_be_read_back_and_added_again_unchanged() {
    // What:     Makes a small collection of width three and adds one `f32` vector.
    // Why:      Its stored bytes become the input to a second collection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = Vectors.new(3); source.addF32([1, -2, 0]); const bytes = source.bytesOf(0);
    // ```
    let mut source: Vectors = Vectors::new(3).expect("width three is valid");
    // What:     Adds [1.0, -2.0, 0.0] to the source collection.
    // Why:      The largest absolute number is two, giving bytes 64, -127 and 0.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // source.addF32([1.0, -2.0, 0.0]);
    // ```
    source
        .add_f32(&[1.0, -2.0, 0.0])
        .expect("a finite nonzero vector is accepted");
    // What:     `let stored: Vec<i8> = source.bytes_of(0).expect("index zero exists").to_vec();` borrows the stored slice and copies it into an owned `Vec<i8>`.
    //     `.to_vec()` makes the owned copy; the sibling `to_owned()` also exists.
    // Why:      The second collection is built from an owned copy representing the caller's saved bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stored = Array.from(source.bytesOf(0)!);
    // ```
    let stored: Vec<i8> = source.bytes_of(0).expect("index zero exists").to_vec();
    // What:     Makes a second collection of the same width and adds the stored bytes.
    // Why:      Loading bytes made before must produce the same row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reloaded = Vectors.new(3); const index = reloaded.addBytes(stored);
    // ```
    let mut reloaded: Vectors = Vectors::new(3).expect("width three is valid");
    // What:     Adds the saved bytes to the new collection.
    // Why:      The new collection should hold exactly the same bytes at index zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const index = reloaded.addBytes(stored);
    // ```
    let index: usize = reloaded
        .add_bytes(&stored)
        .expect("saved bytes of the collection's width are accepted");
    // What:     Asserts the loaded vector got index zero and its bytes equal the saved bytes.
    // Why:      The round trip must preserve every signed byte.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(index).toBe(0); expect(reloaded.bytesOf(0)).toEqual(stored);
    // ```
    assert_eq!(index, 0);
    assert_eq!(reloaded.bytes_of(0), Some(stored.as_slice()));
}

/// What:
///     `#[test] fn width_len_and_is_empty_describe_the_collection()` checks the three readers.
/// Why:
///     Callers use them to size queries and check a loaded set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it("reports width, length and emptiness", () => { /* reader checks */ });
/// ```
#[test]
fn width_len_and_is_empty_describe_the_collection() {
    // What:     Makes an empty collection of width three.
    // Why:      Checks the reader answers before and after one addition.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const vectors = Vectors.new(3);
    // ```
    let mut vectors: Vectors = Vectors::new(3).expect("width three is valid");
    // What:     Asserts the width, length and emptiness of the empty collection.
    // Why:      Width is fixed at construction and length is zero until a vector is added.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(vectors.width()).toBe(3); expect(vectors.len()).toBe(0); expect(vectors.isEmpty()).toBe(true);
    // ```
    assert_eq!(vectors.width(), 3);
    assert_eq!(vectors.len(), 0);
    assert!(vectors.is_empty());
    // What:     Adds one vector from bytes.
    // Why:      The length and emptiness must change after the addition.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // vectors.addBytes([1, 2, 3]);
    // ```
    vectors
        .add_bytes(&[1, 2, 3])
        .expect("three nonzero bytes are accepted");
    // What:     Asserts the length is now one and no longer empty.
    // Why:      One vector was added.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(vectors.len()).toBe(1); expect(vectors.isEmpty()).toBe(false);
    // ```
    assert_eq!(vectors.len(), 1);
    assert!(!vectors.is_empty());
}

/// What:
///     `#[test] fn a_width_of_zero_is_refused_by_both_constructors()` checks `Error::ZeroWidth`.
/// Why:
///     A zero-width vector has no largest absolute number and no cosine direction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it("refuses a width of zero", () => { /* both constructors */ });
/// ```
#[test]
fn a_width_of_zero_is_refused_by_both_constructors() {
    // What:     Asserts `new(0)` returns the zero-width refusal.
    // Why:      No vector could be added to a zero-width collection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(() => Vectors.new(0)).toThrow("zero-width");
    // ```
    assert_eq!(Vectors::new(0).err(), Some(Error::ZeroWidth));
    // What:     Asserts `with_capacity(0, 4)` returns the same refusal.
    // Why:      The capacity constructor applies the same width check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(() => Vectors.withCapacity(0, 4)).toThrow("zero-width");
    // ```
    assert_eq!(Vectors::with_capacity(0, 4).err(), Some(Error::ZeroWidth));
    // What:     Asserts the printed sentence is the clear width-zero message.
    // Why:      A caller printing the error reads what to fix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(String(Error.ZeroWidth)).toContain("at least one number");
    // ```
    assert!(Error::ZeroWidth.to_string().contains("at least one number"));
}

/// What:
///     `#[test] fn vectors_of_another_width_are_refused_with_both_widths()` checks `Error::WrongWidth` for both additions.
/// Why:
///     The one block's stride uses the collection's width,
///     and the caller sees both widths in the error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it("refuses another width", () => { /* both add methods */ });
/// ```
#[test]
fn vectors_of_another_width_are_refused_with_both_widths() {
    // What:     Makes a collection of width three and tries vectors of width two and four.
    // Why:      Both a shorter and a longer vector must be refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const vectors = Vectors.new(3);
    // ```
    let mut vectors: Vectors = Vectors::new(3).expect("width three is valid");
    // What:     Asserts a two-number `f32` vector is refused with expected three and got two.
    // Why:      The error names both widths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(vectors.addF32([1, 2])).toEqual({ kind: "wrong-width", expected: 3, got: 2 });
    // ```
    assert_eq!(
        vectors.add_f32(&[1.0, 2.0]),
        Err(Error::WrongWidth {
            expected: 3,
            got: 2,
        })
    );
    // What:     Asserts a four-number `f32` vector is likewise refused.
    // Why:      A longer vector cannot fit the collection's rows either.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(vectors.addF32([1, 2, 3, 4])).toEqual({ kind: "wrong-width", expected: 3, got: 4 });
    // ```
    assert_eq!(
        vectors.add_f32(&[1.0, 2.0, 3.0, 4.0]),
        Err(Error::WrongWidth {
            expected: 3,
            got: 4,
        })
    );
    // What:     Asserts a two-byte vector is refused by `add_bytes`.
    // Why:      The byte path checks the same width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(vectors.addBytes([1, 2])).toEqual({ kind: "wrong-width", expected: 3, got: 2 });
    // ```
    assert_eq!(
        vectors.add_bytes(&[1, 2]),
        Err(Error::WrongWidth {
            expected: 3,
            got: 2,
        })
    );
    // What:     Asserts the collection still holds no vector after the refusals.
    // Why:      A refused addition must not leave a partial row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(vectors.len()).toBe(0);
    // ```
    assert_eq!(vectors.len(), 0);
    // What:     Asserts the printed wrong-width message names both widths.
    // Why:      The caller sees what to change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(String(new Error("wrong-width"))).toContain("2"); // and "3"
    // ```
    let printed: String = Error::WrongWidth {
        expected: 3,
        got: 2,
    }
    .to_string();
    // What:     Checks the sentence contains both numbers.
    // Why:      Both widths are the useful part of the message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(printed).toContain("3"); expect(printed).toContain("2");
    // ```
    assert!(printed.contains('3') && printed.contains('2'));
}

/// What:
///     `#[test] fn non_finite_numbers_are_refused_with_their_position()` checks NaN and both infinities through `add_f32`.
/// Why:
///     No signed byte can hold NaN or an infinite scaling,
///     and the position tells the caller where the bad number is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it("refuses non-finite numbers", () => { /* NaN, +Inf, -Inf */ });
/// ```
#[test]
fn non_finite_numbers_are_refused_with_their_position() {
    // What:     Lists three vectors, each with one non-finite number at a known position.
    // Why:      Every non-finite kind must be refused before appending anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cases = [ [1, NaN, 0], [1, 0, Infinity], [1, 0, -Infinity] ];
    // ```
    let cases: [([f32; 4], usize); 3] = [
        ([1.0, f32::NAN, 0.0, 0.0], 1),
        ([1.0, 0.0, f32::INFINITY, 0.0], 2),
        ([1.0, 0.0, 0.0, f32::NEG_INFINITY], 3),
    ];
    // What:     Makes a collection of width four for the three cases.
    // Why:      The refusals must leave it empty each time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const vectors = Vectors.new(4);
    // ```
    let mut vectors: Vectors = Vectors::new(4).expect("width four is valid");
    // What:     `for (values, position) in cases` visits each case and its expected position.
    // Why:      Each case checks the variant and the position together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [values, position] of cases) { /* check refusal */ }
    // ```
    for (values, position) in cases {
        // What:     Asserts the addition returns `Error::NotFinite` with this case's position.
        // Why:      The caller learns which number of the vector was bad.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(vectors.addF32(values)).toEqual({ kind: "not-finite", position });
        // ```
        assert_eq!(
            vectors.add_f32(&values),
            Err(Error::NotFinite {
                position,
            })
        );
    }
    // What:     Asserts the collection still holds no vector after the refusals.
    // Why:      A refused vector must leave the collection unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(vectors.len()).toBe(0);
    // ```
    assert_eq!(vectors.len(), 0);
    // What:     Checks the printed message names the bad position.
    // Why:      The sentence tells the caller where to look.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(String(new Error("not-finite"))).toContain("2");
    // ```
    assert!(
        Error::NotFinite {
            position: 2,
        }
        .to_string()
        .contains('2')
    );
}

/// What:
///     `#[test] fn an_all_zero_vector_is_refused_from_numbers_and_from_bytes()` checks `Error::AllZero` for both additions.
/// Why:
///     A zero vector has no direction,
///     and both entry points must refuse it before mutating.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it("refuses an all-zero vector", () => { /* f32 and bytes */ });
/// ```
#[test]
fn an_all_zero_vector_is_refused_from_numbers_and_from_bytes() {
    // What:     Makes a collection of width three and tries all-zero numbers including negative zero.
    // Why:      Every representation of zero must be recognized as all zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const vectors = Vectors.new(3);
    // ```
    let mut vectors: Vectors = Vectors::new(3).expect("width three is valid");
    // What:     Asserts [0.0, -0.0, 0.0] is refused as all zero.
    // Why:      Negative zero has absolute value zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(vectors.addF32([0, -0, 0])).toEqual({ kind: "all-zero" });
    // ```
    assert_eq!(vectors.add_f32(&[0.0, -0.0, 0.0]), Err(Error::AllZero));
    // What:     Asserts three zero bytes are refused by `add_bytes`.
    // Why:      The byte path must also refuse a directionless row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(vectors.addBytes([0, 0, 0])).toEqual({ kind: "all-zero" });
    // ```
    assert_eq!(vectors.add_bytes(&[0, 0, 0]), Err(Error::AllZero));
    // What:     Asserts the collection is still empty and no bytes were appended.
    // Why:      The zero check runs before any mutation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(vectors.len()).toBe(0); expect(vectors.bytesOf(0)).toBeUndefined();
    // ```
    assert_eq!(vectors.len(), 0);
    assert_eq!(vectors.bytes_of(0), None);
    // What:     Checks the printed all-zero sentence says why it is refused.
    // Why:      The caller sees the zero vector has no direction.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(String(new Error("all-zero"))).toContain("no direction");
    // ```
    assert!(Error::AllZero.to_string().contains("no direction"));
}

/// What:
///     `#[test] fn absent_indices_are_none_and_an_unrepresentable_capacity_is_too_large()` checks `bytes_of` out of range and `Error::TooLarge`.
/// Why:
///     A caller looking up a missing row gets `None`,
///     and a width times count that overflows is refused before allocating.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it("returns none for absent indices and refuses a too-large capacity", () => { /* checks */ });
/// ```
#[test]
fn absent_indices_are_none_and_an_unrepresentable_capacity_is_too_large() {
    // What:     Makes an empty collection and reads index zero.
    // Why:      An empty collection has no row to lend.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const vectors = Vectors.new(2);
    // ```
    let vectors: Vectors = Vectors::new(2).expect("width two is valid");
    // What:     Asserts `bytes_of(0)` is `None`.
    // Why:      The index is outside the collection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(vectors.bytesOf(0)).toBeUndefined();
    // ```
    assert_eq!(vectors.bytes_of(0), None);
    // What:     Asks for a capacity whose width times two overflows `usize`.
    // Why:      `with_capacity` must return `TooLarge` rather than call the allocator with a wrapped size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(() => Vectors.withCapacity(Number.MAX_SAFE_INTEGER, 4)).toThrow("too-large");
    // ```
    let too_many: Result<Vectors, Error> = Vectors::with_capacity(usize::MAX / 2 + 1, 2);
    // What:     Asserts the result is the too-large refusal.
    // Why:      The multiplication overflows and is reported as a refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(tooMany).toEqual({ kind: "too-large" });
    // ```
    assert_eq!(too_many.err(), Some(Error::TooLarge));
    // What:     Checks the printed too-large message mentions memory.
    // Why:      The sentence tells the caller to ask for less.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(String(new Error("too-large"))).toContain("memory");
    // ```
    assert!(Error::TooLarge.to_string().contains("memory"));
}
