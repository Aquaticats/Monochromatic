//! Counts the memory requests of a broad search,
//! which time on a shared computer cannot measure.
//! A search whose words are in every song must not make something for every song.
//! This file is a test program of its own,
//! because the counting allocator serves the whole program.

use monochromatic_empty_home as _;

/// Import the parts index the apps search.
/// What:
///     `SearchIndexParts` is the library held in immutable pieces,
/// and `prepare_batch` readies paths for it.
/// Why:
///     The search counted here is the one both apps run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { prepareBatch, SearchIndexParts } from 'search-core';
/// ```
use search_core::{
    search_index_batch::prepare_batch,
    search_index_parts::SearchIndexParts,
};

/// Import the hooks of the memory allocator.
/// What:
///     `GlobalAlloc` is the set of functions a program's memory allocator must have,
/// from the standard library.
///     `System` is the operating system's own allocator,
/// and `Layout` is a size with its alignment.
/// Why:
///     The counter wraps `System`:
/// it counts each request and passes it on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: TS cannot see its allocations.
/// ```
use std::alloc::{
    GlobalAlloc,
    Layout,
    System,
};

/// Import the shared counter.
/// What:
///     `AtomicUsize` is a number that several threads can add to at once;
/// `Ordering` says how strictly the threads see each other's writes.
/// Why:
///     A broad search runs on several threads,
/// and all their requests count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Atomics.add on a shared array
/// ```
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};

/// What:
///     `static` is one value for the whole program.
/// Why:
///     The number of memory requests so far.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let requests = 0;
/// ```
static REQUESTS: AtomicUsize = AtomicUsize::new(0);

/// What:
///     An empty `struct`,
///     a type with no data.
/// Why:
///     The allocator hooks have to belong to a type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Counting {}
/// ```
struct Counting;

/// What:
///     `unsafe impl` says the programmer,
///     not the compiler,
///     vouches that these functions behave as an allocator must.
///     Each one counts and hands the request to `System` unchanged.
/// Why:
///     Growing a list (`realloc`) is a request too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent.
/// ```
unsafe impl GlobalAlloc for Counting {
    /// Count one request for new memory.
    unsafe fn alloc(
        &self,
        layout: Layout,
    ) -> *mut u8 {
        // `fetch_add` adds one; `Relaxed` asks for no ordering with other memory.
        REQUESTS.fetch_add(1, Ordering::Relaxed);
        // SAFETY: the caller's promises about `layout` are passed on unchanged.
        return unsafe { System.alloc(layout) };
    }

    /// Give memory back without counting it.
    unsafe fn dealloc(
        &self,
        pointer: *mut u8,
        layout: Layout,
    ) {
        // SAFETY: `pointer` came from `System` with this `layout`.
        unsafe { System.dealloc(pointer, layout) };
    }
}

/// What:
///     `#[global_allocator]` makes this value serve every memory request of the test program.
/// Why:
///     Nothing is missed,
///     whichever thread asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent.
/// ```
#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// What:
///     `fn requests_of_a_search(count: usize) -> usize`;
///     `usize` is the unsigned size type (not `u32`).
/// Why:
///     Builds `count` songs whose titles are equally long,
///     so only the collation key and the path can order them,
///     and returns how many memory requests one search for a word of every title makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requestsOfASearch(count: number): number
/// ```
fn requests_of_a_search(count: usize) -> usize {
    // `(0..count).map(...).collect()` is `Array.from`; `format!` is a template string.
    let paths: Vec<String> = (0..count)
        .map(|index| return format!("Artist/Album/A Track {index:07}.flac"))
        .collect();
    // `::new(1)` makes an empty index of library number one; `&paths` lends the array.
    let index: SearchIndexParts = SearchIndexParts::new(1);
    assert!(index.append(1, 0, prepare_batch(&paths)));
    // `load` reads the counter.
    let before: usize = REQUESTS.load(Ordering::Relaxed);
    let answer = index.search("track");
    let after: usize = REQUESTS.load(Ordering::Relaxed);
    // `drop` frees the answer after the count was read.
    drop(answer);
    return after - before;
}

/// What:
///     `#[test]` marks a test.
/// Why:
///     Twice the songs must not mean more memory requests than a few list doublings:
///     the answer holds the same number of rows,
///     and a song that is not shown needs nothing of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a broad search makes nothing per song', () => {});
/// ```
#[test]
fn a_broad_search_makes_nothing_for_each_song_it_does_not_show() {
    // Above the size from which the scan and the ranking use threads.
    let songs: usize = 40_000;
    let smaller: usize = requests_of_a_search(songs);
    let larger: usize = requests_of_a_search(songs * 2);
    // `saturating_sub` is subtraction that stops at zero.
    let growth: usize = larger.saturating_sub(smaller);
    // The added songs are `songs`; less than one request for each hundred of them is no request per song.
    assert!(
        growth < songs / 100,
        "{songs} added songs added {growth} memory requests ({smaller} then {larger})"
    );
}
