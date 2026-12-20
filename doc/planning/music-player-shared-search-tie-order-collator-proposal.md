# Shared Search tie order collator proposal

Status:
proposal,
unapproved and non-final.
The owner declares completion.
This round revises only this document,
with no product code and no new measurement.
It answers the second reader's findings against the measurements,
and it adds the two records that landed after those findings:
[the ICU4X measurements against what ships][against-what-ships] and [the matching-text record][matching].
The owner decides the tie order and the companion matching question.

## What is being decided

The music player's Search is moving into one Rust crate,
`package/music-player/search-core`,
which both the desktop app and Android will call ([the shared Search plan][shared-search-plan]).
Results that tie on relevance tier and name length are ordered by the displayed name,
then by display path,
folder before track,
then library position.
The tie order is the collation each app puts on the displayed name.

The decision is larger than tied Search results alone.
One key orders tied Search results,
the folder rail and the folder index on each app.

On the desktop,
`collation_key` in `package/music-player/search-core/src/folder_rail.rs:31-40` lowercases,
decomposes to NFD,
drops combining marks,
and compares the remaining code points.
Search calls it through `ordering_key` in `package/music-player/search-core/src/search_index_rank.rs:144-149`,
with an ASCII lowercase shortcut for plain ASCII names.
The folder index calls it in `folder_name_order` in `package/music-player/search-core/src/folder_index.rs:258-266`,
tying equal keys by code point.
The desktop folder rail imports it in `package/music-player/desktop-app/src/folder_rail.rs:24`,
takes each cell label's key in `group_collation_key` at lines 344 to 346,
and sorts the groups by that key at line 378.
Search's oracle also calls it,
but the three ordered surfaces are Search,
the rail and the folder index.

On Android,
`railCollator()` in the folder rail file,
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FolderRail.kt:266-270`,
returns a `java.text.Collator` for `Locale.ROOT` at `PRIMARY` strength with `CANONICAL_DECOMPOSITION`.
Search uses it in the rank file,
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchIndexRank.kt:314`,
comparing cached `CollationKey` values in `compareNames` at lines 203 to 212 and `fullOrder` at lines 226 to 232.
The folder rail calls it in `railSection` in `FolderRail.kt:286` to sort cell labels.
The folder index calls it in `folderNameOrder` in `FolderIndex.kt:208-215`,
tying equal primary results by code point.
The ASCII shortcut `AsciiCollation` in `AsciiCollation.kt` reads its weights
and its `usable` check from `railCollator()` at lines 35 and 38.

On 2026-12-20 the owner chose "Research a shared collator first" ([the owner answers record][owner-answers],
section "The order of tied Search results on Android").
That record lists the gain as locale-aware order on both apps and the costs as changing the desktop's order too,
adding a dependency and delaying Android's switch.
It also records that matching with Rust's Unicode tables instead of Android's ICU was left open.
The decision this proposal asks of the owner is which order both apps use on tied Search results,
the folder rail and the folder index,
judged by one order a person can predict on both apps at a cost a phone accepts,
together with the companion matching choice.

## Governing skill, scope and evidence limits

- Governing skill:
  [`.claude/skills/choosing-technology/SKILL.md`](../../.claude/skills/choosing-technology/SKILL.md),
  commit `c61fd6a9b99e7d11b0c3e4a95d87616fcec5b041`,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Subject and scope:
  the order of tied music-player Search results,
  the folder rail and the folder index on the desktop and Android,
  including package cost,
  dependency surface,
  order behavior,
  and the companion decision about matching text on Android.
- Start and last updated:
  2026-12-20,
  with the last update at 2026-12-20T13:23:27-05:00.
- Base components and overlays:
  the collator candidates are inspectable open-source local technology.
  Active overlays are incumbent replacement,
  multi-platform claims,
  and the native or generated-code boundary where noted per candidate.
  No candidate is a managed service,
  handles credentials or private data,
  or runs in a high-trust agent boundary.
  The licence and supply-chain checks are recorded per candidate.
- Hard constraints (gates,
  not scored):
  builds on the repository-pinned edition-2024 Rust toolchain for Linux,
  `x86_64-pc-windows-gnu`,
  `aarch64-apple-darwin`,
  and Android `aarch64-linux-android` and `x86_64-linux-android` at minSdk 26,
  with no system library the NDK does not ship;
  licence accepted by both apps;
  inspectable source mapped to a published artifact,
  with generated or unsafe code recorded and mapped;
  and no credential,
  network or process surface in the search boundary.
  The one shared order is the first scored criterion,
  not a gate,
  so an option that keeps two orders is scored and ranked rather than excluded.
- Discovery limit:
  the candidate set comes from the owner decision,
  prior vet and measurement records,
  repository incumbents,
  the second reader's suggestions,
  and the session suggestions named in the brief.
  No broad registry or web enumeration was run in this round,
  so discovery is not saturated by the skill's definition.
- Validation limit:
  the vet and measurement rounds read upstream source and ran bounded measurement harnesses,
  not full upstream CI-equivalent suites for every platform.
  The skill's full finalist validation is incomplete,
  and the new options added from the review are not measured.
  The ranking in this proposal is provisional for the owner,
  not an adoption recommendation,
  and no decision record or product code is changed.

The catalog rules for a new crate version are recorded in [`rust-catalog.toml`](../../rust-catalog.toml),
[`package/cargo-shadow/cli/README.md`](../../package/cargo-shadow/cli/README.md),
and [`package/monorepo-task/core-exec/README.md`](../../package/monorepo-task/core-exec/README.md).

## What step 7 can and cannot delete on Android

Step 7 of [the shared Search plan][shared-search-plan],
under the heading "7.
Kotlin:
Android switches to the shared index",
deletes `core/SearchIndex.kt`,
`SearchIndexBatch.kt`,
`SearchIndexLists.kt`,
`SearchIndexQuery.kt`,
`SearchIndexRank.kt`,
`SearchIndexText.kt`,
`SearchIndexTop.kt`,
`SearchMatcher.kt`,
and `AsciiCollation.kt`.
`AsciiCollation.kt` goes because only `SearchIndexRank.kt` and one log line in `SearchService.kt` use it.

Step 7 cannot delete `railCollator()` or its `java.text.Collator` call.
`railCollator()` lives in `FolderRail.kt`,
and `FolderRail.kt` and `FolderIndex.kt` still call it for the rail and the folder index.
Step 7 therefore removes Android's collation path for Search only.
Unless the rail and the folder index also move onto the shared key,
Android would order its Search results one way and its rail and folder index another.
A step that moves `FolderRail.kt` and `FolderIndex.kt` onto the shared key is what can remove `railCollator()`
and the platform-ICU collation path.

## What Android's order is documented to be

No Android device or emulator was read.
The Android arm of the follow-up measurement was ICU4J 79.1 on a JVM,
with Android's shipped `AsciiCollation` shortcut over `railCollator()`'s settings.
ICU4J 79.1 reported ICU 79.1.0.0 and Unicode 18.0.0.0,
and it carries CLDR 49.0.0.0.
ICU4X `icu_collator` 2.4.1 also carries CLDR 49 root data and Unicode 18.0.0.
Agreement between them is agreement between two implementations of one data set,
not evidence about any device.

What was measured is that ICU4X 2.4.1 and ICU4J 79.1 agree on every pair measured:
0 of 5,050 pairs on the 101-name list,
0 of 54,615 pairs on the 331-name list,
0 of 124,750 pairs on the chosen 500 titles,
0 of 4,999,950,000 pairs on the first 100,000 titles,
and 0 of 499,999,500,000 pairs on the 1,000,000 titles.
Android's shortcut arm likewise differs from raw ICU4J at 0 pairs on the measured lists.
The measured zero is real for those settings and that data set.

What is documented for Android devices is a different ICU by release.
The Android internationalization page's table gives:

- Android 8.0 to 8.1 (API levels 26 to 27):
  ICU 58.2,
  CLDR 30.0.3,
  Unicode 9.0.
- Android 9 (API level 28):
  ICU 60.2,
  CLDR 32.0.1,
  Unicode 10.0.
- Android 10 (API level 29):
  ICU 63.2,
  CLDR 34,
  Unicode 11.0.
- Android 11 (API level 30):
  ICU 66.1,
  CLDR 36,
  Unicode 13.0.
- Android 12 (API levels 31 to 32):
  ICU 68.2,
  CLDR 38.1,
  Unicode 13.0.
- Android 13 (API level 33):
  ICU 70.1,
  CLDR 40,
  Unicode 14.0.
- Android 14 (API level 34):
  ICU 72.1,
  CLDR 42,
  Unicode 15.0.
- Android 15 (API level 35):
  ICU 75.1,
  CLDR 45,
  Unicode 15.1.

The page's table stops at API level 35.
Android 17's official Developers Blog post says "ICU 78
and Unicode 17 support" and "Core internationalization libraries have been updated to ICU 78".

So Android devices carry a different ICU by release,
from ICU 58.2 at the app's lowest supported release (API 26 to 27) to ICU 78 at the newest documented release
(Android 17).
Android's order therefore already differs from one release to another,
and it is not one order today.
A collator inside the crate gives one order on every device,
because its data compiles into the app.
Separate orders that keep using the platform collator follow whichever ICU the device has.

Reading a device or emulator would replace documentation with the platform values.
It would report `VersionInfo.ICU_VERSION`,
`UCharacter.getUnicodeVersion()` and the CLDR version on API 26 and Android 17,
sort the hard-case lists and generated titles with `railCollator()` on those images to show how far ICU 58.2
and ICU 78 orders are from ICU4X 2.4.1,
check whether `AsciiCollation.usable` stays true on each platform,
and give phone timing and memory.
None of that was read.

## What the measurements cover and what they leave

The ICU4X follow-up measurement ran on 1,000,000 generated titles,
a chosen 500-title sample,
the first 100,000 titles,
the 101-name TSV hard-case list and the 331-name TXT hard-case list.
The generated names come from the desktop scale generator's `build_library(1000, 1000)` and `track_title_for`,
so they are titles,
not long paths with folder and extension as in the first ICU4X measurement.
The chosen 500 sample is every 2000th title,
not the first 500 root files.
The first ICU4X measurement's ratios are not comparable directly,
because it skipped the desktop ASCII shortcut,
used longer path strings and a different 500 sample.
The first ICU4X measurement did not run the 331-name list;
the follow-up record ran both hard-case lists on ICU4X,
and the 331 list was also run on raw ICU4J without the shortcut.

The zero between ICU4X and ICU4J is real with the settings matched,
but the coverage is limited.
The generated names use a small set of ASCII syllables,
kana,
Han,
lowercase Cyrillic,
digits and symbols.
The 101 hard cases are short,
with no ignorable or format characters,
no Arabic,
Hebrew,
Thai or Indic script,
no typographic punctuation and no emoji.
The longer 331-name list includes typographic punctuation,
emoji,
Hangul,
Han and Cyrillic examples,
and ICU4X agreed with ICU4J on all 54,615 of its pairs.
The measured release itself fixed bugs in combining order and in primary ignorables after an identical prefix
that the hard cases barely touch.
ICU4X with all data and ICU4X with root-order-only data produced the same key checksums
and the same order permutations on 1,000,000 titles,
the 101-name list and the 331-name list.

No phone timing,
memory,
allocation count,
APK or app binary size was measured.
Size figures are one-function cdylibs with the apps' release profile,
not app or APK size.
Windows GNU and macOS builds,
upstream conformance suites and full CI were not run.
The catalog trust check was not run.

## How far two orders differ in pairs of names

Counts of differing positions are inflated by shifts and are not used as a size here.
The follow-up record counts unordered pairs of names whose relative order differs out of all pairs instead.
On the measured lists,
desktop's key against ICU4X differs on:

- 639 of 5,050 pairs on the 101-name list,
  the same pairs as desktop against ICU4J and Android.
- 6,894 of 54,615 pairs on the 331-name list,
  the same pairs as desktop against ICU4J and Android.
- 4 of 124,750 pairs on the chosen 500 titles.
- 15,484 of 4,999,950,000 pairs on the first 100,000 titles.
- 2,970,878 of 499,999,500,000 pairs on the 1,000,000 titles.

ICU4X against ICU4J and Android differs on 0 pairs on every one of those lists.

The kinds of names that move,
with one example each from the follow-up record,
are:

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
  `131\u{20}\u{30A2}\u{30B5}\u{6D77}\u{20}Zuquin\u{20}Tekyrquin`,
  and `131\u{20}\u{305F}\u{30B5}\u{20}Quinquin\u{20}Quinvenmo` on the chosen 500 sample,
  ICU4X puts the katakana-starting title first,
  desktop puts the hiragana-starting title first.

`feruca`'s own record reports position counts,
not pair counts,
so this proposal does not quote them as a size.
Its pair probe records,
for example,
`"ß"` against `"ss"` as desktop 1,
feruca 1,
ICU4J 0;
`"a"` against `"A"` as desktop 0,
feruca -1,
ICU4J 0;
`"あ"` against `"ア"` as desktop -1,
feruca -1,
ICU4J 0;
`"!"` against `"！"` as desktop -1,
feruca -1,
ICU4J 0;
and `"e"` against `"é"` as desktop 0,
feruca -1,
ICU4J 0.

## Costs against what ships

The follow-up measurement timed the shipped paths as the apps call them,
with both shortcuts in place:
the desktop's `ordering_key`,
which lowercases plain ASCII directly and calls `collation_key` otherwise,
and Android's `AsciiCollation` shortcut over `railCollator()`,
with ICU4J 79.1 as the platform collator stand-in.
Five rounds ran with the arm order rotated each round,
and each ratio is against the desktop control in the same round.
The desktop control spread was 13.18 percent for key generation,
11.78 percent for sort of 500,
and 8.82 percent for sort of 100,000.

Key generation of 1,000,000 titles:

- Against the desktop shipped path,
  ICU4X's ratio is 2.4468 to 2.7985,
  median 2.6220,
  every end above the desktop control's 1.1318 spread.
  Absolute medians are desktop 201.290 ms,
  ICU4X 523.903 ms,
  Android 238.441 ms.
- Against Android's shipped path,
  ICU4X's ratio is 2.0537 to 2.3683,
  median 2.1520.
- Android's ratio to desktop is 1.1730 to 1.2487,
  median 1.1831,
  all above the desktop spread.

Sort of the chosen 500 titles with keys included:

- Against the desktop shipped path,
  ICU4X's ratio is 2.3012 to 2.6594,
  median 2.4600,
  every end above the desktop control's 1.1178 spread.
  Absolute medians are desktop 0.105 ms,
  ICU4X 0.268 ms,
  Android 0.354 ms.
- Against Android's shipped path,
  ICU4X's ratio is 0.6143 to 0.7955,
  median 0.7824.
  The lower end lies outside Android's own spread at the reciprocal comparison
  and the upper end lies inside Android's 1.3874 spread.
- Android's ratio to desktop is 3.0273 to 3.8382,
  median 3.3795,
  all above the desktop spread.

Sort of the first 100,000 titles with keys included:

- Against the desktop shipped path,
  ICU4X's ratio is 2.0064 to 2.6790,
  median 2.0766,
  every end above the desktop control's 1.0882 spread.
  Absolute medians are desktop 29.191 ms,
  ICU4X 60.789 ms,
  Android 88.663 ms.
- Against Android's shipped path,
  ICU4X's ratio is 0.4876 to 0.8620,
  median 0.7000.
  The lower end lies outside Android's spread at the reciprocal comparison
  and the upper end lies inside Android's 1.5136 spread.
- Android's ratio to desktop is 2.6249 to 4.2590,
  median 3.1078,
  all above the desktop spread.

Android's sort is slower than desktop and ICU4X on these mixed titles
because comparing an ASCII name with a non-ASCII name builds an ICU4J `CollationKey` for both names.
ICU4X is slower than the desktop shipped path on all three workloads measured here.

Bytes added,
from one-function cdylibs built with the apps' release profile:

- With all data on `x86_64-unknown-linux-gnu`:
  1,488,440 bytes with the candidate against 271,048 without,
  a difference of 1,217,392 bytes.
- With all data on `aarch64-linux-android`:
  1,484,016 bytes with the candidate against 277,936 without,
  a difference of 1,206,080 bytes.
- With root-order-only data on `x86_64-unknown-linux-gnu`:
  552,240 bytes with the candidate against 271,048 without,
  a difference of 281,192 bytes.
- With root-order-only data on `aarch64-linux-android`:
  548,264 bytes with the candidate against 277,936 without,
  a difference of 270,328 bytes.

Narrowing to root order cut the added bytes by 936,200 on the host and 935,752 on Android.
The generated root data directory has 17 files and 864,888 bytes.

`feruca`'s own measurement gives:

- Size:
  +1,817,568 bytes on `x86_64-unknown-linux-gnu` (2,088,344 against 270,776),
  and +1,810,752 bytes on `aarch64-linux-android` (2,088,424 against 277,672).
- One million names:
  feruca sort median 1,036.968 ms against desktop key generation median 524.370 ms,
  ratio median 1.946,
  range 1.836 to 2.256.
- Sort of 500 names:
  desktop key sort median 13.7 us with precomputed keys,
  feruca sort median 604.4 us,
  ratio median 44.832,
  range 39.580 to 105.925 including a first-round outlier of 1,446.9 us;
  the other rounds lie in 563.3 to 604.4 us.
- Sort of 100,000 names:
  desktop key sort median 5.153 ms with precomputed keys,
  feruca sort median 41.128 ms,
  ratio median 7.799,
  range 6.840 to 8.046.

Feruca's 44.832 ratio is against desktop keys made beforehand,
while ICU4X's sort times include making the keys.
Across the two rounds feruca sorted 100,000 names in 41.128 ms and ICU4X in 86.525 ms in the first ICU4X round
and 60.789 ms in the shipped-shortcut round.
The harnesses differ,
so no speed rating separates them,
and this round does not use that ratio to lower feruca against ICU4X.

Host ICU 78.3 libraries measured 2,451,504 bytes for `libicuuc.so.78.3`,
4,024,880 bytes for `libicui18n.so.78.3` and 33,112,920 bytes for `libicudata.so.78.3`;
these are host observations,
not target sizes.

## The catalog and the measured release with the precedent

[`rust-catalog.toml`](../../rust-catalog.toml) sets `minimumReleaseAge = 1440`,
`minimumReleaseAgeStrict = true`,
`trustPolicy = "no-downgrade"`,
`trustPolicyIgnoreAfter = 525600`,
and `trustLockfile = true`.
It has `icu_provider = ">=2.4.0"` and `icu_segmenter = ">=2.4.0"` entries,
and an `unicode-normalization = ">=0.1.26"` entry,
but no `icu_collator`,
`feruca`,
`bstr`,
`postcard` or `cobs` entry.
The resolver picks the newest release older than the release-age cutoff,
and a refused release is set aside for the newest older release that passes;
if no older release passes,
the refusal stops the command.
On a frozen check such as the `rust-frozen-lockfile` push check,
a refused release stops the command and leaves the lockfile as found.

Which crates and versions each option adds for each app:

- ICU4X `icu_collator` with all data:
  the measured candidate is `icu_collator` 2.4.1,
  with companion crates at 2.4.0.
  The measured resolved tree holds `icu_collator` 2.4.1,
  `icu_collator_data` 2.4.0,
  `icu_normalizer` 2.4.0,
  `icu_properties` 2.4.0,
  `icu_provider` 2.4.0,
  `icu_collections` 2.4.0,
  `icu_locale_core` 2.4.0,
  `icu_locale_fallback` 2.4.0,
  `smallvec` 1.16.7,
  `utf8_iter` 1.1.0,
  `utf16_iter` 1.1.0 and `zerovec` 0.11.9.
  Against the existing app locks,
  the vet records that desktop adds `icu_collator`,
  `icu_collator_data` and `utf16_iter`,
  and Android adds those plus `icu_normalizer`,
  `icu_normalizer_data` and `icu_properties`.
  The licences are Unicode-3.0 for the ICU4X crates and Apache-2.0 OR MIT for `utf16_iter`.
- ICU4X with root-order-only data:
  the same crates and versions in the app;
  the build additionally uses `icu4x-datagen` 2.4.0 as a build-time tool,
  not a linked app crate.
- The desktop's key on both apps:
  no new crate;
  it uses the existing `unicode-normalization` 0.1.26 in `search-core`.
- A better shared key with no dependency:
  no new crate;
  it uses the existing `unicode-normalization` 0.1.26 and fold tables in the crate.
- Weights taken from ICU for ASCII names with ICU4X for the rest:
  the same ICU4X crates and versions as the chosen data build,
  plus a fixed ASCII weight table compiled into the crate,
  with no new crate for the table.
- Each app keeping its own order:
  no new Rust collator crate;
  Android keeps its platform `java.text.Collator`,
  and the shared index gains stored key bytes or a callback surface.
- `feruca`:
  adds `feruca` 0.13.0,
  `bstr` 1.13.1,
  `postcard` 1.1.3 and `cobs` 0.3.0 beyond both app locks,
  with MIT for feruca and MIT OR Apache-2.0 for the others.
- `rust_icu`:
  would add `rust_icu_ucol` 5.8.0 and its workspace crates,
  `rust_icu_sys`,
  `rust_icu_common`,
  `rust_icu_uenum`,
  `rust_icu_ustring` and `rust_icu_release`,
  all Apache-2.0,
  and external ICU4C libraries;
  it exits at the platform gate and is not added to either app.

The catalog's trust rule has a precedent for exact-version exceptions on ICU4X 2.4.0 crates after a changed publisher.
`rust-catalog.toml` lists `icu_locale_fallback@2.4.0`
and `icu_locale_fallback_data@2.4.0` in `trustPolicyExclude` with the comment that they were approved on 2026-11-17
and verified against upstream Git.
[`doc/planning/browser-selector.md`](browser-selector.md),
under the heading "Cargo trust approval 2026-11-17T17:33:49-05:00",
records that the owner approved exact-version trust exceptions after `cargo-shadow` refused the new lockfile.
Both ICU4X crates had changed publisher,
and both matched a verified commit in the Unicode ICU4X repository,
`031d9e89f6a3fd26a14491e090729d46094328fd`.
The same heading records that the published source files
and original manifests matched the Git blobs at the commits recorded by Cargo.

What the measured release would need:

- `icu_collator` 2.4.0 was published 2026-10-22T08:56:53Z by `robertbastian`,
  and 2.4.1 was published 2026-12-03T18:58:55Z by `Manishearth`.
  The release-age hold has passed by the 2026-12-20 measurement.
  The trust policy has not been run for 2.4.1,
  and the vet did not query their trust levels.
- The 2.4.1 archive names commit `3d5634b4091910082a0ef19ac96e47a65cb10a85`.
  `git ls-remote --tags` found no `icu@2.4.1` or other 2.4.1 tag.
  That commit is on `release/2.4`,
  not on `main`;
  GitHub's compare of `main...3d5634b4` is `diverged` with `ahead_by: 3`,
  `behind_by: 148`,
  and `release/2.4...3d5634b4` is `behind` with `ahead_by: 0`,
  `behind_by: 5`.
  Seven commits separate the tag from `3d5634b4`:
  four unconsumed repository updates and three collator commits.
  The three collator commits fix canonical combining class sorting,
  fix primary ignorable handling after an identical prefix,
  and bump the collator version to 2.4.1.
  The crate source differs from 2.4.0 in `src/comparison.rs`,
  `src/elements.rs` and `src/provider.rs` (421 diff lines),
  plus tests and the version line;
  dependency ranges are unchanged.
- So the measured release 2.4.1 would need either the catalog trust check to accept it
  or an exact-version exception from the owner,
  recorded in `trustPolicyExclude` and in a planning record like the browser-selector approval,
  with the published files verified against the named commit.
  If 2.4.1 is refused,
  a non-frozen install sets the lock aside for `icu_collator` 2.4.0,
  and the frozen push check stops until the lock or an exception is settled.
  Whether 2.4.0 orders the combining-order and primary-ignorable cases the same as 2.4.1 is unmeasured.

## The options

### ICU4X `icu_collator` with all its data

#### How it works

`icu_collator` implements the Unicode Collation Algorithm over compiled CLDR root data,
CLDR 49.0.0 and Unicode 18.0.0.
With default `compiled_data`,
a caller builds one `CollatorBorrowed<'static>` at root locale and `Strength::Primary` and calls `write_sort_key_to`
or `compare`.
Normalization to NFD is always on.
The borrowed value is immutable and its methods take `&self`;
in the measurement it was asserted `Send + Sync`,
shared through `&` by four threads with no lock,
and all four produced checksum `3885257882509312212`.
Sort keys depend on the collator data and code version,
so a stored key survives no data update;
Search computes keys for candidate names at selection time.
The owned `Collator` path uses provider payloads that are neither `Send` nor `Sync` without `icu_provider/sync`;
the measured path uses the compiled-data borrowed value.

#### What changes in the three ordered surfaces

Desktop:
Search's `ordering_key`,
the folder index's `folder_name_order`
and the folder rail's `group_collation_key` all change from the desktop key's lowercase,
NFD,
mark-drop,
code-point order to the ICU4X root UCA primary order.
All three call the shared `collation_key` or its replacement in `search-core`,
so changing that one function changes all three together.

Android:
Search's tie order changes to the shared ICU4X order in step 7;
`AsciiCollation.kt` and `SearchIndexRank.kt` are deleted.
The folder rail and the folder index still call `railCollator()` unless they too are moved onto the shared key.
Step 7 cannot delete `railCollator()` because `FolderRail.kt` and `FolderIndex.kt` call it.
To make one key order all three surfaces on Android,
`FolderRail.kt` and `FolderIndex.kt` must also call the shared key,
and then `railCollator()` can go.

#### What it adds, costs and measured results

It passes the hard gates on source and bounded measurement,
with Windows GNU,
macOS arm64,
upstream tests and full CI unrun.
It adds the crates listed under "The catalog and the measured release with the precedent".
Its order changes the desktop order,
and its cost against what ships is in "Costs against what ships":
all-data bytes add 1,217,392 on the host and 1,206,080 on Android,
and ICU4X is 2.4468 to 2.7985 times the desktop key generation
and 2.0064 to 2.6790 times the desktop sort of 100,000 titles.
On Android's mixed titles its sort is faster than Android's shipped sort (ratios 0.6143 to 0.7955 for 500
and 0.4876 to 0.8620 for 100,000) and its key generation is slower (2.0537 to 2.3683).
On the measured lists it agrees with ICU4J 79.1 on every pair.
No Android device was read,
and the documented Android releases carry their own ICU versions,
so this option gives one order on every device rather than Android's current order.

#### What it gives up

The desktop's simpler order changes on most measured names.
The measured release is `icu_collator` 2.4.1 with changed publisher,
no tag,
and an unrun trust check,
so it needs the catalog check or an exact-version exception described in "The catalog
and the measured release with the precedent".
Sort keys are not stable across data updates.
Size figures are one-function cdylibs,
not app or APK size,
and phone timing and memory are unmeasured.

### ICU4X `icu_collator` with root-order data only

#### How it works

This is the same `icu_collator` 2.4.1 and the same root preferences and `Strength::Primary`,
built with only the data of the root order.
ICU4X's data-management page says to set `ICU4X_DATA_DIR` during compilation.
That replaces bundled data with data generated by `icu4x-datagen`,
and that `--markers` and `--locales` select what is generated.
The measurement ran `icu4x-datagen` 2.4.0 with `--format baked`,
`--locales @und`,
and the collator,
normalizer and locale markers for root collation (the seven collator markers,
the normalizer markers and the locale likely-subtags
and parent markers listed in [the follow-up record][against-what-ships]).
Datagen still wrote tailoring data for the `und` script variants even though the root collator never loads it,
so the build replaced the root data directory's `collation_tailoring_v1.rs.data` with an empty provider macro
that returns `IdentifierNotFound`,
and set `ICU4X_DATA_DIR=/opt/root-data` when compiling.
The root data directory has 17 files and 864,888 bytes.

#### What changes in the three ordered surfaces

The order is the same as with all data:
ICU4X gave identical key checksums and identical order permutations on 1,000,000 titles,
the 101-name list and the 331-name list.
So the change on each app's tied Search results,
folder rail and folder index is the same as under "ICU4X `icu_collator` with all its data":
all three desktop surfaces change to the ICU4X order,
Android's Search changes in step 7,
and Android's rail and folder index still call `railCollator()` unless moved onto the shared key.
Step 7 can delete Android's Search collation and `AsciiCollation.kt`,
but not `railCollator()` while `FolderRail.kt` and `FolderIndex.kt` use it.

#### What it adds, costs and measured results

It adds the same app crates at the same versions as all-data ICU4X.
It also needs the build step described in this option:
`icu4x-datagen` 2.4.0 at build time and the empty tailoring macro until datagen produces a clean root-only directory.
Its added bytes are 281,192 on the host and 270,328 on Android,
cutting 936,200 and 935,752 bytes from the all-data build,
with the same measured runtime as all-data ICU4X.
It keeps the same order quality and the same unknown device behavior as all-data ICU4X.

#### What it gives up

It adds a build-time generator,
a data replacement step and a tailoring workaround to maintain,
on top of all-data ICU4X's dependency and trust exposure.
Its build was measured in the measurement image,
not in the app's build system or release pipeline.
Its phone cost and its app or APK size are unmeasured,
and its order is still not checked against any Android device.

### The desktop's key on both apps

#### How it works

`collation_key` in `package/music-player/search-core/src/folder_rail.rs:31-40` lowercases,
decomposes to NFD,
drops combining marks and returns the remaining code points as a `String`.
`ordering_key` in `search_index_rank.rs:144-149` returns ASCII lowercase directly and calls `collation_key` otherwise.
Android would call the shared index's Rust order and drop its ICU collator comparison,
while the desktop keeps its current key.

#### What changes in the three ordered surfaces

Desktop:
Search,
the folder rail and the folder index do not change;
all three already call `collation_key` or its ASCII shortcut.

Android:
Search changes to the desktop key in step 7,
and `SearchIndexRank.kt` and `AsciiCollation.kt` are deleted.
If only step 7 as written runs,
the rail and folder index keep `railCollator()` and use platform ICU order,
so Android orders Search one way and its rail and folder index another.
To keep one key on all three surfaces,
`FolderRail.kt` and `FolderIndex.kt` must also move to the shared key,
and then `railCollator()` can go.
Step 7 alone cannot delete `railCollator()`.

#### What it adds, costs and measured results

It adds no new dependency and no new library bytes:
`collation_key` and `unicode-normalization` are already in `search-core`.
It is the desktop control in both measurement rounds.
Against ICU4J 79.1 it differs on 639 of 5,050 pairs on the 101 list,
6,894 of 54,615 pairs on the 331 list and 2,970,878 of 499,999,500,000 pairs on 1,000,000 titles.
It is faster than ICU4X on the shipped-path comparison:
desktop key generation median 201.290 ms against ICU4X 523.903 ms,
and desktop sort of 100,000 median 29.191 ms against ICU4X 60.789 ms.

#### What it gives up

Android's current locale-aware order changes to a simpler code-point order that separates non-decomposing letters,
fullwidth forms and kana,
and keeps punctuation by code point.
A phone user sees Android's order change on every release,
and the desktop's own order stays simple.
The key storage and phone timing are not the issue here;
the order quality is.

### A better shared key with no dependency

#### How it works

Extend the existing `collation_key` in `search-core` without a new dependency:
use compatibility decomposition (NFKD) from the already-present `unicode-normalization` 0.1.26,
drop combining marks,
add fold tables for letters that do not decompose under compatibility decomposition (such as `ø`,
`Ø`,
`ł`,
`Ł`,
`æ`,
`Æ`,
`ß`,
`ẞ`,
`đ`,
`Đ`,
`þ`,
`Þ`,
`œ`,
`Œ` and `ı`),
fold kana (hiragana,
katakana and halfwidth katakana to one form),
then compare the remaining code points.
The exact fold table and kana target form are not designed or measured in this round.

#### What changes in the three ordered surfaces

Desktop:
if adopted,
all three surfaces change because all call the shared key.
Android:
Search changes through the shared key in step 7,
and the rail and folder index change only if `FolderRail.kt` and `FolderIndex.kt` also move onto the shared key;
then `railCollator()` can go.
Step 7 deletes `SearchIndexRank.kt` and `AsciiCollation.kt`,
but cannot delete `railCollator()` until the rail and folder index move.

#### What it adds, costs and cannot do

It adds no crate and no new library data beyond small fold tables in the crate.
It would take a fold specification,
tests against the measured lists,
and byte,
speed and order measurement;
none of that ran in this round.
It cannot reproduce ICU's root UCA primary order,
because it has no UCA or CLDR weights.
Script order,
punctuation order,
typographic punctuation,
emoji,
symbols and scripts outside the fold table stay code-point based,
so it cannot match ICU on those kinds of names.
Its folds are hand-maintained and cover only the characters or ranges it lists.
It gives no locale tailoring.
It is unmeasured,
so its order difference,
size and speed are unknown.

### Weights taken from ICU for ASCII names with ICU4X for the rest

#### How it works

Keep an ASCII shortcut like Android's `AsciiCollation`,
but instead of reading weights at run time from the platform `railCollator()`,
compile a fixed table of primary weights for ASCII names taken from ICU's root collation.
When both compared names are ASCII,
compare weight bytes;
otherwise compare ICU4X keys for names with any non-ASCII code point.
This gives the same order as ICU4X on the measured lists if the table matches ICU's order,
removes the `AsciiCollation.usable` dependence on the device's collator,
and avoids building ICU4X keys for ASCII names.
It still needs ICU4X for non-ASCII names,
with all data or root-order-only data,
and its table must be generated,
audited and updated with ICU data.

#### What changes in the three ordered surfaces

The order is ICU4X's order,
so the changes are the same as under "ICU4X `icu_collator` with all its data":
all three desktop surfaces change to ICU root order,
Android's Search changes in step 7,
and Android's rail and folder index change only if they also move onto the shared key.
Step 7 deletes `AsciiCollation.kt` and `SearchIndexRank.kt`;
the fixed table would live in the shared crate.
Step 7 still cannot delete `railCollator()` while `FolderRail.kt` and `FolderIndex.kt` call it.

#### What it adds, costs and cannot do

It adds the ICU4X crates and data of the chosen data build,
plus a fixed weight table in the crate with no new crate.
Its bytes are the ICU4X data bytes plus the table;
its speed is unmeasured.
The measured Android shortcut shows that an ASCII shortcut can reduce key generation
(Android's shipped key generation median 238.441 ms against ICU4X 523.903 ms on 1,000,000 titles),
but the hybrid itself was not built or measured,
and Android's mixed-title sort was slower than ICU4X's because mixed pairs built ICU4J keys for both names.
The table's provenance from ICU and its update rule need audit.
It cannot avoid ICU4X's dependency,
trust exposure or order-change costs.

### Each app keeping its own order by stored keys or by a callback

#### How it works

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
`keyed` in `search_index_rank.rs:172-184` calls `ordering_key` on the displayed name,
stores the resulting `String` in `Keyed`,
and `full_order` compares `left.key.cmp(&right.key)`.
`FolderRecord` holds `name`,
`norm`,
`nlen` and `nested_or_prefixed`,
with no key.

These mechanisms could keep separate orders:

- Stored keys:
  store a key for each track title and each folder record in `PreparedBatch` and `SearchIndex`,
  filled by `append`,
  `replace_library` and the folder records of `replace_paths`.
  A UniFFI `append` surface would carry key bytes with each path batch,
  and `replace_library` and `replace_paths` would take matching key arguments.
  Android computes its `CollationKey` bytes for each track title and top-level folder name with `railCollator()`
  or the same settings and sends them across the boundary;
  desktop computes `collation_key` in Rust and passes those keys,
  so stored keys compare bytewise in one `full_order`.
  Track titles do not change under `replace_paths`,
  so title keys survive,
  but top-level folder names can change and their keys must be recomputed or passed.
  The same title derivation rule as `track_title_for` is needed,
  or title key bytes travel alongside paths.
- A callback for one group of tied rows:
  instead of storing keys per track,
  the shared index asks the app to order one group of candidates tied on the integer rank keys (tier and length),
  or the group that competes at the page cut,
  through a UniFFI callback,
  using the app's own comparator (`railCollator()` on Android,
  `collation_key` on desktop).
  It avoids per-track stored keys and per-batch key bytes,
  but adds a boundary callback for each tied group and an ordering and threading design that this round did not do
  or measure.

#### What changes in the three ordered surfaces

Desktop:
Search,
the folder rail and the folder index do not change;
they keep the desktop key.

Android:
Search keeps its platform ICU order through stored keys or the callback in step 7;
`SearchIndexRank.kt` and `AsciiCollation.kt` are deleted,
while `FolderRail.kt` and `FolderIndex.kt` keep `railCollator()` for the rail and folder index.
Step 7 cannot delete `railCollator()`.
The Android order still depends on the device's ICU release,
from ICU 58.2 at API 26 to 27 to ICU 78 at Android 17,
and differs from the desktop key on the measured pairs.

#### What it adds, costs and what would rule it out

It adds no new Rust collator crate,
but the shared index gains stored key data or a callback surface.
Stored keys add one key per track and folder for one million tracks and transfer key bytes with every append batch;
those storage and transfer costs have no measured size,
time or memory figure.
A stale or missing folder key after `replace_paths`,
or a title key computed by a different rule than `track_title_for`,
would put results in the wrong order.
The callback avoids stored keys but adds a call per tied group,
whose cost and design are unmeasured.
It fails the one-order criterion by design,
because it keeps two orders,
and the desktop and Android orders differ on the measured pairs (639 of 5,050 on the 101 list
and 2,970,878 of 499,999,500,000 on 1,000,000 titles).

### `feruca`

#### How it works

`feruca` 0.13.0 is a from-scratch Rust Unicode Collation Algorithm implementation with CLDR 49 root
and DUCET tables from Unicode 18.0.0.
`Collator::default()` uses CLDR root,
shifted variable handling and byte-value tiebreak.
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

#### What changes in the three ordered surfaces

Desktop:
if adopted,
Search,
the folder rail and the folder index all change to feruca's order.
Feruca has no sort key,
so the ranker changes from cached keys to pairwise `collate` calls with one collator per thread.
Android:
Search changes to the shared feruca order in step 7,
and `SearchIndexRank.kt` and `AsciiCollation.kt` are deleted;
the rail and folder index change only if `FolderRail.kt` and `FolderIndex.kt` also move onto feruca,
after which `railCollator()` can go.
Step 7 alone cannot delete `railCollator()`.
Feruca's lack of primary-only strength changes Android's current case-insensitive,
accent-insensitive order,
and shifted variable handling moves punctuation-leading names.

#### What it adds, costs and measured results

It adds `feruca` 0.13.0,
`bstr` 1.13.1,
`postcard` 1.1.3 and `cobs` 0.3.0 beyond both locks.
Its size,
speed and pair probe are recorded under "Costs against what ships".
Its order has root UCA weights with secondary and tertiary levels:
lower case sorts before upper case,
unaccented before accented,
`ø` and `ł` sort near `o` and `l`,
`ß` sorts beside `strasse` and `Straße`,
and `!song` sorts beside `song`.
It differs from ICU4J on pairs such as `"a"` against `"A"` and `"e"` against `"é"`,
where desktop and ICU4J agree,
and on `"あ"` against `"ア"`,
where desktop also orders them apart and ICU4J ties them at primary strength.
Its own record gives position counts,
not pair counts,
so no pair-count size is quoted for feruca here.
The speed rating does not separate it from ICU4X:
feruca's 44.832 ratio is against desktop precomputed keys,
while ICU4X's sorts include key making,
and across rounds feruca sorted 100,000 names in 41.128 ms against ICU4X's 86.525 ms and 60.789 ms.
Its own measurement harness differs from the follow-up harness.

#### What it gives up

Primary-strength comparison cannot be requested,
so pairs desktop and ICU4J treat as equal at primary are separated by feruca.
Shifted variable handling moves a punctuation-leading name:
`!song` sorts beside `song`,
not beside `!`.
There is no sort key,
so the index cannot cache a key per candidate,
and each thread or worker needs its own collator or a lock.
The crate is maintained by one maintainer,
its published archive omits tests and test data,
its CI has one Ubuntu test job with floating nightly,
and its generated data generator was not rerun by the vet.
Its Unicode data terms are stated in README and headers,
not as a separate licence file or SPDX expression in `Cargo.toml`.
Its upstream tests,
conformance suite and benchmark were not run,
and no phone was measured.

### `rust_icu` and why it left

`rust_icu_ucol` 5.8.0 wraps ICU4C collation through generated bindgen bindings
and links an external native ICU4C on every target.
It offers root UCA collation at primary strength with canonical decomposition and sort keys by source,
so its capability fit passed.
It exits at the required-platform and build-from-source gate.
`rust_icu_ucol` 5.8.0 links external ICU4C libraries `icuuc`,
`icui18n` and `icudata`,
or Windows names `icuuc`,
`icuin` and `icudt`.
At Android minSdk 26 the NDK has no ICU library;
API 31 and 32 `libicu.so` export no `ucol` symbols,
and API 33 and newer export 25 unversioned `ucol` symbols while the crate expects its linked library names
and versioned symbols.
Windows GNU and macOS also have no system ICU4C development libraries.
The crate bundles no ICU copy,
so it cannot build for the required targets from source alone.
Shipping an ICU4C copy per target would add its own source-to-artifact provenance and native build.
Its default build runs bindgen with ICU headers and libclang,
and its non-bindgen path still links external ICU4C.
Maintenance has an open release-credential issue,
so recent merged fixes have not reached a release.
Its order depends on whichever ICU4C data version is linked.

No candidate build,
test,
size,
speed or order measurement was run.
The vet read the source,
downloaded the published crates,
verified their checksums,
probed the NDK r30 sysroot and host ICU,
and recorded the platform gate.
The host ICU 78.3 library sizes are in "Costs against what ships".

#### What changes in the three ordered surfaces

Nothing,
because the option exited the platform gate and is not built.
Were it built for every target,
it would replace the shared key on all three surfaces on both apps,
and Android's rail and folder index would still have to move off `railCollator()` before step 7 could delete
that function,
as under the desktop key option.

## Companion decision: matching text on Android

The owner decides the tie order and this matching question together,
because both decide whether Android follows its platform ICU or a fixed set of tables inside the app.
The record [the matching-text record][matching] records what differs and ranks the options.
Android today normalizes with `java.text.Normalizer` NFKD,
drops non-spacing marks through `Character.getType`,
lowercases with Kotlin `String.lowercase(Locale.ROOT)` and trims in Kotlin,
all reaching the device's platform ICU behind libcore.
The shared crate does the same steps with `unicode-normalization` 0.1.26 at Unicode 18.0.0 for NFKD,
its own `NON_SPACING_MARK_RANGES` table from Python 3.14 `unicodedata`
(Unicode 16.0.0) and Rust's standard library `char::to_lowercase()` at Unicode 18.0.0.

The measurement compared both sides on 1,000,000 generated names,
the 101-name list and the 331-name list:
all three corpora had 0 mismatched untrimmed forms and 0 mismatched trimmed forms.
A sweep over all 1,112,064 Unicode scalar values found 229 differing scalar values:
228 unassigned in the JVM's Unicode 15.0 tables but assigned in Rust's newer tables,
and 1 classified as a non-spacing mark by Unicode 15.0 and not by the crate's Unicode 16.0 table.
The JVM is Temurin 21.0.13.1+2 with Kotlin 2.5.0 and Unicode 15.0 tables,
not any particular Android release.
Older Android releases,
API 26 to 33 with Unicode 9.0 to 14.0,
differ on more characters,
which was not measured.

The record gives these examples,
with controls that both sides match:

- A letter added after Unicode 15.0 whose lowercase form differs:
  title `꟱ong` (U+A7F1 followed by `ong`),
  query `song`;
  Rust lowercases U+A7F1 to `s` and matches at tier 0,
  the JVM keeps U+A7F1 and matches no tier.
- A compatibility character added after Unicode 15.0:
  title `₝ood` (U+209D followed by `ood`),
  query `wood`;
  Rust's NFKD maps U+209D to `w` and matches at tier 0,
  the JVM keeps U+209D and matches no tier.
- A non-spacing mark added after Unicode 15.0:
  title `𐵩Song` (U+10D69 GARAY VOWEL SIGN E followed by `Song`),
  query `song`;
  Rust's Unicode 16.0 mark table strips U+10D69 and matches at tier 0,
  the JVM leaves it and matches no tier.
- A category change:
  title `𑜞Song` (U+1171E AHOM CONSONANT SIGN MEDIAL RA followed by `Song`),
  query `song`;
  the JVM's Unicode 15.0 tables classify U+1171E as a non-spacing mark and strip it,
  so the JVM matches at tier 0,
  while the crate's Unicode 16.0 mark table keeps it and Rust matches no tier.

The options and the record's ranking are:

1.  Rust's tables on both apps.
    Delete Android's Kotlin normalization and let both apps call the shared crate's normalization and matcher.
    Both apps run the same compiled tables:
    `unicode-normalization` 0.1.26 at Unicode 18.0.0 for NFKD,
    the crate's own Unicode 16.0.0 table for non-spacing marks,
    and Rust's standard-library Unicode 18.0.0 table for lowercasing.
    Search results become the same on both apps on every Android release the app supports,
    because the tables travel in the app's library and do not depend on the device's ICU.
    The Kotlin normalizer is deleted in step 7,
    and the desktop's matching results stay what they are today.
    It gives up following Android's platform ICU updates,
    changes existing Android results for newer characters and the U+1171E category change,
    and changes API 26 to 33 results for every character those tables do not know.
2.  ICU4X normalizer and case mapping in the crate for both apps.
    Replace the crate's table sources with `icu_normalizer` 2.4.0 for NFKD,
    `icu_properties` 2.4.0 for the non-spacing mark category and `icu_casemap` 2.4.0 for lowercasing,
    generated from CLDR 49.0.0 and Unicode 18.0.0.
    Both apps match the same tracks on every Android release,
    and all three operations come from one Unicode 18.0.0 data set,
    so marks added in Unicode 17.0 or 18.0 are also removed on both apps.
    It gives up added dependencies and compiled-in data of unmeasured size,
    changes the desktop's normalizer,
    and still does not follow future Android ICU updates until rebuilt.
3.  Android makes text comparable in Kotlin and hands it to the crate.
    Keep Android's Kotlin `normalizeForSearch` and `normalizeTitleInto` calls with the device's ICU tables,
    and send already normalized titles and query terms to the shared crate with original text
    and per-character origin offsets for highlights.
    Android keeps its current matching behavior on each device,
    and no new Rust dependency is added,
    but the apps still find different tracks whenever Android's ICU tables and Rust's tables differ,
    the difference changes from one Android release to another,
    the shared boundary grows a prepared-input mode and an origin-offset map,
    and two normalization implementations remain to maintain.
4.  Keep Android's Kotlin index and matcher.
    Do not switch Android's matching to the shared crate in step 7.
    Android's Search behavior does not change at all from this decision,
    and there is no new prepared-text boundary,
    but Android and the desktop keep two separate matchers and indexes,
    step 7's shared matching on Android is not built,
    and the apps still find different tracks for the same table-version reasons.

The record's ranking is Option 1 > Option 2 > Option 3 > Option 4.
Option 1 ranks above Option 2 because both run one fixed table set inside the app
and meet the parity job on every supported Android release,
while Option 1 uses the tables already in the crate,
adds no dependency or unmeasured data size and leaves the desktop's matching results unchanged;
Option 2 puts all three operations on one Unicode 18.0.0 data set but adds dependencies of unmeasured size
and changes the desktop's normalizer.
Option 2 ranks above Option 3 because Option 2 guarantees the same result on every release,
while Option 3 leaves Android on platform ICU tables that differ across API levels
and from Rust's tables at the 229 scalar values measured against the JVM's Unicode 15.0 tables.
Option 3 ranks above Option 4 because neither meets the parity job,
but Option 3 keeps the shared matcher and index on Android and limits Kotlin to preparing text,
while Option 4 leaves two separate matchers to maintain for no parity gain.

Where the two choices touch:

- If ICU4X is chosen for the tie order and Option 2 for matching,
  the matching crates `icu_normalizer` 2.4.0
  and `icu_properties` 2.4.0 are already in `icu_collator`'s measured dependency tree,
  so their data can be generated in the same data build as the collator's data.
  Option 2 would add `icu_casemap` 2.4.0,
  which the collator does not bring.
  The root-order-only data build already includes normalizer markers for the collator;
  the exact shared data build for matching and collation is not designed or measured.
- If ICU4X is chosen for the tie order and Option 1 for matching,
  the collation data and the matching tables are separate:
  the crate keeps `unicode-normalization` and its own mark table for matching,
  and ICU4X for collation.
- If the desktop key or `feruca` is chosen for the tie order,
  Option 2's ICU4X normalizer shares no data with the collator,
  and Option 1 leaves the matching tables independent of whichever collator is chosen.
- If an option that keeps Android's platform ICU for collation is chosen,
  and Option 1 or Option 2 is chosen for matching,
  Android stops following its platform ICU for matching while its collation still follows it.
- Both choices decide whether Android follows the device's ICU release or one fixed table set;
  choosing one fixed set for both removes the release dependence from both matching and collation.

## What is not known and what it could change

- No Android device or emulator was read.
  ICU 58.2 at API 26 to 27 and ICU 78 at Android 17 were read from documentation,
  not run.
  ICU4J 79.1 on a JVM stood in for Android's platform ICU,
  and the JVM's Unicode 15.0 tables stood in for Android's matching calls.
  Reading API 26 and Android 17 would show how far their orders are from ICU4X 2.4.1,
  whether `AsciiCollation.usable` stays true on each platform,
  and how much larger the matching difference is on API 26 to 33.
- Phone timing,
  memory,
  allocation count,
  and app or APK size were not measured.
  A phone budget could change the cost ratings.
- The measured release 2.4.1's catalog trust check was not run,
  its publisher changed from 2.4.0,
  it has no tag,
  and the 2.4.0 order on the combining-order and primary-ignorable cases is unmeasured.
  An exact-version exception would need the published files verified against the named commit,
  as the browser-selector precedent did.
- The root-order-only build used `ICU4X_DATA_DIR` and the empty tailoring macro
  because upstream datagen still wrote unreachable `und` script tailoring;
  that workaround and its maintenance are not evaluated in the app build.
- The unmeasured options,
  a better shared key with no dependency and weights taken from ICU for ASCII names with ICU4X for the rest,
  were not measured.
  Their size,
  speed,
  order difference,
  and for the hybrid its speed benefit,
  are unknown.
  The better key's fold table and kana target are not designed.
- Separate orders has no measurement of stored key bytes,
  per-track storage,
  batch transfer,
  callback cost,
  or folder-key handling.
  Those figures could rule it out on cost or require a different index design.
- The two measurement rounds used different hard-case lists and harnesses.
  Positions and speed comparisons across rounds are not one scale.
  ICU4X's 101 and 331 hard cases still lack ignorables or format characters,
  Arabic,
  Hebrew,
  Thai or Indic script.
  The measured release fixed combining-order and primary-ignorable bugs that the hard cases barely touch.
- Full upstream test suites,
  conformance runs,
  Windows GNU and macOS builds,
  and the feruca tests and data generator check were not run.
  The matching Option 2 ICU4X normalizer,
  case mapping and property crates have unmeasured size and speed.

## Criteria, ratings and ranking

### Criteria and weights

The author of the first version of this proposal chose these criteria and weights;
the owner has not chosen or changed any weight,
and the second reader called them weights the author chose.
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
- ICU4X `icu_collator` with root-order-only data:
  C1 4 high,
  C2 4 medium,
  C3 3 medium,
  C4 3 medium.
  C2 is medium because no device was read and the hard-case coverage is limited.
  C3 is medium because bytes are small (281,192 host and 270,328 Android),
  runtime is slower than the desktop key and faster than Android's sort,
  and phone cost is unmeasured.
  C4 is medium because the trust check was not run and the build tool is not in the app.
- ICU4X `icu_collator` with all data:
  C1 4 high,
  C2 4 medium,
  C3 2 medium,
  C4 3 medium.
  C3 is 2 because the added bytes are 1,217,392 host and 1,206,080 Android,
  with the same runtime as the root-data build and no phone measurement.
- The desktop's key on both apps:
  C1 4 high,
  C2 1 high,
  C3 4 medium,
  C4 4 high.
  C3 is medium because timing is host-container and phone cost is unmeasured.
- A better shared key with no dependency:
  C1 4 high,
  C2 range 1 through 3,
  midpoint 2,
  low,
  C3 range 3 through 4,
  midpoint 3.5,
  low,
  C4 4 high.
  Both ranges are low-signal because the option was not measured;
  C2 cannot exceed 3 because it has no UCA weights,
  and C3 is at least 3 because it adds no library bytes or dependency.
- Weights taken from ICU for ASCII names with ICU4X for the rest:
  C1 4 high,
  C2 4 medium,
  C3 range 2 through 4,
  midpoint 3,
  low,
  C4 2 medium.
  C3 is low-signal because the hybrid was not measured and its bytes and speed depend on the data build it uses;
  C4 is 2 because it adds a checked-in weight table whose provenance and update need audit on top of ICU4X's exposure.
- Each app keeping its own order:
  C1 0 high,
  C2 2 medium,
  C3 range 1 through 3,
  midpoint 2,
  low,
  C4 3 medium.
  C3 is low with range 1 through 3 because stored keys and callback costs are unmeasured;
  C2 is medium because each app keeps its current order.
- `feruca`:
  C1 4 high,
  C2 2 medium,
  C3 2 medium,
  C4 2 medium.
  C2 is medium because its order was measured on its own list only.
  C3 is 2 because its added bytes are larger than ICU4X all-data,
  it has no sort key and needs one collator per thread,
  while its speed is not separated from ICU4X across rounds and phone cost is unmeasured.
  C4 is medium because its licence data terms and maintenance are weaker.
- `rust_icu` is not rated:
  it exited at the required-platform hard gate.

### Score arithmetic

```text
# doc/planning/music-player-shared-search-tie-order-collator-proposal.md
weights: C1=5 C2=4 C3=5 C4=1
ratings: root=4,4,3,3 full=4,4,2,3 desktop=4,1,4,4 ascii_hybrid=4,4,3,2 better_key=4,2,3.5,4 feruca=4,2,2,2 separate=0,2,2,3
maximum: (5+4+5+1)*4 = 60
Root data ICU4X: 5*4 + 4*4 + 5*3 + 1*3 = 20+16+15+3 = 54; 54/60*100 = 90.0
All-data ICU4X: 5*4 + 4*4 + 5*2 + 1*3 = 20+16+10+3 = 49; 49/60*100 = 81.7
Desktop key: 5*4 + 4*1 + 5*4 + 1*4 = 20+4+20+4 = 48; 48/60*100 = 80.0
ASCII-weight hybrid: 5*4 + 4*4 + 5*3 + 1*2 = 20+16+15+2 = 53; 53/60*100 = 88.3
Better shared key: 5*4 + 4*2 + 5*3.5 + 1*4 = 20+8+17.5+4 = 49.5; 49.5/60*100 = 82.5
Feruca: 5*4 + 4*2 + 5*2 + 1*2 = 20+8+10+2 = 40; 40/60*100 = 66.7
Separate orders: 5*0 + 4*2 + 5*2 + 1*3 = 0+8+10+3 = 21; 21/60*100 = 35.0
ASCII-weight hybrid low C3=2: 5*4 + 4*4 + 5*2 + 1*2 = 48; 48/60*100 = 80.0
ASCII-weight hybrid high C3=4: 5*4 + 4*4 + 5*4 + 1*2 = 58; 58/60*100 = 96.7
Better shared key low C2=1 C3=3: 5*4 + 4*1 + 5*3 + 1*4 = 43; 43/60*100 = 71.7
Better shared key high C2=3 C3=4: 5*4 + 4*3 + 5*4 + 1*4 = 56; 56/60*100 = 93.3
Separate orders low C3=1: 5*0 + 4*2 + 5*1 + 1*3 = 16; 16/60*100 = 26.7
Separate orders high C3=3: 5*0 + 4*2 + 5*3 + 1*3 = 26; 26/60*100 = 43.3
```

### Sensitivity with one criterion and two at once

The baseline ranking is:
root-data ICU4X > ASCII-weight hybrid > better shared key > all-data ICU4X > desktop key > feruca > separate orders.
The margin between first and second place is 1 point of 60,
54 against 53,
or 90.0 against 88.3.
That is less than one rating step on any criterion.

One input changes at a time:

- Raising the equal-default weight C4 from 1 through 5 changes adjacent order.
  At C4=2,
  the maximum is 64 and all-data ICU4X ties the desktop key at 52/64.
  At C4=3,
  the maximum is 68 and the order changes to root 60,
  better shared key 57.5,
  ASCII-weight hybrid 57,
  desktop key 56,
  all-data ICU4X 55,
  feruca 44,
  separate orders 27.
  At C4=5,
  the maximum is 76 and the order is root 66,
  better shared key 65.5,
  desktop key 64,
  all-data ICU4X 61,
  ASCII-weight hybrid 61,
  feruca 48,
  separate orders 33;
  root stays first,
  but hybrid falls below all-data,
  better key and desktop.
- Moving one medium or low exact rating one step down or up changes adjacent order and the winner:
  root C2 4 to 3 makes hybrid first,
  53 against root 50.
  root C3 3 to 2 makes hybrid first at 53,
  and root falls to 49 behind better key 49.5 and tied with all-data 49.
  root C4 3 to 2 ties root and hybrid at 53.
  all-data C3 2 to 3 ties all-data and root at 54.
  all-data C4 3 to 4 moves all-data above better key,
  to 50 against hybrid 53 and better 49.5.
  all-data C2 4 to 3 drops all-data below desktop,
  to 45 against desktop 48.
  hybrid C2 4 to 3 drops hybrid to 49,
  tied with all-data 49 and below better key 49.5.
  hybrid C4 2 to 3 ties hybrid and root at 54.
  feruca C2 or C3 up one step raises it by 4 or 5,
  still below desktop.
- Low-signal range endpoints:
  hybrid C3 at 2 gives 48,
  tied with desktop,
  and at 4 gives 58,
  above root 54.
  better key C2 at 1 gives 45.5 and at 3 gives 53.5,
  above hybrid 53 by 0.5;
  better key C3 at 3 gives 47 and at 4 gives 52.
  separate orders C3 at 1 gives 16 and at 3 gives 26.

Two criteria at once:

- Pairing root C3 3 to 2 with C4 3 to 2 gives 48,
  a tie with the desktop key's 48,
  the same two-criterion tie the second reader found for the first-round all-data rating.
  Pairing root C2 4 to 3 with C3 3 to 2 gives 45,
  below better key 49.5 and all-data 49.
  Pairing root C2 4 to 3 with C4 3 to 2 gives 49,
  tied with all-data 49.
- Pairing all-data C3 2 to 3 with C4 3 to 4 gives 55,
  above root 54 and hybrid 53.
  Pairing all-data C2 4 to 3 with C3 2 to 1 gives 40,
  tied with feruca 40.
  Pairing all-data C2 4 to 3 with C3 2 to 3 gives 50,
  above better key 49.5 and below hybrid 53.
  Pairing all-data C2 4 to 3 with C4 3 to 4 gives 46,
  below desktop 48 and above feruca 40.
- Pairing hybrid C2 4 to 3 with C4 2 to 1 gives 48,
  tied with desktop 48 and below all-data 49.
- Pairing feruca C2 2 to 3 with C3 2 to 3 gives 49,
  tied with all-data 49 and above desktop 48.
- Cross-option pairs also change order:
  for example,
  root C2 4 to 3 with all-data C3 2 to 1 drops root to 50 and all-data to 44,
  leaving hybrid first at 53;
  root C3 3 to 2 with all-data C2 4 to 3 leaves hybrid first at 53,
  better key second at 49.5,
  root at 49 and all-data at 45;
  all-data C3 2 to 3 with hybrid C4 2 to 3 gives all-data 54,
  hybrid 54,
  root 54,
  a three-way tie at the top.

This baseline order is therefore conditional.
Every one-at-a-time move on root C2,
C3 or C4 changes or ties the first place,
and the two-at-once moves can tie or reverse the leading pair.
The skill's sensitivity procedure treats an order-changing input as unresolved when evidence cannot settle it.
This round states the baseline ranking,
the moved orders and their ranges,
and makes no adoption recommendation.

### Ranking and reasons

This round's ranking,
by how well each option does the job under the frozen criteria,
is:

1.  ICU4X `icu_collator` with root-order-only data.
2.  Weights taken from ICU for ASCII names with ICU4X for the rest.
3.  A better shared key with no dependency.
4.  ICU4X `icu_collator` with all data.
5.  The desktop's key on both apps.
6.  `feruca`.
7.  Each app keeping its own order.
    `rust_icu` is outside the ranking because it exits at the required-platform hard gate.

Reasons for every adjacent pair:

- Root-data ICU4X beats the ASCII-weight hybrid because both give the ICU4X root order and the same one-order coverage,
  while the hybrid's speed benefit is unmeasured
  and its checked-in weight table lowers its dependency-provenance rating by one point.
  Their margin is 1 point of 60,
  and the hybrid's low-signal range is 48 to 58,
  so this order is conditional.
- The ASCII-weight hybrid beats the better shared key because both avoid a new collator dependency or add little data,
  while the hybrid gives measured root UCA order,
  and the better key has no UCA weights,
  differs on punctuation and scripts outside its folds,
  and was not measured.
  The hybrid's range crosses the better key's midpoint.
- The better shared key beats all-data ICU4X because its projected zero added bytes
  and no new dependency outweigh all-data ICU4X's 1,217,392 host and 1,206,080 Android bytes
  and trust exposure under the frozen weights,
  even though ICU4X has the stronger order quality.
  The better key's low-signal range is 43.0 to 56.0,
  so this pair is not firm.
- All-data ICU4X beats the desktop key because both give one shared order,
  while ICU4X gives root UCA primary order,
  groups non-decomposing letters and folds width and kana,
  where the desktop key leaves them by code point.
  The desktop key is cheaper in bytes and time,
  but the corrected shipped-path cost lowers all-data ICU4X's cost rating to 2,
  leaving only 1 point of 60 between them.
- The desktop key beats `feruca` because both give one shared order,
  while the desktop key adds no dependency or bytes and is the speed baseline,
  and feruca has no primary-only mode,
  shifts punctuation so `!song` sorts with `song`,
  offers no sort key,
  needs one collator per thread,
  adds 1,817,568 host and 1,810,752 Android bytes,
  and has weaker licence and maintenance evidence.
  The speed rating no longer separates them,
  and feruca's order is closer to locale-aware in some letters,
  but its cost and dependency surface are larger and it does not stop at primary strength,
  separating case and accent.
- Feruca beats separate orders because feruca gives one order on both apps and has measured size,
  order and pair-probe figures,
  while separate orders keeps separate orders by design and its storage and boundary cost is unmeasured.
- Separate orders is last because it fails the one-order job by design,
  its desktop and Android orders differ on the measured pairs,
  and its key storage or callback cost is unmeasured.

This round puts ICU4X `icu_collator` with root-order-only data first,
with the ASCII-weight hybrid within 1 point and the baseline order conditional on the cost ratings.
The owner decides;
if the owner prefers keeping the desktop order and avoiding new library bytes over Android's locale-aware order,
the desktop key is the ranked alternative.
Adoption has not occurred,
and no decision record or product code is changed.

## What the review changed

The second reader's findings are answered under these body headings.

- Scope:
  "What is being decided" names the three ordered surfaces on each app and their callers,
  "What step 7 can and cannot delete on Android" records what step 7 deletes and what it cannot,
  and each option's "What changes in the three ordered surfaces" heading states the change on each app.
- Costs against what ships:
  "Costs against what ships" uses the follow-up measurement with both shipped shortcuts,
  titles rather than paths,
  the chosen 500 sample,
  the ICU4J stand-in named,
  and no phone figure.
- "Android's order stays":
  "What Android's order is documented to be" states the measured ICU4X against ICU4J agreement,
  the documented Android ICU versions from 58.2 at API 26 to 27 to 78 at Android 17,
  the device-to-device difference and the fixed crate order,
  and that no device was read.
- Coverage:
  "What the measurements cover and what they leave" states the generated-name alphabet,
  the hard-case gaps,
  the 331-name list result on ICU4X,
  the 2.4.1 fixes and the limits of the measured zero,
  and the same limits appear in "What is not known and what it could change".
- Counts of positions:
  "How far two orders differ in pairs of names" reports pairs and kinds with examples,
  and no position count is used as a size.
- `feruca`'s speed:
  "`feruca`" and "Costs against what ships" state the precomputed-key difference,
  the cross-round times,
  and that the speed rating no longer separates them.
- The ranking's margin:
  "Sensitivity with one criterion and two at once" states the 1-point margin between first and second,
  varies one criterion and pairs of criteria,
  and records the tie and reversals.
- The catalog:
  "The catalog and the measured release with the precedent" names the added crates and versions,
  the exact-version exception precedent in `rust-catalog.toml` and `doc/planning/browser-selector.md`,
  and what 2.4.1 would need.
- Options not considered:
  "ICU4X `icu_collator` with root-order data only" covers the root-data option and its build step,
  "A better shared key with no dependency" covers compatibility decomposition,
  folds and kana folding,
  "Weights taken from ICU for ASCII names with ICU4X for the rest" covers the ASCII-weight hybrid,
  and "Each app keeping its own order by stored keys or by a callback" covers both separate-order mechanisms.

## Figures and verification

Every measured figure and quotation in the figures block is checked against the file named on its line by a script.
Score arithmetic is checked by recomputing the weights and ratings in this document.
The script and its passing output are kept with this round's report.

```text
# doc/planning/music-player-shared-search-tie-order-collator-proposal.md
# figures:begin
# Measurements of ICU4X against what ships, root data, pairs and Android documentation.
followup-size-host | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: size x86_64-unknown-linux-gnu full_with=1488440 full_without=271048 full_difference=1217392 root_with=552240 root_without=271048 root_difference=281192
followup-size-android | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: size aarch64-linux-android full_with=1484016 full_without=277936 full_difference=1206080 root_with=548264 root_without=277936 root_difference=270328
followup-size-reduction-host | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: size_reduction x86_64-unknown-linux-gnu full_difference_minus_root_difference=936200
followup-size-reduction-android | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: size_reduction aarch64-linux-android full_difference_minus_root_difference=935752
followup-root-data | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: root_data files=17 bytes=864888
followup-abs-keygen-desktop | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: desktop 201.290 ms,
followup-abs-keygen-icu | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: ICU4X 523.903 ms,
followup-abs-keygen-android | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: Android 238.441 ms.
followup-abs-sort500-desktop | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: desktop 0.105 ms,
followup-abs-sort500-icu | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: ICU4X 0.268 ms,
followup-abs-sort500-android | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: Android 0.354 ms.
followup-abs-sort100k-desktop | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: desktop 29.191 ms,
followup-abs-sort100k-icu | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: ICU4X 60.789 ms,
followup-abs-sort100k-android | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: Android 88.663 ms.
followup-build-library | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: the harness copied `build_library` from `package/music-player/desktop-app/src/scale_library_tests.rs`, built 1,000 artists of 1,000 tracks,
followup-every-2000 | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: which is every 2000th generated title,
followup-names-titles | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: names titles count=1000000
followup-names-500 | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: names titles-500 count=500
followup-names-100k | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: names titles-100k count=100000
followup-names-hard101 | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: names hard101 count=101
followup-names-hard331 | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: names hard331 count=331
followup-keygen-desktop | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: timing keygen 1000000 desktop min_ns=189184702 max_ns=214115373 median_ns=201289808 spread_max_over_min=1.1318 spread_percent=13.18
followup-keygen-icu | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: timing keygen 1000000 icu min_ns=496051366 max_ns=543009242 median_ns=523903210 spread_max_over_min=1.0947 spread_percent=9.47
followup-keygen-android | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: timing keygen 1000000 android min_ns=223822828 max_ns=255100663 median_ns=238441038 spread_max_over_min=1.1397 spread_percent=13.97
followup-ratio-keygen-icu-desktop | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: ratio keygen 1000000 icu_vs_desktop min=2.4468 max=2.7985 median=2.6220
followup-ratio-keygen-android-desktop | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: ratio keygen 1000000 android_vs_desktop min=1.1730 max=1.2487 median=1.1831
followup-ratio-keygen-icu-android | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: ratio keygen 1000000 icu_vs_android min=2.0537 max=2.3683 median=2.1520
followup-sort500-desktop | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: timing sort 500 desktop min_ns=101723 max_ns=113704 median_ns=105247 spread_max_over_min=1.1178 spread_percent=11.78
followup-sort500-icu | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: timing sort 500 icu min_ns=250240 max_ns=279892 median_ns=268088 spread_max_over_min=1.1185 spread_percent=11.85
followup-sort500-android | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: timing sort 500 android min_ns=314557 max_ns=436417 median_ns=353919 spread_max_over_min=1.3874 spread_percent=38.74
followup-ratio-sort500-icu-desktop | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: ratio sort 500 icu_vs_desktop min=2.3012 max=2.6594 median=2.4600
followup-ratio-sort500-icu-android | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: ratio sort 500 icu_vs_android min=0.6143 max=0.7955 median=0.7824
followup-ratio-sort500-android-desktop | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: ratio sort 500 android_vs_desktop min=3.0273 max=3.8382 median=3.3795
followup-sort100k-desktop | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: timing sort 100000 desktop min_ns=27843220 max_ns=30297708 median_ns=29190931 spread_max_over_min=1.0882 spread_percent=8.82
followup-sort100k-icu | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: timing sort 100000 icu min_ns=57818944 max_ns=76429789 median_ns=60788971 spread_max_over_min=1.3219 spread_percent=32.19
followup-sort100k-android | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: timing sort 100000 android min_ns=78347774 max_ns=118583461 median_ns=88662842 spread_max_over_min=1.5136 spread_percent=51.36
followup-ratio-sort100k-icu-desktop | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: ratio sort 100000 icu_vs_desktop min=2.0064 max=2.6790 median=2.0766
followup-ratio-sort100k-icu-android | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: ratio sort 100000 icu_vs_android min=0.4876 max=0.8620 median=0.7000
followup-ratio-sort100k-android-desktop | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: ratio sort 100000 android_vs_desktop min=2.6249 max=4.2590 median=3.1078
followup-pairs-titles-icu-desktop | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: pairs titles icu_desktop total=499999500000 different=2970878
followup-pairs-titles-icu-android | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: pairs titles icu_android total=499999500000 different=0
followup-pairs-titles-desktop-android | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: pairs titles desktop_android total=499999500000 different=2970878
followup-pairs-500-icu-desktop | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: pairs titles-500 icu_desktop total=124750 different=4
followup-pairs-500-icu-android | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: pairs titles-500 icu_android total=124750 different=0
followup-pairs-100k-icu-desktop | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: pairs titles-100k icu_desktop total=4999950000 different=15484
followup-pairs-100k-icu-android | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: pairs titles-100k icu_android total=4999950000 different=0
followup-pairs-hard101-icu-desktop | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: pairs hard101 icu_desktop total=5050 different=639
followup-pairs-hard101-icu-android | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: pairs hard101 icu_android total=5050 different=0
followup-pairs-hard101-desktop-android | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: pairs hard101 desktop_android total=5050 different=639
followup-pairs-hard101-icu-icu4j | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: pairs hard101 icu_icu4j total=5050 different=0
followup-pairs-hard331-icu-desktop | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: pairs hard331 icu_desktop total=54615 different=6894
followup-pairs-hard331-icu-android | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: pairs hard331 icu_android total=54615 different=0
followup-pairs-hard331-desktop-android | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: pairs hard331 desktop_android total=54615 different=6894
followup-pairs-hard331-icu-icu4j | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: pairs hard331 icu_icu4j total=54615 different=0
followup-versions-icu4j | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: versions icu4j=79.1.0.0 unicode=18.0.0.0
first-versions-icu4j | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: versions icu4j=79.1.0.0 cldr=49.0.0.0 unicode=18.0.0.0
followup-narrowing-titles | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: narrowing titles keyhash_full=11519431623942498870 keyhash_root=11519431623942498870 keyhash_equal=true order_equal=true
followup-narrowing-hard101 | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: narrowing hard101 keyhash_full=6524465789725790178 keyhash_root=6524465789725790178 keyhash_equal=true order_equal=true
followup-narrowing-hard331 | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: narrowing hard331 keyhash_full=5787562602858210955 keyhash_root=5787562602858210955 keyhash_equal=true order_equal=true
followup-android-release-table | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: Android 8.0 to 8.1 (API levels 26 to 27): ICU 58.2, CLDR 30.0.3, Unicode 9.0.
followup-android-9 | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: Android 9 (API level 28): ICU 60.2, CLDR 32.0.1, Unicode 10.0.
followup-android-10 | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: Android 10 (API level 29): ICU 63.2, CLDR 34, Unicode 11.0.
followup-android-11 | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: Android 11 (API level 30): ICU 66.1, CLDR 36, Unicode 13.0.
followup-android-12 | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: Android 12 (API levels 31 to 32): ICU 68.2, CLDR 38.1, Unicode 13.0.
followup-android-13 | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: Android 13 (API level 33): ICU 70.1, CLDR 40, Unicode 14.0.
followup-android-14 | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: Android 14 (API level 34): ICU 72.1, CLDR 42, Unicode 15.0.
followup-android-15 | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: Android 15 (API level 35): ICU 75.1, CLDR 45, Unicode 15.1.
followup-android-16-17 | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: Android 16 (API level 36) and Android 17 (API level 37) have no row there,
followup-android-17-icu | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: ICU 78 and Unicode 17 support Core internationalization libraries have been updated to ICU 78,
# Kinds of names that move, quoted from the follow-up record.
kind-punct-ascii | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: Leading ASCII punctuation against a plain name: `~Name` against `Name` on the 101 list, ICU4X puts `~Name` first, desktop puts `Name` first.
kind-punct-leading | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: Leading punctuation against the same name without it: `{song` against `song` on the 331 list, ICU4X puts `{song` first, desktop puts `song` first.
kind-trailing-space | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: Trailing space: `ø` against `song\u{20}` on the 331 list, ICU4X puts `ø` first, desktop puts `song\u{20}` first.
kind-typographic | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: Typographic punctuation: `\u{2018}song` against `a` on the 331 list, ICU4X puts `\u{2018}song` first, desktop puts `a` first.
kind-emoji | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: Emoji: `\u{1F600}\u{20}song` against `a` on the 331 list, ICU4X puts `\u{1F600}\u{20}song` first, desktop puts `a` first.
kind-fullwidth-latin | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: Fullwidth Latin letter: `\u{FF21}` against `\u{C9}` on the 101 list, ICU4X puts `\u{FF21}` first, desktop puts `\u{C9}` first.
kind-fullwidth-digit | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: Fullwidth digit: `\u{FF11}` against `a` on the 331 list, ICU4X puts `\u{FF11}` first, desktop puts `a` first.
kind-fullwidth-punct | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: Fullwidth punctuation: `\u{FF01}` against `a` on the 331 list, ICU4X puts `\u{FF01}` first, desktop puts `a` first.
kind-ideographic-space | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: Ideographic space: `\u{3000}Song` against `a` on the 331 list, ICU4X puts `\u{3000}Song` first, desktop puts `a` first.
kind-halfwidth-kana | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: Halfwidth katakana: `\u{FF71}` against `\u{304B}` on the 101 list, ICU4X puts `\u{FF71}` first, desktop puts `\u{304B}` first.
kind-prolonged | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: Prolonged sound mark: `\u{30FC}` against `\u{C9}` on the 101 list, ICU4X puts `\u{30FC}` first, desktop puts `\u{C9}` first.
kind-non-decomp | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: Non-decomposing letter: `\u{E6}` against `\u{C9}` on the 101 list, ICU4X puts `\u{E6}` first, desktop puts `\u{C9}` first.
kind-accented | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: Accented word: `\u{141}\u{F3}d\u{17A}` against `Song` on the 331 list, ICU4X puts `\u{141}\u{F3}d\u{17A}` first, desktop puts `Song` first.
kind-hangul-han-cyrillic | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: Hangul, Han and Cyrillic names beside a non-decomposing letter: `\u{E6}` against `A\u{AC00}`, `A\u{6D77}` and `A\u{44F}` on the 331 list, ICU4X puts `\u{E6}` first in each pair, desktop puts the Hangul, Han or Cyrillic name first.
kind-mixed-kana | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: Generated titles mixing hiragana and katakana: `131\u{20}\u{30A2}\u{30B5}\u{6D77}\u{20}Zuquin\u{20}Tekyrquin` against `131\u{20}\u{305F}\u{30B5}\u{20}Quinquin\u{20}Quinvenmo` on the chosen 500 sample, ICU4X puts the katakana-starting title first, desktop puts the hiragana-starting title first.
# Feruca record.
feruca-size-host | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: baseline `270776` bytes,
feruca-size-host-candidate | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: candidate `2088344` bytes,
feruca-size-host-diff | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: difference `+1817568` bytes.
feruca-size-android | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: baseline `277672` bytes,
feruca-size-android-candidate | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: candidate `2088424` bytes,
feruca-size-android-diff | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: difference `+1810752` bytes.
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
feruca-pair-sharp | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: "ß"	"ss"	desktop=1	feruca=1	icu4j=0
feruca-pair-case | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: "a"	"A"	desktop=0	feruca=-1	icu4j=0
feruca-pair-kana | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: "あ"	"ア"	desktop=-1	feruca=-1	icu4j=0
feruca-pair-punct | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: "!"	"！"	desktop=-1	feruca=-1	icu4j=0
feruca-pair-accent | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: "e"	"é"	desktop=0	feruca=-1	icu4j=0
feruca-version | doc/audit/measurements-of-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: feruca `0.13.0`,
feruca-bstr | doc/audit/evidence-on-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: `bstr 1.13.1`,
feruca-postcard | doc/audit/evidence-on-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: `postcard 1.1.3`,
feruca-cobs | doc/audit/evidence-on-feruca-for-the-shared-search-tie-order-2026-12-20.md | literal: `cobs 0.3.0`,
# First ICU4X record.
first-concurrency | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: concurrency send_sync=yes lock_used=no threads=4 rounds_per_thread=20 sample_names=5000 checksum=3885257882509312212
first-timing-sort100k-icu | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: timing sort 100000 icu min_ns=82335891 max_ns=106556332 median_ns=86524846 spread_max_over_min=1.2942 spread_percent=29.42
first-abs-sort100k-icu | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: 86.525 ms candidate,
first-provenance | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: provenance named_commit=3d5634b4091910082a0ef19ac96e47a65cb10a85 on_main=no on_release_2_4=yes commits_from_tag=7
first-release-diff | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: The crate source differs from 2.4.0 only in `src/comparison.rs`,
first-release-diff-lines | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: (421 diff lines),
first-release-published | doc/audit/evidence-on-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: published 2026-12-03T18:58:55Z,
first-release-main | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: compare `main...3d5634b4` is `diverged` with `ahead_by: 3`,
first-release-main-behind | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: `behind_by: 148`;
first-release-branch | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: compare `release/2.4...3d5634b4` is `behind` with `ahead_by: 0`,
first-release-branch-behind | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: `behind_by: 5`,
first-release-tag | doc/audit/evidence-on-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: `git ls-remote --tags` found no `icu@2.4.1` or other 2.4.1 tag.
first-crates-desktop | doc/audit/evidence-on-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: desktop adds `icu_collator` 2.4.0 (Unicode-3.0),
first-crates-desktop2 | doc/audit/evidence-on-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: `icu_collator_data` 2.4.0 (Unicode-3.0) and `utf16_iter`
first-crates-android | doc/audit/evidence-on-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: Android adds those three plus `icu_normalizer` 2.4.0 (Unicode-3.0),
first-crates-android2 | doc/audit/evidence-on-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: `icu_normalizer_data` 2.4.0 (Unicode-3.0) and `icu_properties` 2.4.0
first-crates-smallvec | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: `smallvec` 1.16.7,
first-crates-utf | doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: `utf8_iter` 1.1.0 and `utf16_iter` 1.1.0.
followup-resolved-tree | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: Its resolved tree is `icu_collator` 2.4.1, `icu_collator_data` 2.4.0, `icu_normalizer` 2.4.0, `icu_properties` 2.4.0, `icu_provider` 2.4.0, `icu_collections` 2.4.0, `icu_locale_core` 2.4.0, `icu_locale_fallback` 2.4.0, `smallvec` 1.16.7, `utf8_iter` 1.1.0, `utf16_iter` 1.1.0, `zerovec` 0.11.9, and `unicode-normalization` 0.1.26 for the desktop arm.
followup-both-cldr49 | doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md | literal: both carrying CLDR 49 root data;
first-icu4x-data | doc/audit/evidence-on-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: root UCA collation over CLDR 49.0.0 and Unicode 18.0.0 data;
first-icu4j-clldr | doc/audit/evidence-on-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: by `robertbastian`,
first-icu4j-publisher | doc/audit/evidence-on-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: and 2.4.1 published 2026-12-03T18:58:55Z by `Manishearth`.
first-icu4x-publisher-date | doc/audit/evidence-on-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md | literal: 2.4.0 published 2026-10-22T08:56:53Z by `robertbastian`,
# Catalog and browser-selector precedent.
catalog-age | rust-catalog.toml | literal: minimumReleaseAge = 1440
catalog-strict | rust-catalog.toml | literal: minimumReleaseAgeStrict = true
catalog-trust | rust-catalog.toml | literal: trustPolicy = "no-downgrade"
catalog-ignore | rust-catalog.toml | literal: trustPolicyIgnoreAfter = 525600
catalog-lockfile | rust-catalog.toml | literal: trustLockfile = true
catalog-provider | rust-catalog.toml | literal: icu_provider = ">=2.4.0"
catalog-segmenter | rust-catalog.toml | literal: icu_segmenter = ">=2.4.0"
catalog-normalization | rust-catalog.toml | literal: unicode-normalization = ">=0.1.26"
catalog-exclude-fallback | rust-catalog.toml | literal: "icu_locale_fallback@2.4.0",
catalog-exclude-fallback-data | rust-catalog.toml | literal: "icu_locale_fallback_data@2.4.0",
catalog-cleared-2026-11-17 | rust-catalog.toml | literal: Approved on 2026-11-17. Verified the published files against upstream Git.
browser-approval | doc/planning/browser-selector.md | literal: The user approved exact-version trust exceptions after `cargo-shadow` refused the new lockfile.
browser-heading | doc/planning/browser-selector.md | literal: ## Cargo trust approval 2026-11-17T17:33:49-05:00
browser-icu-publisher | doc/planning/browser-selector.md | literal: `icu_locale_fallback@2.4.0` and `icu_locale_fallback_data@2.4.0` changed publisher.
browser-icu-commit | doc/planning/browser-selector.md | literal: Both match a verified commit in the Unicode ICU4X repository.
browser-icu-commit-url | doc/planning/browser-selector.md | literal: [icu]: https://github.com/unicode-org/icu4x/commit/031d9e89f6a3fd26a14491e090729d46094328fd
# rust_icu evidence.
rust-icu-version | doc/audit/evidence-on-rust-icu-ucol-for-the-shared-search-tie-order-2026-12-20.md | literal: `rust_icu_ucol` version `5.8.0`.
rust-icu-license | doc/audit/evidence-on-rust-icu-ucol-for-the-shared-search-tie-order-2026-12-20.md | literal: license = "Apache-2.0"
rust-icu-ndk | doc/audit/evidence-on-rust-icu-ucol-for-the-shared-search-tie-order-2026-12-20.md | literal: NDK r30's API 26 through 30 sysroot directories have no `libicu.so`;
rust-icu-api31 | doc/audit/evidence-on-rust-icu-ucol-for-the-shared-search-tie-order-2026-12-20.md | literal: API 31 and 32 `libicu.so` export no `ucol` symbols;
rust-icu-api33 | doc/audit/evidence-on-rust-icu-ucol-for-the-shared-search-tie-order-2026-12-20.md | literal: API 33 and newer `libicu.so` export 25 unversioned `ucol` symbols.
rust-icu-issues | doc/audit/evidence-on-rust-icu-ucol-for-the-shared-search-tie-order-2026-12-20.md | literal: Issue 417 "Expired release credentials" is open since 2026-10-26,
rust-icu-libs | doc/audit/evidence-on-rust-icu-ucol-for-the-shared-search-tie-order-2026-12-20.md | literal: ICU 78.3 shared libraries `/usr/lib/libicuuc.so.78.3`,
rust-icu-libs2 | doc/audit/evidence-on-rust-icu-ucol-for-the-shared-search-tie-order-2026-12-20.md | literal: `/usr/lib/libicui18n.so.78.3` and `/usr/lib/libicudata.so.78.3` are 2,451,504,
rust-icu-libs3 | doc/audit/evidence-on-rust-icu-ucol-for-the-shared-search-tie-order-2026-12-20.md | literal: 4,024,880 and 33,112,920 bytes.
# Matching-text record.
matching-figures | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: UNICODE_NORMALIZATION_CRATE_VERSION 18.0.0
matching-java | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: JAVA_VERSION 21.0.13.1
matching-kotlin | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: KOTLIN_VERSION 2.5.0
matching-generated | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: GENERATED_NAMES 1000000
matching-corpus-scale | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: CORPUS scale-generator lines=1000000 mismatched_untrimmed=0 mismatched_trimmed=0
matching-corpus-tsv | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: CORPUS hard-cases-tsv lines=101 mismatched_untrimmed=0 mismatched_trimmed=0
matching-corpus-txt | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: CORPUS hard-cases-txt lines=331 mismatched_untrimmed=0 mismatched_trimmed=0
matching-sweep | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: SWEEP lines=1112064 differing_untrimmed=229 differing_trimmed=229 differing_either=229
matching-sweep-unassigned | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: SWEEP_CATEGORY code=0 name=UNASSIGNED differing=228 total=825345
matching-sweep-mark | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: SWEEP_CATEGORY code=6 name=NON_SPACING_MARK differing=1 total=1985
matching-rust-nfkd | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: Its `tables.rs` declares `UNICODE_VERSION = (18, 0, 0)`.
matching-rust-marks | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: Its top doc says it was generated from Python 3.14 `unicodedata` (Unicode 16.0.0).
matching-rust-case | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: Lowercasing comes from Rust's standard library `char::to_lowercase()`.
matching-rust-tables | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: `library/core/src/unicode/unicode_data.rs` declares `UNICODE_VERSION = (18, 0, 0)`.
matching-example-a7f1 | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: A letter added after Unicode 15.0 whose lowercase form differs: title `꟱ong` (U+A7F1 followed by `ong`), query `song`.
matching-example-209d | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: A compatibility character added after Unicode 15.0: title `₝ood` (U+209D followed by `ood`), query `wood`.
matching-example-10d69 | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: A non-spacing mark added after Unicode 15.0: title `𐵩Song` (U+10D69 GARAY VOWEL SIGN E followed by `Song`), query `song`.
matching-example-1171e | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: A category change: title `𑜞Song` (U+1171E AHOM CONSONANT SIGN MEDIAL RA followed by `Song`), query `song`.
matching-option2-crates | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: `icu_normalizer` 2.4.0 for NFKD, `icu_properties` 2.4.0 for the non-spacing mark category, and `icu_casemap` 2.4.0 for lowercasing.
matching-case-mapper | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: `String.toLowerCase` calls `java.lang.CaseMapper.toLowerCase`;
matching-libcore | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: So the library is the platform ICU,
matching-option1-ranking | doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md | literal: Option 1 ranks above Option 2 because both options run one fixed table set inside the app on both apps and so both meet the parity job on every supported Android release.
# Code and plan facts.
code-collation-key | package/music-player/search-core/src/folder_rail.rs | literal: pub fn collation_key(text: &str) -> String {
code-ordering-key | package/music-player/search-core/src/search_index_rank.rs | literal: fn ordering_key(name: &str) -> String {
code-ordering-key-call | package/music-player/search-core/src/search_index_rank.rs | literal: return collation_key(name);
code-folder-name-order | package/music-player/search-core/src/folder_index.rs | literal: let by_key = collation_key(left).cmp(&collation_key(right));
code-desktop-group-key | package/music-player/desktop-app/src/folder_rail.rs | literal: fn group_collation_key(group: &(String, Vec<String>)) -> String {
code-desktop-rail-sort | package/music-player/desktop-app/src/folder_rail.rs | literal: groups.sort_by_key(group_collation_key);
code-rail-collator | package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FolderRail.kt | literal: internal fun railCollator(): Collator =
code-android-rail-sort | package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FolderRail.kt | literal: val labels: List<String> = namesByLabel.keys.sortedWith(railCollator())
code-android-folder-order | package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FolderIndex.kt | literal: private fun folderNameOrder(): Comparator<String> {
code-android-folder-sort | package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FolderIndex.kt | literal: .sortedWith(folderNameOrder())
code-ascii-weights | package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/AsciiCollation.kt | literal: private val weights: IntArray = computeWeights(railCollator())
code-ascii-usable | package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/AsciiCollation.kt | literal: val usable: Boolean = validate(railCollator(), weights)
code-android-search-collator | package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchIndexRank.kt | literal: val collator: Collator = railCollator()
code-android-compare-names | package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchIndexRank.kt | literal: private fun compareNames(collator: Collator, left: Keyed, right: Keyed): Int {
plan-step7-search-rank | doc/planning/music-player-shared-search-on-uniffis-jni-backend.md | literal: Delete `core/SearchIndex.kt`,
plan-step7-search-files | doc/planning/music-player-shared-search-on-uniffis-jni-backend.md | literal: `SearchIndexRank.kt`,
plan-step7-ascii | doc/planning/music-player-shared-search-on-uniffis-jni-backend.md | literal: `AsciiCollation.kt` (178 lines) goes too:
plan-step7-ascii-use | doc/planning/music-player-shared-search-on-uniffis-jni-backend.md | literal: only `SearchIndexRank.kt` and one log line in `SearchService.kt` use it.
plan-step7-open | doc/planning/music-player-shared-search-on-uniffis-jni-backend.md | literal: step 7 waits for that result and the owner's decision.
plan-step7-heading | doc/planning/music-player-shared-search-on-uniffis-jni-backend.md | literal: ## 7. Kotlin: Android switches to the shared index
quote-research | doc/decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md | literal: Research a shared collator first
# Score arithmetic recomputed by the script.
score-weights | doc/planning/music-player-shared-search-tie-order-collator-proposal.md | computed: root=54 full=49 desktop=48 ascii_hybrid=53 better_key=49.5 feruca=40 separate=21
# figures:end
```

## What a second reader found in the revision (gate review of 2026-12-20T13:41:20-05:00)

A reviewer from another model vendor than this proposal's author read the revision against its sources,
before the choice went to the owner.
The session that asked for the review checked the lock files,
`ordering_key` and `railCollator()` itself,
and accepted these findings.
Where one contradicts a section of this proposal,
the finding holds.

- The build with the root order's data only is not shown to work in either app.
  `ICU4X_DATA_DIR` is read by the build script of every ICU4X data crate,
  and both apps already build ICU4X data crates that the measured directory lacks:
  the desktop's lock file names data crates for the segmenter,
  decimal numbers,
  plurals,
  properties and the normalizer,
  and Android's names the segmenter's and the locale fallback's.
  The measurement built a library of one function.
  Whether an app's build then fails or loses data is not known,
  and the figures of 281,192 and 270,328 added bytes assume nothing else reads that variable.
  How the generated data would enter the repository is not said,
  and the provider route of ICU4X's own data page was not considered.
  On what is known,
  the root order's data alone does not rank over all the data.
- Both apps already depend on ICU4X crates at 2.4.0.
  The collator and its data would be new to both,
  and the normalizer and the properties with their data new to Android.
  The byte figures come from a library that held none of them,
  so what an app would grow by is not measured.
- The ranking cannot carry the choice.
  The three ICU4X options share one collator and one unmeasured cost on a phone,
  yet the sensitivity check moves them one at a time.
  With the cost criterion one step lower for all three,
  the key without a dependency,
  which nobody measured,
  comes first;
  nothing anchors that step,
  which rests on 936,200 bytes with no app size to set them against.
  The rating for one shared order presumes that Android's rail and folder index move onto the shared key,
  which no option costs.
  The second and third places are options nobody measured,
  and the ranking's list does not say so.
- An order that follows a language,
  the gain the option the owner chose named as "locale-aware",
  is in no option.
  Every option here is the root order,
  which follows no language,
  and Android's collator today is the root one as well (`Locale.ROOT`).
  What the rest of ICU4X's data would buy,
  an order tailored to a language,
  is neither offered nor priced.
- Changing `collation_key` alone does not change all three ordered things.
  `ordering_key` returns a plain ASCII name lowercased without calling it,
  so tied Search results of ASCII names,
  this proposal's own `~Name` example among them,
  keep the desktop's order until that shortcut changes too,
  and the cost comparison kept the shortcut.
  More callers:
  the oracle in `search_results_oracle.rs`,
  and on Android `ReferenceSearch.kt`,
  `SearchIndexParityTest.kt` and `AsciiCollationTest.kt`.
- Figures given another meaning than their source's.
  The zeros on generated titles are ICU4X against the Android arm with its shortcut;
  ICU4J itself ran on the two lists of hard cases only.
  The run time of the root-only build was not measured.
  "Faster than Android's sort" lies inside the Android arm's own spread,
  and that arm is ICU4J on a JVM.
  The generated library is mostly Latin,
  and its share of ASCII names is not reported.
- The mix of an ASCII table with ICU4X is not shown to be faster:
  the Android arm is that pattern,
  and it sorted more slowly than ICU4X alone.
- The companion decision's summary matches its record.
  One place where the two choices touch is missing:
  ties form on tier and on the length of the normalised name,
  so keeping Kotlin's text or Kotlin's index changes which rows tie.
- Still words only:
  Android's order on devices.
  No device was read,
  and that the order already differs by release is inferred from version numbers.

Sound,
by the same reading:
the timing,
size and pair figures against their records;
the code references;
the score arithmetic apart from the lines named here;
and the table of Android releases.

## What the collator costs in the real builds of both apps (2026-12-20T15:02:07-05:00)

A Pi run built the release artifacts of both apps three ways:
as `main` has them,
with `icu_collator` and all its compiled data,
and with the data of the root order only.
The branch it built on,
`test/music-player-icu4x-collator-priced-in-the-real-builds`,
is never merged.
The sizes are in
`doc/audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20-evidence/real-app-builds/`.
Where this section and the one before it differ,
this one holds.

- The desktop's release binary:
  all the data adds 1,154,560 bytes,
  the root order's data alone 237,568.
- Android's release library for arm64-v8a:
  all the data adds 1,162,112 bytes,
  the root order's data alone 244,032;
  the release package grows by the same,
  because it stores the library uncompressed.
- The route through `ICU4X_DATA_DIR` breaks both builds:
  the variable is read by every ICU4X data crate,
  and the apps already build such crates for properties,
  decimal numbers,
  plurals and the segmenter.
  The desktop failed in `icu_properties`,
  Android in `icu_segmenter`.
- The route that works bakes the root order's data into `search-core` as a module of its own:
  eleven generated files,
  588 KB of source,
  with the collator's own compiled data turned off.
  It needs no build step and no tool,
  but the files must be generated again when ICU4X's data changes,
  and they keep the workaround that empties the tailoring data the root order never reads.
- The catalog's trust policy admitted `icu_collator` 2.4.1 and every crate it brings,
  with no exclusion.
  No version of an ICU4X crate the apps already use moved.
- The tests that order names passed on both apps with the collator,
  and none expected another order.



[against-what-ships]: ../audit/measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md
[shared-search-plan]: music-player-shared-search-on-uniffis-jni-backend.md
[owner-answers]: ../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md
[matching]: music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs.md
