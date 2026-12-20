# Measurements of ICU4X `icu_collator` against what ships, with root data and the longer list (2026-12-20)

Not final and not approved.
No recommendation is made and no candidate is ranked in this file.
The owner declares completion (rule `SGO`).
This file records what four requested measurements showed:
ICU4X's cost against the desktop and Android paths as the apps call them,
ICU4X built with root-order data only,
the 331-name hard-case list on ICU4X against ICU4J,
and pair-order differences with examples of moving name kinds.
It changes no repository code and ranks nothing.

## What was done, checked and left open

- Done:
  read [the tie-order proposal](../planning/music-player-shared-search-tie-order-collator-proposal.md)
  with its section "What a second reader found",
  [the first ICU4X measurement record][first-record],
  [the ICU4X vet][icu4x-evidence],
  the desktop and Android collation sources,
  and the ICU4X data-management documentation;
  built the measuring image from the kept container file;
  measured timing on 1,000,000 generated titles,
  the chosen 500-title sample,
  and the first 100,000 generated titles;
  built ICU4X full-data and root-order-only size libraries for `x86_64-unknown-linux-gnu` and `aarch64-linux-android`;
  measured order and pair differences on generated titles and both hard-case lists;
  read Android's documentation for the platform ICU and Unicode versions at minSdk 26 and Android 17;
  checked the figures and quotations with a script,
  ran the repository linter,
  and rendered this file.
- Checked:
  `scripts-that-check-the-figures/verify-report-figures.py` compares the figures and
  quotations blocks with `measurements-3.txt`,
  `image-inspect.txt`,
  the documentation extracts,
  and the `LIST_DIFF` cross-check;
  its passing output is `scripts-that-check-the-figures/verify-report-figures-pass.txt`.
  The repository linter reported no finding on the changed Markdown files.
  `pandoc --from=gfm --to=html5` rendered this file and the evidence README and the render was read.
- Left open:
  no Android device or emulator was read;
  ICU 58.2 at minSdk 26 and ICU 78 at Android 17 were read from documentation,
  not run;
  the Android arm was ICU4J 79.1 on a JVM with the shipped ASCII shortcut,
  not the platform collator on a device;
  no phone timing,
  memory,
  APK size or allocation count was measured;
  no Windows or macOS build ran;
  no app or Gradle build ran.
- Author and checker:
  this Pi run wrote and checked this file.
  No independent reviewer read it.
  No owner acceptance or rejection was received or implied.
- Failures kept:
  `image-build-1.txt` (Java compile error),
  `image-build-2.txt` (the copied `Cargo.lock` carried a wrapper line),
  `measurements-1.txt` and `measurements-2.txt` (superseded runs,
  explained in the evidence README);
  `image-build-3.txt`,
  `image-build-4.txt` and `image-build-5.txt` were superseded image builds
  that kept unused tailoring data,
  the earlier harness,
  or an earlier script.

## The protocol as run

### What is measured against

- Desktop shipped path:
  `ordering_key` in `package/music-player/search-core/src/search_index_rank.rs:139-144`:
  plain ASCII names return `to_ascii_lowercase()`,
  everything else returns `collation_key` from `package/music-player/search-core/src/folder_rail.rs:31-40`,
  which lowercases,
  decomposes to NFD,
  drops combining marks,
  and compares the remaining string by code point.
  The desktop arm calls `ordering_key` directly,
  so the ASCII shortcut is included.
- Android shipped path:
  `AsciiCollation` in `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/AsciiCollation.kt`
  on top of `railCollator()` in `FolderRail.kt:266-270`,
  which is `Collator.getInstance(Locale.ROOT)` at `PRIMARY` strength and `CANONICAL_DECOMPOSITION`.
  The JVM stand-in used `com.ibm.icu.text.Collator` 79.1 with those settings.
  The Java harness implemented `computeWeights`,
  `validate`,
  `keyOf`,
  `compareUnsignedBytes` and the validation constants with the same seed,
  alphabet and counts as `AsciiCollation.kt`.
  On ICU4J 79.1 the shortcut reported `usable=true`,
  `ascii_non_ignored=100` of 128 ASCII code points,
  and its order matched raw ICU4J at 0 differing pairs on every measured list.
  When both compared names are ASCII it compares shortcut weight bytes;
  otherwise it compares cached ICU4J `CollationKey` values,
  as `SearchIndexRank.kt:202-212` does.
- Candidate:
  `icu_collator` 2.4.1 with default `compiled_data`,
  root preferences,
  `Strength::Primary`,
  and `write_sort_key_to` for keys.
  Its resolved tree is `icu_collator` 2.4.1,
  `icu_collator_data` 2.4.0,
  `icu_normalizer` 2.4.0,
  `icu_properties` 2.4.0,
  `icu_provider` 2.4.0,
  `icu_collections` 2.4.0,
  `icu_locale_core` 2.4.0,
  `icu_locale_fallback` 2.4.0,
  `smallvec` 1.16.7,
  `utf8_iter` 1.1.0,
  `utf16_iter` 1.1.0,
  `zerovec` 0.11.9,
  and `unicode-normalization` 0.1.26 for the desktop arm.
  ICU4J 79.1 reported ICU 79.1.0.0 and Unicode 18.0.0.0.
- Raw ICU4J order:
  for item 3 the harness also sorted each hard list with plain `com.ibm.icu.text.Collator` `CollationKey.compareTo`,
  without the Android shortcut,
  to separate ICU4J from the shortcut wrapper.

### Names, samples and hard cases

- Generated titles:
  the harness copied `build_library` from `package/music-player/desktop-app/src/scale_library_tests.rs`,
  built 1,000 artists of 1,000 tracks,
  and applied `track_title_for` from `package/music-player/search-core/src/track_entries.rs:88-91` to every path.
  That gives 1,000,000 titles,
  SHA-256 `9bc4bc244354f2c625381ba8b5964cc9cecedec1bb70e7a6498f0b5d656a4351`.
  No real library names were used.
- Chosen 500-title sample:
  the harness took indices `i * 1000000 / 500` for `i` in `0..500`,
  which is every 2000th generated title,
  SHA-256 `a7f1ea2a26fc9aa268a08fa674d9b348617b4f9ecd1d14fb4c0cf419e0f300d2`.
  Its orders do differ:
  desktop against ICU4X and desktop against Android each reverse 4 of 124,750 pairs.
  ICU4X and Android agree on all 124,750 pairs of this sample.
- First 100,000 titles:
  the first 100,000 generated titles in library order,
  SHA-256 `c77a78878042f5529fff1c262ba9385f0717076ab1ad568a77c3cfffb1e91a1b`.
- Hard-case lists:
  the committed 101-name TSV list extracted to names has
  SHA-256 `cca0384c72b70cd9d32e2453eeda1990e6441515fd88932eeea90b75a08cae17`,
  and the committed 331-name TXT list has SHA-256 `61f14fb2661cf1393bdf63b4b3889c721cf7bb43cd0751beddaa5bd8623d8cba`.

### Root-order-only data

ICU4X's data-management page says:
set `ICU4X_DATA_DIR` during compilation to replace bundled data with data generated by `icu4x-datagen`,
and that `--markers` and `--locales` select what is generated.
The vet records the seven collator markers,
the compiled-data layout,
and that the data crates include `$ICU4X_DATA_DIR/mod.rs`.
The build ran `icu4x-datagen` 2.4.0 inside the image with:
`--format baked`,
`--markers CollationRootV1 CollationTailoringV1 CollationDiacriticsV1 CollationJamoV1
CollationMetadataV1 CollationReorderingV1 CollationSpecialPrimariesV1 NormalizerNfcV1
NormalizerNfdDataV1 NormalizerNfdSupplementV1 NormalizerNfdTablesV1 NormalizerNfkdDataV1
NormalizerNfkdTablesV1 NormalizerUts46DataV1 LocaleLikelySubtagsLanguageV1 LocaleParentsV1`,
and `--locales @und`.
The root data directory has 17 files and 864,888 bytes.
`icu4x-datagen` still wrote tailoring data for the `und` script variants,
even though the `und` metadata has `tailored=false` and the root collator never loads it.
In the build the root data directory's `collation_tailoring_v1.rs.data`
was replaced by `measuring-program/empty-collation-tailoring.rs.data`,
an empty provider macro that returns `IdentifierNotFound`,
because `icu_collator`'s compiled-data provider invokes that macro.
The narrowed build set `ICU4X_DATA_DIR=/opt/root-data` when compiling `search_tie_key_with` and the harness.
The full and root builds produced the same ICU key checksums and the same order files on
the 1,000,000 titles and both hard-case lists.

### Container and resource protocol

- Base image:
  `docker.io/cachyos/cachyos-v4:latest`,
  digest `sha256:ccfae861f82927ce23c8892dc3f5708b43643437be580b2260236c890e0b47dd`.
- Final measurement image:
  `localhost/icu-collator-against-ships-20261220:latest`,
  ID `f38274c51fa776bc178614c5f23063f59969aceefb867e7e2d9a1352e0c14ec6`,
  digest `sha256:936751d7ae4181e46829459a03ccaf3ec5cc02bea95cd192bd0f950ac902f5e2`.
- Container inputs:
  the container file baked in ICU4J 79.1,
  OpenJDK 27.0.1.1,
  NDK 30.0.16248370,
  `icu4x-datagen` 2.4.0,
  the pinned Rust toolchain `nightly-2026-12-20`
  (`rustc 1.103.0-nightly (1e69bab43 2026-12-19)`,
  `cargo 1.103.0-nightly (27b02cce6 2026-12-18)`),
  and the measuring programs.
  The measurement run copied nothing from the host at run time,
  had no mounts,
  and ran with `--network none`.
- Resource caps:
  build scope `MemoryMax=6G`,
  `MemorySwapMax=6G`,
  `CPUQuota=200%`,
  `TasksMax=2048`,
  `IOWeight=1`,
  `RuntimeMaxSec=3600`;
  `podman build` had `--memory=4g --memory-swap=4g --cpu-period=100000 --cpu-quota=200000 --ulimit=nproc=2048:2048`.
  Measurement scope `MemoryMax=5G`,
  `MemorySwapMax=5G`,
  `CPUQuota=200%`,
  `TasksMax=1024`,
  `IOWeight=1`,
  `RuntimeMaxSec=1800`;
  `podman run` had `--rm --network none --cpus 2 --memory 4g --memory-swap 4g --pids-limit 512 --blkio-weight 10`.
  Java ran with `-Xmx1800m`.

### Size build, timing and pair counting

- Size crates:
  `size_with` exposes one function that constructs the collator and writes its sort key;
  `size_without` writes ASCII-lowercased bytes with the same return shape;
  both use the apps' release profile `strip = "symbols"`,
  `lto = "fat"`,
  `codegen-units = 1`.
  `size_with` and the harness were built twice,
  full data and with `ICU4X_DATA_DIR=/opt/root-data`.
- Timing:
  each arm built its collator once before timing;
  key generation produced a key for every one of the 1,000,000 titles;
  Android produced shortcut weight bytes for ASCII names and ICU4J `CollationKey` values otherwise,
  desktop produced `ordering_key` strings,
  ICU4X produced sort-key bytes.
  Sort of the chosen 500 titles ran 500 timed repetitions after 20 warmups;
  sort of the first 100,000 titles ran 2 timed repetitions after 1 warmup.
  Each sort includes making the keys and sorts by key,
  then by Unicode code point of the name,
  then by original index.
  Android's sort comparator uses the shortcut when both names are ASCII and cached ICU4J keys otherwise.
  Five rounds ran with arm order rotated each round
  (`icu desktop android`,
  then `desktop android icu`,
  then `android icu desktop`),
  so the desktop control appears in every round.
- Pair differences:
  orders were written as index permutations;
  pair differences were counted as inversions of one order's positions in the other,
  so all `n * (n - 1) / 2` unordered name pairs count once.
  A smaller Python pass on 500,
  101 and 331 names counted the same pairs and extracted one example per kind of moving name.
  No count of differing positions is reported as a size.

## Figures

Raw outputs are in [the evidence folder][evidence].

```text
# measurements-3.txt, image-inspect.txt
# figures:begin
shortcut usable=true ascii_non_ignored=100 ascii_count=128
root_data files=17 bytes=864888
size x86_64-unknown-linux-gnu full_with=1488440 full_without=271048 full_difference=1217392 root_with=552240 root_without=271048 root_difference=281192
size_reduction x86_64-unknown-linux-gnu full_difference_minus_root_difference=936200
size aarch64-linux-android full_with=1484016 full_without=277936 full_difference=1206080 root_with=548264 root_without=277936 root_difference=270328
size_reduction aarch64-linux-android full_difference_minus_root_difference=935752
names titles count=1000000 sha256=9bc4bc244354f2c625381ba8b5964cc9cecedec1bb70e7a6498f0b5d656a4351
names titles-500 count=500 sha256=a7f1ea2a26fc9aa268a08fa674d9b348617b4f9ecd1d14fb4c0cf419e0f300d2
names titles-100k count=100000 sha256=c77a78878042f5529fff1c262ba9385f0717076ab1ad568a77c3cfffb1e91a1b
names hard101 count=101 sha256=cca0384c72b70cd9d32e2453eeda1990e6441515fd88932eeea90b75a08cae17
names hard331 count=331 sha256=61f14fb2661cf1393bdf63b4b3889c721cf7bb43cd0751beddaa5bd8623d8cba
timing keygen 1000000 desktop min_ns=189184702 max_ns=214115373 median_ns=201289808 spread_max_over_min=1.1318 spread_percent=13.18
timing keygen 1000000 icu min_ns=496051366 max_ns=543009242 median_ns=523903210 spread_max_over_min=1.0947 spread_percent=9.47
timing keygen 1000000 android min_ns=223822828 max_ns=255100663 median_ns=238441038 spread_max_over_min=1.1397 spread_percent=13.97
ratio keygen 1000000 icu_vs_desktop min=2.4468 max=2.7985 median=2.6220
ratio keygen 1000000 android_vs_desktop min=1.1730 max=1.2487 median=1.1831
ratio keygen 1000000 icu_vs_android min=2.0537 max=2.3683 median=2.1520
timing sort 500 desktop min_ns=101723 max_ns=113704 median_ns=105247 spread_max_over_min=1.1178 spread_percent=11.78
timing sort 500 icu min_ns=250240 max_ns=279892 median_ns=268088 spread_max_over_min=1.1185 spread_percent=11.85
timing sort 500 android min_ns=314557 max_ns=436417 median_ns=353919 spread_max_over_min=1.3874 spread_percent=38.74
ratio sort 500 icu_vs_desktop min=2.3012 max=2.6594 median=2.4600
ratio sort 500 android_vs_desktop min=3.0273 max=3.8382 median=3.3795
ratio sort 500 icu_vs_android min=0.6143 max=0.7955 median=0.7824
timing sort 100000 desktop min_ns=27843220 max_ns=30297708 median_ns=29190931 spread_max_over_min=1.0882 spread_percent=8.82
timing sort 100000 icu min_ns=57818944 max_ns=76429789 median_ns=60788971 spread_max_over_min=1.3219 spread_percent=32.19
timing sort 100000 android min_ns=78347774 max_ns=118583461 median_ns=88662842 spread_max_over_min=1.5136 spread_percent=51.36
ratio sort 100000 icu_vs_desktop min=2.0064 max=2.6790 median=2.0766
ratio sort 100000 android_vs_desktop min=2.6249 max=4.2590 median=3.1078
ratio sort 100000 icu_vs_android min=0.4876 max=0.8620 median=0.7000
narrowing titles keyhash_full=11519431623942498870 keyhash_root=11519431623942498870 keyhash_equal=true order_equal=true
narrowing hard101 keyhash_full=6524465789725790178 keyhash_root=6524465789725790178 keyhash_equal=true order_equal=true
narrowing hard331 keyhash_full=5787562602858210955 keyhash_root=5787562602858210955 keyhash_equal=true order_equal=true
pairs titles icu_desktop total=499999500000 different=2970878
pairs titles icu_android total=499999500000 different=0
pairs titles desktop_android total=499999500000 different=2970878
pairs titles-500 icu_desktop total=124750 different=4
pairs titles-500 icu_android total=124750 different=0
pairs titles-500 desktop_android total=124750 different=4
pairs titles-100k icu_desktop total=4999950000 different=15484
pairs titles-100k icu_android total=4999950000 different=0
pairs titles-100k desktop_android total=4999950000 different=15484
pairs hard101 icu_desktop total=5050 different=639
pairs hard101 icu_android total=5050 different=0
pairs hard101 desktop_android total=5050 different=639
pairs hard331 icu_desktop total=54615 different=6894
pairs hard331 icu_android total=54615 different=0
pairs hard331 desktop_android total=54615 different=6894
pairs hard101 icu_icu4j total=5050 different=0
pairs hard101 android_icu4j total=5050 different=0
pairs hard331 icu_icu4j total=54615 different=0
pairs hard331 android_icu4j total=54615 different=0
versions icu4j=79.1.0.0 unicode=18.0.0.0
image final_digest=sha256:936751d7ae4181e46829459a03ccaf3ec5cc02bea95cd192bd0f950ac902f5e2 base_digest=sha256:ccfae861f82927ce23c8892dc3f5708b43643437be580b2260236c890e0b47dd final_id=f38274c51fa776bc178614c5f23063f59969aceefb867e7e2d9a1352e0c14ec6
# figures:end
```

```text
# Documentation extracts in this evidence folder
# quotes:begin
icu4x-data-management.txt	Data generation is done using the icu4x-datagen tool, which pulls in data from Unicode’s Common Locale Data Repository (CLDR) and from ICU4C releases to generate ICU4X data.
icu4x-data-management.txt	Once we have generated the data, we need to instruct ICU4X to use it. To do this, set the ICU4X_DATA_DIR during the compilation of your app:
icu4x-data-management.txt	This will replace the data that’s bundled in ICU4X by your own. It should result in a smaller binary, as we’re including only a single locale.
android-internationalization.txt	Table 3. ICU and CLDR versions used in Android versions from Android 7.0 (API level 24) through Android 15 (API level 35).
android-internationalization.txt	Android 8.0 - 8.1 (API levels 26 - 27) 58.2 30.0.3 9.0
android-internationalization.txt	Use the VersionInfo.ICU_VERSION API (available since Android 7.0) to obtain the ICU version information at runtime.
android-17-beta2-blog.txt	ICU 78 and Unicode 17 support Core internationalization libraries have been updated to ICU 78, expanding support for new scripts, characters, and emoji blocks, and enabling direct formatting of time objects.
# quotes:end
```

## 1. What ICU4X costs against what ships

All three arms ran over the generated titles,
with the desktop `ordering_key` shortcut and the Android ASCII shortcut included.
The desktop control spread was 13.18 percent for key generation,
11.78 percent for sort 500,
and 8.82 percent for sort 100,000.
Against that control,
ICU4X's same-round ratios were:
- Key generation of 1,000,000 titles:
  2.4468 to 2.7985,
  median 2.6220,
  every end above the control's 1.1318 spread.
  Absolute medians:
  desktop 201.290 ms,
  ICU4X 523.903 ms,
  Android 238.441 ms.
- Sort of the chosen 500 titles with keys included:
  2.3012 to 2.6594,
  median 2.4600,
  every end above the control's 1.1178 spread.
  Absolute medians:
  desktop 0.105 ms,
  ICU4X 0.268 ms,
  Android 0.354 ms.
- Sort of 100,000 titles with keys included:
  2.0064 to 2.6790,
  median 2.0766,
  every end above the control's 1.0882 spread.
  Absolute medians:
  desktop 29.191 ms,
  ICU4X 60.789 ms,
  Android 88.663 ms.

Against the Android shipped arm,
ICU4X's ratios were 2.0537 to 2.3683 (median 2.1520) for key generation,
0.6143 to 0.7955 (median 0.7824) for sort 500,
and 0.4876 to 0.8620 (median 0.7000) for sort 100,000.
For sort 500 and sort 100,000 the upper end of that ratio range lies inside Android's own
1.3874 and 1.5136 spreads at the reciprocal comparison,
while the lower end lies outside both.
Android's ratios to the desktop control were 1.1730 to 1.2487 for key generation,
3.0273 to 3.8382 for sort 500,
and 2.6249 to 4.2590 for sort 100,000,
all above the desktop spreads.
The Android sort is slower than desktop and ICU4X on these mixed titles because comparing an
ASCII name with a non-ASCII name builds an ICU4J `CollationKey` for both names.
The first record's ratios are not comparable directly:
it used `collation_key` without the desktop ASCII shortcut,
longer path strings instead of titles,
and a different 500 sample.
With the shipped shortcuts on titles,
ICU4X's cost against desktop is higher than the first record's ratios.

## 2. ICU4X with the data of the root order only

The root-order-only build added:
- `x86_64-unknown-linux-gnu`:
  552,240 bytes with ICU4X against 271,048 without,
  a difference of 281,192 bytes,
  beside the full-data difference of 1,217,392 bytes.
- `aarch64-linux-android`:
  548,264 bytes with ICU4X against 277,936 without,
  a difference of 270,328 bytes,
  beside the full-data difference of 1,206,080 bytes.

Narrowing to root order cut the added bytes by 936,200 on the host and 935,752 on Android.
The generated root data directory has 17 files and 864,888 bytes.
The order and key checksums were identical between full data and root-only data:
- 1,000,000 titles:
  key checksum `11519431623942498870` in both builds,
  order permutation equal.
- 101-name list:
  key checksum `6524465789725790178` in both builds,
  order permutation equal.
- 331-name list:
  key checksum `5787562602858210955` in both builds,
  order permutation equal.

The narrowing was done with `ICU4X_DATA_DIR` and datagen as ICU4X's documentation describes,
with the empty tailoring macro noted in the protocol for the unreachable tailoring marker.

## 3. The 331-name list on ICU4X against ICU4J

ICU4X and ICU4J agree on the 331-name list:
0 of 54,615 unordered pairs differ,
and 0 of 54,615 differ between Android's shortcut arm and raw ICU4J.
The same 331 list has 0 different pairs between ICU4X and the Android shortcut arm,
and the 101-name list also has 0 of 5,050 pairs differing.
No pair differs in item 3,
so item 4 has no differing-pair count to give for an item-3 pair.
This is agreement between ICU4X 2.4.1 and ICU4J 79.1,
both carrying CLDR 49 root data;
it is not a claim about ICU 58.2 or ICU 78 on an Android device.

## 4. How far two orders differ

Pair counts are unordered pairs of names whose relative order differs out of all pairs.
They replace position-difference counts,
which shifts inflate.
The examples below are copied from the `MOVE` lines of `measurements-3.txt`,
where a space is written `\u{20}` and other non-ASCII characters use `\u{...}`.

Desktop's key against ICU4X:
- On the 101-name list:
  639 of 5,050 pairs differ,
  the same pairs as desktop against ICU4J and Android.
- On the 331-name list:
  6,894 of 54,615 pairs differ,
  the same pairs as desktop against ICU4J and Android.
- On the chosen 500 generated titles:
  4 of 124,750 pairs differ.
- On the first 100,000 generated titles:
  15,484 of 4,999,950,000 pairs differ.
- On the 1,000,000 generated titles:
  2,970,878 of 499,999,500,000 pairs differ.

Kinds of names that move,
with one example each:
- Leading ASCII punctuation against a plain name:
  `~Name` against `Name` on the 101 list,
  ICU4X puts `~Name` first,
  desktop puts `Name` first.
- Leading punctuation against the same name without it:
  `{song` against `song` on the 331 list,
  ICU4X puts `{song` first,
  desktop puts `song` first.
- Trailing space:
  `ø` against `song\u{20}` on the 331 list,
  ICU4X puts `ø` first,
  desktop puts `song\u{20}` first.
- Typographic punctuation:
  `\u{2018}song` against `a` on the 331 list,
  ICU4X puts `\u{2018}song` first,
  desktop puts `a` first.
- Emoji:
  `\u{1F600}\u{20}song` against `a` on the 331 list,
  ICU4X puts `\u{1F600}\u{20}song` first,
  desktop puts `a` first.
- Fullwidth Latin letter:
  `\u{FF21}` against `\u{C9}` on the 101 list,
  ICU4X puts `\u{FF21}` first,
  desktop puts `\u{C9}` first.
- Fullwidth digit:
  `\u{FF11}` against `a` on the 331 list,
  ICU4X puts `\u{FF11}` first,
  desktop puts `a` first.
- Fullwidth punctuation:
  `\u{FF01}` against `a` on the 331 list,
  ICU4X puts `\u{FF01}` first,
  desktop puts `a` first.
- Ideographic space:
  `\u{3000}Song` against `a` on the 331 list,
  ICU4X puts `\u{3000}Song` first,
  desktop puts `a` first.
- Halfwidth katakana:
  `\u{FF71}` against `\u{304B}` on the 101 list,
  ICU4X puts `\u{FF71}` first,
  desktop puts `\u{304B}` first.
- Prolonged sound mark:
  `\u{30FC}` against `\u{C9}` on the 101 list,
  ICU4X puts `\u{30FC}` first,
  desktop puts `\u{C9}` first.
- Non-decomposing letter:
  `\u{E6}` against `\u{C9}` on the 101 list,
  ICU4X puts `\u{E6}` first,
  desktop puts `\u{C9}` first.
- Accented word:
  `\u{141}\u{F3}d\u{17A}` against `Song` on the 331 list,
  ICU4X puts `\u{141}\u{F3}d\u{17A}` first,
  desktop puts `Song` first.
- Hangul,
  Han and Cyrillic names beside a non-decomposing letter:
  `\u{E6}` against `A\u{AC00}`,
  `A\u{6D77}` and `A\u{44F}` on the 331 list,
  ICU4X puts `\u{E6}` first in each pair,
  desktop puts the Hangul,
  Han or Cyrillic name first.
- Generated titles mixing hiragana and katakana:
  `131\u{20}\u{30A2}\u{30B5}\u{6D77}\u{20}Zuquin\u{20}Tekyrquin`
  against `131\u{20}\u{305F}\u{30B5}\u{20}Quinquin\u{20}Quinvenmo` on the chosen 500 sample,
  ICU4X puts the katakana-starting title first,
  desktop puts the hiragana-starting title first.

## What Android's documentation says

- Lowest supported release,
  minSdk 26:
  Android's "Unicode and internationalization support" page,
  table 3,
  at
  <https://developer.android.com/guide/topics/resources/internationalization> gives the row
  "Android 8.0 - 8.1 (API levels 26 - 27) 58.2 30.0.3 9.0" under columns Platform,
  ICU,
  CLDR and Unicode.
  That is ICU 58.2,
  CLDR 30.0.3,
  and Unicode 9.0 at API levels 26 and 27.
  The page states that `VersionInfo.ICU_VERSION` reports the ICU version at runtime and
  was available since Android 7.0.
  The extract is in `android-internationalization.txt`.
- Newest release,
  Android 17:
  the internationalization page's table 3 stops at Android 15 (API level 35).
  Android's official Developers Blog post "The Second Beta of Android 17" at
  <https://android-developers.googleblog.com/2026/02/the-second-beta-of-android-17.html> has the heading
  "ICU 78 and Unicode 17 support" and says:
  "Core internationalization libraries have been updated to ICU 78,
  expanding support for new scripts,
  characters,
  and emoji blocks,
  and enabling direct formatting of time objects."
  That gives ICU 78 and Unicode 17 for Android 17.
  The extract is in `android-17-beta2-blog.txt`.
- What reading a device or emulator would add:
  `VersionInfo.ICU_VERSION`,
  `UCharacter.getUnicodeVersion()`,
  and the CLDR version reported on API 26 and on Android 17 would replace documentation
  claims with the actual platform values;
  sorting both hard-case lists and generated titles with `railCollator()` on those images
  would show how far ICU 58.2 and ICU 78 orders are from ICU4X 2.4.1,
  which ICU4J 79.1 cannot show for a device,
  and whether `AsciiCollation.usable` stays true on each platform;
  a phone run would also give timing and memory that this host container cannot.

## What could not be measured

- No Android device or emulator was read.
  ICU 58.2 and ICU 78 were taken from documentation,
  and ICU4J 79.1 on a JVM stood in for Android's platform collator.
- The 331 list showed no difference between ICU4X and ICU4J,
  so no moving-name examples exist for an item-3 differing pair.
- Root-order-only data used ICU4X's documented `ICU4X_DATA_DIR` and datagen path,
  with the tailoring provider replaced by an empty macro because datagen still writes
  unreachable `und` script tailoring;
  upstream datagen alone did not produce a directory without that file.
- The 500-title sample has only 4 reversed pairs between desktop and ICU4X,
  because most generated titles order alike under those two;
  ICU4X and Android agree on every pair of that sample.
- No phone timing,
  memory,
  APK or app binary size,
  allocation count,
  Windows GNU or macOS build,
  upstream conformance suite,
  or feruca comparison was measured.
  Timing is in a 2-CPU host container with generated titles only.

## Disagreements with the brief

- The brief asks for ICU4X with "the data of the root order only";
  datagen with all required markers and `--locales @und` still writes `und` script
  tailoring data that the root collator never loads,
  so the build replaces only that tailoring provider with an empty macro to reach root-only bytes.
- The brief asks for Android's documentation at the newest release;
  the internationalization page's table 3 ends at Android 15 (API level 35),
  so the Android 17 passage comes from Android's official Developers Blog post and is recorded with its address.
- The brief names the 101-name and 331-name lists;
  both were used,
  and the 331 list was also run on raw ICU4J without the Android shortcut to answer item 3 directly.
- The prior round's evidence `Cargo.lock` starts with a stray `Running as unit: ...` line and does not parse as TOML;
  this round's measuring program copy drops that line and builds with the clean lock.

## Checks

- Figure and quotation check:
  `python3 doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20-evidence/scripts-that-check-the-figures/verify-report-figures.py`
  passed;
  its last lines are in `scripts-that-check-the-figures/verify-report-figures-pass.txt`.
- Repository linter:
  `/home/user/Monochromatic/.cache/chromapm-bin/monochromatic-lint` on this file and the evidence folder reported no finding.
  `pandoc --from=gfm --to=html5` rendered this file and the evidence README,
  and both renders were read.
- Generated-file check:
  `pants --no-pantsd export-codegen //:check.files` reported `check-clean` with `drifted: 0`,
  after `file-enforcer write` refreshed two ignored `.cache/path` files.
- The container image `localhost/icu-collator-against-ships-20261220:latest` was removed after the runs,
  and no measurement process or transient unit from this run was left.
- `origin/main` was merged again before this record was committed,
  and the figure check,
  linter,
  render and generated-file check were rerun.

[first-record]: measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md
[icu4x-evidence]: evidence-on-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md
[evidence]: measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20-evidence/README.md
