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

What keeps two writers' batches in order:
one owner thread takes append messages in channel order,
and one prepared batch is one message,
so batches never interleave;
per-sender channel order holds for sequential calls from one caller,
while concurrent callers from several threads are ordered by channel arrival.
It does not rest on the caller using one thread for safety;
the owner checks the expected generation before each push,
and `replace_library` and `replace_paths` travel on the same queue.

What happens when a caller breaks the assumption:
concurrent callers are safe and their batches stay contiguous,
but their order is arrival order rather than caller identity;
a stale generation is refused with false before touching the index,
and a call after the owner thread has exited must report the closed channel as an explicit failure
and leaves no partial batch behind.
That is the deterministic refusal before a misuse and the explicit failure after it.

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
with parts scanned one after another the measured search was about twice the whole-index search for two,
three and eight characters;
with four-thread part scanning the measured multi-character addition is small,
while the warm one-character cache merge still adds milliseconds.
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

What keeps two writers' batches in order:
a single writer or owner thread orders by its queue,
while without one an `ArcSwap` compare-and-swap retry loop loads the current list,
checks the expected generation,
adds one part and retries if another writer or replacement moved the list,
so no part is lost and each batch lands once in compare-and-swap success order rather than caller start order.
Order safety does not rest on the caller using one thread;
sequential calls from one thread keep their order because each call returns before the next starts.

What happens when a caller breaks the assumption:
concurrent writers are safe under the compare-and-swap loop and leave contiguous positions,
but cross-thread arrival order is not guaranteed;
a stale generation returns false without publishing a part,
and a failed retry publishes nothing.
A caller that keeps appending without replacing grows the part list,
which the bound below must cap.

What bounds the number of parts:
each append adds one part to the current generation;
`replace_library` and `clear` replace the set,
and a rescan through `replace_library` starts a fresh set while an in-flight search holds its old snapshot briefly.
Appends in one generation grow the part count by one per batch,
so the shape needs a cap or a merge after a chosen part count,
built off to the side and swapped atomically;
the measured merge time and memory below are the price of that bound.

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
against 11.385 ms and 2.041 ms across the 16 parts scanned in sequence,
or 7.995 ms and 3.231 ms with the parts scanned on four threads.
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

What keeps two writers' batches in order:
one writer thread orders by its queue,
while an `ArcSwap` compare-and-swap retry loop over the whole-index pointer copies the latest snapshot,
checks the expected generation,
and retries if another writer or replacement moved it,
so no batch is lost and each lands once in swap-success order.
Order safety does not rest on one caller thread;
sequential calls from one thread keep their order.

What happens when a caller breaks the assumption:
concurrent writers are safe only with the compare-and-swap loop;
a plain pointer store without it would lose one writer's batch,
so that store is not a valid implementation.
A stale generation returns false without swapping,
and a failed copy or retry leaves the old snapshot in place;
a caller that ignores false sees the old library unchanged.
The whole-copy shape always holds one whole index,
so there is no part list for appends or rescans to grow;
each swap replaces the single snapshot.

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

What keeps two writers' batches in order:
the creating thread's call order,
because every call runs on that one thread;
a second writer on another thread is refused before it reaches the index.
It rests completely on the caller keeping every call on the creating thread.

What happens when a caller breaks the assumption:
a call from another thread is refused with an explicit error or exception before reading or changing state,
so nothing changes and no batch is half-applied;
after the owner thread exits later calls fail explicitly,
and the shape has no queue to accept work for a thread that is gone.
A caller that ignores the refusal simply gets no append,
which is the deterministic refusal the owner asked for before and after a misuse.

The shape keeps one index,
so appends and rescans do not grow a part list;
a replacement swaps the one index.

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

What keeps two writers' batches in order:
the `append_order` `Mutex<()>` serializes appends,
replacements and resets across any caller threads;
order is lock acquisition order and does not rest on one caller thread.
It covers one batch at a time,
so writers cannot interleave a batch.

What happens when a caller breaks the assumption:
concurrent callers are safe and batches stay contiguous,
though lock acquisition order is not caller submission order;
a stale generation returns false after the generation check under the lock,
and the code recovers a poisoned lock with `into_inner` rather than wedging later callers;
a caller that ignores false leaves the index unchanged.
The shape holds one index,
so appends and rescans do not grow a part list.

## Which shapes change the index and which only wrap it

Desktop and Android share `SearchIndex` from `search-core` once step 1 lands,
so any change inside `SearchIndex` reaches both apps even when only Android calls the surface.

- Read-write lock baseline:
  wrapper only for Android;
  `SearchIndex` and its `TopCache` `Mutex` stay unchanged,
  and the desktop service stays as it is.
- Single crate thread and thread-bound object as proposed:
  removing the `TopCache` `Mutex` and giving search or warm owner-only mutable access changes `SearchIndex` itself for both apps;
  a wrapper that keeps the mutex leaves a lock inside the object.
- Immutable parts as proposed:
  replacing the cache mutex with an atomically published cache snapshot changes `SearchIndex` for both apps;
  a wrapper that leaves the mutex unchanged keeps one lock per part.
  The part list,
  merge and swap layer is Android surface code.
- Whole-index copy as proposed:
  `SearchIndex` needs copy support and a cache a shared snapshot may not mutate,
  which changes the index for both apps;
  a wrapper without those changes keeps the cache mutex and does not meet the no-lock shape.

## Measurements

The raw outputs and the measuring programs are kept in [the evidence folder][evidence].

[evidence]: music-player-shared-search-index-without-concurrency-locks-evidence/README.md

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
That first round's parts search scanned the parts in sequence and selected the global best 500;
the resumed measurements below scan the parts on four threads at the same threshold as the whole-index scan,
and also use the desktop's 10,000-name batch size.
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

### Resumed measurements: parallel parts, 10,000-name parts, merge, owner round trip

The resumed harness kept the same queries (`k`,
`ka`,
`kal`,
`Beltekli`,
`qzxjvk`),
the same generator and the same whole index.
Each arm ran 3 outer runs,
each query repeated 5 times per run,
with the control search and the tested arm interleaved inside each repeat and their order alternated between repeats.
The lists below give the paired ratio median and range and the median paired difference in milliseconds;
the control and arm medians are listed for each query.
The host was shared and other rounds' builds and tests raised its load,
so the paired ratios are the comparison and absolute times are context.
The earlier sequential arm added about six milliseconds to every `ka` search;
the four-thread part scan below reduces the measured addition to about one millisecond for `ka`.

The first unchanged arm was the whole-index search for `ka`:

- `resume_baseline_run1_median_ms` = 5.444 ms
- `resume_baseline_run2_median_ms` = 6.835 ms
- `resume_baseline_run3_median_ms` = 6.161 ms
- `resume_baseline_pooled_min_ms` = 5.143 ms
- `resume_baseline_pooled_median_ms` = 6.056 ms
- `resume_baseline_pooled_max_ms` = 14.539 ms

#### Parts scanned on four threads, 16 parts

The parallel parts search splits the parts into four consecutive groups when the chosen bucket has at least 32,768 members,
matching the whole index's `PARALLEL_SCAN_FROM` threshold;
single-character queries keep the sequential cache path.
A cold `k` on fresh indexes had median 11.194 ms on the whole control and 20.390 ms on the 16 parts.
With the parts scanned on four threads,
the multi-character searches with a large bucket are close to the whole index:
`ka` median 7.995 ms against 6.314 ms control,
ratio median 1.246 (range 0.648 to 1.648),
paired difference median 1.098 ms;
`kal` difference median 0.360 ms and `Beltekli` 0.370 ms.
The warm single-character cache merge still costs 3.231 ms against 1.664 ms,
and a no-match query costs 0.293 ms against 0.035 ms:

- `parts16_k_control_median_ms` = 1.664 ms
- `parts16_k_median_ms` = 3.231 ms
- `parts16_k_ratio_median` = 2.132
- `parts16_k_ratio_min` = 1.226
- `parts16_k_ratio_max` = 4.104
- `parts16_k_diff_median_ms` = 1.544 ms
- `parts16_ka_control_median_ms` = 6.314 ms
- `parts16_ka_median_ms` = 7.995 ms
- `parts16_ka_ratio_median` = 1.246
- `parts16_ka_ratio_min` = 0.648
- `parts16_ka_ratio_max` = 1.648
- `parts16_ka_diff_median_ms` = 1.098 ms
- `parts16_kal_control_median_ms` = 5.243 ms
- `parts16_kal_median_ms` = 5.609 ms
- `parts16_kal_ratio_median` = 1.073
- `parts16_kal_ratio_min` = 0.655
- `parts16_kal_ratio_max` = 3.412
- `parts16_kal_diff_median_ms` = 0.360 ms
- `parts16_eight_control_median_ms` = 6.092 ms
- `parts16_eight_median_ms` = 6.954 ms
- `parts16_eight_ratio_median` = 1.073
- `parts16_eight_ratio_min` = 0.321
- `parts16_eight_ratio_max` = 1.386
- `parts16_eight_diff_median_ms` = 0.370 ms
- `parts16_no_match_control_median_ms` = 0.035 ms
- `parts16_no_match_median_ms` = 0.293 ms
- `parts16_no_match_ratio_median` = 7.730
- `parts16_no_match_ratio_min` = 2.710
- `parts16_no_match_ratio_max` = 23.056
- `parts16_no_match_diff_median_ms` = 0.241 ms
- `whole_for_parts16_cold_k_median_ms` = 11.194 ms
- `parts16_cold_k_median_ms` = 20.390 ms

#### Parts at the desktop feed batch size, 10,000 names and 100 parts

The same names in 10,000-name parts give 100 parts.
Cold `k` had median 14.208 ms on a fresh whole control and 42.290 ms on 100 parts.
With four-thread part scanning the multi-character differences stay small (`ka` median 8.320 ms against 6.573 ms control,
difference median 1.449 ms;
`kal` 0.565 ms;
`Beltekli` 0.270 ms),
while the warm single-character merge costs 3.781 ms against 1.475 ms:

- `parts100_k_control_median_ms` = 1.475 ms
- `parts100_k_median_ms` = 3.781 ms
- `parts100_k_ratio_median` = 2.477
- `parts100_k_ratio_min` = 1.984
- `parts100_k_ratio_max` = 5.550
- `parts100_k_diff_median_ms` = 2.255 ms
- `parts100_ka_control_median_ms` = 6.573 ms
- `parts100_ka_median_ms` = 8.320 ms
- `parts100_ka_ratio_median` = 1.218
- `parts100_ka_ratio_min` = 0.574
- `parts100_ka_ratio_max` = 2.074
- `parts100_ka_diff_median_ms` = 1.449 ms
- `parts100_kal_control_median_ms` = 4.852 ms
- `parts100_kal_median_ms` = 5.874 ms
- `parts100_kal_ratio_median` = 1.118
- `parts100_kal_ratio_min` = 1.044
- `parts100_kal_ratio_max` = 1.317
- `parts100_kal_diff_median_ms` = 0.565 ms
- `parts100_eight_control_median_ms` = 6.239 ms
- `parts100_eight_median_ms` = 6.388 ms
- `parts100_eight_ratio_median` = 1.049
- `parts100_eight_ratio_min` = 0.458
- `parts100_eight_ratio_max` = 1.639
- `parts100_eight_diff_median_ms` = 0.270 ms
- `parts100_no_match_control_median_ms` = 0.048 ms
- `parts100_no_match_median_ms` = 0.358 ms
- `parts100_no_match_ratio_median` = 5.398
- `parts100_no_match_ratio_min` = 2.169
- `parts100_no_match_ratio_max` = 33.167
- `parts100_no_match_diff_median_ms` = 0.303 ms
- `whole_for_parts100_cold_k_median_ms` = 14.208 ms
- `parts100_cold_k_median_ms` = 42.290 ms

#### Merging parts into one whole index

The merge rebuilt a whole `SearchIndex` from the parts' stored display paths in 65,536-name chunks through `prepare_batch` and `append` while the parts stayed alive;
it repeated 3 times per run,
so its 9 samples include preparation.
It costs 623.428 ms median for 16 parts (range 469.028 ms to 681.208 ms) and 492.510 ms median for 100 parts (range 465.170 ms to 646.885 ms).
While both exist the 16 parts hold 155,243,541 bytes and the merged whole holds 161,843,413 bytes,
317,086,954 bytes together;
the 100 parts hold 157,094,037 bytes and the merged whole holds 161,843,413 bytes,
318,937,450 bytes together.
After the merge the search matches the whole-index control within the paired spread:

- `merged16_cold_k_median_ms` = 10.597 ms
- `merged100_cold_k_median_ms` = 12.847 ms
- `merge16_time_min_ms` = 469.028 ms
- `merge16_time_median_ms` = 623.428 ms
- `merge16_time_max_ms` = 681.208 ms
- `merge100_time_min_ms` = 465.170 ms
- `merge100_time_median_ms` = 492.510 ms
- `merge100_time_max_ms` = 646.885 ms
- `merge16_parts_count` = 16
- `merge16_parts_heap_bytes` = 155243541 bytes
- `merge16_merged_heap_bytes` = 161843413 bytes
- `merge16_both_heap_bytes` = 317086954 bytes
- `merge100_parts_count` = 100
- `merge100_parts_heap_bytes` = 157094037 bytes
- `merge100_merged_heap_bytes` = 161843413 bytes
- `merge100_both_heap_bytes` = 318937450 bytes
- `merged16_k_control_median_ms` = 1.520 ms
- `merged16_k_median_ms` = 1.331 ms
- `merged16_k_ratio_median` = 1.006
- `merged16_ka_control_median_ms` = 6.728 ms
- `merged16_ka_median_ms` = 6.777 ms
- `merged16_ka_ratio_median` = 1.008
- `merged16_kal_control_median_ms` = 5.770 ms
- `merged16_kal_median_ms` = 5.486 ms
- `merged16_kal_ratio_median` = 1.072
- `merged16_eight_control_median_ms` = 6.259 ms
- `merged16_eight_median_ms` = 6.326 ms
- `merged16_eight_ratio_median` = 0.973
- `merged16_no_match_control_median_ms` = 0.023 ms
- `merged16_no_match_median_ms` = 0.026 ms
- `merged16_no_match_ratio_median` = 1.039
- `merged100_k_control_median_ms` = 1.122 ms
- `merged100_k_median_ms` = 1.132 ms
- `merged100_k_ratio_median` = 1.005
- `merged100_ka_control_median_ms` = 6.281 ms
- `merged100_ka_median_ms` = 6.498 ms
- `merged100_ka_ratio_median` = 1.047

#### Single owner thread message round trip in process

The owner thread held the whole index and answered a `Search` message carrying a reply channel;
the caller sent the query string and waited for the reply,
and the owner measured its own search compute on the same call.
Direct calls ran on the same index immediately before the move,
and direct calls ran again after it returned.
The owner's compute and the caller's round trip differ by 0.005 ms to 0.013 ms at the median for the queries,
and round trip over owner compute has median 1.002 to 1.012 for the matching queries;
the no-match query's 0.006 ms overhead is 20 percent of its 0.030 ms compute.
Over all 75 in-process calls the overhead had median 0.013 ms,
minimum 0.005 ms and maximum 3.346 ms under host preemption:

- `owner_direct_cold_k_median_ms` = 10.041 ms
- `owner_remote_cold_k_median_ms` = 10.866 ms
- `owner_remote_compute_cold_k_median_ms` = 10.848 ms
- `owner_direct_before_k_median_ms` = 1.218 ms
- `owner_remote_k_roundtrip_median_ms` = 1.005 ms
- `owner_k_compute_median_ms` = 0.976 ms
- `owner_k_overhead_median_ms` = 0.014 ms
- `owner_direct_before_ka_median_ms` = 6.283 ms
- `owner_remote_ka_roundtrip_median_ms` = 6.154 ms
- `owner_ka_compute_median_ms` = 6.137 ms
- `owner_ka_overhead_median_ms` = 0.017 ms
- `owner_direct_before_kal_median_ms` = 5.673 ms
- `owner_remote_kal_roundtrip_median_ms` = 6.547 ms
- `owner_kal_compute_median_ms` = 6.278 ms
- `owner_kal_overhead_median_ms` = 0.014 ms
- `owner_direct_before_eight_median_ms` = 5.907 ms
- `owner_remote_eight_roundtrip_median_ms` = 5.756 ms
- `owner_eight_compute_median_ms` = 5.745 ms
- `owner_eight_overhead_median_ms` = 0.014 ms
- `owner_direct_before_no_match_median_ms` = 0.021 ms
- `owner_remote_no_match_roundtrip_median_ms` = 0.036 ms
- `owner_no_match_compute_median_ms` = 0.030 ms
- `owner_no_match_overhead_median_ms` = 0.006 ms
- `owner_overhead_median_ms` = 0.013 ms

### What could not be measured

- The UniFFI JNI crossing,
  Kotlin thread dispatch and the actor's message hop through UniFFI were not measured;
  the new in-process owner round trip measures the Rust message and reply only.
  No Android device,
  emulator or Kotlin host harness was used.
  The prototype results give the JNI boundary cost separately.
- The parallel parts arm scans parts on four threads only for bucket scans at the whole index's 32,768 threshold;
  its single-character cache path stays sequential across parts,
  so its cold and warm single-character costs still include the per-part cache and merge.
- Warm-up on 16 parts and the atomically swapped cache snapshots of parts and whole-copy were not measured separately;
  the warm step was measured on the whole index.
- The merge time was measured by rebuilding one whole index from the parts' stored display paths through `prepare_batch` and `append` while the parts stayed alive;
  a direct arena and bucket merge could be cheaper,
  and the single-character cache is not copied.
- `replace_paths` in the immutable shapes,
  the cumulative copy cost of a full 16-batch load in the whole-copy shape,
  and peak allocator memory during a copy were not measured;
  the merge memory is the measured `heap_bytes` sum while both exist.
- The batch preparation cost (`prepare_batch`,
  normalisation and sorting) was outside the push timing,
  except inside the merge time.
- These are host numbers on a shared two-CPU machine under other rounds' load;
  the new arms interleave a control run in every repeat and report the paired ratio,
  and ART and a phone's memory limit were unavailable.

## Cost at the real library's size

The owner's real library path list used by
[the triple-buckets record](music-player-shared-search-on-uniffis-jni-backend/triple-buckets-on-the-real-library-2026-12-20.md)
has 4,114 paths.
That record measured the outside prototype's pairs arm:
append of the whole list had median 2.5 ms (range 2.5 ms to 2.8 ms),
the index held 1,191,764 bytes,
and its queries took 0.007 ms to 0.524 ms.
At 4,114 paths the whole library is one 65,536-name batch and one 10,000-name batch,
and one part in the parts shape:

- `real_library_paths` = 4114
- `real_library_append_min_ms` = 2.5 ms
- `real_library_append_median_ms` = 2.5 ms
- `real_library_append_max_ms` = 2.8 ms
- `real_library_index_bytes` = 1191764 bytes
- `real_library_query_min_ms` = 0.007 ms
- `real_library_query_max_ms` = 0.524 ms

That size is one batch and one part for both batch sizes,
so the parts shape has no split,
no parallel scan and no merge to pay;
its search is the whole-index search.
The whole-copy shape copies 1,191,764 bytes rather than 161,843,413 bytes per append.
Each one-owner shape waits behind at most one append of the whole list,
whose prototype append was 2.5 ms median and includes preparation and push,
or behind one warm-up step whose cost at this size was not measured;
the in-process message round trip overhead was 0.013 ms median at one million tracks.
Today's lock shape adds its `append_order` and `TopCache` mutexes and can hold a search behind that one append's write lock when the two overlap.
The million-track figures above are a choice about scale,
not the owner's library's size;
the ranking below weighs both.

## Ranking

The ranking is this round's.
It orders the shapes by how well each serves a person searching while a library loads,
not by build effort.
Build effort is a cost stated beside each shape and is not a ranking reason.
At the owner's real library of about 4,100 tracks all shapes are much closer:
one batch and one part means the parts shape has no split or merge,
search times in the triple-buckets record are 0.007 ms to 0.524 ms,
and the one-owner wait behind one whole-list append is the record's 2.5 ms median append only when it overlaps.
The million-track figures are a choice about scale;
the ranking weighs both sizes and says so where a pair differs.

1.  Immutable parts swapped atomically with `arc-swap`.
2.  Whole index copied and swapped atomically.
3.  Read-write lock baseline (today).
4.  Single crate thread owns the index.
5.  Object bound to its creating thread.

Reasons between adjacent pairs:

1.  Parts over whole-index copy:
    both make a search never wait for a writer,
    and with four-thread part scanning parts adds 1.098 ms median to `ka` (7.995 ms against 6.314 ms),
    0.360 ms to `kal`,
    0.370 ms to `Beltekli` and 1.544 ms to warm `k` at 16 parts,
    or 1.449 ms to `ka` at 100 parts,
    while avoiding the 50.159 ms whole-index copy and its double memory on every append;
    merging parts holds 317,086,954 bytes together and takes 623.428 ms only when they are merged at the end,
    and at 4,114 paths the library is one part with no split,
    merge or extra search.
    Whole-copy keeps zero search addition but pays 57.146 ms per append at one million tracks and double memory.
2.  Whole-index copy over the read-write lock baseline:
    whole-index copy removes the measured search wait behind a write hold
    (2.957 ms median,
    4.771 ms max direct overlap,
    up to 24.090 ms in the scan) and keeps today's whole-index search speed,
    at the cost of 57.146 ms per append at one million tracks and double memory;
    at 4,114 paths the copy is 1,191,764 bytes rather than 161,843,413 bytes,
    while the baseline keeps its `RwLock`,
    writer mutex and cache mutex.
3.  Read-write lock baseline over the crate-owner thread:
    the baseline lets warm-up and search run together and lets most searches slip ahead of a polling writer
    (median read wait 0.000 ms in the scan),
    while the crate-owner serialises search behind any running push or warm-up step
    (up to 6.899 ms for a push and 11.798 ms for a warm step);
    the owner's measured 0.013 ms median round trip is not what separates them,
    and the baseline's three locks remain its cost.
4.  Single crate thread owns the index over the thread-bound object:
    both serialise search behind the running push or warm-up step,
    and the in-process round trip over owner compute has median 1.002 to 1.012 for the matching queries
    with 0.013 ms median overhead,
    so the extra crate thread and reply hop no longer support putting the thread-bound object above it;
    the crate owner accepts calls from any thread and orders and prioritises them in one queue,
    while the thread-bound object refuses any caller that is not its creating thread and requires every app to marshal onto it.

## What this leaves open

- The owner has not chosen a shape and has not said whether step 2 starts from one of them.
- Whether the desktop's service also drops its read-write lock is a separate question for the owner;
  the sections above state what each shape would need there.
- The parts shape needs a cache publishing rule,
  a part-count cap or merge rule,
  and a `replace_paths` strategy if chosen.
- The actor and thread-bound shapes need a search priority rule for queued appends and warm-up steps.
- A phone measurement on the Pixel 6 is still unavailable;
  step 8 of the plan still waits for the device.

## What a second reader found (gate review of 2026-12-20T11:27:30-05:00)

A reviewer from another model vendor than this proposal's author read it against the measuring programs,
their logs and the code,
before the shapes went to the owner.
The session that asked for the review accepted these findings.
Where one contradicts a section of this proposal,
the finding holds.

- Writers.
  In every shape two callers' appends can interleave batch by batch,
  because a caller's append of many batches is not one step.
  The planned `append(expected_generation, paths)` names no start position,
  so an interleaving would shift every track's position in the library with no error.
  An append that says how many tracks it expects to find,
  and is refused on another count,
  closes that.
- The first keystroke.
  The measured parts arm filled each part's one-character cache behind that cache's mutex,
  which the parts shape as proposed forbids.
  The one-character figures therefore understate what parts cost,
  until a part carries its one-character answers when it is published;
  no run measured that.
  As measured,
  a warm `k` took 3.231 ms against 1.664 ms at 16 parts and 3.781 ms against 1.475 ms at 100 parts.
  A cold `k` took 13.9,
  23.8 and 20.4 ms in the three runs at 16 parts,
  against 10.2,
  11.2 and 11.6 ms on the whole index;
  at 100 parts it took 31.4,
  42.3 and 46.5 ms against 11.1,
  18.0 and 14.2 ms.
- Searches of two characters and more.
  The control that compared a merged index with a whole one moved `kal` by +0.355 ms and by -0.879 ms,
  so what parts added to `kal`,
  to `Beltekli` and to both at 100 parts is noise.
  The +1.098 ms on `ka` is marginal:
  12 of 15 pairs were positive,
  and the pairs ranged from -10.6 ms to +3.9 ms.
- The owner thread.
  Its arm never ran with a writer.
  The waits this proposal gives for it are the durations of a push and of a warm-up step,
  each measured alone.
- Today's lock.
  Its median read wait of 0.000 ms is bought by a writer that waited 55.281 ms at the median.
  In that arm 44 of 429 searches computed for over 25 ms with no lock wait,
  and the cause is not established,
  so a stall of that size is one no shape here is shown to remove.
  The third reason of the ranking sets the lock's median against the owner thread's largest figures,
  and does not follow from the logs.
- Equal results.
  Neither measuring program asserts that a search over parts returns what a search over the whole index returns.
  The parts path is a second implementation of ranking and of the folder merge,
  which tests would have to keep equal to the first.
- The thread-bound object.
  The generated Kotlin frees an object from its cleaner thread,
  and that thread cannot free an index held in another thread's own storage.
- Memory.
  The measured parts held less than the whole index
  (155,243,541 and 157,094,037 bytes against 161,843,413),
  not more.
  The copy figure is sixteen appends into an index reserved at its final size.
- Shapes not considered here.
  One writer thread that publishes snapshots,
  which would settle writer order,
  merging and the cache for the parts shape.
  Parts merged by size tier,
  which keeps their count small.
  A part that carries its one-character answers when published.
