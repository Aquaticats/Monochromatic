//! What:
//!     The search for each chosen vector's nearest other vectors by cosine similarity.
//!     It shares the one byte block between the caller's chosen threads with no copy per thread,
//!     keeps at most `k` candidates per query in a heap,
//!     and orders equal similarities by index so every run and every thread count gives the same answer.
//!     The answer record and ordering types live in `neighbour_ranking.rs`.
//! Why:
//!     The first user compares 104969 passages,
//!     and most of the run is these products;
//!     a shared block and one heap per worker keep memory to the block plus the answers' small heaps.

/// What:
///     `crate::error::Error` is this crate's refusal type.
/// Why:
///     Search refuses an unknown query index and a request for zero threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Error } from "./error.ts";
/// ```
use crate::error::Error;
/// What:
///     `Neighbour`,
///     `QueryList` and `Ranked` are the answer record,
///     the chosen-or-all query list and the candidate heap order of the search.
/// Why:
///     The search returns `Neighbour` records,
///     walks a `QueryList`,
///     and keeps `Ranked` candidates in a heap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Neighbour, type QueryList, type Ranked } from "./neighbour_ranking.ts";
/// ```
use crate::neighbour_ranking::{
    Neighbour,
    QueryList,
    Ranked,
};
/// What:
///     `DotFunction` is the type of the selected product function;
///     `selected_dot_function` picks the AVX2 version on x86-64 processors that have it and the plain version elsewhere.
/// Why:
///     The chosen function pointer is resolved once per search and borrowed by every worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type DotFunction, selectedDotFunction } from "./product.ts";
/// ```
use crate::product::{
    DotFunction,
    selected_dot_function,
};
/// What:
///     `Vectors` is this crate's collection of vectors.
/// Why:
///     The search reads rows and inverse lengths through its crate-internal fields and methods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Vectors } from "./vector_collection.ts";
/// ```
use crate::vector_collection::Vectors;
/// What:
///     `std::collections::BinaryHeap` is the standard library's binary heap,
///     a list whose first item is always the greatest by its `Ord` order.
/// Why:
///     One heap holds the at most `k` candidates seen so far,
///     with the worst of them at the top so a new better one can replace it in logarithmic time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in heap; a sorted array of at most k items does the same work for small k.
/// ```
use std::collections::BinaryHeap;
/// What:
///     `std::ops::Range` is the half-open range `start..end` that names a contiguous slice of candidate indices.
/// Why:
///     One worker scans one range of candidates,
///     and the ranges together cover every candidate once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Range = { start: number; end: number }; // or [start, end)
/// ```
use std::ops::Range;
/// What:
///     `std::thread` is the standard library's thread module;
///     `thread::scope` starts threads that may borrow values from this stack frame,
///     and `scope.spawn` starts one such thread.
/// Why:
///     The workers read the one byte block and the caller's compare rule by shared borrow,
///     so no value is copied or reference-counted for each thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node has worker_threads but no structured scope; shared memory arrives as SharedArrayBuffer.
/// ```
use std::thread;

/// What:
///     `impl Vectors` in this module adds the two search methods to the collection.
/// Why:
///     Callers call `vectors.nearest_chosen(...)` and `vectors.nearest_all(...)` beside the collection's own methods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods added to class Vectors.
/// ```
impl Vectors {
    /// What:
    ///     `pub fn nearest_chosen` returns the `k` nearest other vectors for each query index in `queries`,
    ///     highest cosine similarity first,
    ///     skipping the query itself and any candidate for which `should_compare(query, candidate)` is false.
    ///     `should_compare` is the caller's rule;
    ///     it is called with the query and each other vector's index and must be safe to call from several threads.
    ///     `threads` is the number of worker threads the caller chooses.
    /// Why:
    ///     The first user asks for chosen passages and leaves out passages of the same file through the rule.
    ///
    /// # Errors
    ///
    /// Returns `Error::UnknownQuery` with the first query index outside the collection.
    /// Returns `Error::ZeroThreads` when `threads` is zero.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nearestChosen(queries: number[], k: number, shouldCompare: (a: number, b: number) => boolean, threads: number): Neighbour[][] {
    ///   return this.search({ kind: 'chosen', indices: queries }, k, shouldCompare, threads);
    /// }
    /// ```
    pub fn nearest_chosen<ShouldCompare>(
        &self,
        queries: &[usize],
        k: usize,
        should_compare: ShouldCompare,
        threads: usize,
    ) -> Result<Vec<Vec<Neighbour>>, Error>
    where
        ShouldCompare: Fn(usize, usize) -> bool + Sync,
    {
        // What:     `if threads == 0` refuses a search with no thread to run on.
        // Why:      The caller chooses the number of threads, and zero cannot run a scan.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (threads === 0) throw new Error('zero-threads');
        // ```
        if threads == 0 {
            // What:     Returns the zero-threads refusal.
            // Why:      The caller gets a clear error instead of an ignored choice.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error('zero-threads');
            // ```
            return Err(Error::ZeroThreads);
        }
        // What:     `for &query in queries` visits each chosen index before any worker starts.
        //     `&query` reads the copied number behind the borrow because `usize` is cheap to copy.
        // Why:      An out-of-range query must fail before partial answers are allocated or workers start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const query of queries) if (query >= this.len()) throw new Error('unknown-query');
        // ```
        for &query in queries {
            // What:     `if query >= self.len()` checks whether the collection holds that index.
            // Why:      A query outside the stored rows has no vector to compare.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (query >= this.len()) throw new Error('unknown-query');
            // ```
            if query >= self.len() {
                // What:     Returns the unknown-query refusal naming the bad index.
                // Why:      The caller sees which query was outside the collection.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // throw new Error('unknown-query');
                // ```
                return Err(Error::UnknownQuery {
                    index: query,
                });
            }
        }
        // What:     Calls the shared search with the chosen query list.
        // Why:      Both public search methods share one worker and heap implementation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.search({ kind: 'chosen', indices: queries }, k, shouldCompare, threads);
        // ```
        return self.search(
            QueryList::Chosen {
                indices: queries,
            },
            k,
            &should_compare,
            threads,
        );
    }

    /// What:
    ///     `pub fn nearest_all` returns the `k` nearest other vectors for every stored vector,
    ///     in index order.
    /// Why:
    ///     The first user asks for every passage's nearest neighbours without building a query list.
    ///
    /// # Errors
    ///
    /// Returns `Error::ZeroThreads` when `threads` is zero.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nearestAll(k: number, shouldCompare: (a: number, b: number) => boolean, threads: number): Neighbour[][] {
    ///   return this.search({ kind: 'all', count: this.len() }, k, shouldCompare, threads);
    /// }
    /// ```
    pub fn nearest_all<ShouldCompare>(
        &self,
        k: usize,
        should_compare: ShouldCompare,
        threads: usize,
    ) -> Result<Vec<Vec<Neighbour>>, Error>
    where
        ShouldCompare: Fn(usize, usize) -> bool + Sync,
    {
        // What:     Refuses a thread count of zero before searching.
        // Why:      The same caller choice applies to searching all vectors.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (threads === 0) throw new Error('zero-threads');
        // ```
        if threads == 0 {
            // What:     Returns the zero-threads refusal.
            // Why:      The caller hears the same clear error as from `nearest_chosen`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error('zero-threads');
            // ```
            return Err(Error::ZeroThreads);
        }
        // What:     Calls the shared search with the all-vectors query list.
        // Why:      One loop serves both chosen and all queries, with no index list allocated.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.search({ kind: 'all', count: this.len() }, k, shouldCompare, threads);
        // ```
        return self.search(
            QueryList::All {
                count: self.len(),
            },
            k,
            &should_compare,
            threads,
        );
    }

    /// What:
    ///     `fn search` runs the chosen query list with the caller's rule and thread count and returns one answer list per query.
    /// Why:
    ///     It holds the one place that decides between sequential work,
    ///     parallel queries and parallel candidates.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// search(queries: QueryList, k: number, shouldCompare: (a: number, b: number) => boolean, threads: number): Neighbour[][] {
    ///   const results: Neighbour[][] = Array.from({ length: queries.len() }, () => []);
    ///   if (queries.len() === 0) return results;
    ///   if (queries.len() === 1 && threads > 1 && this.len() > 1) { results[0] = this.searchOneParallel(...); return results; }
    ///   // otherwise split queries into at most `threads` chunks and run one thread per chunk
    /// }
    /// ```
    fn search<ShouldCompare>(
        &self,
        queries: QueryList<'_>,
        k: usize,
        should_compare: &ShouldCompare,
        threads: usize,
    ) -> Result<Vec<Vec<Neighbour>>, Error>
    where
        ShouldCompare: Fn(usize, usize) -> bool + Sync,
    {
        // What:     `let query_count: usize = queries.len();` is how many answers the result list needs.
        // Why:      The outer list holds one slot per query in query order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const queryCount = queries.len();
        // ```
        let query_count: usize = queries.len();
        // What:     `let mut results: Vec<Vec<Neighbour>> = Vec::with_capacity(query_count);` allocates the outer list with one place per query.
        // Why:      Workers write answers into their own slots without a lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const results: Neighbour[][] = [];
        // ```
        let mut results: Vec<Vec<Neighbour>> = Vec::with_capacity(query_count);
        // What:     `for _ in 0..query_count { results.push(Vec::new()); }` fills each slot with an empty inner list.
        //     `Vec::new()` makes an empty growable list; `_` names a loop value nobody reads.
        // Why:      Each slot is replaced by its worker's answer in place, and no slot starts without an owner.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < queryCount; i += 1) results.push([]);
        // ```
        for _ in 0..query_count {
            // What:     Appends one empty answer list to the outer list.
            // Why:      Every query position gets a place before any worker runs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // results.push([]);
            // ```
            results.push(Vec::new());
        }
        // What:     `if query_count == 0` returns the empty outer list immediately.
        // Why:      No query means no workers and no result per query.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (queryCount === 0) return results;
        // ```
        if query_count == 0 {
            // What:     Returns the empty list inside `Ok(...)`.
            // Why:      An empty query list is a valid request with an empty answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return results;
            // ```
            return Ok(results);
        }
        // What:     `let dot_function: DotFunction = selected_dot_function();` picks the product function for this processor once.
        // Why:      The function pointer is copied to each worker and checks the processor only once per search.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const dotFunction = selectedDotFunction();
        // ```
        let dot_function: DotFunction = selected_dot_function();
        // What:     `if query_count == 1 && threads > 1 && self.len() > 1` sends a single query's candidates to several threads.
        // Why:      When there are fewer queries than threads, splitting the candidates still uses the caller's chosen threads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (queryCount === 1 && threads > 1 && this.len() > 1) { results[0] = this.searchOneParallel(queries.at(0), ...); return results; }
        // ```
        if query_count == 1 && threads > 1 && self.len() > 1 {
            // What:     `let query: usize = queries.at(0);` reads the one query index.
            // Why:      The candidate-splitting search works on one query.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const query = queries.at(0);
            // ```
            let query: usize = queries.at(0);
            // What:     Replaces the first slot with the answer from splitting candidates across threads.
            // Why:      The answer is the same as the sequential one, ordered by the same total order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // results[0] = this.searchOneParallel(query, k, shouldCompare, dotFunction, threads);
            // ```
            results[0] =
                self.search_one_query_parallel(query, k, should_compare, dot_function, threads);
            // What:     Returns the one-entry answer list inside `Ok(...)`.
            // Why:      The caller gets the same shape as any chosen query result.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return results;
            // ```
            return Ok(results);
        }
        // What:     `let active_threads: usize = threads.min(query_count);` is how many worker threads this search will start.
        // Why:      More threads than queries would leave extra threads with no query to run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const activeThreads = Math.min(threads, queryCount);
        // ```
        let active_threads: usize = threads.min(query_count);
        // What:     `if active_threads == 1` runs every query on the current thread.
        // Why:      One thread needs no spawned thread and reuses one heap for all queries.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (activeThreads === 1) { /* sequential loop with one heap */ }
        // ```
        if active_threads == 1 {
            // What:     `let mut heap: BinaryHeap<Ranked> = BinaryHeap::new();` makes the one reusable candidate heap.
            // Why:      Clearing and reusing this heap across queries avoids one allocation per query.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const heap = [];
            // ```
            let mut heap: BinaryHeap<Ranked> = BinaryHeap::new();
            // What:     `for (query_position, answer_slot) in results.iter_mut().enumerate()` walks every result slot with its query position.
            //     `iter_mut()` lends each slot mutably; `enumerate()` pairs it with its position.
            // Why:      Each query's answer is written into its own result slot.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // results.forEach((answerSlot, queryPosition) => { answerSlot = this.searchOneQuery(queries.at(queryPosition), ...); });
            // ```
            for (query_position, answer_slot) in results.iter_mut().enumerate() {
                // What:     `let query: usize = queries.at(query_position);` reads this position's query index.
                // Why:      The scan needs the query's stored index.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const query = queries.at(queryPosition);
                // ```
                let query: usize = queries.at(query_position);
                // What:     Writes the answer for this query through the mutable slot borrow `*answer_slot`.
                // Why:      The outer list stays in query order.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // answerSlot = this.searchOneQuery(query, k, shouldCompare, dotFunction, heap);
                // ```
                *answer_slot =
                    self.search_one_query(query, k, should_compare, dot_function, &mut heap);
            }
            // What:     Returns the completed answer list inside `Ok(...)`.
            // Why:      The caller gets one answer list per query.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return results;
            // ```
            return Ok(results);
        }
        // What:     `let chunk_size: usize = query_count.div_ceil(active_threads);` splits the queries into at most `active_threads` chunks.
        //     `div_ceil` rounds up so every query belongs to one chunk.
        // Why:      Each spawned thread takes one contiguous chunk of result slots and writes them without a lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const chunkSize = Math.ceil(queryCount / activeThreads);
        // ```
        let chunk_size: usize = query_count.div_ceil(active_threads);
        // What:     `thread::scope(|scope| { ... })` starts threads that may borrow `self`, the rule, the queries and the result slices, and joins them before returning.
        //     `scope.spawn(move || { ... })` starts one thread; `move` moves the copied references into the closure.
        // Why:      The worker threads read the one shared byte block and write disjoint result slots with no copy of the vectors per thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await Promise.all(chunks.map((chunk) => runWorker(chunk)));
        // ```
        thread::scope(
            #[cfg_attr(
                dylint_lib = "monochromatic_lint_closure",
                expect(
                    avoidable_closure,
                    reason = "std::thread::scope accepts only a callable, and it must carry the worker loop; see package/nearest-vectors/core-rust/README.md"
                )
            )]
            |scope| {
                // What:     `for (chunk_index, result_chunk) in results.chunks_mut(chunk_size).enumerate()` borrows one disjoint slice of result slots per worker and its chunk number.
                // Why:      Disjoint mutable slices let every worker write its own answers without a lock.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // resultsChunks.forEach((chunk, chunkIndex) => { /* start worker */ });
                // ```
                for (chunk_index, result_chunk) in results.chunks_mut(chunk_size).enumerate() {
                    // What:     `let start: usize = chunk_index * chunk_size;` is the query position where this chunk begins.
                    // Why:      The worker finds its query indices by adding its offset within the chunk.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const start = chunkIndex * chunkSize;
                    // ```
                    let start: usize = chunk_index * chunk_size;
                    // What:     Copies the small query list reader into this worker's closure.
                    // Why:      `QueryList` is a borrowed slice or a count, so copying it copies no index list.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const threadQueries = queries;
                    // ```
                    let thread_queries: QueryList<'_> = queries;
                    // What:     `let thread_compare: &ShouldCompare = should_compare;` copies the shared borrow of the caller's rule into the worker closure.
                    // Why:      The rule is read by every thread without being copied or locked.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const threadCompare = shouldCompare;
                    // ```
                    let thread_compare: &ShouldCompare = should_compare;
                    // What:     Starts one worker thread for this result chunk.
                    // Why:      The worker runs its queries sequentially with its own reusable heap.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // scope.spawn(() => { /* worker body */ });
                    // ```
                    scope.spawn(
                    #[cfg_attr(
                        dylint_lib = "monochromatic_lint_closure",
                        expect(
                            avoidable_closure,
                            reason = "Scope::spawn accepts only a callable bounded by the scope, and it must carry the worker's heap and state; see package/nearest-vectors/core-rust/README.md"
                        )
                    )]
                    move || {
                    // What:     `let mut heap: BinaryHeap<Ranked> = BinaryHeap::new();` makes this worker's own reusable candidate heap.
                    // Why:      One heap of at most `k` candidates is the worker's only mutable memory, so no vector is copied per thread.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const heap = [];
                    // ```
                    let mut heap: BinaryHeap<Ranked> = BinaryHeap::new();
                    // What:     `for (offset, answer_slot) in result_chunk.iter_mut().enumerate()` walks this worker's answer slots with their offsets.
                    //     `iter_mut()` lends each slot mutably; `enumerate()` pairs it with its offset.
                    // Why:      Each slot receives the answer for its own query.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // resultChunk.forEach((slot, offset) => { *slot = searchOneQuery(...); });
                    // ```
                    for (offset, answer_slot) in result_chunk.iter_mut().enumerate() {
                        // What:     `let query: usize = thread_queries.at(start + offset);` reads the query index for this slot.
                        // Why:      The answer goes into the slot whose query position matches the list.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // const query = threadQueries.at(start + offset);
                        // ```
                        let query: usize = thread_queries.at(start + offset);
                        // What:     Writes this query's answer through the mutable slot borrow `*answer_slot`.
                        //     `*answer_slot` dereferences the mutable reference to replace the list inside.
                        // Why:      The outer result list ends in query order without merging or locking.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // answerSlot = searchOneQuery(query, k, threadCompare, dotFunction, heap);
                        // ```
                        *answer_slot = self.search_one_query(
                            query,
                            k,
                            thread_compare,
                            dot_function,
                            &mut heap,
                        );
                    }
                });
                }
            },
        );
        // What:     Returns the completed result list inside `Ok(...)`.
        // Why:      `thread::scope` has joined every worker, so every slot holds its answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return results;
        // ```
        return Ok(results);
    }

    /// What:
    ///     `fn search_one_query_parallel` splits one query's candidate range across up to `threads` workers,
    ///     merges their top-`k` heaps by the same worse-first order and returns the best `k`.
    /// Why:
    ///     A caller who chooses one query and several threads gets the same answer as one thread and still uses the threads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// searchOneParallel(query: number, k: number, shouldCompare: (a: number, b: number) => boolean, dot: DotFunction, threads: number): Neighbour[] {
    ///   const chunks = splitCandidates(this.len(), threads);
    ///   const partials = await Promise.all(chunks.map((range) => scanRange(range)));
    ///   return partials.flat().sort(compareRankedBestFirst).slice(0, k).map(toNeighbour);
    /// }
    /// ```
    fn search_one_query_parallel<ShouldCompare>(
        &self,
        query: usize,
        k: usize,
        should_compare: &ShouldCompare,
        dot_function: DotFunction,
        threads: usize,
    ) -> Vec<Neighbour>
    where
        ShouldCompare: Fn(usize, usize) -> bool + Sync,
    {
        // What:     `if k == 0` returns an empty answer without starting threads.
        // Why:      No candidate can be among zero nearest neighbours.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (k === 0) return [];
        // ```
        if k == 0 {
            // What:     Returns the empty answer list.
            // Why:      Zero requested neighbours means no work and no result.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [];
            // ```
            return Vec::new();
        }
        // What:     `let candidate_count: usize = self.len().saturating_sub(1);` counts candidates other than the query itself.
        //     `saturating_sub(1)` gives zero when the collection has one vector or fewer, never a wrapped huge number.
        // Why:      Splitting more threads than candidates would create idle workers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const candidateCount = Math.max(0, this.len() - 1);
        // ```
        let candidate_count: usize = self.len().saturating_sub(1);
        // What:     `let active_threads: usize = threads.min(candidate_count).max(1);` chooses between one and `threads` workers.
        // Why:      A single candidate or no candidate runs on one worker.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const activeThreads = Math.max(1, Math.min(threads, candidateCount));
        // ```
        let active_threads: usize = threads.min(candidate_count).max(1);
        // What:     `if active_threads <= 1` falls back to the sequential single-query search.
        // Why:      Spawning threads for one candidate costs more than scanning it on the current thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (activeThreads <= 1) { const heap = []; return searchOneQuery(query, k, shouldCompare, dotFunction, heap); }
        // ```
        if active_threads <= 1 {
            // What:     Makes one heap for the sequential fallback.
            // Why:      The sequential search fills and drains one heap.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const heap = [];
            // ```
            let mut heap: BinaryHeap<Ranked> = BinaryHeap::new();
            // What:     Returns the sequential answer.
            // Why:      The answer is the same as the parallel one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return searchOneQuery(query, k, shouldCompare, dotFunction, heap);
            // ```
            return self.search_one_query(query, k, should_compare, dot_function, &mut heap);
        }
        // What:     `let chunk_size: usize = self.len().div_ceil(active_threads);` splits the whole candidate range into at most `active_threads` ranges.
        // Why:      Every candidate index belongs to one range, and the query itself is skipped inside the scan.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const chunkSize = Math.ceil(this.len() / activeThreads);
        // ```
        let chunk_size: usize = self.len().div_ceil(active_threads);
        // What:     `let partial_heaps: Vec<Vec<Ranked>> = thread::scope(|scope| { ... });` runs a worker per range and collects each worker's heap contents.
        // Why:      Each range independently keeps its own top `k`, and their union contains the global top `k`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const partialHeaps = await Promise.all(ranges.map((range) => scanRange(range)));
        // ```
        let partial_heaps: Vec<Vec<Ranked>> = thread::scope(
            #[cfg_attr(
                dylint_lib = "monochromatic_lint_closure",
                expect(
                    avoidable_closure,
                    reason = "std::thread::scope accepts only a callable, and it must carry the range workers; see package/nearest-vectors/core-rust/README.md"
                )
            )]
            |scope| {
                // What:     `let mut handles = Vec::new();` holds the thread handles until they are joined.
                // Why:      The handles are joined inside the scope so every worker's partial heap is available before merging.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const handles = [];
                // ```
                let mut handles = Vec::new();
                // What:     `for start in (0..self.len()).step_by(chunk_size)` visits each range's first candidate index.
                // Why:      The ranges start at zero and each advances by one chunk.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let start = 0; start < this.len(); start += chunkSize) { /* start a worker */ }
                // ```
                for start in (0..self.len()).step_by(chunk_size) {
                    // What:     `let end: usize = (start + chunk_size).min(self.len());` is where this range stops (exclusive).
                    // Why:      The last range may end before a full chunk at the collection's end.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const end = Math.min(start + chunkSize, this.len());
                    // ```
                    let end: usize = (start + chunk_size).min(self.len());
                    // What:     `let range: Range<usize> = start..end;` builds the half-open range passed to the scan.
                    // Why:      The scan loops over exactly this slice of candidate indices.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const range = { start, end };
                    // ```
                    let range: Range<usize> = start..end;
                    // What:     `let thread_compare: &ShouldCompare = should_compare;` copies the shared rule borrow into this worker.
                    // Why:      The rule is shared, not copied.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const threadCompare = shouldCompare;
                    // ```
                    let thread_compare: &ShouldCompare = should_compare;
                    // What:     `scope.spawn(move || { ... })` starts this range's worker thread.
                    // Why:      One worker per range scans its candidates and returns its partial heap.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // handles.push(scope.spawn(() => { /* scan range */ }));
                    // ```
                    handles.push(scope.spawn(
                    #[cfg_attr(
                        dylint_lib = "monochromatic_lint_closure",
                        expect(
                            avoidable_closure,
                            reason = "Scope::spawn accepts only a callable bounded by the scope, and it must carry the range's heap and state; see package/nearest-vectors/core-rust/README.md"
                        )
                    )]
                    move || {
                    // What:     `let mut heap: BinaryHeap<Ranked> = BinaryHeap::new();` makes this worker's heap of at most `k` candidates.
                    // Why:      Each range keeps its own top `k` without sharing a lock.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const heap = [];
                    // ```
                    let mut heap: BinaryHeap<Ranked> = BinaryHeap::new();
                    // What:     Scans this range into the heap.
                    // Why:      The worker's only work is to fill its partial heap.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // scanCandidates(this, query, k, threadCompare, dotFunction, range, heap);
                    // ```
                    self.scan_candidates(query, k, thread_compare, dot_function, range, &mut heap);
                    // What:     `heap.into_vec()` returns the heap's internal list without sorting and without keeping the heap wrapper.
                    // Why:      The merge sorts the union of all partial heaps once.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return heap;
                    // ```
                    return heap.into_vec();
                }));
                }
                // What:     `let mut partials: Vec<Vec<Ranked>> = Vec::new();` collects each joined worker's partial heap.
                // Why:      The merge needs every range's top `k` in one place.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const partials = [];
                // ```
                let mut partials: Vec<Vec<Ranked>> = Vec::new();
                // What:     `for handle in handles` visits each worker handle.
                // Why:      Every thread must be joined before its borrows end and before merging.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (const handle of handles) partials.push(await handle);
                // ```
                for handle in handles {
                    // What:     `handle.join().expect("a search worker thread finished")` waits for the worker and gets its `Vec<Ranked>`.
                    //     `.expect(...)` unwraps the `Ok` answer and panics with the message if the worker panicked.
                    // Why:      A worker's panic must not be silently dropped, and a normal worker returns its partial heap.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // partials.push(await handle);
                    // ```
                    partials.push(handle.join().expect("a search worker thread finished"));
                }
                // What:     Returns the collected partial heaps as the scope's value.
                // Why:      The merge happens outside the thread scope.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return partials;
                // ```
                return partials;
            },
        );
        // What:     `let mut merged: Vec<Ranked> = partial_heaps.into_iter().flatten().collect();` concatenates every partial heap into one list.
        //     `.into_iter()` consumes the outer list, `.flatten()` walks each inner heap, `.collect()` gathers them.
        // Why:      The global top `k` is the best `k` of the union of the ranges' top `k`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const merged = partialHeaps.flat();
        // ```
        let mut merged: Vec<Ranked> = partial_heaps.into_iter().flatten().collect();
        // What:     `.sort()` sorts the candidates by the worse-first order ascending, which is best first.
        // Why:      The same total order gives deterministic ordering and the index tie rule after the merge.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // merged.sort(compareBestFirst);
        // ```
        merged.sort();
        // What:     `.truncate(k)` keeps only the first `k` best candidates.
        // Why:      Each range kept `k`, so the merged list may hold more than the answer needs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // merged.length = Math.min(merged.length, k);
        // ```
        merged.truncate(k);
        // What:     `let mut answer: Vec<Neighbour> = Vec::with_capacity(merged.len());` creates the final answer list with room for the kept candidates.
        // Why:      The caller receives plain `Neighbour` records in best-first order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer: Neighbour[] = [];
        // ```
        let mut answer: Vec<Neighbour> = Vec::with_capacity(merged.len());
        // What:     `for ranked in merged` walks the sorted candidates.
        // Why:      Each candidate is copied into a public `Neighbour` record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const ranked of merged) answer.push({ index: ranked.index, similarity: ranked.similarity });
        // ```
        for ranked in merged {
            // What:     Pushes one `Neighbour` with the candidate's index and similarity.
            // Why:      The caller only sees the public answer record.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // answer.push({ index: ranked.index, similarity: ranked.similarity });
            // ```
            answer.push(Neighbour {
                index: ranked.index,
                similarity: ranked.similarity,
            });
        }
        // What:     Returns the final answer list.
        // Why:      It is in highest-similarity-first order with ties by index.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return answer;
        // ```
        return answer;
    }

    /// What:
    ///     `fn search_one_query` scans every candidate for one query and returns its `k` nearest others,
    ///     reusing the caller's `heap` buffer across queries.
    /// Why:
    ///     Sequential workers and the single-candidate fallback need the plain scan without spawning threads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// searchOneQuery(query: number, k: number, shouldCompare: (a: number, b: number) => boolean, dot: DotFunction, heap: Ranked[]): Neighbour[] {
    ///   heap.length = 0;
    ///   if (k === 0) return [];
    ///   scanCandidates(this, query, k, shouldCompare, dot, [0, this.len()], heap);
    ///   heap.sort(compareBestFirst);
    ///   return heap.slice(0, k).map(toNeighbour);
    /// }
    /// ```
    fn search_one_query<ShouldCompare>(
        &self,
        query: usize,
        k: usize,
        should_compare: &ShouldCompare,
        dot_function: DotFunction,
        heap: &mut BinaryHeap<Ranked>,
    ) -> Vec<Neighbour>
    where
        ShouldCompare: Fn(usize, usize) -> bool,
    {
        // What:     `heap.clear()` removes any candidates from the previous query while keeping the heap's capacity.
        // Why:      The worker reuses one buffer with no allocation per query.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // heap.length = 0;
        // ```
        heap.clear();
        // What:     `if k == 0` returns an empty answer without scanning.
        // Why:      Zero requested neighbours needs no work.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (k === 0) return [];
        // ```
        if k == 0 {
            // What:     Returns the empty answer list.
            // Why:      No candidate can be among zero answers.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [];
            // ```
            return Vec::new();
        }
        // What:     `let range: Range<usize> = 0..self.len();` names every stored candidate index.
        // Why:      The sequential scan visits every vector except the query itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const range = { start: 0, end: this.len() };
        // ```
        let range: Range<usize> = 0..self.len();
        // What:     Fills the heap with this query's best candidates.
        // Why:      The heap holds the at most `k` candidates seen so far.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // scanCandidates(this, query, k, shouldCompare, dotFunction, range, heap);
        // ```
        self.scan_candidates(query, k, should_compare, dot_function, range, heap);
        // What:     `let mut answer: Vec<Neighbour> = Vec::with_capacity(heap.len());` creates the answer list with exact room for the kept candidates.
        // Why:      Each heap entry becomes one answer in best-first order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer: Neighbour[] = [];
        // ```
        let mut answer: Vec<Neighbour> = Vec::with_capacity(heap.len());
        // What:     `while let Some(ranked) = heap.pop() { ... }` removes candidates worst-first and pushes each into the answer.
        //     `Some(...)` is the present variant of `Option`; `heap.pop()` gives the greatest candidate or `None` when empty.
        // Why:      Popping drains the reusable heap without freeing its capacity, and reversing the pushed order yields best-first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (heap.length > 0) answer.push(heap.pop()!);
        // ```
        while let Some(ranked) = heap.pop() {
            // What:     Pushes the popped candidate as a `Neighbour`.
            // Why:      Its similarity and index are the public answer fields.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // answer.push({ index: ranked.index, similarity: ranked.similarity });
            // ```
            answer.push(Neighbour {
                index: ranked.index,
                similarity: ranked.similarity,
            });
        }
        // What:     `answer.reverse()` puts the best candidate first.
        // Why:      Popping removed worst-first, so reversing gives highest similarity first with equal similarities by index.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // answer.reverse();
        // ```
        answer.reverse();
        // What:     Returns the best-first answer list.
        // Why:      The caller sees the order the brief asks for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return answer;
        // ```
        return answer;
    }

    /// What:
    ///     `fn scan_candidates` scores every candidate index in `range` for `query` and keeps the best `k` in `heap`.
    ///     It skips the query itself and any candidate the rule refuses.
    /// Why:
    ///     This is the one loop where cosine similarities are computed and ranked,
    ///     shared by sequential and parallel searches.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scanCandidates(query: number, k: number, shouldCompare: (a: number, b: number) => boolean, dot: DotFunction, range: Range, heap: Ranked[]): void {
    ///   const queryRow = this.row(query);
    ///   const queryInverse = this.inverseNorms[query];
    ///   for (let candidate = range.start; candidate < range.end; candidate += 1) {
    ///     if (candidate === query || !shouldCompare(query, candidate)) continue;
    ///     const similarity = dot(queryRow, this.row(candidate)) * queryInverse * this.inverseNorms[candidate];
    ///     const ranked = { similarity, index: candidate };
    ///     if (heap.length < k) heap.push(ranked);
    ///     else if (compareBestFirst(ranked, heap[heap.length - 1]) < 0) { heap.pop(); heap.push(ranked); }
    ///   }
    /// }
    /// ```
    fn scan_candidates<ShouldCompare>(
        &self,
        query: usize,
        k: usize,
        should_compare: &ShouldCompare,
        dot_function: DotFunction,
        range: Range<usize>,
        heap: &mut BinaryHeap<Ranked>,
    ) where
        ShouldCompare: Fn(usize, usize) -> bool,
    {
        // What:     `let query_row: &[i8] = self.row(query);` borrows the query vector's bytes once for the whole scan.
        // Why:      Every candidate's product reads the same query row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const queryRow = this.row(query);
        // ```
        let query_row: &[i8] = self.row(query);
        // What:     `let query_inverse: f32 = self.inverse_norms[query];` reads the query's stored inverse length once.
        // Why:      Every candidate's similarity multiplies by it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const queryInverse = this.inverseNorms[query];
        // ```
        let query_inverse: f32 = self.inverse_norms[query];
        // What:     `for candidate in range` walks every candidate index in this range.
        // Why:      The loop scores each candidate once and keeps the best candidates in the heap.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let candidate = range.start; candidate < range.end; candidate += 1) { /* score candidate */ }
        // ```
        for candidate in range {
            // What:     `if candidate == query { continue; }` skips the query vector itself.
            // Why:      The answer names nearest *others*, and a vector's similarity to itself is always one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (candidate === query) continue;
            // ```
            if candidate == query {
                // What:     `continue` jumps to the next candidate without scoring this one.
                // Why:      A vector is never its own neighbour.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // continue;
                // ```
                continue;
            }
            // What:     `if !should_compare(query, candidate) { continue; }` asks the caller's rule whether this pair may be compared.
            //     `!` negates the boolean; `should_compare(query, candidate)` calls the caller's closure with both indices.
            // Why:      The first user's rule leaves out passages of the same file, so forbidden pairs never reach the answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!shouldCompare(query, candidate)) continue;
            // ```
            if !should_compare(query, candidate) {
                // What:     Skips a candidate the rule refuses.
                // Why:      The rule decides which pairs are allowed.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // continue;
                // ```
                continue;
            }
            // What:     `let product: i64 = dot_function(query_row, self.row(candidate));` computes the sum of products of the two rows.
            // Why:      Cosine similarity's numerator is that product.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const product = dotFunction(queryRow, this.row(candidate));
            // ```
            let product: i64 = dot_function(query_row, self.row(candidate));
            // What:     `let similarity: f32 = (product as f32) * query_inverse * self.inverse_norms[candidate];` turns the product into cosine similarity.
            //     `product as f32` narrows the 64-bit integer; the two multiplications divide by both rows' lengths.
            // Why:      Cosine similarity is the product of two unit-length vectors, so multiplying by both stored inverse lengths gives it with no division.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const similarity = Number(product) * queryInverse * this.inverseNorms[candidate];
            // ```
            let similarity: f32 = (product as f32) * query_inverse * self.inverse_norms[candidate];
            // What:     `let ranked: Ranked = Ranked { similarity, index: candidate };` packages this candidate's score for the heap.
            // Why:      The heap orders candidates by both similarity and index.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const ranked = { similarity, index: candidate };
            // ```
            let ranked: Ranked = Ranked {
                similarity,
                index: candidate,
            };
            // What:     `if heap.len() < k` checks whether the heap still has room.
            // Why:      Until `k` candidates are kept, every allowed candidate belongs in the heap.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (heap.length < k) heap.push(ranked);
            // ```
            if heap.len() < k {
                // What:     `heap.push(ranked)` adds this candidate to the heap.
                // Why:      The heap is not yet full, so no candidate is dropped.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // heap.push(ranked);
                // ```
                heap.push(ranked);
            } else if let Some(worst) = heap.peek() {
                // What:     `else if let Some(worst) = heap.peek()` reads the worst kept candidate when the heap is full.
                //     `heap.peek()` borrows the top (greatest) item as `Some(&Ranked)` or gives `None`.
                // Why:      A new candidate enters only when it is better than the worst kept one.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // else if (compareBestFirst(ranked, heap[heap.length - 1]) < 0) { /* replace worst */ }
                // ```
                // What:     `if ranked < *worst` compares the new candidate with the worst under the worse-first order.
                //     `*worst` reads the `Ranked` behind the borrow.
                // Why:      A strictly better candidate replaces the worst; an equal one with a later index does not.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (ranked < worst) { heap.pop(); heap.push(ranked); }
                // ```
                if ranked < *worst {
                    // What:     `heap.pop()` removes the worst kept candidate.
                    // Why:      The heap must keep at most `k` candidates.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // heap.pop();
                    // ```
                    heap.pop();
                    // What:     `heap.push(ranked)` inserts the better candidate.
                    // Why:      The new candidate joins the best `k` seen so far.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // heap.push(ranked);
                    // ```
                    heap.push(ranked);
                }
            }
        }
    }
}
