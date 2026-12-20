# ICU4X `icu_collator` evidence for the shared Search tie order (2026-12-20)

Not final and not approved.
No recommendation is made and no candidate is scored in this file.
This file holds one candidate's ledger row,
its outcome at each screening hard gate,
and targeted source evidence,
each as evidence records for the choosing-technology skill.
Only the project declares work complete (rule `SGO`).

## What was done, checked and left open

- Done:
  read the governing skill,
  [the owner answers record][owner answers],
  the desktop and Android collation sources,
  both apps' locks,
  license configurations and catalog;
  cloned ICU4X at tag `icu@2.4.0`
  (commit `031d9e89f6a3fd26a14491e090729d46094328fd`);
  read the collator source,
  provider data crates,
  tests,
  fuzz target,
  CI workflows,
  security policy and changelog;
  downloaded the published `icu_collator` 2.4.0 and 2.4.1 crate archives read-only;
  sampled ICU4X issues and pull requests through the GitHub REST API.
- Checked:
  source paths and line ranges cited here;
  source-to-artifact mapping for both published crate archives;
  license identifiers against both apps' `about.toml`;
  dependency membership in both apps' `Cargo.lock` files;
  data and source file sizes on the inspected clone;
  quotation text with a local verification script before commit.
  All source checks were read-only.
  No candidate code,
  build,
  test,
  example,
  benchmark or binary was run.
  No write went to GitHub or another service.
- Left open:
  no candidate build or test was executed;
  the execution manifest is written and not run;
  no binary size,
  allocation count or speed was measured;
  the Android platform ICU version and its actual order output were not inspected;
  parity between Android's current collator and ICU4X at root is unmeasured;
  the repository's catalog trust check was not run;
  `icu_collator` 2.4.1 is published on crates.io with no matching release tag found;
  no second reviewer or independent check ran.
- Who checked:
  this Pi run wrote and checked this file.
  No other reviewer checked it.

## Shared evidence fields

Every evidence record in this file inherits these fields unless it states otherwise.

- Candidate and exact version:
  ICU4X `icu_collator` 2.4.0,
  from [`https://github.com/unicode-org/icu4x`][icu4x],
  tag `icu@2.4.0`,
  commit `031d9e89f6a3fd26a14491e090729d46094328fd`,
  committed 2026-10-22T08:46:28Z,
  workspace version 2.4.0 and Rust edition 2024
  (`Cargo.toml:110-114`).
  The published `icu_collator` 2.4.0 archive has SHA-256
  `24cb0205c419b2036da3f9082964905d6849b3f2130dd4a517940c45899a544b`;
  its `icu_collator_data` 2.4.0 dependency has SHA-256
  `183f47e821a327661c1ebe152f61d5b6c2000010d228cadbbf226e0e2b8c2634`.
  The 2.4.0 archive's `.cargo_vcs_info.json` records the same commit and `path_in_vcs` `components/collator`;
  its `src` tree matched the tag clone with `diff` exit status 0.
  Crates.io also lists `icu_collator` 2.4.1,
  published 2026-12-03T18:58:55Z,
  SHA-256 `fb9ddb9150d5c3ea1c74fd405798038b0a1700e1fef8cc75b0cdc37e97805b4b`,
  archive `.cargo_vcs_info.json` commit `3d5634b4091910082a0ef19ac96e47a65cb10a85`.
  `git ls-remote --tags` found no `icu@2.4.1` or other 2.4.1 tag.
  Its dependency ranges match 2.4.0
  (published `Cargo.toml` shows `~2.4.0` for component crates and `2.4.0`
  for `icu_locale_core` and `icu_provider`).
  2.4.1 differs from 2.4.0 in `src/comparison.rs`,
  `src/elements.rs`,
  `src/provider.rs`,
  `tests/tests.rs`,
  the manifests and the lock.
- Clone location used for inspection:
  `~/temp/agent/vet-icu4x-collator-for-the-shared-search-tie-order-scratch/icu4x-icu-2.4.0`.
  This is a process record of the read-only clone,
  not a source reference.
  Source references name the upstream repository path,
  tag and commit.
  The clone's push URL was set to `DISABLED`.
- Discovery source:
  the owner decision record's section "The order of tied Search results on Android"
  ([the owner answers record][owner answers]),
  the existing ICU4X entries in both apps' locks,
  and the round brief.
  No broad registry or web enumeration of further candidates was run.
- Base category:
  inspectable open-source local technology.
- Overlays:
  incumbent dependency replacement
  (Android's `java.text.Collator` tie order and desktop's local `collation_key`);
  generated-code boundary
  (generated Rust data modules compiled in behind `compiled_data`);
  native,
  Wasm or prebuilt boundary
  (none in the consumed path;
  generated Rust has `unsafe` blocks);
  multi-platform claim
  (Linux,
  Windows GNU,
  macOS arm64,
  Android arm64 and x86_64).
  High-trust execution,
  sensitive data,
  privacy and managed-service gates are not applicable as recorded in E-06.
- Environment:
  Linux x86-64 host,
  direct read-only source reads,
  `gh api` GET requests and crates.io API GET requests;
  access date 2026-12-20.
  No container or VM was started for source checks.
- Container or VM image and digest for source checks:
  not applicable;
  the planned execution image and digest are in section "Execution manifest (not run)".
- Environment boundaries for source checks:
  no candidate code executed;
  no build or test run;
  no credentials read or printed;
  no GitHub or service writes;
  all outputs kept in the run's scratch or worktree.
- Exit status and elapsed time:
  read commands exited 0;
  the tag-to-archive `diff` exited 0;
  the 2.4.0-to-2.4.1 `diff` exited 1 for its reported differences;
  command elapsed times were not used as measurements.
- Score fields:
  not applicable.
  This file scores nothing:
  no criterion,
  weight,
  rating,
  confidence,
  score effect or sensitivity range applies.

## Candidate ledger row

### ICU4X `icu_collator` 2.4.0

- Candidate:
  ICU4X `icu_collator` 2.4.0,
  tag `icu@2.4.0`,
  commit `031d9e89f6a3fd26a14491e090729d46094328fd`,
  Rust edition 2024,
  MSRV 1.88.
  `icu_collator` 2.4.1 is published later with the same dependency ranges;
  no 2.4.1 tag was found.
- Discovery source:
  owner decision record [the owner answers record][owner answers],
  section "The order of tied Search results on Android";
  existing ICU4X crates in both app locks;
  round brief.
- Base category:
  inspectable open-source local technology.
- Overlays:
  incumbent dependency replacement;
  generated-code boundary;
  multi-platform.
- Screening result:
  no screening hard gate failed on available source evidence.
  Source evidence confirms root UCA collation over CLDR 49 and Unicode 18 data,
  primary strength,
  always-on NFD normalization,
  byte sort key writing and comparison,
  compiled-in data with no system library,
  Unicode-3.0 licensing and no new native artifact.
  Limits:
  behavior parity,
  size,
  speed,
  thread auto-traits and target builds are unmeasured;
  execution is not run in this round.
  This candidate is a serious alternative for targeted evidence and later measurement,
  not a validated finalist.
  No recommendation and no score are given.

## Screening hard-gate outcomes

Each item is a screening hard gate from the skill.
The evidence record named in each item carries the source citations.

- Category mismatch:
  **pass**.
  `icu_collator` is a Rust library for locale-aware string comparison;
  its source is inspectable and it matches the shared collator subject.
  Evidence records E-01,
  E-02 and E-05.
- Hard-constraint failure:
  **pass by source,
  with unmeasured limits**.
  Root UCA over CLDR 49 and Unicode 18,
  primary strength,
  always-on NFD normalization,
  sort key writing,
  shared borrowed value structure,
  compiled-in data and source portability are present (E-01 to E-04).
  Measured size and speed,
  exact order parity with Android and desktop,
  and target builds are not yet measured (E-11);
  no source constraint failure was found.
- Incompatible license or terms:
  **pass**.
  ICU4X crates are Unicode-3.0;
  `utf16_iter` is Apache-2.0 OR MIT.
  Both are in the accepted lists of both apps' `about.toml`.
  Evidence record E-05 and E-06.
- Required source unavailable:
  **pass**.
  The tag source is present in the clone;
  the published 2.4.0 archive matches it;
  the 2.4.1 archive is also readable.
  Evidence records E-05 and E-06.
- High-trust code proprietary or uninspectable:
  **not applicable** for proprietary high-trust code;
  the consumed library is inspectable Rust and runs no credential,
  network or privileged operation.
  Evidence record E-06.
- Native,
  Wasm or prebuilt provenance cannot be mapped to source:
  **pass with generated-code notes**.
  No native,
  Wasm or prebuilt artifact exists in the consumed path;
  generated Rust data is committed in source and mapped to CLDR and Unicode tags;
  source has `unsafe` blocks that were read and recorded.
  Evidence records E-04 and E-06.
- Build provenance is unknown:
  **pass by source**.
  `icu_collator` has no build script;
  four ICU4X data crates have a build script that only reads `ICU4X_DATA_DIR` and emits cfg directives;
  no C compiler,
  system ICU or download is required by the consumed tree.
  A target build is not yet run.
  Evidence records E-04 and E-11.
- Security boundary required by use cannot be established:
  **not applicable**;
  the consumed API compares strings and slices without network,
  filesystem,
  process or credential access.
  Ill-formed UTF inputs are documented as replacement-character comparisons.
  Evidence record E-06.
- Reproducible validation has no inspectable path:
  **pass without a run**.
  Upstream test commands,
  feature matrix and CI jobs are inspectable;
  the execution manifest is written and not run.
  Evidence records E-07 and E-11.
- Required platform or browser unsupported:
  **pass by source,
  unverified by run**.
  `icu_collator` is `no_std` capable with no target-specific cfg;
  upstream CI tests Linux,
  macOS and Windows and builds Android and macOS artifacts;
  the repository's exact Windows GNU and Android minSdk 26 targets were not built.
  Evidence records E-04 and E-07.

## Targeted source evidence

### E-01 Collation algorithm, CLDR data, strength and normalization

- Candidate and exact version:
  ICU4X `icu_collator` 2.4.0 at tag `icu@2.4.0`,
  commit `031d9e89f6a3fd26a14491e090729d46094328fd`.
- Claim and decision relevance:
  `icu_collator` implements the Unicode Collation Algorithm (UCA)
  with CLDR root data generated from CLDR 49.0.0 and Unicode 18.0.0,
  exposes primary strength,
  and always normalizes to NFD internally without a decomposition toggle.
  This settles the subject's UCA,
  CLDR root,
  CLDR and Unicode versions,
  primary strength and canonical-decomposition questions.
- Gate and status:
  targeted source evidence for the hard constraints and category fit;
  outcome **confirmed by source**.
- Primary URL,
  document section and access date:
  [`https://github.com/unicode-org/icu4x`][icu4x],
  tag `icu@2.4.0`,
  files under `components/collator`,
  `provider/data/collator`,
  accessed 2026-12-20.
- Corroboration and counterevidence:
  conformance tests run the CLDR root collation test files
  (`UCA Version: 18.0.0`,
  `UCD Version: 18.0.0`);
  the provider data manifest records CLDR 49.0.0 and Unicode 18.0.0.
  Android's current `Collator.getInstance(Locale.ROOT)` uses the platform ICU version,
  which was not inspected here;
  equal order output between the two is not established by source.
  ICU4X always normalizes to NFD,
  while Android requests `Collator.CANONICAL_DECOMPOSITION` explicitly.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  clone path and revision are in "Shared evidence fields".
  - `provider/data/collator/Cargo.toml:20-23`:
    records `cldr = { tagged = "49.0.0" }` and `unicode = { tagged = "18.0.0" }`.
  - `provider/data/collator/src/lib.rs:5-8`:
    the data crate doc states the same CLDR and Unicode versions.
  - `components/collator/tests/data/CollationTest_CLDR_NON_IGNORABLE_SHORT.txt:1-9`:
    header names UCA version 18.0.0 and UCD version 18.0.0.
  - `components/collator/tests/tests.rs:1755-1765`:
    `test_conformance_shifted` loads the CLDR shifted root test file with default preferences and quaternary strength.
  - `components/collator/tests/tests.rs:1798-1808`:
    `test_conformance_non_ignorable` loads the CLDR non-ignorable file with default preferences.
  - `components/collator/src/options.rs:18-31`:
    documents primary base-letter behavior and root collation examples.
  - `components/collator/src/options.rs:80-85`:
    primary strength example compares `E` and `é` equal.
  - `components/collator/src/options.rs:333-334`:
    says normalization is always enabled and cannot be turned off.
  - `components/collator/src/options.rs:360-369`:
    `CollatorOptions` has strength,
    alternate handling,
    max variable and case level fields only.
  - `components/collator/src/docs.rs:71-75`:
    design notes say ICU4X always omits canonical closure and normalizes to NFD on the fly,
    and normalization cannot be turned off.
  - `components/collator/src/comparison.rs:861-879`:
    `tailoring_or_root` returns a locale tailoring or the root data.
  Excerpts:
```text
# icu4x provider/data/collator/Cargo.toml:20-23
[package.metadata.sources]
cldr = { tagged = "49.0.0" }
unicode = { tagged = "18.0.0" }
segmenter_lstm = { tagged = "v0.1.0" }
```
```text
# icu4x components/collator/tests/data/CollationTest_CLDR_NON_IGNORABLE_SHORT.txt:1-9
# CollationTest_CLDR_NON_IGNORABLE_SHORT.txt
# Date: 2026-08-26, 22:37:56 GMT
# © 2026 Unicode®, Inc.
# Unicode and the Unicode Logo are registered trademarks of Unicode, Inc. in the U.S. and other countries.
# For terms of use and license, see https://www.unicode.org/terms_of_use.html
# UCA Version: 18.0.0
# UCD Version: 18.0.0
# For a description of the format and usage, see
# http://www.unicode.org/reports/tr35/tr35-collation.html#Root_Data_Files
```
```text
# icu4x components/collator/src/options.rs:80-85
    /// let mut options = CollatorOptions::default();
    /// options.strength = Some(Strength::Primary);
    /// let collator = Collator::try_new(Default::default(), options).unwrap();
    /// assert_eq!(collator.compare("E", "é"), core::cmp::Ordering::Equal);
    /// ```
    Primary = 0,
```
```text
# icu4x components/collator/src/options.rs:333-334
/// Normalization is always enabled and cannot be turned off. Therefore, there
/// is no option corresponding to BCP47 `kk`. `kk` is prohibited by ECMA-402.
```
```text
# icu4x components/collator/src/docs.rs:71-75
//! * The key design difference between ICU4C and ICU4X is that ICU4C puts the canonical
//!   closure in the data (larger data) to enable lookup directly by precomposed characters
//!   while ICU4X always omits the canonical closure and always normalizes to NFD on the fly.
//! * Compared to ICU4C, normalization cannot be turned off. There also isn't a separate
//!   "Fast Latin" mode.
```
- Command and environment:
  `rg -n`,
  `nl -ba` and `sed` source reads in the clone,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed for source reads;
  no candidate code executed.
- Score criterion,
  weight,
  rating,
  confidence,
  score effect and sensitivity range:
  not applicable;
  not scored.
- Outcome and reason:
  **confirmed by source**:
  root UCA collation over CLDR 49.0.0 and Unicode 18.0.0 data;
  primary strength is available;
  NFD normalization is always performed and cannot be disabled.
  Exact order equality with Android's current platform ICU is not established.

### E-02 Sort key and comparator cost

- Candidate and exact version:
  ICU4X `icu_collator` 2.4.0 at tag `icu@2.4.0`,
  commit `031d9e89f6a3fd26a14491e090729d46094328fd`.
- Claim and decision relevance:
  the crate offers both direct comparison and byte sort-key generation;
  keys at the same strength compare bytewise like collation;
  the sink trait is marked unstable and is publicly re-exported only with the `unstable` feature,
  while the methods themselves carry no unstable cfg;
  allocation behavior differs by sink and internal inline buffers.
  This settles whether the index can cache keys and what each path costs.
- Gate and status:
  targeted source evidence for the sort-key and allocation constraints;
  outcome **confirmed by source,
  with unstable API and allocation limits**.
- Primary URL,
  document section and access date:
  [`https://github.com/unicode-org/icu4x`][icu4x],
  tag `icu@2.4.0`,
  `components/collator/src/comparison.rs`,
  `components/collator/src/lib.rs`,
  `components/collator/src/elements.rs`,
  accessed 2026-12-20.
- Corroboration and counterevidence:
  the sort-key docs warn that key generation is expensive compared with
  comparison and that durable keys are invalidated by CLDR,
  Unicode or ICU4X updates;
  the integration conformance test checks both `compare` and written keys
  against expected order (`tests/tests.rs:41-68`).
  Methods are on `CollatorBorrowed`;
  `Collator` exposes `as_borrowed` and compiled-data `try_new` returns `CollatorBorrowed<'static>`.
  Whether a downstream crate can call the methods without enabling `unstable` was not compiled or tested this round.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  - `components/collator/src/lib.rs:359-364`:
    exports `Collator`,
    `CollatorBorrowed`,
    `CollatorPreferences`,
    and gates `CollationKeySink` behind `unstable`.
  - `components/collator/src/comparison.rs:784-788`:
    comparison and sort-key methods live in `impl<'a> CollatorBorrowed<'a>`.
  - `components/collator/src/comparison.rs:1711-1733`:
    sort-key docs,
    bytewise equivalence,
    expense warning and durability warning.
  - `components/collator/src/comparison.rs:1759-1787`:
    `write_sort_key_to`,
    `write_sort_key_utf8_to` and `write_sort_key_utf16_to`.
  - `components/collator/src/comparison.rs:2267-2280`:
    `CollationKeySink` trait docs mark it unstable with graduation issue 7178
    and `unstable` feature.
  - `components/collator/src/comparison.rs:2303-2370`:
    `Vec<u8>` and `VecDeque<u8>` append to heap storage;
    `SmallVec` appends to its storage;
    `[u8]` writes to the caller slice and returns `TooSmall` when short.
  - `components/collator/src/comparison.rs:2372-2375`:
    each sort-key level uses `SmallVec<[u8; 40]>`.
  - `components/collator/src/comparison.rs:932-933`:
    comparison uses two `SmallVec<[CollationElement; CE_BUFFER_SIZE]>`.
  - `components/collator/src/elements.rs:32-35` and `57`:
    comments state inline buffers spill to the heap when they grow;
    `CE_BUFFER_SIZE` is 8.
  - `components/collator/src/comparison.rs:647-659`:
    `compare` takes `&self` and returns `Ordering`;
    the identical-prefix path returns equal without the main algorithm.
  Excerpts:
```text
# icu4x components/collator/src/comparison.rs:1717-1728
    /// If two sort keys generated at the same strength are compared bytewise, the result is
    /// the same as a collation comparison of the original strings at that strength.
    ///
    /// For identical strength, the UTF-8 NFD normalization is appended for breaking ties.
    ///
    /// No terminating zero byte is written to the output, so the output is not a valid C
    /// string, but the caller may append a zero afterward if a C string is desired.
    ///
    /// ⚠️ Generating a sort key is expensive relative to comparison because to compare, the
    /// collator skips identical prefixes before doing more complex comparison.  Only use sort
    /// keys if you expect to compare them many times so as to amortize the cost of generating
    /// them.  Measurement of this performance trade-off would be a good idea.
```
```text
# icu4x components/collator/src/comparison.rs:2271-2280
/// <div class="stab unstable">
/// 🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
/// including in SemVer minor releases. Do not implement or call methods on this trait
/// unless you are prepared for things to occasionally break.
///
/// Graduation tracking issue: [issue #7178](https://github.com/unicode-org/icu4x/issues/7178).
/// </div>
///
/// ✨ *Enabled with the `unstable` Cargo feature.*
pub trait CollationKeySink {
```
```text
# icu4x components/collator/src/lib.rs:359-364
pub use comparison::Collator;
pub use comparison::CollatorBorrowed;
pub use comparison::CollatorPreferences;

#[cfg(feature = "unstable")]
pub use comparison::CollationKeySink;
```
```text
# icu4x components/collator/src/comparison.rs:2348-2370
impl CollationKeySink for [u8] {
    type Error = TooSmall;
    type State = usize;
    type Output = usize;

    fn write(&mut self, offset: &mut Self::State, buf: &[u8]) -> Result<(), Self::Error> {
        if *offset + buf.len() <= self.len() {
            // just checked bounds
            #[expect(clippy::indexing_slicing)]
            self[*offset..*offset + buf.len()].copy_from_slice(buf);
        }
        *offset += buf.len();
        Ok(())
    }

    fn finish(&mut self, offset: Self::State) -> Result<Self::Output, Self::Error> {
        if offset <= self.len() {
            Ok(offset)
        } else {
            Err(TooSmall::new(offset))
        }
    }
}
```
```text
# icu4x components/collator/src/comparison.rs:2372-2375
#[derive(Default)]
struct SortKeyLevel {
    buf: SmallVec<[u8; 40]>,
}
```
```text
# icu4x components/collator/src/elements.rs:32-35
// Start `SmallVec` size constants.
//
// These are the on-stack buffer sizes. If the buffers need
// to grow larger, they are spilled to the heap.
```
- Command and environment:
  `rg -n`,
  `nl -ba` and `sed` source reads in the clone,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed for source reads;
  no candidate code executed.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  **sort keys exist and are byte-comparable at the same strength**;
  key writing is documented as expensive relative to comparison;
  allocations occur for `Vec` and `VecDeque` sinks and when inline `SmallVec` buffers exceed capacity,
  while a caller slice sink avoids sink allocation;
  the public sink trait is unstable and gated in the re-export;
  durable keys require invalidation on data or code updates.

### E-03 Concurrent sharing of one collator value

- Candidate and exact version:
  ICU4X `icu_collator` 2.4.0 at tag `icu@2.4.0`,
  commit `031d9e89f6a3fd26a14491e090729d46094328fd`.
- Claim and decision relevance:
  compiled-data construction returns `CollatorBorrowed<'static>`,
  which holds only shared references to immutable data and a `u32` option bitfield,
  and comparison methods take `&self`.
  Owned `Collator` holds `DataPayload` values,
  whose docs say default payload storage is neither `Sync` nor `Send`
  unless `icu_provider/sync` is enabled.
  This settles whether the Search index can share one collator across threads.
- Gate and status:
  targeted source evidence for concurrency;
  outcome **borrowed value is shareable by source types;
  owned value needs the provider `sync` feature or a borrowed value**.
- Primary URL,
  document section and access date:
  [`https://github.com/unicode-org/icu4x`][icu4x],
  tag `icu@2.4.0`,
  `components/collator/src/comparison.rs`,
  `provider/core/src/response.rs`,
  `provider/core/Cargo.toml`,
  `utils/zerovec/src/zerovec/mod.rs`,
  accessed 2026-12-20.
- Corroboration and counterevidence:
  Android's current source comments say Java collators are not safe to share between threads,
  and desktop source builds a key function without a collator object.
  ICU4X's borrowed value uses immutable references;
  `DataPayload` is the owned path and carries the non-concurrent `Rc` default.
  No compile or thread test was run to assert the auto-traits.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  - `components/collator/src/comparison.rs:545-555`:
    `Collator` fields are `DataPayload` values.
  - `components/collator/src/comparison.rs:559-580`:
    `as_borrowed` returns shared references;
    compiled-data `try_new` returns `CollatorBorrowed<'static>`.
  - `components/collator/src/comparison.rs:666-675`:
    `CollatorBorrowed` fields are shared references plus options.
  - `components/collator/src/comparison.rs:647-651`:
    comparison takes `&self`.
  - `provider/core/src/response.rs:18-23`:
    payload reference counting is `Rc` without `sync` and `Arc` with `sync`.
  - `provider/core/src/response.rs:69-72`:
    docs say default payload is neither `Sync` nor `Send`
    and the `sync` feature enables them.
  - `provider/core/src/response.rs:154-157`:
    payload storage is a yoke or a static reference variant.
  - `provider/core/Cargo.toml:57-62`:
    lists `sync = []`.
  - `utils/zerovec/src/zerovec/mod.rs:104-109`:
    `ZeroVec` implements `Send` and `Sync` under element bounds.
  Excerpts:
```text
# icu4x components/collator/src/comparison.rs:573-580
    /// Creates `CollatorBorrowed` for the given locale and options from compiled data.
    #[cfg(feature = "compiled_data")]
    pub fn try_new(
        prefs: CollatorPreferences,
        options: CollatorOptions,
    ) -> Result<CollatorBorrowed<'static>, DataError> {
        CollatorBorrowed::try_new(prefs, options)
    }
```
```text
# icu4x components/collator/src/comparison.rs:666-676
pub struct CollatorBorrowed<'a> {
    special_primaries: &'a CollationSpecialPrimaries<'a>,
    root: &'a CollationData<'a>,
    tailoring: Option<&'a CollationData<'a>>,
    jamo: &'a CollationJamo<'a>,
    diacritics: &'a CollationDiacritics<'a>,
    options: CollatorOptionsBitField,
    reordering: Option<&'a CollationReordering<'a>>,
    decompositions: &'a DecompositionData<'a>,
    tables: &'a DecompositionTables<'a>,
}
```
```text
# icu4x provider/core/src/response.rs:69-72
/// # Cargo feature: `sync`
///
/// By default, the payload uses non-concurrent reference counting internally, and hence is neither
/// [`Sync`] nor [`Send`]; if these traits are required, the `sync` Cargo feature can be enabled.
```
```text
# icu4x provider/core/src/response.rs:18-23
#[cfg(feature = "alloc")]
#[cfg(not(feature = "sync"))]
use alloc::rc::Rc as SelectedRc;
#[cfg(feature = "alloc")]
#[cfg(feature = "sync")]
use alloc::sync::Arc as SelectedRc;
```
- Command and environment:
  `rg -n`,
  `nl -ba` and `sed` source reads in the clone,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed for source reads;
  no candidate code executed.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  **by source types**,
  `CollatorBorrowed<'static>` is an immutable referenced value whose comparison methods take `&self`,
  so one value can be shared by references across threads if the referent data is `Sync`,
  which the source's `ZeroVec` and immutable data structures support.
  Owned `Collator` wraps non-concurrent `DataPayload` by default,
  so sharing it across threads requires `icu_provider/sync` or keeping the borrowed value.
  A compile-time auto-trait assertion and threaded test remain unrun.

### E-04 Compiled data, build requirements, size and target reach

- Candidate and exact version:
  ICU4X `icu_collator` 2.4.0 and `icu_collator_data` 2.4.0 at tag `icu@2.4.0`,
  commit `031d9e89f6a3fd26a14491e090729d46094328fd`.
- Claim and decision relevance:
  default `compiled_data` compiles generated Rust data modules into the binary;
  runtime needs no data file and no system ICU;
  the collator crate has no build script;
  data crates' build scripts only inspect an optional environment variable;
  the source states a small-modular design goal but gives no compiled size;
  source layout is portable `no_std` Rust.
  This settles data delivery,
  build-time needs and source target reach.
- Gate and status:
  targeted source evidence for data delivery,
  build provenance and platform reach;
  outcome **compiled-in data,
  no system dependency or download**;
  binary size and target builds are unmeasured.
- Primary URL,
  document section and access date:
  [`https://github.com/unicode-org/icu4x`][icu4x],
  tag `icu@2.4.0`,
  `components/collator`,
  `provider/data/collator`,
  `provider/data/normalizer`,
  `provider/data/properties`,
  `provider/data/locale_fallback`,
  accessed 2026-12-20.
- Corroboration and counterevidence:
  the feature graph in `components/collator/Cargo.toml:54-60` shows `default = ["compiled_data"]`;
  `provider/data/collator/src/lib.rs:14-17` includes data from `../data/mod.rs` or `ICU4X_DATA_DIR`;
  the generated data directory is committed source.
  Four data crate build scripts are byte-identical env-only scripts;
  no `build.rs` exists under `components/collator`.
  Source data sizes were measured with `du -sb` and `wc -c`:
  collator data directory 3,253,710 bytes
  (tailoring file 2,769,233 bytes);
  normalizer data 416,927 bytes;
  properties data 1,617,478 bytes;
  locale fallback data 18,802 bytes.
  These are source-file byte sizes,
  not linked binary or runtime memory sizes.
  Upstream `build-test.yml` tests on Ubuntu,
  macOS and Windows;
  `artifacts-build.yml` has Android and Apple/Windows artifact jobs,
  while repository targets `x86_64-pc-windows-gnu`,
  `aarch64-linux-android` and `x86_64-linux-android` at minSdk 26 are not a CI build in the inspected workflow.
  The repository pins Rust `nightly-2026-12-20` and lists both Android targets
  (`chromapm.lock.json:475-507`);
  ICU4X declares MSRV 1.88 and edition 2024.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  - `components/collator/Cargo.toml:54-60` features and defaults.
  - `components/collator/src/provider.rs:52-67` baked provider wiring.
  - `provider/data/collator/src/lib.rs:10-17` no_std generated data include.
  - `provider/data/collator/build.rs:5-11` env-only build script.
  - `provider/data/normalizer/build.rs:5-11`,
    `provider/data/properties/build.rs:5-11` and
    `provider/data/locale_fallback/build.rs:5-11` are the same env-only form.
  - `components/collator/src/comparison.rs:685-700` loads baked singletons
    and locale-specific data.
  - `components/collator/src/lib.rs:9-19` no_std and lint attributes.
  - `Cargo.toml:110-117` workspace version,
    MSRV,
    edition and license.
  - `README.md:23-28` design goals include "Small and modular code".
  - `provider/data/collator/data/mod.rs:1` generated file marker.
  Excerpts:
```text
# icu4x components/collator/Cargo.toml:54-55
[features]
default = ["compiled_data"]
```
```text
# icu4x components/collator/Cargo.toml:59-60
latin1 = []
unstable = []
```
```text
# icu4x provider/data/collator/src/lib.rs:10-17
#![no_std]
// The source is not readable and is massive as HTML.
#![doc(html_no_source)]

#[cfg(icu4x_custom_data)]
include!(concat!(core::env!("ICU4X_DATA_DIR"), "/mod.rs"));
#[cfg(not(icu4x_custom_data))]
include!("../data/mod.rs");
```
```text
# icu4x provider/data/collator/build.rs:5-11
fn main() {
    if std::env::var("ICU4X_DATA_DIR").is_ok() {
        println!("cargo:rustc-cfg=icu4x_custom_data");
    }
    println!("cargo:rerun-if-env-changed=ICU4X_DATA_DIR");
    println!("cargo:rustc-check-cfg=cfg(icu4c_enable_renaming)");
}
```
```text
# icu4x components/collator/src/comparison.rs:685-691
        let provider = &crate::provider::Baked;

        let decompositions = icu_normalizer::provider::Baked::SINGLETON_NORMALIZER_NFD_DATA_V1;
        let tables = icu_normalizer::provider::Baked::SINGLETON_NORMALIZER_NFD_TABLES_V1;
        let root = crate::provider::Baked::SINGLETON_COLLATION_ROOT_V1;
        let jamo = crate::provider::Baked::SINGLETON_COLLATION_JAMO_V1;
        let special_primaries = crate::provider::Baked::SINGLETON_COLLATION_SPECIAL_PRIMARIES_V1;
```
```text
# icu4x components/collator/src/lib.rs:9-10
// https://github.com/unicode-org/icu4x/blob/main/documents/process/boilerplate.md#library-annotations
#![cfg_attr(not(any(test, doc)), no_std)]
```
```text
# icu4x README.md:23-28
The design goals of ICU4X are:

* Small and modular code
* Pluggable locale data
* Availability and ease of use in multiple programming languages
* Written by internationalization experts to encourage best practices
```
- Command and environment:
  `rg`,
  `du -sb`,
  `wc -c`,
  `nl -ba` and `sed` source reads in the clone,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed for source reads;
  no candidate code executed.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  **data is compiled in as generated Rust modules behind default `compiled_data`;
  no runtime file and no system ICU are used**;
  data build scripts only read `ICU4X_DATA_DIR`;
  no C compiler or download is required by the inspected tree;
  source states a small-modular design goal but no binary size;
  source data sizes are measured,
  while linked binary and runtime sizes remain unmeasured;
  no target-specific cfg exists in collator source,
  `no_std` is supported,
  and exact repository targets remain unbuilt.

### E-05 Dependency surface, licenses, added crates and 2.4.0 pairing

- Candidate and exact version:
  ICU4X `icu_collator` 2.4.0 at tag `icu@2.4.0`,
  commit `031d9e89f6a3fd26a14491e090729d46094328fd`.
- Claim and decision relevance:
  this records the direct and transitive dependency surface,
  what each app's lock already holds,
  what new crates each app would add,
  their licenses,
  and which release pairs with the locked ICU4X 2.4.0 crates.
- Gate and status:
  targeted source evidence for license,
  dependency surface and constraints;
  outcome **pass** with catalog tool check not run.
- Primary URL,
  document section and access date:
  [`https://github.com/unicode-org/icu4x`][icu4x],
  tag `icu@2.4.0`,
  `components/collator/Cargo.toml`,
  crates.io API records for the named crates,
  app locks and `about.toml` files,
  accessed 2026-12-20.
- Corroboration and counterevidence:
  both apps already lock ICU4X 2.4.0 crates.
  Desktop lock holds `icu_collections`,
  `icu_normalizer`,
  `icu_normalizer_data`,
  `icu_properties`,
  `icu_properties_data`,
  `icu_locale_core`,
  `icu_locale_fallback`,
  `icu_locale_fallback_data` and `icu_provider` at 2.4.0,
  plus `smallvec`,
  `utf8_iter`,
  `utf_types`,
  `zerovec`,
  `zerotrie`,
  `yoke`,
  `zerofrom`,
  `writeable`,
  `litemap`,
  `tinystr`,
  `potential_utf` and proc-macro crates.
  Android lock holds `icu_collections`,
  `icu_locale_core`,
  `icu_locale_fallback`,
  `icu_locale_fallback_data`,
  `icu_provider` and `icu_segmenter` at 2.4.0,
  plus those utility crates,
  but not `icu_normalizer`,
  `icu_normalizer_data`,
  `icu_properties` or `icu_properties_data`.
  Neither lock holds `icu_collator` or `icu_collator_data`;
  `rg '^name = "icu_collator"' --glob Cargo.lock package` finds none.
  Default-feature additions beyond existing locks:
  desktop adds `icu_collator` 2.4.0 (Unicode-3.0),
  `icu_collator_data` 2.4.0 (Unicode-3.0) and `utf16_iter`
  (Apache-2.0 OR MIT;
  crates.io 1.1.0 depends on `utf_types`,
  which both locks already hold).
  Android adds those three plus `icu_normalizer` 2.4.0 (Unicode-3.0),
  `icu_normalizer_data` 2.4.0 (Unicode-3.0) and `icu_properties` 2.4.0
  (Unicode-3.0).
  `icu_properties_data` is not activated by collator default features because
  the collator's `icu_properties` dependency uses default features off;
  it would join Android only if `icu_properties/compiled_data` is enabled,
  for example by a matching category map.
  Licenses accepted by both apps' `about.toml` include Unicode-3.0,
  Apache-2.0 and MIT.
  The repository catalog has only `icu_provider` and `icu_segmenter` entries among ICU4X crates,
  and no `icu_collator` entry;
  `rust-catalog.toml` sets `minimumReleaseAge = 1440`
  and `trustPolicy = "no-downgrade"`.
  crates.io reports 2.4.0 published 2026-10-22T08:56:53Z by `robertbastian`,
  and 2.4.1 published 2026-12-03T18:58:55Z by `Manishearth`.
  The repository catalog check was not run.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  - `components/collator/Cargo.toml:26-41` direct dependencies and optional data/provider crates.
  - `Cargo.toml:110-117` workspace version 2.4.0,
    MSRV 1.88,
    edition 2024,
    license Unicode-3.0.
  - `Cargo.toml:137-158` workspace ICU4X component ranges around 2.4.0.
  - `Cargo.toml:177-185` workspace data crate ranges around 2.4.0.
  - `LICENSE:1` and `41` Unicode License V3 with `SPDX-License-Identifier: Unicode-3.0`.
  - `provider/data/collator/Cargo.toml:10` license Unicode-3.0.
  - `package/music-player/desktop-app/about.toml:28-41` accepted licenses.
  - `package/music-player/android-app/rust/about.toml:16-28` accepted licenses.
  - `rust-catalog.toml:14-20` release age and trust policy.
  - `rust-catalog.toml:81-82` existing ICU4X catalog entries.
  - lock entries:
    `package/music-player/desktop-app/Cargo.lock:2394-2397`,
    `2465-2468`,
    `2525-2528` and `package/music-player/android-app/rust/Cargo.lock:260-263`,
    `308-311`.
  Excerpts:
```text
# icu4x components/collator/Cargo.toml:26-41
[dependencies]
icu_collections = { workspace = true }
icu_normalizer = { workspace = true, features = ["utf8_iter", "utf16_iter"] }
icu_locale_core = { workspace = true, features = ["alloc"] }
icu_properties = { workspace = true }
icu_provider = { workspace = true }
utf8_iter = { workspace = true }
utf16_iter = { workspace = true }
smallvec = { workspace = true, features = ["union", "const_generics", "const_new"] } # alloc
zerovec = { workspace = true }

databake = { workspace = true, optional = true, features = ["derive"] }
serde = { workspace = true, features = ["derive", "alloc"], optional = true }

icu_collator_data = { workspace = true, optional = true }
icu_locale_fallback = { workspace = true, optional = true }
```
```text
# icu4x Cargo.toml:110-117
[workspace.package]
version = "2.4.0"
rust-version = "1.88"
authors = ["The ICU4X Project Developers"]
edition = "2024"
repository = "https://github.com/unicode-org/icu4x"
homepage = "https://icu4x.unicode.org"
license = "Unicode-3.0"
```
```text
# icu4x LICENSE:41-41
SPDX-License-Identifier: Unicode-3.0
```
```text
# package/music-player/android-app/rust/about.toml:16-28
accepted = [
  "MIT",
  "Apache-2.0",
  "ISC",
  "BSD-2-Clause",
  "BSD-3-Clause",
  "Zlib",
  "Unicode-3.0",
  "BSL-1.0",
  "MPL-2.0",
  "CC0-1.0",
  "Unlicense",
]
```
- Command and environment:
  `rg`,
  `nl -ba`,
  `sed` and crates.io API reads,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed;
  no candidate code executed.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  **license and dependency surface pass**;
  exact pairing with the locked ICU4X 2.4.0 crates is `icu_collator` 2.4.0;
  `icu_collator` 2.4.1 is also published with the same `~2.4.0` and `2.4.0` dependency ranges but has no tag found;
  default-feature lock additions are three crates for desktop and six for Android,
  with `icu_properties_data` conditional on enabling its `compiled_data`.
  Catalog entries and trust-policy tool verification remain undone.

### E-06 License terms, source provenance and security boundary

- Candidate and exact version:
  ICU4X `icu_collator` 2.4.0 at tag `icu@2.4.0`,
  commit `031d9e89f6a3fd26a14491e090729d46094328fd`,
  plus published archive 2.4.0 and 2.4.1 records.
- Claim and decision relevance:
  this records license compatibility,
  source-to-artifact provenance,
  generated and native boundary status,
  and the security surface of the consumed library.
- Gate and status:
  targeted source evidence for license,
  provenance,
  native/generated boundary and security;
  outcome **pass** with unsafe and generated-code notes.
- Primary URL,
  document section and access date:
  [`https://github.com/unicode-org/icu4x`][icu4x],
  tag `icu@2.4.0`,
  `LICENSE`,
  `Cargo.toml`,
  `components/collator`,
  `provider/data/collator`,
  crates.io API records,
  accessed 2026-12-20.
- Corroboration and counterevidence:
  ICU4X's root license is Unicode License V3 (`Unicode-3.0`),
  which covers code and data;
  the license states portions may be adapted from ICU4C and ICU4J.
  The 2.4.0 registry archive checksum matches crates.io,
  its `.cargo_vcs_info.json` commit matches the tag,
  and source diff against the tag clone exited 0.
  The 2.4.1 archive checksum matches crates.io and records commit `3d5634b4091910082a0ef19ac96e47a65cb10a85`;
  no 2.4.1 tag was found.
  No prebuilt binary,
  Wasm module or native library exists in the consumed crate path;
  generated Rust data is committed source included by `include!`.
  The collator and data crates contain `unsafe` blocks:
  `options.rs:532` and `551`,
  `elements.rs:421`,
  `811`,
  `1788` and `1797`,
  `provider.rs:512`,
  and generated `ZeroVec::from_bytes_unchecked` calls in `.rs.data` files.
  No `#![forbid(unsafe_code)]` is present.
  The consumed API handles `&str`,
  `&[u8]` and `&[u16]`,
  maps ill-formed input to replacement characters per its docs,
  and does not open files,
  sockets or processes.
  `SECURITY.md` gives a private vulnerability reporting form and a 90-day disclosure request.
  No security report appeared in the sampled maintenance records.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  - `LICENSE:1`,
    `41` license title and SPDX identifier.
  - `components/collator/Cargo.toml:15` and `18` inherits workspace license
    and version.
  - `provider/data/collator/Cargo.toml:10` license Unicode-3.0.
  - `components/collator/src/lib.rs:5-7` notes ICU4C-derived algorithms and ICU license reference.
  - `components/collator/src/comparison.rs:802-805` and `815-818` ill-formed
    UTF-8 and UTF-16 replacement-character behavior.
  - `components/collator/src/options.rs:530-532` and `549-552` transmute safety comments and unsafe calls.
  - `components/collator/src/elements.rs:420-421`,
    `810-811`,
    `1786-1790` and `1795-1799` unsafe calls.
  - `components/collator/src/provider.rs:509-516` unsafe transmute.
  - `provider/data/collator/data/collation_tailoring_v1.rs.data:31` generated `from_bytes_unchecked` call.
  - `SECURITY.md:5-16` reporting and disclosure text.
  Excerpts:
```text
# icu4x LICENSE:1-1
UNICODE LICENSE V3
```
```text
# icu4x components/collator/src/comparison.rs:802-805
    compare!(
        /// Compare potentially ill-formed UTF-8 slices. Ill-formed input is compared
        /// as if errors had been replaced with REPLACEMENT CHARACTERs according
        /// to the WHATWG Encoding Standard.
```
```text
# icu4x components/collator/src/options.rs:530-532
        // Safety: Strength is repr(u8) and has discriminants between 0 and 7. The
        // above code ensures that, since the mask puts us `≤ 8`
        unsafe { core::mem::transmute::<u8, Strength>(bits as u8) }
```
```text
# icu4x SECURITY.md:1-3
# Security Policy

## Reporting a Vulnerability
```
```text
# icu4x SECURITY.md:16-16
We ask that you give us 90 days to work on a fix before public exposure.
```
- Command and environment:
  `sha256sum`,
  `diff -r`,
  `cat` of `.cargo_vcs_info.json`,
  `nl -ba` and `sed` source reads in the clone and scratch archive extracts,
  Linux x86-64 host without a container or VM,
  exit status 0 except intentional diff exit 1 for differing versions,
  elapsed not timed;
  no candidate code executed.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  **license terms and provenance pass**;
  source maps to both published archives and the tag commit;
  no native or prebuilt runtime artifact exists;
  generated Rust data boundary and unsafe blocks are recorded;
  security boundary is a plain string-library boundary with no credential,
  network or filesystem access in the consumed path.

### E-07 Tests, CI, fuzzing, mutation search and source quality

- Candidate and exact version:
  ICU4X `icu_collator` 2.4.0 at tag `icu@2.4.0`,
  commit `031d9e89f6a3fd26a14491e090729d46094328fd`.
- Claim and decision relevance:
  this records test depth,
  CI feature and platform coverage,
  fuzzing and mutation evidence,
  and source quality limits for the consumed crate.
- Gate and status:
  targeted source evidence for tests,
  CI and source quality;
  outcome **tests and CI present;
  no fuzz wiring found;
  no run performed**.
- Primary URL,
  document section and access date:
  [`https://github.com/unicode-org/icu4x`][icu4x],
  tag `icu@2.4.0`,
  `components/collator/src/comparison.rs`,
  `components/collator/tests/tests.rs`,
  `components/collator/fuzz`,
  `.github/workflows/build-test.yml`,
  `tools/make/tests.toml`,
  accessed 2026-12-20.
- Corroboration and counterevidence:
  collator tests include unit tests for sort keys in `comparison.rs`
  and integration tests for many locales,
  options,
  conformance and edge cases in `tests/tests.rs`;
  conformance tests read CLDR root data files.
  Upstream CI runs:
  MSRV 1.88 check and feature permutations;
  tests on Ubuntu,
  macOS and Windows;
  docs,
  GIGO profile,
  cargo tutorial,
  testdata,
  C/C++/JS/Dart/Kotlin,
  no-std,
  clippy,
  fmt,
  tidy,
  doc and semver jobs.
  A fuzz target exists at `components/collator/fuzz/fuzz_targets/compare_utf16.rs`,
  comparing ICU4X and ICU4C through `rust_icu` over selected locales,
  options and UTF-16 inputs,
  but no fuzz job or corpus was found in `.github`,
  `Makefile.toml` or `tools/make`.
  No mutation configuration was found.
  Source quality:
  `components/collator/src` has six files:
  `comparison.rs` 2796 lines,
  `elements.rs` 2445,
  `options.rs` 839,
  `provider.rs` 748,
  `lib.rs` 377,
  `docs.rs` 158;
  `tests/tests.rs` is 2232 lines.
  The crate denies panic,
  unwrap,
  expect and indexing-slicing lints in non-test builds,
  warns on missing docs,
  and uses `Result<_, DataError>` for constructors;
  it does not forbid unsafe and has the unsafe blocks listed in E-06.
  Generated data modules are marked `@generated` and contain byte arrays.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  - `components/collator/src/comparison.rs:2537-2575` unit tests and sort-key tests.
  - `components/collator/tests/tests.rs:1755-1808` conformance tests.
  - `components/collator/fuzz/fuzz_targets/compare_utf16.rs:23-37` locales.
  - `components/collator/fuzz/fuzz_targets/compare_utf16.rs:127-143` ICU4C comparison sets normalization on.
  - `components/collator/fuzz/fuzz_targets/compare_utf16.rs:150-192` fuzz target compares ICU4X against ICU4C.
  - `.github/workflows/build-test.yml:85-110` OS matrix test job.
  - `.github/workflows/build-test.yml:188-217` testdata job on the same OS matrix.
  - `tools/make/tests.toml:46-65` test-all-features and test-docs commands.
  - `components/collator/src/lib.rs:10-19` no_std and deny lints.
  - `components/collator/data/mod.rs` absent;
    generated module marker is `provider/data/collator/data/mod.rs:1`.
  Excerpts:
```text
# icu4x components/collator/tests/tests.rs:1755-1765
#[test]
fn test_conformance_shifted() {
    // Adapted from `UCAConformanceTest::TestTableShifted` of ucaconf.cpp in ICU4C.
    let bugs = [];
    let dict = include_bytes!("data/CollationTest_CLDR_SHIFTED_SHORT.txt");

    let mut options = CollatorOptions::default();
    options.strength = Some(Strength::Quaternary);
    options.alternate_handling = Some(AlternateHandling::Shifted);

    let collator = Collator::try_new(Default::default(), options).unwrap();
```
```text
# icu4x components/collator/fuzz/fuzz_targets/compare_utf16.rs:23-37
const LOCALES: &[&str] = &[
    "und",
    "bn",
    "es",
    "fi",
    "ja",
    "ko",
    "lt",
    "sv",
    "th",
    "tr",
    "zh-u-co-pinyin",
    "zh-u-co-stroke",
    "zh-u-co-zhuyin",
];
```
```text
# icu4x components/collator/fuzz/fuzz_targets/compare_utf16.rs:189-192
    assert_eq!(
        compare_icu4x(locale_str, options, left, right),
        compare_icu4c(locale_str, options, left, right)
    );
```
```text
# icu4x .github/workflows/build-test.yml:85-91
  # ci-job-test
  test:
    strategy:
      fail-fast: false
      matrix:
        os: [ ubuntu-latest, macos-latest, windows-latest ]
    runs-on: ${{ matrix.os }}
```
```text
# icu4x tools/make/tests.toml:46-53
[tasks.test-all-features]
description = "Run all Rust tests with all features and targets"
category = "ICU4X Development"
# This might be required if Windows runs out of disk again
# env = { RUSTFLAGS = "-Cdebuginfo=none -Cdebug-assertions=true", condition = { platforms = ["windows"] } }
dependencies = ["setup-test-rustflags"]
command = "cargo"
args = ["test", "--all-features", "--all-targets", "--no-fail-fast"]
```
```text
# icu4x components/collator/src/lib.rs:11-19
#![cfg_attr(
    not(test),
    deny(
        clippy::indexing_slicing,
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
    )
)]
```
- Command and environment:
  `rg`,
  `wc -l`,
  `nl -ba` and `sed` source reads in the clone,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed;
  no candidate code or fuzz target executed.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  **tests and CI are substantial by source**,
  including conformance and option coverage;
  a fuzz target exists but no CI wiring or corpus was found;
  no mutation configuration was found;
  source has strict lint denies and some unsafe blocks;
  no test or fuzz run occurred in this round.

### E-08 Maintenance sample, releases and issue handling

- Candidate and exact version:
  ICU4X repository at tag `icu@2.4.0`,
  commit `031d9e89f6a3fd26a14491e090729d46094328fd`,
  accessed 2026-12-20.
- Claim and decision relevance:
  this records maintenance activity,
  release cadence,
  issue responsiveness and concentration for the project that owns `icu_collator`.
- Gate and status:
  maintenance evidence;
  outcome **active maintenance with responsive maintainers in the sample**;
  no abandonment signal.
- Primary URL,
  document section and access date:
  GitHub REST core API for [`unicode-org/icu4x`][icu4x],
  issue and pull request records listed here,
  crates.io API release records,
  accessed 2026-12-20.
- Corroboration and counterevidence:
  the first 100 issues sorted by most recent update since 2025-12-20 contained 33 non-pull-request issues,
  more than 20,
  so the 10 most recently updated issues were sampled.
  Sampled issues were 8968,
  9008,
  8972,
  9009,
  8881,
  8793,
  8159,
  8970,
  8991 and 8935:
  four closed and six open;
  eight authored by members or collaborators and two by non-members.
  Across them 21 of 27 comments were by maintainers;
  every open issue had maintainer comments,
  and both non-member-authored issues received maintainer responses.
  No stale unanswered bug appeared in this sample.
  Issue 8935 reported an empty-map divide-by-zero panic fixed by pull request 8985;
  the maintainer answered that release is expected with ICU4X 2.5
  and gave no date.
  The 10 most recently updated pull requests were sampled:
  all 10 authors had member association;
  three merged pulls (8973,
  9011 and 8990) had maintainer approving reviews,
  with merge latencies 81.56 hours,
  0.72 hours and 22.75 hours;
  the remaining open or closed-unmerged pulls were 8298,
  9004,
  9003,
  9005,
  9012,
  8853 and 8845.
  No unreviewed external fix appeared in this top-10 sample;
  the sample cannot show the whole tracker.
  Maintainer concentration is high in the sample:
  all pull authors are maintainers,
  mainly `sffc`,
  `Manishearth` and `younies`.
  Published releases:
  GitHub release `icu@2.4.0` on 2026-10-22;
  crates.io `icu_collator` 2.4.0 on 2026-10-22 and 2.4.1 on 2026-12-03;
  pull request 8990 merged 2026-12-19 updates changelog entries for 2.4.1 patch releases of several crates.
  The changelog's ICU4X 2.4 section records Unicode 18 and CLDR 49 updates
  and two collator fixes,
  including an incompatible sort-key output change for trailing `NO_CE`.
  A private security reporting policy exists in `SECURITY.md`;
  no security report appeared in the sample.
- Clone path,
  revision and source ranges:
  release and changelog source:
  `CHANGELOG.md:3-16` records ICU4X 2.4 changes and Unicode 18 and CLDR 49.
  Security policy:
  `SECURITY.md:1-25`.
  GitHub issue and pull request records:
  `https://github.com/unicode-org/icu4x/issues/8935`,
  `https://github.com/unicode-org/icu4x/issues/8793`,
  `https://github.com/unicode-org/icu4x/issues/8970`,
  `https://github.com/unicode-org/icu4x/pull/8973`,
  `https://github.com/unicode-org/icu4x/pull/9011`,
  `https://github.com/unicode-org/icu4x/pull/8990`.
  The full sampled response records are kept with this round's measurements in its `keep/` folder.
- Excerpts:
```text
# icu4x CHANGELOG.md:3-13
## icu4x 2.4

- Components
  - General
    - Updated to Unicode 18
    - Updated to CLDR 49
    - Updated to TZDB 2026e
  - `icu_codepointtrie_builder`
    - Retired (unicode-org#8540)
  - `icu_collator`
    - Retain trie value for Hangul syllables in `push_decomposed_starter` (unicode-org#8484)
```
- Command and environment:
  `gh api` GET requests for repository issues,
  pull requests,
  reviews and comments;
  crates.io API GET requests;
  Python JSON parsing on the Linux x86-64 host,
  exit status 0,
  elapsed not timed;
  no candidate code executed;
  no GitHub write.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  **active project with releases and responsive maintainers in the sample**;
  maintainer concentration is high;
  one collator-behavior fix is in the 2.4 line and a 2.4.1 patch exists;
  no abandonment or security report appeared in the sample.

### E-09 `icu_normalizer` and properties for matching decomposition

- Candidate and exact version:
  ICU4X `icu_normalizer` 2.4.0 and `icu_properties` 2.4.0 from the same tag `icu@2.4.0`,
  commit `031d9e89f6a3fd26a14491e090729d46094328fd`.
- Claim and decision relevance:
  this records what the source says about whether the already available
  ICU4X normalizer and properties could perform the matcher's NFKD step,
  canonical decomposition and `Mn` mark filtering,
  so matching and ordering could read one family of Unicode tables.
  No decision is made.
- Gate and status:
  targeted source evidence for the normalizer question;
  outcome **source provides NFD and NFKD and `Mn` category data;
  lock claim for both apps is wrong for Android**.
- Primary URL,
  document section and access date:
  [`https://github.com/unicode-org/icu4x`][icu4x],
  tag `icu@2.4.0`,
  `components/normalizer/src/lib.rs`,
  `components/normalizer/src/properties.rs`,
  `components/properties/src/enum_values.rs`,
  `components/properties/src/code_point_map.rs`,
  desktop and Android matching sources,
  accessed 2026-12-20.
- Corroboration and counterevidence:
  `icu_normalizer` documents NFC,
  NFD,
  NFKC and NFKD support,
  with `DecomposingNormalizerBorrowed::new_nfd` and `new_nfkd` constructors
  and `normalize` methods returning `Cow<str>`.
  Its data crate records CLDR 49.0.0 and Unicode 18.0.0,
  the same versions as the collator data.
  `CanonicalCombiningClassMap` exposes canonical combining class,
  not the general category `Mn`.
  `icu_properties` exposes `GeneralCategory::NonspacingMark` and alias `Mn`,
  and `CodePointMapData::<GeneralCategory>::new().get(char)` returns a category.
  The desktop matcher currently does per-character NFKD with `unicode-normalization`,
  removes `is_non_spacing_mark` from a custom Unicode 16 `Mn` table,
  and lowercases each piece;
  desktop folder-rail collation does lowercase,
  NFD and `unicode_normalization::char::is_combining_mark`,
  which covers all `M` categories.
  Android `SearchMatcher.kt` uses Java `Normalizer.normalize` NFKD,
  removes `Character.NON_SPACING_MARK`,
  and lowercases;
  its rail collator uses platform `java.text.Collator`.
  The locks show `icu_normalizer` and `icu_properties` at 2.4.0 in desktop only;
  Android lock has neither,
  nor `icu_normalizer_data` or `icu_properties_data`.
  The normalizer crate itself does not provide the drop-marks and lowercase pipeline,
  only the decomposition and combining-class map;
  the properties crate supplies the general-category map when its `compiled_data` feature is enabled.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  - `components/normalizer/src/lib.rs:25-29` four normalization forms and input kinds.
  - `components/normalizer/src/lib.rs:54-56` NFD example.
  - `components/normalizer/src/lib.rs:1500-1509` `normalize` returns `Cow`.
  - `components/normalizer/src/lib.rs:1685-1704` NFD constructor using compiled data.
  - `components/normalizer/src/lib.rs:1712-1755` NFKD constructor using compiled data.
  - `components/normalizer/src/lib.rs:1824-1835` `normalize_iter`.
  - `components/normalizer/src/properties.rs:587-595` combining-class lookup returns `u8`.
  - `provider/data/normalizer/src/lib.rs:7-8` data versions.
  - `provider/data/properties/src/lib.rs:7-8` data versions.
  - `components/properties/src/enum_values.rs:2120-2129` and `2160-2162` GeneralCategory variants and `Mn`,
    `Me`,
    `Mc` aliases.
  - `components/properties/src/code_point_map.rs:174-181` category map lookup.
  - `package/music-player/desktop-app/src/search_matcher.rs:188-196` NFKD,
    `is_non_spacing_mark`,
    lowercase.
  - `package/music-player/desktop-app/src/non_spacing_mark.rs:1-19` custom `Mn` table from Unicode 16.
  - `package/music-player/desktop-app/src/folder_rail.rs:221-230` lowercase,
    NFD,
    `is_combining_mark`.
  - `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchMatcher.kt:163-169`
    NFKD,
    non-spacing mark removal,
    lowercase.
  - Android lock has no `icu_normalizer` or `icu_properties` entries;
    desktop lock has both at 2.4.0.
  Excerpts:
```text
# icu4x components/normalizer/src/lib.rs:26-26
//! Normalization Forms](https://www.unicode.org/reports/tr15/): NFC, NFD, NFKC, and NFKD.
```
```text
# icu4x components/normalizer/src/lib.rs:1685-1700
    pub const fn new_nfd() -> Self {
        const _: () = assert!(
            provider::Baked::SINGLETON_NORMALIZER_NFD_TABLES_V1
                .scalars16
                .const_len()
                + provider::Baked::SINGLETON_NORMALIZER_NFD_TABLES_V1
                    .scalars24
                    .const_len()
                <= 0xFFF,
            "future extension"
        );

        DecomposingNormalizerBorrowed {
            decompositions: provider::Baked::SINGLETON_NORMALIZER_NFD_DATA_V1,
            tables: provider::Baked::SINGLETON_NORMALIZER_NFD_TABLES_V1,
            supplementary_tables: None,
```
```text
# icu4x components/normalizer/src/lib.rs:1712-1716
    pub const fn new_nfkd() -> Self {
        const _: () = assert!(
            provider::Baked::SINGLETON_NORMALIZER_NFD_TABLES_V1
                .scalars16
                .const_len()
```
```text
# icu4x components/properties/src/enum_values.rs:2127-2129
    NonspacingMark = 6,
    EnclosingMark = 7,
    SpacingMark = 8,
```
```text
# icu4x components/properties/src/enum_values.rs:2160-2162
    pub const Mn: Self = Self::NonspacingMark;
    pub const Me: Self = Self::EnclosingMark;
    pub const Mc: Self = Self::SpacingMark;
```
```text
# package/music-player/desktop-app/src/search_matcher.rs:188-197
fn normalize_character(character: char) -> String {
    let single: String = character.to_string();
    let mut normalized: String = String::new();
    for part in single.nfkd() {
        if !is_non_spacing_mark(part) {
            normalized.extend(part.to_lowercase());
        }
    }
    return normalized;
}
```
- Command and environment:
  `rg`,
  `nl -ba` and `sed` source reads in the clone and worktree,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed;
  no candidate code executed.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  **source supports NFD and NFKD decomposition with `icu_normalizer`,
  and `GeneralCategory::NonspacingMark` with `icu_properties`**;
  neither crate supplies the whole existing normalization pipeline by itself;
  the matching decision is left open.
  The brief's statement that `icu_normalizer` is locked in both apps is contradicted by the Android lock,
  which has no `icu_normalizer` or `icu_properties` entry.

### E-10 Incumbent collation sources read

- Candidate and exact version:
  repository sources on branch `docs/audit-vet-icu4x-collator-for-the-shared-search-tie-order`
  after merging `origin/main` at commit `afd21e40152aa5be562c6d52cc5218858432f249`.
- Claim and decision relevance:
  this records the current Android and desktop tie-order implementations
  against which a shared collator's output must be measured later.
- Gate and status:
  replacement parity context;
  outcome **recorded,
  equality unmeasured**.
- Primary URL,
  document section and access date:
  repository paths
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FolderRail.kt`,
  `.../SearchIndexRank.kt`,
  `package/music-player/desktop-app/src/folder_rail.rs`,
  `package/music-player/desktop-app/src/search_index_rank.rs`,
  accessed 2026-12-20.
- Corroboration and counterevidence:
  Android `railCollator()` gets `Collator.getInstance(Locale.ROOT)`,
  sets `PRIMARY` strength and `CANONICAL_DECOMPOSITION`,
  and comments that collators are not thread-safe;
  `collationKeyOf` caches one `CollationKey` per candidate.
  Desktop `collation_key` lowercases,
  iterates NFD,
  drops `unicode_normalization::char::is_combining_mark` marks,
  and returns a `String`;
  `ordering_key` short-circuits ASCII to lowercase;
  `search_index_rank.rs` computes keys only for candidates that survive the integer cut.
  These differ from each other in scope of mark removal and in locale tailoring,
  before any ICU4X comparison.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  - `FolderRail.kt:255-270` `railCollator`.
  - `SearchIndexRank.kt:202-212` comparison and cached key.
  - `SearchIndexRank.kt:313-314` per-selection collator comment.
  - `folder_rail.rs:206-230` desktop `collation_key`.
  - `search_index_rank.rs:133-144` desktop `ordering_key`.
  Excerpts:
```text
# package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FolderRail.kt:266-270
internal fun railCollator(): Collator =
    Collator.getInstance(Locale.ROOT).apply {
        strength = Collator.PRIMARY
        decomposition = Collator.CANONICAL_DECOMPOSITION
    }
```
```text
# package/music-player/desktop-app/src/folder_rail.rs:221-230
pub fn collation_key(text: &str) -> String {
    let lowered = text.to_lowercase();
    let mut stripped = String::new();
    for character in lowered.nfd() {
        if !is_combining_mark(character) {
            stripped.push(character);
        }
    }
    return stripped;
}
```
- Command and environment:
  `rg`,
  `nl -ba` and `sed` source reads in the worktree,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed;
  no candidate code executed.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  **incumbent sources recorded**;
  no order comparison or parity measurement was run.

## Readings in the brief checked against source

- "Pure Rust" and "ships its data as generated Rust modules behind a `compiled_data` feature":
  confirmed for the consumed build path.
  `icu_collator` has no build script or native dependency;
  generated Rust data crates are included behind default `compiled_data`;
  four data crates have env-only build scripts.
  The source does contain unsafe blocks and generated `unsafe` data calls,
  so "pure Rust" holds for build inputs and runtime linkage,
  not for absence of unsafe code.
- "Follows CLDR root collation,
  which is also what Android's ICU follows":
  ICU4X root data and conformance tests are CLDR 49.0.0 and Unicode 18.0.0;
  the Android platform's ICU version was not inspected,
  and equality of output with Android's current collator is unmeasured.
  Android explicitly requests canonical decomposition,
  while ICU4X always normalizes to NFD internally.
- "`icu_normalizer` already locked in both apps":
  rejected.
  `icu_normalizer` 2.4.0 is in `package/music-player/desktop-app/Cargo.lock:2465-2468`;
  the Android lock has no `icu_normalizer`,
  `icu_normalizer_data`,
  `icu_properties` or `icu_properties_data`.
  Both locks have `icu_provider` and `icu_collections` at 2.4.0.
- "Newest release tag" and pairing:
  the newest release tag found for the 2.4 line is `icu@2.4.0`,
  and the clone is at that tag as the brief asked.
  crates.io has `icu_collator` 2.4.1 published later without a matching tag;
  its dependency ranges still pair with locked 2.4.0 crates,
  and its archive differs in collator source and tests.
- "`icu_collator` is in no `Cargo.lock`":
  confirmed;
  `rg '^name = "icu_collator"' --glob Cargo.lock package` found none.
- "Android orders tied results with `Collator.getInstance(Locale.ROOT)` at
  PRIMARY strength with canonical decomposition and caches a key per name":
  confirmed in `FolderRail.kt:266-270` and `SearchIndexRank.kt:211-212`.
- "Desktop orders by lowercased NFD,
  combining marks dropped,
  then code point":
  confirmed in `folder_rail.rs:221-230` and `search_index_rank.rs:139-144`.
- "Shared index is Rust edition 2024 on the pinned toolchain":
  repository manifests declare edition 2024,
  `chromapm.lock.json:475-507` records `nightly-2026-12-20` and both Android targets,
  and ICU4X declares edition 2024 and MSRV 1.88.

## Execution manifest (not run)

This manifest is written for the next measurement or validation round.
Nothing in it was executed in this round.

- Candidate,
  pinned revision,
  checksums and clone origin:
  `icu_collator` 2.4.0 at tag `icu@2.4.0`,
  commit `031d9e89f6a3fd26a14491e090729d46094328fd`,
  origin [`https://github.com/unicode-org/icu4x`][icu4x],
  crate SHA-256 `24cb0205c419b2036da3f9082964905d6849b3f2130dd4a517940c45899a544b`,
  `icu_collator_data` 2.4.0 SHA-256 `183f47e821a327661c1ebe152f61d5b6c2000010d228cadbbf226e0e2b8c2634`.
  If the next round chooses 2.4.1 instead,
  its checksum is `fb9ddb9150d5c3ea1c74fd405798038b0a1700e1fef8cc75b0cdc37e97805b4b`
  and commit `3d5634b4091910082a0ef19ac96e47a65cb10a85`;
  the choice must be recorded before execution.
- Exact top-level commands planned:
  dependency fetch phase,
  with network allowed only here:
  `cargo fetch --locked` in the clone root.
  Offline validation phase,
  with network disabled:
  `cargo test --locked --offline --package icu_collator --all-features --all-targets --no-fail-fast`;
  `cargo test --locked --offline --package icu_collator --all-features --doc`;
  `cargo check --locked --offline --package icu_collator --no-default-features`;
  `cargo check --locked --offline --package icu_collator --target aarch64-linux-android`;
  `cargo check --locked --offline --package icu_collator --target x86_64-linux-android`;
  `cargo check --locked --offline --package icu_collator --target x86_64-pc-windows-gnu`;
  `cargo check --locked --offline --package icu_collator --target aarch64-apple-darwin`;
  `cargo check --locked --offline --package icu_collator --target x86_64-unknown-linux-gnu`.
  A separate throwaway consumer probe will be created and its source inspected
  before `cargo run --release --locked --offline --manifest-path <probe>/Cargo.toml`;
  it will measure linked size,
  key generation and comparison allocation or timing,
  and result order against representative Android and desktop tie cases at
  page size up to 500 and corpus scale up to one million names.
- Statically discovered commands the tree can reach:
  no package manager lifecycle scripts or shell scripts exist in `components/collator`;
  `icu_collator` has no build script;
  four data crates have env-only build scripts that invoke no process or network and only emit cargo cfg directives;
  cargo and rustc invoke the Rust compiler,
  linker,
  proc-macro crates in the dependency tree
  (`displaydoc`,
  `yoke-derive`,
  `zerofrom-derive`,
  `zerovec-derive` and their `syn`/`quote`/`proc-macro2` support),
  and test and benchmark binaries.
  Tests read committed text fixtures under `components/collator/tests/data`.
  The fuzz target is not in the default test or CI command;
  if selected,
  it needs `cargo-fuzz`,
  libFuzzer and system ICU via `rust_icu`,
  which requires a manifest update before execution.
  No native C build,
  system ICU,
  Wasm host function or downloaded binary is used by the consumed path.
- Files inspected to establish the tree:
  `components/collator/Cargo.toml`,
  `components/collator/src/{lib,comparison,elements,options,provider,docs}.rs`,
  `components/collator/tests/tests.rs`,
  `components/collator/tests/data/*.txt`,
  `components/collator/benches/bench.rs`,
  `components/collator/fuzz/fuzz_targets/compare_utf16.rs`,
  `provider/data/{collator,normalizer,properties,locale_fallback}/build.rs`,
  `provider/data/{collator,normalizer,properties,locale_fallback}/src/lib.rs`,
  `provider/core/src/response.rs`,
  `provider/core/Cargo.toml`,
  `components/normalizer/Cargo.toml`,
  `components/normalizer/src/lib.rs`,
  `components/properties/Cargo.toml`,
  `components/properties/src/*.rs`,
  workspace `Cargo.toml`,
  `Cargo.lock`,
  `.github/workflows/*.yml`,
  `Makefile.toml`,
  `tools/make/tests.toml`,
  `SECURITY.md`,
  `LICENSE`,
  published 2.4.0 and 2.4.1 `Cargo.toml`,
  `Cargo.lock` and `.cargo_vcs_info.json`.
- Expected reads,
  writes,
  subprocesses,
  network and outputs:
  reads are the clone,
  cargo registry cache,
  installed Rust toolchain,
  test fixtures and a disposable home;
  writes are the clone `target/` directory,
  cargo cache inside the disposable home or private volume,
  and the scratch probe output;
  subprocesses are cargo,
  rustc,
  rustdoc,
  test binaries,
  bench binaries if selected,
  and the probe binary.
  Network is limited to crates.io endpoints during `cargo fetch`
  (`index.crates.io` and `static.crates.io`) and disabled afterwards.
  Outputs are test logs,
  target build results,
  probe size and timing measurements,
  and order comparison logs under `keep/`.
- Container or VM image and digest:
  no container or VM is started in this round.
  The next round uses the repository's container base rule,
  CachyOS latest for the host CPU via `ARG CACHYOS_IMAGE`,
  and records the pulled image digest in its own log before execution.
  Until pulled,
  the digest is unknown and is not invented here.
  If a VM is needed for cross-target checks,
  it runs through `mvm` with its image and limits recorded first.
- Resource ceilings:
  container default isolation:
  2 GiB memory,
  2 CPUs,
  128 processes,
  block I/O weight 10,
  private scratch write volume,
  repository read-only;
  cgroup scope:
  `MemoryMax=2G`,
  `MemorySwapMax=2G`,
  `CPUQuota=200%`,
  `TasksMax=1024`,
  `IOWeight=1`,
  `RuntimeMaxSec=1800`;
  command wall-clock ceiling 1800 seconds per top-level command;
  scratch disk ceiling 4 GiB;
  no test retry loop.
- Credential,
  environment,
  home,
  network and repository policy:
  no ambient credentials;
  no provider API calls;
  `.env.local.json` is not read;
  environment excludes credential variables;
  disposable `HOME` and `XDG_RUNTIME_DIR`;
  repository and clone mounted read-only;
  no `sudo`,
  no host service manager and no firewall or AppArmor change;
  no write to the main checkout;
  network disabled after the fetch phase.
- Success,
  failure,
  cleanup and stop conditions:
  success means every listed command exits 0,
  expected suites and checks appear in output,
  each target check completes,
  and the probe writes its measured size,
  timing and order results to `keep/`.
  A nonzero exit,
  panic,
  test mismatch,
  missing target or undeclared file write stops the sequence immediately;
  its full output is kept once under a new `keep/` name and diagnosed.
  An undeclared command,
  network endpoint or native boundary stops execution,
  updates this manifest and waits for inspection before continuing.
  Cleanup removes the disposable container with `--rm`,
  stops the scope,
  removes throwaway probe files except `keep/`,
  and leaves no candidate process running.

## Limits and open items

- This file recommends nothing and scores nothing.
  The choice between ICU4X and other candidates and measurement of size and speed belong to later rounds.
- No candidate code was built,
  tested,
  benchmarked or run.
  All behavior statements rest on source reads,
  crates.io metadata and GitHub API records.
- The compiled binary contribution and runtime allocation behavior of `icu_collator` are unmeasured.
- Android's platform ICU version,
  its actual root-collation output,
  and parity with desktop's custom key were not probed.
- The repository catalog entry and trust-policy check were not run.
- `icu_collator` 2.4.1 has no matching tag found in this round.
- This file is unapproved and non-final;
  the owner declares completion.

[owner answers]: ../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md
[icu4x]: https://github.com/unicode-org/icu4x
