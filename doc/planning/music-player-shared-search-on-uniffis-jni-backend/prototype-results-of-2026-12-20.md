# Prototype results: shared Search on UniFFI's JNI backend

Status:
record of measurements by a prototype outside this repository,
unapproved and non-final.
The plan that uses these results is [the shared Search plan](../music-player-shared-search-on-uniffis-jni-backend.md).

Measured on 20 December 2026 in a cloud sandbox:
4 vCPUs,
15 GB RAM,
OpenJDK 21.0.13.1 (HotSpot),
Kotlin 2.5.0,
`nightly-2026-12-19` (the repo's pin),
UniFFI 0.33.0 from crates.io unless a line says otherwise.
Repo `main` at `ab3a93b3`.
Raw output is beside this page,
under the names it has in the prototype's `results/` folder;
`prototype/run_all.sh` reruns it.

These are host JVM numbers.
Android's runtime (ART) and the Pixel 6 were not available,
so none of this says how fast the app will be on the phone.
What carries over is the comparison between paths that run the same Rust code through different boundaries.

Run-to-run noise in this sandbox is large:
the same Rust-only append of a million paths took 765 to 875 ms across three runs.
Differences under about 10% in these results are within that noise.

## Library used

One million display paths from the desktop scale tests' own generator
(`scale_library_tests.rs`,
copied to `prototype/search-core/examples/support/`),
one thousand tracks per artist:
55.9 MB of UTF-8,
48.9 million UTF-16 units,
52% of paths holding non-ASCII text (Japanese,
Han,
Cyrillic).
That is more non-ASCII than the owner's library,
which makes the UTF-16 work heavier than it will be in practice.

## Correctness

- Desktop Search code moved into its own crate,
  its tests run there (including parity against the replaced matcher):
  98 passed;
  raw output:
  run `cargo test --release` in `prototype/search-core`.
- Same tests with Android-style triple buckets on:
  98 passed;
  raw output:
  `--features triples`.
- Facade tests:
  generations,
  path and library replacement,
  UTF-16 highlights,
  UTF-8 and UTF-16 batches agree:
  6 passed;
  raw output:
  `tests/ffi.rs`.
- Generated Kotlin on the host JVM against the native library:
  runs;
  raw output:
  `results/jvm-*.txt`.
- UniFFI answers and hand JNI answers for the same query:
  equal row for row,
  highlights included;
  raw output:
  last line of `results/jvm-search-*.txt`.
- Bindings generated with the app's settings (package `dev.monochromatic.musicplayer.search`,
  `android = true`,
  `java_8_compatible = true`):
  compile and run on the host JVM;
  no `java.lang.ref.Cleaner`,
  no `reachabilityFence`;
  raw output:
  `results/android-config-host-smoke.txt`.
- Rust for `aarch64-linux-android` and `x86_64-linux-android`:
  compiles;
  raw output:
  `results/android-compile-*.txt`.
- Android link,
  16 KB alignment,
  device run:
  not checked:
  the NDK download host was not reachable.

The measurements below were taken with UniFFI's default package name (`uniffi.search_core`);
the app's package name only renames the classes and the JNI symbols,
and was smoke-tested separately.

## Append: one million paths

The total column is the median of 5 calls.

- Rust alone,
  no JVM (`append_slices`):
  total 773 ms.
- A.
  UniFFI `append(List<String>)`:
  Kotlin-side packing none;
  native call 1,086 ms;
  total 1,086 ms.
- B.
  UniFFI `appendUtf8(ByteArray, List<UInt>)`:
  Kotlin-side packing 228 ms;
  native call 870 ms;
  total 1,098 ms.
- D.
  UniFFI `appendUtf8Packed(ByteArray, ByteArray)`:
  Kotlin-side packing 199 ms;
  native call 847 ms;
  total 1,044 ms.
- E.
  UniFFI `appendUtf8Ref(ByteBuffer, ByteBuffer)`,
  zero copy,
  upstream `main` only:
  Kotlin-side packing 279 ms;
  native call 849 ms;
  total 1,093 ms.
- H.
  Hand JNI `nativeAppendChars(CharArray, IntArray)`:
  Kotlin-side packing 63 ms;
  native call 908 ms;
  total 972 ms.
- Today's Kotlin index,
  `appendPaths` (no native code):
  total 844 ms.

In batches of 65,536 paths (Android's batch size):
A 1,038 ms,
D 1,127 ms,
H 889 ms.
Per-call overhead is not what costs time;
the transcoding and the index's own preparation are.

At 100,000 paths:
A 93 ms,
C (`appendUtf16(List<UShort>, List<UInt>)`) 153 ms,
D 86 ms,
H 78 ms.

Culled:

- **C:**
  UniFFI turns `Vec<u16>` and `Vec<u32>` arguments into boxed `List<UShort>` and `List<UInt>` in Kotlin,
  so a million paths means 49 million boxed values.
  77% slower than D at 100,000 paths;
  not run at a million.
- **B,
  D,
  E:**
  encoding UTF-8 in Kotlin costs about as much as UniFFI saves by not crossing a million strings,
  so none beats A end to end.
  E also needs an unreleased UniFFI.

Kept:
**A**,
the plain `List<String>`.
It is the simplest API,
and 12% behind hand JNI at a million paths in one call.

## Search: 500 rows, one million tracks

Median of 200 calls after 200 warm-up calls,
two runs each (run 1 / run 2),
in ms.
"Return only" hands back the previous answer with no search,
so it measures the boundary alone,
decoded into Kotlin objects.
All values under each query heading are in ms.

### Query `a`

- Rust alone:
  1.68.
- UniFFI search:
  1.84 / 1.96.
- Hand search:
  1.98 / 2.32.
- Return only,
  UniFFI records:
  0.52 / 0.81.
- Return only,
  UniFFI packed:
  0.29 / 0.25.
- Return only,
  hand packed:
  0.23 / 0.18.
- Today's Kotlin index:
  2.04.

### Query `ka`

- Rust alone:
  6.35.
- UniFFI search:
  6.73 / 7.45.
- Hand search:
  5.87 / 8.14.
- Return only,
  UniFFI records:
  0.51 / 0.52.
- Return only,
  UniFFI packed:
  0.22 / 0.23.
- Return only,
  hand packed:
  0.16 / 0.16.
- Today's Kotlin index:
  14.27.

### Query `lind`

- Rust alone:
  6.14.
- UniFFI search:
  7.74 / 7.33.
- Hand search:
  6.40 / 6.49.
- Return only,
  UniFFI records:
  0.51 / 0.53.
- Return only,
  UniFFI packed:
  0.22 / 0.24.
- Return only,
  hand packed:
  0.22 / 0.22.
- Today's Kotlin index:
  16.73.

### Query `quin dom`

- Rust alone:
  5.55.
- UniFFI search:
  6.49 / 7.54.
- Hand search:
  6.04 / 8.03.
- Return only,
  UniFFI records:
  0.64 / 0.66.
- Return only,
  UniFFI packed:
  0.34 / 0.34.
- Return only,
  hand packed:
  0.25 / 0.30.
- Today's Kotlin index:
  10.43.

### Query `アア`

- Rust alone:
  3.12.
- UniFFI search:
  3.02 / 2.83.
- Hand search:
  2.45 / 2.46.
- Return only,
  UniFFI records:
  0.67 / 0.68.
- Return only,
  UniFFI packed:
  0.37 / 0.40.
- Return only,
  hand packed:
  0.29 / 0.31.
- Today's Kotlin index:
  4.27.

### Query `zzqx` (no match)

- Rust alone:
  0.03.
- UniFFI search:
  0.02 / 0.02.
- Hand search:
  0.02 / 0.02.
- Return only,
  UniFFI records:
  0.00.
- Return only,
  UniFFI packed:
  0.00.
- Return only,
  hand packed:
  0.00.
- Today's Kotlin index:
  0.03.

### Search observations

- Ranking in Rust is most of every search;
  the boundary adds 0.5 to 0.8 ms as typed records.
- Packing the answer into one string and one byte array inside UniFFI brings the return to within 0.1 ms of hand JNI,
  at the cost of a hand-written decoder in Kotlin (as in `Bench.kt`'s `decodePacked`).
- The shared index answers two- to eight-character Latin queries in 6 to 8 ms through UniFFI.
  Today's Kotlin index takes 10 to 17 ms on the same JVM.
  Whether the gap is the same on ART was not measured.

## Memory, one million tracks

- Shared Rust index (native heap,
  its own count):
  132.8 MB.
- Same with triple buckets:
  156.8 MB.
- Today's Kotlin index (Java heap retained,
  measured by GC difference,
  approximate):
  154.5 MB.

## Triple buckets

Android's index has triple buckets;
the desktop's does not.
Rust alone,
two runs each:

- Append,
  one call:
  pairs only 875 / 765 ms;
  with triples 1,266 / 1,404 ms.
- Index size:
  pairs only 132.8 MB;
  with triples 156.8 MB.
- Query `kafe`:
  pairs only 4.98 / 5.78 ms;
  with triples 2.78 / 3.37 ms.
- Other 3+ character queries (`lind`,
  `quin dom`,
  `ashsa`,
  `venyr`,
  `domdom`,
  `tekquin`,
  `アアタ`):
  pairs only 1.9 to 7.7 ms;
  with triples 1.5 to 6.3 ms,
  within noise except `アアタ` (about 0.4 ms faster).

Culled:
triples cost 40% more append time and 24 MB,
sped up `kafe` by about 2.3 ms and `アアタ` by about 0.4 ms,
and left the other six queries of three or more characters within noise on this library.
The generator draws words from a small syllable set,
so its three-letter buckets stay large;
a library with more varied words would gain more.
That was not measured.

## Release builds (shrinking)

The generated Rust scaffolding calls Kotlin functions by class,
name and descriptor (for example `dev/monochromatic/musicplayer/search/uniffi/UniffiKt.liftType23`),
which a shrinker removes or renames because nothing in Kotlin calls them.
R8 could not be downloaded here,
so ProGuard 7.10.0 stood in (R8 reads the same rule syntax).
`results/minify-keep-rules-proguard.txt`:

- App entry point only:
  `UnsatisfiedLinkError` at the first UniFFI call.
- Plus `native` methods kept:
  Rust panics on the first search:
  `Class not found: dev/monochromatic/musicplayer/search/uniffi/UniffiKt`.
- Plus the keep rules in `../REPO_PLAN.md` step 6:
  runs;
  answers match hand JNI.

## UniFFI's git revision pin

Taking the three direct UniFFI crates from one git revision (upstream `main`,
`b413da26`) built with no `[patch]` table:
Cargo took 12 UniFFI crates from that revision and kept a single `uniffi` package
(`results/fork-git-pin-build.txt`,
`results/fork-git-pin-Cargo.lock`).
This is how the repo would point at the owner's fork.

## Raw output exceptions

The raw outputs sit beside this page under the names they have.
Two differ from the source's raw files:

- `fork-git-pin-Cargo.lock` is left out;
  its `fork-git-pin-build.txt` says what it showed.
- The first line of `bug1-bytes-ref-method-0.33.0.txt`,
  a `Picked up JAVA_TOOL_OPTIONS` notice that lists the sandbox's proxy hosts,
  is removed.
