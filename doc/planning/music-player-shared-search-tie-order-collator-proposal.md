# Shared Search tie order collator proposal

Status:
proposal,
unapproved and non-final.
The owner declares completion.
This round writes this document only,
with no product code and no new measurement.
It compares the candidates researched on 2026-12-20 and gives this round's ranking.
The owner decides the tie order.

## What is being decided

The music player's Search is moving into one Rust crate,
`package/music-player/search-core`,
which both the desktop app and Android will call ([the shared Search plan](music-player-shared-search-on-uniffis-jni-backend.md)).
Results that tie on relevance tier and name length are ordered by the displayed name,
then by display path,
folder before track,
then library position.
The tie order is the collation each app puts on the displayed name.

The desktop orders names with `collation_key` in `package/music-player/search-core/src/folder_rail.rs:31-40`,
called through `ordering_key` in `package/music-player/search-core/src/search_index_rank.rs:139-144`.
It lowercases,
decomposes to NFD,
drops combining marks,
then compares the remaining code points.
Android orders them with `railCollator()` in `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FolderRail.kt:266-270`,
a `java.text.Collator` for `Locale.ROOT` at `PRIMARY` strength with `CANONICAL_DECOMPOSITION`,
cached per candidate as a `CollationKey` in `SearchIndexRank.kt:202-212`.

On 2026-12-20 the owner chose "Research a shared collator first" ([the owner answers record](../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md),
section "The order of tied Search results on Android").
That record describes the option's gain as locale-aware order on both apps and its costs as changing the desktop's order too,
adding a dependency,
and delaying Android's switch.
The decision this proposal asks of the owner is which order both apps use,
judged by one order a person can predict on both apps at a cost a phone accepts.

The ICU4X and feruca measurement rounds used different hard-case lists and different harnesses.
Their positions are therefore quoted with the list and file they belong to,
and are not compared across rounds as if they were one scale.

## Governing skill, scope and evidence limits

- Governing skill:
  [`.claude/skills/choosing-technology/SKILL.md`](../../.claude/skills/choosing-technology/SKILL.md),
  commit `c61fd6a9b99e7d11b0c3e4a95d87616fcec5b041`,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Subject and scope:
  the tie order of shared music-player Search results on the desktop and Android,
  including package cost,
  dependency surface,
  order behavior,
  and the suggested option of separate orders with Android keys over the boundary.
- Start and last updated:
  2026-12-20,
  with the last update at 2026-12-20T11:23:10-05:00.
- Base components and overlays:
  the collator candidates are inspectable open-source local technology.
  Active overlays are incumbent replacement,
  multi-platform claims,
  and the native or generated-code boundary where noted per candidate.
  No candidate is a managed service,
  handles credentials or private data,
  or runs in a high-trust agent boundary.
  The licence and supply-chain checks are recorded per candidate.
- Hard constraints applied:
  one order on both apps from one implementation;
  build on the repository-pinned edition-2024 Rust toolchain for Linux,
  `x86_64-pc-windows-gnu`,
  `aarch64-apple-darwin`,
  and Android `aarch64-linux-android` and `x86_64-linux-android` at minSdk 26,
  with no system library the NDK does not ship;
  Unicode Collation Algorithm with CLDR root data,
  root locale,
  primary strength and canonical decomposition where the ranking needs them;
  sort keys or comparisons usable by the ranker for one million tracks and a page of up to 500 rows;
  licence accepted by both apps;
  inspectable source mapped to a published artifact;
  and no credential,
  network,
  process or unsafe candidate surface in the search boundary.
- Discovery limit:
  the candidate set comes from the owner decision,
  prior vet and measurement records,
  repository incumbents,
  and the session suggestion named in the brief.
  No broad registry or web enumeration was run in this round,
  so discovery is not saturated by the skill's definition.
- Validation limit:
  the vet and measurement rounds read upstream source and ran bounded measurement harnesses,
  not the full upstream CI-equivalent suites for every platform.
  The skill's full finalist validation is therefore incomplete.
  The ranking in this proposal is provisional for the owner,
  not an adoption recommendation,
  and no decision record or product code is changed.

The catalog rules for a new crate version are recorded in [`rust-catalog.toml`](../../rust-catalog.toml),
[`package/cargo-shadow/cli/README.md`](../../package/cargo-shadow/cli/README.md),
and [`package/monorepo-task/core-exec/README.md`](../../package/monorepo-task/core-exec/README.md).

- The resolver picks the newest release older than `minimumReleaseAge`,
  which `rust-catalog.toml` sets to `1440` minutes,
  with a known publish time,
  because `minimumReleaseAgeStrict = true` refuses when none fits and missing time never grants an exemption.
- `trustPolicy = "no-downgrade"` applies to the publisher history,
  with `trustPolicyExclude` exceptions and a skip for releases older than `trustPolicyIgnoreAfter` (`525600` minutes);
  `trustLockfile = true` checks only registry versions new since the base revision.
- A refused release is set aside for the newest older release that passes,
  and if none older passes the refusal stops the cargo command;
  the monorepo-task `rust-frozen-lockfile` push check runs the frozen catalog check,
  and its daily update runs `cargo-shadow update` and checks packages afterward.

## Candidates and hard gates

### ICU4X `icu_collator`

- Discovery source:
  the owner decision record names ICU4X as the candidate,
  both app locks already hold ICU4X crates,
  and the measurement round recorded its behavior.
- Base category and overlays:
  inspectable open-source local technology;
  incumbent replacement,
  generated-code boundary,
  multi-platform.
- Hard-gate outcome:
  passes on source and bounded measurement.
  `icu_collator` is Unicode-3.0 and `utf16_iter` is Apache-2.0 OR MIT,
  both accepted by both apps.
  Its archives map to commits and its data compiles in as generated Rust with no system ICU.
  Source has unsafe blocks and generated `unsafe` data calls,
  recorded in the vet.
  The measurement built the host and `aarch64-linux-android` cdylibs;
  Windows GNU and macOS arm64 were not built.
  Upstream tests,
  conformance and full CI were not run.

### The desktop's own key on both apps

- Discovery source:
  repository incumbent in `search-core/src/folder_rail.rs` and `search_index_rank.rs`.
- Base category and overlays:
  inspectable open-source local code already in the shared crate;
  incumbent replacement and multi-platform.
- Hard-gate outcome:
  passes.
  It adds no dependency,
  uses the existing `unicode-normalization` dependency of `search-core`,
  and has no native artifact.
  It was measured as the desktop control arm in both measurement rounds.

### `feruca`

- Discovery source:
  the prior feruca vet and measurement rounds named in the brief,
  from the owner decision and general knowledge of Rust UCA implementations.
- Base category and overlays:
  inspectable open-source local technology;
  incumbent replacement,
  generated-code boundary,
  multi-platform.
- Hard-gate outcome:
  passes screening with recorded limits.
  Code is MIT and generated Unicode data terms are stated in its README and headers;
  both `MIT` and `Unicode-3.0` are accepted by both apps.
  Its archive maps to tag `v0.13.0`.
  It has no primary-only strength,
  no public sort key,
  and `collate` requires `&mut self`.
  Its upstream tests,
  conformance suite and benchmark were not run.

### `rust_icu`

- Discovery source:
  the brief and the prior `rust_icu` vet.
- Base category and overlays:
  inspectable open-source local technology;
  native FFI boundary,
  multi-platform,
  incumbent replacement.
- Hard-gate outcome:
  exits at the required-platform and build-from-source gate.
  `rust_icu_ucol` 5.8.0 links external ICU4C libraries `icuuc`,
  `icui18n` and `icudata`,
  or Windows names `icuuc`,
  `icuin` and `icudt`.
  At Android minSdk 26 the NDK has no ICU library;
  API 31 and 32 `libicu.so` exports no `ucol` symbols,
  and API 33 exports unversioned `ucol` symbols while the crate expects its linked library names and versioned symbols.
  Windows GNU and macOS also have no system ICU4C development libraries.
  The crate bundles no ICU copy,
  so it cannot build for the required targets from source alone.
  No build,
  test,
  size,
  speed or order measurement was run.

### Each app keeping its own order

- Discovery source:
  the session suggestion recorded in the brief;
  the project has not decided or measured it.
- Base category and overlays:
  not a new collator library,
  but a change to the shared index data model and UniFFI surface,
  using Android's existing platform ICU and the desktop's existing key;
  incumbent replacement,
  multi-platform,
  and a JNI boundary.
- Status:
  not measured or validated.
  It fails the one-order requirement by design.
  The section "What separate orders would need" records what the code would require.

## The options

### ICU4X `icu_collator` in the shared crate for both apps

#### How it works

`icu_collator` implements the Unicode Collation Algorithm over compiled CLDR root data,
CLDR 49.0.0 and Unicode 18.0.0.
With default `compiled_data`,
a caller builds one `CollatorBorrowed<'static>` at root locale,
`Strength::Primary`,
and calls `write_sort_key_to` or `compare`.
Normalization to NFD is always on and cannot be turned off.
The measured release is `icu_collator` 2.4.1,
the release the measurement names as what a catalog floor `>=2.4.0` resolves to on crates.io with the release-age cutoff alone,
with companion ICU4X crates at 2.4.0.
The borrowed value is immutable and its methods take `&self`;
in the measurement it was asserted `Send + Sync`,
shared through `&` by four threads with no lock,
and all four produced checksum `3885257882509312212`.

#### What it adds for good

- A new workspace dependency in `search-core` and a catalog entry for `icu_collator`.
- The measured resolved tree contains `icu_collator` 2.4.1,
  `icu_collator_data` 2.4.0,
  `icu_normalizer` 2.4.0,
  `icu_properties` 2.4.0,
  `icu_provider` 2.4.0,
  `icu_collections` 2.4.0,
  `icu_locale_core` 2.4.0,
  `icu_locale_fallback` 2.4.0,
  `smallvec` 1.16.7,
  `utf8_iter` 1.1.0 and `utf16_iter` 1.1.0.
  Against the existing locks,
  the vet records that desktop adds `icu_collator`,
  `icu_collator_data` and `utf16_iter`,
  and Android adds those plus `icu_normalizer`,
  `icu_normalizer_data` and `icu_properties`.
- A one-function cdylib gained 1488440 bytes with the candidate against 271048 without on `x86_64-unknown-linux-gnu`,
  a difference of 1217392 bytes.
  On `aarch64-linux-android` it gained 1484016 against 277936,
  a difference of 1206080 bytes.
- The desktop's order changes:
  on the ICU4X measurement list the candidate differs from the desktop key at 914640 of 1000000 generated names and at 97 of 101 hard cases.
  Android's order stays the measured ICU order:
  the candidate and ICU4J 79.1 differ at 0 positions on both lists.

#### What it gives up

- The desktop's simpler lowercase,
  NFD,
  mark-drop order changes on most measured names.
- The catalog's trust policy has not been checked for 2.4.1.
  Its archive names commit `3d5634b4091910082a0ef19ac96e47a65cb10a85`,
  published 2026-12-03T18:58:55Z,
  with no matching `icu@2.4.1` tag,
  and that commit is on `release/2.4`,
  not on `main`.
  2.4.0 is tagged `icu@2.4.0` and has its crates.io release,
  and the source differs in `comparison.rs`,
  `elements.rs` and `provider.rs` by 421 diff lines,
  with fixes for canonical combining class sorting and primary ignorable handling between them.
  Whether the catalog accepts 2.4.1 or sets it aside for 2.4.0,
  and whether 2.4.0 orders these cases the same,
  is unmeasured.
- Sort keys depend on the collator data and code version,
  so a stored key survives no data update;
  Search computes keys for candidate names at selection time.
- The owned `Collator` path uses provider payloads that are neither `Send` nor `Sync` without `icu_provider/sync`;
  the measured path uses the compiled-data borrowed value.
- The size figures are one-function cdylibs,
  not app or APK size,
  and the phone timing and memory were not measured.

#### What was measured

- Size:
  +1217392 bytes on `x86_64-unknown-linux-gnu` and +1206080 bytes on `aarch64-linux-android`,
  in `doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md`.
- Key generation over 1000000 names against desktop control in the same interleaved round:
  median ratio 1.6245,
  min 1.4929,
  max 1.8001,
  outside the control spread of 1.2737.
  Absolute medians:
  desktop 548.012 ms,
  candidate 849.036 ms,
  ICU4J 506.239 ms.
- Sort of 500 names,
  including key generation:
  median ratio 1.5903,
  range 1.2498 to 2.4268,
  control spread 1.4497;
  the lower end is inside that spread and reported as noise.
  Absolute medians:
  desktop 0.227 ms,
  candidate 0.352 ms,
  ICU4J 0.297 ms.
- Sort of 100000 names,
  including key generation:
  median ratio 1.5248,
  range 1.4209 to 2.0809,
  control spread 1.1434;
  both ends are outside that spread.
  Absolute medians:
  desktop 56.450 ms,
  candidate 86.525 ms,
  ICU4J 44.518 ms.
- Order:
  against desktop,
  914640 differing positions of 1000000 generated names and 97 of 101 hard cases;
  against ICU4J 79.1,
  0 of 1000000 and 0 of 101.
- Thread sharing:
  `send_sync=yes`,
  `lock_used=no`,
  four threads with `rounds_per_thread=20` over `sample_names=5000`,
  one shared checksum.
- Source and evidence records:
  `doc/audit/evidence-on-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md`.

#### Where the depicted names land

Positions are in the 101-name TSV hard-case sort of the ICU4X measurement.
The candidate and ICU4J 79.1 have the same positions there.
- `!` 6,
  `！` 7,
  `!Name` 8,
  `A` 28,
  `a` 29,
  `Ａ` 34,
  `é` 47,
  `l` 50,
  `ł` 52,
  `Name` 55,
  `o` 56,
  `ø` 58,
  `ss` 60,
  `ß` 61,
  `е` 70,
  `ё` 71,
  `あ` 82,
  `ア` 84.
- `!Name` sorts with punctuation before `Name`;
  `!` and fullwidth `！` sit together;
  `A` and `a` tie at primary and are separated by code point,
  with fullwidth `Ａ` in the same primary group;
  `l` and `ł` sit together,
  as do `o` and `ø`,
  and `ss` with `ß`;
  `е` and `ё` sit together;
  `あ` and `ア` sit with the small and halfwidth kana.

#### Effort to build, as a cost

The cost is a catalog entry and dependency,
a shared ranker change from `String` keys to byte keys or comparison,
the deletion of Android's Kotlin collation path in step 7,
a catalog trust check,
and a device check on the Pixel 6.
It also changes the desktop order,
which the owner's option text already listed as a cost.

### The desktop's own key on both apps

#### How it works

`collation_key` lowercases,
decomposes to NFD,
drops combining marks,
and returns the remaining code points as a `String`.
The index calls `ordering_key`,
which returns ASCII lowercase directly and calls `collation_key` otherwise.
Android would call the shared index's Rust order and drop its ICU collator comparison,
while the desktop keeps its current key.

#### What it adds for good

- No new dependency and no new library bytes:
  `collation_key` and `unicode-normalization` are already in `search-core`.
- Both apps get one order from one function.
- The desktop order does not change.

#### What it gives up

- Android's current locale-aware order changes:
  the desktop key differs from the ICU4J 79.1 stand-in at 914640 of 1000000 generated names and 97 of 101 hard cases in the ICU4X measurement list.
- Letters that do not decompose under NFD keep raw code points:
  `ø`,
  `ł`,
  `æ`,
  `ß`,
  `ẞ` and other non-decomposing letters sort far from their base letters.
- Fullwidth forms and kana are not folded:
  `！` and `Ａ` sort near the end by code point,
  and halfwidth katakana lands away from kana.
- Punctuation is not ignored,
  so `!Name` sorts before `Name`,
  which is at least predictable from code point.
- A phone user sees Android's current order change to a simpler order that is less locale-aware.

#### What was measured

It is the desktop control in both measurement rounds.
- ICU4X measurement list:
  key generation median 548.012 ms for 1000000 names,
  sort of 500 names median 0.227 ms including keys,
  sort of 100000 names median 56.450 ms including keys,
  spread 27.37 percent for key generation,
  44.97 percent for sort 500,
  and 14.34 percent for sort 100000.
  Order differs from ICU4J 79.1 at 914640 of 1000000 generated names and 97 of 101 hard cases.
- Feruca measurement list:
  key generation median 524.370 ms for 1000000 names,
  sort of 500 names median 13.7 us with precomputed keys,
  sort of 100000 names median 5.153 ms with precomputed keys,
  spread 5.86 percent of the median for key generation.
  Order differs from ICU4J 79.1 at 1000329 of 1000331 combined names and 329 of 331 hard cases,
  with equal-key positions broken stably by input order in that round.
- Evidence:
  `doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md` and `doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md`.

#### Where the depicted names land

Positions are in the 101-name TSV hard-case sort of the ICU4X measurement.
- `!` 3,
  `!Name` 4,
  `A` 22,
  `a` 23,
  `é` 37,
  `l` 39,
  `Name` 42,
  `o` 43,
  `ss` 44,
  `ß` 46,
  `ø` 51,
  `ł` 56,
  `е` 64,
  `ё` 65,
  `あ` 78,
  `ア` 84,
  `！` 97,
  `Ａ` 99.
- `!Name` sorts before `Name`;
  `ø` and `ł` sort after `o` and `l`;
  `ß` sorts after `ss` by code point;
  fullwidth `！` and `Ａ` sort at the far end;
  `あ` and `ア` are ordered separately by code point.

#### Effort to build, as a cost

The shared crate already carries the function.
The cost is deleting Android's Kotlin rank and collator path in step 7 and accepting the Android order change.
It is the smallest change of the shared-order options,
but effort does not lower its rank.

### `feruca`

#### How it works

`feruca` 0.13.0 is a from-scratch Rust Unicode Collation Algorithm implementation with CLDR 49 root and DUCET tables from Unicode 18.0.0.
`Collator::default()` uses CLDR root,
shifted variable handling,
and byte-value tiebreak.
Canonical decomposition is applied in `collate`.
Its public API has one comparison method,
`collate(&mut self, a, b)`,
which takes `&mut self` and returns `Ordering`.
It exposes no strength setting and no public sort key,
so comparison always continues into secondary,
tertiary and quaternary levels,
and callers compare pairwise.
One `Collator` value cannot be shared across threads through `&self`;
the measured build used one `Collator` per thread in a thread-local `RefCell`.

#### What it adds for good

- A dependency on `feruca` plus `bstr`,
  `postcard` and `cobs` beyond both locks,
  with MIT code and Unicode License Agreement terms stated for generated data in the README and file headers.
- A one-function cdylib gained 2088344 bytes with the candidate against 270776 without on `x86_64-unknown-linux-gnu`,
  a difference of 1817568 bytes.
  On `aarch64-linux-android` it gained 2088424 against 277672,
  a difference of 1810752 bytes.
- It gives a root UCA order with secondary and tertiary weights,
  so lower case sorts before upper case,
  unaccented before accented,
  `ø` and `ł` sort near `o` and `l`,
  and `ß` sorts beside `strasse` and `Straße`.
- Both apps get one order from one implementation.

#### What it gives up

- Primary-strength comparison cannot be requested:
  pairs that desktop and ICU4J treat as equal at primary are separated by feruca,
  and Android's case-insensitive and accent-insensitive order changes.
- Default shifted variable handling moves a punctuation-leading name:
  `!song` sorts beside `song`,
  not beside `!`.
- There is no sort key,
  so the index cannot cache a key per candidate as Android does today;
  every comparison recomputes collation elements.
- Each thread or worker needs its own collator,
  or callers add a lock.
- Its order differs from ICU4J 79.1 at 813910 of 1000331 combined names and 226 of 331 hard cases,
  and from desktop at 1000331 of 1000331 and 331 of 331 in its measurement list.
- The crate is maintained by one maintainer,
  its published archive omits tests and test data,
  its CI has one Ubuntu test job with floating nightly,
  and its generated data generator was not rerun by the vet.
- Its Unicode data terms are stated in README and headers,
  not as a separate licence file or SPDX expression in `Cargo.toml`.
- Size and speed figures come from its own probe shape and harness,
  not the ICU4X probe,
  and the phone was not measured.

#### What was measured

From `doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md`:
- Size:
  +1817568 bytes on `x86_64-unknown-linux-gnu`,
  +1810752 bytes on `aarch64-linux-android`.
- One million names:
  feruca sort median 1036.968 ms against desktop key generation median 524.370 ms,
  ratio median 1.946,
  range 1.836 to 2.256.
  Feruca has no key,
  so this is a pairwise sort against a key-making arm.
- Sort of 500 names:
  desktop key sort median 13.7 us with precomputed keys,
  feruca sort median 604.4 us,
  ratio median 44.832,
  range 39.580 to 105.925 including a first-round outlier of 1446.9 us;
  other rounds lay in 563.3 to 604.4 us.
- Sort of 100000 names:
  desktop key sort median 5.153 ms with precomputed keys,
  feruca sort median 41.128 ms,
  ratio median 7.799,
  range 6.840 to 8.046.
- Order:
  against desktop,
  1000331 differing positions of 1000331 combined names and 331 of 331 hard cases;
  against ICU4J,
  813910 differing positions of 1000331 and 226 of 331 hard cases.
- Concurrency:
  four threads each with their own collator produced identical order;
  a shared `Arc<Collator>` compile check failed with `E0596` and exit status 101.
- Pair probe:
  `"ß"` against `"ss"` is desktop 1,
  feruca 1,
  ICU4J 0;
  `"a"` against `"A"` is desktop 0,
  feruca -1,
  ICU4J 0;
  `"あ"` against `"ア"` is desktop -1,
  feruca -1,
  ICU4J 0;
  `"!"` against `"！"` is desktop -1,
  feruca -1,
  ICU4J 0.
- Evidence:
  `doc/audit/evidence-on-feruca-for-the-shared-search-tie-order-2026-12-20.md`.

#### Where the depicted names land

Positions are in the combined 1000331-name order of the feruca measurement,
where the 331 hard cases are sorted among the 1000000 generated names.
- Feruca:
  `!` 1,
  `！` 2,
  `a` 98000,
  `ａ` 98001,
  `A` 98002,
  `Ａ` 98003,
  `é` 228044,
  `l` 304683,
  `ł` 304686,
  `o` 453037,
  `ø` 453045,
  `!song` 638335,
  `song` 638356,
  `ß` 638369,
  `strasse` 638371,
  `Straße` 638374,
  `е` 824643,
  `ё` 824645,
  `あ` 893554,
  `ア` 893555.
- Desktop on the same list:
  `!` 4,
  `!song` 3887,
  `a` 127117,
  `A` 127118,
  `é` 248420,
  `l` 324090,
  `o` 465652,
  `strasse` 643184,
  `Straße` 643187,
  `ß` 813938,
  `ø` 813946,
  `ł` 813952,
  `е` 824628,
  `ё` 824629,
  `あ` 893543,
  `ア` 957581,
  `！` 1000302,
  `Ａ` 1000306.
- ICU4J 79.1 on the same list:
  `！` 12,
  `!` 13,
  `a` 130045,
  `A` 130046,
  `Ａ` 130062,
  `é` 251358,
  `l` 327028,
  `ł` 327029,
  `o` 468592,
  `ø` 468598,
  `!song` 3897,
  `song` 646120,
  `ß` 646129,
  `strasse` 646132,
  `Straße` 646133,
  `е` 824643,
  `ё` 824644,
  `あ` 893554,
  `ア` 893555.
- On this list feruca puts `a` before `A`,
  keeps `l` with `ł` and `o` with `ø`,
  keeps `ß` with `strasse` and `Straße`,
  and puts `!song` with `song`.
  `ss` itself is not in the feruca hard-case list;
  the pair probe records `ß` against `ss` as desktop 1,
  feruca 1,
  ICU4J 0.

#### Effort to build, as a cost

The cost is adding the dependency,
changing the ranker from cached keys to pairwise `collate` calls with one collator per thread,
removing Android's Kotlin rank and collator path in step 7,
and checking the phone timing and memory,
none of which has a sort-key path today.

### `rust_icu` and why it left

#### How it works

`rust_icu_ucol` 5.8.0 wraps ICU4C collation through generated bindgen bindings and links an external native ICU4C on every target.
It offers root UCA collation at primary strength with canonical decomposition and sort keys by source,
so its capability fit passed.

#### What it adds for good

- One ICU4C-backed order that can match Android's platform ICU if the linked ICU version and settings match.
- Rust crates `rust_icu_ucol` and its workspace dependencies under Apache-2.0,
  with added Cargo crates under accepted licences and ICU4C itself Unicode-3.0.
- It adds no compiled-in data and no Rust collation tables.

#### What it gives up

- It requires an external ICU4C library on every target:
  Linux needs system ICU headers and libraries,
  Windows GNU and macOS need a supplied ICU4C build,
  and Android minSdk 26 has no NDK ICU library.
- Shipping an ICU4C copy per target would add its own source-to-artifact provenance and native build.
  On the host,
  ICU 78.3 `libicuuc.so.78.3`,
  `libicui18n.so.78.3` and `libicudata.so.78.3` measured 2451504,
  4024880 and 33112920 bytes;
  these are host observations,
  not target sizes.
- Its default build runs bindgen with ICU headers and libclang,
  and its non-bindgen path still links external ICU4C.
- Maintenance has an open release-credential issue,
  so recent merged fixes have not reached a release.
- The order depends on whichever ICU4C data version is linked,
  which is not fixed by the crate.

#### What was measured

No candidate build,
test,
size,
speed or order measurement was run.
The vet read the source,
downloaded the published crates,
verified their checksums,
probed the NDK r30 sysroot and host ICU,
and recorded the blocking platform gate.
Evidence:
`doc/audit/evidence-on-rust-icu-ucol-for-the-shared-search-tie-order-2026-12-20.md`.

#### Where the depicted names land

Not measured.
Source says ICU4C at root,
primary strength and canonical decomposition would follow the linked ICU version's order,
but no positions were produced for the depicted names.

#### Effort to build, as a cost

Not assessed past the hard-gate exit,
because building would first require supplying and auditing ICU4C for Android,
Windows GNU and macOS.

### Each app keeping its own order

#### What separate orders would need

The shared index does not take an ordering key today.
`SearchIndex` stores display paths,
normalized titles,
lengths,
buckets,
folder records and the top cache,
with no collation key.
`PreparedBatch` carries paths,
normalized titles,
lengths,
buckets and folder sightings,
also with no key.
The key is built only for a candidate that survives or ties at the integer tier and length cut:
`keyed` in `search_index_rank.rs:167-177` calls `ordering_key` on the displayed name,
stores the resulting `String` in `Keyed`,
and `full_order` compares `left.key.cmp(&right.key)`.
`FolderRecord` holds `name`,
`norm`,
`nlen` and `nested_or_prefixed`,
with no key.

To let each app supply its own order,
the shared index would need:
- a stored key for each track title and each folder record,
  carried in `PreparedBatch` and `SearchIndex`,
  and filled by `append`,
  `replace_library` and the folder records of `replace_paths`;
- a UniFFI `append` surface that carries key bytes with each path batch,
  and matching key arguments for `replace_library` and the folder table of `replace_paths`;
- Android computes its `CollationKey` bytes for each track title and top-level folder name with `railCollator()` or the same settings,
  and sends them across the boundary;
- desktop computes `collation_key` in Rust and passes those keys,
  so the stored keys compare bytewise in one `full_order`;
- a rule for path replacement:
  track titles do not change under `replace_paths`,
  so title keys survive,
  but top-level folder names can change and their keys must be recomputed or passed;
- the same title derivation rule on Android as the index uses,
  because the index now derives the key from `track_title_for(path)` in Rust;
  passing title key bytes alongside paths avoids duplicating `track_title_for` in Kotlin.

What would rule it out:
- The stated job is one order a person can predict on both apps;
  this option keeps two orders,
  and the measured desktop and ICU4J stand-in differ at 97 of 101 hard cases and 914640 of 1000000 generated names.
- Storing one key per track and folder for one million tracks,
  and transferring key bytes with every append batch,
  has no measured size,
  time or memory figure.
  If that storage or transfer exceeds the phone budget,
  the option is ruled out on cost.
- A stale or missing folder key after `replace_paths`,
  or a title key computed by a different rule than `track_title_for`,
  would put results in the wrong order.
- The owner requiring a single shared order rules it out without a measurement.

#### What it adds for good

- No new Rust collator dependency on Android and no new library bytes there.
- The desktop order does not change.
- Android keeps its own platform ICU order,
  whose version on the device is unmeasured.

#### What it gives up

- One shared order across the apps is given up by design.
- The shared index gains stored key data and a larger boundary surface.
- The order remains device-dependent through Android's platform ICU version.

#### What was measured

Nothing new in this round.
The positions it would keep are the desktop column and the ICU4J 79.1 column already recorded:
on the 101-name ICU4X list,
desktop and ICU4J differ at 97 positions;
on the ICU4X generated list,
they differ at 914640 of 1000000.
Key storage and boundary cost are unmeasured.

#### Where the depicted names land

Under this option desktop keeps the desktop positions in "Where the depicted names land" under "The desktop's own key on both apps",
and Android keeps the ICU4J 79.1 positions in "Where the depicted names land" under "ICU4X `icu_collator` in the shared crate for both apps",
since the candidate and ICU4J agreed at every position there.
The two columns differ on the depicted names at:
`ø` and `ł` (ICU puts them with `o` and `l`,
desktop puts them after `o` and `l` by code point),
`ß` beside `ss` (desktop has `ss` then `ß` by code point,
ICU ties them at primary),
`！` and `Ａ` (ICU groups them with `!` and `A` at primary,
desktop sends them to the far end),
and `あ` and `ア` (ICU groups them at primary,
desktop orders them far apart).
Both columns put `A` before `a` and `е` with `ё` on that list,
because both break their equal-key tie by name code point.

#### Effort to build, as a cost

The cost is a new index data model for keys,
new UniFFI parameters on append and replacement,
Kotlin key computation and transfer per batch,
and a folder-key rule.
This is a larger shared-core change than calling one Rust collator.

## What is not known and what it could change

- No Android device was read.
  ICU4J 79.1 on a JVM stood in for Android's platform ICU,
  reporting ICU 79.1.0.0,
  CLDR 49.0.0.0 and Unicode 18.0.0.0.
  The platform ICU and CLDR versions on a Pixel 6 or any device are unread.
  If the device ICU differs from ICU4J 79.1,
  ICU4X may no longer match Android's current order on some names,
  and separate orders would follow the device version.
- The two measurement rounds used different hard-case lists:
  101 names in the ICU4X TSV list and 331 names in the feruca TXT list.
  They also used different harnesses:
  the ICU4X round sorted the 101 hard cases alone,
  broke equal keys by code point and index,
  and included key generation in sort timings;
  the feruca round sorted the 331 hard cases within the 1000000 generated names,
  sorted stably by input order,
  compared precomputed keys for desktop and ICU4J against pairwise feruca comparison,
  and compared feruca sort against desktop key generation on the one-million task.
  Cross-round position and speed comparisons are therefore not one harness's comparison.
  A single harness could change exact positions and timing ratios.
- The catalog's `minimumReleaseAge` and trust policy were not run for `icu_collator`.
  The policy holds new releases for 1440 minutes and applies `no-downgrade` trust,
  with `trustPolicyIgnoreAfter = 525600` minutes.
  2.4.0 was published by `robertbastian`,
  and 2.4.1 was published by `Manishearth` on 2026-12-03T18:58:55Z,
  days before the 2026-12-20 measurement,
  so the 1440-minute release-age hold has passed;
  the vet did not query their trust levels,
  so whether 2.4.1 passes no-downgrade against 2.4.0 is unknown.
  If 2.4.1 is set aside,
  the floor `>=2.4.0` can resolve to 2.4.0,
  and whether 2.4.0 orders the combining-order and primary-ignorable cases differently is unmeasured.
  The commits between the tag and the 2.4.1 commit fix canonical combining class sorting and primary ignorable handling after an identical prefix,
  which are order-affecting changes.
- No app binary or APK size,
  peak memory,
  allocation count,
  or phone timing was measured.
  Size figures are one-function cdylib differences from probes with different exported functions.
  A phone budget could change the cost rating.
- Full upstream test suites,
  conformance runs,
  Windows GNU and macOS builds,
  and the feruca tests and data generator check were not run.
  They could reveal a build or conformance failure that changes a hard-gate or rating.
- The ICU4X measurement did not compile the owned `Collator` auto-traits,
  measure sort-only time,
  or measure allocation and peak memory.
- Separate orders has no measurement of key bytes,
  per-track storage,
  batch transfer or folder-key handling.
  Those figures could rule it out on cost or require a different index design.
- The matching decision,
  whether Android matches with Rust Unicode tables instead of its ICU,
  is separate and still open.

## Criteria, ratings and ranking

### Criteria and weights

The criteria follow the job:
one order a person can predict on both apps,
at a cost a phone accepts.
Effort to build is stated for each option as a cost and is not a scored criterion;
it neither raises nor lowers a rank.

- C1,
  one shared order on both apps from one implementation,
  weight 5.
- C2,
  order quality for a person on the measured lists:
  root UCA primary order with canonical decomposition,
  letters without decomposition grouped with their bases,
  width and kana folded,
  punctuation significant and predictable,
  weight 4.
- C3,
  cost the phone carries:
  added library bytes,
  runtime at page scale and at one million names,
  and stored or transferred key data,
  weight 5.
- C4,
  dependency and supply-chain surface:
  new crates,
  licence terms,
  maintenance and release provenance,
  and trust-policy exposure,
  weight 1.

Weights sum to 15,
so the maximum earned score is 60.

### Ratings

Each exact rating is 0 through 4.
Low-signal ratings give a range whose midpoint is provisional.
- ICU4X `icu_collator`:
  C1 4 high,
  C2 4 medium,
  C3 3 medium,
  C4 3 medium.
  C2 is medium because no device ICU was read.
  C3 is medium because timing is host-container and phone cost is unmeasured.
  C4 is medium because the catalog trust check was not run.
- Desktop key on both apps:
  C1 4 high,
  C2 1 high,
  C3 4 medium,
  C4 4 high.
  C3 is medium because timing is host-container and phone cost is unmeasured.
- `feruca`:
  C1 4 high,
  C2 2 medium,
  C3 1 medium,
  C4 2 medium.
  C2 is medium because its order was measured on its own list only.
  C3 is medium because timing is host-container and phone cost is unmeasured.
  C4 is medium because its licence data terms and maintenance are weaker.
- Separate orders:
  C1 0 high,
  C2 2 medium,
  C3 2 low,
  C4 3 medium.
  C3 is low with range 1 through 3 and midpoint 2,
  because storage and batch transfer are unmeasured.
- `rust_icu` is not rated:
  it exited at the required-platform hard gate.

### Score arithmetic

```text
# doc/planning/music-player-shared-search-tie-order-collator-proposal.md
weights: C1=5 C2=4 C3=5 C4=1
ratings: icu4x=4,4,3,3 desktop=4,1,4,4 feruca=4,2,1,2 separate=0,2,2,3
maximum: (5+4+5+1)*4 = 60
ICU4X: 5*4 + 4*4 + 5*3 + 1*3 = 20+16+15+3 = 54; 54/60*100 = 90.0
Desktop key: 5*4 + 4*1 + 5*4 + 1*4 = 20+4+20+4 = 48; 48/60*100 = 80.0
Feruca: 5*4 + 4*2 + 5*1 + 1*2 = 20+8+5+2 = 35; 35/60*100 = 58.3
Separate orders: 5*0 + 4*2 + 5*2 + 1*3 = 0+8+10+3 = 21; 21/60*100 = 35.0
Separate orders low C3=1: 5*0 + 4*2 + 5*1 + 1*3 = 16; 16/60*100 = 26.7
Separate orders high C3=3: 5*0 + 4*2 + 5*3 + 1*3 = 26; 26/60*100 = 43.3
```

### Sensitivity

One input changes at a time.
- Raising the equal-default weight C4 from 1 through 5 leaves the order unchanged.
  At C4=5,
  the maximum is 76,
  and scores are ICU4X 66/76 = 86.8,
  desktop key 64/76 = 84.2,
  feruca 43/76 = 56.6,
  separate orders 33/76 = 43.4.
- Moving every medium or low exact rating one step down and up leaves the order unchanged:
  ICU4X lowest move is C3 3 to 2,
  giving 49/60 = 81.7,
  still higher than desktop key's baseline 48/60 = 80.0;
  desktop key lowest move is C3 4 to 3,
  giving 43/60 = 71.7,
  and its baseline is 48/60 = 80.0;
  feruca highest move is C3 1 to 2,
  giving 40/60 = 66.7,
  and its lowest move is C3 1 to 0,
  giving 30/60 = 50.0;
  separate orders highest move is C3 to 3,
  giving 26/60 = 43.3,
  lower than feruca's lowest 30/60 = 50.0.
- The low-signal range endpoints are included in the separate orders range line in the score arithmetic block.
- Stability covers one-at-a-time changes only,
  not simultaneous changes to several weights or ratings.

### Ranking and reasons

The ranking of passing options is:
ICU4X `icu_collator` > desktop key on both apps > `feruca` > separate orders.
`rust_icu` is outside the ranking because it exits at the required-platform hard gate.

- ICU4X beats the desktop key because both give one shared order,
  while ICU4X keeps Android's measured ICU order at 0 differing positions on both lists,
  groups letters without decomposition and folds fullwidth forms and kana,
  where the desktop key changes Android to a code-point order that separates those forms.
  The desktop key is cheaper in bytes and time,
  but cost is one criterion and does not outweigh the order gap,
  and ICU4X's measured 1217392 added host bytes,
  median key-generation ratio 1.6245 and sort-500 median ratio 1.5903 are a cost whose phone budget is still unmeasured.
- The desktop key beats `feruca` because both give one shared order,
  while the desktop key adds no dependency or bytes and is the speed baseline,
  and feruca has no primary-only mode,
  shifts punctuation so `!song` sorts with `song`,
  offers no sort key,
  and is 44.832 times the desktop 500-name sort median in its round,
  at 1817568 added host bytes.
  Feruca's UCA root is closer to locale-aware in some letters,
  but it still differs from the ICU4J stand-in at 813910 of 1000331 names and 226 of 331 hard cases,
  and its cost and dependency surface are larger.
- Feruca beats separate orders because feruca gives one order on both apps and has measured size,
  speed and order figures,
  while separate orders keeps two orders by design,
  so fails the stated job,
  and its key storage and boundary cost is unmeasured.
- `rust_icu` is not ranked against them because it cannot build for Android minSdk 26 or the other desktop targets from source alone.

This round puts ICU4X `icu_collator` first for the stated job.
The owner decides;
if the owner prefers keeping the desktop order and avoiding new library bytes over Android's locale-aware order,
the desktop key is the ranked alternative.
Adoption has not occurred,
and no decision record or product code is changed.

## Figures and verification

Every measured figure in the figures block is checked against the file named on its line by a script.
Positions are checked against the hard-case entries of their measurement file.
Score arithmetic is checked by recomputing from the weights and ratings in this document.

```text
# doc/planning/music-player-shared-search-tie-order-collator-proposal.md
# figures:begin
icu4x-release | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: `icu_collator` 2.4.1,
icu4x-size-host | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: size x86_64-unknown-linux-gnu with=1488440 without=271048 difference=1217392
icu4x-size-android | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: size aarch64-linux-android with=1484016 without=277936 difference=1206080
icu4x-names | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: names count=1000000 sha256=f41127a1a6fcff358d61a06c62efd52df00d489cbf8a0e09d47566965c3e6036
icu4x-hard-count | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: hard_cases count=101 sha256=cca0384c72b70cd9d32e2453eeda1990e6441515fd88932eeea90b75a08cae17
icu4x-order-generated | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: order generated candidate_vs_desktop=914640 candidate_vs_icu4j=0 desktop_vs_icu4j=914640
icu4x-order-hard | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: order hard_cases candidate_vs_desktop=97 candidate_vs_icu4j=0 desktop_vs_icu4j=97
icu4x-timing-keygen | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: timing keygen 1000000 desktop min_ns=471653937 max_ns=600759565 median_ns=548012202 spread_max_over_min=1.2737 spread_percent=27.37
icu4x-timing-keygen-icu | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: timing keygen 1000000 icu min_ns=818123259 max_ns=964515329 median_ns=849035753 spread_max_over_min=1.1789 spread_percent=17.89
icu4x-timing-keygen-icu4j | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: timing keygen 1000000 icu4j min_ns=449710320 max_ns=708652337 median_ns=506238788 spread_max_over_min=1.5758 spread_percent=57.58
icu4x-ratio-keygen | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: ratio keygen 1000000 icu_vs_desktop min=1.4929 max=1.8001 median=1.6245
icu4x-timing-sort500-desktop | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: timing sort 500 desktop min_ns=191772 max_ns=278009 median_ns=227062 spread_max_over_min=1.4497 spread_percent=44.97
icu4x-timing-sort500-icu | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: timing sort 500 icu min_ns=339424 max_ns=485391 median_ns=352175 spread_max_over_min=1.4300 spread_percent=43.00
icu4x-timing-sort500-icu4j | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: timing sort 500 icu4j min_ns=214030 max_ns=441255 median_ns=297279 spread_max_over_min=2.0617 spread_percent=106.17
icu4x-ratio-sort500 | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: ratio sort 500 icu_vs_desktop min=1.2498 max=2.4268 median=1.5903
icu4x-timing-sort100k-desktop | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: timing sort 100000 desktop min_ns=51206591 max_ns=58547099 median_ns=56450006 spread_max_over_min=1.1434 spread_percent=14.34
icu4x-timing-sort100k-icu | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: timing sort 100000 icu min_ns=82335891 max_ns=106556332 median_ns=86524846 spread_max_over_min=1.2942 spread_percent=29.42
icu4x-timing-sort100k-icu4j | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: timing sort 100000 icu4j min_ns=38225801 max_ns=50489197 median_ns=44517884 spread_max_over_min=1.3208 spread_percent=32.08
icu4x-ratio-sort100k | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: ratio sort 100000 icu_vs_desktop min=1.4209 max=2.0809 median=1.5248
icu4x-concurrency | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: concurrency send_sync=yes lock_used=no threads=4 rounds_per_thread=20 sample_names=5000 checksum=3885257882509312212
icu4x-release-commit | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: named_commit=3d5634b4091910082a0ef19ac96e47a65cb10a85 on_main=no on_release_2_4=yes commits_from_tag=7
icu4x-release-diff | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: The crate source differs from 2.4.0 only in `src/comparison.rs`,
icu4x-release-diff-lines | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: (421 diff lines),
icu4x-release-published | doc/audit/evidence-on-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: published 2026-12-03T18:58:55Z,
icu4x-release-tag | doc/audit/evidence-on-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: `git ls-remote --tags` found no `icu@2.4.1` or other 2.4.1 tag.
icu4x-release-main | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: compare `main...3d5634b4` is `diverged` with `ahead_by: 3`,
icu4x-release-main-behind | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: `behind_by: 148`;
icu4x-release-branch | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: compare `release/2.4...3d5634b4` is `behind` with `ahead_by: 0`,
icu4x-crates-desktop | doc/audit/evidence-on-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: desktop adds `icu_collator` 2.4.0 (Unicode-3.0),
icu4x-crates-desktop2 | doc/audit/evidence-on-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: `icu_collator_data` 2.4.0 (Unicode-3.0) and `utf16_iter`
icu4x-crates-android | doc/audit/evidence-on-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: Android adds those three plus `icu_normalizer` 2.4.0 (Unicode-3.0),
icu4x-crates-android2 | doc/audit/evidence-on-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: `icu_normalizer_data` 2.4.0 (Unicode-3.0) and `icu_properties` 2.4.0
icu4x-crates-smallvec | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: `smallvec` 1.16.7,
icu4x-crates-utf | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: `utf8_iter` 1.1.0 and `utf16_iter` 1.1.0.
icu4x-icu4j-version | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: versions icu4j=79.1.0.0 cldr=49.0.0.0 unicode=18.0.0.0
icu4x-resolved-crates | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: The resolved Rust dependency tree in `keep/measurements-1.log` has `icu_collator` 2.4.1,
feruca-version | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: feruca `0.13.0`,
feruca-size-host | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: baseline `270776` bytes,
feruca-size-host-candidate | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: candidate `2088344` bytes,
feruca-size-host-diff | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: difference `+1817568` bytes.
feruca-size-android | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: baseline `277672` bytes,
feruca-size-android-candidate | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: candidate `2088424` bytes,
feruca-size-android-diff | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: difference `+1810752` bytes.
feruca-counts | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: `measure gen` reported `generated=1000000 hard=331 total=1000331`.
feruca-order-feruca-desktop | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: compare a=feruca b=desktop total=1000331 different=1000331 hard_total=331 hard_different=331
feruca-order-feruca-icu4j | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: compare a=feruca b=icu4j total=1000331 different=813910 hard_total=331 hard_different=226
feruca-order-desktop-icu4j | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: compare a=desktop b=icu4j total=1000331 different=1000329 hard_total=331 hard_different=329
feruca-timing-1m | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: median `1036.968` ms,
feruca-timing-1m-desktop | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: median `524.370` ms,
feruca-ratio-1m | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: median `1.946`,
feruca-range-1m | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: range `1.836` to `2.256`.
feruca-timing-sort500-desktop | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: median `13.7` us,
feruca-timing-sort500 | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: median `604.4` us,
feruca-ratio-sort500 | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: median `44.832`,
feruca-range-sort500 | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: range `39.580` to `105.925`.
feruca-outlier-sort500 | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: The highest feruca round is `1446.9` us,
feruca-other-sort500 | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: the other rounds lie in `563.3` to `604.4` us
feruca-timing-sort100k-desktop | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: median `5.153` ms,
feruca-timing-sort100k | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: median `41.128` ms,
feruca-ratio-sort100k | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: median `7.799`,
feruca-range-sort100k | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: range `6.840` to `8.046`.
feruca-spread | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: spread `5.86` percent of the median
feruca-threads | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: threads=4 each_own_collator=ok identical_results=true
feruca-arc | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: failed with `E0596: cannot borrow data in an Arc as mutable`
feruca-pair-sharp | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: "ß"	"ss"	desktop=1	feruca=1	icu4j=0
feruca-pair-case | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: "a"	"A"	desktop=0	feruca=-1	icu4j=0
feruca-pair-kana | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: "あ"	"ア"	desktop=-1	feruca=-1	icu4j=0
feruca-pair-punct | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: "!"	"！"	desktop=-1	feruca=-1	icu4j=0
feruca-pair-accent | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: "e"	"é"	desktop=0	feruca=-1	icu4j=0
feruca-pair-upper | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: "a"	"A"	desktop=0	feruca=-1	icu4j=0
rust-icu-version | doc/audit/evidence-on-rust-icu-ucol-for-the-shared-search-tie-order-2026-12-20.md | literal: `rust_icu_ucol` version `5.8.0`.
rust-icu-link | doc/audit/evidence-on-rust-icu-ucol-for-the-shared-search-tie-order-2026-12-20.md | literal: `rust_icu_sys/build.rs:414-435` links `icuuc`,
rust-icu-link2 | doc/audit/evidence-on-rust-icu-ucol-for-the-shared-search-tie-order-2026-12-20.md | literal: `icudata` (or Windows `icuuc`,
rust-icu-ndk | doc/audit/evidence-on-rust-icu-ucol-for-the-shared-search-tie-order-2026-12-20.md | literal: NDK r30's API 26 through 30 sysroot directories have no `libicu.so`;
rust-icu-api31 | doc/audit/evidence-on-rust-icu-ucol-for-the-shared-search-tie-order-2026-12-20.md | literal: API 31 and 32 `libicu.so` export no `ucol` symbols;
rust-icu-api33 | doc/audit/evidence-on-rust-icu-ucol-for-the-shared-search-tie-order-2026-12-20.md | literal: API 33 and newer `libicu.so` export 25 unversioned `ucol` symbols.
rust-icu-libs | doc/audit/evidence-on-rust-icu-ucol-for-the-shared-search-tie-order-2026-12-20.md | literal: ICU 78.3 shared libraries `/usr/lib/libicuuc.so.78.3`,
rust-icu-libs2 | doc/audit/evidence-on-rust-icu-ucol-for-the-shared-search-tie-order-2026-12-20.md | literal: `/usr/lib/libicui18n.so.78.3` and `/usr/lib/libicudata.so.78.3` are 2,451,504,
rust-icu-libs3 | doc/audit/evidence-on-rust-icu-ucol-for-the-shared-search-tie-order-2026-12-20.md | literal: 4,024,880 and 33,112,920 bytes.
icu4x-abs-keygen1 | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: keygen 1,000,000 is 548.012 ms desktop,
icu4x-abs-keygen2 | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: 849.036 ms candidate,
icu4x-abs-keygen3 | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: 506.239 ms ICU4J;
icu4x-abs-sort500-1 | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: sort 500 is 0.227 ms desktop,
icu4x-abs-sort500-2 | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: 0.352 ms candidate,
icu4x-abs-sort500-3 | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: 0.297 ms ICU4J;
icu4x-abs-sort100k-1 | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: sort 100,000 is 56.450 ms desktop,
icu4x-abs-sort100k-2 | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: 86.525 ms candidate,
icu4x-abs-sort100k-3 | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: 44.518 ms ICU4J.
edition | package/music-player/search-core/Cargo.toml | literal: edition = "2024"
rust-icu-issues | doc/audit/evidence-on-rust-icu-ucol-for-the-shared-search-tie-order-2026-12-20.md | literal: Issue 417 "Expired release credentials" is open since 2026-10-26,
policy-age | rust-catalog.toml | literal: minimumReleaseAge = 1440
policy-ignore-after | rust-catalog.toml | literal: trustPolicyIgnoreAfter = 525600
policy-trust | rust-catalog.toml | literal: trustPolicy = "no-downgrade"
policy-strict | rust-catalog.toml | literal: minimumReleaseAgeStrict = true
policy-lockfile | rust-catalog.toml | literal: trustLockfile = true
policy-publish-time | package/cargo-shadow/cli/README.md | literal: generate-lockfile --publish-time <now minus minimumReleaseAge>
policy-no-older | package/cargo-shadow/cli/README.md | literal: If no older release passes and fits,
icu4x-publisher-2-4-0 | doc/audit/evidence-on-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: by `robertbastian`,
icu4x-publisher-2-4-1 | doc/audit/evidence-on-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: by `Manishearth`.
rust-icu-license | doc/audit/evidence-on-rust-icu-ucol-for-the-shared-search-tie-order-2026-12-20.md | literal: license = "Apache-2.0"
# Hard-case positions in the ICU4X measurement's 101-name list.
icu-pos-bang | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | icupos: width_ascii_exclamation 6 3 6
icu-pos-fullbang | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | icupos: width_fullwidth_exclamation 7 97 7
icu-pos-bangname | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | icupos: punct_bang_name 8 4 8
icu-pos-A | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | icupos: case_single_upper 28 22 28
icu-pos-a | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | icupos: case_single_lower 29 23 29
icu-pos-fullA | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | icupos: width_fullwidth_A 34 99 34
icu-pos-eacute | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | icupos: marks_lower_e_acute 47 37 47
icu-pos-l | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | icupos: no_decomp_plain_l 50 39 50
icu-pos-lstroke | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | icupos: no_decomp_l_stroke_lower 52 56 52
icu-pos-Name | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | icupos: punct_plain_name 55 42 55
icu-pos-o | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | icupos: no_decomp_plain_o 56 43 56
icu-pos-oslash | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | icupos: no_decomp_o_slash_lower 58 51 58
icu-pos-ss | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | icupos: no_decomp_plain_ss 60 44 60
icu-pos-sharps | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | icupos: no_decomp_sharp_s 61 46 61
icu-pos-cyr-ye | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | icupos: cyrillic_ye 70 64 70
icu-pos-cyr-yo | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | icupos: cyrillic_yo 71 65 71
icu-pos-hira | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | icupos: kana_hiragana_a 82 78 82
icu-pos-kata | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | icupos: kana_katakana_a 84 84 84
# Hard-case positions in the feruca measurement's combined 1000331-name order.
fer-pos-bang | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | ferpos: ! 1 4 13
fer-pos-fullbang | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | ferpos: ！ 2 1000302 12
fer-pos-a | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | ferpos: a 98000 127117 130045
fer-pos-fulla-lower | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | ferpos: ａ 98001 1000307 130063
fer-pos-A | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | ferpos: A 98002 127118 130046
fer-pos-fullA | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | ferpos: Ａ 98003 1000306 130062
fer-pos-eacute | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | ferpos: é 228044 248420 251358
fer-pos-l | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | ferpos: l 304683 324090 327028
fer-pos-lstroke | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | ferpos: ł 304686 813952 327029
fer-pos-o | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | ferpos: o 453037 465652 468592
fer-pos-oslash | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | ferpos: ø 453045 813946 468598
fer-pos-bangsong | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | ferpos: !song 638335 3887 3897
fer-pos-song | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | ferpos: song 638356 643175 646120
fer-pos-sharps | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | ferpos: ß 638369 813938 646129
fer-pos-strasse | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | ferpos: strasse 638371 643184 646132
fer-pos-Strasse | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | ferpos: Straße 638374 643187 646133
fer-pos-cyr-ye | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | ferpos: е 824643 824628 824643
fer-pos-cyr-yo | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | ferpos: ё 824645 824629 824644
fer-pos-hira | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | ferpos: あ 893554 893543 893554
fer-pos-kata | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | ferpos: ア 893555 957581 893555
# Quotations checked in their sources.
quote-research | doc/decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md | literal: Research a shared collator first
# figures:end
```

## What a second reader found (gate review of 2026-12-20T11:51:33-05:00)

A reviewer from another model vendor than this proposal's author read it against the measurements,
their raw outputs and the code,
before the options went to the owner.
The session that asked for the review accepted these findings.
Where one contradicts a section of this proposal,
the finding holds until the proposal is revised.

- Scope.
  The desktop's key orders more than tied Search results:
  `collation_key` also orders the folder index (`package/music-player/search-core/src/folder_index.rs`)
  and the folder rail (`package/music-player/desktop-app/src/folder_rail.rs`),
  and its own comment says the rail and Search share it so that they order alike.
  Android's `railCollator()` likewise serves `FolderRail.kt`,
  `FolderIndex.kt` and `AsciiCollation.kt`.
  So an option that changes the tie order changes the rail and the folder index with it,
  or leaves each app ordering its rail one way and its Search another.
  Step 7 cannot delete Android's collation path unless the rail and the folder index move too.
- What ICU4X costs against what ships.
  The desktop arm of the measurement skipped the shortcut for ASCII names that the shipped `ordering_key` takes,
  so the ratios of 1.62,
  1.59 and 1.52 understate ICU4X's cost against today's desktop.
  Android has an ASCII shortcut of its own.
  Against the ICU4J stand-in,
  which the proposal never states,
  the raw rounds give ICU4X about 1.8 times the key making and 1.7 to 2.8 times the sort of 100,000 names.
  The names sorted were paths with folder and extension,
  not titles,
  and the first 500 are root files that both orders sort alike,
  so that sample cannot tell the orders apart.
  No figure comes from a phone.
- "Android's order stays".
  No record names the ICU that any Android device carries.
  ICU4J 79.1 and ICU4X both carry CLDR 49,
  so no difference between them shows that two implementations of one data set agree,
  not that a device agrees.
  A device at the app's lowest supported release carries a much older ICU.
  What ICU4X does give,
  and the proposal does not say,
  is one order on every device.
  Reading the collator of a phone and of an emulator at the lowest supported release would settle how far they differ.
- Coverage.
  The settings of the two arms match and the zero is real.
  The generated names use a small set of ASCII syllables,
  kana,
  Han,
  lowercase Cyrillic,
  digits and symbols,
  and the 101 hard cases are short,
  with no ignorable or format characters,
  no Arabic,
  Hebrew,
  Thai or Indic script,
  no typographic punctuation and no emoji.
  The longer hard-case list never ran on ICU4X.
  The measured release itself fixed bugs in combining order and in primary ignorables,
  which the hard cases barely touch.
- Counts of positions.
  Where two orders differ,
  the count of positions that differ is inflated by shifts and is quoted as if it were a size.
  In the table of 101 hard cases 97 positions differ,
  while 639 of 5,050 pairs are ordered differently.
  No score uses such a count;
  the reason that puts the desktop's key over `feruca` leans on one.
- `feruca`'s speed.
  Its 44.832 times is against desktop keys made beforehand,
  while ICU4X's sorts include making the keys;
  across the two rounds `feruca` sorted 100,000 names in 41.1 ms and ICU4X in 86.5 ms.
  The speed rating that separates them is not supported,
  though the ranking holds without it.
- The ranking's margin.
  ICU4X leads the desktop's key by 6 points of 60 under weights the author chose.
  One step down on two criteria at once gives a tie.
  The check of sensitivity varied one thing at a time.
- The catalog.
  The release-age rule passes.
  The trust rule applies,
  and there is a precedent the proposal omits:
  ICU4X 2.4.0 crates needed exact-version exceptions from the owner for a changed publisher
  (`rust-catalog.toml`,
  `doc/planning/browser-selector.md`),
  and 2.4.1 changed publisher again.
  A refusal sets the lock aside to 2.4.0 and stops the push check.
- Options not considered.
  ICU4X with root data only,
  which would cut most of the added 1.2 MB.
  Weights taken from ICU for ASCII names,
  with ICU4X for the rest.
  A better shared key with no dependency:
  compatibility decomposition,
  folds for letters that do not decompose,
  and a fold for kana.
  For separate orders,
  a callback that asks the app for the keys of one group of tied rows,
  in place of stored keys.
