# Shared Search index without concurrency locks: proposal

Status:
proposal,
unapproved and non-final.
Written by this round;
no reviewer has checked it and the owner has not accepted it.
The ranking is this round's and the owner has decided nothing.
This proposal answers the question that holds up step 2 of
[the shared Search plan](music-player-shared-search-on-uniffis-jni-backend.md):
how the shared Search index can be reached from Kotlin without the read-write lock
and two mutexes of the outside prototype.
No product code changed in this round.

## What UniFFI 0.33.0 requires of an exported object

The source read is `mozilla/uniffi-rs` at tag `v0.33.0`,
commit `39baae76c21fc47603f890d702072254592f7dd8`.
An exported object must be `Send + Sync`,
and every exported method must reach its state through `&self` or `self: Arc<Self>`.

The object derive asserts both bounds explicitly:

```rust monochromatic-lint-skip-rustdoc
// mozilla/uniffi-rs v0.33.0 uniffi_macros/src/object.rs:161-168
        // All Object structs must be `Sync + Send`. The generated scaffolding will fail to compile
        // if they are not, but unfortunately it fails with an unactionably obscure error message.
        // By asserting the requirement explicitly, we help Rust produce a more scrutable error message
        // and thus help the user debug why the requirement isn't being met.
        #single_threaded_annotation
        ::uniffi::deps::static_assertions::assert_impl_all!(
            #ident: ::core::marker::Sync, ::core::marker::Send
        );
```

The arc converter trait itself carries the same two bounds:

```rust monochromatic-lint-skip-rustdoc
// mozilla/uniffi-rs v0.33.0 uniffi_core/src/ffi_converter_traits.rs:155
pub unsafe trait FfiConverterArc<UT>: Send + Sync {
```

Method receivers have only two forms,
a reference and an `Arc`:

```rust monochromatic-lint-skip-rustdoc
// mozilla/uniffi-rs v0.33.0 uniffi_macros/src/fnsig.rs:495-512
pub(crate) enum ReceiverArg {
    Ref,
    Arc,
}

impl From<Receiver> for ReceiverArg {
    fn from(receiver: Receiver) -> Self {
        if let Type::Path(p) = *receiver.ty {
            if let Some(segment) = p.path.segments.last() {
                // This comparison will fail if a user uses a typedef for Arc.  Maybe we could
                // implement some system like TYPE_ID_META to figure this out from the type system.
                // However, this seems good enough for now.
                if segment.ident == "Arc" {
                    return ReceiverArg::Arc;
                }
            }
        }
        Self::Ref
```

The generated method scaffolding lifts the handle into `Arc<Self>` and calls the method on it:

```rust monochromatic-lint-skip-rustdoc
// mozilla/uniffi-rs v0.33.0 uniffi_macros/src/export/scaffolding.rs:154-165
        let rust_fn_call = if is_trait {
            // For traits use the fully-qualified function name to disambiguate
            let receiver_expr = match sig.require_receiver()? {
                ReceiverArg::Ref => quote! { &*uniffi_args.0 },
                ReceiverArg::Arc => quote! { uniffi_args.0 },
            };
            quote! { <dyn #self_ident as #self_ident>::#ident(#receiver_expr, #call_params) }
        } else {
            // For non-traits use method call syntax, which papers over differences between Arc<T>
            // and T.  Inherent methods always take precedence over other functions
            quote! { uniffi_args.0.#ident(#call_params) }
        };
```

Consequences for every shape below:

- The exported object may hold no `&mut self` method and may not take `self` by value,
  because the scaffold calls the method on an `Arc<Self>`.
- The exported object type must be `Send + Sync` even when one thread owns the index,
  so a thread-bound shape must keep the index outside the object (in thread-local storage)
  or guard shared interior state with an explicit owner check and an `unsafe impl Sync`.
- The object's methods hold only `&self`,
  so all mutation is through interior mutability
  or through messages and atomic swaps the object owns.
- UniFFI's manual states the same requirement in `docs/manual/src/internals/object_references.md`:
  objects must be `Send+Sync`
  and usable without taking `&mut` references.
- The JNI runtime resolves cached classes on the calling thread,
  so a shape that answers Kotlin through a callback from a Rust-created thread is out
  ([the JNI class-loader record](../troubleshooting/uniffi-jni-findclass-from-rust-thread-misses-android-app-classes.md)).
  A Kotlin thread that waits for a reply on a JNI call is unaffected.

## Shapes

### Single crate thread owns the index

How it works:
one thread inside `search-core` owns the only `SearchIndex`;
the exported object holds a command sender,
an owner thread id and a join handle.
`append` prepares the batch on the calling thread and sends the prepared batch to the owner.
`search` sends the query and a reply channel,
and waits for the answer.
The owner can serve searches ahead of queued appends and warm-up steps,
so a search waits only for the operation already running.
`replace_library` builds a fresh index on the caller's thread and sends a pointer swap.

What it keeps in memory:
one index (`heap_bytes` measured below),
one channel queue for pending commands,
one reply slot per waiting call,
the owner thread stack and at most one prepared batch per caller.
The owner thread holds the index,
so the index does not need to be `Sync` itself.

What a caller sees:
the same blocking methods as today;
`append` and `replace_paths` return false for a stale generation;
`search` waits until the owner answers.
A search waits behind the running push (65,536-name batch) or the running warm-up step.
If the owner is busy with a queued append before a search and the owner does not prioritise searches,
the search waits behind all of them.

What it gives up:
search and warm-up no longer run together,
so a search can wait behind a warm-up step even with no writer present;
every call pays a message send,
wake-up and reply;
the owner thread must be joined on drop;
`replace_paths` prepares its replacement on the owner thread unless the caller can build it from a snapshot,
so a search waits behind that preparation;
if the owner thread panics or exits,
later calls fail.

What would rule it out:
an acceptable query bar below the measured push and warm-up times,
or a requirement that warm-up never delays a query,
or a need for `replace_paths` to prepare concurrently with searches.

What happens to the index's own mutex:
the `Mutex<HashMap<char, Arc<TopEntry>>>` around the single-character cache is removed,
because only the owner thread touches the cache;
a plain map behind `&mut self` inside the owner replaces it.

What the desktop's service would need:
`search_service.rs` and `search_worker.rs` would replace `Shared.index`,
`append_order`,
`read_index` and `write_when_free` with an actor handle.
The stream thread and feeders would send prepared batches to the owner,
the query worker would send queries and wait for replies before delivering them,
and the warmer would send one warm-up command per character.
`install`,
`reset`,
`adopt_streamed`,
`track_count`,
`search_now` and `heap_bytes` would become synchronous actor calls;
the public `SearchService` API could otherwise stay as it is.

### Immutable parts swapped atomically with `arc-swap`

How it works:
the index is a list of immutable parts,
each part one prepared batch (65,536 names on Android,
10,000 on the desktop feed);
the current list sits behind `ArcSwap<IndexParts>` (`arc-swap` is in `rust-catalog.toml`).
An append builds one new part from the prepared batch and publishes a new list of `Arc`s
that shares every old part,
with one compare-and-swap or a single writer.
A search loads one snapshot (no lock and no wait),
runs each part,
and merges the candidates into one global best 500 in the existing result order.
`replace_library` and `clear` publish a new list;
`replace_paths` must rebuild every part with the new display paths,
because a part is immutable.
Single-character caches belong to parts or to a separately swapped cache snapshot.

What it keeps in memory:
the same track data split across parts,
one set of bucket lists and folder records per part,
and one single-character cache per part (or one atomically swapped cache snapshot).
At one million tracks the measured whole index is 161,843,413 bytes;
parts add per-part map and vector overhead and multiply cache entries by the part count.
During an append the old and new part lists share all old parts,
so only the new batch and the short list are allocated.

What a caller sees:
a search never waits for a writer;
it sees one consistent snapshot,
either with or without the newest batch.
Results update as each batch is published.
`append` returns false for a stale generation as today.
The order of results can match the whole index exactly,
as the harness's global selection does.

What it gives up:
each query costs more as the part count grows:
measured search is about twice the whole-index search for two,
three and eight characters,
and the warm one-character cache merge is about twice as slow.
`replace_paths` becomes a rebuild of all parts;
`replace_library` still builds a fresh index off to the side.
Concurrent appends need either one writer or a compare-and-swap retry loop,
and publishing whole-part updates needs `arc-swap` (one dependency already in the catalog).
Warming a character now touches every part,
and the warm-up step has no single owner.

What would rule it out:
a query bar that the whole-index parallel scan meets and the split scan misses,
a library whose part count is much larger than 16
(the desktop feed's 10,000-name batches leave 100 parts at one million tracks),
or frequent `replace_paths` calls that cannot afford a rebuild of every part.

What happens to the index's own mutex:
the `Mutex` in `TopCache` goes away.
A shared part is immutable,
so search may not write its cache in place;
warm-up computes an entry off to the side and publishes a new cache snapshot atomically,
or the cache moves out of the parts into an `ArcSwap`.

What the desktop's service would need:
`Shared.index` becomes an `ArcSwap<IndexParts>`.
The stream thread and feeders publish new parts after `prepare_batch`,
the query worker and `search_now` load a snapshot and search across parts,
and `install` swaps a fresh set of parts.
`write_when_free` and `append_order` go away.
The desktop's feed uses 10,000-name batches and four preparing threads,
so either the batch size grows,
overlapping parts are merged,
or the search pays for 100 parts.

### Whole index copied and swapped atomically

How it works:
the current index is one immutable `Arc<SearchIndex>` behind `ArcSwap` (or one pointer swap by the writer).
An append copies the whole current index,
appends the prepared batch to the copy,
and swaps the new `Arc` in atomically.
Searches load the current `Arc` and run the unchanged whole-index search with no wait.
`replace_library` swaps a freshly built whole index.

What it keeps in memory:
one index for searches and a second copy while the writer builds the next one,
so about twice the index (`heap_bytes` measured below) during a copy,
plus the prepared batch.
At one million tracks the measured full copy takes 50.159 ms,
and an append after the copy takes one push,
6.987 ms,
for 57.146 ms together.

What a caller sees:
searches never wait for the writer and keep today's whole-index speed:
the measured whole-index search is 5.331 ms for `ka` and 1.104 ms warm for `k`,
against 11.385 ms and 2.041 ms across the 16 parts.
New tracks appear after each copy and swap,
not immediately.

What it gives up:
each append at one million tracks pays the measured 50.159 ms copy plus the push,
so a 16-batch load pays that growing copy repeatedly;
peak memory doubles while a copy exists;
the copy burns memory bandwidth and CPU that a search on a two-core phone also needs;
`replace_paths` still needs a full rebuild or copy.
The single-character cache must also be immutable or separately swapped,
as with parts.

What would rule it out:
a phone memory limit where two 161,843,413-byte indexes cannot coexist,
a load-time budget that cannot absorb tens of milliseconds per batch,
or a need for new tracks to be searchable immediately.

What happens to the index's own mutex:
the `Mutex` in `TopCache` cannot stay in an immutable snapshot that searches share;
warm-up publishes a cache snapshot atomically or the cache moves out of `SearchIndex`.

What the desktop's service would need:
`Shared.index` becomes an `ArcSwap<SearchIndex>`,
`install` swaps one whole index,
and appends copy the current index before `append`.
The desktop's 10,000-name feed batches would copy the whole index 100 times at one million tracks
unless the batch size grows or the service builds a side index instead.

### Object bound to its creating thread

How it works:
the exported object records the thread that constructed it;
every method checks the current thread id before touching anything
and refuses a call from any other thread.
The index itself lives in that thread's thread-local storage,
so the object holds only an id and stays `Send + Sync` without a lock.
Kotlin creates the object on one dedicated thread of its own
and sends every call through that thread;
a search runs directly on the owner thread.

What it keeps in memory:
one index (`heap_bytes` below) in the owner thread's thread-local slot,
one small id in the exported object,
and the Kotlin executor's queue for pending calls.
The Rust side holds no queue of its own.

What a caller sees:
a call from the owner thread runs immediately,
with no Rust message hop or extra thread;
a call from any other thread is refused before it reads or changes the index.
A search waits behind whatever operation is already running on the owner thread,
a 65,536-name push or one warm-up step,
and behind any call the Kotlin thread queues ahead of it.
The refusal must be an explicit error or exception,
not `false`,
because `false` already means a stale generation.

What it gives up:
any call from another thread fails,
so the app must marshal loader,
worker and warm-up calls onto one thread;
the warm-up and query threads of today's Android and desktop services cannot stay separate;
the object is unusable after its owner thread exits,
and constructing it on the wrong thread must be avoided;
`replace_paths` preparation also runs on the owner thread.
Search and warm-up never overlap.

What would rule it out:
any caller that cannot be kept on one thread,
or a design where an object is constructed on the main thread and used on a worker,
or an app that cannot afford to marshal every append and warm-up request onto one thread.

What happens to the index's own mutex:
the `Mutex` in `TopCache` is removed;
the owner thread borrows the index mutably through its thread-local cell,
so the cache is a plain map.

What the desktop's service would need:
`SearchService` already starts a query worker,
a warmer and a streamer;
one of those threads (or a new dedicated thread) would own the object,
and the other threads would send work to it.
`search_now` and `track_count` from the UI or tests would be refused
unless those callers also marshal onto the owner thread,
and `deliver` callbacks still need a separate thread to avoid running window work on it.

### Read-write lock baseline (today)

How it works:
`Shared.index` is `RwLock<SearchIndex>`.
Readers take the read lock for the whole search or warm-up step.
Appends prepare outside the lock and push under the write lock,
taken by `write_when_free`:
it polls `try_write` every 200 microseconds,
and after `WRITE_PATIENCE` expires it waits for the blocking write lock.
An `append_order` mutex serialises writers,
and the index's `TopCache` keeps its own `Mutex`.

What it keeps in memory:
one index (`heap_bytes` below),
the locks and lock guards,
and the pending channel messages of the desktop or Kotlin service.
There is no second copy and no extra index thread inside the crate.

What a caller sees:
searches usually run beside each other and beside warm-up.
A search that arrives while a push holds the write lock waits for the rest of that push;
measured direct overlap wait is 2.957 ms median,
4.771 ms max.
In the background scan arm each run had 16 or 17 searches that waited,
out of 137 to 147 searches per run,
and the median wait was zero,
and the longest wait was 6.811 ms,
7.729 ms and 24.090 ms in the three runs.
Writers wait behind continuous readers:
measured writer wait is 55.281 ms median and 83.183 ms max.

What it gives up:
three concurrency locks in code (`RwLock`,
the writer mutex and the cache mutex),
a search stall whenever it overlaps a write hold,
a writer that can wait behind readers until `WRITE_PATIENCE` expires before blocking,
and polling wakeups every 200 microseconds while a writer waits.

What would rule it out:
the owner's instruction to use as few concurrency locks as possible,
preferably none.

What happens to the index's own mutex:
it stays as it is:
a `Mutex<HashMap<char, Arc<TopEntry>>>`,
locked briefly for each cache lookup and store,
never across a ranking.

What the desktop's service would need:
nothing;
`search_service.rs` and `search_worker.rs` already use this shape.

## Measurements

The harness compiled the worktree's own source files by path:
`search_index.rs`,
`search_index_batch.rs`,
`search_index_query.rs`,
`search_index_rank.rs`,
`search_index_text.rs`,
`search_index_top.rs`,
`search_matcher.rs`,
`search_results.rs`,
`search_worker.rs`,
`search_stream.rs`,
`non_spacing_mark.rs`,
`folder_rail.rs`,
`pagination.rs` and the scale generator `scale_library_tests.rs`.
Two stand-ins exist only in the harness:
a minimal `track::Track` with the field `search_results` reads,
and a verbatim copy of `track_title_for` and `file_name_of` from `track_entries.rs`.
The generator made 1,000,000 names with 1,000 tracks per artist.
The index reserved room for all 1,000,000 tracks before the pushes,
as the desktop's `built_index` does.
The parts arm split the same names into contiguous 65,536-name chunks:
15 full parts and one part of 16,960 names,
16 parts in all.
Its search scans the parts in sequence and selects the global best 500;
the whole-index search keeps the production four-thread scan for buckets of 32,768 or more.
The release harness ran 3 times,
each query repeated 5 times per run.
Commands run from the worktree root,
each in its own scope:

```sh
# build the harness in its own systemd-run scope
systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
  -p MemoryMax=4G -p MemorySwapMax=4G -p CPUQuota=200% -p TasksMax=1024 \
  -p IOWeight=1 -p RuntimeMaxSec=600 \
  env CARGO_TARGET_DIR="$HARNESS_TARGET" \
  cargo build --release --offline --manifest-path "$HARNESS_SOURCE/Cargo.toml"

# run the harness in its own systemd-run scope
systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
  -p MemoryMax=4G -p MemorySwapMax=4G -p CPUQuota=200% -p TasksMax=1024 \
  -p IOWeight=1 -p RuntimeMaxSec=300 "$HARNESS_BINARY"
```

`$HARNESS_SOURCE`,
`$HARNESS_TARGET` and `$HARNESS_BINARY` stand for this round's kept harness folder,
its build folder and its release binary.
The raw per-sample logs and this harness source are kept beside this round's report.
The first arm measured was the unchanged whole-index search for `ka`:

- `baseline_run1_median_ms` = 5.086 ms
- `baseline_run2_median_ms` = 4.932 ms
- `baseline_run3_median_ms` = 5.885 ms
- `baseline_pooled_min_ms` = 4.664 ms
- `baseline_pooled_median_ms` = 5.294 ms
- `baseline_pooled_max_ms` = 7.016 ms

Differences inside about one millisecond between medians,
and inside about two and a half milliseconds between extremes,
are run noise.

### Push and warm-up costs on the whole index

One prepared 65,536-name batch pushed into the growing whole index took 3.605 ms median
over 45 pushes (15 full batches in each of 3 runs),

- `push_batch_65536_min_ms` = 2.745 ms
- `push_batch_65536_median_ms` = 3.605 ms
- `push_batch_65536_max_ms` = 6.899 ms
- `push_batch_remainder_median_ms` = 0.816 ms
- `warm_step_min_ms` = 1.699 ms
- `warm_step_median_ms` = 5.280 ms
- `warm_step_max_ms` = 11.798 ms
- `index_heap_bytes` = 161843413 bytes

The last part held 16,960 names and its push median was 0.816 ms.
A warm-up step,
as `warm_one` takes it,
calls `warm_characters`,
picks the largest stale first character and calls `warm`:
over 111 steps in the three runs its median was 5.280 ms and its longest was 11.798 ms.

### Search on one whole index against 16 immutable parts

Whole-index cold one-character search (`k`,
first call,
cache empty) had median 10.354 ms;
the same query across the 16 parts and their empty caches had median
14.769 ms. Warm one-character search and the multi-character queries:

- `whole_search_k_cold_median_ms` = 10.354 ms
- `parts_search_k_cold_median_ms` = 14.769 ms
- `whole_search_k_warm_median_ms` = 1.104 ms
- `parts_search_k_warm_median_ms` = 2.041 ms
- `whole_search_ka_median_ms` = 5.331 ms
- `parts_search_ka_median_ms` = 11.385 ms
- `whole_search_kal_median_ms` = 4.595 ms
- `parts_search_kal_median_ms` = 11.149 ms
- `whole_search_eight_median_ms` = 4.776 ms
- `parts_search_eight_median_ms` = 11.011 ms
- `whole_search_no_match_median_ms` = 0.022 ms
- `parts_search_no_match_median_ms` = 0.241 ms

The eight-character query was `Beltekli`,
drawn from the library as the scale test does.
The no-match query was `qzxjvk`.
The split searches return the same 500 rows as the whole index for the matching queries;
the no-match query returns no rows.

### Copying the whole index for one append

The harness built a second whole index from the same 1,000,000 names
and timed only its append calls (preparation outside the timing),
which is the data copy a whole-index swap pays:

- `copy_whole_index_min_ms` = 48.644 ms
- `copy_whole_index_median_ms` = 50.159 ms
- `copy_whole_index_max_ms` = 52.365 ms
- `copy_push_after_copy_median_ms` = 6.987 ms
- `copy_plus_push_median_ms` = 57.146 ms

The copy excludes the single-character cache and rebuilds bucket entries through `append` instead of a raw `Vec` clone,
so it is the measured rebuild price,
not a derived `Clone` implementation.

### What a search waits for behind today's write lock

Direct overlap holds the write lock,
starts one 65,536-name push and calls a search while `write_when_free` holds it:

- `today_overlap_read_wait_min_ms` = 2.712 ms
- `today_overlap_read_wait_median_ms` = 2.957 ms
- `today_overlap_read_wait_max_ms` = 4.771 ms
- `today_overlap_search_total_median_ms` = 9.498 ms
- `today_overlap_write_hold_median_ms` = 2.952 ms

In the background scan arm the writer prepared and pushed 16 batches while a search thread ran `ka` continuously:

- `today_scan_read_wait_median_ms` = 0.000 ms
- `today_scan_read_wait_max_ms` = 24.090 ms
- `today_scan_search_total_median_ms` = 8.117 ms
- `today_scan_search_compute_median_ms` = 7.821 ms
- `today_scan_write_wait_median_ms` = 55.281 ms
- `today_scan_write_wait_max_ms` = 83.183 ms
- `today_scan_write_hold_median_ms` = 4.365 ms

The three per-run maximum read waits were 6.811 ms,
7.729 ms and 24.090 ms;
each run had 16 or 17 searches that waited out of 137 to 147 searches,
and the median wait was zero in every run.
The search's own compute rose from the 5.294 ms baseline median to 7.821 ms
while the writer prepared batches on the other core;
that rise is CPU contention,
not lock wait.
The writer waited until `WRITE_PATIENCE` expired behind continuous readers
before its blocking write.

### What could not be measured

- The UniFFI JNI crossing,
  Kotlin thread dispatch and actor message round trip were not measured;
  no Android device,
  emulator or Kotlin host harness was used.
  The prototype results give the JNI boundary cost separately.
- The parts search scans parts in sequence.
  A parts design that parallelises its parts across threads was not measured.
- Warm-up on 16 parts and the atomically swapped cache snapshots of parts and whole-copy were not measured separately;
  the warm step was measured on the whole index.
- `replace_paths` in the immutable shapes,
  the cumulative copy cost of a full 16-batch load in the whole-copy shape,
  and peak allocator memory during a copy were not measured.
- The batch preparation cost (`prepare_batch`,
  normalisation and sorting) was outside the push timing.
- These are host numbers on a shared two-CPU machine;
  ART and a phone's memory limit were unavailable.

## Ranking

The ranking is this round's.
It orders the shapes by how well each serves a person searching while a library loads,
not by build effort.
Build effort is a cost stated beside each shape and is not a ranking reason.

1.  Immutable parts swapped atomically with `arc-swap`.
2.  Whole index copied and swapped atomically.
3.  Read-write lock baseline (today).
4.  Object bound to its creating thread.
5.  Single crate thread owns the index.

Reasons between adjacent pairs:

1.  Parts over whole-index copy:
    both make a search never wait for a writer,
    but parts avoids the 50.159 ms whole-index copy and the doubled memory on every batch,
    and its search price,
    11.385 ms against 5.331 ms for `ka`,
    stays in milliseconds without a copy burst competing for phone memory and CPU.
2.  Whole-index copy over the read-write lock baseline:
    whole-index copy removes the measured search wait behind a write hold
    (2.957 ms median,
    4.771 ms max direct overlap,
    up to 24.090 ms in the scan) and keeps today's whole-index search speed,
    at the cost of 57.146 ms per append at one million tracks and double memory.
3.  Read-write lock baseline over the thread-bound object:
    the baseline lets warm-up and search run together and lets most searches slip ahead of a polling
    writer (median read wait 0.000 ms in the scan),
    while the thread-bound object serialises search behind any running push or warm-up step
    (up to 6.899 ms for a push and 11.798 ms for a warm step) and refuses calls from any other thread.
4.  Thread-bound object over the crate-owner thread:
    both serialise search behind the running push or warm-up step,
    but the thread-bound object runs a search directly on Kotlin's existing thread
    without an extra crate thread or message reply hop,
    while giving up the crate owner's ability to accept calls from any thread.

## What this leaves open

- The owner has not chosen a shape and has not said whether step 2 starts from one of them.
- Whether the desktop's service also drops its read-write lock is a separate question for the owner;
  the sections above state what each shape would need there.
- The parts shape needs a cache publishing rule and a `replace_paths` strategy if chosen.
- The actor and thread-bound shapes need a search priority rule for queued appends and warm-up steps.
- A phone measurement on the Pixel 6 is still unavailable;
  step 8 of the plan still waits for the device.
