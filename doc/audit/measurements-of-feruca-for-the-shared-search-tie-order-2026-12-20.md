# Measurements of feruca for the shared Search tie order (2026-12-20)

Not final and not approved.
No recommendation is made and no candidate is ranked in this file.
A later round writes the vet report and ranking from both candidate measurements.
Only the project declares work complete (rule `SGO`).

## What was done, checked and left open

- Status:
  unapproved and non-final.
- Author and checker:
  this Pi run,
  `pi-measure-feruca-for-the-shared-search-tie-order`,
  wrote and checked this file.
- No independent reviewer read this file,
  and no owner acceptance or rejection was received.
- Done:
  read the governing skill,
  the owner answer record,
  the feruca source evidence and its execution manifest,
  the desktop `collation_key` and scale-library generator,
  and the Android `railCollator()` source;
  verified the published feruca crate archive checksum and source equality with the tag;
  vendored the dependency crates and pinned versions;
  copied the repository-pinned Rust toolchain,
  a JDK,
  the NDK LLVM toolchain,
  and ICU4J 79.1 into an image with no host mounts;
  built the size library for the host and `aarch64-linux-android` targets,
  the measurement binary,
  and the Java ICU4J measurement class in that image;
  ran the size,
  speed,
  order,
  concurrency,
  and input generation measurements inside capped,
  network-disabled containers;
  and wrote the hard-case list beside this file.
- Checked:
  file hashes,
  the crate archive checksum,
  the image digest,
  the generator copy hash,
  and every reported figure with the verification script named in section "Verification of figures".
- Left open:
  no Android device or emulator was read;
  the Android ICU and CLDR versions are not known from a device;
  ICU4J 79.1 with root locale at `PRIMARY` strength and canonical decomposition stands in for Android,
  as the brief requires;
  the feruca upstream test suite,
  conformance suite,
  and benchmark were not run;
  no Windows or macOS target size was measured;
  no allocation count or memory measurement was made;
  and the search applications themselves were not run with either collator.
- Steps left:
  the other candidate measurement run;
  the vet report and ranking;
  and the owner decision on the shared tie order.

## Context and protocol as run

- Tree read:
  branch `docs/audit-measure-feruca-for-the-shared-search-tie-order`,
  commit `7623fe0aec8ae3eeab29734279c1eaf555c3d3ba` at `2026-12-20T10:19:31-05:00`.
  Before this file's commit,
  `origin/main` was merged;
  the source paths cited here are the merged tree's paths,
  and the copied `collation_key` text and generator file matched the measurement tree.
- Measurements ran on 2026-12-20;
  metadata was recorded at `2026-12-20T10:42:52-05:00`.
- Candidate:
  feruca `0.13.0`,
  `https://github.com/theodore-s-beers/feruca`,
  release tag `v0.13.0`,
  commit `5ac1de908474d1e986d023d38b160909ac699158`.
  The clone used `gh repo clone theodore-s-beers/feruca <scratch>/feruca -- --depth 1 --branch v0.13.0`,
  with `git remote set-url --push origin DISABLED`;
  this is a process record,
  not a source reference.
  The published crate archive downloaded from crates.io had SHA-256
  `f10c49eaccd4ee15394467c54ed0634bb8110afff58f6b6ba20101892190360f`;
  `diff -rq` between its `src` and the tag clone's `src` printed nothing.
  The measurement build used that published crate directory with its `Cargo.lock`,
  pinned in the harness lock to `bstr 1.13.1`,
  `postcard 1.1.3`,
  `serde 1.0.230`,
  `cobs 0.3.0`,
  `thiserror 2.0.21`,
  `unicode-normalization 0.1.26`,
  and `tinyvec 1.13.3`.
- Toolchain and runtime:
  the repository-pinned Rust toolchain `nightly-2026-12-20` (`rustc 1.103.0-nightly (1e69bab43 2026-12-19)`,
  `cargo 1.103.0-nightly (27b02cce6 2026-12-18)`),
  OpenJDK `21.0.13.1`,
  Android NDK LLVM clang `21.0.0` from NDK `30.0.16248370`,
  and ICU4J `79.1` jar SHA-256 `28b292e60d0d00c496bae88a15b2615f89f781be13670aeac9dc90f189570e07`.
  ICU4J reported ICU `79.1.0.0`,
  CLDR `49.0.0.0`,
  UCA `18.0.0.0`,
  and Unicode `18.0.0.0` (raw log `keep/raw/icu-version-attempt-4.log`).
- Host:
  Linux x86-64 CachyOS;
  `nproc` prints `2`.
  The host is shared with other work;
  the container was capped to two CPUs
  and all ratios are to the desktop arm in the same interleaved round.
- Container:
  base `docker.io/cachyos/cachyos-v4:latest`
  image ID `0ea3e31874ba3bbdb924f792f5bbd4499b315e454b1d05984966fe8b49021c8d`,
  digest `sha256:ccfae861f82927ce23c8892dc3f5708b43643437be580b2260236c890e0b47dd`;
  measurement image `localhost/feruca-measure-2026-12-20:latest`
  image ID `dbd1cfe9521f8f881ca0761a9bb3211b84c8a9211ce08bc3439cc51ff06fb757`,
  digest `sha256:3f0c77fd6f4bcfae3058b063e419ccd5da6954621acb091bb2ceafc52b46f822`,
  size `5782628731` bytes.
  Inputs were copied into the image;
  no host path was mounted.
- Today's desktop order measured:
  `collation_key` copied exactly from the function at `package/music-player/search-core/src/folder_rail.rs:31-39`;
  on 2026-12-20 it moved from `package/music-player/desktop-app/src/folder_rail.rs:221-230`,
  the measurement tree's path;
  it uses `unicode_normalization::char::is_combining_mark` as the source imports it.
  The search index's `ordering_key` in `package/music-player/search-core/src/search_index_rank.rs:139-143`
  has an ASCII fast path returning `to_ascii_lowercase`;
  that is order-identical to `collation_key` for ASCII names,
  while the timing here uses `collation_key` as the brief names it.
- Today's Android order modeled:
  ICU4J root collator `Collator.getInstance(ULocale.ROOT)` with `PRIMARY` strength and `CANONICAL_DECOMPOSITION`,
  matching `railCollator()` in `FolderRail.kt:266-270`.
  No Android device was read;
  ICU4J on the JVM is the stand-in.
- Candidate settings measured:
  `Collator::default()`,
  which is CLDR root tailoring,
  shifted variable handling (`shifting = true`),
  and byte-value tiebreak (`tiebreak = true`).
  The candidate exposes no strength setting and no sort key,
  and `collate` takes `&mut self`.
- Generated names:
  `build_library(1000, 1000)` from `package/music-player/desktop-app/src/scale_library_tests.rs`,
  copied byte-for-byte with SHA-256 `bb5e5a5a57e4334a5b05e2196b8171a69c5a6936413b7a76e39c56a2a0df5a6e`.
  `measure gen` reported `generated=1000000 hard=331 total=1000331`.
- Hard-case list:
  `doc/audit/hard-cases-for-the-shared-search-tie-order-2026-12-20.txt`,
  SHA-256 `61f14fb2661cf1393bdf63b4b3889c721cf7bb43cd0751beddaa5bd8623d8cba`;
  it covers letters with marks,
  letters with no decomposition (`ß`,
  `æ`,
  `ø`,
  `ł`),
  upper and lower case,
  hiragana beside katakana,
  halfwidth beside fullwidth,
  Han,
  Cyrillic with `ё`,
  Hangul,
  digits,
  and punctuation and spaces at the start of a name.

## Size

The size probe is a `cdylib` crate named `collation_probe` exposing one exported C function,
`compare_names(a_ptr, a_len, b_ptr, b_len)`,
built with the release profile both apps use:
`strip = "symbols"`,
`lto = "fat"`,
and `codegen-units = 1`.
With feature `feruca` the function compares the two names through a per-thread `RefCell<feruca::Collator>`;
without the feature the same function compares the two byte slices by `Ord` and has no candidate dependency.
The host target is `x86_64-unknown-linux-gnu`;
the Android target is `aarch64-linux-android` at API 26,
linked with the copied NDK clang `aarch64-linux-android26-clang`.
The NDK was copied into the image,
so the Android target was built;
no Android system library outside the NDK was used.
Commands,
run in the image build (`keep/logs/image-build-attempt-2.log`):
```sh
# Containerfile (RUN for size probe)
cargo build --release --offline --target x86_64-unknown-linux-gnu --features feruca \
  --target-dir /work/targets/size-host-candidate
cargo build --release --offline --target x86_64-unknown-linux-gnu \
  --target-dir /work/targets/size-host-baseline
cargo build --release --offline --target aarch64-linux-android --features feruca \
  --target-dir /work/targets/size-android-candidate
cargo build --release --offline --target aarch64-linux-android \
  --target-dir /work/targets/size-android-baseline
stat -c '%s %n' /work/size-out/host-candidate.so \
  /work/size-out/host-baseline.so /work/size-out/android-candidate.so \
  /work/size-out/android-baseline.so
```
The size script `keep/raw/sizes.log` reran the `stat` and `sha256sum` lines inside the container:

- Host `x86_64-unknown-linux-gnu`:
  baseline `270776` bytes,
  candidate `2088344` bytes,
  difference `+1817568` bytes.
- Android `aarch64-linux-android`:
  baseline `277672` bytes,
  candidate `2088424` bytes,
  difference `+1810752` bytes.
The difference is candidate size minus baseline size.

## Speed

All speed figures come from `keep/raw/timing.log`,
produced inside the container by `/work/scripts/timing.sh`,
with the host command:
```sh
# run-in-container.sh
podman run --rm --network=none --cpus=2 --memory=4g --pids-limit=2048 \
  --blkio-weight 10 localhost/feruca-measure-2026-12-20:latest \
  bash /work/scripts/timing.sh
```
Inside that script each measurement ran after reading the input file and one warmup call,
so input reading,
process startup,
and table initialization are outside the timer.
The desktop and ICU4J arms build all keys for the one-million task;
the feruca arm has no key,
so its one-million task sorts the names pairwise with one `Collator`.
For the 500-name and 100,000-name sort tasks,
the sorted sets are the first 500 and first 100,000 generated names;
they tie on every search field other than the name,
and the desktop and ICU4J arms compare precomputed keys while the feruca arm compares pairwise.
The inner commands were:
```sh
# /work/scripts/timing.sh (arm commands)
measure key-desktop /work/names.txt 1000000
measure sort-feruca /work/names.txt 1000000
java -Xmx2g -cp /work/java-classes:/opt/icu4j.jar MeasureIcu key /work/names.txt 1000000
measure sort-desktop /work/names.txt 500
measure sort-feruca /work/names.txt 500
java -Xmx2g -cp /work/java-classes:/opt/icu4j.jar MeasureIcu sort /work/names.txt 500
measure sort-desktop /work/names.txt 100000
measure sort-feruca /work/names.txt 100000
java -Xmx2g -cp /work/java-classes:/opt/icu4j.jar MeasureIcu sort /work/names.txt 100000
```

### Spread first

The desktop key arm on one million names was run seven times on unchanged input before the interleaved rounds:
minimum `492.672` ms,
median `503.390` ms,
maximum `522.157` ms,
spread `5.86` percent of the median
(raw lines `spread round=1` to `spread round=7` in `keep/raw/timing.log`).
A difference inside that spread is reported here as noise.

### One million generated names

- Desktop key making:
  median `524.370` ms,
  range `494.020` to `564.731` ms.
- feruca sort:
  median `1036.968` ms,
  range `1020.428` to `1114.636` ms;
  ratio to desktop key:
  median `1.946`,
  range `1.836` to `2.256`.
- ICU4J key making:
  median `482.551` ms,
  range `442.453` to `484.575` ms;
  ratio to desktop key:
  median `0.858`,
  range `0.844` to `0.977`.
Rounds:
  three interleaved rounds.

### Sort of 500 names

- Desktop key sort:
  median `13.7` us,
  range `12.5` to `15.3` us.
- feruca sort:
  median `604.4` us,
  range `563.3` to `1446.9` us;
  ratio to desktop key sort:
  median `44.832`,
  range `39.580` to `105.925`.
- ICU4J sort:
  median `284.5` us,
  range `273.6` to `327.2` us;
  ratio to desktop key sort:
  median `21.033`,
  range `19.330` to `25.300`.
Rounds:
  seven interleaved rounds.
The highest feruca round is `1446.9` us,
a first-round outlier;
  the other rounds lie in `563.3` to `604.4` us (see `keep/raw/timing.log`),
  and the range includes the outlier.

### Sort of 100,000 names

- Desktop key sort:
  median `5.153` ms,
  range `4.780` to `6.100` ms.
- feruca sort:
  median `41.128` ms,
  range `37.978` to `46.913` ms;
  ratio to desktop key sort:
  median `7.799`,
  range `6.840` to `8.046`.
- ICU4J sort:
  median `8.389` ms,
  range `6.705` to `11.797` ms;
  ratio to desktop key sort:
  median `1.641`,
  range `1.307` to `2.289`.
Rounds:
  seven interleaved rounds.
Absolute times are context only;
  the ratios and their ranges are the comparisons.
The missing sort key costs the feruca ratios to the desktop key sort reported in
section "Sort of 500 names" and section "Sort of 100,000 names".

## Order

The combined input is the one million generated names followed by the hard-case list,
sorted stably by each of the three orders:
desktop key string,
feruca `Collator::default()` pairwise,
and ICU4J `CollationKey`.
The commands were (`/work/scripts/order.sh`,
raw log `keep/raw/order.log`):
```sh
# /work/scripts/order.sh
measure order-desktop /work/names.txt /work/order-combined-desktop.txt
measure order-feruca /work/names.txt /work/order-combined-feruca.txt
java -Xmx2g -cp /work/java-classes:/opt/icu4j.jar MeasureIcu order /work/names.txt /work/order-combined-icu4j.txt
measure compare /work/names.txt /work/order-combined-feruca.txt \
  /work/order-combined-desktop.txt /work/hard-cases.txt feruca desktop
measure compare /work/names.txt /work/order-combined-feruca.txt \
  /work/order-combined-icu4j.txt /work/hard-cases.txt feruca icu4j
measure compare /work/names.txt /work/order-combined-desktop.txt \
  /work/order-combined-icu4j.txt /work/hard-cases.txt desktop icu4j
```
Positions are 1-based in the combined sorted order of all names.
Names at a different position between each pair of orders:

- feruca versus desktop:
  `compare a=feruca b=desktop total=1000331 different=1000331 hard_total=331 hard_different=331`.
- feruca versus ICU4J:
  `compare a=feruca b=icu4j total=1000331 different=813910 hard_total=331 hard_different=226`.
- desktop versus ICU4J:
  `compare a=desktop b=icu4j total=1000331 different=1000329 hard_total=331 hard_different=329`.

The hard cases that differ,
with their positions in the two orders,
are listed under the heading named for each pair in this section.

### Hard cases differing between feruca and desktop

```text
# keep/analysis/combined-compare-feruca-desktop-hard.txt
hard_different name="a" pos_feruca=98000 pos_desktop=127117
hard_different name="A" pos_feruca=98002 pos_desktop=127118
hard_different name="aa" pos_feruca=98019 pos_desktop=127135
hard_different name="aA" pos_feruca=98020 pos_desktop=127136
hard_different name="Aa" pos_feruca=98021 pos_desktop=127137
hard_different name="AA" pos_feruca=98022 pos_desktop=127138
hard_different name="alpha" pos_feruca=98028 pos_desktop=127140
hard_different name="Alpha" pos_feruca=98029 pos_desktop=127141
hard_different name="ALPHA" pos_feruca=98030 pos_desktop=127142
hard_different name="apple" pos_feruca=98034 pos_desktop=127146
hard_different name="Apple" pos_feruca=98035 pos_desktop=127147
hard_different name="APPLE" pos_feruca=98036 pos_desktop=127148
hard_different name="banana" pos_feruca=143634 pos_desktop=170804
hard_different name="Banana" pos_feruca=143635 pos_desktop=170805
hard_different name="BANANA" pos_feruca=143636 pos_desktop=170806
hard_different name="Song" pos_feruca=638361 pos_desktop=643174
hard_different name="song" pos_feruca=638356 pos_desktop=643175
hard_different name="SONG" pos_feruca=638364 pos_desktop=643176
hard_different name="e" pos_feruca=228042 pos_desktop=248419
hard_different name="é" pos_feruca=228044 pos_desktop=248420
hard_different name="è" pos_feruca=228047 pos_desktop=248421
hard_different name="ê" pos_feruca=228049 pos_desktop=248422
hard_different name="ë" pos_feruca=228051 pos_desktop=248423
hard_different name="É" pos_feruca=228046 pos_desktop=248424
hard_different name="È" pos_feruca=228048 pos_desktop=248425
hard_different name="Ê" pos_feruca=228050 pos_desktop=248426
hard_different name="Ë" pos_feruca=228052 pos_desktop=248427
hard_different name="e\u{301}" pos_feruca=228043 pos_desktop=248428
hard_different name="E\u{301}" pos_feruca=228045 pos_desktop=248429
hard_different name="á" pos_feruca=98004 pos_desktop=127119
hard_different name="à" pos_feruca=98006 pos_desktop=127120
hard_different name="â" pos_feruca=98009 pos_desktop=127121
hard_different name="ä" pos_feruca=98013 pos_desktop=127122
hard_different name="ã" pos_feruca=98015 pos_desktop=127123
hard_different name="å" pos_feruca=98011 pos_desktop=127124
hard_different name="ā" pos_feruca=98018 pos_desktop=127125
hard_different name="ă" pos_feruca=98008 pos_desktop=127126
hard_different name="ą" pos_feruca=98017 pos_desktop=127127
hard_different name="Á" pos_feruca=98005 pos_desktop=127128
hard_different name="À" pos_feruca=98007 pos_desktop=127129
hard_different name="Â" pos_feruca=98010 pos_desktop=127130
hard_different name="Ä" pos_feruca=98014 pos_desktop=127131
hard_different name="Ã" pos_feruca=98016 pos_desktop=127132
hard_different name="Å" pos_feruca=98012 pos_desktop=127133
hard_different name="c" pos_feruca=181467 pos_desktop=205727
hard_different name="ç" pos_feruca=181470 pos_desktop=205728
hard_different name="ć" pos_feruca=181468 pos_desktop=205729
hard_different name="č" pos_feruca=181469 pos_desktop=205730
hard_different name="Ç" pos_feruca=181471 pos_desktop=205731
hard_different name="n" pos_feruca=453029 pos_desktop=465644
hard_different name="ñ" pos_feruca=453031 pos_desktop=465645
hard_different name="ń" pos_feruca=453030 pos_desktop=465646
hard_different name="Ñ" pos_feruca=453032 pos_desktop=465647
hard_different name="o" pos_feruca=453037 pos_desktop=465652
hard_different name="ó" pos_feruca=453038 pos_desktop=465653
hard_different name="ò" pos_feruca=453040 pos_desktop=465654
hard_different name="ô" pos_feruca=453041 pos_desktop=465655
hard_different name="ö" pos_feruca=453042 pos_desktop=465656
hard_different name="õ" pos_feruca=453044 pos_desktop=465657
hard_different name="ø" pos_feruca=453045 pos_desktop=813946
hard_different name="œ" pos_feruca=453047 pos_desktop=813954
hard_different name="Ó" pos_feruca=453039 pos_desktop=465658
hard_different name="Ö" pos_feruca=453043 pos_desktop=465659
hard_different name="Ø" pos_feruca=453046 pos_desktop=813947
hard_different name="Œ" pos_feruca=453048 pos_desktop=813955
hard_different name="u" pos_feruca=686883 pos_desktop=689756
hard_different name="ú" pos_feruca=686884 pos_desktop=689757
hard_different name="ù" pos_feruca=686886 pos_desktop=689758
hard_different name="û" pos_feruca=686887 pos_desktop=689759
hard_different name="ü" pos_feruca=686889 pos_desktop=689760
hard_different name="ǔ" pos_feruca=686888 pos_desktop=689761
hard_different name="ǖ" pos_feruca=686891 pos_desktop=689762
hard_different name="Ú" pos_feruca=686885 pos_desktop=689763
hard_different name="Ü" pos_feruca=686890 pos_desktop=689764
hard_different name="y" pos_feruca=731512 pos_desktop=733415
hard_different name="ý" pos_feruca=731513 pos_desktop=733416
hard_different name="ÿ" pos_feruca=731514 pos_desktop=733417
hard_different name="s" pos_feruca=590791 pos_desktop=597581
hard_different name="ś" pos_feruca=590792 pos_desktop=597582
hard_different name="š" pos_feruca=590793 pos_desktop=597583
hard_different name="ß" pos_feruca=638369 pos_desktop=813938
hard_different name="z" pos_feruca=770315 pos_desktop=770278
hard_different name="ź" pos_feruca=770316 pos_desktop=770279
hard_different name="ż" pos_feruca=770318 pos_desktop=770280
hard_different name="ž" pos_feruca=770317 pos_desktop=770281
hard_different name="d" pos_feruca=181477 pos_desktop=205737
hard_different name="ď" pos_feruca=181478 pos_desktop=205738
hard_different name="đ" pos_feruca=181479 pos_desktop=813951
hard_different name="l" pos_feruca=304683 pos_desktop=324090
hard_different name="ł" pos_feruca=304686 pos_desktop=813952
hard_different name="ĺ" pos_feruca=304684 pos_desktop=324091
hard_different name="ľ" pos_feruca=304685 pos_desktop=324092
hard_different name="t" pos_feruca=638375 pos_desktop=643188
hard_different name="ť" pos_feruca=638376 pos_desktop=643189
hard_different name="ţ" pos_feruca=638377 pos_desktop=643190
hard_different name="Café" pos_feruca=181476 pos_desktop=205732
hard_different name="Cafe" pos_feruca=181472 pos_desktop=205733
hard_different name="CAFE" pos_feruca=181473 pos_desktop=205734
hard_different name="café" pos_feruca=181474 pos_desktop=205735
hard_different name="Cafe\u{301}" pos_feruca=181475 pos_desktop=205736
hard_different name="naïve" pos_feruca=453035 pos_desktop=465648
hard_different name="naive" pos_feruca=453033 pos_desktop=465649
hard_different name="NAIVE" pos_feruca=453034 pos_desktop=465650
hard_different name="naïveté" pos_feruca=453036 pos_desktop=465651
hard_different name="Ångström" pos_feruca=98032 pos_desktop=127143
hard_different name="angstrom" pos_feruca=98031 pos_desktop=127144
hard_different name="ÅNGSTRÖM" pos_feruca=98033 pos_desktop=127145
hard_different name="ẞ" pos_feruca=638370 pos_desktop=813939
hard_different name="æ" pos_feruca=98023 pos_desktop=813940
hard_different name="Æ" pos_feruca=98024 pos_desktop=813941
hard_different name="ð" pos_feruca=181480 pos_desktop=813944
hard_different name="Ð" pos_feruca=181481 pos_desktop=813945
hard_different name="þ" pos_feruca=813969 pos_desktop=813949
hard_different name="Þ" pos_feruca=813970 pos_desktop=813950
hard_different name="straße" pos_feruca=638373 pos_desktop=643186
hard_different name="strasse" pos_feruca=638371 pos_desktop=643184
hard_different name="Straße" pos_feruca=638374 pos_desktop=643187
hard_different name="STRASSE" pos_feruca=638372 pos_desktop=643185
hard_different name="Æther" pos_feruca=98027 pos_desktop=813942
hard_different name="æther" pos_feruca=98026 pos_desktop=813943
hard_different name="Aether" pos_feruca=98025 pos_desktop=127139
hard_different name="Øresund" pos_feruca=496700 pos_desktop=813948
hard_different name="oresund" pos_feruca=496699 pos_desktop=507370
hard_different name="Łódź" pos_feruca=342518 pos_desktop=813953
hard_different name="lodz" pos_feruca=342517 pos_desktop=359983
hard_different name="あ" pos_feruca=893554 pos_desktop=893543
hard_different name="ア" pos_feruca=893555 pos_desktop=957581
hard_different name="あい" pos_feruca=895502 pos_desktop=894515
hard_different name="アイ" pos_feruca=895503 pos_desktop=965344
hard_different name="あア" pos_feruca=893561 pos_desktop=898396
hard_different name="い" pos_feruca=911994 pos_desktop=901307
hard_different name="イ" pos_feruca=911995 pos_desktop=968255
hard_different name="か" pos_feruca=914906 pos_desktop=904218
hard_different name="カ" pos_feruca=914907 pos_desktop=968256
hard_different name="さ" pos_feruca=939163 pos_desktop=918771
hard_different name="サ" pos_feruca=939164 pos_desktop=977959
hard_different name="た" pos_feruca=966326 pos_desktop=936232
hard_different name="タ" pos_feruca=966327 pos_desktop=987660
hard_different name="な" pos_feruca=989609 pos_desktop=946903
hard_different name="ナ" pos_feruca=989610 pos_desktop=1000271
hard_different name="は" pos_feruca=1000281 pos_desktop=957574
hard_different name="ハ" pos_feruca=1000282 pos_desktop=1000272
hard_different name="ま" pos_feruca=1000286 pos_desktop=957576
hard_different name="マ" pos_feruca=1000287 pos_desktop=1000274
hard_different name="や" pos_feruca=1000293 pos_desktop=957577
hard_different name="ヤ" pos_feruca=1000294 pos_desktop=1000275
hard_different name="ら" pos_feruca=1000298 pos_desktop=957578
hard_different name="ラ" pos_feruca=1000299 pos_desktop=1000276
hard_different name="わ" pos_feruca=1000305 pos_desktop=957579
hard_different name="ワ" pos_feruca=1000306 pos_desktop=1000277
hard_different name="ん" pos_feruca=1000309 pos_desktop=957580
hard_different name="ン" pos_feruca=1000310 pos_desktop=1000278
hard_different name="が" pos_feruca=914909 pos_desktop=904219
hard_different name="ガ" pos_feruca=914910 pos_desktop=968257
hard_different name="ぱ" pos_feruca=1000284 pos_desktop=957575
hard_different name="パ" pos_feruca=1000285 pos_desktop=1000273
hard_different name="きゃ" pos_feruca=939161 pos_desktop=916830
hard_different name="キャ" pos_feruca=939162 pos_desktop=977958
hard_different name="ー" pos_feruca=6805 pos_desktop=1000279
hard_different name="ｱ" pos_feruca=893556 pos_desktop=1000310
hard_different name="ｶ" pos_feruca=914908 pos_desktop=1000312
hard_different name="ｻ" pos_feruca=939165 pos_desktop=1000313
hard_different name="ﾀ" pos_feruca=966328 pos_desktop=1000314
hard_different name="ﾊ" pos_feruca=1000283 pos_desktop=1000315
hard_different name="ﾏ" pos_feruca=1000288 pos_desktop=1000316
hard_different name="ﾐ" pos_feruca=1000289 pos_desktop=1000317
hard_different name="ﾑ" pos_feruca=1000290 pos_desktop=1000318
hard_different name="ﾒ" pos_feruca=1000291 pos_desktop=1000319
hard_different name="ﾓ" pos_feruca=1000292 pos_desktop=1000320
hard_different name="ﾔ" pos_feruca=1000295 pos_desktop=1000321
hard_different name="ﾕ" pos_feruca=1000296 pos_desktop=1000322
hard_different name="ﾖ" pos_feruca=1000297 pos_desktop=1000323
hard_different name="ﾗ" pos_feruca=1000300 pos_desktop=1000324
hard_different name="ﾘ" pos_feruca=1000301 pos_desktop=1000325
hard_different name="ﾙ" pos_feruca=1000302 pos_desktop=1000326
hard_different name="ﾚ" pos_feruca=1000303 pos_desktop=1000327
hard_different name="ﾛ" pos_feruca=1000304 pos_desktop=1000328
hard_different name="ﾜ" pos_feruca=1000307 pos_desktop=1000329
hard_different name="ｦ" pos_feruca=1000308 pos_desktop=1000309
hard_different name="ﾝ" pos_feruca=1000311 pos_desktop=1000330
hard_different name="！" pos_feruca=2 pos_desktop=1000302
hard_different name="!" pos_feruca=1 pos_desktop=4
hard_different name="？" pos_feruca=4 pos_desktop=1000305
hard_different name="?" pos_feruca=3 pos_desktop=123228
hard_different name="Ａ" pos_feruca=98003 pos_desktop=1000306
hard_different name="ａ" pos_feruca=98001 pos_desktop=1000307
hard_different name="１" pos_feruca=13600 pos_desktop=1000304
hard_different name="1" pos_feruca=13599 pos_desktop=38823
hard_different name="\u{3000}Song" pos_feruca=638358 pos_desktop=893542
hard_different name="!Song" pos_feruca=638359 pos_desktop=3886
hard_different name="！Song" pos_feruca=638360 pos_desktop=1000303
hard_different name="ＡSong" pos_feruca=143628 pos_desktop=1000308
hard_different name="A Song" pos_feruca=143627 pos_desktop=127134
hard_different name="ｱSong" pos_feruca=893560 pos_desktop=1000311
hard_different name="アSong" pos_feruca=893559 pos_desktop=957583
hard_different name="海" pos_feruca=1000324 pos_desktop=1000294
hard_different name="空" pos_feruca=1000328 pos_desktop=1000298
hard_different name="月" pos_feruca=1000322 pos_desktop=1000292
hard_different name="光" pos_feruca=1000316 pos_desktop=1000286
hard_different name="風" pos_feruca=1000331 pos_desktop=1000301
hard_different name="夜" pos_feruca=1000317 pos_desktop=1000287
hard_different name="漢字" pos_feruca=1000327 pos_desktop=1000297
hard_different name="日本語" pos_feruca=1000321 pos_desktop=1000291
hard_different name="一" pos_feruca=1000312 pos_desktop=1000282
hard_different name="二" pos_feruca=1000314 pos_desktop=1000284
hard_different name="三" pos_feruca=1000313 pos_desktop=1000283
hard_different name="人" pos_feruca=1000315 pos_desktop=1000285
hard_different name="山" pos_feruca=1000318 pos_desktop=1000288
hard_different name="川" pos_feruca=1000319 pos_desktop=1000289
hard_different name="日" pos_feruca=1000320 pos_desktop=1000290
hard_different name="本" pos_feruca=1000323 pos_desktop=1000293
hard_different name="語" pos_feruca=1000330 pos_desktop=1000300
hard_different name="海 Song" pos_feruca=1000326 pos_desktop=1000295
hard_different name="空 Song" pos_feruca=1000329 pos_desktop=1000299
hard_different name="е" pos_feruca=824643 pos_desktop=824628
hard_different name="ё" pos_feruca=824645 pos_desktop=824629
hard_different name="Е" pos_feruca=824644 pos_desktop=824630
hard_different name="Ё" pos_feruca=824646 pos_desktop=824631
hard_different name="ж" pos_feruca=824655 pos_desktop=824640
hard_different name="Ж" pos_feruca=824656 pos_desktop=824641
hard_different name="я" pos_feruca=893529 pos_desktop=893514
hard_different name="Я" pos_feruca=893530 pos_desktop=893515
hard_different name="и" pos_feruca=831447 pos_desktop=831432
hard_different name="й" pos_feruca=831448 pos_desktop=831433
hard_different name="еда" pos_feruca=824647 pos_desktop=824632
hard_different name="ёда" pos_feruca=824649 pos_desktop=824633
hard_different name="Еда" pos_feruca=824648 pos_desktop=824634
hard_different name="Ёда" pos_feruca=824650 pos_desktop=824635
hard_different name="елка" pos_feruca=824651 pos_desktop=824636
hard_different name="ёлка" pos_feruca=824653 pos_desktop=824637
hard_different name="Елка" pos_feruca=824652 pos_desktop=824638
hard_different name="Ёлка" pos_feruca=824654 pos_desktop=824639
hard_different name="все" pos_feruca=824641 pos_desktop=824626
hard_different name="всё" pos_feruca=824642 pos_desktop=824627
hard_different name="가" pos_feruca=893533 pos_desktop=893517
hard_different name="각" pos_feruca=893536 pos_desktop=893520
hard_different name="갂" pos_feruca=893538 pos_desktop=893522
hard_different name="나" pos_feruca=893539 pos_desktop=893523
hard_different name="낙" pos_feruca=893540 pos_desktop=893524
hard_different name="다" pos_feruca=893541 pos_desktop=893525
hard_different name="라" pos_feruca=893542 pos_desktop=893526
hard_different name="마" pos_feruca=893543 pos_desktop=893527
hard_different name="바" pos_feruca=893544 pos_desktop=893528
hard_different name="사" pos_feruca=893545 pos_desktop=893529
hard_different name="아" pos_feruca=893546 pos_desktop=893530
hard_different name="자" pos_feruca=893547 pos_desktop=893531
hard_different name="차" pos_feruca=893548 pos_desktop=893532
hard_different name="카" pos_feruca=893549 pos_desktop=893533
hard_different name="타" pos_feruca=893550 pos_desktop=893534
hard_different name="파" pos_feruca=893551 pos_desktop=893535
hard_different name="하" pos_feruca=893552 pos_desktop=893536
hard_different name="가 Song" pos_feruca=893535 pos_desktop=893518
hard_different name="각 Song" pos_feruca=893537 pos_desktop=893521
hard_different name="ㄱ" pos_feruca=893532 pos_desktop=1000280
hard_different name="ㅏ" pos_feruca=893553 pos_desktop=1000281
hard_different name="0" pos_feruca=13597 pos_desktop=38821
hard_different name="2" pos_feruca=23306 pos_desktop=48529
hard_different name="9" pos_feruca=91209 pos_desktop=116432
hard_different name="10" pos_feruca=13601 pos_desktop=38825
hard_different name="100" pos_feruca=13602 pos_desktop=38827
hard_different name="1 Song" pos_feruca=23305 pos_desktop=38824
hard_different name="2 Song" pos_feruca=33978 pos_desktop=48530
hard_different name="10 Song" pos_feruca=14574 pos_desktop=38826
hard_different name="01 Song" pos_feruca=13598 pos_desktop=38822
hard_different name="20" pos_feruca=23307 pos_desktop=48531
hard_different name="1000" pos_feruca=13603 pos_desktop=38828
hard_different name="Track 1" pos_feruca=686880 pos_desktop=689752
hard_different name="Track 2" pos_feruca=686882 pos_desktop=689755
hard_different name="Track 10" pos_feruca=686881 pos_desktop=689754
hard_different name="track 1" pos_feruca=686879 pos_desktop=689753
hard_different name="Track 01" pos_feruca=686878 pos_desktop=689751
hard_different name=" song" pos_feruca=638326 pos_desktop=3
hard_different name="  song" pos_feruca=638325 pos_desktop=2
hard_different name="   song" pos_feruca=638324 pos_desktop=1
hard_different name="!song" pos_feruca=638335 pos_desktop=3887
hard_different name="!!song" pos_feruca=638334 pos_desktop=3885
hard_different name="#song" pos_feruca=638354 pos_desktop=13588
hard_different name="$song" pos_feruca=12626 pos_desktop=20379
hard_different name="%song" pos_feruca=638355 pos_desktop=20380
hard_different name="&song" pos_feruca=638353 pos_desktop=28141
hard_different name="'song" pos_feruca=638340 pos_desktop=28142
hard_different name="(song" pos_feruca=638343 pos_desktop=29113
hard_different name=")song" pos_feruca=638344 pos_desktop=29114
hard_different name="*song" pos_feruca=638350 pos_desktop=34935
hard_different name="+song" pos_feruca=3888 pos_desktop=38816
hard_different name=",song" pos_feruca=638331 pos_desktop=38817
hard_different name="-song" pos_feruca=638328 pos_desktop=38818
hard_different name=".song" pos_feruca=638338 pos_desktop=38819
hard_different name="/song" pos_feruca=638351 pos_desktop=38820
hard_different name=":song" pos_feruca=638333 pos_desktop=123223
hard_different name=";song" pos_feruca=638332 pos_desktop=123224
hard_different name="<song" pos_feruca=3889 pos_desktop=123225
hard_different name="=song" pos_feruca=3890 pos_desktop=123226
hard_different name=">song" pos_feruca=3891 pos_desktop=123227
hard_different name="?song" pos_feruca=638336 pos_desktop=123229
hard_different name="@song" pos_feruca=638349 pos_desktop=123230
hard_different name="[song" pos_feruca=638345 pos_desktop=127111
hard_different name="\\song" pos_feruca=638352 pos_desktop=127112
hard_different name="]song" pos_feruca=638346 pos_desktop=127113
hard_different name="^song" pos_feruca=6 pos_desktop=127114
hard_different name="_song" pos_feruca=638327 pos_desktop=127115
hard_different name="`song" pos_feruca=5 pos_desktop=127116
hard_different name="{song" pos_feruca=638347 pos_desktop=811022
hard_different name="|song" pos_feruca=3892 pos_desktop=811023
hard_different name="}song" pos_feruca=638348 pos_desktop=811024
hard_different name="~song" pos_feruca=6803 pos_desktop=813935
hard_different name="‘song" pos_feruca=638341 pos_desktop=893539
hard_different name="“song" pos_feruca=638342 pos_desktop=893540
hard_different name="–song" pos_feruca=638329 pos_desktop=893537
hard_different name="—song" pos_feruca=638330 pos_desktop=893538
hard_different name="…song" pos_feruca=638337 pos_desktop=893541
hard_different name="·song" pos_feruca=638339 pos_desktop=813937
hard_different name="©song" pos_feruca=7 pos_desktop=813936
hard_different name="😀 song" pos_feruca=6804 pos_desktop=1000331
hard_different name="song " pos_feruca=638357 pos_desktop=643177
hard_different name="Song!" pos_feruca=638362 pos_desktop=643179
hard_different name="Song?" pos_feruca=638363 pos_desktop=643182
hard_different name="Song-Song" pos_feruca=638367 pos_desktop=643180
hard_different name="Song Song" pos_feruca=638365 pos_desktop=643178
hard_different name="Song.Song" pos_feruca=638368 pos_desktop=643181
hard_different name="Song_Song" pos_feruca=638366 pos_desktop=643183
hard_different name="Aあ" pos_feruca=143631 pos_desktop=170801
hard_different name="あA" pos_feruca=893557 pos_desktop=893544
hard_different name="Aア" pos_feruca=143632 pos_desktop=170802
hard_different name="アA" pos_feruca=893558 pos_desktop=957582
hard_different name="Aя" pos_feruca=143629 pos_desktop=170799
hard_different name="яA" pos_feruca=893531 pos_desktop=893516
hard_different name="A가" pos_feruca=143630 pos_desktop=170800
hard_different name="가A" pos_feruca=893534 pos_desktop=893519
hard_different name="A海" pos_feruca=143633 pos_desktop=170803
hard_different name="海A" pos_feruca=1000325 pos_desktop=1000296
```

### Hard cases differing between feruca and ICU4J

```text
# keep/analysis/combined-compare-feruca-icu4j-hard.txt
hard_different name="a" pos_feruca=98000 pos_icu4j=130045
hard_different name="A" pos_feruca=98002 pos_icu4j=130046
hard_different name="aa" pos_feruca=98019 pos_icu4j=130065
hard_different name="aA" pos_feruca=98020 pos_icu4j=130066
hard_different name="Aa" pos_feruca=98021 pos_icu4j=130067
hard_different name="AA" pos_feruca=98022 pos_icu4j=130068
hard_different name="alpha" pos_feruca=98028 pos_icu4j=130074
hard_different name="Alpha" pos_feruca=98029 pos_icu4j=130075
hard_different name="ALPHA" pos_feruca=98030 pos_icu4j=130076
hard_different name="apple" pos_feruca=98034 pos_icu4j=130080
hard_different name="Apple" pos_feruca=98035 pos_icu4j=130081
hard_different name="APPLE" pos_feruca=98036 pos_icu4j=130082
hard_different name="banana" pos_feruca=143634 pos_icu4j=173739
hard_different name="Banana" pos_feruca=143635 pos_icu4j=173740
hard_different name="BANANA" pos_feruca=143636 pos_icu4j=173741
hard_different name="Song" pos_feruca=638361 pos_icu4j=646119
hard_different name="song" pos_feruca=638356 pos_icu4j=646120
hard_different name="SONG" pos_feruca=638364 pos_icu4j=646121
hard_different name="e" pos_feruca=228042 pos_icu4j=251357
hard_different name="é" pos_feruca=228044 pos_icu4j=251358
hard_different name="è" pos_feruca=228047 pos_icu4j=251359
hard_different name="ê" pos_feruca=228049 pos_icu4j=251360
hard_different name="ë" pos_feruca=228051 pos_icu4j=251361
hard_different name="É" pos_feruca=228046 pos_icu4j=251362
hard_different name="È" pos_feruca=228048 pos_icu4j=251363
hard_different name="Ê" pos_feruca=228050 pos_icu4j=251364
hard_different name="Ë" pos_feruca=228052 pos_icu4j=251365
hard_different name="e\u{301}" pos_feruca=228043 pos_icu4j=251366
hard_different name="E\u{301}" pos_feruca=228045 pos_icu4j=251367
hard_different name="á" pos_feruca=98004 pos_icu4j=130047
hard_different name="à" pos_feruca=98006 pos_icu4j=130048
hard_different name="â" pos_feruca=98009 pos_icu4j=130049
hard_different name="ä" pos_feruca=98013 pos_icu4j=130050
hard_different name="ã" pos_feruca=98015 pos_icu4j=130051
hard_different name="å" pos_feruca=98011 pos_icu4j=130052
hard_different name="ā" pos_feruca=98018 pos_icu4j=130053
hard_different name="ă" pos_feruca=98008 pos_icu4j=130054
hard_different name="ą" pos_feruca=98017 pos_icu4j=130055
hard_different name="Á" pos_feruca=98005 pos_icu4j=130056
hard_different name="À" pos_feruca=98007 pos_icu4j=130057
hard_different name="Â" pos_feruca=98010 pos_icu4j=130058
hard_different name="Ä" pos_feruca=98014 pos_icu4j=130059
hard_different name="Ã" pos_feruca=98016 pos_icu4j=130060
hard_different name="Å" pos_feruca=98012 pos_icu4j=130061
hard_different name="c" pos_feruca=181467 pos_icu4j=208662
hard_different name="ç" pos_feruca=181470 pos_icu4j=208663
hard_different name="ć" pos_feruca=181468 pos_icu4j=208664
hard_different name="č" pos_feruca=181469 pos_icu4j=208665
hard_different name="Ç" pos_feruca=181471 pos_icu4j=208666
hard_different name="n" pos_feruca=453029 pos_icu4j=468584
hard_different name="ñ" pos_feruca=453031 pos_icu4j=468585
hard_different name="ń" pos_feruca=453030 pos_icu4j=468586
hard_different name="Ñ" pos_feruca=453032 pos_icu4j=468587
hard_different name="o" pos_feruca=453037 pos_icu4j=468592
hard_different name="ó" pos_feruca=453038 pos_icu4j=468593
hard_different name="ò" pos_feruca=453040 pos_icu4j=468594
hard_different name="ô" pos_feruca=453041 pos_icu4j=468595
hard_different name="ö" pos_feruca=453042 pos_icu4j=468596
hard_different name="õ" pos_feruca=453044 pos_icu4j=468597
hard_different name="ø" pos_feruca=453045 pos_icu4j=468598
hard_different name="œ" pos_feruca=453047 pos_icu4j=468602
hard_different name="Ó" pos_feruca=453039 pos_icu4j=468599
hard_different name="Ö" pos_feruca=453043 pos_icu4j=468600
hard_different name="Ø" pos_feruca=453046 pos_icu4j=468601
hard_different name="Œ" pos_feruca=453048 pos_icu4j=468603
hard_different name="u" pos_feruca=686883 pos_icu4j=692703
hard_different name="ú" pos_feruca=686884 pos_icu4j=692704
hard_different name="ù" pos_feruca=686886 pos_icu4j=692705
hard_different name="û" pos_feruca=686887 pos_icu4j=692706
hard_different name="ü" pos_feruca=686889 pos_icu4j=692707
hard_different name="ǔ" pos_feruca=686888 pos_icu4j=692708
hard_different name="ǖ" pos_feruca=686891 pos_icu4j=692709
hard_different name="Ú" pos_feruca=686885 pos_icu4j=692710
hard_different name="Ü" pos_feruca=686890 pos_icu4j=692711
hard_different name="y" pos_feruca=731512 pos_icu4j=736362
hard_different name="ý" pos_feruca=731513 pos_icu4j=736363
hard_different name="ÿ" pos_feruca=731514 pos_icu4j=736364
hard_different name="s" pos_feruca=590791 pos_icu4j=600526
hard_different name="ś" pos_feruca=590792 pos_icu4j=600527
hard_different name="š" pos_feruca=590793 pos_icu4j=600528
hard_different name="ß" pos_feruca=638369 pos_icu4j=646129
hard_different name="z" pos_feruca=770315 pos_icu4j=773225
hard_different name="ź" pos_feruca=770316 pos_icu4j=773226
hard_different name="ż" pos_feruca=770318 pos_icu4j=773227
hard_different name="ž" pos_feruca=770317 pos_icu4j=773228
hard_different name="d" pos_feruca=181477 pos_icu4j=208672
hard_different name="ď" pos_feruca=181478 pos_icu4j=208673
hard_different name="đ" pos_feruca=181479 pos_icu4j=208674
hard_different name="l" pos_feruca=304683 pos_icu4j=327028
hard_different name="ł" pos_feruca=304686 pos_icu4j=327029
hard_different name="ĺ" pos_feruca=304684 pos_icu4j=327030
hard_different name="ľ" pos_feruca=304685 pos_icu4j=327031
hard_different name="t" pos_feruca=638375 pos_icu4j=646135
hard_different name="ť" pos_feruca=638376 pos_icu4j=646136
hard_different name="ţ" pos_feruca=638377 pos_icu4j=646137
hard_different name="Café" pos_feruca=181476 pos_icu4j=208667
hard_different name="Cafe" pos_feruca=181472 pos_icu4j=208668
hard_different name="CAFE" pos_feruca=181473 pos_icu4j=208669
hard_different name="café" pos_feruca=181474 pos_icu4j=208670
hard_different name="Cafe\u{301}" pos_feruca=181475 pos_icu4j=208671
hard_different name="naïve" pos_feruca=453035 pos_icu4j=468588
hard_different name="naive" pos_feruca=453033 pos_icu4j=468589
hard_different name="NAIVE" pos_feruca=453034 pos_icu4j=468590
hard_different name="naïveté" pos_feruca=453036 pos_icu4j=468591
hard_different name="Ångström" pos_feruca=98032 pos_icu4j=130077
hard_different name="angstrom" pos_feruca=98031 pos_icu4j=130078
hard_different name="ÅNGSTRÖM" pos_feruca=98033 pos_icu4j=130079
hard_different name="ẞ" pos_feruca=638370 pos_icu4j=646130
hard_different name="æ" pos_feruca=98023 pos_icu4j=130069
hard_different name="Æ" pos_feruca=98024 pos_icu4j=130070
hard_different name="ð" pos_feruca=181480 pos_icu4j=208675
hard_different name="Ð" pos_feruca=181481 pos_icu4j=208676
hard_different name="straße" pos_feruca=638373 pos_icu4j=646131
hard_different name="strasse" pos_feruca=638371 pos_icu4j=646132
hard_different name="Straße" pos_feruca=638374 pos_icu4j=646133
hard_different name="STRASSE" pos_feruca=638372 pos_icu4j=646134
hard_different name="Æther" pos_feruca=98027 pos_icu4j=130071
hard_different name="æther" pos_feruca=98026 pos_icu4j=130072
hard_different name="Aether" pos_feruca=98025 pos_icu4j=130073
hard_different name="Øresund" pos_feruca=496700 pos_icu4j=510314
hard_different name="oresund" pos_feruca=496699 pos_icu4j=510315
hard_different name="Łódź" pos_feruca=342518 pos_icu4j=362922
hard_different name="lodz" pos_feruca=342517 pos_icu4j=362923
hard_different name="が" pos_feruca=914909 pos_icu4j=914908
hard_different name="ガ" pos_feruca=914910 pos_icu4j=914909
hard_different name="ぱ" pos_feruca=1000284 pos_icu4j=1000283
hard_different name="パ" pos_feruca=1000285 pos_icu4j=1000284
hard_different name="ー" pos_feruca=6805 pos_icu4j=38850
hard_different name="ｶ" pos_feruca=914908 pos_icu4j=914910
hard_different name="ﾊ" pos_feruca=1000283 pos_icu4j=1000285
hard_different name="！" pos_feruca=2 pos_icu4j=12
hard_different name="!" pos_feruca=1 pos_icu4j=13
hard_different name="？" pos_feruca=4 pos_icu4j=3898
hard_different name="?" pos_feruca=3 pos_icu4j=3899
hard_different name="Ａ" pos_feruca=98003 pos_icu4j=130062
hard_different name="ａ" pos_feruca=98001 pos_icu4j=130063
hard_different name="１" pos_feruca=13600 pos_icu4j=45644
hard_different name="1" pos_feruca=13599 pos_icu4j=45645
hard_different name="\u{3000}Song" pos_feruca=638358 pos_icu4j=3
hard_different name="!Song" pos_feruca=638359 pos_icu4j=3895
hard_different name="！Song" pos_feruca=638360 pos_icu4j=3896
hard_different name="ＡSong" pos_feruca=143628 pos_icu4j=173733
hard_different name="A Song" pos_feruca=143627 pos_icu4j=130064
hard_different name="ｱSong" pos_feruca=893560 pos_icu4j=893559
hard_different name="アSong" pos_feruca=893559 pos_icu4j=893560
hard_different name="海 Song" pos_feruca=1000326 pos_icu4j=1000325
hard_different name="ё" pos_feruca=824645 pos_icu4j=824644
hard_different name="Е" pos_feruca=824644 pos_icu4j=824645
hard_different name="ёда" pos_feruca=824649 pos_icu4j=824648
hard_different name="Еда" pos_feruca=824648 pos_icu4j=824649
hard_different name="ёлка" pos_feruca=824653 pos_icu4j=824652
hard_different name="Елка" pos_feruca=824652 pos_icu4j=824653
hard_different name="가 Song" pos_feruca=893535 pos_icu4j=893534
hard_different name="0" pos_feruca=13597 pos_icu4j=45642
hard_different name="2" pos_feruca=23306 pos_icu4j=55351
hard_different name="9" pos_feruca=91209 pos_icu4j=123254
hard_different name="10" pos_feruca=13601 pos_icu4j=45647
hard_different name="100" pos_feruca=13602 pos_icu4j=45649
hard_different name="1 Song" pos_feruca=23305 pos_icu4j=45646
hard_different name="2 Song" pos_feruca=33978 pos_icu4j=55352
hard_different name="10 Song" pos_feruca=14574 pos_icu4j=45648
hard_different name="01 Song" pos_feruca=13598 pos_icu4j=45643
hard_different name="20" pos_feruca=23307 pos_icu4j=55353
hard_different name="1000" pos_feruca=13603 pos_icu4j=45650
hard_different name="Track 1" pos_feruca=686880 pos_icu4j=692699
hard_different name="Track 2" pos_feruca=686882 pos_icu4j=692702
hard_different name="Track 10" pos_feruca=686881 pos_icu4j=692701
hard_different name="track 1" pos_feruca=686879 pos_icu4j=692700
hard_different name="Track 01" pos_feruca=686878 pos_icu4j=692698
hard_different name=" song" pos_feruca=638326 pos_icu4j=4
hard_different name="  song" pos_feruca=638325 pos_icu4j=2
hard_different name="   song" pos_feruca=638324 pos_icu4j=1
hard_different name="!song" pos_feruca=638335 pos_icu4j=3897
hard_different name="!!song" pos_feruca=638334 pos_icu4j=3894
hard_different name="#song" pos_feruca=638354 pos_icu4j=32048
hard_different name="$song" pos_feruca=12626 pos_icu4j=45641
hard_different name="%song" pos_feruca=638355 pos_icu4j=32049
hard_different name="&song" pos_feruca=638353 pos_icu4j=22347
hard_different name="'song" pos_feruca=638340 pos_icu4j=3904
hard_different name="(song" pos_feruca=638343 pos_icu4j=4877
hard_different name=")song" pos_feruca=638344 pos_icu4j=4878
hard_different name="*song" pos_feruca=638350 pos_icu4j=14584
hard_different name="+song" pos_feruca=3888 pos_icu4j=35933
hard_different name=",song" pos_feruca=638331 pos_icu4j=9
hard_different name="-song" pos_feruca=638328 pos_icu4j=6
hard_different name=".song" pos_feruca=638338 pos_icu4j=3902
hard_different name="/song" pos_feruca=638351 pos_icu4j=14585
hard_different name=":song" pos_feruca=638333 pos_icu4j=11
hard_different name=";song" pos_feruca=638332 pos_icu4j=10
hard_different name="<song" pos_feruca=3889 pos_icu4j=35934
hard_different name="=song" pos_feruca=3890 pos_icu4j=35935
hard_different name=">song" pos_feruca=3891 pos_icu4j=35936
hard_different name="?song" pos_feruca=638336 pos_icu4j=3900
hard_different name="@song" pos_feruca=638349 pos_icu4j=8763
hard_different name="[song" pos_feruca=638345 pos_icu4j=8759
hard_different name="\\song" pos_feruca=638352 pos_icu4j=14586
hard_different name="]song" pos_feruca=638346 pos_icu4j=8760
hard_different name="^song" pos_feruca=6 pos_icu4j=32051
hard_different name="_song" pos_feruca=638327 pos_icu4j=5
hard_different name="`song" pos_feruca=5 pos_icu4j=32050
hard_different name="{song" pos_feruca=638347 pos_icu4j=8761
hard_different name="|song" pos_feruca=3892 pos_icu4j=35937
hard_different name="}song" pos_feruca=638348 pos_icu4j=8762
hard_different name="~song" pos_feruca=6803 pos_icu4j=38848
hard_different name="‘song" pos_feruca=638341 pos_icu4j=3905
hard_different name="“song" pos_feruca=638342 pos_icu4j=3906
hard_different name="–song" pos_feruca=638329 pos_icu4j=7
hard_different name="—song" pos_feruca=638330 pos_icu4j=8
hard_different name="…song" pos_feruca=638337 pos_icu4j=3901
hard_different name="·song" pos_feruca=638339 pos_icu4j=3903
hard_different name="©song" pos_feruca=7 pos_icu4j=32052
hard_different name="😀 song" pos_feruca=6804 pos_icu4j=38849
hard_different name="song " pos_feruca=638357 pos_icu4j=646122
hard_different name="Song!" pos_feruca=638362 pos_icu4j=646126
hard_different name="Song?" pos_feruca=638363 pos_icu4j=646127
hard_different name="Song-Song" pos_feruca=638367 pos_icu4j=646125
hard_different name="Song Song" pos_feruca=638365 pos_icu4j=646123
hard_different name="Song.Song" pos_feruca=638368 pos_icu4j=646128
hard_different name="Song_Song" pos_feruca=638366 pos_icu4j=646124
hard_different name="Aあ" pos_feruca=143631 pos_icu4j=173736
hard_different name="Aア" pos_feruca=143632 pos_icu4j=173737
hard_different name="Aя" pos_feruca=143629 pos_icu4j=173734
hard_different name="A가" pos_feruca=143630 pos_icu4j=173735
hard_different name="가A" pos_feruca=893534 pos_icu4j=893535
hard_different name="A海" pos_feruca=143633 pos_icu4j=173738
hard_different name="海A" pos_feruca=1000325 pos_icu4j=1000326
```

### Hard cases differing between desktop and ICU4J

```text
# keep/analysis/combined-compare-desktop-icu4j-hard.txt
hard_different name="a" pos_desktop=127117 pos_icu4j=130045
hard_different name="A" pos_desktop=127118 pos_icu4j=130046
hard_different name="aa" pos_desktop=127135 pos_icu4j=130065
hard_different name="aA" pos_desktop=127136 pos_icu4j=130066
hard_different name="Aa" pos_desktop=127137 pos_icu4j=130067
hard_different name="AA" pos_desktop=127138 pos_icu4j=130068
hard_different name="alpha" pos_desktop=127140 pos_icu4j=130074
hard_different name="Alpha" pos_desktop=127141 pos_icu4j=130075
hard_different name="ALPHA" pos_desktop=127142 pos_icu4j=130076
hard_different name="apple" pos_desktop=127146 pos_icu4j=130080
hard_different name="Apple" pos_desktop=127147 pos_icu4j=130081
hard_different name="APPLE" pos_desktop=127148 pos_icu4j=130082
hard_different name="banana" pos_desktop=170804 pos_icu4j=173739
hard_different name="Banana" pos_desktop=170805 pos_icu4j=173740
hard_different name="BANANA" pos_desktop=170806 pos_icu4j=173741
hard_different name="Song" pos_desktop=643174 pos_icu4j=646119
hard_different name="song" pos_desktop=643175 pos_icu4j=646120
hard_different name="SONG" pos_desktop=643176 pos_icu4j=646121
hard_different name="e" pos_desktop=248419 pos_icu4j=251357
hard_different name="é" pos_desktop=248420 pos_icu4j=251358
hard_different name="è" pos_desktop=248421 pos_icu4j=251359
hard_different name="ê" pos_desktop=248422 pos_icu4j=251360
hard_different name="ë" pos_desktop=248423 pos_icu4j=251361
hard_different name="É" pos_desktop=248424 pos_icu4j=251362
hard_different name="È" pos_desktop=248425 pos_icu4j=251363
hard_different name="Ê" pos_desktop=248426 pos_icu4j=251364
hard_different name="Ë" pos_desktop=248427 pos_icu4j=251365
hard_different name="e\u{301}" pos_desktop=248428 pos_icu4j=251366
hard_different name="E\u{301}" pos_desktop=248429 pos_icu4j=251367
hard_different name="á" pos_desktop=127119 pos_icu4j=130047
hard_different name="à" pos_desktop=127120 pos_icu4j=130048
hard_different name="â" pos_desktop=127121 pos_icu4j=130049
hard_different name="ä" pos_desktop=127122 pos_icu4j=130050
hard_different name="ã" pos_desktop=127123 pos_icu4j=130051
hard_different name="å" pos_desktop=127124 pos_icu4j=130052
hard_different name="ā" pos_desktop=127125 pos_icu4j=130053
hard_different name="ă" pos_desktop=127126 pos_icu4j=130054
hard_different name="ą" pos_desktop=127127 pos_icu4j=130055
hard_different name="Á" pos_desktop=127128 pos_icu4j=130056
hard_different name="À" pos_desktop=127129 pos_icu4j=130057
hard_different name="Â" pos_desktop=127130 pos_icu4j=130058
hard_different name="Ä" pos_desktop=127131 pos_icu4j=130059
hard_different name="Ã" pos_desktop=127132 pos_icu4j=130060
hard_different name="Å" pos_desktop=127133 pos_icu4j=130061
hard_different name="c" pos_desktop=205727 pos_icu4j=208662
hard_different name="ç" pos_desktop=205728 pos_icu4j=208663
hard_different name="ć" pos_desktop=205729 pos_icu4j=208664
hard_different name="č" pos_desktop=205730 pos_icu4j=208665
hard_different name="Ç" pos_desktop=205731 pos_icu4j=208666
hard_different name="n" pos_desktop=465644 pos_icu4j=468584
hard_different name="ñ" pos_desktop=465645 pos_icu4j=468585
hard_different name="ń" pos_desktop=465646 pos_icu4j=468586
hard_different name="Ñ" pos_desktop=465647 pos_icu4j=468587
hard_different name="o" pos_desktop=465652 pos_icu4j=468592
hard_different name="ó" pos_desktop=465653 pos_icu4j=468593
hard_different name="ò" pos_desktop=465654 pos_icu4j=468594
hard_different name="ô" pos_desktop=465655 pos_icu4j=468595
hard_different name="ö" pos_desktop=465656 pos_icu4j=468596
hard_different name="õ" pos_desktop=465657 pos_icu4j=468597
hard_different name="ø" pos_desktop=813946 pos_icu4j=468598
hard_different name="œ" pos_desktop=813954 pos_icu4j=468602
hard_different name="Ó" pos_desktop=465658 pos_icu4j=468599
hard_different name="Ö" pos_desktop=465659 pos_icu4j=468600
hard_different name="Ø" pos_desktop=813947 pos_icu4j=468601
hard_different name="Œ" pos_desktop=813955 pos_icu4j=468603
hard_different name="u" pos_desktop=689756 pos_icu4j=692703
hard_different name="ú" pos_desktop=689757 pos_icu4j=692704
hard_different name="ù" pos_desktop=689758 pos_icu4j=692705
hard_different name="û" pos_desktop=689759 pos_icu4j=692706
hard_different name="ü" pos_desktop=689760 pos_icu4j=692707
hard_different name="ǔ" pos_desktop=689761 pos_icu4j=692708
hard_different name="ǖ" pos_desktop=689762 pos_icu4j=692709
hard_different name="Ú" pos_desktop=689763 pos_icu4j=692710
hard_different name="Ü" pos_desktop=689764 pos_icu4j=692711
hard_different name="y" pos_desktop=733415 pos_icu4j=736362
hard_different name="ý" pos_desktop=733416 pos_icu4j=736363
hard_different name="ÿ" pos_desktop=733417 pos_icu4j=736364
hard_different name="s" pos_desktop=597581 pos_icu4j=600526
hard_different name="ś" pos_desktop=597582 pos_icu4j=600527
hard_different name="š" pos_desktop=597583 pos_icu4j=600528
hard_different name="ß" pos_desktop=813938 pos_icu4j=646129
hard_different name="z" pos_desktop=770278 pos_icu4j=773225
hard_different name="ź" pos_desktop=770279 pos_icu4j=773226
hard_different name="ż" pos_desktop=770280 pos_icu4j=773227
hard_different name="ž" pos_desktop=770281 pos_icu4j=773228
hard_different name="d" pos_desktop=205737 pos_icu4j=208672
hard_different name="ď" pos_desktop=205738 pos_icu4j=208673
hard_different name="đ" pos_desktop=813951 pos_icu4j=208674
hard_different name="l" pos_desktop=324090 pos_icu4j=327028
hard_different name="ł" pos_desktop=813952 pos_icu4j=327029
hard_different name="ĺ" pos_desktop=324091 pos_icu4j=327030
hard_different name="ľ" pos_desktop=324092 pos_icu4j=327031
hard_different name="t" pos_desktop=643188 pos_icu4j=646135
hard_different name="ť" pos_desktop=643189 pos_icu4j=646136
hard_different name="ţ" pos_desktop=643190 pos_icu4j=646137
hard_different name="Café" pos_desktop=205732 pos_icu4j=208667
hard_different name="Cafe" pos_desktop=205733 pos_icu4j=208668
hard_different name="CAFE" pos_desktop=205734 pos_icu4j=208669
hard_different name="café" pos_desktop=205735 pos_icu4j=208670
hard_different name="Cafe\u{301}" pos_desktop=205736 pos_icu4j=208671
hard_different name="naïve" pos_desktop=465648 pos_icu4j=468588
hard_different name="naive" pos_desktop=465649 pos_icu4j=468589
hard_different name="NAIVE" pos_desktop=465650 pos_icu4j=468590
hard_different name="naïveté" pos_desktop=465651 pos_icu4j=468591
hard_different name="Ångström" pos_desktop=127143 pos_icu4j=130077
hard_different name="angstrom" pos_desktop=127144 pos_icu4j=130078
hard_different name="ÅNGSTRÖM" pos_desktop=127145 pos_icu4j=130079
hard_different name="ẞ" pos_desktop=813939 pos_icu4j=646130
hard_different name="æ" pos_desktop=813940 pos_icu4j=130069
hard_different name="Æ" pos_desktop=813941 pos_icu4j=130070
hard_different name="ð" pos_desktop=813944 pos_icu4j=208675
hard_different name="Ð" pos_desktop=813945 pos_icu4j=208676
hard_different name="þ" pos_desktop=813949 pos_icu4j=813969
hard_different name="Þ" pos_desktop=813950 pos_icu4j=813970
hard_different name="straße" pos_desktop=643186 pos_icu4j=646131
hard_different name="strasse" pos_desktop=643184 pos_icu4j=646132
hard_different name="Straße" pos_desktop=643187 pos_icu4j=646133
hard_different name="STRASSE" pos_desktop=643185 pos_icu4j=646134
hard_different name="Æther" pos_desktop=813942 pos_icu4j=130071
hard_different name="æther" pos_desktop=813943 pos_icu4j=130072
hard_different name="Aether" pos_desktop=127139 pos_icu4j=130073
hard_different name="Øresund" pos_desktop=813948 pos_icu4j=510314
hard_different name="oresund" pos_desktop=507370 pos_icu4j=510315
hard_different name="Łódź" pos_desktop=813953 pos_icu4j=362922
hard_different name="lodz" pos_desktop=359983 pos_icu4j=362923
hard_different name="あ" pos_desktop=893543 pos_icu4j=893554
hard_different name="ア" pos_desktop=957581 pos_icu4j=893555
hard_different name="あい" pos_desktop=894515 pos_icu4j=895502
hard_different name="アイ" pos_desktop=965344 pos_icu4j=895503
hard_different name="あア" pos_desktop=898396 pos_icu4j=893561
hard_different name="い" pos_desktop=901307 pos_icu4j=911994
hard_different name="イ" pos_desktop=968255 pos_icu4j=911995
hard_different name="か" pos_desktop=904218 pos_icu4j=914906
hard_different name="カ" pos_desktop=968256 pos_icu4j=914907
hard_different name="さ" pos_desktop=918771 pos_icu4j=939163
hard_different name="サ" pos_desktop=977959 pos_icu4j=939164
hard_different name="た" pos_desktop=936232 pos_icu4j=966326
hard_different name="タ" pos_desktop=987660 pos_icu4j=966327
hard_different name="な" pos_desktop=946903 pos_icu4j=989609
hard_different name="ナ" pos_desktop=1000271 pos_icu4j=989610
hard_different name="は" pos_desktop=957574 pos_icu4j=1000281
hard_different name="ハ" pos_desktop=1000272 pos_icu4j=1000282
hard_different name="ま" pos_desktop=957576 pos_icu4j=1000286
hard_different name="マ" pos_desktop=1000274 pos_icu4j=1000287
hard_different name="や" pos_desktop=957577 pos_icu4j=1000293
hard_different name="ヤ" pos_desktop=1000275 pos_icu4j=1000294
hard_different name="ら" pos_desktop=957578 pos_icu4j=1000298
hard_different name="ラ" pos_desktop=1000276 pos_icu4j=1000299
hard_different name="わ" pos_desktop=957579 pos_icu4j=1000305
hard_different name="ワ" pos_desktop=1000277 pos_icu4j=1000306
hard_different name="ん" pos_desktop=957580 pos_icu4j=1000309
hard_different name="ン" pos_desktop=1000278 pos_icu4j=1000310
hard_different name="が" pos_desktop=904219 pos_icu4j=914908
hard_different name="ガ" pos_desktop=968257 pos_icu4j=914909
hard_different name="ぱ" pos_desktop=957575 pos_icu4j=1000283
hard_different name="パ" pos_desktop=1000273 pos_icu4j=1000284
hard_different name="きゃ" pos_desktop=916830 pos_icu4j=939161
hard_different name="キャ" pos_desktop=977958 pos_icu4j=939162
hard_different name="ー" pos_desktop=1000279 pos_icu4j=38850
hard_different name="ｱ" pos_desktop=1000310 pos_icu4j=893556
hard_different name="ｶ" pos_desktop=1000312 pos_icu4j=914910
hard_different name="ｻ" pos_desktop=1000313 pos_icu4j=939165
hard_different name="ﾀ" pos_desktop=1000314 pos_icu4j=966328
hard_different name="ﾊ" pos_desktop=1000315 pos_icu4j=1000285
hard_different name="ﾏ" pos_desktop=1000316 pos_icu4j=1000288
hard_different name="ﾐ" pos_desktop=1000317 pos_icu4j=1000289
hard_different name="ﾑ" pos_desktop=1000318 pos_icu4j=1000290
hard_different name="ﾒ" pos_desktop=1000319 pos_icu4j=1000291
hard_different name="ﾓ" pos_desktop=1000320 pos_icu4j=1000292
hard_different name="ﾔ" pos_desktop=1000321 pos_icu4j=1000295
hard_different name="ﾕ" pos_desktop=1000322 pos_icu4j=1000296
hard_different name="ﾖ" pos_desktop=1000323 pos_icu4j=1000297
hard_different name="ﾗ" pos_desktop=1000324 pos_icu4j=1000300
hard_different name="ﾘ" pos_desktop=1000325 pos_icu4j=1000301
hard_different name="ﾙ" pos_desktop=1000326 pos_icu4j=1000302
hard_different name="ﾚ" pos_desktop=1000327 pos_icu4j=1000303
hard_different name="ﾛ" pos_desktop=1000328 pos_icu4j=1000304
hard_different name="ﾜ" pos_desktop=1000329 pos_icu4j=1000307
hard_different name="ｦ" pos_desktop=1000309 pos_icu4j=1000308
hard_different name="ﾝ" pos_desktop=1000330 pos_icu4j=1000311
hard_different name="！" pos_desktop=1000302 pos_icu4j=12
hard_different name="!" pos_desktop=4 pos_icu4j=13
hard_different name="？" pos_desktop=1000305 pos_icu4j=3898
hard_different name="?" pos_desktop=123228 pos_icu4j=3899
hard_different name="Ａ" pos_desktop=1000306 pos_icu4j=130062
hard_different name="ａ" pos_desktop=1000307 pos_icu4j=130063
hard_different name="１" pos_desktop=1000304 pos_icu4j=45644
hard_different name="1" pos_desktop=38823 pos_icu4j=45645
hard_different name="\u{3000}Song" pos_desktop=893542 pos_icu4j=3
hard_different name="!Song" pos_desktop=3886 pos_icu4j=3895
hard_different name="！Song" pos_desktop=1000303 pos_icu4j=3896
hard_different name="ＡSong" pos_desktop=1000308 pos_icu4j=173733
hard_different name="A Song" pos_desktop=127134 pos_icu4j=130064
hard_different name="ｱSong" pos_desktop=1000311 pos_icu4j=893559
hard_different name="アSong" pos_desktop=957583 pos_icu4j=893560
hard_different name="海" pos_desktop=1000294 pos_icu4j=1000324
hard_different name="空" pos_desktop=1000298 pos_icu4j=1000328
hard_different name="月" pos_desktop=1000292 pos_icu4j=1000322
hard_different name="光" pos_desktop=1000286 pos_icu4j=1000316
hard_different name="風" pos_desktop=1000301 pos_icu4j=1000331
hard_different name="夜" pos_desktop=1000287 pos_icu4j=1000317
hard_different name="漢字" pos_desktop=1000297 pos_icu4j=1000327
hard_different name="日本語" pos_desktop=1000291 pos_icu4j=1000321
hard_different name="一" pos_desktop=1000282 pos_icu4j=1000312
hard_different name="二" pos_desktop=1000284 pos_icu4j=1000314
hard_different name="三" pos_desktop=1000283 pos_icu4j=1000313
hard_different name="人" pos_desktop=1000285 pos_icu4j=1000315
hard_different name="山" pos_desktop=1000288 pos_icu4j=1000318
hard_different name="川" pos_desktop=1000289 pos_icu4j=1000319
hard_different name="日" pos_desktop=1000290 pos_icu4j=1000320
hard_different name="本" pos_desktop=1000293 pos_icu4j=1000323
hard_different name="語" pos_desktop=1000300 pos_icu4j=1000330
hard_different name="海 Song" pos_desktop=1000295 pos_icu4j=1000325
hard_different name="空 Song" pos_desktop=1000299 pos_icu4j=1000329
hard_different name="е" pos_desktop=824628 pos_icu4j=824643
hard_different name="ё" pos_desktop=824629 pos_icu4j=824644
hard_different name="Е" pos_desktop=824630 pos_icu4j=824645
hard_different name="Ё" pos_desktop=824631 pos_icu4j=824646
hard_different name="ж" pos_desktop=824640 pos_icu4j=824655
hard_different name="Ж" pos_desktop=824641 pos_icu4j=824656
hard_different name="я" pos_desktop=893514 pos_icu4j=893529
hard_different name="Я" pos_desktop=893515 pos_icu4j=893530
hard_different name="и" pos_desktop=831432 pos_icu4j=831447
hard_different name="й" pos_desktop=831433 pos_icu4j=831448
hard_different name="еда" pos_desktop=824632 pos_icu4j=824647
hard_different name="ёда" pos_desktop=824633 pos_icu4j=824648
hard_different name="Еда" pos_desktop=824634 pos_icu4j=824649
hard_different name="Ёда" pos_desktop=824635 pos_icu4j=824650
hard_different name="елка" pos_desktop=824636 pos_icu4j=824651
hard_different name="ёлка" pos_desktop=824637 pos_icu4j=824652
hard_different name="Елка" pos_desktop=824638 pos_icu4j=824653
hard_different name="Ёлка" pos_desktop=824639 pos_icu4j=824654
hard_different name="все" pos_desktop=824626 pos_icu4j=824641
hard_different name="всё" pos_desktop=824627 pos_icu4j=824642
hard_different name="가" pos_desktop=893517 pos_icu4j=893533
hard_different name="각" pos_desktop=893520 pos_icu4j=893536
hard_different name="갂" pos_desktop=893522 pos_icu4j=893538
hard_different name="나" pos_desktop=893523 pos_icu4j=893539
hard_different name="낙" pos_desktop=893524 pos_icu4j=893540
hard_different name="다" pos_desktop=893525 pos_icu4j=893541
hard_different name="라" pos_desktop=893526 pos_icu4j=893542
hard_different name="마" pos_desktop=893527 pos_icu4j=893543
hard_different name="바" pos_desktop=893528 pos_icu4j=893544
hard_different name="사" pos_desktop=893529 pos_icu4j=893545
hard_different name="아" pos_desktop=893530 pos_icu4j=893546
hard_different name="자" pos_desktop=893531 pos_icu4j=893547
hard_different name="차" pos_desktop=893532 pos_icu4j=893548
hard_different name="카" pos_desktop=893533 pos_icu4j=893549
hard_different name="타" pos_desktop=893534 pos_icu4j=893550
hard_different name="파" pos_desktop=893535 pos_icu4j=893551
hard_different name="하" pos_desktop=893536 pos_icu4j=893552
hard_different name="가 Song" pos_desktop=893518 pos_icu4j=893534
hard_different name="각 Song" pos_desktop=893521 pos_icu4j=893537
hard_different name="ㄱ" pos_desktop=1000280 pos_icu4j=893532
hard_different name="ㅏ" pos_desktop=1000281 pos_icu4j=893553
hard_different name="0" pos_desktop=38821 pos_icu4j=45642
hard_different name="2" pos_desktop=48529 pos_icu4j=55351
hard_different name="9" pos_desktop=116432 pos_icu4j=123254
hard_different name="10" pos_desktop=38825 pos_icu4j=45647
hard_different name="100" pos_desktop=38827 pos_icu4j=45649
hard_different name="1 Song" pos_desktop=38824 pos_icu4j=45646
hard_different name="2 Song" pos_desktop=48530 pos_icu4j=55352
hard_different name="10 Song" pos_desktop=38826 pos_icu4j=45648
hard_different name="01 Song" pos_desktop=38822 pos_icu4j=45643
hard_different name="20" pos_desktop=48531 pos_icu4j=55353
hard_different name="1000" pos_desktop=38828 pos_icu4j=45650
hard_different name="Track 1" pos_desktop=689752 pos_icu4j=692699
hard_different name="Track 2" pos_desktop=689755 pos_icu4j=692702
hard_different name="Track 10" pos_desktop=689754 pos_icu4j=692701
hard_different name="track 1" pos_desktop=689753 pos_icu4j=692700
hard_different name="Track 01" pos_desktop=689751 pos_icu4j=692698
hard_different name=" song" pos_desktop=3 pos_icu4j=4
hard_different name="!song" pos_desktop=3887 pos_icu4j=3897
hard_different name="!!song" pos_desktop=3885 pos_icu4j=3894
hard_different name="#song" pos_desktop=13588 pos_icu4j=32048
hard_different name="$song" pos_desktop=20379 pos_icu4j=45641
hard_different name="%song" pos_desktop=20380 pos_icu4j=32049
hard_different name="&song" pos_desktop=28141 pos_icu4j=22347
hard_different name="'song" pos_desktop=28142 pos_icu4j=3904
hard_different name="(song" pos_desktop=29113 pos_icu4j=4877
hard_different name=")song" pos_desktop=29114 pos_icu4j=4878
hard_different name="*song" pos_desktop=34935 pos_icu4j=14584
hard_different name="+song" pos_desktop=38816 pos_icu4j=35933
hard_different name=",song" pos_desktop=38817 pos_icu4j=9
hard_different name="-song" pos_desktop=38818 pos_icu4j=6
hard_different name=".song" pos_desktop=38819 pos_icu4j=3902
hard_different name="/song" pos_desktop=38820 pos_icu4j=14585
hard_different name=":song" pos_desktop=123223 pos_icu4j=11
hard_different name=";song" pos_desktop=123224 pos_icu4j=10
hard_different name="<song" pos_desktop=123225 pos_icu4j=35934
hard_different name="=song" pos_desktop=123226 pos_icu4j=35935
hard_different name=">song" pos_desktop=123227 pos_icu4j=35936
hard_different name="?song" pos_desktop=123229 pos_icu4j=3900
hard_different name="@song" pos_desktop=123230 pos_icu4j=8763
hard_different name="[song" pos_desktop=127111 pos_icu4j=8759
hard_different name="\\song" pos_desktop=127112 pos_icu4j=14586
hard_different name="]song" pos_desktop=127113 pos_icu4j=8760
hard_different name="^song" pos_desktop=127114 pos_icu4j=32051
hard_different name="_song" pos_desktop=127115 pos_icu4j=5
hard_different name="`song" pos_desktop=127116 pos_icu4j=32050
hard_different name="{song" pos_desktop=811022 pos_icu4j=8761
hard_different name="|song" pos_desktop=811023 pos_icu4j=35937
hard_different name="}song" pos_desktop=811024 pos_icu4j=8762
hard_different name="~song" pos_desktop=813935 pos_icu4j=38848
hard_different name="‘song" pos_desktop=893539 pos_icu4j=3905
hard_different name="“song" pos_desktop=893540 pos_icu4j=3906
hard_different name="–song" pos_desktop=893537 pos_icu4j=7
hard_different name="—song" pos_desktop=893538 pos_icu4j=8
hard_different name="…song" pos_desktop=893541 pos_icu4j=3901
hard_different name="·song" pos_desktop=813937 pos_icu4j=3903
hard_different name="©song" pos_desktop=813936 pos_icu4j=32052
hard_different name="😀 song" pos_desktop=1000331 pos_icu4j=38849
hard_different name="song " pos_desktop=643177 pos_icu4j=646122
hard_different name="Song!" pos_desktop=643179 pos_icu4j=646126
hard_different name="Song?" pos_desktop=643182 pos_icu4j=646127
hard_different name="Song-Song" pos_desktop=643180 pos_icu4j=646125
hard_different name="Song Song" pos_desktop=643178 pos_icu4j=646123
hard_different name="Song.Song" pos_desktop=643181 pos_icu4j=646128
hard_different name="Song_Song" pos_desktop=643183 pos_icu4j=646124
hard_different name="Aあ" pos_desktop=170801 pos_icu4j=173736
hard_different name="あA" pos_desktop=893544 pos_icu4j=893557
hard_different name="Aア" pos_desktop=170802 pos_icu4j=173737
hard_different name="アA" pos_desktop=957582 pos_icu4j=893558
hard_different name="Aя" pos_desktop=170799 pos_icu4j=173734
hard_different name="яA" pos_desktop=893516 pos_icu4j=893531
hard_different name="A가" pos_desktop=170800 pos_icu4j=173735
hard_different name="가A" pos_desktop=893519 pos_icu4j=893535
hard_different name="A海" pos_desktop=170803 pos_icu4j=173738
hard_different name="海A" pos_desktop=1000296 pos_icu4j=1000326
```

### Primary-strength ties and order pairs

The pair probe compared names that tie at primary strength
(case,
accents,
width,
and variable characters) and several script pairs.
Values are `-1`,
`0`,
or `1` for less than,
equal,
or greater than.
Raw logs:
`keep/raw/order.log` for desktop and feruca,
`keep/raw/pairs-icu.log` for ICU4J.
```text
# keep/raw/order.log and keep/raw/pairs-icu.log
"a"	"A"	desktop=0	feruca=-1	icu4j=0
"a"	"á"	desktop=0	feruca=-1	icu4j=0
"A"	"á"	desktop=0	feruca=-1	icu4j=0
"e"	"é"	desktop=0	feruca=-1	icu4j=0
"e"	"E"	desktop=0	feruca=-1	icu4j=0
"é"	"É"	desktop=0	feruca=-1	icu4j=0
"o"	"ö"	desktop=0	feruca=-1	icu4j=0
"o"	"O"	desktop=0	feruca=-1	icu4j=0
"n"	"ñ"	desktop=0	feruca=-1	icu4j=0
"n"	"N"	desktop=0	feruca=-1	icu4j=0
"ß"	"ss"	desktop=1	feruca=1	icu4j=0
"ß"	"ẞ"	desktop=0	feruca=-1	icu4j=0
"æ"	"ae"	desktop=1	feruca=1	icu4j=0
"ø"	"o"	desktop=1	feruca=1	icu4j=0
"ł"	"l"	desktop=1	feruca=1	icu4j=0
"あ"	"ア"	desktop=-1	feruca=-1	icu4j=0
"ア"	"ｱ"	desktop=-1	feruca=-1	icu4j=0
"海"	"空"	desktop=-1	feruca=-1	icu4j=-1
"е"	"ё"	desktop=0	feruca=-1	icu4j=0
"Е"	"Ё"	desktop=0	feruca=-1	icu4j=0
"га"	"가"	desktop=-1	feruca=-1	icu4j=-1
"!"	"！"	desktop=-1	feruca=-1	icu4j=0
" song"	"song"	desktop=-1	feruca=-1	icu4j=-1
" song"	"  song"	desktop=1	feruca=1	icu4j=1
"a"	"B"	desktop=-1	feruca=-1	icu4j=-1
```
Where primary strength would tie,
feruca breaks the tie through secondary and tertiary weights:
it orders `a` before `A`,
`e` before `é`,
`n` before `ñ`,
and `ß` before `ẞ`,
while desktop and ICU4J return `0` for those pairs.
ICU4J returns `0` for `ß` versus `ss`,
`æ` versus `ae`,
`ø` versus `o`,
`ł` versus `l`,
and hiragana versus katakana and halfwidth versus fullwidth pairs;
desktop and feruca both keep those pairs unequal.

## How it would be called from several threads

One `feruca::Collator` value did not serve several threads at once without a lock.
Its only comparison method takes `&mut self` (`src/collator.rs:184`),
because it clears and reuses its four private `Vec<u32>` buffers per call.
The built size library therefore keeps one `Collator` per thread in a `thread_local! { RefCell<Collator> }`,
with no lock.
The threaded probe spawned four threads,
each with its own `Collator`,
and all four produced the same sorted order:
```text
# keep/raw/concurrency.log
threads=4 each_own_collator=ok identical_results=true order=Éloi|Elrond|Ötzi|Overton|Song|елка|ёлка|ソング|海|空
```
A compile check of `Arc<Collator>` shared by two threads and called through `collate`
failed with `E0596: cannot borrow data in an Arc as mutable`
(exit status `101`,
`keep/raw/concurrency.log`).
A caller must hold one `Collator` per thread or per worker,
or serialize one shared value behind a lock;
no lock is needed with one value per thread.
This agrees with the owner preference for as few concurrency locks as possible.

## What it lacks

- No primary-strength-only setting:
  the order continues into secondary,
  tertiary,
  and byte-value ties;
  section "Primary-strength ties and order pairs" records the pairs
  where desktop and ICU4J at primary strength tie and feruca does not.
- No public sort key:
  callers get pairwise `collate`,
  so key making cannot be measured for feruca;
  the one-million feruca figure is a sort time,
  not a key-making time,
  and the missing key costs the sort ratios in section "Sort of 500 names" and section "Sort of 100,000 names".
- Comparison needs `&mut self`:
  see section "How it would be called from several threads".

## What could not be measured

- No Android device or emulator was read,
  so the Android ICU and CLDR versions
  and the exact Android `Collator` order are unmeasured;
  ICU4J `79.1` with CLDR `49.0.0.0` and UCA `18.0.0.0` stands in.
- Feruca exposes no sort key,
  so no key-making time exists for it.
- Feruca upstream tests,
  conformance tests,
  and benchmarks were not run;
  the published crate omits its tests,
  and this round ran only the measurement harness.
- The `aarch64-linux-android` target was compiled and linked with NDK 30.0.16248370,
  but the library was not loaded or run on Android at minSdk 26.
- Windows and macOS target sizes were not measured;
  no `x86_64-linux-android` size or run was made.
- No allocation count,
  peak memory,
  or per-call allocation measurement was made.
- The desktop and Android applications themselves were not run with either collator.
- Absolute timings include the shared host contention;
  only the in-round ratios and the measured spread bound comparisons.

## Disagreements with the brief

- `podman build` 6.2.1 has no `--cpus`,
  `--pids-limit`,
  or `--blkio-weight` options.
  The image build used `--memory=8g`,
  `--cpu-period=100000`,
  `--cpu-quota=200000`,
  and `--ulimit nproc=4096:4096 --ulimit nofile=4096:4096`,
  inside a `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax=8G`,
  `MemorySwapMax=8G`,
  `CPUQuota=200%`,
  `TasksMax=4096`,
  `IOWeight=1`.
  Every container run used the four requested flags plus `--network=none` and `--rm`.
- "Names that tie on everything else" was read as the first 500 and first 100,000 generated names,
  which tie on all search fields other than the name;
  the sorted sets are those prefixes,
  not specially constructed equal-key names.
- The desktop search index calls `ordering_key` with an ASCII fast path,
  while the brief names `collation_key`;
  the order is identical for ASCII names,
  and the timing measures `collation_key` as the brief names it.
- The layout of the scratch folder and logs is recorded by relative path under `keep/`;
  those raw files are round scratch artifacts and expire with `${HOME}/temp`.

## Verification of figures

The raw outputs are kept in [the evidence folder][evidence].

[evidence]: measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20-evidence/README.md

The script `scripts/verify_figures.py` recomputes the size,
speed,
order,
and pair figures from the raw logs in `keep/raw/` and checks every listed hard-case line against `keep/raw/order.log`.
Its output is `keep/analysis/verify-figures.txt`;
the script exited 0 with no mismatch.

## Evidence records for the execution gate

Every record inherits the environment fields in section "Context and protocol as run".

### E-M1 Execution manifest

- Candidate,
  revision,
  artifacts:
  feruca `0.13.0`,
  commit `5ac1de908474d1e986d023d38b160909ac699158`,
  crates.io archive SHA-256 `f10c49eaccd4ee15394467c54ed0634bb8110afff58f6b6ba20101892190360f`;
  clone origin `gh repo clone theodore-s-beers/feruca <scratch>/feruca -- --depth 1 --branch v0.13.0`;
  dependency vendor prepared on the host from crates.io (`index.crates.io`,
  `static.crates.io`,
  `crates.io`) before the build.
- Image and digest:
  base `docker.io/cachyos/cachyos-v4:latest`
  image ID `0ea3e31874ba3bbdb924f792f5bbd4499b315e454b1d05984966fe8b49021c8d`,
  digest `sha256:ccfae861f82927ce23c8892dc3f5708b43643437be580b2260236c890e0b47dd`;
  built image `localhost/feruca-measure-2026-12-20:latest`
  image ID `dbd1cfe9521f8f881ca0761a9bb3211b84c8a9211ce08bc3439cc51ff06fb757`,
  digest `sha256:3f0c77fd6f4bcfae3058b063e419ccd5da6954621acb091bb2ceafc52b46f822`.
  Inputs copied into the image:
  pinned Rust toolchain,
  JDK 21,
  NDK LLVM toolchain,
  ICU4J jar,
  vendored crates,
  feruca source,
  harness,
  size library,
  Java class source,
  hard-case list,
  and scripts;
  no host path was mounted.
- Top-level commands:

```sh
# build-image.sh and run-in-container.sh
podman build --network=none --memory=8g --cpu-period=100000 --cpu-quota=200000 \
  --ulimit nproc=4096:4096 --ulimit nofile=4096:4096 \
  --tag localhost/feruca-measure-2026-12-20:latest --file Containerfile .
podman run --rm --network=none --cpus=2 --memory=4g --pids-limit=2048 \
  --blkio-weight 10 localhost/feruca-measure-2026-12-20:latest \
  bash /work/scripts/<script>.sh
```

Host scripts were `build-image.sh`,
`run-in-container.sh`,
`pairs-icu.sh`,
and `icu-version.sh`.

- Statically discovered commands and reachable paths:
  `cargo` invokes `rustc` to compile the harness,
  size library,
  and vendored crates;
  `javac` compiles `MeasureIcu.java`;
  `java` runs ICU4J;
  container scripts run `measure`,
  `java`,
  `cargo check` for the expected compile failure,
  `stat`,
  `sha256sum`,
  and `wc`;
  no feruca lifecycle script,
  `build.rs`,
  plugin,
  network call,
  or prebuilt artifact exists;
  feruca runtime reads only compiled-in tables and `std`.
  Expected writes are inside the container filesystem (`/work`,
  `/work/targets`,
  `/cargo-home`,
  `/work/size-out`,
  `/work/java-classes`).
  Network is disabled for build and run (`--network=none`);
  no host session bus,
  home directory,
  or repository mount is passed;
  no credential is read or passed.
- Files inspected to establish the manifest:
  feruca `Cargo.toml`,
  `README.md`,
  `src/lib.rs`,
  `src/consts.rs`,
  `src/collator.rs`,
  `src/sort_key.rs`,
  `src/tables.rs`;
  the published crate `Cargo.lock`;
  the measurement sources and Containerfile in the run scratch folder;
  the vector of environment values is the image `ENV` list only
  (`PATH`,
  `RUSTC`,
  `CARGO_HOME`,
  `CARGO_NET_OFFLINE`,
  linker and archiver variables,
  `CARGO_TARGET_DIR`).
- Ceilings:
  build scope `MemoryMax=8G`,
  `MemorySwapMax=8G`,
  `CPUQuota=200%`,
  `TasksMax=4096`,
  `IOWeight=1`,
  `RuntimeMaxSec=1800`;
  container runs were wrapped in `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax=6G`,
  `MemorySwapMax=6G`,
  `CPUQuota=200%`,
  `TasksMax=2048`,
  `IOWeight=1`,
  and `RuntimeMaxSec` of `300`,
  `600`,
  or `900` per script;
  container `--cpus=2 --memory=4g --pids-limit=2048 --blkio-weight 10`.
- Success,
  failure,
  cleanup,
  stop:
  success is container/build exit status 0 and expected log lines;
  a failure or expected compile refusal keeps its full output in its own `keep/` file;
  every run uses `--rm`;
  no container or unit of another run was touched;
  on an undeclared command,
  path,
  or network endpoint the run stops and records it.

### E-M2 Size measurement

- Claim and relevance:
  size difference added by feruca to a small comparison library
  for the host and Android targets;
  gate:
  size measurement;
  status:
  **measured**.
- Primary source and candidate:
  feruca `0.13.0`,
  commit `5ac1de908474d1e986d023d38b160909ac699158`;
  measurement source `size-lib/src/lib.rs` and `size-lib/Cargo.toml` in the run scratch folder.
- Command and working directory:
  build in the image (`Containerfile`),
  cwd `/home/user/Monochromatic/.claude/worktrees/pi-measure-feruca-for-the-shared-search-tie-order` on host,
  `/work/size-lib` in container;
  `sizes.sh` ran `stat` and `sha256sum`.
- OS,
  architecture,
  image:
  Linux x86-64 host;
  container image digest `sha256:3f0c77fd6f4bcfae3058b063e419ccd5da6954621acb091bb2ceafc52b46f822`.
- Environment boundaries:
  no credentials,
  no network,
  no host mount;
  exit status 0;
  elapsed not timed (image build log shows build times).
- Output excerpt:
  `2088344 /work/size-out/host-candidate.so`,
  `270776 /work/size-out/host-baseline.so`,
  `2088424 /work/size-out/android-candidate.so`,
  `277672 /work/size-out/android-baseline.so`.
- Outcome:
  host difference `+1817568` bytes;
  Android difference `+1810752` bytes;
  log `keep/raw/sizes.log`,
  build log `keep/logs/image-build-attempt-2.log`.

### E-M3 Speed measurement

- Claim and relevance:
  key-making and sort times for the candidate,
  desktop key,
  and ICU4J;
  gate:
  speed measurement;
  status:
  **measured** with spread and interleaved ratios.
- Primary source and candidate:
  feruca `0.13.0`,
  commit `5ac1de908474d1e986d023d38b160909ac699158`;
  measurement source `harness/src/main.rs`,
  `harness/src/desktop_key.rs`,
  `java-src/MeasureIcu.java` in the run scratch folder.
- Command and working directory:
  `/work/scripts/timing.sh` in container via `run-in-container.sh`;
  working directory `/work`;
  host cwd as in E-M2.
- OS,
  architecture,
  image:
  Linux x86-64 host;
  container image digest `sha256:3f0c77fd6f4bcfae3058b063e419ccd5da6954621acb091bb2ceafc52b46f822`;
  container limits as in E-M1.
- Environment boundaries:
  no credentials,
  no network,
  no host mount;
  exit status 0;
  container command elapsed not timed separately.
- Output excerpt:
  `keep/raw/timing.log`,
  lines with `arm=`,
  `task=`,
  `elapsed_ns=`,
  including the seven `spread` lines and the interleaved round lines;
  desktop key spread `492.672` to `522.157` ms over seven runs.
- Outcome:
  reported in section "Speed";
  log `keep/raw/timing.log`.

### E-M4 Order comparison

- Claim and relevance:
  how many names and which hard cases change position among feruca,
  desktop key,
  and ICU4J;
  gate:
  order comparison;
  status:
  **measured**.
- Primary source and candidate:
  feruca `0.13.0`,
  commit `5ac1de908474d1e986d023d38b160909ac699158`;
  hard-case list SHA-256 `61f14fb2661cf1393bdf63b4b3889c721cf7bb43cd0751beddaa5bd8623d8cba`.
- Command and working directory:
  `/work/scripts/order.sh` in container;
  working directory `/work`;
  commands quoted in section "Order".
- OS,
  architecture,
  image:
  Linux x86-64 host;
  container image digest `sha256:3f0c77fd6f4bcfae3058b063e419ccd5da6954621acb091bb2ceafc52b46f822`.
- Environment boundaries:
  no credentials,
  no network,
  no host mount;
  exit status 0;
  output excerpt:
  compare lines quoted in section "Order".
- Outcome:
  counts and hard-case lists in section "Order";
  log `keep/raw/order.log`;
  clean ICU4J pair log `keep/raw/pairs-icu.log`.

### E-M5 Concurrency limit

- Claim and relevance:
  whether one candidate value can serve several threads without a lock;
  gate:
  API and concurrency measurement;
  status:
  **measured**.
- Primary source and candidate:
  feruca `0.13.0`,
  commit `5ac1de908474d1e986d023d38b160909ac699158`,
  `src/collator.rs:107-123` and `src/collator.rs:184`;
  harness `size-lib/src/lib.rs`,
  `shared-check/src/main.rs`,
  `harness/src/main.rs`.
- Command and working directory:
  `/work/scripts/concurrency.sh` in container;
  working directory `/work`;
  `measure threads` and `cargo check --offline` in `/work/shared-check`.
- OS,
  architecture,
  image:
  Linux x86-64 host;
  container image digest `sha256:3f0c77fd6f4bcfae3058b063e419ccd5da6954621acb091bb2ceafc52b46f822`.
- Environment boundaries:
  no credentials,
  no network,
  no host mount;
  script exit status 0;
  the shared-reference compile check exited `101` with `E0596`.
- Output excerpt:
  `threads=4 each_own_collator=ok identical_results=true` and
  ``error[E0596]: cannot borrow data in an `Arc` as mutable``;
  log `keep/raw/concurrency.log`.
- Outcome:
  one value cannot serve several threads without a lock;
  each thread holds its own `Collator` or callers add a lock.

### E-M6 ICU4J version and pair probe

- Claim and relevance:
  exact ICU,
  CLDR,
  UCA,
  and Unicode versions of the Android stand-in;
  gate:
  environment measurement;
  status:
  **measured**.
- Primary source:
  ICU4J `79.1` jar SHA-256 `28b292e60d0d00c496bae88a15b2615f89f781be13670aeac9dc90f189570e07`;
  `com.ibm.icu.util.VersionInfo` and `com.ibm.icu.util.LocaleData.getCLDRVersion()`.
- Command and working directory:
  `icu-version.sh` in container;
  `MeasureIcu version` ran in `/work/scripts/version.sh`;
  working directory `/work`.
- OS,
  architecture,
  image:
  Linux x86-64 host;
  container image digest `sha256:3f0c77fd6f4bcfae3058b063e419ccd5da6954621acb091bb2ceafc52b46f822`.
- Environment boundaries:
  no credentials,
  no network,
  no host mount;
  both commands exited 0;
  elapsed not timed.
- Output excerpt:
  `icu=79.1.0.0`,
  `cldr=49.0.0.0`,
  `coll=153.144.0.0`,
  `uca=18.0.0.0`,
  `unicode=18.0.0.0`;
  logs `keep/raw/icu-version-attempt-4.log` and `keep/raw/version.log`.
- Outcome:
  ICU4J 79.1 with CLDR 49.0 and UCA 18.0 models Android's root collator in this measurement;
  no Android device was read.

## Limits and open questions

- This file is unapproved and non-final;
  it recommends nothing and ranks nothing.
- No Android device was read,
  so the Android version and exact device order remain open.
- The measurement harness is not the application search index;
  index integration and real result lists remain for the implementation and device steps.
- The two candidate measurements are separate;
  the vet report and ranking remain open.
- No host service,
  package,
  or configuration was changed by this run.
- No process,
  container,
  or `systemd-run` unit started by this run is left.
