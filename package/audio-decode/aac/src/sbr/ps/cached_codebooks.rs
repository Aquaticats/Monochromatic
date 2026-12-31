//! What:
//!     The built Parametric Stereo Huffman lookup books and the process-wide cache that
//!     creates them once.
//!     The raw `(symbol, bit length)` rows in `parameter_codebooks.rs` are turned into
//!     `SbrBook` values,
//!     each holding the canonical code table and a short 9-bit lookup table
//!     for fast decoding.
//!     `PsBooks` stores all eight books the reader can ask for:
//!     IID frequency- and
//!     time-differential in two quantization widths (`[0]` coarse,
//!     `[1]` fine),
//!     ICC
//!     frequency- and time-differential,
//!     and IPD and OPD frequency- and time-differential.
//! Why:
//!     Building a lookup table walks the codebook rows and fills a 512-entry table;
//!     doing it
//!     once per process and borrowing the result from every stream makes parsing repeat frames
//!     cost only the bit reads.
//!     A worked example:
//!     `iid_df[1]` is built from `HUFF_IID_DF1` (fine quantization,
//!     frequency-differential);
//!     its first entry is the 4-bit code 0000 for value 28 - 30 = -2,
//!     which lands in the fast
//!     lookup table because 4 <= 9,
//!     while a longer entry such as (2, 18) needs the slow path
//!     because 18 > 9.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type PsBooks = {
//!   iidDf: [SbrBook, SbrBook]; iidDt: [SbrBook, SbrBook];
//!   iccDf: SbrBook; iccDt: SbrBook;
//!   ipdDf: SbrBook; ipdDt: SbrBook;
//!   opdDf: SbrBook; opdDt: SbrBook;
//! };
//! function books(): PsBooks; // cached once
//! ```

/// What:
///     `SbrBook` is the SBR decoder's Huffman lookup type from the sibling `dec` module:
///     it holds each entry as `(code, length, value)` in canonical order and a 512-entry
///     short-code lookup table.
///     This import brings the type into scope for `PsBooks` and `build_books`.
/// Why:
///     PS shares the SBR codebook decoder rather than writing a second Huffman reader,
///     so the
///     same canonical-code construction and bit reading apply here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SbrBook } from '../dec.ts';
/// ```
use super::super::dec::SbrBook;

/// What:
///     These ten imports bring the raw PS codebook constants from the sibling
///     `parameter_codebooks` module into scope so `build_books` can pass each one to
///     `SbrBook::new`.
///     `HUFF_IID_DF0` and `HUFF_IID_DF1` are the coarse and fine IID frequency-differential
///     tables,
///     `HUFF_IID_DT0` and `HUFF_IID_DT1` their time-differential twins,
///     `HUFF_ICC_DF` and `HUFF_ICC_DT` the coherence tables,
///     and `HUFF_IPD_*` and `HUFF_OPD_*` the phase tables.
/// Why:
///     The cached book struct has to name every table it builds;
///     importing them by name keeps
///     the construction below readable and checked by the compiler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HUFF_ICC_DF, HUFF_ICC_DT, HUFF_IID_DF0, HUFF_IID_DF1,
///          HUFF_IID_DT0, HUFF_IID_DT1, HUFF_IPD_DF, HUFF_IPD_DT,
///          HUFF_OPD_DF, HUFF_OPD_DT } from './parameter_codebooks.ts';
/// ```
use super::parameter_codebooks::{
    HUFF_ICC_DF,
    HUFF_ICC_DT,
    HUFF_IID_DF0,
    HUFF_IID_DF1,
    HUFF_IID_DT0,
    HUFF_IID_DT1,
    HUFF_IPD_DF,
    HUFF_IPD_DT,
    HUFF_OPD_DF,
    HUFF_OPD_DT,
};

/// What:
///     `OnceLock` is a cell that one thread may fill once and every later caller reads by
///     shared reference;
///     its siblings are `LazyLock` (same idea with a closure) and a plain
///     `static` (which needs a constant initializer that building these tables is not).
///     `OnceLock::get_or_init` here stores the `PsBooks` value on first call.
/// Why:
///     The books depend only on constants,
///     so building them once for the whole process avoids
///     rebuilding eight lookup tables for every stream and every frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let cachedBooks: PsBooks | undefined;
/// function books(): PsBooks { return cachedBooks ??= buildBooks(); }
/// ```
use std::sync::OnceLock;

/// What:
///     `PsBooks` is the record holding all eight built `SbrBook` lookup tables:
///     one pair for IID (indexed by quantization 0 coarse or 1 fine,
///     each with a
///     frequency-differential and a time-differential book),
///     and one frequency/time pair each
///     for ICC,
///     IPD and OPD.
///     `pub(super)` exposes the struct and its fields to the PS sibling modules,
///     which are the
///     only code that decodes these parameter streams.
/// Why:
///     The bitstream readers choose one book by parameter kind and differential flag;
///     having all
///     eight reachable through one borrowed reference avoids passing them individually.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PsBooks = { iidDf: [SbrBook, SbrBook]; iidDt: [SbrBook, SbrBook];
///   iccDf: SbrBook; iccDt: SbrBook; ipdDf: SbrBook; ipdDt: SbrBook;
///   opdDf: SbrBook; opdDt: SbrBook };
/// ```
pub(super) struct PsBooks {
    /// What:
    ///     `iid_df`,
    ///     a two-element array of `SbrBook`,
    ///     holds the coarse (`[0]`,
    ///     from
    ///     `HUFF_IID_DF0`) and fine (`[1]`,
    ///     from `HUFF_IID_DF1`) IID frequency-differential books;
    ///     `iid_quant` indexes it.
    /// Why:
    ///     `read_data_inner` picks the book with `bk.iid_df[q]` when the frame codes IID
    ///     deltas across frequency in the stream's quantization.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// iidDf: [SbrBook, SbrBook]; // [coarse, fine]
    /// ```
    pub(super) iid_df: [SbrBook; 2], // [iid_quant]
    /// What:
    ///     `iid_dt` holds the coarse (`[0]`) and fine (`[1]`) IID time-differential books,
    ///     indexed by `iid_quant`.
    /// Why:
    ///     `read_data_inner` picks `bk.iid_dt[q]` when IID is coded as a delta from the previous
    ///     envelope.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// iidDt: [SbrBook, SbrBook];
    /// ```
    pub(super) iid_dt: [SbrBook; 2],
    /// What:
    ///     `icc_df` is the ICC coherence frequency-differential book built from `HUFF_ICC_DF`.
    /// Why:
    ///     The reader decodes ICC bands from the previous band with it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// iccDf: SbrBook;
    /// ```
    pub(super) icc_df: SbrBook,
    /// What:
    ///     `icc_dt` is the ICC coherence time-differential book built from `HUFF_ICC_DT`.
    /// Why:
    ///     The reader decodes ICC bands from the previous envelope with it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// iccDt: SbrBook;
    /// ```
    pub(super) icc_dt: SbrBook,
    /// What:
    ///     `ipd_df` is the IPD phase frequency-differential book built from `HUFF_IPD_DF`.
    /// Why:
    ///     The phase extension decodes IPD bands across frequency with it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ipdDf: SbrBook;
    /// ```
    pub(super) ipd_df: SbrBook,
    /// What:
    ///     `ipd_dt` is the IPD phase time-differential book built from `HUFF_IPD_DT`.
    /// Why:
    ///     The phase extension decodes IPD bands from the previous envelope with it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ipdDt: SbrBook;
    /// ```
    pub(super) ipd_dt: SbrBook,
    /// What:
    ///     `opd_df` is the OPD phase frequency-differential book built from `HUFF_OPD_DF`.
    /// Why:
    ///     The phase extension decodes OPD bands across frequency with it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// opdDf: SbrBook;
    /// ```
    pub(super) opd_df: SbrBook,
    /// What:
    ///     `opd_dt` is the OPD phase time-differential book built from `HUFF_OPD_DT`.
    /// Why:
    ///     The phase extension decodes OPD bands from the previous envelope with it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// opdDt: SbrBook;
    /// ```
    pub(super) opd_dt: SbrBook,
}

/// What:
///     `books` returns a shared static reference to the single built `PsBooks` value,
///     creating it on the first call and reusing it afterwards.
///     The `'static` lifetime means the borrowed value lasts for the program,
///     so callers need
///     not keep the owning cache around;
///     `&'static PsBooks` is a read-only borrow,
///     where an
///     owned return would require cloning the lookup tables.
/// Why:
///     Every decoded frame of every PS stream needs the same eight lookup tables;
///     the cache
///     avoids rebuilding them and returns a borrow cheap enough to call inside the bit loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function books(): PsBooks { return cache ??= buildBooks(); }
/// ```
pub(super) fn books() -> &'static PsBooks {
    // What:     `static B: OnceLock<PsBooks>` declares one process-wide cell that holds the
    //           `PsBooks` once initialized; `OnceLock::new()` creates it empty.
    // Why:      The cache must outlive any stream; a local would rebuild it every frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // static const B: OnceLock<PsBooks> = new OnceLock();
    // ```
    static B: OnceLock<PsBooks> = OnceLock::new();
    // What:     `B.get_or_init(build_books)` calls the named function `build_books` only if the
    //           cell is empty, stores its result, and returns a `&'static PsBooks` borrow.
    // Why:      Passing the named function instead of a closure lets the `rust/avoidable-closure`
    //           rule pass and keeps the initializer visible at module level.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return B.getOrInit(buildBooks);
    // ```
    return B.get_or_init(build_books);
}

/// What:
///     `build_books` constructs all eight `SbrBook` lookup tables from their raw codebook
///     constants in the one order the struct fields declare.
/// Why:
///     `books` passes this function to `OnceLock::get_or_init`;
///     writing it by name keeps the
///     construction out of a closure and makes the initialization-only code easy to see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildBooks(): PsBooks {
///   return {
///     iidDf: [new SbrBook(HUFF_IID_DF0), new SbrBook(HUFF_IID_DF1)],
///     iidDt: [new SbrBook(HUFF_IID_DT0), new SbrBook(HUFF_IID_DT1)],
///     iccDf: new SbrBook(HUFF_ICC_DF), iccDt: new SbrBook(HUFF_ICC_DT),
///     ipdDf: new SbrBook(HUFF_IPD_DF), ipdDt: new SbrBook(HUFF_IPD_DT),
///     opdDf: new SbrBook(HUFF_OPD_DF), opdDt: new SbrBook(HUFF_OPD_DT),
///   };
/// }
/// ```
fn build_books() -> PsBooks {
    // What:     `return PsBooks { ... }` builds the struct with each field calling
    //           `SbrBook::new(&table)`. The `&` before each table name borrows the constant
    //           table by reference because `SbrBook::new` takes `&(&[(u8, u8)], i32)` and only
    //           reads it to build codes.
    // Why:      Each field pairs a table with the parameter kind and differential direction
    //           the reader looks it up by.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { iidDf: [new SbrBook(HUFF_IID_DF0), new SbrBook(HUFF_IID_DF1)], ... };
    // ```
    return PsBooks {
        // What:     `iid_df` combines the coarse and fine IID frequency-differential books;
        //           index 0 comes from `HUFF_IID_DF0`, index 1 from `HUFF_IID_DF1`.
        // Why:      `read_data_inner` indexes this array by `iid_quant`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // iidDf: [new SbrBook(HUFF_IID_DF0), new SbrBook(HUFF_IID_DF1)],
        // ```
        iid_df: [SbrBook::new(&HUFF_IID_DF0), SbrBook::new(&HUFF_IID_DF1)],
        // What:     `iid_dt` combines the coarse and fine IID time-differential books in the
        //           same index order.
        // Why:      `read_data_inner` indexes it by `iid_quant` when time-differential.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // iidDt: [new SbrBook(HUFF_IID_DT0), new SbrBook(HUFF_IID_DT1)],
        // ```
        iid_dt: [SbrBook::new(&HUFF_IID_DT0), SbrBook::new(&HUFF_IID_DT1)],
        // What:     `icc_df` builds the coherence frequency-differential book from
        //           `HUFF_ICC_DF`.
        // Why:      It is the one book the ICC reader uses for frequency-differential deltas.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // iccDf: new SbrBook(HUFF_ICC_DF),
        // ```
        icc_df: SbrBook::new(&HUFF_ICC_DF),
        // What:     `icc_dt` builds the coherence time-differential book from `HUFF_ICC_DT`.
        // Why:      It is the one book the ICC reader uses for time-differential deltas.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // iccDt: new SbrBook(HUFF_ICC_DT),
        // ```
        icc_dt: SbrBook::new(&HUFF_ICC_DT),
        // What:     `ipd_df` builds the IPD frequency-differential book from `HUFF_IPD_DF`.
        // Why:      The phase extension uses it for frequency-differential IPD deltas.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ipdDf: new SbrBook(HUFF_IPD_DF),
        // ```
        ipd_df: SbrBook::new(&HUFF_IPD_DF),
        // What:     `ipd_dt` builds the IPD time-differential book from `HUFF_IPD_DT`.
        // Why:      The phase extension uses it for time-differential IPD deltas.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ipdDt: new SbrBook(HUFF_IPD_DT),
        // ```
        ipd_dt: SbrBook::new(&HUFF_IPD_DT),
        // What:     `opd_df` builds the OPD frequency-differential book from `HUFF_OPD_DF`.
        // Why:      The phase extension uses it for frequency-differential OPD deltas.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // opdDf: new SbrBook(HUFF_OPD_DF),
        // ```
        opd_df: SbrBook::new(&HUFF_OPD_DF),
        // What:     `opd_dt` builds the OPD time-differential book from `HUFF_OPD_DT`.
        // Why:      The phase extension uses it for time-differential OPD deltas.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // opdDt: new SbrBook(HUFF_OPD_DT),
        // ```
        opd_dt: SbrBook::new(&HUFF_OPD_DT),
    };
}
