# Matching text on Android and in the shared Search crate

Status:
proposal,
unapproved and non-final.
The owner declares completion.
This round writes this document and its evidence only,
with no change to repository code.
It records what the owner needs for the open question of
[the owner answers of 2026-12-20](../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md)
about whether Android may match with Rust's Unicode tables instead of its ICU.
The owner decides.

## What is being decided

Search makes a track title and a typed query comparable before comparing them:
capital letters become lowercase,
accented letters lose their accents,
and compatibility forms become ordinary letters.
A search should find the same tracks in the desktop app and in Android.
Today the desktop prepares text in Rust with Rust's Unicode tables,
while Android prepares text in Kotlin with the platform ICU tables of the device.
Step 7 of the [shared Search plan](music-player-shared-search-on-uniffis-jni-backend.md)
moves Android's matching into the Rust crate `package/music-player/search-core`.
The question is whether Android may prepare its text with the shared crate's Rust tables too,
instead of with Android's own ICU.
The answer changes which tracks a person finds on Android,
and whether Android and the desktop agree on every Android release.

A person can picture the difference on a track titled `Café Ö`:
typing `cafe o` finds it on both apps,
because both decompose `é` to `e` plus an accent,
drop the accent and lowercase the letters.
For a character added to Unicode after the device's tables were built,
the two apps can disagree:
a title beginning with U+A7F1 is normalized to `song` by Rust,
while a JVM with Unicode 15.0 tables keeps U+A7F1,
so the query `song` finds that track on the desktop and not on that JVM.

## What each side does to text

Both sides act on one code point at a time,
so a combining mark stays tied to the character before it for highlighting.

### Kotlin on Android

`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchMatcher.kt`
and `SearchIndexText.kt` do four things to text:

- Normalize each code point with NFKD,
  compatibility decomposition that separates accents and folds compatibility forms,
  through `java.text.Normalizer.normalize(single, Normalizer.Form.NFKD)`.
- Drop every code point whose general category is a non-spacing mark,
  through `Character.getType(codePoint) == Character.NON_SPACING_MARK`.
- Lowercase the remaining piece with Kotlin `String.lowercase(Locale.ROOT)`.
- In the title path only,
  lowercase ASCII letters directly in the fast path,
  then trim surrounding whitespace with `Char.isWhitespace()`.
  The query path keeps spaces in `normalizeForSearch` and then splits terms on the Java regex `\s+`,
  which is the ASCII whitespace set.

On an Android device those calls reach the platform's ICU data:

- `java.text.Normalizer.normalize` maps `Form.NFKD` to `android.icu.text.Normalizer2.getNFKDInstance().normalize(src)`
  in AOSP's `ojluni/src/main/java/java/text/Normalizer.java`.
- `Character.getType` is a native method implemented
  "on top of ICU4C" in AOSP's `ojluni/src/main/java/java/lang/Character.java`.
- `String.toLowerCase` calls `java.lang.CaseMapper.toLowerCase`;
  in the Android API 36 runtime jar that class calls
  `com.android.icu.util.CaseMapperNative.toLowerCase` for special locales and
  supplementary code points and uses `Character.toLowerCase` otherwise.

So the library is the platform ICU,
ICU4C behind libcore with the `android.icu` subset of ICU4J on top,
and the Unicode version is decided by the Android release's ICU data.
The [Android internationalization page](https://developer.android.com/guide/topics/resources/internationalization)
lists these versions for the releases the app supports
(`minSdk` 26,
`targetSdk` 37,
`compileSdk` 37.2 in `package/music-player/android-app/app/build.gradle.kts`):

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
Android 16 (API level 36) and Android 17 (API level 37) have no row there,
and no device or emulator was read in this round.

The JVM unit tests run on Temurin 21.0.13.1+2 with Kotlin 2.5.0.
JDK 21's own `Character.java` says "Character information is based on the Unicode Standard,
version 15.0."
and its `java.text.Normalizer` calls the bundled `jdk.internal.icu.text.NormalizerBase`.
That JVM therefore stands in for Android's calls to `java.text.Normalizer`,
`Character.getType` and `String.lowercase`,
but only with Unicode 15.0 tables,
not with the platform ICU of any particular Android release.

### Rust in the shared crate

`package/music-player/search-core/src/search_matcher.rs`,
`search_index_text.rs` and `non_spacing_mark.rs` do the same four steps,
with three table sources compiled into the crate:

- NFKD comes from `unicode-normalization` 0.1.26,
  resolved in `package/music-player/search-core/Cargo.lock`.
  Its `tables.rs` declares `UNICODE_VERSION = (18, 0, 0)`.
- Dropping non-spacing marks comes from the crate's own `NON_SPACING_MARK_RANGES` table in `non_spacing_mark.rs`.
  Its top doc says it was generated from Python 3.14 `unicodedata` (Unicode 16.0.0).
- Lowercasing comes from Rust's standard library `char::to_lowercase()`.
  In the pinned nightly 2026-12-20 toolchain,
  `library/core/src/unicode/unicode_data.rs` declares `UNICODE_VERSION = (18, 0, 0)`.
- Trimming uses `is_kotlin_whitespace`,
  which models Kotlin's `Char.isWhitespace` with Rust's whitespace test,
  excludes U+0085 and adds U+001C to U+001F.
  Query splitting uses the same ASCII set as the Kotlin regex.

All three tables are built into the app,
so the Android release's ICU version does not change them.
The crate's mark table is from Unicode 16.0.0 while its normalization and case tables are from Unicode 18.0.0,
but both apps compile the same crate with the same pinned toolchain,
so both apps agree with each other.

## What was measured without a device

The measurement ran in a container image built from `docker.io/cachyos/cachyos-v4:latest`
(image ID `0ea3e31874ba3bbdb924f792f5bbd4499b315e454b1d05984966fe8b49021c8d`,
digest `sha256:ccfae861f82927ce23c8892dc3f5708b43643437be580b2260236c890e0b47dd`).
The measurement run used `podman run --rm --network=none` with `--cpus 2`,
`--memory 3g`,
`--pids-limit 512` and `--blkio-weight 10`,
and mounted nothing from this machine.
The [measuring program][evidence] and the raw outputs are in the evidence folder beside this document.
The image was removed after the run.

The Rust side compiled exact copies of `search_matcher.rs`,
`search_index_text.rs`,
`non_spacing_mark.rs` and the desktop's `scale_library_tests.rs` scale generator,
with `rustc 1.103.0-nightly (1e69bab43 2026-12-19)`
and `unicode-normalization` 0.1.26.
The Kotlin side compiled exact copies of `SearchMatcher.kt` and `SearchIndexText.kt`
with Kotlin 2.5.0 on Temurin 21.0.13.1+2.
Both read the same files:
the generated names from the desktop scale generator
(`build_library(1000, 1000)`),
the names extracted from the 101-name TSV hard-case list,
and the 331 names of the TXT hard-case list.

Both sides produced the same normalized text for every name in all three corpora:

- The 1,000,000 generated names had 0 mismatched untrimmed forms and 0 mismatched trimmed forms.
- The 101-name TSV hard-case list had 0 mismatched untrimmed forms and 0 mismatched trimmed forms.
- The 331-name TXT hard-case list had 0 mismatched untrimmed forms and 0 mismatched trimmed forms.

Those names use characters old enough to be in the JVM's Unicode 15.0 tables.
To find where the tables themselves differ,
the same programs also normalized every one of the 1,112,064 Unicode scalar values on its own:
229 differ,
228 of them unassigned in the JVM's Unicode 15.0 tables but assigned in Rust's newer tables,
and 1 classified as a non-spacing mark by Unicode 15.0 and not by the crate's Unicode 16.0 table.
The examples below were run through the matchers,
not only through normalization,
with controls that both sides match:

- Control:
  title `Café Ö`,
  query `cafe o`,
  both tier 0.
- Control:
  title `ｶﾀ`,
  query `カタ`,
  both tier 0.
- Control:
  title `Co` plus U+0308,
  query `co`,
  both tier 0.
- A letter added after Unicode 15.0 whose lowercase form differs:
  title `꟱ong` (U+A7F1 followed by `ong`),
  query `song`.
  Rust lowercases U+A7F1 to `s` and matches at tier 0;
  the JVM keeps U+A7F1 and matches no tier.
  A person searching `song` finds the track on the desktop app and not on an Android release
  whose tables match the JVM's Unicode 15.0 tables.
- A compatibility character added after Unicode 15.0:
  title `₝ood` (U+209D followed by `ood`),
  query `wood`.
  Rust's NFKD maps U+209D to `w` and matches at tier 0;
  the JVM keeps U+209D and matches no tier.
  Searching `wood` finds the track on desktop and not on that Android release.
- A non-spacing mark added after Unicode 15.0:
  title `𐵩Song` (U+10D69 GARAY VOWEL SIGN E followed by `Song`),
  query `song`.
  Rust's Unicode 16.0 mark table strips U+10D69 and matches at tier 0;
  the JVM's Unicode 15.0 tables leave it in place and match no tier.
  Searching `song` finds the track on desktop and not on that Android release.
- A category change:
  title `𑜞Song` (U+1171E AHOM CONSONANT SIGN MEDIAL RA followed by `Song`),
  query `song`.
  The JVM's Unicode 15.0 tables classify U+1171E as a non-spacing mark and strip it,
  so the JVM matches at tier 0;
  the crate's Unicode 16.0 mark table keeps it and Rust matches no tier.
  Searching `song` finds the track on an Android release with Unicode 15.0 or 15.1 tables
  and not on desktop.
  Python 3.14 `unicodedata` (Unicode 16.0.0) classifies U+1171E as a spacing mark,
  so an Android release with Unicode 16.0 tables is expected to keep it like Rust,
  but no device was read to confirm that.

On Android releases older than the JVM's Unicode 15.0 tables,
API 26 to 33 with Unicode 9.0 to 14.0,
more characters fall outside the device's tables,
so the set of differing names is larger than the sweep's 229.
That larger set was not measured,
because no Android device or emulator was read.

## Options for the owner

### Option 1: Rust's tables on both apps

#### How it works

Delete Android's Kotlin normalization and let both apps call the shared crate's normalization and matcher.
Both apps run the same compiled tables:
`unicode-normalization` 0.1.26 at Unicode 18.0.0 for NFKD,
the crate's own Unicode 16.0.0 table for non-spacing marks,
and Rust's standard-library Unicode 18.0.0 table for lowercasing.
This is what the shared crate already does on the desktop today.

#### What it changes for good

Search results become the same on both apps on every Android release the app supports,
because the tables travel in the app's own library and do not depend on the device's ICU.
The Kotlin normalizer is deleted in step 7,
so there is one implementation and one set of tables to update.
The desktop's matching results stay what they are today.

#### What it gives up

Android stops following its platform ICU's updates.
Titles and queries that Android's ICU normalized differently from Rust now normalize the Rust way,
on every Android release.
That changes existing Android results for the newer characters in the examples
and for the category change at U+1171E on releases whose tables classify it as a non-spacing mark;
it also changes results on API 26 to 33 for every character those older tables do not know.
A future Android release with newer ICU tables than the crate's is not followed
until the crate's table versions are updated.
No new dependency or library is added beyond the shared crate step 7 already brings.

### Option 2: ICU4X normalizer and case mapping in the crate for both apps

#### How it works

Replace the crate's three normalization and casing table sources with ICU4X crates:
`icu_normalizer` 2.4.0 for NFKD,
`icu_properties` 2.4.0 for the non-spacing mark category,
and `icu_casemap` 2.4.0 for lowercasing.
The data crates of those versions are generated from CLDR 49.0.0 and Unicode 18.0.0.
The crate would apply them per code point as it does today,
so every normalized character still maps back to one original code point for highlights.
Both apps would compile the same ICU4X data.

#### What it changes for good

Both apps match the same tracks on every Android release,
for the same reason as Option 1.
All three operations come from one Unicode 18.0.0 data set,
so marks added in Unicode 17.0 or 18.0 are also removed on both apps,
where the crate's current Unicode 16.0 mark table leaves them.
Updates come through a maintained Unicode library,
and the two apps still use one normalizer.

#### What it gives up

Both apps gain new dependencies and their compiled-in data.
Their size is not measured in this round.
As context only,
an earlier round measured that adding `icu_collator` 2.4.1 alone added
1,217,392 bytes to a host cdylib and 1,206,080 bytes to an Android arm64 cdylib in one-function cdylib differences,
not an APK and not these normalizer or case-mapping crates.
The desktop's normalization implementation changes too,
so any old-character difference between ICU4X and today's crate changes desktop results.
Like Option 1,
it does not follow future Android ICU updates until the app is rebuilt.

### Option 3: Android makes text comparable in Kotlin and hands it to the crate

#### How it works

Keep Android's Kotlin `normalizeForSearch` and `normalizeTitleInto` calls,
with the device's ICU tables,
and send already normalized titles and normalized query terms to the shared crate.
The crate's index and matcher would take a prepared-text path in addition to its Rust-normalized path,
with the original text and per-character origin offsets sent alongside for highlights.
The desktop keeps Rust normalization.

#### What it changes for good

Android keeps its current matching behavior on each device,
using the platform ICU the user's Android release provides.
No new Rust dependency or Unicode table is added to the Android app,
and the Kotlin normalization code stays.

#### What it gives up

The two apps still find different tracks whenever Android's ICU tables and Rust's tables differ.
The difference also changes from one Android release to another:
the platform table gives Unicode 9.0 on API 26 to 27,
Unicode 10.0 on API 28,
Unicode 11.0 on API 29,
Unicode 13.0 on API 30 to 32,
Unicode 14.0 on API 33,
Unicode 15.0 on API 34 and Unicode 15.1 on API 35,
with API 36 and 37 unread.
The sweep already found 229 scalar values where just the JVM's Unicode 15.0 tables differ from Rust's.
Older Android releases differ on more characters,
which was not measured.
The shared boundary grows a prepared-input mode and an origin-offset map,
and `replacePaths` and changed-title handling must keep them consistent.
Two normalization implementations remain to maintain.

### Option 4: Keep Android's Kotlin index and matcher

#### How it works

Do not switch Android's matching to the shared crate in step 7.
Android keeps its Kotlin `SearchIndex`,
`SearchIndexQuery`,
`SearchIndexText` and `SearchMatcher`,
while the desktop keeps the shared crate.
The Kotlin index and its collation shortcut are not deleted.

#### What it changes for good

Android's Search behavior does not change at all from this decision.
There is no new prepared-text boundary and no change to Android's tests for matching.

#### What it gives up

Android and the desktop keep two separate matchers and indexes,
and step 7's shared matching on Android is not built.
The two apps still find different tracks for the same table-version reasons as Option 3,
including the 229 scalar values measured against the JVM's Unicode 15.0 tables
and the larger unmeasured difference on older Android releases.
The duplicate matching logic remains to be kept in step.

## Ranking

Ranking for this round,
by how well each option makes a search find the same tracks on both apps on every Android release the app supports:

1.  Option 1:
    Rust's tables on both apps.
2.  Option 2:
    ICU4X normalizer and case mapping in the crate for both apps.
3.  Option 3:
    Android makes text comparable in Kotlin and hands it to the crate.
4.  Option 4:
    Keep Android's Kotlin index and matcher.

Option 1 ranks above Option 2 because both options run one fixed table set inside
the app on both apps and so both meet the parity job on every supported Android release.
Option 1 uses the tables already in the crate,
adds no dependency or unmeasured data size,
and leaves the desktop's matching results as they are today.
Option 2 puts all three operations on one Unicode 18.0.0 data set,
but adds dependencies whose size is unmeasured and changes the desktop's normalizer.

Option 2 ranks above Option 3 because Option 2 guarantees the same result on every release,
while Option 3 leaves Android on platform ICU tables that differ across API levels 26 to 37
and differ from Rust's tables at the 229 scalar values measured against the JVM's Unicode 15.0 tables.
Option 2's added size is a cost to measure,
not a parity fault.

Option 3 ranks above Option 4 because neither meets the parity job,
since both keep Android on the platform ICU tables.
Option 3 at least keeps the shared matcher and index on Android and limits the Kotlin side to preparing text,
while Option 4 leaves two separate matchers to maintain for no parity gain.

This is this round's ranking.
The owner decides.

## What is not known

- No Android device or emulator was read.
  The platform source was read from AOSP's main branch,
  and the Android Unicode versions come from the Android internationalization page,
  whose table stops at API level 35.
  Android 16 (API level 36) and Android 17 (API level 37) versions are unread.
- The JVM with Unicode 15.0 tables stands in for Android's Java and Kotlin calls,
  not for the platform ICU of a device.
  It cannot show the larger difference on Android API 26 to 33 (Unicode 9.0 to 14.0),
  nor what API 36 and 37 do,
  nor whether a vendor build changes the platform tables.
- The scalar sweep counts what differs between the JVM's Unicode 15.0 tables and the crate's Unicode 18.0.0,
  16.0.0 and 18.0.0 tables.
  It is not a count of what differs on any particular Android release.
- ICU4X's `icu_normalizer`,
  `icu_casemap` and `icu_properties` size and speed were not measured here.
  The quoted `icu_collator` byte difference is context from an earlier round only.
- No timing,
  memory or app-size measurement of any option ran on a phone,
  and no APK or Android Gradle build was built.
  The measurement programs ran on a Linux x86_64 host inside a container.
- No real music library was read.
  The inputs were generated names,
  the two committed hard-case lists,
  a scalar sweep over code points,
  and the named examples used in the probes.

## Figures checked against the evidence

The raw outputs are in the evidence folder beside this document,
`doc/planning/music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs-evidence/`:
`measurements-1.txt` is the first run,
`measurements-2.txt` is the run after the probe examples were added to the image,
`measurements-3.txt` is the final run with the committed harness formatting,
`image-build-1.txt`,
`image-build-2.txt` and `image-build-3.txt` are the image build outputs,
`image-digests.txt` records the image IDs and digests,
and `platform-sources.txt` records the platform,
crate and JDK source excerpts and versions.
The verification script is `scripts-that-check-the-figures/verify-report-figures.py` in that evidence folder,
and its passing output is `verify-report-figures-pass.txt`.

[evidence]: music-player-shared-search-matching-text-on-android-and-in-the-crate-what-differs-evidence/

```text
# figures:begin
UNICODE_NORMALIZATION_CRATE_VERSION 18.0.0
JAVA_VERSION 21.0.13.1
KOTLIN_VERSION 2.5.0
GENERATED_NAMES 1000000
CORPUS scale-generator lines=1000000 mismatched_untrimmed=0 mismatched_trimmed=0
CORPUS hard-cases-tsv lines=101 mismatched_untrimmed=0 mismatched_trimmed=0
CORPUS hard-cases-txt lines=331 mismatched_untrimmed=0 mismatched_trimmed=0
SWEEP lines=1112064 differing_untrimmed=229 differing_trimmed=229 differing_either=229
SWEEP_CATEGORY code=0 name=UNASSIGNED differing=228 total=825345
SWEEP_CATEGORY code=6 name=NON_SPACING_MARK differing=1 total=1985
# figures:end
```
