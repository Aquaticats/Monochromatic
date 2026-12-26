//! What:
//!     Compares the quantized byte search's answer with a plain `f32` cosine calculation on vectors made in this test,
//!     and checks the share of true nearest neighbours the byte search found.
//! Why:
//!     One byte per number is an approximation;
//!     the first user measured that it finds 99.5 percent of the true five nearest,
//!     and this test holds the search to a high share on its own fixture.

/// What:
///     `crate::test_support_tests::generate_f32` makes deterministic noise rows in -1..1.
/// Why:
///     Clusters around fixed directions need reproducible noise with no random-number dependency.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { generateF32 } from "./test_support_tests.ts";
/// ```
use crate::test_support_tests::generate_f32;
/// What:
///     `crate::{Neighbour, Vectors}` are the answer record and the collection under test.
/// Why:
///     The test builds a collection,
///     searches it and reads the answer records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Neighbour, Vectors } from "./index.ts";
/// ```
use crate::{
    Neighbour,
    Vectors,
};

/// What:
///     `const CLUSTER_COUNT: usize = 4` is how many separate direction groups the fixture has.
/// Why:
///     Vectors in one cluster are true neighbours;
///     four clusters leave each vector clear true neighbours outside itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLUSTER_COUNT = 4;
/// ```
const CLUSTER_COUNT: usize = 4;
/// What:
///     `const VECTOR_COUNT: usize = 32` is how many `f32` vectors the fixture makes,
///     eight in each cluster.
/// Why:
///     Each of the four queried vectors has seven same-cluster candidates to fill its five nearest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VECTOR_COUNT = 32;
/// ```
const VECTOR_COUNT: usize = 32;
/// What:
///     `const VECTOR_WIDTH: usize = 64` is how many numbers each vector has.
/// Why:
///     A moderately wide vector makes quantization noise small beside between-cluster cosine differences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VECTOR_WIDTH = 64;
/// ```
const VECTOR_WIDTH: usize = 64;
/// What:
///     `const NEIGHBOUR_COUNT: usize = 5` is the first user's five nearest neighbours.
/// Why:
///     The share the brief names is measured for the five nearest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEIGHBOUR_COUNT = 5;
/// ```
const NEIGHBOUR_COUNT: usize = 5;
/// What:
///     `const QUERY_INDICES: [usize; 4] = [0, 1, 2, 3]` queries one vector of each cluster.
/// Why:
///     One query per cluster covers every direction group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QUERY_INDICES = [0, 1, 2, 3];
/// ```
const QUERY_INDICES: [usize; 4] = [0, 1, 2, 3];
/// What:
///     `const MINIMUM_TRUE_NEIGHBOUR_SHARE: f64 = 0.8` is the lowest share of true nearest indices the byte answer may miss.
///     `f64` is the 64-bit floating number (sibling:
///     `f32`,
///     shorter).
/// Why:
///     Quantization can reorder two very close candidates but should find almost all true nearest neighbours;
///     0.8 fails a broken direction while allowing a rare close reorder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MINIMUM_TRUE_NEIGHBOUR_SHARE = 0.8;
/// ```
const MINIMUM_TRUE_NEIGHBOUR_SHARE: f64 = 0.8;

/// What:
///     `fn norm_f32(values: &[f32]) -> f32` returns the Euclidean length of one `f32` row.
/// Why:
///     The plain cosine calculation divides by both rows' lengths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normF32(values: Float32Array): number { return Math.hypot(...values); }
/// ```
fn norm_f32(values: &[f32]) -> f32 {
    // What:     `let mut sum: f32 = 0.0;` starts the sum of squared numbers.
    // Why:      The length is the square root of the sum of squares.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let sum = 0;
    // ```
    let mut sum: f32 = 0.0;
    // What:     `for value in values` visits each number of the row.
    // Why:      Every number contributes its square.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const value of values) sum += value * value;
    // ```
    for value in values {
        // What:     Adds this number's square to the sum.
        // Why:      The sum of squares defines the length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sum += value * value;
        // ```
        sum += value * value;
    }
    // What:     `sum.sqrt()` returns the square root as the tail expression.
    // Why:      The Euclidean length is the square root of the squared sum.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.sqrt(sum);
    // ```
    return sum.sqrt();
}

/// What:
///     `fn plain_cosines(vectors: &[Vec<f32>], query: usize) -> Vec<(usize, f32)>` calculates every other vector's plain `f32` cosine similarity to the query.
///     `Vec<Vec<f32>>` is an owned list of owned number rows;
///     the return is a list of `(index, similarity)` pairs.
/// Why:
///     This is the plain `f32` calculation and ranking the brief compares the byte answer with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plainCosines(vectors: number[][], query: number): [number, number][] {
///   return vectors.filter((_, i) => i !== query).map((row, i) => [i, cosine(row, vectors[query])]).sort(bySimilarityDescThenIndexAsc);
/// }
/// ```
fn plain_cosines(
    vectors: &[Vec<f32>],
    query: usize,
) -> Vec<(usize, f32)> {
    // What:     `let query_norm: f32 = norm_f32(&vectors[query]);` computes the query row's length once.
    //     `&vectors[query]` borrows the row as a slice argument.
    // Why:      Every candidate's cosine divides by the query length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const queryNorm = normF32(vectors[query]);
    // ```
    let query_norm: f32 = norm_f32(&vectors[query]);
    // What:     `let mut scores: Vec<(usize, f32)> = Vec::with_capacity(vectors.len().saturating_sub(1));` reserves one more than the other vectors' count.
    // Why:      The plain calculation collects one score for every vector except the query.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scores: [number, number][] = [];
    // ```
    let mut scores: Vec<(usize, f32)> = Vec::with_capacity(vectors.len().saturating_sub(1));
    // What:     `for (index, row) in vectors.iter().enumerate()` visits each row with its stored index.
    // Why:      The query itself is skipped and each other row is scored.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [index, row] of vectors.entries()) { /* score */ }
    // ```
    for (index, row) in vectors.iter().enumerate() {
        // What:     `if index == query { continue; }` skips the query row.
        // Why:      Nearest others exclude the query itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (index === query) continue;
        // ```
        if index == query {
            // What:     Jumps past scoring the query itself.
            // Why:      The query is not its own neighbour.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // continue;
            // ```
            continue;
        }
        // What:     `let mut dot: f32 = 0.0;` starts this row's sum of products with the query.
        // Why:      The cosine numerator is the plain `f32` dot product.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let dot = 0;
        // ```
        let mut dot: f32 = 0.0;
        // What:     `for slot in 0..VECTOR_WIDTH` visits every number position.
        // Why:      Both rows have the fixture's width.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let slot = 0; slot < VECTOR_WIDTH; slot += 1) dot += row[slot] * vectors[query][slot];
        // ```
        for slot in 0..VECTOR_WIDTH {
            // What:     Adds the product of the two rows' numbers at this slot.
            // Why:      The dot product sums every position's product.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // dot += row[slot] * vectors[query][slot];
            // ```
            dot += row[slot] * vectors[query][slot];
        }
        // What:     `let similarity: f32 = dot / (query_norm * norm_f32(row));` computes the plain cosine similarity.
        // Why:      Dividing the dot product by both lengths gives the cosine of the angle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const similarity = dot / (queryNorm * normF32(row));
        // ```
        let similarity: f32 = dot / (query_norm * norm_f32(row));
        // What:     Appends the pair `(index, similarity)` to the scores list.
        // Why:      The list is sorted next.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // scores.push([index, similarity]);
        // ```
        scores.push((index, similarity));
    }
    // What:     `.sort_by(...)` orders the scores with the closure comparing similarity descending then index ascending.
    // Why:      The comparison must use the same answer order as the byte search.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // scores.sort((a, b) => b[1] - a[1] || a[0] - b[0]);
    // ```
    scores.sort_by(|left, right| {
        // What:     Compares the two similarities with `total_cmp` descending, then the indices ascending.
        // Why:      This is the same highest-first, equal-by-index order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return compareDesc(right[1], left[1]) || (left[0] < right[0] ? -1 : left[0] > right[0] ? 1 : 0);
        // ```
        return right
            .1
            .total_cmp(&left.1)
            .then_with(|| return left.0.cmp(&right.0));
    });
    // What:     Returns the sorted score list.
    // Why:      The caller takes its first five entries as the true nearest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return scores;
    // ```
    return scores;
}

/// What:
///     `#[test] fn the_byte_answer_finds_the_true_f32_nearest_neighbours_share()` builds clustered `f32` vectors and checks the share of true nearest indices found.
/// Why:
///     The brief asks for the answer against a plain `f32` calculation with the share of true neighbours found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it("finds a high share of true f32 nearest neighbours", () => { /* share check */ });
/// ```
#[test]
fn the_byte_answer_finds_the_true_f32_nearest_neighbours_share() {
    // What:     `let mut raw: Vec<Vec<f32>> = Vec::with_capacity(VECTOR_COUNT);` reserves the raw rows for the plain calculation.
    // Why:      Both the byte collection and the plain cosine calculation read the same raw vectors.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const raw: number[][] = [];
    // ```
    let mut raw: Vec<Vec<f32>> = Vec::with_capacity(VECTOR_COUNT);
    // What:     `let mut vectors: Vectors = Vectors::new(VECTOR_WIDTH).expect(...)` makes the byte collection.
    // Why:      The search runs on the quantized copy while the plain calculation runs on `raw`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const vectors = Vectors.new(VECTOR_WIDTH);
    // ```
    let mut vectors: Vectors = Vectors::new(VECTOR_WIDTH).expect("the fixture width is nonzero");
    // What:     `for index in 0..VECTOR_COUNT` builds one vector per index.
    // Why:      Each cluster gets eight vectors.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < VECTOR_COUNT; index += 1) { /* build one row */ }
    // ```
    for index in 0..VECTOR_COUNT {
        // What:     `let cluster: usize = index % CLUSTER_COUNT;` assigns this vector to one of four clusters.
        // Why:      Same-cluster vectors are true neighbours.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cluster = index % CLUSTER_COUNT;
        // ```
        let cluster: usize = index % CLUSTER_COUNT;
        // What:     `let noise: Vec<f32> = generate_f32(1000 + index as u32, VECTOR_WIDTH);` generates deterministic noise in -1..1.
        // Why:      Small noise makes vectors in a cluster distinct but still close.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const noise = generateF32(1000 + index, VECTOR_WIDTH);
        // ```
        let noise: Vec<f32> = generate_f32(1000 + index as u32, VECTOR_WIDTH);
        // What:     `let mut row: Vec<f32> = Vec::with_capacity(VECTOR_WIDTH);` reserves one row of `f32` numbers.
        // Why:      The row joins the cluster direction and the noise.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const row: number[] = [];
        // ```
        let mut row: Vec<f32> = Vec::with_capacity(VECTOR_WIDTH);
        // What:     `for (slot, noise_value) in noise.iter().enumerate()` fills each coordinate with its slot and borrowed noise number.
        //     `*noise_value` reads the floating number behind the borrow.
        // Why:      Each coordinate gets the cluster's direction value plus scaled noise.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // noise.forEach((noiseValue, slot) => { /* push coordinate */ });
        // ```
        for (slot, noise_value) in noise.iter().enumerate() {
            // What:     `let direction: f32 = if slot % CLUSTER_COUNT == cluster { 3.0 } else { -0.5 };` sets a high value on this cluster's coordinates and a low value elsewhere.
            // Why:      Each cluster points along a different set of coordinates, so clusters are far apart in cosine.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const direction = slot % CLUSTER_COUNT === cluster ? 3 : -0.5;
            // ```
            let direction: f32 = if slot % CLUSTER_COUNT == cluster {
                3.0
            } else {
                -0.5
            };
            // What:     `row.push(direction + *noise_value * 0.2)` adds scaled noise to the direction and appends the number.
            // Why:      Vectors in a cluster stay close to their shared direction, so quantization preserves their order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // row.push(direction + noiseValue * 0.2);
            // ```
            row.push(direction + *noise_value * 0.2);
        }
        // What:     Adds this row to the byte collection through `add_f32`.
        // Why:      The byte search uses the quantized copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // vectors.addF32(row);
        // ```
        vectors
            .add_f32(&row)
            .expect("a clustered finite nonzero row is accepted");
        // What:     Appends the raw row to the plain calculation's vectors.
        // Why:      The plain `f32` cosine calculation reads the unscaled numbers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // raw.push(row);
        // ```
        raw.push(row);
    }
    // What:     Searches the four chosen queries for five neighbours each with two threads and all pairs allowed.
    // Why:      The answer is compared with the plain `f32` top five for each query.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answers = vectors.nearestChosen(QUERY_INDICES, NEIGHBOUR_COUNT, () => true, 2);
    // ```
    let answers: Vec<Vec<Neighbour>> = vectors
        .nearest_chosen(
            &QUERY_INDICES,
            NEIGHBOUR_COUNT,
            |_first, _second| return true,
            2,
        )
        .expect("a valid fixture search succeeds");
    // What:     `let mut found: usize = 0;` counts true nearest indices the byte answer also returned.
    // Why:      The share is found divided by the total expected.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let found = 0;
    // ```
    let mut found: usize = 0;
    // What:     `for (position, query) in QUERY_INDICES.iter().enumerate()` visits each query and its answer position.
    //     `*query` reads the copied index behind the borrow.
    // Why:      Each query's answer is compared with its own plain `f32` ranking.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [position, query] of QUERY_INDICES.entries()) { /* compare top five */ }
    // ```
    for (position, query) in QUERY_INDICES.iter().enumerate() {
        // What:     Calculates the plain `f32` cosine ranking for this query.
        // Why:      Its first five indices are the true nearest neighbours.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const plain = plainCosines(raw, query);
        // ```
        let plain: Vec<(usize, f32)> = plain_cosines(&raw, *query);
        // What:     Asserts the byte answer has exactly five neighbours.
        // Why:      The fixture has enough vectors for a full answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(answers[position].length).toBe(NEIGHBOUR_COUNT);
        // ```
        assert_eq!(answers[position].len(), NEIGHBOUR_COUNT);
        // What:     `for true_neighbour in plain.iter().take(NEIGHBOUR_COUNT)` visits the plain top five.
        //     `.take(NEIGHBOUR_COUNT)` stops after five pairs.
        // Why:      Every true nearest index that the byte answer also contains adds one to the share numerator.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [trueIndex] of plain.slice(0, NEIGHBOUR_COUNT)) { /* count if found */ }
        // ```
        for true_neighbour in plain.iter().take(NEIGHBOUR_COUNT) {
            // What:     `if answers[position].iter().any(|found_neighbour| return found_neighbour.index == true_neighbour.0)` tests membership.
            //     `.any(...)` returns true when one answer's index equals the plain neighbour's index.
            // Why:      The share counts distinct true neighbours the byte search returned.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (answers[position].some((found) => found.index === trueIndex)) found += 1;
            // ```
            if answers[position]
                .iter()
                .any(|found_neighbour| return found_neighbour.index == true_neighbour.0)
            {
                // What:     Increments the found count.
                // Why:      This true nearest neighbour appeared in the byte answer.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // found += 1;
                // ```
                found += 1;
            }
        }
    }
    // What:     `let expected: usize = QUERY_INDICES.len() * NEIGHBOUR_COUNT;` is how many true neighbours the four queries have together.
    // Why:      The share divides found by expected.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = QUERY_INDICES.length * NEIGHBOUR_COUNT;
    // ```
    let expected: usize = QUERY_INDICES.len() * NEIGHBOUR_COUNT;
    // What:     `let share: f64 = found as f64 / expected as f64;` computes the share of true nearest neighbours found.
    // Why:      The assertion compares the share with the minimum.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const share = found / expected;
    // ```
    let share: f64 = found as f64 / expected as f64;
    // What:     `println!("true-neighbour-share={share:.3} found={found} expected={expected}");` prints the measurement for the test log.
    // Why:      A passing run leaves the share visible in the output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(`share=${share.toFixed(3)}`);
    // ```
    println!("true-neighbour-share={share:.3} found={found} expected={expected}");
    // What:     Asserts the share meets the minimum.
    // Why:      Quantization may reorder a very close pair, but the search must still find most true neighbours.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(share).toBeGreaterThanOrEqual(MINIMUM_TRUE_NEIGHBOUR_SHARE);
    // ```
    assert!(
        share >= MINIMUM_TRUE_NEIGHBOUR_SHARE,
        "the byte answer found {found} of {expected} true nearest neighbours ({share:.3}), below the minimum {MINIMUM_TRUE_NEIGHBOUR_SHARE}"
    );
}
