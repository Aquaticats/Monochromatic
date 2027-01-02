//! What:
//!     The caller's way of reading bytes at a place in an index.
//! Why:
//!     The crate opens no file itself,
//!     so the caller hands in a reader and keeps control of paths and failures.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index-reader.ts
//! interface IndexBytes { length(): bigint; readAt(offset: bigint, target: Uint8Array): boolean; }
//! ```

/// What:
///     `IndexBytes` is one source of index bytes that can report its length
///     and fill a buffer at an offset.
/// Why:
///     The index asks only for the bytes it needs,
///     and any failure to read them becomes an unreadable index rather than a panic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface IndexBytes {
///   length(): bigint;
///   readAt(offset: bigint, target: Uint8Array): boolean;
/// }
/// ```
pub trait IndexBytes {
    /// What:
    ///     Returns the total length of the index bytes.
    /// Why:
    ///     Truncation and extension are detected before any section offset is trusted.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// length(): bigint;
    /// ```
    fn length(&self) -> u64;
    /// What:
    ///     Fills `destination` with exactly `destination.len()` bytes starting at `offset`,
    ///     returning false when the range cannot be read.
    ///     `&mut self` borrows the reader so a file cursor or counter can move.
    /// Why:
    ///     Every section read names its exact range,
    ///     and a short read is damage rather than a partial answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readAt(offset: bigint, destination: Uint8Array): boolean;
    /// ```
    fn read_at(
        &mut self,
        offset: u64,
        destination: &mut [u8],
    ) -> bool;
}

/// What:
///     A byte slice serves as an `IndexBytes` reader for tests and in-memory indexes.
/// Why:
///     A caller that already holds the bytes can open them without a wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A Uint8Array implements the interface directly.
/// ```
impl IndexBytes for &[u8] {
    /// What:
    ///     Returns the slice's length as a 64-bit number.
    /// Why:
    ///     The index header records lengths as 64-bit numbers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// length(): bigint { return BigInt(this.bytes.length); }
    /// ```
    fn length(&self) -> u64 {
        return self.len() as u64;
    }

    /// What:
    ///     Copies the requested range out of the slice,
    ///     returning false when it falls outside.
    /// Why:
    ///     The same bounds rule as a file reader keeps the tests honest.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readAt(offset, destination) { const slice = this.bytes.subarray(Number(offset), Number(offset) + destination.length); if (slice.length !== destination.length) return false; destination.set(slice); return true; }
    /// ```
    fn read_at(
        &mut self,
        offset: u64,
        destination: &mut [u8],
    ) -> bool {
        let Ok(start) = usize::try_from(offset) else {
            return false;
        };
        let Some(end) = start.checked_add(destination.len()) else {
            return false;
        };
        let Some(source) = self.get(start..end) else {
            return false;
        };
        destination.copy_from_slice(source);
        return true;
    }
}
