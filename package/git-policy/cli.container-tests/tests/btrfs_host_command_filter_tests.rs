//! What:
//!  Direct controls of the real-time not-run line filter and its shared summary.
//! Why:
//!  The captured CLI cases cover whole runs,
//!  and these controls exercise every filter branch:
//!  several lines per chunk,
//!  split markers,
//!  unfinished tails,
//!  unrelated lines and invalid UTF-8.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const buffer = { pending: '' };
//! for await (const chunk of stream) { buffer.pending += String(chunk); ... }
//! ```

use monochromatic_empty_home as _;

/// Import the filter under test.
///
/// What:
///  `BtrfsHostCommandNotRunFilter` is the pending buffer state machine;
///  the sibling private struct would not be reachable from an integration test.
/// Why:
///  every chunk boundary is driven directly without starting a child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BtrfsHostCommandNotRunFilter } from './native-test-host-btrfs.ts';
/// ```
use git_policy_cli_container_tests::btrfs_host_command_not_run_filter::BtrfsHostCommandNotRunFilter;
/// Import the shared summary reader to check the filter's lines through it.
///
/// What:
///  `not_run_control_lines_from_lines_of` deduplicates marker and control text;
///  the sibling local parser would duplicate another module.
/// Why:
///  the runner feeds the filter's lines straight into this reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { notRunControlLinesFromLinesOf } from './native-rented-gate-summary.ts';
/// ```
use git_policy_cli_container_tests::rented_options_not_run_controls::not_run_control_lines_from_lines_of;

/// A line that holds the marker is kept when a chunk completes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(filter.pushChunk(Buffer.from('A CONTROL NOT RUN: one\n'))).toEqual(['A CONTROL NOT RUN: one']);
/// ```
#[test]
fn complete_marker_lines_are_kept_in_order() {
    // What: build one fresh filter.
    // Why:  each control starts with no pending text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const filter = new NotRunFilter();
    // ```
    let mut filter: BtrfsHostCommandNotRunFilter = BtrfsHostCommandNotRunFilter::new();
    // What: feed a chunk holding two marker lines and one unrelated line.
    // Why:  the filter must keep marker lines in stream order and drop others.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = filter.pushChunk(Buffer.from('plain\nA CONTROL NOT RUN: one\nB CONTROL NOT RUN: two\n'));
    // ```
    let lines: Vec<String> =
        filter.push_chunk(b"plain\nA CONTROL NOT RUN: one\nB CONTROL NOT RUN: two\n");
    assert_eq!(
        lines,
        vec![
            String::from("A CONTROL NOT RUN: one"),
            String::from("B CONTROL NOT RUN: two"),
        ]
    );
    // What: finish the stream and check no tail remains.
    // Why:  the chunk ended at a newline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(filter.finish()).toBeUndefined();
    // ```
    assert_eq!(filter.finish(), None);
}

/// A marker split across two chunks is kept once the newline arrives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(filter.pushChunk(Buffer.from('A CONTROL'))).toEqual([]);
/// expect(filter.pushChunk(Buffer.from(' NOT RUN: split\n'))).toEqual(['A CONTROL NOT RUN: split']);
/// ```
#[test]
fn marker_split_across_chunks_is_kept_whole() {
    // What: start one filter for the split case.
    // Why:  each case has independent pending text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const filter = new NotRunFilter();
    // ```
    let mut filter: BtrfsHostCommandNotRunFilter = BtrfsHostCommandNotRunFilter::new();
    // What: feed the first half of a marker line without a newline.
    // Why:  no complete line exists yet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(filter.pushChunk(Buffer.from('A CONTROL'))).toEqual([]);
    // ```
    assert!(filter.push_chunk(b"A CONTROL").is_empty());
    // What: feed the second half and its newline.
    // Why:  the complete line now holds the marker and is kept whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(filter.pushChunk(Buffer.from(' NOT RUN: split\n'))).toEqual(['A CONTROL NOT RUN: split']);
    // ```
    assert_eq!(
        filter.push_chunk(b" NOT RUN: split\n"),
        vec![String::from("A CONTROL NOT RUN: split")]
    );
    // What: finish to confirm the pending buffer emptied.
    // Why:  the newline consumed the split line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(filter.finish()).toBeUndefined();
    // ```
    assert_eq!(filter.finish(), None);
}

/// An unfinished marker line is returned once at stream end and cleared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(filter.pushChunk(Buffer.from('A CONTROL NOT RUN: tail'))).toEqual([]);
/// expect(filter.finish()).toBe('A CONTROL NOT RUN: tail');
/// expect(filter.finish()).toBeUndefined();
/// ```
#[test]
fn unfinished_marker_line_is_kept_at_finish_once() {
    // What: create one filter for an unfinished tail.
    // Why:  the stream may end without a trailing newline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const filter = new NotRunFilter();
    // ```
    let mut filter: BtrfsHostCommandNotRunFilter = BtrfsHostCommandNotRunFilter::new();
    // What: feed marker text with no newline.
    // Why:  the filter keeps it pending until finish.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(filter.pushChunk(Buffer.from('A CONTROL NOT RUN: tail'))).toEqual([]);
    // ```
    assert!(filter.push_chunk(b"A CONTROL NOT RUN: tail").is_empty());
    // What: finish and check the pending line is returned.
    // Why:  the wrapper checks the unfinished tail at end of stream.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(filter.finish()).toBe('A CONTROL NOT RUN: tail');
    // ```
    assert_eq!(
        filter.finish(),
        Some(String::from("A CONTROL NOT RUN: tail"))
    );
    // What: finish a second time and check it is empty.
    // Why:  the pending buffer was cleared by the first finish.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(filter.finish()).toBeUndefined();
    // ```
    assert_eq!(filter.finish(), None);
}

/// A tail without the marker is dropped at finish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// filter.pushChunk(Buffer.from('plain tail')); expect(filter.finish()).toBeUndefined();
/// ```
#[test]
fn unrelated_unfinished_tail_is_dropped_at_finish() {
    // What: create one filter for a plain tail.
    // Why:  the finish branch without a marker must clear it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const filter = new NotRunFilter();
    // ```
    let mut filter: BtrfsHostCommandNotRunFilter = BtrfsHostCommandNotRunFilter::new();
    // What: feed plain text with no newline.
    // Why:  no marker line is completed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.deepEqual(filter.pushChunk(Buffer.from('plain tail')), []);
    // ```
    assert!(filter.push_chunk(b"plain tail").is_empty());
    // What: finish and check the plain tail is not returned.
    // Why:  only lines holding the marker reach the summary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(filter.finish()).toBeUndefined();
    // ```
    assert_eq!(filter.finish(), None);
}

/// Invalid UTF-8 is decoded lossily without losing the following marker line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// filter.pushChunk(Buffer.from([0xff, 0x0a, ...Buffer.from('A CONTROL NOT RUN: x\n')]));
/// ```
#[test]
fn invalid_utf8_chunk_keeps_the_following_marker_line() {
    // What: create one filter for raw bytes.
    // Why:  the wrapper tees raw bytes but scans lossy text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const filter = new NotRunFilter();
    // ```
    let mut filter: BtrfsHostCommandNotRunFilter = BtrfsHostCommandNotRunFilter::new();
    // What: build a chunk with an invalid byte line then a marker line.
    // Why:  invalid UTF-8 must become one replacement character and not break the scan.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chunk = Buffer.concat([Buffer.from([0xff, 0x0a]), Buffer.from('A CONTROL NOT RUN: x\n')]);
    // ```
    let mut chunk: Vec<u8> = vec![0xff, b'\n'];
    chunk.extend_from_slice(b"A CONTROL NOT RUN: x\n");
    // What: feed the mixed chunk and check only the marker line is kept.
    // Why:  the invalid line has no marker and the marker line stays intact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(filter.pushChunk(chunk)).toEqual(['A CONTROL NOT RUN: x']);
    // ```
    assert_eq!(
        filter.push_chunk(chunk.as_slice()),
        vec![String::from("A CONTROL NOT RUN: x")]
    );
}

/// A split multibyte character becomes replacement text like Node chunk decoding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// filter.pushChunk(Buffer.from([0xe2, 0x82])); filter.pushChunk(Buffer.from([0xac, 0x0a]));
/// ```
#[test]
fn split_multibyte_character_is_replacement_text_like_node_chunks() {
    // What: create one filter for split UTF-8 bytes.
    // Why:  Node decodes each Buffer chunk separately with replacement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const filter = new NotRunFilter();
    // ```
    let mut filter: BtrfsHostCommandNotRunFilter = BtrfsHostCommandNotRunFilter::new();
    // What: feed the first two bytes of a three-byte character and a newline later.
    // Why:  the pending text carries the replacement characters across chunks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(filter.pushChunk(Buffer.from([0xe2, 0x82]))).toEqual([]);
    // expect(filter.pushChunk(Buffer.from([0xac, 0x0a]))).toEqual([]);
    // ```
    assert!(filter.push_chunk(&[0xe2, 0x82]).is_empty());
    assert!(filter.push_chunk(&[0xac, b'\n']).is_empty());
    // What: feed a marker line after the split character and check it still matches.
    // Why:  replacement text must not stop later line scanning.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(filter.pushChunk(Buffer.from('A CONTROL NOT RUN: after\n'))).toEqual(['A CONTROL NOT RUN: after']);
    // ```
    assert_eq!(
        filter.push_chunk(b"A CONTROL NOT RUN: after\n"),
        vec![String::from("A CONTROL NOT RUN: after")]
    );
}

/// The shared summary reader excludes PID-namespace lines and deduplicates controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// notRunControlLinesFromLinesOf({ lines });
/// ```
#[test]
fn filter_lines_feed_the_shared_summary_reader() {
    // What: create one filter for lines both summary-relevant and ignored.
    // Why:
    //  the filter keeps every marker line and the shared reader decides which count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const filter = new NotRunFilter();
    // ```
    let mut filter: BtrfsHostCommandNotRunFilter = BtrfsHostCommandNotRunFilter::new();
    // What: feed a PID namespace line, a duplicate and an unnamed marker line.
    // Why:  the shared summary must skip the first and deduplicate the marker/control pair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // filter.pushChunk(Buffer.from('PID NAMESPACE CONTROL NOT RUN: x\nA CONTROL NOT RUN: one\nA CONTROL NOT RUN: one\nCONTROL NOT RUN\n'));
    // ```
    let mut lines: Vec<String> = filter.push_chunk(
        b"PID NAMESPACE CONTROL NOT RUN: pid\nBTRFS CONTROL NOT RUN: one\nBTRFS CONTROL NOT RUN: one\nCONTROL NOT RUN\n",
    );
    // What: add any unfinished marker tail to the same list.
    // Why:  the runner appends the finish result before summarizing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tail = filter.finish(); if (tail !== undefined) lines.push(tail);
    // ```
    if let Some(tail) = filter.finish() {
        lines.push(tail);
    }
    // What: run the shared summary over the filter's lines.
    // Why:  this checks the integration point the runner uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const summary = notRunControlLinesFromLinesOf({ lines });
    // ```
    let summary: Vec<String> = not_run_control_lines_from_lines_of(lines.as_slice());
    assert_eq!(
        summary,
        vec![
            String::from("not run: BTRFS CONTROL NOT RUN: one"),
            String::from("not run: UNNAMED CONTROL NOT RUN"),
            String::from(
                "not run: 2 controls this run's log names as not run, none of them counted as passed"
            ),
        ]
    );
}
