# Shared Search parts: one-character answers and merging, measured for the owner

## Status

Unapproved and non-final.
This round measured the two open rules of the parts shape and wrote this record for the owner to decide from.
The round changed no file of `package/music-player/search-core`.
The prototype lives in [the evidence folder](music-player-shared-search-parts-one-character-answers-and-merging-evidence/README.md) and compiles the crate's own source files by relative path.
The ranking is this round's;
the owner decides.
Done and checked by the round:
the measuring program built and its raw logs are kept,
every timed answer is asserted equal to the whole index's,
the repository linter reported no finding on the changed files,
and the figure script checked the record against the raw logs.
Open:
the owner's choice,
a phone measurement,
and app integration.

## What this round measured

The owner chose immutable parts on 2026-12-20 and left open how a one-character answer is held without a cache mutex,
how parts are merged and bounded,
and what these costs are at the owner's library size,
as recorded in [the owner answers](../decision/owner-answers-of-2026-12-20-the-shared-search-indexs-shape-the-desktop-and-triple-buckets.md).
The parts shape on `main` is `SearchIndexParts` in `package/music-player/search-core/src/search_index_parts.rs`.
As built,
a one-character search recomputes its answer over every part on every call.
The whole index control is the crate's `SearchIndex`,
which keeps its one-character cache behind `TopCache` and its `Mutex`.
The measurements use generated names only:
1,000,000 names from the desktop scale generator for the scale runs,
and 4,100 generated names for the owner's library size.

The measuring program is a standalone crate in the evidence folder.
It mirrors the crate's module tree with `#[path]` entries pointing at the repository's own `search-core` files,
and adds prototype holders beside them.
No prototype file uses a mutex,
a read-write lock or a lock file;
the atomic cache and snapshot use `arc-swap` compare-and-swap or store,
and the race test uses thread spawns.
The whole-index control keeps the crate's existing `TopCache` `Mutex`.

Each run ran in its own `systemd-run --user --scope --slice=agent-work.slice` with `CPUQuota=400%`,
`TasksMax=1024`,
`IOWeight=1`,
and `MemoryMax` equal to `MemorySwapMax`
(5G for the million-name modes,
2G for the owner-size mode),
with a runtime bound.
Every mode ran three outer runs.
Inside each run,
an arm and the whole-index control ran in alternating order,
five repeats per query for repeated searches,
three repeats for cold,
append and after-append pairs,
and one paired sample per run for the warm-up total.
A control spread is the maximum minus the minimum of the control samples in the same comparison;
a comparison clears the spread when the absolute paired difference median is larger than that spread.
The host was shared with other work,
so absolute times are context and the paired differences and ratios are the comparison.
The raw logs are `onechar-run-1.txt` to `onechar-run-3.txt`,
`merge-run-1.txt` to `merge-run-3.txt`,
and `small-run-1.txt` to `small-run-3.txt` in the evidence folder.

Every timed call returned a `SearchState` that the program asserted equal to the whole index's answer.
For the million-name runs the equality queries were `k`,
`a`,
`c`,
`m`,
`z`,
`ka`,
`kal`,
`Beltekli`,
`qzxjvk` and `Salindyr`;
for the owner-size run they were `k`,
`a`,
`c`,
`ka`,
`kal`,
`Venkaqui`,
`qzxjvk` and `Salindyr`.
`Beltekli` and `Venkaqui` are drawn from the generated names as the scale test draws its eight-character query,
and `Salindyr` is a folder name from the generated names.
The equality checks passed for every arm,
part count and run.

## One-character answers

### How each choice works

#### Part-carried answers

Each part computes the best answer for every first character in its batch before the part is swapped into the snapshot.
The part stores,
per first character,
the number of matching tracks and at most the best 500 local ranked tracks.
A one-character search reads each part's stored best list,
shifts its track numbers to library positions,
and selects the global best 500 tracks together with the folder matches.
Per-part best 500 is enough for the global best 500;
any candidate beyond a part's best 500 has 500 candidates from that part ahead of it.
Every part stays immutable and no search writes shared state.
For the crate this keeps a per-part answer map built by `append` and folded by a merge,
and the part storage and query path gain the answer layout.
It gives up a slower append and more part memory:
every new part ranks every first character it holds before publishing,
and each part holds its own best list per character.
At the owner's size the answer map is 166,076 bytes beside the 602,404-byte single-part snapshot.

#### Cache beside the snapshot, published by search

A cache of answers sits beside the snapshot in `SearchCache`,
an `ArcSwap<CacheMap>` holding per-character entries.
An entry stores the answer's lineage,
the number of leading parts it covers,
the matched track count,
and the global best 500 tracks.
A search reads the map without a lock;
on a miss it computes the answer off to the side and publishes it by compare-and-swap,
cloning the small map and inserting its entry.
When two searches race on the same empty cache,
both may compute and one compare-and-swap wins;
the losing search reads the winner's entry or returns its equal answer.
For append the prototype measured two subcases.
In the carried subcase an entry stays valid for its covered leading parts,
so a search after an append ranks only the new part and merges it into the covered answer,
like the whole index's `TopEntry` through count.
In the cleared subcase an append publishes an empty cache,
so the next first keystroke recomputes the answer over every part.
On `main`,
`SearchIndex::append` does not clear the whole index's `TopCache`;
the cache merges the appended tracks while `TopEntry`'s `through` count lags,
and only `apply_replacement` installs a fresh `TopCache` at `src/search_index.rs` line 534.
For the crate this keeps the cache map and entry types,
lineage and covered-part bookkeeping,
and a publish path shared by search and warm-up.
It gives up the first keystroke before any entry exists (it stays as slow as the uncached computation),
requires entries to be invalidated on a merge lineage change,
and in the cleared subcase loses every entry on each append.

#### Background warm-up filling the cache

The app's warmer fills the same atomic cache after the library is quiet,
taking the largest stale first character,
and warming it as the desktop's `search_results::warm_characters` and `SearchIndex::warm` do.
A warming step computes the answer for one character without building result rows,
and publishes the entry through the same compare-and-swap as a search.
The measurement warmed all 37 first characters present in the generated library
after the library was built and again after an added part.
For the crate this keeps the warming path working over parts,
including the delta over parts added since an entry was published.
It gives up a background thread's time after each load or append,
and leaves the first keystroke cold until the warmer reaches its character.

### First keystroke at one, sixteen and hundred parts

The parts were equal contiguous splits of the generated names:
one part of 1,000,000 names,
16 parts of 62,500 names,
and 100 parts of 10,000 names.
The whole-index cold control medians were 9.418 ms at one part,
9.503 ms at 16 parts,
and 9.862 ms at 100 parts;
the controls differ only by host variation because the whole index is the same.
The uncached parts arm,
which is today's behaviour,
repeated at 10.376 ms,
9.843 ms and 10.956 ms,
its differences from the whole index clearing the control spread at every part count.

Part-carried answers had cold first-keystroke medians of 1.027 ms,
1.765 ms and 2.002 ms at 1,
16 and 100 parts.
Their paired differences from the whole cold control were -8.391 ms,
-7.798 ms and -7.634 ms,
clearing the control spread at every part count,
with all three pairs faster at every part count.
Because the answer is computed at publish time,
cold and repeated calls have the same cost:
repeated medians were 0.919 ms,
1.695 ms and 2.230 ms against whole control medians of 0.907 ms,
0.949 ms and 1.137 ms.
The repeated median difference was +0.016 ms at one part (does not clear the spread),
+0.691 ms at 16 parts (clears the 0.195 ms spread,
15 of 15 pairs positive),
and +0.923 ms at 100 parts (does not clear the pooled 5.333 ms spread because of one outlier,
15 of 15 pairs positive).

The search-published cache was cold with no entry in the same way as the uncached arm.
Its carried cache cold medians were 10.984 ms,
10.696 ms and 9.079 ms at 1,
16 and 100 parts,
against whole cold controls of 9.418 ms,
9.503 ms and 9.862 ms;
the paired differences were +1.566 ms (clears the 1.054 ms spread,
2 of 3 positive),
+1.518 ms (clears the 0.819 ms spread,
2 of 3 positive) and +0.029 ms (does not clear the spread).
The cleared cache had cold medians of 9.629 ms,
10.144 ms and 9.247 ms,
none clearing the control spread.
Once filled,
the cache repeated medians were 0.931 ms,
0.928 ms and 0.908 ms for the carried subcase
and 0.936 ms,
0.926 ms and 0.923 ms for the cleared subcase,
with differences of -0.001 to +0.044 ms from the whole control and none clearing the spread.
The cold first keystroke is therefore not lowered by the cache alone;
the repeated keystroke matches the whole index's cached answer.

The warm-up choice had cold medians before warming of 9.364 ms,
10.275 ms and 10.642 ms,
the same as the cache,
with differences -0.039 ms (no clear),
+1.092 ms (clears the 0.819 ms spread,
3 of 3 positive) and +0.942 ms (does not clear the 1.069 ms spread,
2 of 3 positive).
After the cache was warmed from empty,
the first keystroke medians were 1.117 ms,
1.009 ms and 1.230 ms against whole control medians of 1.208 ms,
0.983 ms and 1.049 ms;
the differences were -0.091 ms,
+0.032 ms and +0.103 ms,
none clearing the control spread (the 100-part paired range was 0.086 ms to 0.407 ms,
3 of 3 positive).
Repeated warm-up medians were 0.886 ms,
0.943 ms and 0.909 ms,
with differences +0.014 ms,
-0.008 ms and +0.040 ms,
none clearing the spread.
Warming cost 37 steps:
the total median over runs was 213.406 ms,
212.836 ms and 221.569 ms at 1,
16 and 100 parts,
with a median step of 4.948 ms,
5.248 ms and 5.417 ms.
Warming every character on a fresh whole index took 203.420 ms,
207.014 ms and 202.494 ms in the paired samples;
the differences were +9.986 ms,
+0.760 ms and +19.075 ms,
none clearing the control spread (32.772 ms,
11.666 ms and 20.102 ms).

### What an addition costs and memory

The appended batch held 10,000 extra generated names.
Appending one part to the baseline took 0.577 ms,
0.611 ms and 0.520 ms median at 1,
16 and 100 parts.
A part-carried append took 8.926 ms,
9.479 ms and 8.285 ms,
a paired difference of +8.423 ms,
+8.751 ms and +7.765 ms,
clearing the control spread at every part count with 9 of 9 pairs positive.
The cache subcases and warm-up appended in 0.348 ms to 0.414 ms,
with differences from -0.286 ms to -0.125 ms that do not clear the control spread,
except the warm-up arm at one part (-0.125 ms against a 0.103 ms spread,
0 of 9 positive);
that arm runs the same code as the carried cache,
so the small negative difference is order noise.
The whole index control after the same append is a different index and is not the parts baseline.

The added part’s effect on the next first keystroke was measured by warming the cache at the old part count,
appending the extra part,
and timing `k`.
The uncached arm took 9.531 ms,
11.107 ms and 10.056 ms,
differences +8.454 ms,
+9.984 ms and +8.431 ms,
all clearing the control spread with 9 of 9 positive.
The cleared cache took 9.732 ms,
11.683 ms and 9.546 ms,
differences +8.657 ms,
+10.170 ms and +8.615 ms,
all clearing the control spread with 9 of 9 positive.
The carried cache took 1.149 ms,
1.337 ms and 1.280 ms,
differences +0.061 ms,
+0.177 ms and +0.147 ms,
none clearing the control spread.
The part-carried arm took 0.996 ms,
1.728 ms and 1.972 ms,
differences -0.019 ms,
+0.680 ms and +0.930 ms;
the 100-part difference clears its 0.736 ms spread with 9 of 9 positive,
and the 16-part difference does not clear its 1.934 ms spread (9 of 9 positive).
Warm-up after the append took a median of 7.017 ms,
8.543 ms and 9.858 ms over all 37 characters,
and its next `k` hit took 1.017 ms,
1.019 ms and 1.153 ms,
differences -0.106 ms,
-0.132 ms and -0.055 ms,
none clearing the spread.

Memory,
excluding the shared names vector,
is the prototype's heap estimate at each part count:
the parts snapshot without answers held 132,712,914 bytes at one part,
133,064,639 bytes at 16 parts and 139,150,856 bytes at 100 parts;
the whole-index control's `heap_bytes` reported 161,849,508 bytes.
Part-carried snapshots held 132,936,986,
136,649,791 and 160,303,564 bytes,
adding 224,072,
3,585,152 and 21,152,708 bytes of answers.
At 100 parts the part-carried snapshot is still 1,545,944 bytes smaller than the whole index;
its memory over the plain parts snapshot is the cost,
not memory over the whole index.
The cache held 6,087 bytes with one character answer and 224,504 bytes for all 37 characters at every part count,
so the 100-part snapshot with a full cache is 139,375,360 bytes,
which is 22,474,148 bytes smaller than the whole index.

### Equality and the publish race

Every arm’s answer for every equality query was asserted equal to the whole-index answer at each part count and run.
For the one-character modes the equality groups cover 3 part counts and 3 runs for each of the six arms,
and every `ok` line in the raw logs is true.
The sequential race test computed the same character twice into two entries and published both into one empty cache:
the first publish won and the second lost in each run.
The threaded race test ran two barrier-started searches on a fresh cache three times per run:
all 9 trials recorded 2 computes,
1 publish win and 1 publish loss,
and both searches returned the whole index's answer.
No lock was added:
the cache uses `ArcSwap` compare-and-swap only.

### At the owner's library size

At 4,100 generated names in one part,
the whole index used 674,929 bytes and the plain parts snapshot used 602,404 bytes.
The part-carried snapshot used 768,480 bytes,
adding 166,076 bytes of answers and exceeding the whole index by 93,551 bytes.
The cache held 6,087 bytes for one character and 166,508 bytes for all 37 characters;
the snapshot with a full cache exceeds the whole index by 93,983 bytes.
At this size one cold search already takes about 1.5 ms to 2.0 ms,
because result row building dominates and one part needs no cross-part scan.
Cold `k` medians were 2.006 ms on the whole control and 1.553 ms to 1.823 ms on the arms,
none clearing the 0.541 ms control spread.
Repeated `k` medians were 1.438 ms to 1.659 ms and differed by -0.013 ms to +0.043 ms,
none clearing the spread.
The warm-filled first `k` took 1.803 ms against 1.572 ms,
a difference of +0.083 ms that does not clear the 0.325 ms spread.
Warming all 37 characters took 6.524 ms median (median step 0.160 ms),
against 5.651 ms on the whole control,
a difference of +0.260 ms that does not clear the spread.
Appending a second 4,100-name part after preparation took 0.157 ms on the baseline parts
and 5.732 ms when the part carried its answers,
a difference of +5.560 ms,
clearing the 0.075 ms spread with 9 of 9 pairs positive.
The whole index prepared append took 0.368 ms.
The cache subcases added 0.004 ms and 0.006 ms,
and warm-up added 0.000 ms,
none clearing the spread.
The next `k` after that second part differed by -0.021 ms to +0.152 ms from the whole control;
only the carried cache at +0.152 ms cleared its small 0.066 ms spread
(9 of 9 positive,
range 0.063 ms to 1.332 ms).
Warming the delta after that append took 6.998 ms median over all characters.
At owner size the choice is dominated by the 166,076-byte answer memory,
and the 5.7 ms per-part append cost of carried answers;
the search itself barely separates the choices.

### Ranking of one-character choices

1.  Part-carried answers.
2.  Background warm-up filling the search-published cache.
3.  The search-published cache alone,
    with carried entries;
    clearing on append is a worse subcase.

Reasons between adjacent pairs:

1.  Part-carried answers over background warm-up:
    part-carried answers lower the first keystroke unconditionally to 1.027 ms,
    1.765 ms and 2.002 ms at 1,
    16 and 100 parts against whole cold medians of 9.418 ms,
    9.503 ms and 9.862 ms,
    while warm-up leaves the first keystroke cold (9.364 ms,
    10.275 ms and 10.642 ms before warming) until its background fill of 213.406 ms to 221.569 ms runs,
    and only then matches the whole warm answer at 1.117 ms,
    1.009 ms and 1.230 ms;
    warm-up keeps every later search closer to the whole index (0.886 ms to 0.909 ms against 2.230 ms for part-carried at 100 parts)
    and uses only 224,504 bytes of cache against 21,152,708 extra answer bytes at 100 parts,
    but part-carried answers still sit 1,545,944 bytes under the whole index at 100 parts
    and remove the dependence on the background fill for the first keystroke.
2.  Warm-up filling the cache over the cache alone:
    both use the same 224,504-byte cache and add no measurable append cost,
    and both leave a cold first keystroke at about 9 ms to 10 ms;
    warm-up matters only for the first keystroke after it runs,
    where it gives 1.117 ms,
    1.009 ms and 1.230 ms (matching the whole warm answer) against the cold cache's unchanged 9.079 ms to 10.984 ms,
    at the cost of 213.406 ms to 221.569 ms of background work per fill.
    The carried cache is the better subcase after an append (1.280 ms at 100 parts against 9.546 ms when cleared).

## Merging parts

### How each choice works

#### Never merge

Each append adds one immutable part and the snapshot keeps every part.
Nothing else stays in the crate beyond the existing parts list.
The part count is unbounded:
a million names arrive as 16 Android-sized parts or 100 desktop-feed parts,
and further appends keep growing it.
Search merges candidates across every part;
the measured one-character cost is +1.018 ms at 100 parts and the longer queries add 6.709 ms to 7.161 ms.
Memory of the 100-part snapshot with part-carried answers is 160,303,564 bytes.

#### Merge everything into one part when a load ends

After the load,
the writer merges all contiguous parts into one part by copying the text arenas,
shifting and concatenating the bucket lists,
folding folder records in part order,
and combining the carried answers.
It builds the new snapshot off to the side and swaps the snapshot pointer atomically.
The old parts stay alive while the merge runs;
a search that loads the old snapshot still sees the complete pre-merge library,
and a search after the swap sees the complete merged library.
The prototype rebuilds the snapshot's merged folder table from its parts at every publish
and asserts that every folder has a slot and that the table equals the pre-merge table.
For the crate this keeps a merge routine,
snapshot replacement with a rebuilt folder table,
and a writer rule for when a merge runs.
It gives up bounding the part count during the load:
until the end merge runs the library still has 16 or 100 parts and searches pay the never-merge cost;
if appends continue after the merge,
the bound only holds until the list grows again.
At a million names the merge costs 52.525 ms to 71.348 ms,
and adds 136,046,699 to 159,357,292 bytes of peak live memory while old and new parts coexist.

#### Merge by size tier as parts arrive

The prototype used a fanout of four.
A new part enters the smallest tier;
when a tier holds four parts,
the writer merges them into one part in the next tier,
cascading upward while a tier stays full,
and publishes a complete snapshot after the new part and after each merge.
Tiers keep their library order from largest to smallest,
so all parts stay contiguous and every track keeps its library position.
With N batches,
each tier holds fewer than four parts and the number of tiers is bounded by the base-four logarithm of N,
so the live part count stays small:
at 100 batches it ended with 4 parts (640,000,
160,000,
160,000 and 40,000 tracks),
and at 4 or 16 batches it ended with 1 part.
For the crate this keeps a tier builder in the writer and the snapshot swap;
the folder table is rebuilt from the parts on each publish.
It gives up merge work during the load (32 merges and 279.256 ms total merge time at 100 batches,
5 merges and 121.802 ms at 16 parts),
a largest single merge of 42.431 ms and 85,787,024 bytes added peak at 640,000 tracks for 100 batches
(or 63.763 ms and 133,310,386 bytes added at 1,000,000 tracks for 16 parts),
and part count reduction does not reach zero addition while more than one part remains:
at 100 batches the final four parts still add 2.285 ms to 2.928 ms on longer queries.
Concurrent writers would need one writer or a compare-and-swap retry around this rule;
the prototype used one writer and no lock.

### Search time against the number of parts

Times are paired medians against the whole-index control at one million names.
A lower ratio means closer to the whole index;
`clears` says whether the paired difference median exceeds the control spread.

Never merge,
at 1,
4,
16 and 100 parts:

- `k` (one character):
  differences were +0.005 ms,
  +0.495 ms,
  +0.637 ms and +1.018 ms;
  only the 100-part difference does not clear the 1.684 ms pooled spread (it was positive in 15 of 15 pairs),
  while at 4 and 16 parts the control spread was also wider than the median.
- `ka` (two characters):
  differences were -0.263 ms,
  +1.043 ms,
  +5.928 ms and +7.161 ms;
  from 4 parts on all clear the control spread (the 4-part difference clears 0.990 ms with 15 of 15 positive).
- `kal` (three characters):
  differences were -0.095 ms,
  +0.137 ms,
  +8.144 ms and +7.252 ms;
  the 16-part and 100-part differences clear the control spread with 15 of 15 positive.
- `Beltekli` (longer query):
  differences were +0.186 ms,
  +0.518 ms,
  +6.658 ms and +6.709 ms;
  the 16-part and 100-part differences clear the spread with 15 of 15 positive.
- `qzxjvk` (no match) stayed within 0.008 ms of the control at every part count.

Merged everything into one part at load end:

- after the merge the snapshot has one part at every nominal part count,
  and all query differences were within -0.368 ms to +0.310 ms,
  none clearing the control spread;
  at 100 parts the differences were -0.030 ms for `k`,
  -0.153 ms for `ka`,
  -0.089 ms for `kal` and +0.125 ms for `Beltekli`.
- the merge time and peak memory of this arm are in the heading "Merge time and peak memory at a million names".

Merging by size tier as parts arrive:

- at 1,
  4 and 16 nominal batches the library ended as one part,
  and all differences were within -0.322 ms to +0.376 ms,
  none clearing the control spread.
- at 100 batches the library ended as 4 parts (640,000,
  160,000,
  160,000 and 40,000 tracks):
  `k` differed by +0.157 ms (does not clear the 0.320 ms spread,
  15 of 15 positive),
  `ka` by +2.515 ms (does not clear the 2.599 ms spread,
  15 of 15 positive),
  `kal` by +2.928 ms (clears the 2.513 ms spread,
  15 of 15 positive),
  `Beltekli` by +1.852 ms (does not clear the 2.185 ms spread,
  15 of 15 positive),
  and `Salindyr` by +2.285 ms (clears the 2.085 ms spread,
  15 of 15 positive).
- the one-character addition at 100 batches is +0.157 ms against never merge's +1.018 ms,
  and the longer-query additions are about 2 ms to 3 ms against never merge's 6.7 ms to 7.3 ms.

Another round makes searches of two characters and more scan the parts in parallel.
It landed on `origin/main` in this branch's merge commit after these raw logs were taken.
The two-character and longer figures in this section use the prototype's sequential scan across parts,
which the prototype keeps for its merging arms because the parts search is the prototype's own snapshot loop;
those absolute additions will move down for both never-merge and the remaining multi-part size-tier states when the prototype uses the parallel parts scan.
Merging still changes them because part count controls how many part scans are made and how the result merge is bounded.

### Merge time and peak memory at a million names

Never merge has no merge operation:
0 ms and 0 bytes added peak,
with the 100-part part-carried snapshot holding 160,303,564 bytes.

Merging everything into one part at load end:

- at 4 parts,
  58.924 ms total (38.873 ms storage,
  18.076 ms answers),
  peak added 133,310,386 bytes,
  live before 389,338,445 bytes and peak 522,648,831 bytes.
- at 16 parts,
  52.525 ms total (29.079 ms storage,
  20.470 ms answers),
  peak added 136,046,699 bytes,
  live before 392,298,477 bytes and peak 528,345,176 bytes.
- at 100 parts,
  71.348 ms total (34.372 ms storage,
  34.560 ms answers),
  peak added 159,357,292 bytes,
  live before 416,222,260 bytes and peak 575,579,552 bytes.
- at 1 part,
  the merge is a no-op with 0 ms and 0 bytes.

Merging by size tier as parts arrive,
over the whole load:

- at 1 batch,
  0 merges,
  load total 748.106 ms including preparation and publishing,
  load peak 751,651,976 bytes,
  final snapshot 132,936,986 bytes.
- at 4 batches,
  1 merge,
  53.114 ms total and 53.114 ms largest,
  largest merged part 1,000,000 tracks,
  maximum added peak 133,310,386 bytes,
  load total 723.929 ms,
  load peak 656,508,722 bytes,
  final snapshot 132,548,378 bytes.
- at 16 batches,
  5 merges,
  121.802 ms total merge time and 63.763 ms largest,
  largest merged part 1,000,000 tracks,
  maximum added peak 133,310,386 bytes,
  load total 867.365 ms,
  load peak 684,711,837 bytes,
  final snapshot 132,548,378 bytes.
- at 100 batches,
  32 merges,
  279.256 ms total merge time and 42.431 ms largest,
  largest merged part 640,000 tracks,
  maximum added peak 85,787,024 bytes,
  load total 1,676.192 ms,
  load peak 556,976,032 bytes,
  final snapshot 133,290,371 bytes.

The load totals include `prepare_batch`,
part construction,
snapshot publication and merges;
the merge totals and peaks are the merge work alone,
measured with the counting allocator.

### Folder table and what a search sees during a merge

The merged folder table stayed equal in every run:
all `FOLDERS` lines for merge-all and size-tier across 1,
4,
16 and 100 batches report 1,000 folders and equality with the pre-merge table,
and the equality queries include the folder name `Salindyr`.
Every merged part folds its child parts' folder records in library order,
with the nested-or-prefixed flag combined,
and the snapshot rebuilds the folder list and slot map from the parts before every publish.
The prototype asserts contiguity of part starts,
one slot per folder,
and each slot pointing at its record.

A background merge test searched while a merge ran in another thread.
For the size-tier merge of the four equal parts of the 4-batch case,
the search loop completed 22,
20 and 19 searches across the three runs,
saw only the pre-merge epoch `5` during the merge,
and after the swap saw epoch `6`;
every search answer equalled the whole index's answer.
The median mixed-query search during the merge was 4.958 ms,
5.033 ms and 4.909 ms,
and after the merge it was 1.455 ms median.
For the merge-all over 16 parts,
the loop completed 10 searches in each run,
saw only epoch `17` during the merge and epoch `18` after the swap,
and every answer equalled the whole index's.
The median mixed-query search during the merge was 14.447 ms,
12.045 ms and 12.147 ms,
and after the merge it was 1.455 ms median.
A search therefore sees one complete snapshot,
either the old part list or the new merged part list,
never a partly merged part or a missing folder table.

### At the owner's library size

At 4,100 generated names in one part,
all three merging choices are the same one-part state.
The part-carried snapshot holds 768,480 bytes and the whole index holds 674,929 bytes.
The merge-all call is a no-op:
0 ms and 0 bytes added peak.
The size-tier builder reports one live part and zero merges.
All search differences from the whole index were within -0.003 ms to +0.016 ms across the equality queries,
none clearing the control spread,
and every equality check passed.
Merging has no cost and no benefit at owner size until a second part is appended;
the first merge would need four parts under the size-tier rule.

### Ranking of merging choices

1.  Merging by size tier as parts arrive.
2.  Merging everything into one part when a load ends.
3.  Never merging.

Reasons between adjacent pairs:

1.  Size-tier over merge-all:
    both keep the post-merge search at the whole index's speed when the final part count is one,
    with all differences within 0.4 ms,
    but size-tier keeps the part count small during the load (4 parts at 100 batches against 100 parts until the end),
    so searches during the load stay much closer to the whole index:
    one-character +0.157 ms and longer +1.852 ms to +2.928 ms at 100 batches
    against never-merge's +1.018 ms and +6.709 ms to +7.252 ms,
    which merge-all still pays until its end merge completes).
    Its largest single merge added 85,787,024 bytes peak at 100 batches,
    against merge-all's 159,357,292 bytes at the same part count,
    at the cost of 279.256 ms of merge work spread over the load against 71.348 ms once at the end.
    Merge-all wins only the final single-part search at 100 batches,
    which is already within a few milliseconds.
2.  Merge-all over never merging:
    merge-all brings every query back to whole-index speed after its 52.525 ms to 71.348 ms end merge
    (all differences within 0.4 ms and none clearing the control spread),
    while never merging adds +1.018 ms on `k` and +6.709 ms to +7.252 ms on the longer queries at 100 parts,
    grows without bound,
    and leaves the 100-part search cost in place for the whole load.
    Never merging gives up that merge time and its 133,310,386 to 159,357,292 bytes peak,
    which is why it ranks last;
    at owner size all three are the same one-part state.

## What could not be measured and why

- No Android device,
  ART or phone memory limit was available.
  Memory figures are the crate-style `heap_bytes` estimate and the counting allocator's live and peak bytes;
  allocator overhead,
  page size and a phone's limits are not measured.
- No UniFFI or JNI crossing was exercised;
  the harness runs the Rust search and part code in process.
- The desktop and Android app warmers were not run.
  Warm-up was measured by calling the same warming rule in process,
  not inside a running app or with a user typing during the fill.
- The scale library uses generated names,
  not the owner's real path list.
  Owner size was approximated by 4,100 generated names in `build_library(41, 100)`.
- Size-tier merging was measured with one writer.
  Concurrent writers would need a compare-and-swap retry or one writer;
  that retry was not built or run.
  Merging was not combined with the cached one-character holder in one measurement;
  the merging runs used the part-carried answers baseline.
- The two-character and longer part scans were sequential across parts when the raw logs were written;
  the parallel-parts round landed on `origin/main` in this branch's merge commit afterwards and will change those absolute additions.
- The host was shared with other rounds,
  so some control spreads are inflated by outliers.
  Where a median difference was positive in every pair but smaller than the pooled spread,
  this record says it does not clear the spread and gives the pair count.

## Concurrency locks added or kept

None added.
The prototypes add no mutex,
read-write lock or lock file.
Part snapshots swap through `arc-swap` atomics;
the cache publishes through `arc-swap` compare-and-swap;
the race test uses thread spawns and joins;
the merge builds off to the side and swaps the snapshot pointer.
The whole-index control keeps the crate's existing `TopCache` `Mutex` and the crate's existing locks unchanged.
The size-tier rule expects one writer or a compare-and-swap retry around the snapshot,
not a mutex.

## Checked figures

`verify-figures.py` in the evidence folder recomputes every numeric token in this record from the raw logs,
and checks the equality,
folder,
race and merge-sees lines.
Its kept output is `verify-figures-output.txt`.

Named checks:

- `pair.onechar.p1.cold.part_carried.qk.arm_med_ms` = `1.027`
- `pair.onechar.p16.cold.part_carried.qk.arm_med_ms` = `1.765`
- `pair.onechar.p100.cold.part_carried.qk.arm_med_ms` = `2.002`
- `pair.onechar.p100.repeated.part_carried.qk.arm_med_ms` = `2.230`
- `pair.onechar.p100.cold.cache_carried.qk.arm_med_ms` = `9.079`
- `pair.onechar.p100.cold.warm_up.qk.arm_med_ms` = `10.642`
- `pair.onechar.p100.warm_filled.warm_filled.qk.arm_med_ms` = `1.230`
- `warmup.onechar.p100.total_med_ms` = `221.569`
- `warm_delta.onechar.p100.median_med_ms` = `9.858`
- `mem.onechar.p100.part_carried.snapshot` = `160303564`
- `mem.onechar.p100.search_cache.warmed_all` = `224504`
- `pair.onechar.p100.append.part_carried.qappend.diff_med_ms` = `7.765`
- `pair.onechar.p100.after_append_search.cache_cleared.qk.diff_med_ms` = `8.615`
- `pair.onechar.p100.after_append_search.cache_carried.qk.diff_med_ms` = `0.147`
- `pair.merge.p100.search.never.qka.diff_med_ms` = `7.161`
- `pair.merge.p100.search.never.qkal.diff_med_ms` = `7.252`
- `pair.merge.p100.search.merge_all.qka.diff_med_ms` = `-0.153`
- `pair.merge.p100.search.size_tier.qka.diff_med_ms` = `2.515`
- `merge.merge.p100.total_med_ms` = `71.348`
- `merge_stats.merge.p100.max_peak_added_bytes` = `85787024`
- `folders.merge.p100.all_equal` = `true`
- `equality.merge.never.all_ok` = `true`
- `pair.small.p1.append.part_carried.qappend.diff_med_ms` = `5.560`
- `mem.small.p1.part_carried.snapshot` = `768480`
- `warmup.small.p1.total_med_ms` = `6.524`
- `sees.merge_all.p16.after_med_ms` = `1.455`
- `sees.size_tier_merge.p4.after_med_ms` = `1.455`

## What a second reader found (gate review of 2026-12-20T13:07:34-05:00)

A reviewer from another model vendor than this record's author read it against the prototype,
its raw outputs and the crate,
before the two rules went to the owner.
The session that asked for the review accepted these findings.
Where one contradicts a section of this record,
the finding holds until the record is revised.

- The merging figures for searches of two characters and more measure a count of threads,
  not a count of parts.
  The prototype applied the size at which a scan uses threads to each part alone,
  so at 100 parts of 10,000 names it scanned on one thread,
  while the whole index scanned on four.
  No arm called `SearchIndexParts::search`.
  The crate now sums the work of all parts before it decides,
  and the round that built that reports no difference from the whole index beyond the control's spread,
  at 16 equal parts and at 100
  (its median ratios run from 0.972 to 1.059,
  where the control's own repeats run from 0.65 to 1.31);
  the session has not run that measurement itself.
  Every statement here that never merging adds about 7 ms to longer searches therefore falls.
- The crate's scan across parts gives each thread a run of whole parts,
  cut by the count of parts,
  and no thread splits a part.
  With parts of unequal size most of the work therefore lands on one thread:
  size tiers that end as 640,000,
  160,000,
  160,000 and 40,000 names,
  and equally a library replaced as one part and then appended to,
  which the crate builds today.
  Longer searches over such shapes may be slower than over equal parts or over the whole index;
  nobody has measured it,
  and it could turn the ranking of the merging rules over.
- What is left of the case for merging:
  under part-carried answers,
  a one-character search that is 0.5 to 1.0 ms slower and 3.6 to 21 MB of answers at 16 to 100 parts.
  Growth from many small appends was not measured;
  nothing went past 100 parts.
  At the size of the owner's library merging buys nothing.
- Merging by size tier is not shown to beat merging everything at the end.
  The figures given for "during the load" come from the snapshot after it,
  and nothing was timed while a load ran.
  The merges run inside the append,
  whose longest call was 98 to 122 ms,
  which this record leaves out.
  The smaller peak at 100 batches is where 100 falls in base four;
  at 16 batches the size-tier peak is 133.3 MB.
- Merging by size tier needs one writer.
  Its builder keeps its tiers to itself and publishes by storing,
  so another writer's append during a merge is lost,
  unless one thread does all the writing or a lock orders the writers.
  This record's statement that no lock is added leaves that out.
- The cache that searches publish into has a fault in the prototype:
  a search that read a snapshot older than the cache computes,
  is refused,
  and tries again without end.
  This record says the loser returns its own answer;
  the program does not.
  A search meeting an append or a merge was never run.
- Part-carried answers at the owner's size.
  With 4,100 names in one part,
  a search with no cache at all already equals the whole index,
  while part-carried answers add 166,076 bytes and make the append 5.73 ms where it was 0.157 ms.
  The ranking cites a million names only.
  Part-carried answers also follow the display paths for their order,
  so a path swap rebuilds every part's answers.
- "Under the whole index" is not a saving.
  The whole-index control reserves more than it uses,
  so the true cost of part-carried answers is the 21,152,708 bytes they add at 100 parts.
- A choice not considered or measured:
  one map of answers on the snapshot itself,
  made at each append from the new part's answers and the map before it,
  inside the same compare-and-swap that publishes the part.
  A one-character search and the memory it needs would then not depend on the number of parts,
  nothing would race to publish,
  and a merge would have no answers to fold.
- Smaller slips that change no choice:
  no difference on `k` without merging clears the spread;
  one comparison sets mixed queries during a merge against `k` after it;
  a cold difference near 1.5 ms is within what identical code shows;
  and the warm-up control already holds `k`.

Sound,
by the same reading:
every timed answer is asserted equal to the whole index's;
the figures for one-character searches,
appends,
warm-up,
memory,
merge time and peaks recompute from the raw outputs;
taking the best 500 of each part is valid;
and the refusal of another track count covers two appenders.

## What the runs on the crate measured (2026-12-20T13:53:49-05:00)

After the review,
Pi runs built and measured inside the crate,
through `SearchIndexParts` itself and not through a prototype.
Each asserted every timed answer equal to the whole index's.
Their raw outputs are in the evidence folder under `crate-runs/`.
The session that started them read their reports and copied those outputs;
it did not run the measurements itself.
The figures are from a million generated names unless a line says otherwise,
in a scope allowed four processors.

### A search of two characters and more, by the shape of the parts

- Before any change,
  one part of 990,000 names with one of 10,000 took 2.31 (`ka`),
  2.53 (`kal`) and 2.13 (`Beltekli`) times the whole index,
  and four parts falling by a factor of four took 1.61,
  1.67 and 1.90 times;
  each cleared the control's spread.
  The reviewer's reading of the code held.
- The crate now shares the candidates among its threads by their number,
  splitting a large part and grouping small ones;
  that change is on `main`.
- After it,
  those two shapes run from 0.92 to 1.07 times the whole index and none clears the spread.
  Sixteen equal parts run from 1.06 to 1.08,
  100 from 0.98 to 1.23,
  and 400 from 1.01 to 1.16.
  One figure clears the spread,
  `ka` at 100 parts by 0.5 ms over a spread of 0.3 ms,
  and it did not in the run before.
- So for such a search,
  never merging costs at most about a millisecond up to 400 equal parts,
  at the edge of what the spread lets the measurement show.

### One-character answers held on the snapshot

A candidate on the branch `feat/music-player-search-core-parts-hold-one-character-answers-on-the-snapshot`,
not merged,
because the owner has not chosen it.
Every write makes the map of answers for the snapshot it publishes:
an append from the new part's answers and the map before it,
a replacement and a swap of display paths from all the parts,
a clear as an empty map.
A search reads the map of the snapshot it loaded and ranks nothing.

- The first one-character search after a load:
  0.87 to 0.97 ms with 1,
  16,
  100 and 400 parts,
  where the whole index with a cold cache took 7.9 to 8.3 ms and the parts on `main` take 8.4 to 9.1 ms.
- A repeated one:
  0.78 to 0.83 ms,
  where the whole index with a warm cache took 0.72 to 0.77 ms.
- Memory:
  about 225 KB whatever the number of parts.
- Writers pay.
  An append of 10,000 names takes 11 to 17 ms where it took 0.3 ms.
  A whole load in such appends takes 1.7 to 2.0 s where it took 0.4 to 0.5 s.
  A replacement takes about 0.2 s longer (610 to 700 ms against 430 to 500 ms),
  and so does a swap of display paths (260 to 340 ms against 83 to 114 ms).
  No search waits for any of it.
- At 4,100 names in one part,
  the size of the library the player is used with today,
  a one-character search takes 1.3 ms with the answers,
  without them and on the whole index alike.
  The answers add 166 KB and about 5 ms to a replacement or a swap.
- The arm without answers is a wrapper of the test that publishes as the type does and skips the answers,
  not the code of `main` itself.
  Its swaps run somewhat under those the round that built the swap measured on `main` (102 to 106 ms).
  The differences reported here are three to forty-seven times the control,
  so none depends on that.
- The run found no better way to hold these answers without a lock.

At the sizes the apps append with,
from that candidate's second measurement,
as ranges over its two runs:

- An append costs several milliseconds more with the answers,
  whatever its size:
  4 to 8 ms for 128 names against 0.01 to 0.15 ms,
  and 10 to 16 ms for 5,000 names against 0.1 to 0.4 ms.
- So a load in appends of 128 names takes 107 to 129 ms against 2.3 to 2.9 ms for 4,100 names,
  3.1 to 3.4 s against 0.05 to 0.06 s for 100,000,
  and 35 to 53 s against 0.9 to 1.1 s for a million.
  In appends of 5,000 names a million take 2.5 to 3.1 s against 0.36 to 0.44 s.
  No search waits for any of it.
- After a million names in appends of 128,
  the first one-character search takes 1.3 ms with the answers and 15.6 ms without,
  where the whole index took 8.4 ms cold;
  a repeated one takes 0.9 ms against 15.3 ms.
- Nearly 8,000 parts of 128 names hold 179.9 MB for a million names,
  where parts of 5,000 names hold 140.7 MB and one part 132.7 MB;
  the answers add 225 KB to each.
  For 4,100 names,
  32 parts hold 898 KB where one part holds 599 KB.

### The desktop's Search service on the parts

The desktop app's Search service runs on `SearchIndexParts` on `main`.
Its read-write lock,
the mutex that ordered its writers and its warming thread are gone.
In its own measurement,
built with the test profile,
a one-character search during a feed took 16.4 ms at its third try where the old service took 4.8 ms,
because the parts hold no answers and the old cache had warmed.
Searches of two characters and more,
and a change of folder,
did not differ beyond the spread.

### The sizes the apps append with

The measurements in this record use equal parts of 2,500 names and more.
The apps append less:
the desktop's scan stream 5,000 names at a time,
with a smaller first batch after 150 ms (`STREAM_BATCH` and `FIRST_BATCH_AFTER` in `desktop-app/src/scan_stream.rs`),
and Android's library feed 128 tracks at a time (`LIBRARY_BATCH_SIZE` in `core/BatchEmitGate.kt`,
appended by `core/LibraryFeed.kt`).
Never merging would then hold about 200 parts for a million names on the desktop,
and on Android nearly 8,000,
or 32 for 4,100 names.
The candidate's second run measured one-character searches and writes at those sizes;
its figures are under the heading on the answers.
Another run measured every kind of search over such shapes,
and built a rule to compare,
a last part that grows until it holds a bound of names;
the next heading holds its figures.

### Small appends: never merging, and a last part that grows

Three runs each,
with differences against the whole index in the same binary.
The rule built to compare is on the branch `feat/music-player-search-core-parts-last-part-grows-on-a-small-append`,
not merged.

- Never merging,
  4,100 names in appends of 128,
  which makes 33 parts:
  no search differs beyond the spread by more than microseconds.
  The parts hold 898 KB where one part holds 599 KB and the whole index 723 KB.
- Never merging,
  100,000 names in appends of 128,
  782 parts:
  a search of two characters and more takes 0.4 to 0.9 ms longer and a one-character search 1.0 to 1.5 ms longer,
  each beyond the spread in all three runs.
  The parts hold 18.1 MB where one part holds 13.6 MB.
- Never merging,
  a million names in appends of 128,
  7,813 parts:
  4.2 to 5.8 ms longer for two characters and more,
  about 3 ms longer for a query that matches nothing,
  and 15 to 16 ms longer for one character.
  The parts hold 179.9 MB where one part holds 132.7 MB.
- Never merging,
  a million names in appends of 5,000,
  200 parts:
  two characters and more stay within the spread,
  at 0.1 to 0.7 ms.
  The parts hold 140.7 MB.
- A last part that grows to 10,000 names:
  a million names in appends of 128 end as 99 parts,
  and searches of two characters and more return to within the spread.
  But the load takes 1.1 to 2.0 s where never merging took 0.8 s,
  and the snapshot holds 254.9 MB,
  more than never merging's 179.9 MB,
  because each rebuilt part reserves more than it fills.
  At 4,100 names it changes nothing a search can show,
  and holds 1.0 MB where never merging holds 0.9 MB.
- The run would not build that rule.
  It names another,
  not built:
  an append stays cheap,
  and the small parts at the end are merged into one when together they reach a size,
  with buffers of exact size.
- Loads,
  appends and memory had no control arm;
  they are ranges over three runs.

### What a second reader found in the candidate (gate review of 2026-12-20T14:19:15-05:00)

A reviewer from another model vendor than the candidate's author read its branch and its raw outputs.
The session that asked accepted these findings,
and the candidate's run was resumed to answer them and to measure again.

- What an append costs with the answers belongs to how this map is made,
  not to holding a map.
  The old best list is given its ordering keys again at every append,
  for every character the batch touches,
  whatever the size of the batch.
  The reviewer names a change of a few dozen lines that should remove most of it;
  nobody has measured it.
  The loads given under the heading on the answers are therefore not what that choice has to cost.
- The desktop's own way of replacing a library,
  `replace_library_from_parts`,
  recomputes every answer,
  although the library it was handed already holds them.
  That path was not measured.
- An append makes its answers from the new part.
  A rule under which the last part grows needs them made from the appended names alone,
  or the names of the old last part count twice.
- The test of searches during writes asserts only that searches ran.
  That answers match the parts beside them follows from the snapshot itself,
  which holds both and never changes once published.
- Android does not run this crate yet,
  so every figure for a phone is this host's.
- A way that the three choices leave out,
  and that nobody has built:
  answers computed at the first search that needs them and remembered inside the snapshot,
  which costs writers nothing.
- The figures were given as one run's medians where the two runs differed by a third;
  the section on the answers now gives ranges.

### The candidate after the review

The candidate's run answered the review in code and measured again,
two runs,
named in the evidence folder as `answers-on-the-snapshot-after-review-*`.
Where this heading and the one on the answers differ about what a write costs,
this one holds;
the figures for searches and for memory stand.

- An append drops the new names that cannot enter a full list of best matches before it makes any key for them,
  and shares a list that did not change.
  At a million names an append of 128 takes 0.18 to 0.24 ms against 0.09 to 0.12 ms,
  one of 5,000 takes 1.0 ms against 0.2 ms,
  and one of 10,000 takes 1.9 to 2.7 ms against 0.4 ms.
- A load of a million names takes 1.97 to 2.06 s against 1.01 to 1.04 s in appends of 128,
  0.81 to 0.89 s against 0.40 s in appends of 5,000,
  and 0.82 s against 0.39 to 0.42 s in appends of 10,000.
- A load of 100,000 names takes 0.54 to 0.57 s against 0.06 s in appends of 128,
  and 0.16 s against 0.04 s in appends of 5,000.
- At 4,100 names the lists of best matches are not full,
  so nothing can be dropped unkeyed:
  an append of 128 takes 2.6 ms against 0.02 ms,
  and the load takes 96 to 98 ms against 2.6 ms in appends of 128,
  or 7 to 8 ms against 2 ms as one append.
- Putting a library built on the side in place,
  which is how the desktop rescans,
  carries the answers over:
  0.24 to 0.29 ms against 0.11 to 0.16 ms at a million names,
  inside the spread.
- After a million names in appends of 128,
  the first one-character search takes 1.3 to 1.5 ms with the answers and 15.9 to 16.8 ms without,
  where the whole index took 8.6 to 9.5 ms cold.
  At 4,100 names it takes 1.4 ms with them and without.
- A replacement from names and a swap of display paths still make every answer again.
  They were not measured again:
  the first run's 0.2 s more at a million names and 5 ms more at 4,100 stand.
- An append now makes its answers from the names it appends,
  so a rule that rebuilds the last part does not count names twice.
- The switch that only tests used is gone from the production code,
  and the test of searches during writes now shows that a reader saw more than one snapshot
  and compares each answer with the whole index of the snapshot it came from.
  The crate's tests pass,
  183 of them.
- The candidate's author would not build answers computed at the first search and remembered:
  the first search after every write would be slow again,
  and a search would have to publish what it computed.

### Tail merging as built (2026-12-20)

The owner chose tail merging built in the crate
(`doc/decision/owner-answers-of-2026-12-20-the-shared-search-indexs-one-character-answers-and-merging.md`).
A Pi run built it and measured it,
two runs each,
named in the evidence folder as `tail-merging-run-*`;
the session read the report and did not run the measurement itself.

- Every index made through `SearchIndexParts::new` merges the small parts at its end into one part
  once together they hold 10,000 names;
  an added batch still becomes a part at once.
  A merge copies each track once,
  into buffers of exact size,
  and carries the map of one-character answers over;
  a test compares the carried map with one made afresh.
- At a million generated names in Android's appends of 128,
  never merging ends with 7,813 parts holding 180.1 MB;
  merging at 10,000 ends with 169 parts holding 134.6 MB,
  and at most 175 parts and 135.1 MB on the way.
  The last part that grows held 255 MB there.
- At 100,000 names in appends of 128,
  782 parts holding 18.4 MB become 80 parts holding 14.2 MB.
- At 4,100 names no merge happens,
  and nothing a search can show differs.
- Searches of two characters and more over the merged parts come back to within the whole index's spread
  at a million names,
  where never merging was 4 to 6 ms slower.
- The session (**Written by an agent**) chose 10,000,
  the size the run recommended:
  at 5,000 a load merges twice as often for a part count barely lower,
  and at 65,536 the parts reach 525 at a million names in appends of 128,
  past the few hundred the owner's option set as the bound,
  and a merge holds 7.5 MB more while it runs.
  The owner may veto it.
- Not measured:
  a load time against the last part that grows on the same tree.

### What this leaves of the two rules

- One-character answers.
  Three ways stand:
  the map on the snapshot,
  built and measured;
  holding nothing,
  as `main` does,
  which costs about 8 ms a one-character search at a million names and nothing at 4,100;
  and answers filled in the background after writes go quiet,
  which is not built in the crate,
  and whose prototype had the fault the review names.
  Answers carried by each part are the map's parts unfolded,
  and cost a search more as parts grow in number.
  After the review's changes the map about doubles the time a load spends in the index,
  a second more for a million names,
  and adds about 0.1 s to a load of 4,100 names in Android's appends.
- Merging.
  Settled by the owner as tail merging,
  built as the heading on it describes.
  Never merging costs nothing a search can show at 4,100 names,
  nor up to 200 parts at a million.
  At the size Android appends with,
  it costs about a millisecond a search at 100,000 names,
  and 4 to 16 ms at a million.
  The one rule built costs more memory than never merging,
  and a better one is not built.
