//! What:
//!     Tests of the search's answer order,
//!     its rule,
//!     equal similarities,
//!     a `k` larger than the collection,
//!     an empty collection,
//!     every index excluded from being its own neighbour,
//!     and the search refusals.
//! Why:
//!     The answer must be the same on every run and with any number of threads,
//!     and the caller's rule must be the only thing that forbids a pair besides the query itself.

/// What:
///     `crate::test_support_tests::{generate_f32, generate_i8}` make deterministic rows for the thread and ordering tests.
/// Why:
///     The multi-vector tests need varied vectors without external randomness.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { generateF32, generateI8 } from "./test_support_tests.ts";
/// ```
use crate::test_support_tests::{
    generate_f32,
    generate_i8,
};
/// What:
///     `crate::{Error, Neighbour, Vectors}` are the refusal type,
///     the answer record and the collection under test.
/// Why:
///     The tests use the public surface a caller sees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Error, type Neighbour, Vectors } from "./index.ts";
/// ```
use crate::{
    Error,
    Neighbour,
    Vectors,
};

/// What:
///     `fn collection_from_bytes(width: usize, rows: &[&[i8]]) -> Vectors` builds a collection from explicit rows.
///     `&[&[i8]]` is a borrowed list of borrowed rows (siblings:
///     `Vec<Vec<i8>>`,
///     `&[Vec<i8>]`).
/// Why:
///     The hand-made cases read more clearly as a table of small rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectionFromBytes(width: number, rows: number[][]): Vectors { /* add each row */ }
/// ```
fn collection_from_bytes(
    width: usize,
    rows: &[&[i8]],
) -> Vectors {
    // What:     `let mut vectors: Vectors = Vectors::new(width).expect(...)` makes an empty collection of this width.
    // Why:      Each row in the table is added by `add_bytes`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const vectors = Vectors.new(width);
    // ```
    let mut vectors: Vectors = Vectors::new(width).expect("the hand-made width is nonzero");
    // What:     `for row in rows` visits each borrowed row.
    // Why:      Every row is added in table order, so its index is its row's position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const row of rows) vectors.addBytes(row);
    // ```
    for row in rows {
        // What:     `vectors.add_bytes(row).expect(...)` adds the row and panics if it is refused unexpectedly.
        // Why:      The hand-made rows are all nonzero and have the collection's width.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // vectors.addBytes(row);
        // ```
        vectors
            .add_bytes(row)
            .expect("a hand-made nonzero row of the collection's width is accepted");
    }
    // What:     Returns the filled collection.
    // Why:      The test searches it next.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return vectors;
    // ```
    return vectors;
}

/// What:
///     `fn indices(answer: &[Neighbour]) -> Vec<usize>` extracts only the answer indices for concise comparison.
///     `&[Neighbour]` is a borrowed answer list;
///     `Vec<usize>` is an owned list of indices.
/// Why:
///     Several tests assert the order of indices and do not need the similarity numbers in the expected value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const indices = (answer: Neighbour[]): number[] => answer.map((neighbour) => neighbour.index);
/// ```
fn indices(answer: &[Neighbour]) -> Vec<usize> {
    // What:     `let mut result: Vec<usize> = Vec::with_capacity(answer.len());` reserves one index per answer.
    // Why:      The result holds each answer's index in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result: number[] = [];
    // ```
    let mut result: Vec<usize> = Vec::with_capacity(answer.len());
    // What:     `for neighbour in answer` borrows each answer record.
    // Why:      Only its index is collected.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const neighbour of answer) result.push(neighbour.index);
    // ```
    for neighbour in answer {
        // What:     Appends this answer's index to the result list.
        // Why:      The caller compares expected and actual index order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // result.push(neighbour.index);
        // ```
        result.push(neighbour.index);
    }
    // What:     Returns the collected indices.
    // Why:      The assertion compares them with the expected order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return result;
    // ```
    return result;
}

/// What:
///     `#[test] fn equal_similarities_are_ordered_by_index()` checks the tie rule on identical candidates.
/// Why:
///     The brief orders equal similarities by index so answers are the same on every run and thread count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it("orders equal similarities by index", () => { /* tie expectations */ });
/// ```
#[test]
fn equal_similarities_are_ordered_by_index() {
    // What:     Makes four rows: a query along x, three identical rows along y, and a row at 45 degrees.
    // Why:      The three identical rows have equal cosine similarity zero to the query, and the 45-degree row is nearest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const vectors = collectionFromBytes(4, [[127,0,0,0], [0,127,0,0], [0,127,0,0], [0,127,0,0], [127,127,0,0]]);
    // ```
    let vectors: Vectors = collection_from_bytes(
        4,
        &[
            &[127, 0, 0, 0],
            &[0, 127, 0, 0],
            &[0, 127, 0, 0],
            &[0, 127, 0, 0],
            &[127, 127, 0, 0],
        ],
    );
    // What:     Asks for the three nearest others of query zero.
    // Why:      The 45-degree row is first, then the tied rows in ascending index order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = vectors.nearestChosen([0], 3, () => true, 1)[0];
    // ```
    let answers: Vec<Vec<Neighbour>> = vectors
        .nearest_chosen(&[0], 3, |_query, _candidate| return true, 1)
        .expect("a valid query with one thread searches");
    // What:     Asserts the answer's indices are exactly 4, 1 and 2.
    // Why:      Row 4 is nearest, and rows 1 and 2 tie at similarity zero and are ordered by index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(indices(answer)).toEqual([4, 1, 2]);
    // ```
    assert_eq!(indices(&answers[0]), vec![4, 1, 2]);
    // What:     Makes a second table whose three identical candidates have equal positive similarity to a 45-degree query.
    // Why:      A second tie case checks equal nonzero scores, not only the orthogonal zero score.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const positiveTies = collectionFromBytes(2, [[127,127], [127,0], [127,0], [127,0]]);
    // ```
    let positive_ties: Vectors =
        collection_from_bytes(2, &[&[127, 127], &[127, 0], &[127, 0], &[127, 0]]);
    // What:     Asks for the three nearest others of query zero in the second table.
    // Why:      All three candidates tie at similarity one over the square root of two.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tiedAnswer = positiveTies.nearestChosen([0], 3, () => true, 1)[0];
    // ```
    let tied_answers: Vec<Vec<Neighbour>> = positive_ties
        .nearest_chosen(&[0], 3, |_query, _candidate| return true, 4)
        .expect("a valid query with four threads searches");
    // What:     Asserts the tied candidates come out in index order 1, 2, 3.
    // Why:      Equal positive similarities are still ordered by index, also with several threads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(indices(tiedAnswer)).toEqual([1, 2, 3]);
    // ```
    assert_eq!(indices(&tied_answers[0]), vec![1, 2, 3]);
    // What:     Asserts the three tied similarities are exactly equal.
    // Why:      The tie rule applies because the computed scores are equal, not merely close.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(tiedAnswer[0].similarity).toBe(tiedAnswer[1].similarity);
    // ```
    assert_eq!(tied_answers[0][0].similarity, tied_answers[0][1].similarity);
    assert_eq!(tied_answers[0][1].similarity, tied_answers[0][2].similarity);
}

/// What:
///     `#[test] fn one_and_several_threads_give_the_same_answer()` compares thread counts on varied vectors.
/// Why:
///     The brief requires the same answer with any number of threads,
///     including one query split across candidates and many queries split across workers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it("gives the same answer with one and several threads", () => { /* compare thread counts */ });
/// ```
#[test]
fn one_and_several_threads_give_the_same_answer() {
    // What:     Builds 24 varied vectors of width 64 from deterministic floats.
    // Why:      Different vectors produce distinct similarities and non-trivial top-k answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const vectors = Vectors.new(64); for (let i = 0; i < 24; i += 1) vectors.addF32(generateF32(i, 64));
    // ```
    let mut vectors: Vectors = Vectors::new(64).expect("width 64 is nonzero");
    // What:     `for seed in 0..24u32` visits twenty-four seeds; `u32` is the generator's seed type.
    // Why:      Each vector gets its own deterministic row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let seed = 0; seed < 24; seed += 1) { /* add one vector */ }
    // ```
    for seed in 0..24u32 {
        // What:     `let row: Vec<f32> = generate_f32(seed, 64);` generates this vector's numbers.
        // Why:      `add_f32` scales them to signed bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const row = generateF32(seed, 64);
        // ```
        let row: Vec<f32> = generate_f32(seed, 64);
        // What:     Adds this row to the collection.
        // Why:      The collection needs varied vectors for the search tests.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // vectors.addF32(row);
        // ```
        vectors
            .add_f32(&row)
            .expect("a generated nonzero finite row is accepted");
    }
    // What:     Lists five chosen query indices.
    // Why:      More than one query exercises the query-splitting worker path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const queries = [0, 3, 7, 11, 23];
    // ```
    let queries: [usize; 5] = [0, 3, 7, 11, 23];
    // What:     Searches the chosen queries with one thread and with four threads, all pairs allowed.
    // Why:      Both answers must be identical including similarity bits and index order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const one = vectors.nearestChosen(queries, 5, () => true, 1);
    // const four = vectors.nearestChosen(queries, 5, () => true, 4);
    // ```
    let with_one: Vec<Vec<Neighbour>> = vectors
        .nearest_chosen(&queries, 5, |_query, _candidate| return true, 1)
        .expect("a valid chosen search succeeds");
    // What:     Runs the same chosen search with four threads.
    // Why:      The query workers split across four threads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const withFour = vectors.nearestChosen(queries, 5, () => true, 4);
    // ```
    let with_four: Vec<Vec<Neighbour>> = vectors
        .nearest_chosen(&queries, 5, |_query, _candidate| return true, 4)
        .expect("a valid chosen search succeeds");
    // What:     Asserts the one-thread and four-thread answers are equal.
    // Why:      The thread count must not change any answer or tie order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(withFour).toEqual(withOne);
    // ```
    assert_eq!(with_four, with_one);
    // What:     Searches the single query zero with one and with four threads.
    // Why:      A single query with several threads splits candidates across workers and must still give the same answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(vectors.nearestChosen([0], 5, () => true, 4)).toEqual(vectors.nearestChosen([0], 5, () => true, 1));
    // ```
    let single_one: Vec<Vec<Neighbour>> = vectors
        .nearest_chosen(&[0], 5, |_query, _candidate| return true, 1)
        .expect("a valid single-query search succeeds");
    // What:     Runs the single query with four threads.
    // Why:      The candidate range is split into four chunks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const singleFour = vectors.nearestChosen([0], 5, () => true, 4);
    // ```
    let single_four: Vec<Vec<Neighbour>> = vectors
        .nearest_chosen(&[0], 5, |_query, _candidate| return true, 4)
        .expect("a valid single-query search succeeds");
    // What:     Asserts the single-query answers are equal for both thread counts.
    // Why:      Merging partial heaps must preserve the sequential answer exactly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(singleFour).toEqual(singleOne);
    // ```
    assert_eq!(single_four, single_one);
    // What:     Searches all vectors with one and with four threads.
    // Why:      The all-vectors path must also be independent of the thread count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(vectors.nearestAll(3, () => true, 4)).toEqual(vectors.nearestAll(3, () => true, 1));
    // ```
    let all_one: Vec<Vec<Neighbour>> = vectors
        .nearest_all(3, |_query, _candidate| return true, 1)
        .expect("a valid all-vectors search succeeds");
    // What:     Runs the all-vectors search with four threads.
    // Why:      Query workers split the 24 queries across four threads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const allFour = vectors.nearestAll(3, () => true, 4);
    // ```
    let all_four: Vec<Vec<Neighbour>> = vectors
        .nearest_all(3, |_query, _candidate| return true, 4)
        .expect("a valid all-vectors search succeeds");
    // What:     Asserts the all-vectors answers match between thread counts and cover every query.
    // Why:      Every stored vector is a query, in index order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(allFour).toEqual(allOne); expect(allFour.length).toBe(24);
    // ```
    assert_eq!(all_four, all_one);
    assert_eq!(all_four.len(), 24);
}

/// What:
///     `#[test] fn the_rule_forbids_pairs_and_self_is_never_returned()` checks the caller's rule and self exclusion.
/// Why:
///     The first user leaves out passages of the same file,
///     and a query must never be its own neighbour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it("honours the compare rule and excludes self", () => { /* forbidden pairs */ });
/// ```
#[test]
fn the_rule_forbids_pairs_and_self_is_never_returned() {
    // What:     Makes five rows and a parallel group table: indices 0 and 1 are in group zero, 2 and 4 in group one, 3 in group two.
    // Why:      Index 1 is identical to query zero and would be nearest, but the rule forbids its group.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const vectors = collectionFromBytes(2, [[127,0], [127,0], [0,127], [127,127], [0,127]]);
    // ```
    let vectors: Vectors = collection_from_bytes(
        2,
        &[&[127, 0], &[127, 0], &[0, 127], &[127, 127], &[0, 127]],
    );
    // What:     `let groups: [usize; 5] = [0, 0, 1, 2, 1];` assigns each vector its group, standing in for a passage's file.
    // Why:      The rule compares group numbers, as the first user compares passage files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const groups = [0, 0, 1, 2, 1];
    // ```
    let groups: [usize; 5] = [0, 0, 1, 2, 1];
    // What:     Searches query zero with a rule that forbids candidates in the query's group.
    //     The closure `|first, second| return groups[first] != groups[second]` borrows `groups` and returns true only for different groups.
    // Why:      Index 1 is forbidden; indices 2, 3 and 4 are allowed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answers = vectors.nearestChosen([0], 5, (first, second) => groups[first] !== groups[second], 1);
    // ```
    let answers: Vec<Vec<Neighbour>> = vectors
        .nearest_chosen(
            &[0],
            5,
            |first, second| return groups[first] != groups[second],
            1,
        )
        .expect("a valid query with a group rule searches");
    // What:     Asserts the answer indices are 3, 2 and 4 in that order.
    // Why:      Row 3 has positive similarity, and rows 2 and 4 tie at zero and sort by index; index 1 was forbidden.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(indices(answers[0])).toEqual([3, 2, 4]);
    // ```
    assert_eq!(indices(&answers[0]), vec![3, 2, 4]);
    // What:     Asserts no returned index shares the query's group.
    // Why:      The rule's forbidden pairs must never appear.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(answers[0].every((neighbour) => groups[neighbour.index] !== groups[0])).toBe(true);
    // ```
    assert!(
        answers[0]
            .iter()
            .all(|neighbour| return groups[neighbour.index] != groups[0])
    );
    // What:     Searches query zero with a rule that forbids every pair.
    // Why:      A rule can forbid all candidates, giving an empty answer list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const forbidden = vectors.nearestChosen([0], 5, () => false, 2);
    // ```
    let forbidden: Vec<Vec<Neighbour>> = vectors
        .nearest_chosen(&[0], 5, |_first, _second| return false, 2)
        .expect("a valid query with an always-false rule searches");
    // What:     Asserts the always-false rule gives an empty answer.
    // Why:      No candidate may be compared, so none can be returned.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(forbidden[0]).toEqual([]);
    // ```
    assert!(forbidden[0].is_empty());
    // What:     Asserts the query never appears in any answer of an all-vectors search with an always-true rule.
    // Why:      Every vector is excluded as its own neighbour.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const all = vectors.nearestAll(5, () => true, 2);
    // expect(all.every((answer, query) => answer.every((neighbour) => neighbour.index !== query))).toBe(true);
    // ```
    let all_answers: Vec<Vec<Neighbour>> = vectors
        .nearest_all(5, |_first, _second| return true, 2)
        .expect("a valid all-vectors search succeeds");
    // What:     `for (query, answer) in all_answers.iter().enumerate()` walks each query index and its answer.
    // Why:      Each answer must exclude its own query index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // allAnswers.forEach((answer, query) => { /* assert query absent */ });
    // ```
    for (query, answer) in all_answers.iter().enumerate() {
        // What:     Asserts no neighbour of `answer` has the index `query`.
        // Why:      A vector is never its own neighbour.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(answer.every((neighbour) => neighbour.index !== query)).toBe(true);
        // ```
        assert!(
            answer
                .iter()
                .all(|neighbour| return neighbour.index != query)
        );
    }
}

/// What:
///     `#[test] fn k_larger_than_the_collection_returns_every_other_vector()` checks `k` above the stored count and `k` zero.
/// Why:
///     A caller may ask for more neighbours than exist,
///     and the answer holds every allowed other vector without padding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it("handles k larger than the collection and k zero", () => { /* checks */ });
/// ```
#[test]
fn k_larger_than_the_collection_returns_every_other_vector() {
    // What:     Makes three rows of width two with distinct directions.
    // Why:      A query has exactly two other vectors to return however large `k` is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const vectors = collectionFromBytes(2, [[127,0], [0,127], [127,127]]);
    // ```
    let vectors: Vectors = collection_from_bytes(2, &[&[127, 0], &[0, 127], &[127, 127]]);
    // What:     Searches query zero for ten neighbours although only two other rows exist.
    // Why:      The answer must hold both other rows in similarity order with no panic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosen = vectors.nearestChosen([0], 10, () => true, 2);
    // ```
    let chosen: Vec<Vec<Neighbour>> = vectors
        .nearest_chosen(&[0], 10, |_first, _second| return true, 2)
        .expect("a valid query with a large k searches");
    // What:     Asserts the answer indices are 2 (45 degrees) then 1 (orthogonal).
    // Why:      Every other vector is returned, nearest first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(indices(chosen[0])).toEqual([2, 1]);
    // ```
    assert_eq!(indices(&chosen[0]), vec![2, 1]);
    // What:     Searches all three vectors for ten neighbours each.
    // Why:      Every all-vectors answer must hold exactly the other two rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const all = vectors.nearestAll(10, () => true, 2);
    // ```
    let all: Vec<Vec<Neighbour>> = vectors
        .nearest_all(10, |_first, _second| return true, 2)
        .expect("a valid all-vectors search with a large k succeeds");
    // What:     Asserts there are three answers and each holds two neighbours.
    // Why:      A collection of three returns the two other rows for each query.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(all.length).toBe(3); expect(all.every((answer) => answer.length === 2)).toBe(true);
    // ```
    assert_eq!(all.len(), 3);
    assert!(all.iter().all(|answer| return answer.len() == 2));
    // What:     Searches query zero for zero neighbours.
    // Why:      Zero requested neighbours gives an empty answer list even though other vectors exist.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(vectors.nearestChosen([0], 0, () => true, 1)[0]).toEqual([]);
    // ```
    let none: Vec<Vec<Neighbour>> = vectors
        .nearest_chosen(&[0], 0, |_first, _second| return true, 1)
        .expect("a valid query with k zero searches");
    // What:     Asserts the zero-k answer is empty.
    // Why:      Requesting no neighbours returns none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(none[0]).toEqual([]);
    // ```
    assert!(none[0].is_empty());
}

/// What:
///     `#[test] fn an_empty_collection_searches_to_no_answers()` checks the empty collection and its readers.
/// Why:
///     An empty collection is valid and every search over it must finish without workers or answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it("searches an empty collection to no answers", () => { /* empty checks */ });
/// ```
#[test]
fn an_empty_collection_searches_to_no_answers() {
    // What:     Makes an empty collection of width four.
    // Why:      No vector was added, but the width is valid.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const vectors = Vectors.new(4);
    // ```
    let vectors: Vectors = Vectors::new(4).expect("width four is valid");
    // What:     Searches all vectors for five neighbours with two threads.
    // Why:      The all-vectors answer is an empty outer list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(vectors.nearestAll(5, () => true, 2)).toEqual([]);
    // ```
    let all: Vec<Vec<Neighbour>> = vectors
        .nearest_all(5, |_first, _second| return true, 2)
        .expect("an empty collection searches to no answers");
    // What:     Asserts the all-vectors answer list is empty.
    // Why:      There are no queries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(all).toEqual([]);
    // ```
    assert!(all.is_empty());
    // What:     Searches an empty chosen query list.
    // Why:      No chosen queries also gives an empty answer list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(vectors.nearestChosen([], 5, () => true, 2)).toEqual([]);
    // ```
    let chosen_empty: Vec<Vec<Neighbour>> = vectors
        .nearest_chosen(&[], 5, |_first, _second| return true, 2)
        .expect("an empty chosen list searches to no answers");
    // What:     Asserts the empty chosen list gives an empty answer list.
    // Why:      There are no answers to allocate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(chosenEmpty).toEqual([]);
    // ```
    assert!(chosen_empty.is_empty());
    // What:     Asks the empty collection for query zero.
    // Why:      Index zero names no stored vector, so the search is refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(vectors.nearestChosen([0], 5, () => true, 1)).toEqual({ kind: "unknown-query", index: 0 });
    // ```
    assert_eq!(
        vectors.nearest_chosen(&[0], 5, |_first, _second| return true, 1),
        Err(Error::UnknownQuery {
            index: 0,
        })
    );
}

/// What:
///     `#[test] fn unknown_queries_and_zero_threads_are_refused()` checks the search refusals and their messages.
/// Why:
///     A bad query index or zero threads must be refused before workers start,
///     and the sentences must say what was wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it("refuses unknown queries and zero threads", () => { /* checks */ });
/// ```
#[test]
fn unknown_queries_and_zero_threads_are_refused() {
    // What:     Makes a one-vector collection of width two.
    // Why:      Query zero is valid and query one is outside.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const vectors = collectionFromBytes(2, [[127, 0]]);
    // ```
    let vectors: Vectors = collection_from_bytes(2, &[&[127, 0]]);
    // What:     Asks for queries zero and one, where one is outside.
    // Why:      The whole request must fail with the first bad index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(vectors.nearestChosen([0, 1], 1, () => true, 2)).toEqual({ kind: "unknown-query", index: 1 });
    // ```
    assert_eq!(
        vectors.nearest_chosen(&[0, 1], 1, |_first, _second| return true, 2),
        Err(Error::UnknownQuery {
            index: 1,
        })
    );
    // What:     Asks for zero threads in both search methods.
    // Why:      A search with no thread cannot run and must be refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(vectors.nearestChosen([0], 1, () => true, 0)).toEqual({ kind: "zero-threads" });
    // expect(vectors.nearestAll(1, () => true, 0)).toEqual({ kind: "zero-threads" });
    // ```
    assert_eq!(
        vectors.nearest_chosen(&[0], 1, |_first, _second| return true, 0),
        Err(Error::ZeroThreads)
    );
    assert_eq!(
        vectors.nearest_all(1, |_first, _second| return true, 0),
        Err(Error::ZeroThreads)
    );
    // What:     Checks the printed unknown-query and zero-threads sentences.
    // Why:      A caller printing the error sees the bad index and the needed thread count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(String(new Error("unknown-query"))).toContain("1"); expect(String(new Error("zero-threads"))).toContain("one thread");
    // ```
    assert!(
        Error::UnknownQuery {
            index: 1,
        }
        .to_string()
        .contains('1')
    );
    assert!(Error::ZeroThreads.to_string().contains("one thread"));
}

/// What:
///     `#[test] fn answers_are_sorted_by_highest_similarity_first()` checks that a larger answer list is ordered by the similarity field.
/// Why:
///     The brief requires highest similarity first,
///     and ties ordered by index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it("sorts answers by highest similarity first", () => { /* order checks */ });
/// ```
#[test]
fn answers_are_sorted_by_highest_similarity_first() {
    // What:     Builds 12 varied vectors of width 32 from deterministic bytes.
    // Why:      The answer should have distinct similarities in descending order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const vectors = Vectors.new(32); for (let i = 0; i < 12; i += 1) vectors.addBytes(generateI8(i, 32));
    // ```
    let mut vectors: Vectors = Vectors::new(32).expect("width 32 is nonzero");
    // What:     `for seed in 0..12u32` visits twelve seeds.
    // Why:      Each vector gets a different deterministic row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let seed = 0; seed < 12; seed += 1) vectors.addBytes(generateI8(seed, 32));
    // ```
    for seed in 0..12u32 {
        // What:     Generates one row of signed bytes.
        // Why:      The collection is filled through `add_bytes`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const row = generateI8(seed, 32);
        // ```
        let row: Vec<i8> = generate_i8(seed, 32);
        // What:     Adds the row to the collection.
        // Why:      The search needs several vectors to rank.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // vectors.addBytes(row);
        // ```
        vectors
            .add_bytes(&row)
            .expect("a generated row of 32 bytes is nonzero and accepted");
    }
    // What:     Searches query zero for all eleven other vectors with four threads.
    // Why:      The full ranking shows the similarity order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = vectors.nearestChosen([0], 11, () => true, 4)[0];
    // ```
    let answers: Vec<Vec<Neighbour>> = vectors
        .nearest_chosen(&[0], 11, |_first, _second| return true, 4)
        .expect("a valid query with four threads searches");
    // What:     `let answer: &[Neighbour] = &answers[0];` borrows the first answer list as a slice.
    // Why:      The order assertions read it without moving it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = answers[0];
    // ```
    let answer: &[Neighbour] = &answers[0];
    // What:     Asserts there are eleven answers.
    // Why:      The collection has twelve vectors and the query is excluded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(answer.length).toBe(11);
    // ```
    assert_eq!(answer.len(), 11);
    // What:     `for pair in answer.windows(2)` walks each neighbouring pair of answers.
    //     `windows(2)` yields borrowed two-element slices overlapping by one.
    // Why:      Checking every pair catches any rise in similarity.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i + 1 < answer.length; i += 1) { /* compare answer[i] and answer[i+1] */ }
    // ```
    for pair in answer.windows(2) {
        // What:     Reads the two neighbours of this pair.
        // Why:      Their order is what the assertion checks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [first, second] = pair;
        // ```
        let first: Neighbour = pair[0];
        // What:     `second` is the following neighbour.
        // Why:      Its similarity must not be larger than the first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const second = pair[1];
        // ```
        let second: Neighbour = pair[1];
        // What:     Asserts first's similarity is at least second's, or they are equal and first's index is smaller.
        // Why:      This is exactly the brief's ordering.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(first.similarity > second.similarity || (first.similarity === second.similarity && first.index < second.index)).toBe(true);
        // ```
        assert!(
            first.similarity > second.similarity
                || (first.similarity == second.similarity && first.index < second.index),
            "answers must sort by similarity descending and index ascending"
        );
    }
}
