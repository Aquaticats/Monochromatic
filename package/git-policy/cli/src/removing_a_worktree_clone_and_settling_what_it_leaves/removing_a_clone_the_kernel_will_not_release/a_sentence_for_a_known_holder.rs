//! What:
//!  The one place a sentence about a known holder's program is written.
//! Why:
//!  A holder's program can be one a person can release in a particular way,
//!  and the report of a removal and `doctor` both print the holder through
//!  `the_holder_words_a_report_prints.rs`.
//!  Another run adds the sentence for a holder that is Podman's idle process here,
//!  and this round writes no sentence for any program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const sentence = aSentenceForAKnownHolder(program, pid); // undefined today
//! ```

/// What:
///  The sentence this build writes about a known holder program,
///  or nothing when it writes none.
/// Why:
///  One function is the whole extension point another run edits for Podman's idle process,
///  so the program and process number it may judge are its arguments,
///  and a holder that matches no program gets no sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aSentenceForAKnownHolder(program: string | undefined, processNumber: number): string | undefined {
///   return undefined;
/// }
/// ```
pub(crate) fn a_sentence_for_a_known_holder(
    _program: Option<&str>,
    _process_number: u32,
) -> Option<String> {
    // What: this build has no sentence for any holder program yet.
    // Why:  another run writes the sentence for Podman's idle process through this one return,
    //  and this round must not write that sentence itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}
