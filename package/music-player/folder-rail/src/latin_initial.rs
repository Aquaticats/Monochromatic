//! An accented Latin first letter stands under its plain letter (D216).
//!
//! What:
//! `folded_latin_initial` decomposes one leading letter canonically and returns its plain A to Z or a to z base,
//! or `None` when the letter has no such base.
//! Why:
//! the desktop gave `Ö` and `É` cells of their own while Android folded them under `O` and `E`;
//! both now answer the plain letter,
//! and letters without a decomposition (`Ø`,
//! `Æ`,
//! `ß`) stay distinct.

/// What:
/// `use unicode_normalization::UnicodeNormalization;` brings the `.nfd()` iterator that canonically decomposes text.
/// Why:
/// the base letter of a precomposed accent is the first piece of its NFD decomposition,
/// which is the same rule Android's `Normalizer` used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: "É".normalize("NFD") returns the base letter followed by its marks.
/// ```
use unicode_normalization::UnicodeNormalization;

/// What:
/// `pub fn folded_latin_initial(first: char) -> Option<char>` maps one first letter to the plain Latin base letter it
/// stands under,
/// keeping its case,
/// or `None` when it has none.
/// Why:
/// a rail cell and a loose track's letter page both need the plain base,
/// and the answer must stay the same on every device.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function foldedLatinInitial(first: string): string | null {
///   if (/[A-Za-z]/.test(first)) return first;
///   const pieces = [...first.normalize("NFD")];
///   if (pieces.length < 2) return null; // e.g. KELVIN SIGN decomposes to K alone, with no accent
///   const base = pieces[0];
///   return /[A-Za-z]/.test(base) ? base : null;
/// }
/// ```
pub fn folded_latin_initial(first: char) -> Option<char> {
    // What:
    // `first.is_ascii_alphabetic()` is true for the plain A to Z and a to z that need no decomposition.
    // Why:
    // the common Latin case answers at once without allocating a string.
    if first.is_ascii_alphabetic() {
        // What:
        // `Some(first)` wraps the plain letter as a present `Option` value.
        // Why:
        // the caller treats a present answer as the base letter to uppercase.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return first;
        // ```
        return Some(first);
    }
    // What:
    // `first.to_string().nfd().collect::<String>()` is the canonical decomposition of this one character,
    // an owned `String` (not `&str`, because this value is built here).
    // Why:
    // the decomposition separates a precomposed accented letter into its base letter and marks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decomposed = first.normalize("NFD");
    // ```
    let decomposed: String = first.to_string().nfd().collect();
    // What:
    // `let mut pieces = decomposed.chars();` is an iterator over the decomposition's Unicode scalar values.
    // Why:
    // reading the first piece finds the base letter,
    // and reading a second checks that an accent follows rather than a plain compatibility letter.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pieces = [...decomposed];
    // ```
    let mut pieces = decomposed.chars();
    // What:
    // `pieces.next()?` pulls the first piece and returns `None` early when there is none.
    // Why:
    // every non-empty decomposition has a first piece,
    // and the `?` keeps the absent case explicit instead of unwrapping.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = pieces.shift();
    // if (base === undefined) return null;
    // ```
    let base: char = pieces.next()?;
    // What:
    // `!base.is_ascii_alphabetic()` checks whether the base is outside the plain Latin letters.
    // Why:
    // `Ø`,
    // `Æ` and letters of other scripts have no plain A to Z base,
    // so they keep their own cell.
    if !base.is_ascii_alphabetic() {
        // What:
        // `None` is the absent `Option` value.
        // Why:
        // the caller uses the original character when no plain base exists.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return null;
        // ```
        return None;
    }
    // What:
    // `pieces.next()?` checks that a mark follows the base and returns `None` when it does not.
    // Why:
    // KELVIN SIGN canonically decomposes to a lone `K`,
    // which is not an accented Latin letter and stays outside like Android answered today.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pieces.length === 0) return null;
    // ```
    let _mark: char = pieces.next()?;
    // What:
    // `Some(base)` wraps the plain base letter as the present `Option` value.
    // Why:
    // the caller uppercases this base to choose the plain letter's cell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return base;
    // ```
    return Some(base);
}

/// What:
/// `#[cfg(test)] #[path = "latin_initial_tests.rs"] mod tests;` declares the test-only sibling module.
/// Why:
/// the folding cases sit beside the rule without enlarging the production file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // latinInitial.unit.test.ts
/// ```
#[cfg(test)]
#[path = "latin_initial_tests.rs"]
mod tests;
