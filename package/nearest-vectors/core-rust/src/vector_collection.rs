//! What:
//!     The collection of vectors of one width held in one block of signed bytes.
//!     A vector is added from `f32` numbers by scaling each to a signed byte,
//!     or from signed bytes made that way before,
//!     and its bytes can be read back.
//! Why:
//!     One byte per number keeps 104969 vectors of 1024 numbers in about 105 MiB,
//!     and one contiguous block lets every worker read the same rows with no copy.

/// What:
///     `crate::error::Error` is this crate's refusal type.
/// Why:
///     Building a collection can refuse a zero width,
///     another width,
///     a non-finite number and an all-zero vector.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Error } from "./error.ts";
/// ```
use crate::error::Error;

/// What:
///     `Vectors` owns one contiguous block of signed bytes (`data`) for every row,
///     remembers their common width (`width`),
///     and owns one inverse length (`inverse_norms`) per row for cosine similarity.
///     `Vec<i8>` is a growable list of signed bytes (siblings:
///     `&[i8]`,
///     `[i8; N]`);
///     `Vec<f32>` is a growable list of 32-bit floating-point numbers (siblings:
///     `&[f32]`,
///     `[f32; N]`).
/// Why:
///     The `Vec<i8>` block is the one copy of every vector's numbers,
///     the width lets one lookup check every row,
///     and each inverse length saves a square root on every one of the search's many comparisons.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Vectors {
///   width: number;
///   data: Int8Array;
///   inverseNorms: Float32Array;
/// }
/// ```
pub struct Vectors {
    /// What:
    ///     `width: usize` is the number of numbers in every vector of this collection.
    /// Why:
    ///     Every row starts at `index * width` in the byte block.
    pub(crate) width: usize,
    /// What:
    ///     `data: Vec<i8>` holds every row one after another with no gaps.
    /// Why:
    ///     The search reads all rows through one borrowed reference and copies nothing for each thread.
    pub(crate) data: Vec<i8>,
    /// What:
    ///     `inverse_norms: Vec<f32>` holds one over the length of each row,
    ///     in row order.
    /// Why:
    ///     Cosine similarity divides by both lengths,
    ///     and multiplying by a stored inverse avoids a square root per comparison.
    pub(crate) inverse_norms: Vec<f32>,
}

/// What:
///     `impl Vectors` holds the constructors,
///     additions and byte readers of the collection.
/// Why:
///     Callers build a collection and read back stored bytes through these methods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Vectors { /* methods below */ }
/// ```
impl Vectors {
    /// What:
    ///     `fn new(width: usize) -> Result<Vectors, Error>` makes an empty collection whose vectors will have `width` numbers.
    ///     `Result` is Rust's value that is either the success `Ok(...)` or the refusal `Err(...)`.
    /// Why:
    ///     A caller that adds vectors one by one starts here;
    ///     a width of zero has no direction to compare and is refused with `Error::ZeroWidth`.
    ///
    /// # Errors
    ///
    /// Returns `Error::ZeroWidth` when `width` is zero.
    /// Returns `Error::TooLarge` when a later capacity request cannot fit its byte count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(width: number): Vectors { if (width === 0) throw new Error('zero-width'); return new Vectors(width); }
    /// ```
    pub fn new(width: usize) -> Result<Vectors, Error> {
        // What:     Calls `with_capacity` with a vector count of zero.
        // Why:      The same width check and empty block serve both constructors.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Vectors.withCapacity(width, 0);
        // ```
        return Vectors::with_capacity(width, 0);
    }

    /// What:
    ///     `fn with_capacity(width: usize, vector_count: usize) -> Result<Vectors, Error>` reserves a block for `vector_count` vectors of `width` numbers.
    ///     `width.checked_mul(vector_count)` returns an `Option<usize>` (a number or nothing) so an overflow becomes `Error::TooLarge` instead of a wrapped size.
    /// Why:
    ///     Reserving the final count first keeps a growing `Vec` from holding an old and a larger new block at once,
    ///     so a full-size collection peaks at its block's size plus the small allowances of its norms and answers.
    ///
    /// # Errors
    ///
    /// Returns `Error::ZeroWidth` when `width` is zero.
    /// Returns `Error::TooLarge` when `width * vector_count` does not fit a `usize`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static withCapacity(width: number, vectorCount: number): Vectors {
    ///   if (width === 0) throw new Error('zero-width');
    ///   const collected = new Vectors(width, new Int8Array(width * vectorCount), new Float32Array(vectorCount));
    ///   return collected;
    /// }
    /// ```
    pub fn with_capacity(
        width: usize,
        vector_count: usize,
    ) -> Result<Vectors, Error> {
        // What:     `if width == 0` refuses a collection whose rows would have no numbers.
        // Why:      A vector's cosine similarity needs at least one number, and its largest absolute number would not exist.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (width === 0) throw new Error('zero-width');
        // ```
        if width == 0 {
            // What:     `return Err(Error::ZeroWidth);` builds the failure variant of `Result` and returns it.
            // Why:      The caller gets a named refusal instead of a collection that cannot search.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error('zero-width');
            // ```
            return Err(Error::ZeroWidth);
        }
        // What:     `let Some(total_numbers) = width.checked_mul(vector_count) else { ... }` extracts the checked product or returns the too-large refusal.
        //     `Some(...)` is the present variant of `Option`; `None` means the multiplication overflowed.
        // Why:      `Vec::with_capacity` must not be asked for a byte count that wrapped around to a small number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!Number.isSafeInteger(width * vectorCount)) throw new Error('too-large');
        // ```
        let Some(total_numbers): Option<usize> = width.checked_mul(vector_count) else {
            // What:     Returns the too-large refusal when the multiplication overflowed.
            // Why:      No allocation can represent that many numbers on this machine.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error('too-large');
            // ```
            return Err(Error::TooLarge);
        };
        // What:     `let data: Vec<i8> = Vec::with_capacity(total_numbers);` allocates one byte block for every reserved number without initializing it yet.
        // Why:      Rows are appended into this one block later with no further allocation when the reservation is exact.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const data = new Int8Array(totalNumbers);
        // ```
        let data: Vec<i8> = Vec::with_capacity(total_numbers);
        // What:     `let inverse_norms: Vec<f32> = Vec::with_capacity(vector_count);` reserves one 32-bit slot per reserved vector.
        // Why:      Each vector's inverse length will live beside the block with no growth relocation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const inverseNorms = new Float32Array(vectorCount);
        // ```
        let inverse_norms: Vec<f32> = Vec::with_capacity(vector_count);
        // What:     `Ok(Vectors { ... })` constructs the success variant of `Result` with the three fields.
        // Why:      The caller receives a collection ready for `add_f32`, `add_bytes` and search.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Vectors(width, data, inverseNorms);
        // ```
        return Ok(Vectors {
            width,
            data,
            inverse_norms,
        });
    }

    /// What:
    ///     `pub fn width(&self) -> usize` returns the number of numbers every vector of this collection has.
    /// Why:
    ///     Callers read a stored row's length or check a width without reaching into the fields.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// width(): number { return this.width; }
    /// ```
    pub fn width(&self) -> usize {
        // What:     Returns the stored width field.
        // Why:      The field is the collection's one answer for every row's length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.width;
        // ```
        return self.width;
    }

    /// What:
    ///     `pub fn len(&self) -> usize` returns how many vectors are stored.
    /// Why:
    ///     The byte block holds `len * width` numbers,
    ///     and callers use the count to pick queries.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// len(): number { return this.inverseNorms.length; }
    /// ```
    pub fn len(&self) -> usize {
        // What:     Returns the number of stored inverse lengths, one per vector.
        // Why:      That list grows once per added vector, so it is the vector count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.inverseNorms.length;
        // ```
        return self.inverse_norms.len();
    }

    /// What:
    ///     `pub fn is_empty(&self) -> bool` returns true when the collection holds no vectors.
    /// Why:
    ///     An empty collection is valid and searches to an empty answer list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isEmpty(): boolean { return this.len() === 0; }
    /// ```
    pub fn is_empty(&self) -> bool {
        // What:     Returns whether the vector count is zero.
        // Why:      `len == 0` is the definition of an empty collection.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.len() === 0;
        // ```
        return self.len() == 0;
    }

    /// What:
    ///     `pub fn add_f32(&mut self, values: &[f32]) -> Result<usize, Error>` adds one vector from `f32` numbers and returns its index.
    ///     Each number is divided by the vector's largest absolute number,
    ///     multiplied by 127,
    ///     rounded with `f32::round` (halfway away from zero),
    ///     and stored as one signed byte.
    /// Why:
    ///     A vector comes from an embedding as `f32` numbers,
    ///     and scaling to a signed byte range of -127 to 127 keeps every number with its direction and its relative size.
    ///
    /// # Errors
    ///
    /// Returns `Error::WrongWidth` when `values.len()` is not this collection's width.
    /// Returns `Error::NotFinite` with the first position of NaN or an infinite number.
    /// Returns `Error::AllZero` when every number is zero,
    /// so no largest absolute number exists.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// addF32(values: number[]): number {
    ///   this.checkWidth(values.length);
    ///   if (values.some((v) => !Number.isFinite(v))) throw new Error('not-finite');
    ///   const maxAbs = Math.max(...values.map(Math.abs));
    ///   if (maxAbs === 0) throw new Error('all-zero');
    ///   for (const value of values) this.data.push(Math.round((value / maxAbs) * 127));
    ///   this.inverseNorms.push(1 / Math.hypot(...));
    ///   return this.inverseNorms.length - 1;
    /// }
    /// ```
    pub fn add_f32(
        &mut self,
        values: &[f32],
    ) -> Result<usize, Error> {
        // What:     `if values.len() != self.width` refuses a vector of another width before reading its numbers.
        // Why:      The one block's stride is the collection width, and the caller sees both widths in the error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (values.length !== this.width) throw new Error('wrong-width');
        // ```
        if values.len() != self.width {
            // What:     Returns the wrong-width refusal naming the expected width and the passed width.
            // Why:      The message can state both numbers for the caller to fix.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error('wrong-width');
            // ```
            return Err(Error::WrongWidth {
                expected: self.width,
                got: values.len(),
            });
        }
        // What:     `for (position, value) in values.iter().enumerate()` visits each number with its zero-based position.
        //     `enumerate()` pairs each borrowed number with its place; `!value.is_finite()` is true for NaN and both infinities.
        // Why:      A non-finite number cannot be scaled to a signed byte, and the caller learns its position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [position, value] of values.entries()) if (!Number.isFinite(value)) throw new Error('not-finite');
        // ```
        for (position, value) in values.iter().enumerate() {
            // What:     `if !value.is_finite()` tests whether this number is NaN or infinite.
            // Why:      Such a number has no place in a signed byte.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!Number.isFinite(value)) throw new Error('not-finite');
            // ```
            if !value.is_finite() {
                // What:     Returns the not-finite refusal with this number's position.
                // Why:      The caller can find the bad input at that place.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // throw new Error('not-finite');
                // ```
                return Err(Error::NotFinite {
                    position,
                });
            }
        }
        // What:     `let mut largest_absolute: f32 = 0.0;` starts the largest absolute number at zero.
        // Why:      The vector's scale is its largest absolute number, used as the divisor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let largestAbsolute = 0;
        // ```
        let mut largest_absolute: f32 = 0.0;
        // What:     `for value in values` visits the validated finite numbers.
        // Why:      The maximum absolute number is needed before any number can be scaled.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const value of values) largestAbsolute = Math.max(largestAbsolute, Math.abs(value));
        // ```
        for value in values {
            // What:     `.abs()` gives the non-negative magnitude and `.max(...)` keeps the larger of the two.
            // Why:      The largest magnitude is the divisor that maps the vector into -127 to 127.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // largestAbsolute = Math.max(largestAbsolute, Math.abs(value));
            // ```
            largest_absolute = largest_absolute.max(value.abs());
        }
        // What:     `if largest_absolute == 0.0` refuses a vector whose numbers are all zero (including negative zero).
        // Why:      Division by zero cannot give signed bytes, and a zero vector has no direction.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (largestAbsolute === 0) throw new Error('all-zero');
        // ```
        if largest_absolute == 0.0 {
            // What:     Returns the all-zero refusal.
            // Why:      The caller knows the vector has no direction to compare.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error('all-zero');
            // ```
            return Err(Error::AllZero);
        }
        // What:     `let index: usize = self.len();` records the index this new vector will have.
        // Why:      The caller receives the index after the bytes are appended.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const index = this.len();
        // ```
        let index: usize = self.len();
        // What:     `let mut sum_of_squares: u64 = 0;` starts the sum of the stored bytes' squares.
        //     `u64` is the unsigned 64-bit integer (siblings: `usize`, `u32`), wide enough for any practical vector's square sum.
        // Why:      The inverse length comes from this sum after each number is quantized.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let sumOfSquares = 0n;
        // ```
        let mut sum_of_squares: u64 = 0;
        // What:     `for value in values` walks the input numbers once more to quantize and append each one.
        // Why:      The block stores one signed byte per input number and the sum of squares is read from the stored bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const value of values) { /* scale, round, push */ }
        // ```
        for value in values {
            // What:     `((value / largest_absolute) * 127.0).round()` divides by the largest magnitude, multiplies by 127, and rounds halfway away from zero.
            //     `as i8` converts the rounded floating number to a signed byte; values lie between -127 and 127.
            // Why:      This is the brief's quantization, and the rounded value fits a signed byte.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const quantized = Math.round((value / largestAbsolute) * 127);
            // ```
            let quantized: i8 = ((value / largest_absolute) * 127.0).round() as i8;
            // What:     `.push(quantized)` appends this signed byte to the one block.
            // Why:      The block is the only stored copy of the vector's numbers.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.data.push(quantized);
            // ```
            self.data.push(quantized);
            // What:     `let widened: i64 = i64::from(quantized);` widens the signed byte to 64 bits; `widened * widened` is its square.
            // Why:      Squares are non-negative and fit `u64` without overflow.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // sumOfSquares += BigInt(quantized) * BigInt(quantized);
            // ```
            let widened: i64 = i64::from(quantized);
            // What:     `sum_of_squares += (widened * widened) as u64;` adds the square, cast to unsigned.
            // Why:      The product is non-negative, so the cast preserves it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // sumOfSquares += widened * widened;
            // ```
            sum_of_squares += (widened * widened) as u64;
        }
        // What:     `.push(inverse_norm_of_sum_of_squares(sum_of_squares))` stores this vector's inverse length.
        // Why:      Search multiplies by it instead of taking a square root for every candidate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.inverseNorms.push(inverseNormOfSumOfSquares(sumOfSquares));
        // ```
        self.inverse_norms
            .push(inverse_norm_of_sum_of_squares(sum_of_squares));
        // What:     Returns the new vector's index inside the success variant `Ok(...)`.
        // Why:      The caller can name the vector in a later query or compare rule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return index;
        // ```
        return Ok(index);
    }

    /// What:
    ///     `pub fn add_bytes(&mut self, bytes: &[i8]) -> Result<usize, Error>` adds one vector from signed bytes made by `add_f32` before.
    /// Why:
    ///     A caller that kept a vector's bytes can load them back without re-quantizing,
    ///     as the SQLite store does.
    ///
    /// # Errors
    ///
    /// Returns `Error::WrongWidth` when `bytes.len()` is not this collection's width.
    /// Returns `Error::AllZero` when every byte is zero,
    /// so the vector has no direction.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// addBytes(bytes: Int8Array): number {
    ///   this.checkWidth(bytes.length);
    ///   if (bytes.every((b) => b === 0)) throw new Error('all-zero');
    ///   this.data.push(...bytes);
    ///   this.inverseNorms.push(1 / norm);
    ///   return this.inverseNorms.length - 1;
    /// }
    /// ```
    pub fn add_bytes(
        &mut self,
        bytes: &[i8],
    ) -> Result<usize, Error> {
        // What:     Refuses bytes of another width before copying anything.
        // Why:      Every row of the block has the collection's one width.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (bytes.length !== this.width) throw new Error('wrong-width');
        // ```
        if bytes.len() != self.width {
            // What:     Returns the wrong-width refusal with both widths.
            // Why:      The caller can see which width the collection expects.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error('wrong-width');
            // ```
            return Err(Error::WrongWidth {
                expected: self.width,
                got: bytes.len(),
            });
        }
        // What:     `let mut sum_of_squares: u64 = 0;` starts the bytes' square sum for the inverse length.
        // Why:      The norm is computed from the bytes without a temporary copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let sumOfSquares = 0n;
        // ```
        let mut sum_of_squares: u64 = 0;
        // What:     `for value in bytes` visits each signed byte.
        // Why:      Two passes over the width keep a zero vector from being appended before it is refused.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const value of bytes) sumOfSquares += BigInt(value) * BigInt(value);
        // ```
        for value in bytes {
            // What:     Widens the signed byte to 64 bits and adds its square as an unsigned number.
            // Why:      The square sum is non-negative and needs no sign.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const widened = BigInt(value); sumOfSquares += widened * widened;
            // ```
            let widened: i64 = i64::from(*value);
            // What:     Adds this byte's square to the sum.
            // Why:      Every byte contributes to the row's length.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // sumOfSquares += widened * widened;
            // ```
            sum_of_squares += (widened * widened) as u64;
        }
        // What:     `if sum_of_squares == 0` refuses bytes that are all zero.
        // Why:      A zero vector has no direction to compare, and this check runs before any mutation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (sumOfSquares === 0n) throw new Error('all-zero');
        // ```
        if sum_of_squares == 0 {
            // What:     Returns the all-zero refusal.
            // Why:      The caller learns the bytes cannot be stored as a vector.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error('all-zero');
            // ```
            return Err(Error::AllZero);
        }
        // What:     `let index: usize = self.len();` records this vector's index before appending.
        // Why:      The caller receives the index after the bytes are stored.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const index = this.len();
        // ```
        let index: usize = self.len();
        // What:     `.extend_from_slice(bytes)` copies the borrowed bytes to the end of the one block.
        // Why:      The collection owns its block and the caller's slice may be dropped afterwards.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.data.push(...bytes);
        // ```
        self.data.extend_from_slice(bytes);
        // What:     Pushes this row's inverse length computed from the squared sum.
        // Why:      Search needs the row's length beside the block.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.inverseNorms.push(inverseNormOfSumOfSquares(sumOfSquares));
        // ```
        self.inverse_norms
            .push(inverse_norm_of_sum_of_squares(sum_of_squares));
        // What:     Returns the stored index inside `Ok(...)`.
        // Why:      The caller can name this vector later.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return index;
        // ```
        return Ok(index);
    }

    /// What:
    ///     `pub fn bytes_of(&self, index: usize) -> Option<&[i8]>` borrows the stored signed bytes of vector `index`.
    ///     `Option<&[i8]>` is either `Some(...)` with a borrowed view or `None` when no vector has that index.
    /// Why:
    ///     A caller can keep the bytes in its own store (such as a SQLite blob)
    ///     and reload them later with `add_bytes` unchanged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bytesOf(index: number): Int8Array | undefined {
    ///   return index < this.len() ? this.data.subarray(index * this.width, (index + 1) * this.width) : undefined;
    /// }
    /// ```
    pub fn bytes_of(
        &self,
        index: usize,
    ) -> Option<&[i8]> {
        // What:     `if index >= self.len()` checks whether the index is outside the stored vectors.
        // Why:      An absent vector has no bytes to lend.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (index >= this.len()) return undefined;
        // ```
        if index >= self.len() {
            // What:     Returns `None`, the absent variant of `Option`.
            // Why:      The caller can tell an absent index from an empty slice (which no valid row has because width is at least one).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return undefined;
            // ```
            return None;
        }
        // What:     Returns `Some(self.row(index))`, borrowing the vector's width-wide slice from the block.
        // Why:      The caller reads the stored bytes without copying them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.row(index);
        // ```
        return Some(self.row(index));
    }

    /// What:
    ///     `pub(crate) fn row(&self, index: usize) -> &[i8]` borrows one stored row without an optional check.
    /// Why:
    ///     Search loops over candidates it already checked against `len`,
    ///     so the optional form would add a branch to every candidate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// row(index: number): Int8Array { return this.data.subarray(index * this.width, (index + 1) * this.width); }
    /// ```
    pub(crate) fn row(
        &self,
        index: usize,
    ) -> &[i8] {
        // What:     `debug_assert!(index < self.len(), ...)` checks in debug and test builds that the caller passed a stored index.
        // Why:      Release builds skip the check to keep the candidate loop minimal, while tests catch an out-of-range caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.assert(index < this.len());
        // ```
        debug_assert!(
            index < self.len(),
            "a row index must be inside the collection"
        );
        // What:     `let start: usize = index * self.width;` is the first byte of this row in the block.
        // Why:      Rows are packed one after another with that stride.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const start = index * this.width;
        // ```
        let start: usize = index * self.width;
        // What:     `&self.data[start..start + self.width]` borrows the width-wide part of the block.
        //     `&` lends a read-only view and `start..end` is a half-open range.
        // Why:      Search reads the row's numbers through this view.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.data.subarray(start, start + this.width);
        // ```
        return &self.data[start..start + self.width];
    }
}

/// What:
///     `fn inverse_norm_of_sum_of_squares(sum_of_squares: u64) -> f32` turns a row's sum of squares into one over its length.
///     `f64::sqrt` takes the square root of a 64-bit floating number;
///     `as f32` narrows the result to the type stored per row.
/// Why:
///     The length of a quantized row is the square root of its squared sum,
///     and cosine similarity divides by both rows' lengths;
///     storing the inverse makes that a multiplication.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inverseNormOfSumOfSquares = (sum: bigint): number => 1 / Math.sqrt(Number(sum));
/// ```
fn inverse_norm_of_sum_of_squares(sum_of_squares: u64) -> f32 {
    // What:     `sum_of_squares as f64` widens the sum to a 64-bit floating number; `.sqrt()` is its square root; `1.0 / ...` is its inverse; `as f32` narrows to the stored type.
    // Why:      Computing the length in 64-bit floating arithmetic avoids overflow of the sum and rounding loss before the final narrowing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 1 / Math.sqrt(sumOfSquares);
    // ```
    return (1.0 / (sum_of_squares as f64).sqrt()) as f32;
}
