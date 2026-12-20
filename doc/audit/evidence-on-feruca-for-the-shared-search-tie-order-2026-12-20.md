# feruca evidence for the shared Search tie order (2026-12-20)

Not final and not approved.
No recommendation is made and no candidate is scored in this file.
This file holds one candidate's ledger row,
its outcome at each screening hard gate,
and targeted source evidence,
each as evidence records for the choosing-technology skill.
Only the project declares work complete (rule `SGO`).
No owner acceptance or rejection is quoted or implied.

## What was done, checked and left open

- Status:
  unapproved and non-final.
  No recommendation and no score are given.
  This file stops after targeted source evidence and its unrun execution manifest.
- Author and checker:
  this Pi run,
  `pi-vet-feruca-for-the-shared-search-tie-order`,
  wrote and checked this file.
  No independent reviewer has read it.
  No owner acceptance or rejection was received.
- Done:
  read [`.claude/skills/choosing-technology/SKILL.md`](../../.claude/skills/choosing-technology/SKILL.md),
  [the owner decision](../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md),
  the measured-context source files for both apps,
  both apps' `about.toml` files,
  both apps' `Cargo.lock` files,
  [`rust-catalog.toml`](../../rust-catalog.toml),
  and [`doc/decision/rust-dependency-catalog.md`](../decision/rust-dependency-catalog.md);
  cloned `theodore-s-beers/feruca` at its newest release tag `v0.13.0`,
  commit `5ac1de908474d1e986d023d38b160909ac699158`;
  read its README,
  license,
  manifest,
  all production source files,
  generated data headers,
  tests,
  benchmark,
  and CI workflow;
  fetched crates.io metadata and the published `0.13.0` crate archive;
  checked the archive checksum,
  `.cargo_vcs_info.json`,
  source diff against the tag,
  and the published lock;
  inspected the dependency manifests and licenses of the added crates;
  queried GitHub issues,
  pull requests,
  commits,
  releases,
  tags,
  and security advisories;
  ran the repository searches for prior feruca mentions and locked versions;
  and recorded the size of the committed source and embedded data.
- Checked:
  source citations with `path:line`,
  excerpt text copied from the files,
  artifact checksum by `sha256sum`,
  and the source and manifest equality by `diff`.
  All checks were read-only file reads and read-only HTTP GET requests.
  No candidate code,
  build,
  test,
  example,
  benchmark,
  or binary was executed.
  No other candidate file or vet report was read or written.
- Left open:
  no build,
  test,
  clippy,
  or target compile was run,
  so buildability,
  behavior,
  binary size,
  and speed are source-reading expectations only;
  the execution manifest in this file is written and not run;
  the catalog policy check and a catalog entry were not made;
  the generated data's generator source in `feruca-mapper` was not cloned or audited beyond repository metadata;
  and no owner preference was settled.
- Steps left:
  a later measurement round is to run the execution manifest,
  measure size and speed,
  and decide on the shared tie order;
  no finalist validation,
  scoring,
  or recommendation is part of this file.

## Shared evidence fields

Every evidence record in this file inherits these fields unless it states otherwise.

- Candidate and exact version:
  feruca `0.13.0`,
  `https://github.com/theodore-s-beers/feruca`,
  release tag `v0.13.0`,
  commit `5ac1de908474d1e986d023d38b160909ac699158`,
  commit date `2026-11-01T13:40:51-05:00`,
  release published `2026-11-01T18:48:47Z`,
  crates.io version published `2026-11-01T18:54:16.865475Z`,
  crate archive SHA-256 `f10c49eaccd4ee15394467c54ed0634bb8110afff58f6b6ba20101892190360f`.
- Clone path:
  `~/temp/agent/vet-feruca-for-the-shared-search-tie-order-scratch/feruca`,
  cloned with `gh repo clone theodore-s-beers/feruca <folder> -- --depth 1 --branch v0.13.0`.
  This is a process record of where the read-only inspection ran,
  not a source reference.
  Source references name upstream paths and commit `5ac1de908474d1e986d023d38b160909ac699158`.
  In that clone,
  `git remote set-url --push origin DISABLED` was run.
- Discovery source:
  the owner decision record
  [`doc/decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md`](../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md),
  section "The order of tied Search results on Android",
  the candidate named by this round's brief from general knowledge of Rust UCA implementations,
  and repository search.
  The candidate was not found by a registry or web enumeration;
  none was run.
  The repository search `rg -n 'feruca' doc package` found no prior mention on this branch.
  The decision record names ICU4X as the owner's example candidate;
  the other candidates belong to other runs and are not read or recorded here.
- Base category:
  inspectable open-source local technology.
- Overlays:
  incumbent dependency replacement
  (Android's ICU collator and the desktop's `collation_key` order are the current owners);
  generated-code boundary
  (embedded generated Unicode tables and `serde` derive);
  multi-platform claim
  (desktop Linux,
  Windows GNU,
  macOS arm64,
  and Android aarch64 and x86_64 targets).
  High-trust execution in an agent,
  plugin,
  hook,
  CI runner,
  or credential boundary is not applicable;
  sensitive data,
  privacy,
  compliance,
  residency,
  and retention are not applicable;
  no native or Wasm binary is shipped.
- Environment:
  Linux x86-64 host,
  CachyOS,
  source reads ran directly on the host without a container or VM;
  GitHub and crates.io reads used `gh` and `curl` from the worktree;
  access date `2026-12-20`.
- Container or VM image and digest for source checks:
  not applicable;
  no container or VM was started.
  The planned image for execution is in section "Execution manifest (not run)".
- Environment boundaries for source checks:
  read-only file reads and HTTP GET requests only;
  no candidate code was executed;
  no writes went to GitHub,
  crates.io,
  or any other service;
  no credentials were read or printed;
  no package was installed;
  no environment listing was printed.
- Exit status and elapsed time:
  source inspection commands exited 0;
  where a command returned nonzero to test absence,
  the record says so;
  commands were not timed unless a record says otherwise.
- Score fields:
  not applicable.
  This file scores nothing:
  no criterion,
  weight,
  rating,
  confidence,
  score effect,
  or sensitivity range applies.

## Context and hard constraints

The owner chose "Research a shared collator first"
at [`doc/decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md:88`](../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md),
with the option text at lines 90 to 99:
research a Rust collator,
measure its size and speed,
and bring the result.
Its stated gain is "locale-aware order on both apps",
and its stated cost is "changes the desktop's order too,
adds a dependency and delays Android's switch.".
Step 7 waits for that result and for the owner's decision on it.

The measured context applied here:

- Android orders ties with `Collator.getInstance(Locale.ROOT)`,
  `PRIMARY` strength,
  `CANONICAL_DECOMPOSITION`
  (`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FolderRail.kt:266-270`),
  and caches one `CollationKey` per candidate name
  (`SearchIndexRank.kt:211-212`).
- The desktop orders ties by lowercased,
  NFD-decomposed,
  combining-mark-stripped code points
  (`package/music-player/desktop-app/src/folder_rail.rs:221-230`),
  called once per name in `search_index_rank.rs:139-143`.
- The shared index is Rust,
  edition 2024,
  on the repository-pinned toolchain `nightly-2026-12-20`
  (`chromapm.lock.json:475-494`),
  built for desktop Linux,
  `x86_64-pc-windows-gnu`,
  macOS arm64,
  and Android `aarch64-linux-android` and `x86_64-linux-android` at minSdk 26 through `cargo-ndk`,
  with no system library the NDK does not ship.
- The scale is one million tracks and up to 500 result rows per page.
- ICU4X 2.4.0 crates are already in at least one app lock;
  `icu_collator` is in no `Cargo.lock` under `package/`.
- Accepted licenses are listed in `package/music-player/android-app/rust/about.toml:16-28` and
  `package/music-player/desktop-app/about.toml:28-41`;
  both include `MIT`,
  `Apache-2.0`,
  `Unicode-3.0`,
  and `Unlicense`.
- Registry dependencies come from `rust-catalog.toml`,
  with `minimumReleaseAge = 1440`,
  `minimumReleaseAgeStrict = true`,
  and `trustPolicy = "no-downgrade"`
  (`rust-catalog.toml:14-20`;
  policy details in `doc/decision/rust-dependency-catalog.md:103-128`).

Hard constraints applied to screening:

- H1:
  the candidate works as a Rust collator for the shared index on the pinned edition-2024 toolchain and every named target,
  with no NDK-missing system library.
- H2:
  its license and terms fit both apps' accepted lists and `LGPL-3.0-or-later`.
- H3:
  its source and published artifact are inspectable and mapped to a commit,
  with no unknown prebuilt or native artifact.
- H4:
  it implements the Unicode Collation Algorithm with CLDR root tailoring,
  and the file records the exact Unicode and CLDR versions,
  whether primary strength with canonical decomposition can be asked for,
  whether a sort key is exposed,
  and whether one collator value can be shared across threads.
- H5:
  it runs in the music player search boundary without credentials,
  network,
  process execution,
  or unsafe code in the candidate crate.

## Candidate ledger row

### feruca

- Candidate:
  feruca `0.13.0`,
  `https://github.com/theodore-s-beers/feruca`,
  release tag `v0.13.0`,
  commit `5ac1de908474d1e986d023d38b160909ac699158`.
  Working version from `Cargo.toml:2-3` is `0.13.0`.
  The newest release is `v0.13.0`,
  published `2026-11-01T18:48:47Z`;
  the newest tag is `v0.13.0`;
  the newest crate version on crates.io is `0.13.0`.
- Discovery source:
  the owner decision record section "The order of tied Search results on Android",
  the round brief's candidate from general knowledge,
  and repository search with no prior feruca mention.
- Base category:
  inspectable open-source local technology.
- Overlays:
  incumbent dependency replacement;
  generated-code boundary;
  multi-platform claim.
- Screening result:
  no screening hard gate failed on source evidence.
  The candidate is a serious alternative with targeted source evidence recorded.
  Its limits are recorded per record:
  no primary-strength-only setting,
  no public sort key,
  `collate` needs `&mut self`,
  no locale tailoring beyond the root plus two Arabic tailorings,
  a separate Unicode data license note,
  and no build or test run.
  No finalist validation,
  score,
  or recommendation is made.

## Screening hard-gate outcomes

Each item is a screening hard gate from the skill.
The named evidence record carries the source citations.

- Category mismatch:
  **pass**.
  feruca is a Rust implementation of the Unicode Collation Algorithm with CLDR root tables and a `Collator` comparison API (E-01).
- Hard-constraint failure:
  **pass on source evidence** with recorded limits.
  H1:
  pass by source,
  unverified by build (E-04).
  H2:
  pass with a data-license note (E-05).
  H3:
  pass (E-10).
  H4:
  UCA with CLDR root,
  Unicode 18.0.0 and CLDR 49,
  canonical decomposition applied,
  but primary strength alone cannot be requested;
  sort keys are not public;
  one collator value cannot be used concurrently through `&self` (E-01,
  E-02,
  E-03).
  These are recorded limits,
  not a failed stated constraint.
  H5:
  pass with an embedded-table panic boundary note (E-07).
- Incompatible license or terms:
  **pass** with a note.
  Manifest and `LICENSE` are MIT;
  README and generated-data headers state the Unicode License Agreement for conformance fixtures and generated Unicode data,
  and both apps' accepted lists include `MIT` and `Unicode-3.0`.
  E-05.
- Required source unavailable:
  **pass**.
  The repository and the published crate at `v0.13.0` are available and map to commit `5ac1de908474d1e986d023d38b160909ac699158`.
  E-10.
- High-trust code proprietary or uninspectable:
  **pass**.
  Source is public and readable;
  the high-trust overlay itself is not applicable to the music player search boundary.
  E-07.
- Native,
  Wasm,
  or prebuilt provenance cannot be mapped to source:
  **pass** with a generator limit.
  No prebuilt or native artifact is used;
  generated Unicode data is committed under `src/data`,
  embedded at compile time,
  and stated to come from same-author `feruca-mapper`.
  The mapper repository was inspected only through GitHub metadata and file listing,
  not cloned.
  E-04,
  E-10.
- Build provenance is unknown:
  **pass**.
  Tag,
  commit,
  `.cargo_vcs_info.json`,
  crate checksum,
  and source contents match;
  no crate `build.rs`,
  no `links`,
  no C compiler,
  no system ICU,
  and no download step appear in the candidate build.
  E-04,
  E-10.
- Security boundary required by use cannot be established:
  **pass** with a panic note.
  The candidate source forbids unsafe,
  calls no filesystem,
  network,
  process,
  or environment API,
  and uses no credential;
  embedded table deserialization uses `unwrap` and internal code has `assert!` and `unreachable!`,
  so embedded-data corruption would panic rather than return an error.
  E-07.
- Reproducible validation has no inspectable path:
  **pass by source,
  unverified by run**.
  Repository tests and CI are inspectable,
  and the execution manifest is written in section "Execution manifest (not run)".
  E-08.
- Required platform or browser unsupported:
  **pass by source,
  unverified by run**.
  The candidate uses edition 2024,
  Rust `std`,
  no target-specific `cfg`,
  no OS API,
  no foreign function,
  and only pure-Rust dependencies;
  it names no system library.
  The named Linux,
  Windows GNU,
  macOS arm64,
  and Android targets were not built.
  E-04.

## Evidence records

### E-01 Collation algorithm, versions, strengths and decomposition

- Candidate and exact version:
  feruca `0.13.0`,
  commit `5ac1de908474d1e986d023d38b160909ac699158`.
- Claim and decision relevance:
  the shared tie order needs to know whether feruca implements the UCA with CLDR root tailoring,
  at which Unicode and CLDR versions,
  and whether it can ask for primary strength with canonical decomposition as Android does today.
- Gate and status:
  targeted source evidence;
  outcome **pass for UCA and CLDR root data** with **no primary-strength-only setting**.
- Primary URL,
  document section and access date:
  `https://github.com/theodore-s-beers/feruca`,
  `README.md` sections "feruca",
  "Example usage",
  "Conformance",
  source `src/types.rs`,
  `src/collator.rs`,
  `src/sort_key.rs`,
  `src/normalize.rs`,
  `src/ascii.rs`,
  `src/consts.rs`,
  accessed `2026-12-20`.
- Source findings:
  - The README says this is a from-scratch Rust implementation of the Unicode Collation Algorithm,
    current with Unicode v18 and CLDR v49 (`README.md:3-5`).
  - The release notes for `v0.13.0` say the release updates collation and normalization data to Unicode 18 and CLDR root data to CLDR 49;
    generated headers in the tree confirm `Unicode 18.0.0` for the CCC,
    DUCET,
    and implicit-weight tables and `CLDR 49 (release-49)` for `LOW_CLDR`:
    `src/ccc.rs:1`,
    `src/data/low_ducet.rs:1`,
    `src/data/low_cldr.rs:1`,
    `src/data/implicit_weights.rs:1`.
  - `Tailoring` offers `Cldr(Locale)` and `Ducet`;
    `Locale` offers `Root`,
    `ArabicScript`,
    and `ArabicInterleaved`;
    `Root` is the default (`src/types.rs:1-33`).
    `get_collation_table` selects `CLDR_ROOT`,
    `DUCET`,
    or one of the two Arabic tailorings (`src/collator.rs:432-439`).
    The README says tailoring support is minimal and both extra tailorings are for Arabic-script languages (`README.md:33-48`).
  - The README says there are only non-ignorable and shifted handling options plus a byte-value tiebreaker (`README.md:50-53`).
  - `Collator` has only `tailoring`,
    `shifting`,
    and `tiebreak` as public options and four private `Vec<u32>` buffers (`src/collator.rs:108-123`).
    `Collator::new` takes exactly those three arguments (`src/collator.rs:135`).
    The default is CLDR root,
    shifted,
    tiebreaker enabled (`src/collator.rs:125-128`).
    No strength field or strength argument exists.
  - `compare_incremental` always walks primary,
    secondary,
    tertiary,
    then quaternary only when shifting (`src/sort_key.rs:4-35`).
    When a tie remains and `tiebreak` is true,
    `collate` compares the original inputs with `a.cmp(b)` (`src/collator.rs:390-399`).
    There is no way to stop after primary weights or to ignore case or accents through the public API.
  - Canonical decomposition is built into the comparison path:
    `collate` marks inputs needing NFD when a code point is at least `0xC0` (`src/ascii.rs:86`,
    `src/ascii.rs:96`),
    and calls `make_nfd` for such sides (`src/collator.rs:309-326`).
    `make_nfd` uses the fast canonical decomposition check and otherwise decomposes and reorders (`src/normalize.rs:12-19`).
  - Android's current collator is root locale at `PRIMARY` strength with `CANONICAL_DECOMPOSITION` (`FolderRail.kt:266-270`).
    The desktop's current key lowercases,
    decomposes to NFD,
    and drops combining marks (`folder_rail.rs:221-230`).
    feruca applies canonical decomposition but then compares secondary and tertiary weights and,
    by default,
    byte values,
    so its order can differ from Android's primary-strength order;
    primary-only cannot be requested.
  - Counterevidence and limit:
    the benchmark comparison in `README.md:21-27` says feruca is typically about 1.5x to 2x faster than the ICU4X collator and has a smaller feature set;
    that is an upstream claim,
    not a measurement from this round,
    and no benchmark was run.
    The conformance and version tests in the repository were read but not run (E-08).
- Excerpts:
```text
# feruca README.md:3-5
feruca is a simple, from-scratch implementation of the
[Unicode Collation Algorithm](https://unicode.org/reports/tr10/) in Rust. It's
current with **Unicode v18** (and, correspondingly, **CLDR v49**; see below).
```
```text
# feruca src/types.rs:5-11
pub enum Tailoring {
    /// The table associated with the CLDR root collation order, and locale tailorings based thereon
    /// (recommended)
    Cldr(Locale),
    /// The default table for the Unicode Collation Algorithm
    Ducet,
}
```
```text
# feruca src/sort_key.rs:4-24
pub fn compare_incremental(a_cea: &[u32], b_cea: &[u32], shifting: bool) -> Ordering {
    if shifting {
        if let Some(o) = compare_primary_shifting(a_cea, b_cea) {
            return o;
        }
    } else if let Some(o) = compare_primary(a_cea, b_cea) {
        return o;
    }

    if let Some(o) = compare_secondary(a_cea, b_cea) {
        return o;
    }

    if let Some(o) = compare_tertiary(a_cea, b_cea) {
        return o;
    }

    // If not shifting, stop here
    if !shifting {
        return Ordering::Equal;
    }
```
```text
# feruca src/collator.rs:390-399
        let comparison = compare_incremental(&self.a_cea, &self.b_cea, ctx.shifting);

        if comparison == Ordering::Equal && self.tiebreak {
            #[cfg(feature = "pipeline-stats")]
            {
                self.stats.tiebreak_resolved += 1;
            }

            return a.cmp(b);
        }
```
```text
# package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FolderRail.kt:266-270
internal fun railCollator(): Collator =
    Collator.getInstance(Locale.ROOT).apply {
        strength = Collator.PRIMARY
        decomposition = Collator.CANONICAL_DECOMPOSITION
    }
```
- Command and environment:
  `nl -ba`,
  `sed`,
  `rg -n` source reads in the clone and worktree,
  and `gh api repos/theodore-s-beers/feruca/releases/tags/v0.13.0`,
  from the worktree and the clone,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed;
  no candidate code executed.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  feruca implements the UCA with CLDR root and DUCET tables,
  is generated from Unicode 18.0.0 and CLDR 49 data,
  and applies canonical decomposition.
  Its public API has no strength setting,
  so primary strength with canonical decomposition cannot be asked for;
  its default comparison continues into secondary,
  tertiary,
  and byte ties.

### E-02 Sort key versus pairwise comparison and allocation

- Candidate and exact version:
  feruca `0.13.0`,
  commit `5ac1de908474d1e986d023d38b160909ac699158`.
- Claim and decision relevance:
  the index sorts many names and Android caches one collation key per name;
  this record determines whether feruca returns bytes comparable with a plain byte comparison,
  or only compares two strings,
  and what the public API costs in allocation.
- Gate and status:
  targeted source evidence;
  outcome **pairwise comparison only,
  no public sort key**,
  with reusable per-collator buffers.
- Primary URL,
  document section and access date:
  `https://github.com/theodore-s-beers/feruca`,
  `README.md` section "feruca",
  `src/lib.rs`,
  `src/collator.rs`,
  `src/sort_key.rs`,
  `src/normalize.rs`,
  accessed `2026-12-20`.
- Source findings:
  - `src/lib.rs` re-exports only `Collator`,
    `PipelineStats` behind the feature,
    `Locale`,
    and `Tailoring` (`src/lib.rs:18-32`);
    `sort_key` is a private module (`src/lib.rs:28`),
    and `compare_incremental` is not exported.
  - The README says the library "has effectively just one public method,
    `collate`" (`README.md:55-59`).
    `Collator` has no public method returning a key or bytes;
    the only comparison method is
    `pub fn collate<T: AsRef<[u8]> + Ord + ?Sized>(&mut self, a: &T, b: &T) -> Ordering` (`src/collator.rs:184`).
    It takes two values of the same type and returns an ordering.
  - The internal `src/sort_key.rs` compares the generated collation-element buffers incrementally;
    it does not serialize or return bytes (`src/sort_key.rs:4-35`).
    `Collator::collate` reuses `self.a_cea` and `self.b_cea` buffers for primary generation (`src/collator.rs:366-370`).
  - `Collator` stores four private `Vec<u32>` buffers (`src/collator.rs:117-120`).
    `Collator::new` allocates `a_cea` and `b_cea` with length 64 (`src/collator.rs:140-143`);
    `a_chars` and `b_chars` start empty.
    Each `collate` call clears and refills the buffers (`src/collator.rs:276-286`,
    `src/collator.rs:366-370`),
    so the per-collator buffers are reused across comparisons,
    while `make_nfd` uses `Vec::splice` and can grow the code point buffers
    (`src/normalize.rs:52-80`).
    No new key bytes are returned to the caller.
  - Downstream context:
    Android caches `CollationKey` per candidate (`SearchIndexRank.kt:211-212`);
    the desktop caches a `String` ordering key per candidate (`search_index_rank.rs:139-143`,
    `search_index_rank.rs:174`).
    feruca's public API offers neither a comparable byte key nor weight access;
    callers sort by repeated `collate` calls.
- Corroboration and counterevidence:
  the `pipeline-stats` feature exposes counters only (`src/collator.rs:21-87`),
  not a key.
  The absence of a public sort key is from the whole public export list and the docs;
  no hidden public method was found by `rg -n 'pub fn' src/`.
- Excerpt:
```text
# feruca src/lib.rs:18-32
mod collator;
pub use collator::Collator;

#[cfg(feature = "pipeline-stats")]
pub use collator::PipelineStats;

mod consts;
mod first_weight;
mod normalize;
mod prefix;
mod sort_key;
mod tables;

mod types;
pub use types::{Locale, Tailoring};
```
```text
# feruca src/collator.rs:117-123
    a_chars: Vec<u32>,
    b_chars: Vec<u32>,
    a_cea: Vec<u32>,
    b_cea: Vec<u32>,
    #[cfg(feature = "pipeline-stats")]
    stats: PipelineStats,
}
```
```text
# feruca src/collator.rs:184
    pub fn collate<T: AsRef<[u8]> + Ord + ?Sized>(&mut self, a: &T, b: &T) -> Ordering {
```
- Command and environment:
  `rg -n 'pub fn|pub use|mod '` in the clone,
  `nl -ba` and `sed` source reads,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed;
  no candidate code executed.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  feruca compares two strings and returns `Ordering`;
  it exposes no byte sort key to cache per name.
  A collator owns reusable comparison buffers rather than returning key allocations,
  but sorting many names requires pairwise `collate` calls.

### E-03 Use from several threads

- Candidate and exact version:
  feruca `0.13.0`,
  commit `5ac1de908474d1e986d023d38b160909ac699158`.
- Claim and decision relevance:
  the shared index may compare names from several threads,
  so this record determines whether one collator value can be used from several threads at once.
- Gate and status:
  targeted source evidence;
  outcome **one value cannot be used concurrently through a shared reference**.
- Primary URL,
  document section and access date:
  `https://github.com/theodore-s-beers/feruca`,
  `src/collator.rs`,
  `src/consts.rs`,
  accessed `2026-12-20`.
- Source findings:
  - `Collator` contains mutable `Vec<u32>` buffers (`src/collator.rs:117-120`) and derives `Clone` (`src/collator.rs:107`).
  - The only comparison method takes `&mut self` (`src/collator.rs:184`).
    It clears and mutates `self.a_chars`,
    `self.b_chars`,
    `self.a_cea`,
    `self.b_cea`,
    and when the feature is enabled `self.stats`
    (`src/collator.rs:185-188`,
    `src/collator.rs:276-286`,
    `src/collator.rs:366-370`).
  - No method takes `&self` to compare,
    no interior mutability or synchronization is present,
    and no `Sync` or `Send` implementation is written in the crate.
    Sharing one value across threads therefore needs external synchronization such as a mutex,
    or one cloned or newly built `Collator` per thread.
  - The static tables are `LazyLock` values (`src/consts.rs:6-45`),
    so their one-time deserialization is shared,
    but the `Collator` instance's comparison buffers are not.
  - `Collator::new` or `Clone` creates an independent value with its own buffers (`src/collator.rs:107`,
    `src/collator.rs:135-148`).
- Corroboration and counterevidence:
  Android's current code also creates a fresh `Collator` per selection because Java collators are not thread-safe (`SearchIndexRank.kt:314`,
  `FolderRail.kt:258-259`);
  feruca's source limit is structural,
  in the `&mut self` signature.
- Excerpt:
```text
# feruca src/collator.rs:107-123
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Hash)]
pub struct Collator {
    /// The table of weights to be used: DUCET or CLDR (with a choice of locale for the latter)
    pub tailoring: Tailoring,
    /// The approach to handling variable-weight characters: "non-ignorable" (i.e., `false`) or
    /// "shifted" (i.e., `true`)
    pub shifting: bool,
    /// Whether to use byte-value comparison as a tiebreaker when two strings produce identical
    /// Unicode Collation Algorithm sort keys
    pub tiebreak: bool,
    a_chars: Vec<u32>,
    b_chars: Vec<u32>,
    a_cea: Vec<u32>,
    b_cea: Vec<u32>,
    #[cfg(feature = "pipeline-stats")]
    stats: PipelineStats,
}
```
```text
# feruca src/collator.rs:184
    pub fn collate<T: AsRef<[u8]> + Ord + ?Sized>(&mut self, a: &T, b: &T) -> Ordering {
```
- Command and environment:
  `rg -n 'pub fn' src/`,
  `nl -ba`,
  and `sed` source reads in the clone,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed;
  no candidate code executed.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  one `Collator` value cannot serve several threads at once through `&self`;
  each thread can hold its own `Collator` or clones,
  or callers can serialize through a lock.

### E-04 Embedded data, size, build requirements and targets

- Candidate and exact version:
  feruca `0.13.0`,
  commit `5ac1de908474d1e986d023d38b160909ac699158`.
- Claim and decision relevance:
  the shared index must know what data feruca needs,
  how it reaches the binary,
  what the source says about size,
  what build-time tools it needs,
  and whether it can build for every named target from source alone.
- Gate and status:
  targeted source evidence;
  outcome **all data embedded at compile time,
  no C compiler or system ICU in the normal build,
  targets supported by source only**.
- Primary URL,
  document section and access date:
  `https://github.com/theodore-s-beers/feruca`,
  `README.md` sections "Data files" and "Licensing",
  `Cargo.toml`,
  `src/consts.rs`,
  `src/tables.rs`,
  accessed `2026-12-20`.
- Source findings:
  - The README states `src/data` contains generated Unicode collation and normalization tables,
    generated in a separate same-author repository `feruca-mapper` and serialized with `postcard` (`README.md:130-136`).
  - `src/consts.rs` embeds each binary table with `include_bytes!` and each generated array with `include!`
    (`src/consts.rs:4-45`):
    `decomp`,
    `fcd`,
    `ducet`,
    `cldr_root`,
    `data/tailoring/arabic_script`,
    `data/tailoring/arabic_interleaved`,
    `variable`,
    `low_ducet.rs`,
    `low_cldr.rs`,
    and `implicit_weights.rs`.
    Each binary table is deserialized once into a `LazyLock` with `postcard::from_bytes` (`src/consts.rs:6-45`).
    The table structs are `Vec`-based page and entry arrays (`src/tables.rs:1-43`).
  - No source file reads a data file at runtime,
    and no system ICU or other system library is referenced in `Cargo.toml`,
    `src`,
    or the build files.
  - Measured size on disk in the clone:
    all files under `src/data` total `1753834` bytes,
    of which binary data files outside `.rs` total `1748232` bytes;
    `src/data` holds `3` generated `.rs` table files.
    The published crate archive size reported by crates.io is `526999` bytes.
    The repository working tree excluding `.git` is `53663777` bytes,
    of which `test-data` is `51769340` bytes.
    Source `.rs` files outside `src/data` total `2703` lines in `16` files;
    generated `.rs` files under `src/data` total `92` lines in `3` files.
    These are measured file sizes,
    not linked binary sizes or heap memory after deserialization.
    The README gives no byte size;
    it calls the implementation "simple",
    "bare-bones",
    and having "simpler APIs,
    smaller dependency trees" (`README.md:3`,
    `README.md:27`,
    `README.md:47`).
  - Build requirements in `Cargo.toml`:
    edition 2024,
    normal dependencies `bstr`,
    `postcard`,
    and `serde` with derive,
    no `build.rs` file in the candidate tree,
    no `build =` or `links` key,
    no build-dependencies,
    and no optional target dependencies (`Cargo.toml:1-29`).
    The repository-pinned toolchain is `nightly-2026-12-20`
    (`chromapm.lock.json:475-494`),
    which supports edition 2024.
    The normal dependency tree has no C compiler or system library use in feruca;
    `serde` and `thiserror` build scripts are Rust code that probe `rustc`,
    and they already exist in both app locks.
    The repo's dev-dependency `criterion` brings a wider test graph whose published lock includes `alloca` depending on `cc`;
    this does not enter the normal library build.
    Cargo fetches crates from the registry during dependency resolution;
    no crate build step downloads data or runs a generated command.
  - Target support by source:
    the candidate uses only `std` (`std::cmp::Ordering`,
    `std::sync::LazyLock`,
    `std::str::from_utf8`,
    and `Vec`),
    has no `cfg(target_...)` or OS-specific branch,
    no `extern "C"` or `unsafe`,
    and no target-specific dependency.
    `rg -n 'std::|use std|extern crate|#\[link|links =|build ='` over `src` and `Cargo.toml` found only those `std` items and no build script.
    Therefore source alone names no requirement that would exclude `x86_64-unknown-linux-gnu`,
    `x86_64-pc-windows-gnu`,
    `aarch64-apple-darwin`,
    `aarch64-linux-android`,
    or `x86_64-linux-android`.
    No target build or `cargo-ndk` run was made;
    minSdk 26 behavior is unverified by execution.
  - Counterevidence and limit:
    `bstr` is declared with `default-features = false` and `postcard` with `default-features = false`,
    and `serde` has default features plus `derive` (`Cargo.toml:13-16`).
    This source reading does not prove those feature combinations compile;
    compilation and all target builds are left to the execution manifest.
- Excerpt:
```text
# feruca Cargo.toml:1-16
[package]
name = "feruca"
version = "0.13.0"
edition = "2024"
license = "MIT"
authors = ["Theo Beers <theo.beers@fu-berlin.de>"]
repository = "https://github.com/theodore-s-beers/feruca"
description = "An implementation of the Unicode Collation Algorithm"
keywords = ["Unicode", "collation", "sorting"]
categories = ["algorithms", "internationalization", "text-processing"]
exclude = ["/.github/", "/benches/", "/test-data/", "/tests/"]

[dependencies]
bstr = { version = "1.13.1", default-features = false }
postcard = { version = "1.1.3", default-features = false }
serde = { version = "1.0.229", features = ["derive"] }
```
```text
# feruca src/consts.rs:5-7
const DECOMP_DATA: &[u8] = include_bytes!("data/decomp");
pub static DECOMP: LazyLock<DecompTable> =
    LazyLock::new(|| postcard::from_bytes(DECOMP_DATA).unwrap());
```
```text
# feruca README.md:132-136
The binary files in `src/data` contain generated Unicode collation and
normalization tables. They're generated in a separate repository,
[feruca-mapper](https://github.com/theodore-s-beers/feruca-mapper), and
serialized using [postcard](https://docs.rs/postcard/). You can rebuild them
yourself if you prefer.
```
```text
# measured in the feruca clone on 2026-12-20
$ find src/data -type f -printf '%s\n' | awk '{s+=$1} END {print s}'
1753834
$ find src/data -type f ! -name '*.rs' -printf '%s\n' | awk '{s+=$1} END {print s}'
1748232
$ du -sb . --exclude=.git
53663777	.
$ du -sb test-data
51769340	test-data
```
- Command and environment:
  `du -sb`,
  `find ... -printf '%s\n'`,
  `wc -l`,
  `rg -n`,
  `nl -ba`,
  `sed`,
  and `curl` to crates.io version metadata,
  from the clone and the worktree,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed;
  no candidate code executed and no build run.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  the crate embeds all its generated Unicode tables at compile time in `src/data`,
  totaling `1753834` bytes on disk,
  and initializes them lazily from postcard bytes.
  The normal build names no C compiler,
  system ICU,
  build script,
  or download,
  and the source has no target-specific branch.
  Buildability and target compilation remain unverified until execution.

### E-05 License and terms

- Candidate and exact version:
  feruca `0.13.0`,
  commit `5ac1de908474d1e986d023d38b160909ac699158`.
- Claim and decision relevance:
  both apps accept only listed licenses in their `about.toml` files;
  this record checks the candidate's declared license,
  data terms,
  and compatibility with `LGPL-3.0-or-later`.
- Gate and status:
  open-source license gate;
  outcome **pass with a separate data-license note**.
- Primary URL,
  document section and access date:
  `https://github.com/theodore-s-beers/feruca` `LICENSE`,
  `README.md` section "Licensing",
  `Cargo.toml:5`,
  crates.io version `0.13.0` metadata,
  accessed `2026-12-20`.
- Source findings:
  - `Cargo.toml:5` declares `license = "MIT"`;
    crates.io version `0.13.0` reports `license: MIT`.
  - `LICENSE` is the MIT License,
    with copyright `T. S. Beers` 2022 to 26 (`LICENSE:1-21`).
  - `README.md:138-142` says conformance fixtures and generated Unicode data are covered by the Unicode License Agreement at `https://www.unicode.org/license.txt`,
    and the library code itself is MIT.
  - Generated `.rs` files carry `Unicode data license: https://www.unicode.org/license.txt`
    (`src/ccc.rs:1-2`,
    `src/data/low_cldr.rs:1-2`,
    `src/data/low_ducet.rs:1-2`,
    `src/data/implicit_weights.rs:1-2`).
    The committed test files carry Unicode copyright and terms lines in their headers
    (for example `test-data/18/CollationTest_NON_IGNORABLE_SHORT.txt:1-9`).
  - The crate ships no separate Unicode license file;
    `LICENSE` is the only license file in the published archive.
  - Both apps' accepted lists include `MIT` and `Unicode-3.0`
    (`package/music-player/android-app/rust/about.toml:16-28`,
    `package/music-player/desktop-app/about.toml:28-41`).
    `MIT` is also accepted as a permissive license compatible with `LGPL-3.0-or-later` by the comments in both files.
  - Added dependency licenses are recorded in E-06:
    all are `MIT OR Apache-2.0` or already accepted in the app locks.
- Corroboration and counterevidence:
  the README's Unicode License Agreement link is not an SPDX identifier in the manifest;
  `cargo-about` reads the manifest license field as MIT,
  while the data and fixture terms are stated in the README and file headers.
  No copyleft or non-commercial term was found.
- Excerpt:
```text
# feruca Cargo.toml:5
license = "MIT"
```
```text
# feruca README.md:138-142
## Licensing

Conformance fixtures and generated Unicode data are covered by the
[Unicode License Agreement](https://www.unicode.org/license.txt). The library
code itself is MIT-licensed.
```
```text
# feruca src/ccc.rs:1-2
// Generated by feruca-mapper from Unicode 18.0.0 data. Do not edit.
// Unicode data license: https://www.unicode.org/license.txt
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
  `nl -ba`,
  `sed`,
  `rg -n`,
  `curl -sS https://crates.io/api/v1/crates/feruca/0.13.0`,
  and `tar -tzf` of the published crate archive,
  from the clone and the worktree,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed;
  no candidate code executed.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  the code is MIT and the generated Unicode data and fixtures are stated to be under the Unicode License Agreement;
  both `MIT` and `Unicode-3.0` are accepted by both apps.
  The only limit is that the data terms are stated in the README and headers rather than as a separate license file or SPDX expression in `Cargo.toml`.

### E-06 Dependency surface and crates added

- Candidate and exact version:
  feruca `0.13.0`,
  commit `5ac1de908474d1e986d023d38b160909ac699158`,
  published crate archive SHA-256 `f10c49eaccd4ee15394467c54ed0634bb8110afff58f6b6ba20101892190360f`.
- Claim and decision relevance:
  adding feruca adds a dependency to the shared index;
  this record lists its direct and transitive runtime crates,
  identifies which are new against both app locks,
  gives each license,
  and records the catalog policy facts without changing the catalog.
- Gate and status:
  open-source dependency-surface gate;
  outcome **pass with new crates listed**,
  catalog entry and policy check left open.
- Primary URL,
  document section and access date:
  crates.io `feruca` version `0.13.0` metadata and dependencies,
  crates.io `bstr` `1.13.1`,
  `postcard` `1.1.3`,
  `cobs` `0.3.0`,
  crates.io owners API for `feruca`,
  `https://github.com/theodore-s-beers/feruca` `Cargo.toml`,
  published crate `Cargo.lock`,
  both app locks and `rust-catalog.toml`,
  accessed `2026-12-20`.
- Source findings:
  - `Cargo.toml` declares normal dependencies `bstr = "1.13.1"` with `default-features = false`,
    `postcard = "1.1.3"` with `default-features = false`,
    and `serde = "1.0.229"` with `features = ["derive"]`.
    It declares one optional feature `pipeline-stats`,
    one dev-dependency `criterion = "0.8.2"`,
    and a benchmark target (`Cargo.toml:13-29`).
    There are no build-dependencies,
    no optional normal dependencies,
    no lifecycle scripts,
    and no proc-macro or build script inside feruca.
  - The published crate's `Cargo.lock` resolves the normal tree to `bstr 1.13.1` (depends on `memchr`),
    `postcard 1.1.3` (depends on `cobs` and `serde`),
    `cobs 0.3.0` (depends on `thiserror`),
    `serde 1.0.229` (depends on `serde_core` and `serde_derive`),
    `serde_derive` (depends on `proc-macro2`,
    `quote`,
    and `syn`),
    `proc-macro2` (depends on `unicode-ident`),
    `quote` (depends on `proc-macro2`),
    `syn` (depends on `proc-macro2`,
    `quote`,
    `unicode-ident`),
    `thiserror 2.0.21` (depends on `thiserror-impl`),
    and `thiserror-impl` (depends on `proc-macro2`,
    `quote`,
    `syn`).
    The published lock also contains `criterion` and its dev graph,
    including `alloca` with dependency `cc` (`Cargo.lock` entries for `criterion`,
    `alloca`,
    and `cc`),
    which is not a normal runtime dependency.
  - Both app locks already hold:
    `memchr 2.8.4`,
    `serde 1.0.230`,
    `serde_core 1.0.230`,
    `serde_derive 1.0.230`,
    `proc-macro2 1.0.107`,
    `quote 1.0.47`,
    `syn 2.0.119` and `3.0.10`,
    `unicode-ident 1.0.27`,
    `thiserror 2.0.21` and `1.0.69`,
    and `thiserror-impl 2.0.21` and `1.0.69`.
    `rg '^name = "(bstr|postcard|cobs|feruca)"$'` on both locks found no entry.
  - Crates added beyond both app locks,
    with license from crates.io version metadata and each crate manifest:
    `feruca 0.13.0`,
    `MIT`;
    `bstr 1.13.1`,
    `MIT OR Apache-2.0`;
    `postcard 1.1.3`,
    `MIT OR Apache-2.0`;
    `cobs 0.3.0`,
    `MIT OR Apache-2.0`.
    Existing locked crates used by the transitives are already accepted;
    `memchr` is `Unlicense OR MIT` as seen in its manifest in the local registry cache.
  - Same-author packages:
    `feruca-mapper` at `https://github.com/theodore-s-beers/feruca-mapper` is the data generator named in `README.md:132-136`.
    GitHub repository metadata reports MIT and `pushed_at` `2026-11-01T18:38:02Z`.
    It is not a build dependency;
    its generated files are committed in feruca.
  - Catalog policy facts:
    `rust-catalog.toml:14-20` sets `minimumReleaseAge = 1440`,
    `minimumReleaseAgeStrict = true`,
    and `trustPolicy = "no-downgrade"`.
    crates.io reports `feruca 0.13.0` published `2026-11-01T18:54:16.865475Z`,
    before access on `2026-12-20`,
    with publisher `theodore-s-beers`;
    the crates.io owners API returns sole owner `theodore-s-beers`,
    matching the repository owner.
    `rg '^feruca' rust-catalog.toml` found no entry.
    The policy tool was not run and no catalog or lock change was made.
- Counterevidence and limits:
  the published crate `Cargo.lock` is not committed in the repository;
  it was packaged into the crate archive.
  The resolved versions in a future app lock could differ within the stated requirements and catalog policy.
  The `trustPolicy` outcome is not claimed because the catalog update and its sparse-index check were not run.
- Excerpt:
```text
# feruca Cargo.toml:13-22
[dependencies]
bstr = { version = "1.13.1", default-features = false }
postcard = { version = "1.1.3", default-features = false }
serde = { version = "1.0.229", features = ["derive"] }

[features]
pipeline-stats = []

[dev-dependencies]
criterion = "0.8.2"
```
```text
# published feruca 0.13.0 Cargo.lock:41-48
[[package]]
name = "bstr"
version = "1.13.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "6bb31b46c14244e20ee9984b11bf5c992b91fb6939fea616e3512c8baecdbe5f"
dependencies = [
 "memchr",
]
```
```text
# published feruca 0.13.0 Cargo.lock:130-137
[[package]]
name = "cobs"
version = "0.3.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "0fa961b519f0b462e3a3b4a34b64d119eeaca1d59af726fe450bbba07a9fc0a1"
dependencies = [
 "thiserror",
]
```
```text
# published feruca 0.13.0 Cargo.lock:359-367
[[package]]
name = "postcard"
version = "1.1.3"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "6764c3b5dd454e283a30e6dfe78e9b31096d9e32036b5d1eaac7a6119ccb9a24"
dependencies = [
 "cobs",
 "serde",
]
```
- Command and environment:
  `curl -sS https://crates.io/api/v1/crates/<crate>/<version>` for license and publish metadata,
  `curl -sS https://crates.io/api/v1/crates/feruca/owners`,
  `rg` on both app locks and `rust-catalog.toml`,
  `tar -xzf` and `cat` on the published crate archive,
  `gh api repos/theodore-s-beers/feruca-mapper`,
  from the clone and the worktree,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed;
  no candidate code executed and no package resolution or build run.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  the normal tree adds `feruca`,
  `bstr`,
  `postcard`,
  and `cobs` beyond both apps' locks,
  all under accepted permissive licenses;
  the rest of the transitive tree is already in both locks.
  A future catalog entry and policy run remain open.

### E-07 Production source, quality and security boundary

- Candidate and exact version:
  feruca `0.13.0`,
  commit `5ac1de908474d1e986d023d38b160909ac699158`.
- Claim and decision relevance:
  the source must be inspectable,
  understandable,
  and safe at the search boundary,
  with generated data boundaries and panic or error behavior recorded.
- Gate and status:
  open-source production-source and security-boundary records;
  outcome **pass with panic and generated-data limits**.
- Primary URL,
  document section and access date:
  `https://github.com/theodore-s-beers/feruca`,
  `src/lib.rs`,
  `src/collator.rs`,
  `src/cea.rs`,
  `src/cea_match.rs`,
  `src/cea_source.rs`,
  `src/tables.rs`,
  `src/normalize.rs`,
  `src/prefix.rs`,
  `src/ascii.rs`,
  `src/weights.rs`,
  `src/implicit.rs`,
  `src/consts.rs`,
  `tests`,
  accessed `2026-12-20`.
- Source findings:
  - Production source files outside `src/data` total `2703` lines in `16` files;
    generated data `.rs` files are `92` lines in `3` files.
    The largest production file is `src/ccc.rs` at `611` lines and it is generated;
    the largest hand-written file is `src/collator.rs` at `439` lines,
    followed by `src/cea.rs` at `299` lines and `src/cea_source.rs` at `246` lines.
    `src/prefix.rs` has `2` unit tests at lines `140-170`.
  - `src/lib.rs:6-9` sets `#![forbid(unsafe_code)]`,
    `#![deny(missing_docs)]`,
    and warns `clippy::pedantic`,
    `clippy::nursery`,
    and `clippy::cargo`.
    Modules are split by role:
    `ascii`,
    `ccc`,
    `cea`,
    `cea_match`,
    `cea_source`,
    `implicit`,
    `collator`,
    `consts`,
    `first_weight`,
    `normalize`,
    `prefix`,
    `sort_key`,
    `tables`,
    `types`,
    and `weights` (`src/lib.rs:11-34`).
  - Generated-code boundary:
    `src/ccc.rs`,
    `src/data/low_cldr.rs`,
    `src/data/low_ducet.rs`,
    and `src/data/implicit_weights.rs` say "Generated by feruca-mapper ... Do not edit.";
    the binary data files are deserialized into page-indexed `Vec` tables with postcard (`src/tables.rs:1-43`,
    `src/consts.rs:4-45`).
    `serde` derive generates deserialization code for the table structs (`src/tables.rs:1`,
    `src/tables.rs:10`,
    `src/tables.rs:17`,
    `src/tables.rs:26`,
    `src/tables.rs:32`,
    `src/tables.rs:38`).
    There is no other generated code in the candidate.
  - Panic and error handling:
    the embedded tables are decoded in `LazyLock` with `.unwrap()` (`src/consts.rs:7`,
    `src/consts.rs:12`,
    `src/consts.rs:21`,
    `src/consts.rs:30`,
    `src/consts.rs:35`,
    `src/consts.rs:40`,
    `src/consts.rs:45`).
    `collate` returns `Ordering`,
    not `Result`.
    Internal code uses `unwrap()` on lookahead (`src/cea_match.rs:27`,
    `src/cea_match.rs:31`,
    `src/cea_match.rs:61-65`,
    `src/cea_match.rs:90`;
    `src/cea.rs:241-245`),
    `assert!` on a pending row length (`src/cea.rs:278`),
    and `unreachable!()` arms (`src/cea.rs:247`,
    `src/cea.rs:274`,
    `src/prefix.rs:28`).
    A malformed embedded table would panic at first use.
    Invalid UTF-8 input is decoded through `bstr` with replacement character behavior (`README.md:120-128`;
    `tests/input_types.rs:18-26`).
  - Security boundary:
    `rg -n 'std::|use std|extern crate|#\[link|links =|build ='` over `src` and `Cargo.toml` found only
    `std::cmp::Ordering`,
    `std::sync::LazyLock`,
    `std::str::from_utf8`,
    and `Vec`;
    no filesystem,
    network,
    process,
    environment,
    credential,
    or foreign-function call exists in candidate source.
    The candidate source has no `unsafe`.
    Normal dependencies are existing crates plus `bstr`,
    `postcard`,
    and `cobs`;
    a search for `unsafe` in the checked dependency sources found uses in `bstr`,
    `postcard`,
    `serde`,
    `serde_core`,
    `memchr`,
    `thiserror-impl`,
    `proc-macro2`,
    `syn`,
    and `unicode-ident`,
    and none in `cobs`,
    `serde_derive`,
    `thiserror`,
    or `quote`.
    That is dependency surface,
    not a finding in feruca's own source.
  - Lint policy in the repository:
    the source declares component lints in `src/lib.rs:6-9`;
    CI runs only `cargo test`,
    not clippy,
    rustfmt,
    or coverage (E-08).
  - Counterevidence and limits:
    the README calls this a solo-developed simple implementation and says it is slower than ICU4C and faster than ICU4X in its own benchmark (`README.md:15-27`);
    neither performance claim was measured here.
    The generated data generator was not read.
- Excerpt:
```text
# feruca src/lib.rs:6-9
#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![warn(clippy::pedantic, clippy::nursery, clippy::cargo)]
#![allow(clippy::too_long_first_doc_paragraph)]
```
```text
# feruca src/consts.rs:6-7
pub static DECOMP: LazyLock<DecompTable> =
    LazyLock::new(|| postcard::from_bytes(DECOMP_DATA).unwrap());
```
```text
# feruca src/cea.rs:239-248
            // Try the current contiguous subset. The table supports contractions of length 2 or 3.
            let row = match match_len {
                2 => table.get2(entry, self.source.peek(1).unwrap()),
                3 => table.get3(
                    entry,
                    self.source.peek(1).unwrap(),
                    self.source.peek(2).unwrap(),
                ),
                _ => unreachable!(),
            };
```
- Command and environment:
  `wc -l`,
  `rg -n`,
  `nl -ba`,
  `sed`,
  and a `rg -l 'unsafe'` search in the local registry source of the normal dependency crates,
  from the clone and the worktree,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed;
  no candidate code executed.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  the production source is inspectable and separated into small modules,
  forbids unsafe in feruca,
  and has no filesystem,
  network,
  process,
  credential,
  or foreign-function surface.
  Panics are possible from embedded-table decoding and internal assertions,
  and dependencies include some unsafe code,
  as recorded.

### E-08 Tests and continuous integration

- Candidate and exact version:
  feruca `0.13.0`,
  commit `5ac1de908474d1e986d023d38b160909ac699158`.
- Claim and decision relevance:
  the skill requires inspecting upstream tests,
  fixtures,
  platform and feature matrices,
  coverage,
  and fuzz or mutation evidence before validation.
- Gate and status:
  open-source tests and CI gate;
  outcome **inspected,
  not run**,
  with recorded limits.
- Primary URL,
  document section and access date:
  `https://github.com/theodore-s-beers/feruca`,
  `tests/conformance.rs`,
  `tests/unicode18.rs`,
  `tests/cldr49.rs`,
  `tests/input_types.rs`,
  `tests/misc.rs`,
  `src/prefix.rs`,
  `benches/conformance.rs`,
  `.github/workflows/conformance.yml`,
  `test-data/18`,
  accessed `2026-12-20`.
- Source findings:
  - The repository has `17` `#[test]` attributes:
    `15` in the five files under `tests/` and `2` in `src/prefix.rs:140-170`.
    The integration files are `tests/conformance.rs` (`4` tests),
    `tests/unicode18.rs` (`4`),
    `tests/misc.rs` (`3`),
    `tests/cldr49.rs` (`2`),
    and `tests/input_types.rs` (`2`).
  - `tests/conformance.rs` reads the four `test-data/18/CollationTest_*_SHORT.txt` files,
    checks adjacent line ordering,
    counts failures,
    and skips any line with a surrogate code point (`tests/conformance.rs:4-59`).
    Its tests cover DUCET and CLDR in non-ignorable and shifted modes (`tests/conformance.rs:61-90`).
    The fixture headers report UCA Version `18.0.0` and UCD Version `18.0.0`
    (for example `test-data/18/CollationTest_NON_IGNORABLE_SHORT.txt:1-9`).
  - `tests/unicode18.rs:4-61` covers Tibetan discontiguous contractions,
    a Kannada contraction after a shared prefix,
    canonical reordering of new combining marks,
    and Unicode 18 implicit weights.
    `tests/cldr49.rs:4-23` covers CLDR 49 shift boundaries and DUCET versus CLDR symbol behavior.
    `tests/input_types.rs:5-26` covers byte input and invalid UTF-8 replacement.
    `tests/misc.rs:4-33` covers the two Arabic tailorings and capitalization.
    `src/prefix.rs:144-169` covers ASCII and multibyte UTF-8 boundary helpers.
  - `benches/conformance.rs:1-84` is a Criterion benchmark over the four conformance files;
    `criterion` is a dev-dependency (`Cargo.toml:21-22`,
    `Cargo.toml:27-29`).
  - CI `.github/workflows/conformance.yml:16-29` has one job on `ubuntu-latest`:
    `actions/checkout@v6`,
    `rustup default nightly`,
    and `cargo test`.
    There is no CI matrix,
    no pinned nightly date,
    no Windows,
    macOS,
    or Android target,
    no clippy,
    no rustfmt,
    no coverage job,
    and no required or optional other job.
  - No fuzzing,
    property-testing,
    or mutation-testing harness,
    configuration,
    corpus,
    or CI wiring was found by the source search.
    No coverage configuration or published coverage report was found.
  - The published crate excludes `/.github/`,
    `/benches/`,
    `/test-data/`,
    and `/tests/` (`Cargo.toml:11`);
    the published archive file list confirms only `src`,
    `Cargo.toml`,
    `Cargo.toml.orig`,
    `Cargo.lock`,
    `.cargo_vcs_info.json`,
    `.gitignore`,
    `LICENSE`,
    and `README.md` are present.
    Running `cargo test` on the published crate would not reach the integration tests or test data.
  - Counterevidence and limit:
    the tests were not run in this round;
    no pass or failure claim is made.
    The dev-dependency tree in the published lock includes `alloca` depending on `cc`;
    a full repository test run may compile a C compiler dependency even though the normal library build does not need one.
- Excerpt:
```text
# feruca tests/conformance.rs:61-91
#[test]
fn ducet_non_ignorable() {
    conformance(
        "test-data/18/CollationTest_NON_IGNORABLE_SHORT.txt",
        &mut Collator::new(Tailoring::Ducet, false, false),
    );
}

#[test]
fn ducet_shifted() {
    conformance(
        "test-data/18/CollationTest_SHIFTED_SHORT.txt",
        &mut Collator::new(Tailoring::Ducet, true, false),
    );
}

#[test]
fn cldr_non_ignorable() {
    conformance(
        "test-data/18/CollationTest_CLDR_NON_IGNORABLE_SHORT.txt",
        &mut Collator::new(Tailoring::default(), false, false),
    );
}

#[test]
fn cldr_shifted() {
    conformance(
        "test-data/18/CollationTest_CLDR_SHIFTED_SHORT.txt",
        &mut Collator::new(Tailoring::default(), true, false),
    );
}
```
```text
# feruca .github/workflows/conformance.yml:16-29
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - name: Check out repository
        uses: actions/checkout@v6
        with:
          persist-credentials: false

      - name: Use nightly Rust
        run: rustup default nightly

      - name: Run tests
        run: cargo test
```
- Command and environment:
  `rg -n '#\[test\]|fuzz|proptest|mutant|coverage'`,
  `wc -l`,
  `nl -ba`,
  `sed`,
  `tar -tzf` on the published crate,
  from the clone and the worktree,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed;
  no candidate test,
  build,
  or benchmark was run.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  upstream has conformance and version tests plus one CI test job on Ubuntu with a floating nightly.
  The tests are not in the published crate,
  CI has no other platform or lint matrix,
  and no fuzz,
  mutation,
  or coverage evidence exists.
  Validation remains unrun.

### E-09 Maintenance audit

- Candidate and exact version:
  feruca `0.13.0`,
  commit `5ac1de908474d1e986d023d38b160909ac699158`.
- Claim and decision relevance:
  the skill requires maintenance activity,
  review and merge behavior,
  release delivery,
  stale issues and maintainer concentration to be checked rather than inferred from stars or issue count.
- Gate and status:
  maintenance audit;
  outcome **active releases with low tracker activity and single-maintainer concentration**.
- Primary URL,
  document section and access date:
  GitHub issues,
  pull requests,
  commits,
  releases,
  tags,
  and security advisories for `theodore-s-beers/feruca`,
  queried `2026-12-20`.
- Sample method and counts:
  - Issues updated in `2025-12-20..2026-12-20`:
    `0`.
    The all-issues GitHub endpoint returned only pull requests,
    with `0` open issues;
    no issue was created in the window or found in repository history.
  - Pull requests updated in `2025-12-20..2026-12-20`:
    `2`,
    so both were inspected.
    Pull request 8,
    "move utf-8 decoding in-house",
    by `theodore-s-beers`,
    created `2026-11-07T19:28:28Z`,
    merged by the same maintainer at `2026-11-07T19:31:23Z`,
    `0` comments,
    `0` review comments,
    `379` additions,
    `17` deletions,
    one commit.
    Pull request 7,
    "replace bincode with postcard",
    by `theodore-s-beers`,
    created `2026-01-31T03:28:46Z`,
    merged by the same maintainer at `2026-01-31T03:37:12Z`,
    `0` comments,
    `0` review comments,
    `38` additions,
    `60` deletions,
    one commit.
    Maintainer comments and actions:
    no issue comments or review comments;
    both were self-authored and self-merged.
    Outside the window,
    pull request 5 by external author `TS60`,
    "Collator:
    prevent repeated allocations",
    was merged `2024-02-03T19:33:41Z` with one comment;
    dependabot pull requests 1 to 4 and 6 were closed before 2025.
  - Commits in the 12-month window:
    `29`,
    all authored by `theodore-s-beers`.
  - Releases and publish:
    `34` releases from `v0.1.0` on `2022-07-05T17:10:31Z` to `v0.13.0` on `2026-11-01T18:48:47Z`;
    the latest crates.io publish is `0.13.0` at `2026-11-01T18:54:16.865475Z`;
    the `v0.13.0` release body links the compare range `v0.12.0...v0.13.0`.
    No `CHANGELOG` file exists in the tree;
    release notes are the changelog record.
    Commit `755c6c0b29e1` "move utf-8 decoding in-house" is dated `2026-11-07T18:56:41Z` and is on `main` after the `v0.13.0` tag;
    no newer tag or release exists at access,
    so that merged pull request has not reached a release.
    Pull request 7 was merged before the `v0.12.0` release `2026-06-13T04:09:32Z`.
  - Security advisories:
    `gh api repos/theodore-s-beers/feruca/security-advisories` returned `0` entries.
  - Maintainer concentration:
    the sole repository owner and crates.io owner is `theodore-s-beers`;
    the `0.13.0` publisher is `theodore-s-beers`;
    all `29` commits in the window are by that maintainer.
- Counterevidence and limits:
  the tracker is low-signal because it has no issues,
  not because it is healthy;
  the audit found no stale unanswered bugs because no issues exist.
  The repository was pushed at `2026-11-07T19:31:25Z`;
  no abandonment statement or comment was found.
  The sample covers the last 12 months and all pull requests in that window.
- Excerpt:
```text
# GitHub API pull request sample, 2026-12-20
PR 8: theodore-s-beers, created 2026-11-07T19:28:28Z, merged 2026-11-07T19:31:23Z, comments 0, review_comments 0
PR 7: theodore-s-beers, created 2026-01-31T03:28:46Z, merged 2026-01-31T03:37:12Z, comments 0, review_comments 0
```
- Command and environment:
  `gh api -X GET search/issues -f q='repo:theodore-s-beers/feruca is:issue updated:2025-12-20..2026-12-20'`,
  `gh api -X GET search/issues -f q='repo:theodore-s-beers/feruca is:pr updated:2025-12-20..2026-12-20'`,
  `gh api 'repos/theodore-s-beers/feruca/issues?state=all&per_page=100'`,
  `gh api 'repos/theodore-s-beers/feruca/commits?since=2025-12-20T00:00:00Z&per_page=100'`,
  `gh api repos/theodore-s-beers/feruca/pulls/8`,
  `gh api repos/theodore-s-beers/feruca/pulls/7`,
  `gh api repos/theodore-s-beers/feruca/pulls/5`,
  `gh api repos/theodore-s-beers/feruca/releases`,
  `gh api repos/theodore-s-beers/feruca/releases/tags/v0.13.0`,
  `gh api repos/theodore-s-beers/feruca/releases/tags/v0.12.0`,
  `gh api repos/theodore-s-beers/feruca/security-advisories`,
  and `gh api repos/theodore-s-beers/feruca`,
  from the worktree,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed;
  no service was written to.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  releases are regular,
  the maintainer responds within minutes to their own pull requests,
  commits are concentrated in one maintainer,
  no issues or external contributors appeared in the last year,
  and one merged change is not yet released.

### E-10 Provenance and published artifact mapping

- Candidate and exact version:
  feruca `0.13.0`,
  tag `v0.13.0`,
  commit `5ac1de908474d1e986d023d38b160909ac699158`.
- Claim and decision relevance:
  the native,
  Wasm,
  and generated-code overlay and the build-provenance hard gate need source-to-artifact mapping and a pinned revision.
- Gate and status:
  open-source provenance gate;
  outcome **pass** with a generated-data generator limit.
- Primary URL,
  document section and access date:
  `https://github.com/theodore-s-beers/feruca`,
  `https://github.com/theodore-s-beers/feruca-mapper`,
  `https://crates.io/crates/feruca/0.13.0`,
  accessed `2026-12-20`.
- Findings:
  - Clone origin:
    `gh repo clone theodore-s-beers/feruca <folder> -- --depth 1 --branch v0.13.0`.
    The clone is at detached tag `v0.13.0`,
    commit `5ac1de908474d1e986d023d38b160909ac699158`,
    committed `2026-11-01T13:40:51-05:00`.
    `git remote set-url --push origin DISABLED` was run in the clone.
  - The GitHub tag `v0.13.0` points to the same commit.
    The release `v0.13.0` has `target_commitish` equal to that commit and published at `2026-11-01T18:48:47Z`.
  - crates.io version `0.13.0` was published at `2026-11-01T18:54:16.865475Z` by `theodore-s-beers`,
    with checksum `f10c49eaccd4ee15394467c54ed0634bb8110afff58f6b6ba20101892190360f`
    and crate size `526999` bytes.
  - The downloaded archive's `sha256sum` equals that checksum.
    `.cargo_vcs_info.json` records commit `5ac1de908474d1e986d023d38b160909ac699158`.
    `diff -rq` between the clone's `src` and the published crate's `src` printed nothing;
    `diff` on `Cargo.toml` against `Cargo.toml.orig` printed nothing;
    `diff` on `LICENSE` printed nothing.
    The published `Cargo.toml` is the normalized Cargo form with `build = false` and autogenerated flags.
  - The published archive includes `Cargo.lock` generated by Cargo,
    which is absent from the repository because `.gitignore` lists `/Cargo.lock`.
    Its normal tree uses `bstr 1.13.1`,
    `postcard 1.1.3`,
    `cobs 0.3.0`,
    `serde 1.0.229`,
    `thiserror 2.0.21`,
    and their transitives.
  - Generated data files under `src/data` match between tag and published crate and are stated to come from `theodore-s-beers/feruca-mapper` (`README.md:132-136`).
    GitHub metadata for `feruca-mapper` reports MIT,
    created `2022-07-19T23:16:41Z`,
    and pushed `2026-11-01T18:38:02Z`,
    with a `generated` directory and generator source listed in its repository contents.
    That repository was not cloned;
    the generated bytes in feruca were not regenerated or independently verified against the mapper.
  - There is no release asset,
    no prebuilt binary,
    no Wasm file,
    and no build script in feruca.
- Counterevidence and limits:
  the data generator's source mapping is stated by README and repository metadata but not rebuilt;
  the crate has the crates.io checksum and a GitHub tag,
  not a separate signature or artifact manifest.
  The post-tag `main` commit is not part of this artifact.
- Excerpt:
```text
# GitHub tag and release lookup, 2026-12-20
tag v0.13.0 -> 5ac1de908474d1e986d023d38b160909ac699158
release v0.13.0 published_at 2026-11-01T18:48:47Z, target_commitish 5ac1de908474d1e986d023d38b160909ac699158
crates.io 0.13.0 checksum f10c49eaccd4ee15394467c54ed0634bb8110afff58f6b6ba20101892190360f
```
- Command and environment:
  `gh repo clone`,
  `git remote set-url --push origin DISABLED`,
  `git log -1 --format='%H %cI %s'`,
  `git tag --points-at HEAD`,
  `gh api repos/theodore-s-beers/feruca/git/ref/tags/v0.13.0`,
  `gh api repos/theodore-s-beers/feruca/releases/tags/v0.13.0`,
  `curl -sSL https://crates.io/api/v1/crates/feruca/0.13.0/download`,
  `sha256sum`,
  `tar -tzf`,
  `tar -xzf`,
  `diff -rq`,
  `diff`,
  `cat .cargo_vcs_info.json`,
  and `gh api repos/theodore-s-beers/feruca-mapper`,
  from the worktree,
  the clone,
  and the scratch directory,
  Linux x86-64 host without a container or VM,
  exit status 0,
  elapsed not timed;
  no candidate code executed.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  the tag,
  commit,
  crate archive,
  source tree,
  and checksum map to one revision,
  and the crate contains no prebuilt or native artifact.
  Generated data is credibly mapped to the same-author mapper by statement and matching committed bytes,
  but the generator was not rerun.

## Execution manifest (not run)

No command in this manifest was run.
This is the external execution gate manifest for the next step;
execution stops here.

### Candidate, revision and artifacts

- Candidate:
  feruca `0.13.0`,
  `https://github.com/theodore-s-beers/feruca`.
- Pinned revision:
  tag `v0.13.0`,
  commit `5ac1de908474d1e986d023d38b160909ac699158`,
  tree from that commit.
- Clone origin:
  `gh repo clone theodore-s-beers/feruca <scratch>/feruca -- --depth 1 --branch v0.13.0`.
  The repository clone has no `Cargo.lock`;
  the published crate archive at checksum `f10c49eaccd4ee15394467c54ed0634bb8110afff58f6b6ba20101892190360f`
  contains a `Cargo.lock` and omits `tests`,
  `test-data`,
  `benches`,
  and `.github`.
  The planned full-repository test run uses the repository clone plus its dev-dependency `criterion`;
  a packaged-source check would use the published archive separately.
- Prebuilt artifact checksum:
  none is used;
  the crates.io checksum recorded in this file identifies the source archive.
- Source archive:
  git checkout at commit `5ac1de908474d1e986d023d38b160909ac699158`;
  data files are committed in `src/data`.

### Top-level commands planned

- Dependency-fetch phase,
  inspected and separated before the test run:
  resolve and fetch the crates in the repository `Cargo.toml`,
  including dev-dependency `criterion 0.8.2`,
  from crates.io.
  Planned endpoints:
  `index.crates.io`,
  `static.crates.io`,
  and `crates.io`.
  This phase must be recorded before network is disabled.
- Upstream test path:
  in a disposable copy of the repository snapshot at the pinned commit,
  `cargo test --offline`.
  This runs the library unit tests,
  the five integration test files,
  doctests,
  and compiles the dev-dependency tree.
  A separate packaged-source check,
  `cargo test --locked --offline`,
  in the extracted published crate would exercise only the packaged unit tests and doctests because integration tests and test data are excluded.
- No build or measurement command is run by this file.

### Statically discovered commands and reachable paths

- Build and test:
  - `cargo` invokes `rustc` to compile the library,
    proc-macro crates,
    test binaries,
    and doctests.
  - `serde` build script (`serde 1.0.230` or the resolved version in the app lock) writes `OUT_DIR/private.rs` and runs `rustc --version`.
  - `thiserror` build script (`thiserror 2.0.21`) writes `OUT_DIR/private.rs` and compiles a probe with `rustc`;
    it does not call a C compiler.
  - `serde_derive`,
    `thiserror-impl`,
    `proc-macro2`,
    `quote`,
    `syn`,
    and `unicode-ident` compile proc-macro dependencies.
  - The dev-dependency tree in the published lock includes `criterion` and `alloca` with dependency `cc`;
    a full `cargo test` may invoke a C compiler through that dev graph,
    while feruca's normal dependency graph does not.
  - `tests/conformance.rs:5` reads `test-data/18/CollationTest_CLDR_NON_IGNORABLE_SHORT.txt`,
    `test-data/18/CollationTest_CLDR_SHIFTED_SHORT.txt`,
    `test-data/18/CollationTest_NON_IGNORABLE_SHORT.txt`,
    and `test-data/18/CollationTest_SHIFTED_SHORT.txt`.
  - `benches/conformance.rs` reads the same four files;
    `cargo test` compiles the benchmark target only when requested by its target selection.
  - The build writes under `CARGO_TARGET_DIR` or `target/`,
    and temporary files under `TMPDIR`.
  - No candidate lifecycle script,
    generated command,
    plugin,
    network call,
    or native/Wasm host function exists.
- Runtime path:
  `feruca::Collator::collate` calls only the compiled-in tables and Rust `std`;
  no filesystem,
  network,
  process,
  or environment access exists in source.
- Files inspected to establish this manifest:
  `Cargo.toml`,
  `src/lib.rs`,
  `src/consts.rs`,
  `src/collator.rs`,
  `src/tables.rs`,
  `tests/*.rs`,
  `benches/conformance.rs`,
  `.github/workflows/conformance.yml`,
  the published crate `Cargo.lock`,
  and the dependency manifests in the local registry cache.

### Isolation, ceilings and policy

- Planned container base:
  `docker.io/cachyos/cachyos-v4:latest`,
  else `docker.io/cachyos/cachyos-v3:latest`,
  else `docker.io/cachyos/cachyos:latest`,
  per [`doc/decision/container-base-distro.md`](../decision/container-base-distro.md).
  The repository decision keeps `latest` with no digest;
  no image was pulled and no digest is known for this manifest.
  A later run on a non-x86-64 host would use Alpine per that decision.
- Planned resource ceilings:
  2 GiB memory,
  2 CPUs,
  process limit 512,
  file-descriptor limit 1024,
  private scratch volume sized for source,
  target build,
  HOME and logs (at least 4 GiB),
  and bounded wall-clock ceilings enforced by the supervising process or container boundary:
  300 seconds for dependency fetch,
  600 seconds for `cargo test`,
  300 seconds for a single target compile if added.
  These are planned manifest limits only;
  no workload was measured here.
- Credential and environment policy:
  no ambient credentials;
  only named environment variables for `HOME`,
  `CARGO_HOME`,
  `CARGO_TARGET_DIR`,
  `TMPDIR`,
  `TERM`,
  and `LANG`;
  no real home-directory mount;
  disposable HOME under the private volume;
  repository snapshot copy read-write inside the private volume,
  original clone mounted read-only;
  no host session bus;
  `DBUS_SESSION_BUS_ADDRESS` unset.
- Network policy:
  fetch crates in a separately inspected preparation phase;
  test and measurement run with network disabled.
  Planned endpoints during preparation only:
  `index.crates.io`,
  `static.crates.io`,
  and `crates.io`.
  No candidate code performs network calls.
- Success condition:
  `cargo test --offline` exits 0 and its output names the expected unit and integration tests,
  including `tests/conformance.rs`,
  `tests/unicode18.rs`,
  `tests/cldr49.rs`,
  `tests/input_types.rs`,
  `tests/misc.rs`,
  and the `src/prefix.rs` tests;
  and a target compile,
  when added,
  exits 0 for the named desktop and Android targets.
- Failure and stop condition:
  any nonzero exit,
  missing expected test name,
  undeclared command,
  network endpoint,
  write outside the private volume,
  or missing target output is a failure.
  On an undeclared command or path,
  stop,
  update this manifest,
  inspect it,
  and continue only after review.
- Cleanup:
  stop only the container and processes started for this manifest;
  copy logs and measurements into the run's `keep/` location;
  remove the private scratch volume;
  no cleanup of any other process or repository file.

## Limits and open questions

- This file is unapproved and non-final.
  It records source evidence only and recommends nothing.
- The candidate was not built or executed,
  so every behavioral statement is a source-reading claim,
  except the measured file sizes and counts named in E-04,
  E-07,
  and E-08 and the HTTP metadata reads named in E-01,
  E-05,
  E-06,
  E-09,
  and E-10.
- Size and speed measurement belong to the later round;
  this file only records the source data sizes and the repository's own performance claims.
- Primary strength with canonical decomposition cannot be asked for through the current public API;
  this is a requirement-relevant fact for the owner's later decision.
- Sort keys are not exposed publicly;
  callers get pairwise comparison only.
- One collator value cannot be used concurrently through `&self`.
- The generated data's generator (`feruca-mapper`) was not cloned or rerun.
- The rust-catalog release-age and `no-downgrade` policy check was not executed,
  and no catalog entry or lockfile was changed.
- The `icu_collator` and `rust_icu` candidates belong to other runs and were not read or recorded here.
