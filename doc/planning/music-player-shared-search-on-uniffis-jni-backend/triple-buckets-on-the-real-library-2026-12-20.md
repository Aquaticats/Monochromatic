# Measuring triple buckets on the real library, 2026-12-20

## Status

Unapproved and non-final.
This record states measurements only and makes no recommendation.
Done:
the outside prototype was read and built in a capped container,
the synthetic positive control was run,
and pairs against triples was measured on the real library path list.
Checked:
the repository linter,
a rendered Markdown read,
and a branch-diff search for path components and query strings.
Open:
the owner declares completion of the round.

## What was measured, and what the claims rest on

The code measured is the `search-core` prototype inside the outside shared-search bundle
(`evidence/prototype/search-core`),
not repository code.
It was copied into a container image with its inputs,
with nothing of this machine mounted,
and built and run only in `podman run --rm --cpus 2 --memory 4g --pids-limit 512 --blkio-weight 10`.
The toolchain was `nightly-2026-12-19`.
The input image was removed after the run.

Both arms come from the same source files,
built with features `uniffi` (pairs) and `uniffi,triples` (triples).
The timing harness adapts the prototype's `examples/bench_rust.rs`,
keeping seven append repetitions,
two hundred warm searches,
and two hundred timed `search_state` calls per query.
It reads labelled queries from a file and prints labels,
counts and times only.

The positive control uses the prototype's `gen_paths` example for one million synthetic paths.
Its query is the single query named for the control in the outside results.
Nine interleaved rounds were run in the main measurement;
an earlier run with the same harness and control query adds five interleaved control rounds.
The earlier run's real-library phase used an earlier query selection and is not reported.

The real library is the `path` field of each line of `package/music-player/truepeak-core.bench/out/tracks-fine.jsonl`,
an ignored file read from the main checkout.
This run used 4,114 paths.
That file was last written at `2026-06-25T13:12:31-04:00`
(mtime `2026-06-25 13:12:31.423535774 -0400`).
The desktop app persists no track list:
`~/.config/musicplayer/session.json` names one source folder,
which could be walked without the running app,
and this round did not walk it.

## Query selection rule

For each path the title is the basename without its final extension.
Titles are normalized as the index normalizes them:
ASCII characters lowercased,
other characters NFKD with non-spacing marks dropped and lowercased.
Words split at the index's word separators.
Only alphanumeric words are kept,
with length at least two for pair-bucket counts and at least three for triple-bucket counts.

A three-character start counts the tracks whose title has a kept word starting with that start.
Starts are restricted to those having at least one kept word of six or more characters.
The three starts with the largest track counts are labelled `common-1` to `common-3`;
the three with the smallest track counts are labelled `rare-1` to `rare-3`.
Count ties sort by code-point order of the start.
For each chosen start the query is the most frequent kept word of six or more characters starting with it,
with longest then code-point order breaking ties.

The six queries measured as follows,
where each line gives the track count of its triple bucket,
the track count of its pair bucket,
the query length in characters,
the word's occurrences in titles,
and the result-row count seen in every round and both arms:

- `common-1`:
  469 tracks in the triple bucket,
  563 in the pair bucket,
  length 9,
  2 occurrences,
  1 row.
- `common-2`:
  226 tracks in the triple bucket,
  249 in the pair bucket,
  length 8,
  4 occurrences,
  4 rows.
- `common-3`:
  194 tracks in the triple bucket,
  372 in the pair bucket,
  length 6,
  118 occurrences,
  115 rows.
- `rare-1`:
  1 track in the triple bucket,
  117 in the pair bucket,
  length 11,
  1 occurrence,
  1 row.
- `rare-2`:
  1 track in the triple bucket,
  1 in the pair bucket,
  length 11,
  1 occurrence,
  1 row.
- `rare-3`:
  1 track in the triple bucket,
  81 in the pair bucket,
  length 11,
  1 occurrence,
  1 row.

## Method for spread, ratios and noise

Each phase ran nine rounds.
Odd rounds ran pairs then triples;
even rounds ran triples then pairs.
A per-round ratio is triples divided by pairs.
A ratio range is the smallest to largest per-round ratio;
the reported median is the median of the per-round ratios.
Run-to-run spread is the largest minus the smallest value of one arm across the nine rounds.
A difference smaller than the pairs arm's run-to-run spread is reported as noise.
Absolute times are context only.
Every query timing is the in-process median of two hundred calls,
and every append timing is the in-process median of seven calls.
`search_state` includes result construction and the cache write.
Index size is the prototype's `heap_bytes`,
read after warming single-character answers and running the queries.

## Positive control on one million synthetic paths

Five-round control run:

- Query,
  pairs arm:
  median 3.506 ms,
  range 3.244 to 3.955 ms,
  spread 0.711 ms.
- Query,
  triples arm:
  median 1.457 ms,
  range 1.407 to 2.840 ms,
  spread 1.433 ms.
- Query ratio,
  triples over pairs:
  median 0.415,
  range 0.395 to 0.718.
- Median paired difference,
  pairs minus triples:
  2.011 ms,
  larger than the pairs spread of 0.711 ms and therefore not noise.
  The triples arm was faster in all five rounds.
- Append,
  one call,
  pairs:
  median 484.6 ms,
  range 460.4 to 559.4 ms,
  spread 99.0 ms.
- Append,
  one call,
  triples:
  median 804.1 ms,
  range 789.5 to 815.9 ms,
  spread 26.4 ms.
- Append ratio:
  median 1.639,
  range 1.411 to 1.772.
- Index size,
  pairs:
  132,772,730 bytes.
- Index size,
  triples:
  156,846,522 bytes,
  ratio 1.1813,
  24,073,792 bytes more.

Nine-round main control phase:

- Query,
  pairs arm:
  median 3.880 ms,
  range 3.409 to 5.143 ms,
  spread 1.734 ms.
- Query,
  triples arm:
  median 2.821 ms,
  range 1.424 to 4.141 ms,
  spread 2.717 ms.
- Query ratio:
  median 0.694,
  range 0.418 to 1.213.
- Median paired difference:
  1.233 ms,
  smaller than the pairs spread of 1.734 ms and therefore noise under the stated rule.
- Append ratio:
  median 1.714,
  range 1.607 to 1.821.
- Index size is the same pair of byte counts as in the five-round run.

The five-round control shows the harness can detect a query-time gap on one million synthetic paths.
The real-library results below hold at 4,114 paths.
Nothing here is claimed about larger real libraries beyond what the control showed.

## Real library results, nine interleaved rounds

### Append and index size

- Append,
  one call,
  pairs arm:
  median 2.5 ms,
  range 2.5 to 2.8 ms,
  spread 0.3 ms.
- Append,
  one call,
  triples arm:
  median 4.3 ms,
  range 4.0 to 5.2 ms,
  spread 1.2 ms.
- Append ratio,
  triples over pairs:
  median 1.72,
  range 1.43 to 1.92.
  The median paired difference is 1.8 ms,
  larger than the pairs spread of 0.3 ms.
- Batches of 65,536 paths time the same as one call at 4,114 paths,
  because every path fits in one batch.
- Index size,
  pairs arm:
  1,191,764 bytes.
- Index size,
  triples arm:
  1,448,308 bytes.
- Index size ratio:
  1.2153,
  256,544 bytes more for triples,
  the same in every round.

### Query times

- `common-1`:
  pairs median 0.015 ms,
  range 0.015 to 0.016 ms,
  spread 0.001 ms.
  With triples,
  median 0.013 ms,
  range 0.013 to 0.014 ms,
  spread 0.001 ms.
  Ratio median 0.867,
  range 0.812 to 0.933.
  Median paired difference 0.002 ms,
  not smaller than the pairs spread;
  the absolute size is two microseconds and the ratio is below one in every round.
- `common-2`:
  pairs median 0.019 ms,
  range 0.019 to 0.020 ms,
  spread 0.001 ms.
  With triples,
  median 0.019 ms,
  range 0.019 to 0.030 ms,
  spread 0.011 ms.
  Ratio median 1.000,
  range 0.950 to 1.500.
  Median paired difference 0.000 ms,
  smaller than the pairs spread:
  noise.
- `common-3`:
  pairs median 0.511 ms,
  range 0.507 to 0.518 ms,
  spread 0.011 ms.
  With triples,
  median 0.516 ms,
  range 0.513 to 0.524 ms,
  spread 0.011 ms.
  Ratio median 1.014,
  range 0.990 to 1.027.
  Median paired difference 0.007 ms with triples slower,
  smaller than the pairs spread:
  noise.
- `rare-1`:
  pairs median 0.009 ms,
  range 0.009 to 0.014 ms,
  spread 0.005 ms.
  With triples,
  median 0.007 ms,
  range 0.007 to 0.008 ms,
  spread 0.001 ms.
  Ratio median 0.778,
  range 0.500 to 0.889.
  Median paired difference 0.002 ms,
  smaller than the pairs spread:
  noise.
- `rare-2`:
  pairs median 0.009 ms,
  range 0.008 to 0.017 ms,
  spread 0.009 ms.
  With triples,
  median 0.010 ms,
  range 0.008 to 0.015 ms,
  spread 0.007 ms.
  Ratio median 1.000,
  range 0.643 to 1.250.
  Median paired difference 0.000 ms,
  smaller than the pairs spread:
  noise.
- `rare-3`:
  pairs median 0.011 ms,
  range 0.011 to 0.013 ms,
  spread 0.002 ms.
  With triples,
  median 0.010 ms,
  range 0.009 to 0.012 ms,
  spread 0.003 ms.
  Ratio median 0.846,
  range 0.769 to 1.091.
  Median paired difference 0.002 ms equals the pairs spread
  and the ratio range crosses one:
  no clear difference.

The largest median difference between arms on a real-library query is 0.007 ms,
and all real-library query times lie between 0.007 and 0.524 ms.

## What this run could not show

- No host JVM,
  desktop UI process or Android device was involved.
  The boundary cost of Android's JNI backend and its Kotlin code is outside this measurement.
- The measured crate is the outside prototype,
  not the repository's code,
  because `package/music-player/search-core` is not in the repository yet.
- The measurement covers one path list of 4,114 paths from one ignored corpus file.
  It does not cover another library,
  another track count,
  or a real library of one million paths.
- Only six queries chosen by one rule were timed.
  Other query lengths,
  multi-term queries and queries with different result counts were not sampled.
- Append was measured from an empty index in one batch.
  Search during append,
  repeated appends,
  and cache warming on a background thread were not measured.
- Index size is the prototype's heap-byte estimate,
  not process resident memory.
  It includes the warmed single-character answer cache.
- The host was shared and run-to-run spread was measured and reported with each result.
  Absolute times are not portable to another machine.
