# Measurements of ICU4X `icu_collator` for the shared Search tie order (2026-12-20)

Not final and not approved.
No recommendation is made and no candidate is ranked in this file.
The owner declares completion (rule `SGO`).
This file records the protocol as run for `icu_collator` only,
its size,
speed,
order,
thread use,
release provenance,
and the execution gate evidence records for the choosing-technology skill.
The other candidate (`feruca`) is measured by another run,
and the vet report and ranking belong to a later round.

## What was done, checked and left open

- Done:
  read the governing [choosing-technology skill](../../.claude/skills/choosing-technology/SKILL.md),
  [the owner answers record][owner-answers],
  [the ICU4X vet evidence][icu4x-evidence],
  the desktop and Android collation sources,
  and the desktop scale-test name generator;
  wrote [the hard-case list][hard-cases];
  built a container image with the pinned Rust toolchain,
  NDK 30.0.16248370,
  OpenJDK,
  ICU4J 79.1,
  and the measurement harness;
  ran one measurement container with network disabled;
  measured size,
  speed,
  order positions,
  and sharing of one collator value across threads;
  established `icu_collator` 2.4.1's provenance from crates.io archives
  and GitHub compare records;
  checked the figures with a script,
  ran the repository linter,
  and rendered this file.
- Checked:
  the figure verification script compares the quoted figures and hard-case rows with the raw logs in `keep/`;
  its passing output is in `keep/verify-report-figures-pass.log`;
  the first figure-check run failed to locate the figures block and is kept in `keep/verify-report-figures.log`.
  The repository linter reported no finding on this file and the hard-case file.
  `pandoc --from=gfm --to=html5` rendered this file and the render was read.
- Left open:
  no Android device was read;
  ICU4J 79.1 inside the container stands in for Android's platform ICU,
  whose version is unread;
  no `feruca` measurement or comparison ran here;
  no scoring,
  ranking or recommendation was done;
  the owned `Collator` type's auto-traits were not compiled
  (the compiled-data constructor returns `CollatorBorrowed<'static>`,
  which was tested);
  allocation counts,
  peak memory,
  and a sort-only timing without key generation were not measured;
  no app binary or Gradle build was built.
- Author and checker:
  this Pi run wrote and checked this file.
  No independent reviewer read it.
  No owner acceptance or rejection was received or implied.
- Failures kept:
  `keep/image-build-1.log` (javac API mismatch),
  `keep/image-build-2.log`,
  `keep/image-build-3.log` and `keep/image-build-4.log`
  (the AppArmor `git` profile refused the clone paths).
  The successful build log is `keep/image-build-5.log`.

## The protocol as run

### What is measured against

- Desktop:
  `collation_key` was in `package/music-player/desktop-app/src/folder_rail.rs:221-230` during measurement.
  After the final merge of `origin/main`,
  commit `1166be92cbe` moved it to `package/music-player/search-core/src/folder_rail.rs:31-40` with the same body;
  the harness copied the old path's exact function,
  which matches the new body.
  It lowercases with `to_lowercase`,
  iterates NFD,
  drops `unicode_normalization::char::is_combining_mark` characters,
  and returns the remaining `String`,
  compared by Rust string code-point order.
  `ordering_key` in `package/music-player/desktop-app/src/search_index_rank.rs:139-144` short-circuits ASCII,
  but the protocol names `collation_key`,
  so the harness copied `collation_key` itself.
- Android:
  `railCollator()` in
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FolderRail.kt:266-270`
  returns `Collator.getInstance(Locale.ROOT)` with `strength = Collator.PRIMARY`
  and `decomposition = Collator.CANONICAL_DECOMPOSITION`.
  `SearchIndexRank.kt:203-212` compares cached `CollationKey` values.
- Android stand-in:
  ICU4J 79.1 (jar SHA-256 `28b292e60d0d00c496bae88a15b2615f89f781be13670aeac9dc90f189570e07`)
  inside the measurement container,
  using `com.ibm.icu.text.Collator.getInstance(Locale.ROOT)`,
  `PRIMARY` strength and `CANONICAL_DECOMPOSITION`.
  ICU4J reported ICU version 79.1.0.0 and CLDR 49.0.0.0 in `keep/icu4j-cldr.log`,
  and Unicode 18.0.0.0 in `keep/measurements-1.log`.
  No Android device was read,
  so this is not a claim about the platform ICU version shipped on Android.
- Candidate:
  `icu_collator` 2.4.1 with default features (`compiled_data`),
  root preferences,
  `Strength::Primary`,
  and `write_sort_key_to` for keys.
  The call compiled and ran without enabling `unstable`.
  The resolved Rust dependency tree in `keep/measurements-1.log` has `icu_collator` 2.4.1,
  `icu_collator_data` 2.4.0,
  `icu_normalizer` 2.4.0,
  `icu_properties` 2.4.0,
  `icu_provider` 2.4.0,
  `icu_collections` 2.4.0,
  `icu_locale_core` 2.4.0,
  `icu_locale_fallback` 2.4.0,
  `smallvec` 1.16.7,
  `utf8_iter` 1.1.0 and `utf16_iter` 1.1.0.
  Desktop key dependency was pinned to `unicode-normalization` 0.1.26,
  the version in the desktop lock.

### Names, hard cases and environment

- Generated names:
  the harness compiled a copy of `package/music-player/desktop-app/src/scale_library_tests.rs`
  and called `build_library(1000, 1000)`.
  The output is 1,000,000 names in library order
  (`keep/measurements-1.log`,
  SHA-256 `f41127a1a6fcff358d61a06c62efd52df00d489cbf8a0e09d47566965c3e6036`).
  No real library names were used.
- Hard cases:
  [the committed TSV list][hard-cases] has 101 unique labels and names,
  covering letters with marks,
  letters with no decomposition (`ß`,
  `Æ`,
  `ø`,
  `Ł`,
  `ł`,
  `œ`,
  `đ`,
  `þ`,
  `ı`),
  upper and lower case,
  hiragana beside katakana,
  halfwidth beside fullwidth,
  Han,
  Cyrillic with `ё`,
  Hangul precomposed and decomposed,
  ASCII and Arabic-Indic digits,
  and punctuation,
  fullwidth space and spaces at the start of a name.
  The extracted names file has SHA-256 `cca0384c72b70cd9d32e2453eeda1990e6441515fd88932eeea90b75a08cae17`.
- Container:
  image `localhost/icu-collator-measure-20261220:latest`,
  image ID `29e84ee70a504a5ecf6f05e6413e3f6bb6494dcbcf40069560d4183b33b31794`,
  digest `sha256:3baf5b29f0e530beb3989337c8053e2453fda9731642805012735e642535716d`,
  built from `docker.io/cachyos/cachyos-v4:latest`,
  base digest `sha256:ccfae861f82927ce23c8892dc3f5708b43643437be580b2260236c890e0b47dd`,
  recorded in `keep/image-inspect.json`.
  Inputs were copied into the image;
  the measurement container had no host mounts and ran with `--network none`.
- Toolchain:
  `nightly-2026-12-20`,
  `rustc 1.103.0-nightly (1e69bab43 2026-12-19)`,
  `cargo 1.103.0-nightly (27b02cce6 2026-12-18)`,
  all from the repository pin in `chromapm.lock.json`.
  The container JDK was OpenJDK 27.0.1.1.
  Host kernel/architecture in the log:
  `x86_64` Linux.
- Resource caps:
  outer `systemd-run --user --scope --slice=agent-work.slice` had `MemoryMax=3G`,
  `MemorySwapMax=3G`,
  `CPUQuota=200%`,
  `TasksMax=1024` for the build and `TasksMax=512` for the run,
  `IOWeight=1`,
  `RuntimeMaxSec=2400` for the build and `RuntimeMaxSec=1200` for the run.
  `podman build` ran with
  `--memory=3g --memory-swap=3g --cpu-period=100000 --cpu-quota=200000 --ulimit nproc=1024:1024`;
  podman 6.2.1's `podman build` accepts no `--cpus`,
  `--pids-limit` or `--blkio-weight` flag,
  so those build limits were carried by the CPU period/quota,
  the nproc ulimit and the outer scope.
  `podman run` ran with `--rm --network none --cpus 2 --memory 3g --memory-swap 3g --pids-limit 512 --blkio-weight 10`.
  Memory was 3 GiB rather than the skill default 2 GiB
  to hold one million names and their keys in the JVM and Rust processes.

### Size build

- Two small cdylib crates,
  `search_tie_key_with` and `search_tie_key_without`,
  each expose one function:
  `pub extern "Rust" fn search_tie_order_key(input: &str, out: &mut [u8]) -> usize`.
  The candidate crate constructs the root `Strength::Primary` collator
  and writes the sort key into `out`.
  The baseline crate writes ASCII-lowercased input bytes into `out` with the same
  size and error return shape and has no collator dependency.
- Both crates used the release profile from both apps:
  `strip = "symbols"`,
  `lto = "fat"`,
  `codegen-units = 1`.
- Built for `x86_64-unknown-linux-gnu` and `aarch64-linux-android`.
  The NDK 30.0.16248370 toolchain was copied into the image and the Android linker was
  `/opt/android-ndk/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android26-clang`.
  The NDK was copied,
  so no Android target was omitted for lack of an NDK.
- Source and Containerfile are kept in `keep/harness-source/` and the resolved lock in `keep/Cargo.lock`.

### Speed harness

- Each Rust arm built its collator once before timing;
  the Java arm built one ICU4J collator once.
- `keygen` generated a key for every one of the 1,000,000 names,
  storing all keys and hashing the result after the timer stopped.
  Each process warmed up on the first 10,000 names before the timed pass.
- `sort` on 500 and 100,000 names used the first 500 and first 100,000 names in generated order.
  Each timed sort built a key for each of those names and sorted the indices by key,
  then by Unicode code point of the name,
  then by original index.
  For `sort` 500,
  each process averaged 500 timed repetitions after 20 warmups;
  for `sort` 100,000,
  it averaged 2 timed repetitions after 1 warmup.
  The reported sort time therefore includes making the keys for those names
  and sorting them,
  while `keygen` separately reports the 1,000,000-key pass.
  The desktop arm used `collation_key` directly,
  without the ASCII shortcut in `ordering_key`.
- Five rounds ran with the arm order rotated each round
  (`icu`,
  `desktop`,
  `icu4j`;
  then `desktop`,
  `icu4j`,
  `icu`;
  then `icu4j`,
  `icu`,
  `desktop`).
  All outputs went to `keep/measurements-1.log` and the summary is in `keep/timing-summary.txt`.

### Order harness

- Each arm sorted the full 1,000,000 generated names and,
  separately,
  the 101 hard-case names,
  by its key and the same code-point and index tie-break.
  The candidate compared sort-key bytes,
  the desktop arm compared its key strings by Unicode code point,
  and ICU4J compared `CollationKey.compareTo`.
- Positions are 1-based within each sorted list.
  The comparison counts names whose position differs for each pair.
  A tie on key is broken identically in all three arms,
  so equal-key groups do not create differences by themselves.

### Commands

- Image build (run in a `systemd-run --user --scope` with the caps above;
  the build context was the round's scratch `container/inputs` folder):
  `podman build --memory=3g --memory-swap=3g --cpu-period=100000 --cpu-quota=200000 --ulimit nproc=1024:1024 --build-arg CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest --file <scratch>/container/inputs/Containerfile --tag localhost/icu-collator-measure-20261220 <scratch>/container/inputs`.
  Log:
  `keep/image-build-5.log`.
- Measurement run (run in a `systemd-run --user --scope` with the caps above):
  `podman run --rm --network none --cpus 2 --memory 3g --memory-swap 3g --pids-limit 512 --blkio-weight 10 localhost/icu-collator-measure-20261220 /opt/run-measurements.sh`.
  Log:
  `keep/measurements-1.log`,
  exit status 0.
- Inside the container `run-measurements.sh` ran:
  `rustc --version`,
  `cargo --version`,
  `java -version`,
  `cargo tree --locked --offline`,
  `sha256sum`,
  `stat`,
  the Java version probe,
  the provenance commands,
  `/opt/bin/harness generate-names /tmp/names.txt 1000 1000`,
  `/opt/bin/harness extract-hard-cases /data/hard-cases.tsv /tmp/hard.txt`,
  `/opt/bin/harness concurrency /tmp/names.txt`,
  five interleaved rounds of `harness measure` and `java ... IcuHarness measure`,
  six `order` runs,
  and `/opt/bin/harness compare`.
- The CLDR version probe ran in a second `podman run --rm --network none` of the
  same image with a single-file Java source program;
  log `keep/icu4j-cldr.log`.
- Image digests were read with `podman image inspect` and kept in `keep/image-inspect.json`.

## Figures

The raw output and the measuring program are kept in [the evidence folder][evidence].

[evidence]: measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20-evidence/README.md

```text
# keep/measurements-1.log, keep/icu4j-cldr.log, keep/image-inspect.json
# figures:begin
size x86_64-unknown-linux-gnu with=1488440 without=271048 difference=1217392
size aarch64-linux-android with=1484016 without=277936 difference=1206080
names count=1000000 sha256=f41127a1a6fcff358d61a06c62efd52df00d489cbf8a0e09d47566965c3e6036
hard_cases count=101 sha256=cca0384c72b70cd9d32e2453eeda1990e6441515fd88932eeea90b75a08cae17
order generated candidate_vs_desktop=914640 candidate_vs_icu4j=0 desktop_vs_icu4j=914640
order hard_cases candidate_vs_desktop=97 candidate_vs_icu4j=0 desktop_vs_icu4j=97
timing keygen 1000000 desktop min_ns=471653937 max_ns=600759565 median_ns=548012202 spread_max_over_min=1.2737 spread_percent=27.37
timing keygen 1000000 icu min_ns=818123259 max_ns=964515329 median_ns=849035753 spread_max_over_min=1.1789 spread_percent=17.89
timing keygen 1000000 icu4j min_ns=449710320 max_ns=708652337 median_ns=506238788 spread_max_over_min=1.5758 spread_percent=57.58
ratio keygen 1000000 icu_vs_desktop min=1.4929 max=1.8001 median=1.6245
ratio keygen 1000000 icu4j_vs_desktop min=0.8223 max=1.5025 median=0.8846
timing sort 500 desktop min_ns=191772 max_ns=278009 median_ns=227062 spread_max_over_min=1.4497 spread_percent=44.97
timing sort 500 icu min_ns=339424 max_ns=485391 median_ns=352175 spread_max_over_min=1.4300 spread_percent=43.00
timing sort 500 icu4j min_ns=214030 max_ns=441255 median_ns=297279 spread_max_over_min=2.0617 spread_percent=106.17
ratio sort 500 icu_vs_desktop min=1.2498 max=2.4268 median=1.5903
ratio sort 500 icu4j_vs_desktop min=1.0701 max=1.6443 median=1.2968
timing sort 100000 desktop min_ns=51206591 max_ns=58547099 median_ns=56450006 spread_max_over_min=1.1434 spread_percent=14.34
timing sort 100000 icu min_ns=82335891 max_ns=106556332 median_ns=86524846 spread_max_over_min=1.2942 spread_percent=29.42
timing sort 100000 icu4j min_ns=38225801 max_ns=50489197 median_ns=44517884 spread_max_over_min=1.3208 spread_percent=32.08
ratio sort 100000 icu_vs_desktop min=1.4209 max=2.0809 median=1.5248
ratio sort 100000 icu4j_vs_desktop min=0.7465 max=0.8944 median=0.7683
concurrency send_sync=yes lock_used=no threads=4 rounds_per_thread=20 sample_names=5000 checksum=3885257882509312212
sha256 icu4j_jar=28b292e60d0d00c496bae88a15b2615f89f781be13670aeac9dc90f189570e07
sha256 icu_collator_2.4.0_crate=24cb0205c419b2036da3f9082964905d6849b3f2130dd4a517940c45899a544b
sha256 icu_collator_2.4.1_crate=fb9ddb9150d5c3ea1c74fd405798038b0a1700e1fef8cc75b0cdc37e97805b4b
versions icu4j=79.1.0.0 cldr=49.0.0.0 unicode=18.0.0.0
provenance named_commit=3d5634b4091910082a0ef19ac96e47a65cb10a85 on_main=no on_release_2_4=yes commits_from_tag=7
image final_digest=sha256:3baf5b29f0e530beb3989337c8053e2453fda9731642805012735e642535716d base_digest=sha256:ccfae861f82927ce23c8892dc3f5708b43643437be580b2260236c890e0b47dd final_id=29e84ee70a504a5ecf6f05e6413e3f6bb6494dcbcf40069560d4183b33b31794
# figures:end
```

### Size

- x86_64-unknown-linux-gnu:
  with candidate 1488440 bytes,
  without candidate 271048 bytes,
  difference 1217392 bytes.
- aarch64-linux-android:
  with candidate 1484016 bytes,
  without candidate 277936 bytes,
  difference 1206080 bytes.

### Speed

Run-to-run spread of the unchanged-input control,
the desktop arm across five interleaved rounds:
- keygen 1,000,000:
  max/min 1.2737 (27.37%).
- sort 500:
  max/min 1.4497 (44.97%).
- sort 100,000:
  max/min 1.1434 (14.34%).

Candidate spread was max/min 1.1789 for keygen,
1.4300 for sort 500,
and 1.2942 for sort 100,000.
ICU4J spread was max/min 1.5758 for keygen,
2.0617 for sort 500,
and 1.3208 for sort 100,000.
The complete per-round values and medians are in the figures block and `keep/timing-summary.txt`.

Ratios to the desktop control,
same round,
five rounds,
min to max with median:
- Candidate keygen:
  1.4929 to 1.8001,
  median 1.6245.
  Both ends lie above the desktop control's 1.2737 spread;
  this difference is outside the measured run-to-run spread.
- Candidate sort 500:
  1.2498 to 2.4268,
  median 1.5903.
  The lower end lies inside the desktop control's 1.4497 spread,
  so that end is noise under the stated rule;
  the upper end lies outside it.
- Candidate sort 100,000:
  1.4209 to 2.0809,
  median 1.5248.
  Both ends lie above the desktop control's 1.1434 spread;
  this difference is outside that spread.
- ICU4J keygen:
  0.8223 to 1.5025,
  median 0.8846.
  The range crosses 1 and overlaps the desktop control's 1.2737 spread;
  it is reported as noise under the stated rule.
- ICU4J sort 500:
  1.0701 to 1.6443,
  median 1.2968.
  The range crosses the desktop control's 1.4497 spread at its upper end;
  it is reported as noise over that part of its range.
- ICU4J sort 100,000:
  0.7465 to 0.8944,
  median 0.7683.
  All five ICU4J times were below all five desktop times
  (ICU4J max 50489197 ns,
  desktop min 51206591 ns),
  but the desktop control's 1.1434 spread exceeds the desktop-to-ICU4J endpoint ratio of 1.1180 (1 / 0.8944),
  so under the stated noise rule this direction is not separated from noise.

Absolute medians are context only:
keygen 1,000,000 is 548.012 ms desktop,
849.036 ms candidate,
506.239 ms ICU4J;
sort 500 is 0.227 ms desktop,
0.352 ms candidate,
0.297 ms ICU4J;
sort 100,000 is 56.450 ms desktop,
86.525 ms candidate,
44.518 ms ICU4J.

### Order

Generated names:

- `candidate vs desktop differing positions: 914640; candidate vs ICU4J: 0; desktop vs ICU4J: 914640`.

The candidate and ICU4J order checksum values are identical for the
1,000,000 names (`8579573232065273465` in `keep/measurements-1.log`),
and they are identical for the 101 hard cases after interpreting Java's signed print as the same 64-bit value.
The candidate and ICU4J orders agree on every position.

Hard cases:

- `candidate vs desktop differing positions: 97; candidate vs ICU4J: 0; desktop vs ICU4J: 97`.

#### Hard cases that differ (97 of 101)

Positions are candidate,
desktop,
ICU4J.

- `marks_precomposed_e_acute` (`\u{C9}`):
  candidate 46,
  desktop 36,
  ICU4J 46
- `marks_lower_e_acute` (`\u{E9}`):
  candidate 47,
  desktop 37,
  ICU4J 47
- `marks_decomposed_e_acute` (`e\u{301}`):
  candidate 45,
  desktop 35,
  ICU4J 45
- `marks_precomposed_a_ring` (`\u{C5}`):
  candidate 32,
  desktop 26,
  ICU4J 32
- `marks_precomposed_n_tilde` (`\u{F1}`):
  candidate 54,
  desktop 41,
  ICU4J 54
- `marks_decomposed_n_tilde` (`n\u{303}`):
  candidate 53,
  desktop 40,
  ICU4J 53
- `marks_precomposed_c_cedilla` (`\u{C7}`):
  candidate 43,
  desktop 34,
  ICU4J 43
- `marks_precomposed_a_macron` (`\u{100}`):
  candidate 33,
  desktop 27,
  ICU4J 33
- `marks_combining_order_acute_diaeresis` (`a\u{301}\u{308}`):
  candidate 30,
  desktop 24,
  ICU4J 30
- `marks_combining_order_diaeresis_acute` (`a\u{308}\u{301}`):
  candidate 31,
  desktop 25,
  ICU4J 31
- `marks_greek_alpha_tonos` (`\u{3AC}`):
  candidate 64,
  desktop 58,
  ICU4J 64
- `marks_greek_alpha` (`\u{3B1}`):
  candidate 65,
  desktop 59,
  ICU4J 65
- `no_decomp_sharp_s` (`\u{DF}`):
  candidate 61,
  desktop 46,
  ICU4J 61
- `no_decomp_sharp_s_upper` (`\u{1E9E}`):
  candidate 62,
  desktop 47,
  ICU4J 62
- `no_decomp_ae_lower` (`\u{E6}`):
  candidate 39,
  desktop 49,
  ICU4J 39
- `no_decomp_ae_upper` (`\u{C6}`):
  candidate 38,
  desktop 48,
  ICU4J 38
- `no_decomp_o_slash_lower` (`\u{F8}`):
  candidate 58,
  desktop 51,
  ICU4J 58
- `no_decomp_o_slash_upper` (`\u{D8}`):
  candidate 57,
  desktop 50,
  ICU4J 57
- `no_decomp_l_stroke_lower` (`\u{142}`):
  candidate 52,
  desktop 56,
  ICU4J 52
- `no_decomp_l_stroke_upper` (`\u{141}`):
  candidate 51,
  desktop 55,
  ICU4J 51
- `no_decomp_oe_lower` (`\u{153}`):
  candidate 59,
  desktop 57,
  ICU4J 59
- `no_decomp_d_stroke_lower` (`\u{111}`):
  candidate 44,
  desktop 53,
  ICU4J 44
- `no_decomp_thorn_lower` (`\u{FE}`):
  candidate 63,
  desktop 52,
  ICU4J 63
- `no_decomp_dotless_i` (`\u{131}`):
  candidate 49,
  desktop 54,
  ICU4J 49
- `no_decomp_plain_ss` (`ss`):
  candidate 60,
  desktop 44,
  ICU4J 60
- `no_decomp_plain_ae` (`ae`):
  candidate 37,
  desktop 30,
  ICU4J 37
- `no_decomp_plain_o` (`o`):
  candidate 56,
  desktop 43,
  ICU4J 56
- `no_decomp_plain_l` (`l`):
  candidate 50,
  desktop 39,
  ICU4J 50
- `case_ascii_lower` (`apple`):
  candidate 42,
  desktop 33,
  ICU4J 42
- `case_ascii_title` (`Apple`):
  candidate 41,
  desktop 32,
  ICU4J 41
- `case_ascii_upper` (`APPLE`):
  candidate 40,
  desktop 31,
  ICU4J 40
- `case_single_lower` (`a`):
  candidate 29,
  desktop 23,
  ICU4J 29
- `case_single_upper` (`A`):
  candidate 28,
  desktop 22,
  ICU4J 28
- `case_accent_word_lower` (`\u{E9}clair`):
  candidate 48,
  desktop 38,
  ICU4J 48
- `case_cyrillic_lower` (`\u{430}`):
  candidate 67,
  desktop 61,
  ICU4J 67
- `case_cyrillic_upper` (`\u{410}`):
  candidate 66,
  desktop 60,
  ICU4J 66
- `kana_hiragana_a` (`\u{3042}`):
  candidate 82,
  desktop 78,
  ICU4J 82
- `kana_hiragana_ka` (`\u{304B}`):
  candidate 86,
  desktop 79,
  ICU4J 86
- `kana_katakana_ka` (`\u{30AB}`):
  candidate 88,
  desktop 85,
  ICU4J 88
- `kana_hiragana_ga` (`\u{304C}`):
  candidate 87,
  desktop 80,
  ICU4J 87
- `kana_katakana_ga` (`\u{30AC}`):
  candidate 89,
  desktop 86,
  ICU4J 89
- `kana_halfwidth_a` (`\u{FF71}`):
  candidate 85,
  desktop 100,
  ICU4J 85
- `kana_small_hiragana_a` (`\u{3041}`):
  candidate 81,
  desktop 77,
  ICU4J 81
- `kana_prolonged_sound` (`\u{30FC}`):
  candidate 19,
  desktop 88,
  ICU4J 19
- `kana_hiragana_tsu` (`\u{3064}`):
  candidate 93,
  desktop 82,
  ICU4J 93
- `kana_small_tsu` (`\u{3063}`):
  candidate 92,
  desktop 81,
  ICU4J 92
- `width_fullwidth_A` (`\u{FF21}`):
  candidate 34,
  desktop 99,
  ICU4J 34
- `width_fullwidth_ka_plus_na` (`\u{30AB}\u{30CA}`):
  candidate 91,
  desktop 87,
  ICU4J 91
- `width_halfwidth_ka` (`\u{FF76}`):
  candidate 90,
  desktop 101,
  ICU4J 90
- `width_fullwidth_digit_1` (`\u{FF11}`):
  candidate 25,
  desktop 98,
  ICU4J 25
- `width_fullwidth_exclamation` (`\u{FF01}`):
  candidate 7,
  desktop 97,
  ICU4J 7
- `width_ascii_exclamation` (`!`):
  candidate 6,
  desktop 3,
  ICU4J 6
- `width_fullwidth_space_name` (`\u{3000}Name`):
  candidate 3,
  desktop 76,
  ICU4J 3
- `han_night` (`\u{591C}`):
  candidate 96,
  desktop 91,
  ICU4J 96
- `han_light` (`\u{5149}`):
  candidate 95,
  desktop 90,
  ICU4J 95
- `han_wind` (`\u{98A8}`):
  candidate 101,
  desktop 96,
  ICU4J 101
- `han_sea` (`\u{6D77}`):
  candidate 98,
  desktop 93,
  ICU4J 98
- `han_sky` (`\u{7A7A}`):
  candidate 100,
  desktop 95,
  ICU4J 100
- `han_moon` (`\u{6708}`):
  candidate 97,
  desktop 92,
  ICU4J 97
- `han_kanji` (`\u{6F22}`):
  candidate 99,
  desktop 94,
  ICU4J 99
- `han_one` (`\u{4E00}`):
  candidate 94,
  desktop 89,
  ICU4J 94
- `cyrillic_ye` (`\u{435}`):
  candidate 70,
  desktop 64,
  ICU4J 70
- `cyrillic_yo` (`\u{451}`):
  candidate 71,
  desktop 65,
  ICU4J 71
- `cyrillic_Ye` (`\u{415}`):
  candidate 69,
  desktop 63,
  ICU4J 69
- `cyrillic_Yo` (`\u{401}`):
  candidate 68,
  desktop 62,
  ICU4J 68
- `cyrillic_yo_word` (`\u{451}\u{436}`):
  candidate 73,
  desktop 67,
  ICU4J 73
- `cyrillic_ye_word` (`\u{435}\u{436}`):
  candidate 72,
  desktop 66,
  ICU4J 72
- `cyrillic_e_acute` (`\u{44D}`):
  candidate 74,
  desktop 68,
  ICU4J 74
- `hangul_ga` (`\u{AC00}`):
  candidate 76,
  desktop 71,
  ICU4J 76
- `hangul_gag` (`\u{AC01}`):
  candidate 77,
  desktop 72,
  ICU4J 77
- `hangul_na` (`\u{B098}`):
  candidate 79,
  desktop 74,
  ICU4J 79
- `hangul_da` (`\u{B2E4}`):
  candidate 80,
  desktop 75,
  ICU4J 80
- `hangul_decomposed_ga` (`\u{1100}\u{1161}`):
  candidate 75,
  desktop 70,
  ICU4J 75
- `hangul_decomposed_na` (`\u{1102}\u{1161}`):
  candidate 78,
  desktop 73,
  ICU4J 78
- `digit_1` (`1`):
  candidate 23,
  desktop 16,
  ICU4J 23
- `digit_01` (`01`):
  candidate 22,
  desktop 15,
  ICU4J 22
- `digit_2` (`2`):
  candidate 27,
  desktop 18,
  ICU4J 27
- `digit_10` (`10`):
  candidate 26,
  desktop 17,
  ICU4J 26
- `digit_001` (`001`):
  candidate 21,
  desktop 14,
  ICU4J 21
- `digit_arabic_1` (`\u{661}`):
  candidate 24,
  desktop 69,
  ICU4J 24
- `punct_plain_name` (`Name`):
  candidate 55,
  desktop 42,
  ICU4J 55
- `punct_bang_name` (`!Name`):
  candidate 8,
  desktop 4,
  ICU4J 8
- `punct_hash_name` (`#Name`):
  candidate 16,
  desktop 6,
  ICU4J 16
- `punct_dollar_name` (`$Name`):
  candidate 20,
  desktop 7,
  ICU4J 20
- `punct_hyphen_name` (`-Name`):
  candidate 5,
  desktop 12,
  ICU4J 5
- `punct_dot_name` (`.Name`):
  candidate 9,
  desktop 13,
  ICU4J 9
- `punct_underscore_name` (`_Name`):
  candidate 4,
  desktop 21,
  ICU4J 4
- `punct_apostrophe_name` (`'Name`):
  candidate 10,
  desktop 9,
  ICU4J 10
- `punct_quote_name` (`"Name`):
  candidate 11,
  desktop 5,
  ICU4J 11
- `punct_paren_name` (`(Name)`):
  candidate 12,
  desktop 10,
  ICU4J 12
- `punct_bracket_name` (`[Name]`):
  candidate 13,
  desktop 20,
  ICU4J 13
- `punct_tilde_name` (`~Name`):
  candidate 18,
  desktop 45,
  ICU4J 18
- `punct_plus_name` (`+Name`):
  candidate 17,
  desktop 11,
  ICU4J 17
- `punct_at_name` (`@Name`):
  candidate 14,
  desktop 19,
  ICU4J 14
- `punct_ampersand_name` (`&Name`):
  candidate 15,
  desktop 8,
  ICU4J 15
- `mixed_accented_word` (`\u{C1}bc`):
  candidate 36,
  desktop 29,
  ICU4J 36
- `mixed_plain_word` (`abc`):
  candidate 35,
  desktop 28,
  ICU4J 35

#### Hard cases that agree (4 of 101)

- `kana_katakana_a` (`\u{30A2}`):
  candidate 84,
  desktop 84,
  ICU4J 84
- `kana_small_katakana_a` (`\u{30A1}`):
  candidate 83,
  desktop 83,
  ICU4J 83
- `punct_space_name` (`\u{20}Name`):
  candidate 2,
  desktop 2,
  ICU4J 2
- `punct_two_spaces_name` (`\u{20}\u{20}Name`):
  candidate 1,
  desktop 1,
  ICU4J 1

### How it would be called from several threads

- Built and ran:
  `CollatorBorrowed<'static>` from `Collator::try_new` was asserted `Send + Sync`
  at compile time and one value was shared through `&` by four scoped threads
  for 20 rounds each over 5,000 names,
  with no mutex or lock.
  All four threads produced the same checksum
  (`3885257882509312212`) and matched the single-thread keys.
  Result line:
  `CONCURRENCY type=CollatorBorrowed<'static> send_sync=yes shared_type=immutable_reference lock_used=no threads=4 rounds_per_thread=20 sample_names=5000 checksums=[3885257882509312212, 3885257882509312212, 3885257882509312212, 3885257882509312212]`
  in `keep/measurements-1.log`.
- What a caller holds per thread:
  nothing for the collator value itself.
  The compiled-data value is an immutable borrowed value with `&self` methods,
  so one value serves all threads without a lock.
  Each call needs its own key sink or output buffer
  (`Vec<u8>` or a caller slice per thread),
  and the implementation's internal scratch buffers are stack local per call.
- Owned `Collator` note,
  declared as source-based rather than measured:
  the vet evidence E-03 and `icu_provider/src/response.rs:69-72`
  say default owned `DataPayload` is neither `Send` nor `Sync`;
  a caller that takes the owned `Collator` path rather than the
  compiled-data borrowed value needs `icu_provider/sync` or must keep the borrowed value.
  This round did not compile a negative auto-trait probe for owned `Collator`.

### Which release and where 2.4.1 comes from

- Measured release:
  `icu_collator` 2.4.1,
  the release a catalog floor of `>=2.4.0` resolves to on crates.io
  (the catalog has no `icu_collator` entry yet,
  as the vet evidence records).
  The crate archive downloaded from crates.io is `icu_collator-2.4.1.crate` with SHA-256
  `fb9ddb9150d5c3ea1c74fd405798038b0a1700e1fef8cc75b0cdc37e97805b4b`,
  matching the checksum in the vet evidence.
- Archive origin:
  its `.cargo_vcs_info.json` names commit `3d5634b4091910082a0ef19ac96e47a65cb10a85`
  and `path_in_vcs` `components/collator`.
  The 2.4.0 archive's record names tag commit `031d9e89f6a3fd26a14491e090729d46094328fd`,
  and its archive SHA-256 is `24cb0205c419b2036da3f9082964905d6849b3f2130dd4a517940c45899a544b`.
- Main branch:
  GitHub's compare of `main...3d5634b4091910082a0ef19ac96e47a65cb10a85` returned status `diverged`,
  `ahead_by: 3`,
  `behind_by: 148`,
  so the 2.4.1 commit is not on `main`.
- Release branch:
  GitHub's compare of `release/2.4...3d5634b4091910082a0ef19ac96e47a65cb10a85` returned status `behind`,
  `ahead_by: 0`,
  `behind_by: 5`,
  so the commit contributes no commits absent from `release/2.4`
  and is an ancestor of that branch's tip,
  which is 5 commits ahead.
- Difference from tag `icu@2.4.0`:
  seven commits separate the tag from `3d5634b4`:
  four unconsumed repository updates on 2026-10-22 (libc,
  artifact rebuild,
  NPM bump,
  Dart bump) and three collator commits on 2026-12-03:
  `be7d901f04a60f19a4a6aa639d757b6bee551bfb` fixes canonical combining class
  sorting in `maybe_gather_combining` (pull 8759);
  `9b516a50340d66b5e731e6ce032efa99973fae68` fixes primary ignorable handling
  after identical prefix (closes 8808);
  `3d5634b4091910082a0ef19ac96e47a65cb10a85` bumps the collator version to 2.4.1.
  The crate source differs from 2.4.0 only in `src/comparison.rs`,
  `src/elements.rs` and `src/provider.rs`
  (421 diff lines),
  plus tests and the version line in the manifest;
  dependency ranges are unchanged in the compare record.
  The extracted 2.4.1 crate's `src` matches the build registry source
  (`registry-src-matches-archive=yes`).

## What could not be measured

- Android device and platform ICU:
  no device or Android runtime was read;
  ICU4J 79.1 inside the container was the stand-in.
  Its ICU,
  CLDR and Unicode versions are recorded,
  but they say nothing about the version on an Android device.
- The owned `Collator` auto-traits and any non-compiled-data provider path were not compiled;
  only `CollatorBorrowed<'static>` from compiled data was built and tested.
- Sort-only time separate from key generation was not measured.
  Each sort timing includes key generation for the names being sorted.
- Allocation counts,
  peak memory and binary size inside a full app binary or APK were not measured;
  the size figures are one-function cdylib differences.
- `podman build` in podman 6.2.1 has no `--cpus`,
  `--pids-limit` or `--blkio-weight` flag,
  so the build used `--cpu-period`/`--cpu-quota`,
  `--memory`,
  `--ulimit nproc` and the outer `systemd-run` scope's limits instead of those three flags.
- Git clone inside the container could not run because the workstation's
  AppArmor `git` profile attaches to Git inside the container and refused the container paths;
  see the failure record below.
  Provenance was instead taken from crates.io archives and GitHub compare API responses,
  with no repository clone.
- No comparison with `feruca` and no ranking or recommendation ran here.

## Disagreements with the brief

- The brief described a round moving `collation_key` from `folder_rail.rs` into `package/music-player/search-core`.
  At measurement time on this branch and on fetched `origin/main`,
  no `search-core` path existed and `collation_key` was still in
  `package/music-player/desktop-app/src/folder_rail.rs:221-230`;
  the harness copied that exact function.
  Before this branch merged the final `origin/main`,
  commit `1166be92cbe` moved the same body to `package/music-player/search-core/src/folder_rail.rs:31-40`.
- The brief named `railCollator()` in `FolderRail.kt`;
  it is defined there at lines 266 to 270 and called from `SearchIndexRank.kt`,
  which also holds the per-selection collator comment.
  Both were read and the ICU4J stand-in matched its two settings.
- The brief asked for `podman build` with `--cpus`,
  `--memory`,
  `--pids-limit` and `--blkio-weight 10`;
  podman 6.2.1's build command lacks `--cpus`,
  `--pids-limit` and `--blkio-weight`.
  The build used the supported CPU quota/period,
  memory limit,
  nproc ulimit and outer scope limits;
  the run command carried all four requested container flags.
- The hard-case list was committed as a three-column TSV file
  (`label`,
  literal name,
  note) rather than a bare line list,
  so leading spaces,
  combining sequences and notes stay unambiguous to scripts and readers.

## Execution gate and evidence records

### E-M1 Execution manifest, before and during execution

- Candidate and pinned revision:
  ICU4X `icu_collator` 2.4.1,
  archive SHA-256 `fb9ddb9150d5c3ea1c74fd405798038b0a1700e1fef8cc75b0cdc37e97805b4b`,
  commit `3d5634b4091910082a0ef19ac96e47a65cb10a85`,
  origin `https://crates.io/crates/icu_collator/2.4.1` and `https://github.com/unicode-org/icu4x`;
  companion `icu_collator_data` 2.4.0,
  `icu_normalizer` 2.4.0,
  `icu_properties` 2.4.0 and `icu_provider` 2.4.0 from crates.io.
  ICU4J 79.1 jar SHA-256 `28b292e60d0d00c496bae88a15b2615f89f781be13670aeac9dc90f189570e07`,
  Maven Central URL in the Containerfile;
  Android NDK 30.0.16248370 copied into the image;
  desktop comparison crate `unicode-normalization` 0.1.26.
- Claim and decision relevance:
  measures the size cost,
  key and sort time,
  order agreement and thread sharing of the candidate for the shared Search tie order.
- Base category and overlays:
  inspectable open-source local technology;
  incumbent replacement,
  compiled-in generated data,
  multi-platform target (`x86_64-unknown-linux-gnu`,
  `aarch64-linux-android`).
- Gate and status:
  external execution gate **pass with limits**,
  after inspecting the crate archives,
  manifests,
  harness source,
  Java harness,
  Containerfile and run script;
  the candidate's `icu_collator` crate has no build script;
  data crates have env-only build scripts as recorded in the vet evidence.
- Primary URL,
  access date:
  `https://crates.io/crates/icu_collator/2.4.1`,
  `https://github.com/unicode-org/icu4x`,
  `https://repo1.maven.org/maven2/com/ibm/icu/icu4j/79.1/icu4j-79.1.jar`,
  accessed 2026-12-20.
- Clone path,
  commit,
  source:
  no clone was made (see E-M7);
  sources were the crates.io archives copied into the image,
  the harness and Java sources kept in `keep/harness-source/`,
  and `keep/Cargo.lock`.
  Source lines inspected for API and behavior were `components/collator/src/lib.rs`,
  `comparison.rs`,
  `options.rs`,
  `elements.rs` and `provider.rs` from the 2.4.1 archive.
- Exact top-level commands and working directory:
  the image build and measurement run commands are in "Commands" above,
  executed from the worktree with the round's scratch as the build context;
  inside the image the exact command was `/opt/run-measurements.sh`.
  The build log is `keep/image-build-5.log`;
  the run log is `keep/measurements-1.log`;
  both exited 0.
- Statically discovered commands the tree can reach:
  cargo,
  rustc,
  the NDK clang/lld linker,
  javac/java,
  curl only during image build for crates.io,
  Maven Central and GitHub compare responses,
  pacman only during image build for base packages and jq,
  and the harness binaries.
  No lifecycle script in the consumed candidate crate runs a process or network;
  no native C build or system ICU is used;
  the measurement run used `--network none`.
- Expected reads,
  writes,
  subprocesses,
  network and outputs:
  reads are the candidate crate archives and registry cache,
  the pinned toolchain inside the image,
  the NDK inside the image,
  the ICU4J jar inside the image,
  and the hard-case file;
  writes are `/tmp` names and order index files inside the ephemeral container,
  build target files inside the image build,
  and host log files in `keep/`;
  network is limited to image build fetches;
  no host mount is used;
  no credential was read,
  printed or passed.
- Container or VM image and digest:
  build base `docker.io/cachyos/cachyos-v4:latest`
  digest `sha256:ccfae861f82927ce23c8892dc3f5708b43643437be580b2260236c890e0b47dd`;
  final image `localhost/icu-collator-measure-20261220:latest`
  digest `sha256:3baf5b29f0e530beb3989337c8053e2453fda9731642805012735e642535716d`.
- Resource ceilings:
  listed under "Resource caps" in the protocol;
  build scope `RuntimeMaxSec=2400`,
  run scope `RuntimeMaxSec=1200`;
  no retry loop;
  no synthetic host load;
  `--rm` cleaned the container.
- Credential,
  environment,
  home,
  network and repository policy:
  no ambient credentials;
  no `.env.local.json` read;
  no provider API call;
  no host home directory mounted;
  repository not mounted into the container;
  no `sudo`;
  no system service manager change;
  no firewall or AppArmor change.
- Success,
  failure,
  cleanup and stop conditions:
  success means the build and run exit 0 and all expected outputs are present;
  the run exited 0 and wrote all size,
  timing,
  order and concurrency lines.
  Build failures were kept once each in `keep/image-build-1.log` to `keep/image-build-4.log`;
  the container was removed by `--rm` and the scopes ended.
- Outcome and reason:
  **execution gate passes for this bounded measurement**;
  no undeclared command,
  native boundary or network endpoint appeared during the measurement run.

### E-M2 Provenance of `icu_collator` 2.4.1

- Candidate and exact version:
  `icu_collator` 2.4.1 archive SHA-256 `fb9ddb9150d5c3ea1c74fd405798038b0a1700e1fef8cc75b0cdc37e97805b4b`,
  `.cargo_vcs_info.json` commit `3d5634b4091910082a0ef19ac96e47a65cb10a85`.
- Claim and decision relevance:
  identifies which source the release the catalog floor would resolve to comes from,
  whether it is on main,
  and how it differs from the 2.4.0 tag.
- Gate and status:
  hard-gate provenance evidence **pass**;
  source archive maps to the named commit and the registry build source matches
  the archive (`registry-src-matches-archive=yes`).
- Primary URL,
  sections,
  access date:
  `https://crates.io/crates/icu_collator/2.4.1`,
  `https://static.crates.io/crates/icu_collator/icu_collator-2.4.1.crate`,
  `https://api.github.com/repos/unicode-org/icu4x/compare/main...3d5634b4091910082a0ef19ac96e47a65cb10a85`,
  `https://api.github.com/repos/unicode-org/icu4x/compare/release/2.4...3d5634b4091910082a0ef19ac96e47a65cb10a85`,
  `https://api.github.com/repos/unicode-org/icu4x/compare/icu@2.4.0...3d5634b4091910082a0ef19ac96e47a65cb10a85`,
  accessed 2026-12-20.
- Corroboration and counterevidence:
  the 2.4.0 archive SHA-256 matches the vet evidence and its `.cargo_vcs_info.json`
  names tag commit `031d9e89f6a3fd26a14491e090729d46094328fd`;
  compare `main...3d5634b4` is `diverged` with `ahead_by: 3`,
  `behind_by: 148`;
  compare `release/2.4...3d5634b4` is `behind` with `ahead_by: 0`,
  `behind_by: 5`;
  the three collator commits are `be7d901f`,
  `9b516a50` and `3d5634b4`;
  crate source differs from 2.4.0 in `comparison.rs`,
  `elements.rs` and `provider.rs` only (421 diff lines).
- Command,
  environment,
  exit status,
  elapsed time,
  log:
  inside the image,
  `/opt/run-measurements.sh` ran `sha256sum`,
  `cat` of both `.cargo_vcs_info.json` files,
  `jq` over the three compare JSONs and `diff -r` / `diff -rq` over both crate archive `src` trees;
  Linux x86-64 container with `--network none`;
  exit status 0 for the run;
  output in `keep/measurements-1.log`;
  build fetch phase in `keep/image-build-5.log`.
- Score fields:
  not applicable;
  no score is given in this file.
- Outcome and reason:
  **2.4.1 comes from `release/2.4` commit `3d5634b4`,
  not from `main`**;
  it carries two collator bug fixes and a version bump over the tag,
  and its build source matches the published archive.

### E-M3 Size evidence record

- Candidate and exact version:
  `icu_collator` 2.4.1 with `icu_collator_data` 2.4.0,
  default features,
  built into `search_tie_key_with` cdylib;
  `search_tie_key_without` is the same exported function without the candidate.
- Claim and decision relevance:
  size cost that adding the candidate to the shared tie-order key path would
  contribute to a library artifact on the host and Android arm64.
- Gate and status:
  measured,
  **pass** for both requested targets;
  NDK 30.0.16248370 was available and copied into the image.
- Primary URL and access date:
  the crate and profile sources above,
  accessed 2026-12-20.
- Corroboration and counterevidence:
  artifact bytes and SHA-256 values are in `keep/measurements-1.log`;
  the baseline function differs from the candidate function only in key logic
  and has no collator dependency.
- Command and environment:
  `cargo build --release --offline --locked` inside image build with
  `--target x86_64-unknown-linux-gnu` and `--target aarch64-linux-android`;
  profile `strip = "symbols"`,
  `lto = "fat"`,
  `codegen-units = 1`;
  Windows/macOS and x86 Android were not built;
  output in `keep/image-build-5.log` and `keep/measurements-1.log`.
- Figures:
  x86_64 host with 1488440 bytes,
  without 271048 bytes,
  difference 1217392 bytes;
  aarch64-linux-android with 1484016 bytes,
  without 277936 bytes,
  difference 1206080 bytes.
- Score fields:
  not applicable;
  no score.
- Outcome and reason:
  **measured**;
  adding the candidate adds 1,217,392 bytes on the host cdylib and
  1,206,080 bytes on the Android arm64 cdylib in the app release profile.

### E-M4 Speed evidence record

- Candidate and exact version:
  `icu_collator` 2.4.1 default features,
  root `Strength::Primary` sort keys;
  desktop `collation_key` with `unicode-normalization` 0.1.26;
  ICU4J 79.1 root `PRIMARY` with `CANONICAL_DECOMPOSITION`.
- Claim and decision relevance:
  key generation over 1,000,000 generated names and sorting 500 and 100,000 names,
  against the desktop control and ICU4J.
- Gate and status:
  measured,
  **with noise limits**;
  differences inside the desktop control's run-to-run spread are reported as noise.
- Primary URL and access date:
  candidate and ICU4J sources above;
  access date 2026-12-20.
- Corroboration and counterevidence:
  five interleaved rounds in one container,
  rotated arm order,
  identical input file hash,
  warmups per arm,
  five runs of each arm;
  the raw per-round values are in `keep/measurements-1.log` and `keep/timing-summary.txt`.
- Command and environment:
  `/opt/run-measurements.sh` inside `podman run --rm --network none --cpus 2 --memory 3g --memory-swap 3g
  --pids-limit 512 --blkio-weight 10`;
  Java `-Xmx1500m`;
  log `keep/measurements-1.log`;
  exit status 0.
- Figures:
  see the figures block;
  control spreads are 1.2737,
  1.4497 and 1.1434;
  candidate ratios are 1.4929..1.8001 keygen,
  1.2498..2.4268 sort 500,
  1.4209..2.0809 sort 100,000;
  ICU4J ratios are 0.8223..1.5025 keygen,
  1.0701..1.6443 sort 500,
  0.7465..0.8944 sort 100,000.
- Score fields:
  not applicable;
  no score.
- Outcome and reason:
  **measured**;
  candidate key generation and 100,000-name sort lie outside the desktop control spread over their whole ranges,
  while the lower end of candidate 500-name sort and the ICU4J ranges overlap
  the control spread or cross it and are reported with that noise limit.

### E-M5 Order evidence record

- Candidate and exact version:
  `icu_collator` 2.4.1 root `PRIMARY` key;
  desktop `collation_key`;
  ICU4J 79.1 root `PRIMARY` with `CANONICAL_DECOMPOSITION`.
- Claim and decision relevance:
  how many generated names and hard cases land at a different position between each pair of the three orders.
- Gate and status:
  measured,
  **pass for the comparison scope**;
  candidate versus ICU4J is equal on all generated names and hard cases.
- Primary URL and access date:
  candidate and ICU4J sources above;
  desktop source in `package/music-player/search-core/src/folder_rail.rs:31-40`,
  with the same body as the measured `package/music-player/desktop-app/src/folder_rail.rs:221-230`;
  access date 2026-12-20.
- Corroboration and counterevidence:
  order index files were checked as permutations of length 1,000,000 and 101,
  and candidate and ICU4J produced identical order checksum values;
  the hard-case TSV has unique labels and names.
- Command and environment:
  six `/opt/bin/harness order` or `IcuHarness order` runs and
  `/opt/bin/harness compare` in the measurement container above;
  log `keep/measurements-1.log`;
  exit status 0.
- Figures:
  generated:
  914640 candidate vs desktop,
  0 candidate vs ICU4J,
  914640 desktop vs ICU4J;
  hard cases:
  97 candidate vs desktop,
  0 candidate vs ICU4J,
  97 desktop vs ICU4J;
  the 97 differing hard-case positions and 4 agreeing positions are listed in "Order" above.
- Score fields:
  not applicable;
  no score.
- Outcome and reason:
  **measured**;
  desktop key order differs on 914,640 of 1,000,000 generated names and on 97 of
  101 hard cases from both ICU4X 2.4.1 and ICU4J 79.1,
  while ICU4X 2.4.1 and ICU4J 79.1 agree on every position in both lists.

### E-M6 Concurrent sharing evidence record

- Candidate and exact version:
  `icu_collator` 2.4.1 compiled data,
  `CollatorBorrowed<'static>` returned by `Collator::try_new`.
- Claim and decision relevance:
  whether one candidate value serves several threads without a lock,
  under the owner's concurrency-lock instruction.
- Gate and status:
  compiled and ran,
  **pass**;
  one value served four threads with no lock.
- Primary URL and access date:
  `https://github.com/unicode-org/icu4x`,
  crate archive source,
  accessed 2026-12-20;
  vet evidence E-03 records the provider `DataPayload` sync note.
- Corroboration and counterevidence:
  `assert_send_sync::<CollatorBorrowed<'static>>()` compiled,
  four scoped threads each produced the same key checksum `3885257882509312212` over 5,000 names for 20 rounds,
  and no lock was constructed.
- Command and environment:
  `/opt/bin/harness concurrency /tmp/names.txt` in the measurement container;
  log `keep/measurements-1.log`;
  exit status 0.
- Score fields:
  not applicable;
  no score.
- Outcome and reason:
  **measured**;
  callers need no per-thread collator and need only their own key sink or output buffer per call;
  owned `Collator` remains source-recorded as needing provider `sync` or the borrowed value.

### E-M7 AppArmor `git` profile failure record

- Command and exact errors:
  inside the image build,
  `git clone --filter=blob:none --no-checkout --single-branch --branch main
  https://github.com/unicode-org/icu4x /src/icu4x` failed at 2026-12-20T10:37:27-05:00 (log `keep/image-build-2.log`):

  ```text
  # keep/image-build-2.log
  fatal: could not create leading directories of '/src/icu4x': Permission denied
  ```

  Retry at `/opt/icu4x-repo` failed at 2026-12-20T10:39:09-05:00
  (`keep/image-build-3.log`):

  ```text
  # keep/image-build-3.log
  fatal: could not create work tree dir '/opt/icu4x-repo': Permission denied
  ```

  Retry at `/var/lib/icu4x-repo` failed at 2026-12-20T10:40:04-05:00
  (`keep/image-build-4.log`):

  ```text
  # keep/image-build-4.log
  fatal: could not create work tree dir '/var/lib/icu4x-repo': Permission denied
  ```

- Diagnosis:
  the workstation's AppArmor `git` profile attaches to the Git executable even
  inside the container and denies writes to paths its local include does not;
  a probe showed a child of Git also could not write `/tmp` while the parent shell could.
  This is the profile behavior recorded in
  [`doc/troubleshooting/apparmor-git-profile-denies-a-clone-into-a-temporary-folder-under-tmp.md`](../troubleshooting/apparmor-git-profile-denies-a-clone-into-a-temporary-folder-under-tmp.md).
- Action:
  no AppArmor rule was changed (no `sudo`);
  the successful build removed the Git clone step and took provenance from the
  crates.io archives and GitHub compare API responses instead,
  with `registry-src-matches-archive=yes`.
  No committed file holds a host scratch path or a live machine label.
- Outcome:
  clone path blocked by the workstation profile;
  provenance still established from primary archives and compare responses.

## Unapproved and non-final state

This file is unapproved and non-final.
It states what was run,
what it measured and what remains unmeasured.
Only the owner declares the choice and completion.
No recommendation is made.

[owner-answers]: ../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md
[icu4x-evidence]: evidence-on-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md
[hard-cases]: hard-cases-for-the-shared-search-tie-order-2026-12-20.tsv
