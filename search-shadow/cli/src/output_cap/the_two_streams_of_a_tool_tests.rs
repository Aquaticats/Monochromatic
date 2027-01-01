//! What:
//! Unit tests of the two streams' names:
//! the words a line prints for each,
//! the token that names its cap,
//! and the place each holds in a two-cell table.
//! Why:
//! The stop line is the only thing a person reads about a cut,
//! so a stream whose words are the other stream's would tell a reader that the wrong side of the run was stopped,
//! and a table whose two streams shared one place would count both streams in one count.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-two-streams-of-a-tool.unit.test.ts
//! describe('Stream', () => { ... });
//! ```

/// Imports the names under test.
use super::{
    STREAMS,
    Stream,
};

/// The two streams hold the two places of a two-cell table,
/// and no third value shares one.
#[test]
fn each_stream_holds_one_place_of_its_own() {
    // What:     `STREAMS.map(Stream::index)` is the places the list holds; the sorted copy must be the two numbers
    // `[0, 1]`, which is every place a two-cell table has.
    // Why:      A copy that indexes its per-stream cells by place would otherwise write one stream's count into the
    // other's cell and let a flood of one stream pass uncounted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const places = STREAMS.map((stream) => stream.index()).sort();
    // expect(places).toEqual([0, 1]);
    // ```
    let mut places: [usize; 2] = STREAMS.map(Stream::index);
    places.sort_unstable();
    assert_eq!(
        places,
        [0, 1],
        "the two streams must hold two different places"
    );
}

/// Each stream is called by its own words,
/// and both are the words a reader knows.
#[test]
fn each_stream_is_named_by_the_words_its_line_prints() {
    // What:     `Stream::StandardOutput.as_a_line_names_it()` is the phrase the stop line prints for a cut on the
    // answer, and the second assertion is the same for the messages beside it.
    // Why:      The line says which stream passed the cap, and a reader looks for those words in the crate's README;
    // a line that called standard error "output" would hide which side of the run was cut.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(Stream.StandardOutput.asALineNamesIt()).toBe('standard output');
    // expect(Stream.StandardError.asALineNamesIt()).toBe('standard error');
    // ```
    assert_eq!(
        Stream::StandardOutput.as_a_line_names_it(),
        "standard output"
    );
    assert_eq!(Stream::StandardError.as_a_line_names_it(), "standard error");
}

/// Each stream's cap has its own token,
/// and standard output keeps the token earlier releases printed.
#[test]
fn each_stream_has_a_token_of_its_own_and_standard_output_keeps_the_old_one() {
    // What:     The first assertion pins `output-cap`, which a release before this one printed for a cut on standard
    // output, and the second pins the new name for standard error's cap.
    // Why:      A caller that greps its log for `limit=output-cap` must keep finding the runs it found before, and a
    // cut on standard error must be told apart from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(Stream.StandardOutput.asATokenNamesIt()).toBe('output-cap');
    // expect(Stream.StandardError.asATokenNamesIt()).toBe('standard-error-cap');
    // ```
    assert_eq!(Stream::StandardOutput.as_a_token_names_it(), "output-cap");
    assert_eq!(
        Stream::StandardError.as_a_token_names_it(),
        "standard-error-cap"
    );
    assert_ne!(
        Stream::StandardOutput.as_a_token_names_it(),
        Stream::StandardError.as_a_token_names_it(),
        "one token for both caps would not say which stream was stopped"
    );
}
