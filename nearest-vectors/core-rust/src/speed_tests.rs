//! What:
//!     A speed test that times the byte search against a plain `f32` search of the same vectors in turns in one run.
//! Why:
//!     The repository's Rust rules ask every crate to have an automatic test of how fast it is (`HFM`),
//!     and a fixed time says nothing on a computer other work shares;
//!     the shared turns helper compares the two sides in the same run and says whether the run learned anything.

/// What:
///     Imports the shared comparison of two programs from the repository's turns crate:
///     `compare_two_programs` runs the subject and the control in turns and judges their ratio;
///     `Rounds` gives the warm-up,
///     least and most counted rounds;
///     `Side` names the subject or the control;
///     `TimeASide` is the interface a caller implements to time one side.
/// Why:
///     Taking turns in the same run keeps a busy computer's load out of the ratio,
///     and the helper is what the repository's package test kinds check looks for as a speed test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compareTwoPrograms, type Rounds, type Side, type TimeASide } from "@monochromatic-dev/speed-comparison-in-turns";
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::{
    Rounds,
    Side,
    TimeASide,
    compare_two_programs,
};
/// What:
///     Imports `Bounds`,
///     the figure and limits the judge reads,
///     and `Figure`,
///     which chooses the fastest or middle turn.
/// Why:
///     The bounds belong to this test,
///     and the fastest turn is nearest to what one turn of the work costs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Bounds, type Figure } from "@monochromatic-dev/speed-comparison-in-turns";
/// ```
use monochromatic_speed_comparison_in_turns::judging_the_turns::{
    Bounds,
    Figure,
};

/// What:
///     `crate::Vectors` is the byte collection under test.
/// Why:
///     The subject side times `nearest_chosen` on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Vectors } from "./index.ts";
/// ```
use crate::Vectors;
/// What:
///     `crate::test_support_tests::generate_f32` makes deterministic embedding-like rows.
/// Why:
///     The speed fixture needs varied `f32` rows without a random-number dependency.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { generateF32 } from "./test_support_tests.ts";
/// ```
use crate::test_support_tests::generate_f32;
/// What:
///     `std::hint::black_box` hands a value to the compiler without letting it assume the value is unused.
/// Why:
///     The timed work must not be optimised away because its answer is not read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: TS has no such compiler hint.
/// ```
use std::hint::black_box;
/// What:
///     `Duration` is a length of time and `Instant` is a clock point that only moves forward.
///     Their siblings are `SystemTime` (wall-clock time) and plain milliseconds.
/// Why:
///     A turn between the two sides is timed on the clock and answers a `Duration`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now() returns milliseconds as a number.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///     `const SPEED_VECTOR_COUNT: usize = 1024` is how many vectors the speed fixture holds.
/// Why:
///     Enough vectors make each turn take milliseconds while keeping the fixture small.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPEED_VECTOR_COUNT = 1024;
/// ```
const SPEED_VECTOR_COUNT: usize = 1024;
/// What:
///     `const SPEED_WIDTH: usize = 1024` is the plan's vector width.
/// Why:
///     The first user's vectors have 1024 numbers,
///     so the timed work matches its width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPEED_WIDTH = 1024;
/// ```
const SPEED_WIDTH: usize = 1024;
/// What:
///     `const SPEED_QUERY_INDICES: [usize; 4] = [0, 1, 2, 3]` times four chosen queries in each turn.
/// Why:
///     Four queries give each turn enough work to measure above the clock's noise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPEED_QUERY_INDICES = [0, 1, 2, 3];
/// ```
const SPEED_QUERY_INDICES: [usize; 4] = [0, 1, 2, 3];
/// What:
///     `const SPEED_NEIGHBOURS: usize = 5` asks for the first user's five nearest neighbours.
/// Why:
///     The timed answer work matches the first user's request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPEED_NEIGHBOURS = 5;
/// ```
const SPEED_NEIGHBOURS: usize = 5;
/// What:
///     `const SPEED_THREADS: usize = 1` runs both sides on one thread.
/// Why:
///     One thread times the product and memory layout without thread start-up in every turn;
///     both sides share the comparison's single worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPEED_THREADS = 1;
/// ```
const SPEED_THREADS: usize = 1;
/// What:
///     `const MOST_TIMES_OF_PLAIN_SEARCH: f64 = 0.5` is the highest ratio the byte search may take against the plain `f32` search.
/// Why:
///     The byte search with AVX2 does far fewer bytes and wider arithmetic than the plain `f32` search;
///     the measured ratio on this fixture was 0.047 on 2026-12-26,
///     and 0.5 still asks for at least twice the speed while leaving room for a different processor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_TIMES_OF_PLAIN_SEARCH = 0.5;
/// ```
const MOST_TIMES_OF_PLAIN_SEARCH: f64 = 0.5;
/// What:
///     `const MOST_CONTROL_SPREAD: f64 = 2.0` is how far the two control arms may differ before the run says nothing.
/// Why:
///     The control runs the same plain search twice in each round;
///     measured rounds on a shared computer spread by little,
///     and 2.0 leaves room for a preempted turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_CONTROL_SPREAD = 2.0;
/// ```
const MOST_CONTROL_SPREAD: f64 = 2.0;
/// What:
///     `const WARM_UP_ROUNDS: usize = 2` throws away two rounds before counting.
/// Why:
///     The first turns warm caches and allocator pages and are not representative.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WARM_UP_ROUNDS = 2;
/// ```
const WARM_UP_ROUNDS: usize = 2;
/// What:
///     `const ROUNDS_AT_LEAST: usize = 3` counts three rounds before a first verdict.
/// Why:
///     Three rounds cost little and give the judge more than one turn per side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROUNDS_AT_LEAST = 3;
/// ```
const ROUNDS_AT_LEAST: usize = 3;
/// What:
///     `const ROUNDS_AT_MOST: usize = 8` lets a noisy comparison take more rounds before a failing verdict.
/// Why:
///     One busy moment costs rounds instead of a false failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROUNDS_AT_MOST = 8;
/// ```
const ROUNDS_AT_MOST: usize = 8;

/// What:
///     `PlainVectors` holds the same fixture as flat `f32` numbers with precomputed inverse lengths,
///     for the plain `f32` control search.
///     `width` is one row's number count,
///     `data` the owned flat block of `f32` numbers,
///     and `inverse_norms` one over each row's length.
/// Why:
///     The control must do the same job as the subject on the same fixture without using the crate under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PlainVectors { width: number; data: Float32Array; inverseNorms: Float32Array; }
/// ```
struct PlainVectors {
    /// One row's number count.
    width: usize,
    /// Every row's `f32` numbers one after another.
    data: Vec<f32>,
    /// One over the Euclidean length of each row.
    inverse_norms: Vec<f32>,
}

/// What:
///     `impl PlainVectors` builds the control's flat `f32` block and runs its plain cosine search.
/// Why:
///     The control needs no crate code,
///     so the comparison times the byte search against ordinary `f32` arithmetic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PlainVectors { /* methods below */ }
/// ```
impl PlainVectors {
    /// What:
    ///     `fn from_rows(rows: &[Vec<f32>]) -> PlainVectors` flattens `f32` rows into one block and stores each row's inverse length.
    ///     `&[Vec<f32>]` borrows a list of owned number rows.
    /// Why:
    ///     The control search reads the flat block and multiplies by the stored inverse lengths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static fromRows(rows: number[][]): PlainVectors { /* flatten and compute inverse norms */ }
    /// ```
    fn from_rows(rows: &[Vec<f32>]) -> PlainVectors {
        // What:     `let width: usize = rows.first().map_or(0, |row| return row.len());` reads the first row's width or zero for no rows.
        //     `.first()` gives `Option<&Vec<f32>>`; `map_or(default, closure)` turns `None` into zero and `Some(row)` into its length.
        // Why:      The control block needs one row width.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const width = rows.length > 0 ? rows[0].length : 0;
        // ```
        let width: usize = rows.first().map_or(0, |row| return row.len());
        // What:     `let mut data: Vec<f32> = Vec::with_capacity(rows.len() * width);` reserves the flat block for all rows.
        // Why:      The control's layout matches the byte block's one contiguous block.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const data = new Float32Array(rows.length * width);
        // ```
        let mut data: Vec<f32> = Vec::with_capacity(rows.len() * width);
        // What:     `let mut inverse_norms: Vec<f32> = Vec::with_capacity(rows.len());` reserves one inverse length per row.
        // Why:      The control search multiplies by these instead of recomputing a length per candidate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const inverseNorms = new Float32Array(rows.length);
        // ```
        let mut inverse_norms: Vec<f32> = Vec::with_capacity(rows.len());
        // What:     `for row in rows` visits each owned `f32` row by borrow.
        // Why:      Its numbers are appended and its length stored.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const row of rows) { /* append and compute norm */ }
        // ```
        for row in rows {
            // What:     `let mut sum: f32 = 0.0;` starts this row's sum of squares.
            // Why:      The inverse length comes from its square root.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let sum = 0;
            // ```
            let mut sum: f32 = 0.0;
            // What:     `for value in row` visits each number of the row.
            // Why:      Every number contributes its square to the norm.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const value of row) sum += value * value;
            // ```
            for value in row {
                // What:     Adds this number's square to the sum.
                // Why:      The sum of squares gives the Euclidean length.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // sum += value * value;
                // ```
                sum += value * value;
            }
            // What:     `inverse_norms.push(1.0 / sum.sqrt())` stores one over this row's length.
            // Why:      The search multiplies by it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // inverseNorms.push(1 / Math.sqrt(sum));
            // ```
            inverse_norms.push(1.0 / sum.sqrt());
            // What:     `data.extend_from_slice(row)` appends this row's numbers to the flat block.
            // Why:      Every row is packed one after another.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // data.set(row, dataIndex); dataIndex += width;
            // ```
            data.extend_from_slice(row);
        }
        // What:     Returns the built plain control vectors.
        // Why:      The comparison times its plain search.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new PlainVectors(width, data, inverseNorms);
        // ```
        return PlainVectors {
            width,
            data,
            inverse_norms,
        };
    }

    /// What:
    ///     `fn row(&self, index: usize) -> &[f32]` borrows one row from the flat block.
    /// Why:
    ///     The plain search reads one row per candidate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// row(index: number): Float32Array { return this.data.subarray(index * this.width, (index + 1) * this.width); }
    /// ```
    fn row(
        &self,
        index: usize,
    ) -> &[f32] {
        // What:     `let start: usize = index * self.width;` computes this row's first position.
        // Why:      Rows are packed with this stride.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const start = index * this.width;
        // ```
        let start: usize = index * self.width;
        // What:     Borrows the half-open range from `start` to `start + width`.
        // Why:      The candidate loop reads the row's numbers through this borrowed slice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.data.subarray(start, start + this.width);
        // ```
        return &self.data[start..start + self.width];
    }

    /// What:
    ///     `fn nearest(&self, queries: &[usize], k: usize) -> Vec<Vec<(usize, f32)>>` runs the plain `f32` top-k search for each query.
    ///     Each answer is a list of `(index, similarity)` pairs,
    ///     best first.
    /// Why:
    ///     This is the control the byte search is timed against.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nearest(queries: number[], k: number): [number, number][][] { /* top-k f32 cosine search */ }
    /// ```
    fn nearest(
        &self,
        queries: &[usize],
        k: usize,
    ) -> Vec<Vec<(usize, f32)>> {
        // What:     `let count: usize = self.inverse_norms.len();` is the number of stored rows.
        // Why:      The search scans every row index below the count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const count = this.inverseNorms.length;
        // ```
        let count: usize = self.inverse_norms.len();
        // What:     `let mut answers: Vec<Vec<(usize, f32)>> = Vec::with_capacity(queries.len());` reserves one answer list per query.
        // Why:      The caller reads one answer per query in order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answers: [number, number][][] = [];
        // ```
        let mut answers: Vec<Vec<(usize, f32)>> = Vec::with_capacity(queries.len());
        // What:     `for query in queries` visits each query index by borrow.
        // Why:      Each query gets its own scan and answer list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const query of queries) { /* scan this query */ }
        // ```
        for query in queries {
            // What:     `let query_row: &[f32] = self.row(*query);` borrows the query's numbers; `*query` reads the copied index.
            // Why:      Every candidate's dot product reads the query row.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const queryRow = this.row(query);
            // ```
            let query_row: &[f32] = self.row(*query);
            // What:     `let query_inverse: f32 = self.inverse_norms[*query];` reads the query's inverse length.
            // Why:      Each similarity multiplies by it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const queryInverse = this.inverseNorms[query];
            // ```
            let query_inverse: f32 = self.inverse_norms[*query];
            // What:     `let mut best: Vec<(usize, f32)> = Vec::with_capacity(k);` holds the best `k` pairs, best first.
            // Why:      Only the best `k` candidates need to be kept.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const best: [number, number][] = [];
            // ```
            let mut best: Vec<(usize, f32)> = Vec::with_capacity(k);
            // What:     `for candidate in 0..count` scans every stored row.
            // Why:      Every other vector may be a neighbour.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let candidate = 0; candidate < count; candidate += 1) { /* score */ }
            // ```
            for candidate in 0..count {
                // What:     Skips the query itself.
                // Why:      The answer names nearest others.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (candidate === query) continue;
                // ```
                if candidate == *query {
                    // What:     Jumps to the next candidate.
                    // Why:      The query is not its own neighbour.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // continue;
                    // ```
                    continue;
                }
                // What:     `let candidate_row: &[f32] = self.row(candidate);` borrows this candidate's numbers.
                // Why:      The dot product reads both rows.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const candidateRow = this.row(candidate);
                // ```
                let candidate_row: &[f32] = self.row(candidate);
                // What:     `let mut dot: f32 = 0.0;` starts this candidate's plain `f32` dot product.
                // Why:      The cosine numerator is that dot product.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // let dot = 0;
                // ```
                let mut dot: f32 = 0.0;
                // What:     `for slot in 0..self.width` visits every number position of the rows.
                // Why:      The dot product sums every position's product.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let slot = 0; slot < this.width; slot += 1) dot += queryRow[slot] * candidateRow[slot];
                // ```
                for slot in 0..self.width {
                    // What:     Adds the product of the two rows' numbers at this slot.
                    // Why:      The plain `f32` dot product is the control's work.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // dot += queryRow[slot] * candidateRow[slot];
                    // ```
                    dot += query_row[slot] * candidate_row[slot];
                }
                // What:     `let similarity: f32 = dot * query_inverse * self.inverse_norms[candidate];` computes this candidate's plain cosine similarity.
                // Why:      Multiplying by both inverse lengths gives cosine similarity.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const similarity = dot * queryInverse * this.inverseNorms[candidate];
                // ```
                let similarity: f32 = dot * query_inverse * self.inverse_norms[candidate];
                // What:     `let item: (usize, f32) = (candidate, similarity);` packages the candidate's index and score.
                // Why:      Insertion into the sorted best list moves one pair.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const item: [number, number] = [candidate, similarity];
                // ```
                let item: (usize, f32) = (candidate, similarity);
                // What:     `if best.len() < k` checks whether the best list still has room.
                // Why:      Until `k` candidates are kept, every candidate belongs.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (best.length < k) insertSorted(best, item);
                // ```
                if best.len() < k {
                    // What:     Inserts the pair into its sorted place.
                    // Why:      The list stays best-first.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // insertSorted(best, item);
                    // ```
                    insert_sorted(&mut best, item);
                } else if best.last().is_some_and(|worst| return item.1 > worst.1) {
                    // What:     `else if best.last().is_some_and(|worst| return item.1 > worst.1)` tests whether this candidate beats the worst kept one.
                    //     `.last()` gives `Option<&(usize, f32)>`; `is_some_and` runs the closure only for a present value.
                    // Why:      Only a strictly higher similarity (a later equal index is worse) replaces the last kept candidate.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // else if (item[1] > best[best.length - 1][1]) { best.pop(); insertSorted(best, item); }
                    // ```
                    // What:     Removes the worst kept candidate.
                    // Why:      The list must keep at most `k` candidates.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // best.pop();
                    // ```
                    best.pop();
                    // What:     Inserts the better candidate in sorted order.
                    // Why:      The best list stays sorted and holds the best `k` seen.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // insertSorted(best, item);
                    // ```
                    insert_sorted(&mut best, item);
                }
            }
            // What:     Appends this query's sorted answer list to the outer list.
            // Why:      The comparison gets one answer per query in order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // answers.push(best);
            // ```
            answers.push(best);
        }
        // What:     Returns the control answers.
        // Why:      The timed control checks its answer count after measuring.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return answers;
        // ```
        return answers;
    }
}

/// What:
///     `fn insert_sorted(best: &mut Vec<(usize, f32)>, item: (usize, f32))` inserts one pair into a best-first list.
///     `&mut` lends the list mutably so the function can change it.
/// Why:
///     The plain control search keeps at most `k` pairs in sorted order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function insertSorted(best: [number, number][], item: [number, number]): void { /* sorted insert */ }
/// ```
fn insert_sorted(
    best: &mut Vec<(usize, f32)>,
    item: (usize, f32),
) {
    // What:     `let mut position: usize = best.len();` starts the insertion place at the end.
    // Why:      Scanning backwards finds the first earlier pair that is better.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let position = best.length;
    // ```
    let mut position: usize = best.len();
    // What:     `while position > 0 && is_better(item, best[position - 1]) { position -= 1; }` moves the place left past every worse pair.
    // Why:      The list stays sorted best first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (position > 0 && isBetter(item, best[position - 1])) position -= 1;
    // ```
    while position > 0 && is_better(item, best[position - 1]) {
        // What:     Moves the insertion place one step left.
        // Why:      This earlier pair is worse and must stay after the new item.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // position -= 1;
        // ```
        position -= 1;
    }
    // What:     `.insert(position, item)` places the pair at its sorted position, shifting later pairs right.
    // Why:      The best-first list now includes the new item.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // best.splice(position, 0, item);
    // ```
    best.insert(position, item);
}

/// What:
///     `fn is_better(left: (usize, f32), right: (usize, f32)) -> bool` compares two candidate pairs by higher similarity then lower index.
/// Why:
///     The plain control must order equal similarities by index just as the subject does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isBetter(left: [number, number], right: [number, number]): boolean { return left[1] > right[1] || (left[1] === right[1] && left[0] < right[0]); }
/// ```
fn is_better(
    left: (usize, f32),
    right: (usize, f32),
) -> bool {
    // What:     Returns true when left's similarity is higher, or equal with a lower index.
    // Why:      This matches the answer order the subject uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return left[1] !== right[1] ? left[1] > right[1] : left[0] < right[0];
    // ```
    return left.1 > right.1 || (left.1 == right.1 && left.0 < right.0);
}

/// What:
///     `struct SearchArms` holds the byte collection and the plain control vectors.
/// Why:
///     `TimeASide` asks one value for either side's turn,
///     and this record holds both sides' inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SearchArms = { byteVectors: Vectors; plainVectors: PlainVectors };
/// ```
struct SearchArms {
    /// The subject's byte collection.
    byte_vectors: Vectors,
    /// The control's flat `f32` vectors.
    plain_vectors: PlainVectors,
}

/// What:
///     `impl TimeASide for SearchArms` runs one search of the named side and times it on the clock.
/// Why:
///     The shared turns helper calls this method for the subject and both control arms each round.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const arms: TimeASide = { time(side) { /* time one side */ } };
/// ```
impl TimeASide for SearchArms {
    /// What:
    ///     `fn time(&mut self, side: Side) -> Duration` times one search on the side named and returns its span.
    ///     `&mut self` lets the method borrow the fixtures mutably;
    ///     `Side::Subject` selects the byte search and `Side::Control` the plain `f32` search.
    /// Why:
    ///     The comparison needs each arm's duration and the answers are passed through `black_box` so neither search is optimised away.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// time(side: Side): number { const started = performance.now(); /* run side */ const elapsed = performance.now() - started; return elapsed; }
    /// ```
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        // What:     `let started: Instant = Instant::now();` records the clock point before the work.
        // Why:      `.elapsed()` subtracts it after the search to give the turn's span.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const started = performance.now();
        // ```
        let started: Instant = Instant::now();
        // What:     Runs the named side's search and keeps the answer count for a check after timing.
        // Why:      The answer count shows the side did its work rather than returning early.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answerCount = side === "subject" ? runSubject() : runControl();
        // ```
        let answer_count: usize = match side {
            // What:     `Side::Subject =>` runs the byte collection's chosen search with the fixture's queries, k, always-allowed rule and one thread.
            // Why:      This is the crate's search timed against the control.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Side.Subject => blackBox(this.byteVectors.nearestChosen(...)).length
            // ```
            Side::Subject => {
                // What:     `let answers: Vec<Vec<crate::Neighbour>> = ...` runs the subject search.
                // Why:      The call's result is passed to `black_box` so the compiler keeps its work.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const answers = arms.byteVectors.nearestChosen(SPEED_QUERY_INDICES, SPEED_NEIGHBOURS, () => true, SPEED_THREADS);
                // ```
                let answers = self
                    .byte_vectors
                    .nearest_chosen(
                        &SPEED_QUERY_INDICES,
                        SPEED_NEIGHBOURS,
                        |_query, _candidate| return true,
                        SPEED_THREADS,
                    )
                    .expect("the speed fixture search succeeds");
                // What:     `black_box(answers).len()` keeps the answer alive for the compiler and returns its outer length.
                // Why:      The count is checked after the clock stops.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return blackBox(answers).length;
                // ```
                black_box(answers).len()
            }
            // What:     `Side::Control =>` runs the plain `f32` search on the same queries and k.
            // Why:      Both control arms time this same plain search.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Side.Control => blackBox(this.plainVectors.nearest(...)).length
            // ```
            Side::Control => {
                // What:     Runs the plain `f32` search and keeps its answers for `black_box`.
                // Why:      The compiler must not drop the control's work.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const answers = arms.plainVectors.nearest(SPEED_QUERY_INDICES, SPEED_NEIGHBOURS);
                // ```
                let answers = self
                    .plain_vectors
                    .nearest(&SPEED_QUERY_INDICES, SPEED_NEIGHBOURS);
                // What:     Keeps the plain answers alive for the compiler and returns their outer length.
                // Why:      The count is checked after the clock stops.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return blackBox(answers).length;
                // ```
                black_box(answers).len()
            }
        };
        // What:     `let elapsed: Duration = started.elapsed();` stops the clock after the search.
        // Why:      The turn's span is what the comparison judges.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const elapsed = performance.now() - started;
        // ```
        let elapsed: Duration = started.elapsed();
        // What:     Asserts both sides produced one answer list per query.
        // Why:      A side that did almost nothing would look fast and prove nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(answerCount).toBe(SPEED_QUERY_INDICES.length);
        // ```
        assert_eq!(answer_count, SPEED_QUERY_INDICES.len());
        // What:     Returns the measured span.
        // Why:      The comparison records this turn's time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return elapsed;
        // ```
        return elapsed;
    }
}

/// What:
///     `#[test] fn the_byte_search_takes_at_most_a_fraction_of_the_plain_f32_search()` builds the shared fixture and compares the two searches in turns.
/// Why:
///     The repository asks for an automatic speed test that compares against a plain calculation in the same run and never against a fixed time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it("is faster than the plain f32 search", () => { /* compareTwoPrograms */ });
/// ```
#[test]
fn the_byte_search_takes_at_most_a_fraction_of_the_plain_f32_search() {
    // What:     `let mut rows: Vec<Vec<f32>> = Vec::with_capacity(SPEED_VECTOR_COUNT);` reserves the fixture's raw `f32` rows.
    // Why:      Both sides read rows built once before timing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows: number[][] = [];
    // ```
    let mut rows: Vec<Vec<f32>> = Vec::with_capacity(SPEED_VECTOR_COUNT);
    // What:     `let mut byte_vectors: Vectors = Vectors::with_capacity(SPEED_WIDTH, SPEED_VECTOR_COUNT).expect(...)` reserves the byte collection.
    // Why:      Its block is built once and shared by every timed turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const byteVectors = Vectors.withCapacity(SPEED_WIDTH, SPEED_VECTOR_COUNT);
    // ```
    let mut byte_vectors: Vectors = Vectors::with_capacity(SPEED_WIDTH, SPEED_VECTOR_COUNT)
        .expect("the speed fixture's width and count are representable");
    // What:     `for seed in 0..SPEED_VECTOR_COUNT as u32` builds one fixture row per seed.
    // Why:      Each row must be generated and added once, before the timed turns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let seed = 0; seed < SPEED_VECTOR_COUNT; seed += 1) { /* build row */ }
    // ```
    for seed in 0..SPEED_VECTOR_COUNT as u32 {
        // What:     Generates one deterministic `f32` row.
        // Why:      The raw row is the control's data and its quantized copy is the subject's.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const row = generateF32(seed, SPEED_WIDTH);
        // ```
        let row: Vec<f32> = generate_f32(seed, SPEED_WIDTH);
        // What:     Adds the row to the byte collection and to the raw list.
        // Why:      Both sides hold the same fixture in their own form.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // byteVectors.addF32(row); rows.push(row);
        // ```
        byte_vectors
            .add_f32(&row)
            .expect("a generated finite nonzero row is accepted");
        // What:     Appends the raw row for the control.
        // Why:      `PlainVectors::from_rows` flattens the raw list next.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rows.push(row);
        // ```
        rows.push(row);
    }
    // What:     `let plain_vectors: PlainVectors = PlainVectors::from_rows(&rows);` builds the control's flat `f32` block.
    // Why:      The control is ready before timing starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plainVectors = PlainVectors.fromRows(rows);
    // ```
    let plain_vectors: PlainVectors = PlainVectors::from_rows(&rows);
    // What:     `let mut arms: SearchArms = SearchArms { byte_vectors, plain_vectors };` packages both sides for the turns helper.
    // Why:      `TimeASide` needs one mutable value that knows how to run either side.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arms = { byteVectors, plainVectors };
    // ```
    let mut arms: SearchArms = SearchArms {
        byte_vectors,
        plain_vectors,
    };
    // What:     Calls `compare_two_programs` with warm-up, counted rounds and the ratio bounds, then `.expect_within(...)` prints the numbers and fails on an over-bound or says-nothing verdict.
    // Why:      The shared helper takes the turns in changing order and judges the ratio against the control in the same run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // compareTwoPrograms(arms, { warmUp: WARM_UP_ROUNDS, atLeast: ROUNDS_AT_LEAST, atMost: ROUNDS_AT_MOST },
    //   { figure: "fastest", mostTimes: MOST_TIMES_OF_PLAIN_SEARCH, mostControlSpread: MOST_CONTROL_SPREAD })
    //   .expectWithin("speed: byte search against plain f32 search");
    // ```
    compare_two_programs(
        &mut arms,
        Rounds {
            warm_up: WARM_UP_ROUNDS,
            at_least: ROUNDS_AT_LEAST,
            at_most: ROUNDS_AT_MOST,
        },
        Bounds {
            figure: Figure::NearFastest,
            most_times: MOST_TIMES_OF_PLAIN_SEARCH,
            most_control_spread: MOST_CONTROL_SPREAD,
        },
    )
    .expect_within("speed: byte search against plain f32 search");
}
