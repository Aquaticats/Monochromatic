# Evidence on rust_icu_ucol for the shared Search tie order (2026-12-20)

Not final and not approved.
No candidate is recommended and no candidate is scored in this file.
Only the owner declares completion (rule `SGO`).

## Status and scope

- Candidate:
  rust_icu,
  `https://github.com/google/rust_icu`,
  crate `rust_icu_ucol` version `5.8.0`.
- Subject:
  whether `rust_icu_ucol` can order tied Search results the same way on the desktop and Android music players,
  as required by the [decision record][decision],
  section "The order of tied Search results on Android".
- Lifecycle phase:
  screened and exited at a screening hard gate.
  The hard constraint on required platforms and a build from source alone failed;
  the candidate is not hard-gate confirmed,
  not validated,
  not scored and not recommended.
- What this file contains:
  the candidate ledger row,
  the outcome at each screening hard gate,
  the targeted source evidence with its compact evidence records,
  the readings this round checked and disagreed with,
  and an unexecuted external execution manifest.
- What this file does not do:
  it compares no candidates,
  ranks nothing,
  assigns no score,
  recommends nothing,
  and edits no decision record,
  product code or other candidate file.
  The later vet report owns any comparison and recommendation.
- Governing skill:
  [`.claude/skills/choosing-technology/SKILL.md`](../../.claude/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`
  (2026-12-15T09:50:59-05:00),
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
  The `.agents` copy has the same SHA-256.
- Started:
  2026-12-20T09:56:16-05:00.
- Last updated:
  2026-12-20T10:16:22-05:00.
- Reading environment:
  Linux 7.3.9-2-cachyos x86_64,
  no container or VM.
  All commands in this round were reads,
  clones,
  downloads of source archives,
  and `gh` or `curl` metadata reads;
  no candidate build,
  test,
  example or binary was executed.
- Open items:
  no candidate code was run,
  so no behavior,
  allocation or speed measurement was run;
  the chosen ICU4C release,
  its data version and its size per target are not fixed by `rust_icu`;
  whether the owner would allow shipping an ICU4C copy with the Android,
  Windows and macOS binaries is a design question for the later round.
- Who checked:
  this Pi writer wrote and checked this file;
  no independent reviewer has read it.

## Candidate ledger

Each row is a subsection giving candidate,
discovery source,
base category,
overlays and screening result.

### rust_icu (rust_icu_ucol)

- Candidate:
  `rust_icu`,
  `https://github.com/google/rust_icu`,
  release tag `5.8.0` at commit `af1ad608735015ebe893c26f526c1f966d8c6e57`,
  crate `rust_icu_ucol` `5.8.0`.
- Discovery source:
  the brief for this round,
  from the [decision record][decision],
  section "The order of tied Search results on Android",
  which asks for a Rust collator to be researched and measured.
  No registry or web candidate enumeration was run;
  this round vets the one named candidate only.
- Base category:
  inspectable open-source local technology.
- Overlays:
  - native,
    Wasm,
    prebuilt binary,
    or generated-code boundary:
    active;
    `bindgen` generates FFI bindings and the crate links an external ICU4C native library.
  - multi-platform or browser-baseline claim:
    active;
    the shared index must build for Linux,
    `x86_64-pc-windows-gnu`,
    `aarch64-apple-darwin`,
    `aarch64-linux-android` and `x86_64-linux-android` at minSdk 26.
  - incumbent dependency replacement:
    not applicable as a library replacement;
    the desktop's own `collation_key` and Android's platform `Collator` are being replaced by a shared crate.
  - high-trust execution in an agent,
    plugin,
    hook,
    CI runner,
    or credential boundary:
    not applicable;
    the crate would run inside the two music players,
    not in a credential or agent boundary.
  - sensitive data,
    privacy,
    compliance,
    residency,
    retention or geography:
    not applicable.
- Screening result:
  exited on hard constraint H1 and the required-platform screening gate;
  not hard-gate confirmed,
  not validated,
  not scored and not recommended.

## Context and hard constraints

The relevant owner decision is the [decision record][decision],
lines 80 to 101.
The owner chose "Research a shared collator first",
whose option text says:
"before step 7 I research a Rust collator (ICU4X is the candidate;
I have not yet read what it offers),
measure its size and speed,
and bring you the result.",
with pros "locale-aware order on both apps" and cons "changes the desktop's order too,
adds a dependency and delays Android's switch."

The measured context from the brief and the repository:

- Android orders tied results with `Collator.getInstance(Locale.ROOT)`
  at `PRIMARY` strength and `CANONICAL_DECOMPOSITION`
  in `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FolderRail.kt`,
  `railCollator()` at lines 266 to 270,
  and caches one `CollationKey` per candidate name in
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchIndexRank.kt`,
  `collationKeyOf` at lines 210 to 212.
- The desktop orders by `collation_key` in `package/music-player/desktop-app/src/folder_rail.rs`,
  lines 221 to 230:
  lowercased,
  NFD,
  combining marks dropped,
  then code point.
  `package/music-player/desktop-app/src/search_index_rank.rs`,
  lines 139 to 144,
  calls it once per displayed name.
- The shared index is Rust edition 2024 on the repository-pinned toolchain.
  Its release targets include `x86_64-pc-windows-gnu` and `aarch64-apple-darwin`
  (`package/monorepo-task/core-exec/src/music-player-release-platforms.ts:204-270`)
  and Android `aarch64-linux-android` and `x86_64-linux-android` at minSdk 26
  (`package/music-player/android-app/app/build.gradle.kts:79-87`),
  built through `cargo-ndk`
  (`package/music-player/android-app/BUILD:10`),
  with no system library the NDK does not ship.
- The scale is one million tracks and a result page holds up to 500 rows.
- Both apps accept the licenses listed in `package/music-player/android-app/rust/about.toml` and
  `package/music-player/desktop-app/about.toml`.
- Registry dependencies come from `rust-catalog.toml`,
  with release-age and no-downgrade trust policy
  (`doc/decision/rust-dependency-catalog.md`).

Hard constraints applied to this vet:

- H1 required target build:
  source builds on the repository-pinned Rust toolchain for Linux,
  `x86_64-pc-windows-gnu`,
  `aarch64-apple-darwin`,
  and Android `aarch64-linux-android` and `x86_64-linux-android` at minSdk 26 through `cargo-ndk`,
  with no system library the NDK does not ship and no separate download at build time.
- H2 collation behavior:
  orders text by the Unicode Collation Algorithm with CLDR root tailoring,
  can be asked for root locale,
  primary strength and canonical decomposition,
  and offers sort keys or comparisons usable by the ranker.
- H3 license and provenance:
  license compatible with LGPL-3.0-or-later and both apps' accepted lists,
  source inspectable,
  and published source mapped to an inspectable build provenance.

## Screening hard gates

Skill screening gates are listed with their outcomes first,
then each gate has its evidence record.

- Category mismatch:
  pass;
  the crate is a collation library for locale-sensitive string ordering.
- Hard-constraint failure:
  fail;
  H1 fails because the crate needs an external ICU4C library for every target
  and the Android NDK at minSdk 26 has no ICU library.
- Incompatible license or terms:
  pass;
  the six Rust crates are Apache-2.0,
  all added Cargo crates use accepted licenses,
  and ICU4C itself uses Unicode-3.0,
  which both apps accept.
- Required source unavailable:
  pass;
  the tag and all six published crate archives were fetched and match.
- High-trust code is proprietary or uninspectable:
  not applicable and pass;
  there is no high-trust agent or credential boundary,
  and the wrapper source is public and inspectable.
- Native,
  Wasm,
  or prebuilt provenance cannot be mapped to source:
  pass for the Rust crates and checked-in generated bindings;
  the external ICU4C library is not shipped or pinned by the crate,
  so its own source-to-artifact provenance would have to come from whichever copy is supplied.
- Build provenance is unknown:
  pass with a limit;
  the published crates map to a commit two commits after the tag whose only changes are release CI files,
  and the source bytes match the tag;
  no reproducible-binary check was run.
- Security boundary required by the use cannot be established:
  not applicable to a credential or network boundary;
  the `ucol` path has no network,
  filesystem or process calls in its source,
  and its unsafe FFI boundary is recorded under source quality.
- Reproducible validation has no inspectable path:
  pass;
  the Cargo manifests,
  lock and CI workflows are inspectable,
  but nothing was executed this round.
- Required platform or browser is unsupported:
  fail;
  Android minSdk 26 has no NDK ICU library,
  Windows GNU and macOS have no system ICU4C development library,
  and the crate bundles none.

### Screening gate: category mismatch

- Candidate and version:
  `rust_icu_ucol` `5.8.0`,
  tag `5.8.0`,
  commit `af1ad608735015ebe893c26f526c1f966d8c6e57`.
- Claim and decision relevance:
  the candidate is a collator binding rather than a different component class;
  it is relevant to the shared Search tie order.
- Gate and status:
  category fit;
  pass.
- Primary URL,
  section and access date:
  `https://crates.io/crates/rust_icu_ucol` and the cloned repository,
  `rust_icu_ucol/src/lib.rs` lines 15 to 26,
  accessed 2026-12-20.
- Clone path,
  commit and source excerpt:
  `~/temp/agent/vet-rust-icu-ucol-for-the-shared-search-tie-order-scratch/rust-icu-5.8.0-source`,
  tag `5.8.0`,
  `rust_icu_ucol/src/lib.rs:15-26`:
  it names "collation" and "locale-sensitive string ordering" based on ICU's `ucol.h`.
- Corroboration and counterevidence:
  none needed;
  the crate description at `rust_icu_ucol/Cargo.toml:11-15` names `ucol.h` and collation support.
- Command and environment:
  file reads only on Linux x86_64;
  no container;
  exit status 0.
- Outcome and reason:
  pass;
  it fits the collator category.

### Screening gate: hard-constraint failure

- Candidate and version:
  `rust_icu_ucol` `5.8.0`,
  tag `5.8.0`,
  commit `af1ad608735015ebe893c26f526c1f966d8c6e57`.
- Claim and decision relevance:
  H1 requires all named targets to build from source without a system library the NDK does not ship;
  failure removes the candidate before finalist validation.
- Gate and status:
  hard constraint H1;
  fail.
- Primary URL,
  section and access date:
  repository source and Android NDK r30 headers and libraries read 2026-12-20;
  Android Developers page "Unicode and internationalization support" section "ICU4C on Android",
  accessed 2026-12-20;
  `https://developer.android.com/guide/topics/resources/internationalization`.
- Clone path,
  commit and source range:
  `~/temp/agent/vet-rust-icu-ucol-for-the-shared-search-tie-order-scratch/rust-icu-5.8.0-source`,
  tag `5.8.0`,
  `rust_icu_sys/build.rs:414-466`,
  `rust_icu_sys/Cargo.toml:1-11`,
  `rust_icu_sys/src/lib.rs:22-64`.
  The build script emits `dylib=icuuc`,
  `icui18n`,
  `icudata`,
  or Windows `icuuc`,
  `icuin`,
  `icudt`,
  and expects an ICU library to be installed or supplied.
- Corroboration and counterevidence:
  Android Developers says Android exposes a subset of ICU4C through `libicu.so` from Android 12 (API level 31),
  not `libicuuc.so` or `libicui18n.so`,
  and some C APIs are unavailable.
  The installed NDK r30 has no `libicu.so` at API 26 through 30;
  API 31 `libicu.so` exports no `ucol` symbol;
  API 33 `libicu.so` exports 25 unversioned `ucol` symbols,
  while `rust_icu` links ICU library names and expects versioned symbols when renaming is on.
- Command and environment:
  `pkg-config --modversion icu-i18n`,
  `icuinfo`,
  `llvm-nm -D` on NDK r30 stubs,
  and `rg` reads,
  run on Linux x86_64 without a container;
  exit status 0 for all probes.
- Outcome and reason:
  fail;
  the candidate cannot meet H1 on Android at minSdk 26 without shipping an ICU4C copy,
  and it bundles none.

### Screening gate: incompatible license or terms

- Candidate and version:
  `rust_icu_ucol` `5.8.0` and its five workspace dependencies
  (`rust_icu_sys`,
  `rust_icu_common`,
  `rust_icu_uenum`,
  `rust_icu_ustring`,
  `rust_icu_release`).
- Claim and decision relevance:
  every dependency must be under a license both music player apps accept.
- Gate and status:
  license and terms;
  pass.
- Primary URL,
  section and access date:
  `https://crates.io/api/v1/crates/rust_icu_ucol/5.8.0` and sibling crate endpoints,
  read 2026-12-20;
  `LICENSE` in the clone;
  `package/music-player/android-app/rust/about.toml:16-28`
  and `package/music-player/desktop-app/about.toml:28-41`.
- Clone path,
  commit and source excerpt:
  `~/temp/agent/vet-rust-icu-ucol-for-the-shared-search-tie-order-scratch/rust-icu-5.8.0-source`,
  tag `5.8.0`;
  `rust_icu_ucol/Cargo.toml:1-8` has `license = "Apache-2.0"`;
  `LICENSE:1-3` is the Apache License,
  Version 2.0;
  `rust_icu_ucol/LICENSE` has the same SHA-256 as the root `LICENSE`.
- Corroboration and counterevidence:
  added Cargo crates and their licenses:
  `paste` `1.0.15` is MIT OR Apache-2.0,
  `anyhow` `1.0.105` is MIT OR Apache-2.0,
  `thiserror` `1.0.69` is MIT OR Apache-2.0,
  `libc` `0.2.191` is MIT OR Apache-2.0,
  `log` `0.4.35` is MIT OR Apache-2.0,
  `lazy_static` `1.5.1` is MIT OR Apache-2.0,
  and build-time `bindgen` `0.69.5` is BSD-3-Clause.
  All are in both apps' `accepted` lists.
  External ICU4C is Unicode-3.0 (host `/usr/share/licenses/icu/LICENSE` begins "UNICODE LICENSE V3"),
  also in both lists;
  it is not a Cargo crate,
  so `cargo-about` will not notice it unless the copy is supplied separately.
- Command and environment:
  `curl` against crates.io API and local `sha256sum`,
  Linux x86_64,
  no container;
  exit status 0.
- Outcome and reason:
  pass;
  no license conflict was found.

### Screening gate: required source unavailable

- Candidate and version:
  `rust_icu` tag `5.8.0`,
  crates `5.8.0`.
- Claim and decision relevance:
  the source and published artifacts must be obtainable for inspection.
- Gate and status:
  source availability;
  pass.
- Primary URL,
  section and access date:
  `https://github.com/google/rust_icu/releases/tag/5.8.0`
  and `https://crates.io/crates/rust_icu_ucol/5.8.0`,
  accessed 2026-12-20.
- Clone path,
  commit and source excerpt:
  the shallow clone at tag `5.8.0` resolves to `af1ad608735015ebe893c26f526c1f966d8c6e57`;
  all six crate archives downloaded and hashed.
- Corroboration and counterevidence:
  `.cargo_vcs_info.json` in each published crate records commit `989cfaa6dd67727d159296f4f51e91c7869daf47`;
  `gh api` compare of tag `5.8.0` to that commit reports two commits ahead,
  changing only `.github/workflows/auto_release.yml` and `release-please-config.json`.
- Command and environment:
  `gh repo clone`,
  `curl`,
  `tar`,
  `sha256sum`,
  `diff`,
  Linux x86_64,
  no container;
  exit status 0.
- Outcome and reason:
  pass;
  source is available.

### Screening gate: high-trust code is proprietary or uninspectable

- Candidate and version:
  `rust_icu_ucol` `5.8.0`.
- Claim and decision relevance:
  the crate is not used in an agent,
  plugin,
  hook,
  CI runner or credential boundary,
  so the high-trust overlay is not active;
  the source must still be inspectable.
- Gate and status:
  high-trust inspection;
  not applicable and pass.
- Primary URL,
  section and access date:
  public clone at tag `5.8.0`,
  read 2026-12-20.
- Clone path,
  commit and source excerpt:
  `~/temp/agent/vet-rust-icu-ucol-for-the-shared-search-tie-order-scratch/rust-icu-5.8.0-source`,
  tag `5.8.0`;
  `rust_icu_ucol/src/lib.rs` is readable Rust source,
  with no generated or opaque logic in that crate.
- Corroboration and counterevidence:
  `rust_icu_sys/bindgen/lib_*.rs` are generated bindings checked into the repository,
  and the default build generates them again with `bindgen`;
  their source is the ICU C headers.
- Command and environment:
  `rg` and `wc` reads,
  Linux x86_64,
  no container;
  exit status 0.
- Outcome and reason:
  pass;
  the wrapper source is inspectable and the high-trust overlay does not apply.

### Screening gate: native, Wasm, or prebuilt provenance cannot be mapped to source

- Candidate and version:
  `rust_icu_ucol` `5.8.0` and the checked-in `rust_icu_sys` bindgen files.
- Claim and decision relevance:
  the candidate crosses a native FFI boundary;
  its published crates must map to source.
- Gate and status:
  native provenance;
  pass for the Rust crates,
  with the external ICU4C dependency recorded.
- Primary URL,
  section and access date:
  published crate archives and clone at tag `5.8.0`,
  accessed 2026-12-20.
- Clone path,
  commit and source excerpt:
  `~/temp/agent/vet-rust-icu-ucol-for-the-shared-search-tie-order-scratch/rust-icu-5.8.0-source`,
  tag `5.8.0`;
  `rust_icu_sys/bindgen/lib_79.rs:1` says "automatically generated by rust-bindgen 0.72.1";
  `rust_icu_sys/build.rs:218-289` runs bindgen and writes the bindings into `OUT_DIR`.
- Corroboration and counterevidence:
  `diff -ru` between each tag `src/` directory and the published crate `src/` directory printed nothing,
  as did the same comparison for each `Cargo.toml` against `Cargo.toml.orig`.
  The Rust crates contain no prebuilt binary and no downloaded ICU data.
  ICU4C is an external native library;
  if a per-target copy is shipped,
  its own source-to-artifact mapping is outside this crate.
- Command and environment:
  `curl`,
  `tar`,
  `diff -ru`,
  `sha256sum`,
  Linux x86_64,
  no container;
  exit status 0.
- Outcome and reason:
  pass for the candidate's Rust artifacts;
  the external ICU4C provenance remains a separate dependency.

### Screening gate: build provenance is unknown

- Candidate and version:
  `rust_icu_ucol` `5.8.0`.
- Claim and decision relevance:
  published artifacts must have an inspectable build path.
- Gate and status:
  build provenance;
  pass with a reproducibility limit.
- Primary URL,
  section and access date:
  `https://github.com/google/rust_icu/actions` workflow files in the clone and crates.io metadata,
  accessed 2026-12-20.
- Clone path,
  commit and source excerpt:
  `~/temp/agent/vet-rust-icu-ucol-for-the-shared-search-tie-order-scratch/rust-icu-5.8.0-source`,
  tag `5.8.0`;
  `.github/workflows/auto_release.yml:17-47` runs release-please and then
  `bazel run //bazel:publish_all` with `CARGO_REGISTRY_TOKEN`;
  it installs `libicu-dev`,
  `pkg-config`,
  `llvm`,
  `llvm-dev` and `clang` with apt.
- Corroboration and counterevidence:
  crates.io `rust_icu_ucol` `5.8.0` lists publisher `filmil`;
  published tarball checksums equal the crates.io checksums;
  `.cargo_vcs_info.json` names commit `989cfaa...`,
  two commits after tag `5.8.0` with only release CI files changed;
  no reproducible build was performed and apt package versions are not pinned.
- Command and environment:
  `gh api`,
  `curl`,
  `sha256sum`,
  `diff`,
  Linux x86_64,
  no container;
  exit status 0.
- Outcome and reason:
  pass;
  source-to-artifact mapping is inspectable,
  with the reproducibility limit noted.

### Screening gate: security boundary required by the use cannot be established

- Candidate and version:
  `rust_icu_ucol` `5.8.0`.
- Claim and decision relevance:
  the crate would run in the music players;
  it handles no credentials,
  network or user data beyond track and folder names.
- Gate and status:
  security boundary;
  not applicable to a high-trust boundary,
  pass for the wrapper surface with unsafe FFI limits recorded below.
- Primary URL,
  section and access date:
  clone source at tag `5.8.0`,
  read 2026-12-20.
- Clone path,
  commit and source excerpt:
  `~/temp/agent/vet-rust-icu-ucol-for-the-shared-search-tie-order-scratch/rust-icu-5.8.0-source`,
  tag `5.8.0`;
  `rust_icu_ucol/src/lib.rs` has unsafe foreign calls to ICU collation functions,
  no file,
  network or process call,
  and `rust_icu_sys/build.rs` runs `pkg-config` only at build time.
- Corroboration and counterevidence:
  the native ICU4C implementation is external and not audited here;
  recent fixes in other crates,
  such as the `umsg` format segfault (issue 371,
  PR 408) and the `Text` dangling pointer
  (issue 348,
  PR 352),
  show the wrapper family has had memory-safety defects.
- Command and environment:
  `rg` reads and GitHub metadata reads on Linux x86_64,
  no container;
  exit status 0.
- Outcome and reason:
  pass with limits;
  no high-trust boundary is required and the wrapper surface is small,
  while external ICU4C code and FFI safety remain the security surface.

### Screening gate: reproducible validation has no inspectable path

- Candidate and version:
  `rust_icu_ucol` `5.8.0`.
- Claim and decision relevance:
  a validation path must be inspectable even though this round does not execute it.
- Gate and status:
  reproducible validation path;
  pass.
- Primary URL,
  section and access date:
  clone `Cargo.toml`,
  `Cargo.lock`,
  `.github/workflows/test.yml`,
  `.github/workflows/bazel.yml` and `Makefile`,
  accessed 2026-12-20.
- Clone path,
  commit and source excerpt:
  `~/temp/agent/vet-rust-icu-ucol-for-the-shared-search-tie-order-scratch/rust-icu-5.8.0-source`,
  tag `5.8.0`;
  `Cargo.toml:1-30` lists the workspace crates,
  `rust_icu_ucol/src/lib.rs:257-343` has unit tests,
  and `rust_icu_sys/build.rs` defines the build steps.
- Corroboration and counterevidence:
  CI tests ICU 74,
  76 and 77 in Linux Docker containers,
  and builds with Bazel on Linux and macOS;
  no Windows or Android validation job exists.
  Nothing in this round ran.
- Command and environment:
  file reads on Linux x86_64,
  no container;
  exit status 0.
- Outcome and reason:
  pass;
  an inspectable build and test path exists for some targets,
  and this round records an unexecuted execution manifest below.

### Screening gate: required platform or browser is unsupported

- Candidate and version:
  `rust_icu_ucol` `5.8.0`.
- Claim and decision relevance:
  the shared index requires Linux,
  `x86_64-pc-windows-gnu`,
  `aarch64-apple-darwin`,
  `aarch64-linux-android` and `x86_64-linux-android` at minSdk 26.
- Gate and status:
  required platform;
  fail.
- Primary URL,
  section and access date:
  Android NDK r30 installed at `~/Android/Sdk/ndk/30.0.16248370`,
  Android Developers page "Unicode and internationalization support" section "ICU4C on Android",
  repository `Makefile:92-111`,
  accessed 2026-12-20.
- Clone path,
  commit and source excerpt:
  `~/temp/agent/vet-rust-icu-ucol-for-the-shared-search-tie-order-scratch/rust-icu-5.8.0-source`,
  tag `5.8.0`;
  `rust_icu_sys/build.rs:414-435` links `icuuc`,
  `icui18n`,
  `icudata` (or Windows `icuuc`,
  `icuin`,
  `icudt`);
  `Makefile:100-111` installs Homebrew ICU on macOS for its test.
- Corroboration and counterevidence:
  the NDK r30 sysroot has no ICU library at API 26 through 30;
  `meta/system_libs.json:15` lists `libicu.so` as API 31;
  API 33 `libicu.so` has unversioned `ucol` symbols,
  and `ucol.h:396` marks `ucol_open` with `__INTRODUCED_IN(__ANDROID_API_T__)`,
  where `android/api-level.h:156` defines `__ANDROID_API_T__ 33`.
  Android Developers says the NDK exposes a subset through `libicu.so`,
  not `libicuuc.so` or `libicui18n.so`,
  from Android 12 (API level 31),
  and some C APIs are unavailable.
- Command and environment:
  `llvm-nm -D` on NDK stubs,
  `ls`,
  `grep`,
  `pkg-config`,
  `icuinfo`,
  Linux x86_64,
  no container;
  exit status 0.
- Outcome and reason:
  fail;
  no system ICU4C is reachable on Android at minSdk 26,
  the NDK's public `libicu.so` does not match the linked library names or versioned symbols,
  and the candidate bundles no ICU copy for Android or the other targets.

## Targeted source evidence

Clone path for every source citation in this section:
`~/temp/agent/vet-rust-icu-ucol-for-the-shared-search-tie-order-scratch/rust-icu-5.8.0-source`,
shallow clone of `https://github.com/google/rust_icu` at tag `5.8.0`,
commit `af1ad608735015ebe893c26f526c1f966d8c6e57`,
published crates from commit `989cfaa6dd67727d159296f4f51e91c7869daf47`.
That clone path is in the run's scratch folder and expires;
the upstream URL,
tag and commit identify every citation.

Commands run in this phase were reads and downloads:
`gh repo clone`,
`git remote set-url --push origin DISABLED`,
`gh api`,
`curl`,
`tar`,
`sha256sum`,
`diff`,
`rg`,
`wc`,
`ls`,
`pkg-config`,
`icuinfo`,
`llvm-nm -D` and `sed`.
No build,
test,
example or binary of `rust_icu` was run.
All commands ran on Linux 7.3.9-2-cachyos x86_64 without a container and exited 0
unless a deliberate no-match branch printed an empty result.

### Evidence record: version, provenance and license

- Candidate and version:
  `rust_icu` tag `5.8.0`,
  crate `rust_icu_ucol` `5.8.0`,
  workspace siblings `rust_icu_sys`,
  `rust_icu_common`,
  `rust_icu_uenum`,
  `rust_icu_ustring`,
  `rust_icu_release`,
  all `5.8.0`.
- Claim and decision relevance:
  the source and published artifacts map to each other and carry accepted licenses,
  settling the identity and license/provenance gates.
- Base gate or overlay gate:
  license and dependency surface;
  native and generated-code overlay;
  provenance gate.
- Hard-gate status:
  pass.
- Primary URL,
  section and access date:
  `https://github.com/google/rust_icu/releases/tag/5.8.0`,
  `https://crates.io/crates/rust_icu_ucol/5.8.0`,
  accessed 2026-12-20.
- Clone path,
  commit and source range:
  tag `5.8.0` commit `af1ad608735015ebe893c26f526c1f966d8c6e57`;
  published crate `.cargo_vcs_info.json` commit `989cfaa6dd67727d159296f4f51e91c7869daf47`;
  `rust_icu_ucol/Cargo.toml:1-8`,
  `LICENSE:1-3`,
  `.github/workflows/auto_release.yml:17-47`.
  Excerpt:
  ```toml
  # rust_icu_ucol/Cargo.toml:1-8
  [package]
  authors = ["Google Inc."]
  edition = "2018"
  license = "Apache-2.0"
  name = "rust_icu_ucol"
  readme = "README.md"
  repository = "https://github.com/google/rust_icu"
  version = "5.8.0"
  ```
- Published checksums:
  `rust_icu_ucol` `7c59dfa51be94645fa0bcd9d618475ddf95131967c3ad51fe4a4e0e29bbb9338`;
  `rust_icu_sys` `7bf2afe1327bd09e8d50bcf8abcea97410a10b2f10b932e994abad414038a711`;
  `rust_icu_common` `336ec4aad4d33540be93f536d1fcc9ac8296eca21095c02dfaa7e5a6b6ff9d90`;
  `rust_icu_uenum` `922df640912e383005ecf59ed6e7f7357a3e2bf125b35bc608f9eaae60eff926`;
  `rust_icu_ustring` `78e6ff3c2659716ab72ca66fcbddc9e7982a7de7ec6b691e761b5aa34f53c690`;
  `rust_icu_release` `adff2447072626b05450f000578265104ba9df89e67e781ee54add74abed97e8`.
  The downloaded archives rehashed to these values;
  the crates.io API reports the same values.
- Corroboration and counterevidence:
  `diff -ru` of each tag `src/` against each published crate `src/` printed nothing,
  and each tag `Cargo.toml` equals the published `Cargo.toml.orig`.
  `gh api` compare `5.8.0...989cfaa` reported two commits ahead
  and only `.github/workflows/auto_release.yml` and `release-please-config.json` changed.
  crates.io lists publisher `filmil` for all six versions.
  GitHub release `5.8.0` was published 2026-08-20T19:52:36Z;
  crates.io `rust_icu_ucol` `5.8.0` was published 2026-08-20T20:40:20.073535Z.
  The release workflow installs apt packages without pinned versions and uses a repository token;
  no reproducible build check exists.
- Command and environment:
  `gh repo clone`,
  `curl`,
  `tar`,
  `sha256sum`,
  `diff -ru`,
  `gh api`,
  Linux x86_64,
  no container,
  exit status 0.
- Outcome and reason:
  pass;
  the published bytes map to the tag's source and the six crates carry Apache-2.0.

### Evidence record: UCA, CLDR root tailoring, strength and decomposition

- Candidate and version:
  `rust_icu_ucol` `5.8.0` with external ICU4C.
- Claim and decision relevance:
  whether ordering uses the Unicode Collation Algorithm with CLDR root tailoring,
  at which Unicode and CLDR versions,
  and whether Android's root,
  primary-strength and canonical-decomposition collator can be requested.
- Base gate or overlay gate:
  hard constraint H2;
  collation capability.
- Hard-gate status:
  pass for API capability,
  with the data version supplied by the linked ICU4C.
- Primary URL,
  section and access date:
  ICU User Guide "Collation Customization",
  section "Overview";
  ICU User Guide "Downloading ICU",
  sections "Latest Release" and "Previous Releases";
  `https://unicode-org.github.io/icu/userguide/collation/customization/`,
  `https://unicode-org.github.io/icu/download/`,
  accessed 2026-12-20.
- Clone path,
  commit and source range:
  `rust_icu_ucol/src/lib.rs:15-26`,
  `86-111`,
  `207-238`;
  `rust_icu_sys/bindgen/lib_79.rs:2912-2937`,
  `2956-2972`;
  `rust_icu/src/lib.rs:47-58`.
  Excerpts:
  ```text
  // rust_icu_ucol/src/lib.rs:86-111
  impl TryFrom<&str> for UCollator {
      type Error = common::Error;
      /// Makes a new collator from the supplied locale, e.g. `en-US`, or
      /// `de@collation=phonebook`.
      ///
      /// Other examples:
      ///
      /// * `el-u-kf-upper`
      /// * `el@colCaseFirst=upper`
      ///
      /// Implements ucol_open
      fn try_from(locale: &str) -> Result<UCollator, Self::Error> {
          let locale_cstr = ffi::CString::new(locale)?;
          let mut status = common::Error::OK_CODE;
          // Unsafety note: this is the way to create the collator.  We expect all
          // the passed-in values to be well-formed.
          let rep = unsafe {
              assert!(common::Error::is_ok(status));
              versioned_function!(ucol_open)(locale_cstr.as_ptr(), &mut status) as *mut sys::UCollator
          };
          common::Error::ok_or_warning(status)?;
          Ok(UCollator {
              rep: ptr::NonNull::new(rep).unwrap(),
          })
      }
  }
  ```
  ```text
  // rust_icu_ucol/src/lib.rs:207-238
      /// Implements `ucol_getStrength`.
      pub fn get_strength(&self) -> sys::UCollationStrength {
          let result = unsafe { versioned_function!(ucol_getStrength)(self.rep.as_ptr()) };
          result
      }

      /// Implements `ucol_setStrength`
      pub fn set_strength(&mut self, strength: sys::UCollationStrength) {
          unsafe { versioned_function!(ucol_setStrength)(self.rep.as_ptr(), strength) };
      }

      // Implement `ucol_setMaxVariable`
      generalized_fallible_setter!(
          set_max_variable,
          ucol_setMaxVariable,
          [max_variable: sys::UColReorderCode,]
      );

      // Implement `ucol_setAttribute`
      generalized_fallible_setter!(
          set_attribute,
          ucol_setAttribute,
          [attr: sys::UColAttribute, value: sys::UColAttributeValue,]
      );

      // Implement `ucol_getAttribute`
      generalized_fallible_getter!(
          get_attribute,
          ucol_getAttribute,
          [attr: sys::UColAttribute,],
          sys::UColAttributeValue
      );
  ```
  ```text
  // rust_icu_sys/bindgen/lib_79.rs:2912-2937
  impl UColAttributeValue {
      pub const UCOL_DEFAULT_STRENGTH: UColAttributeValue = UColAttributeValue::UCOL_TERTIARY;
  }
  impl UColAttributeValue {
      pub const UCOL_QUATERNARY: UColAttributeValue = UColAttributeValue::UCOL_CE_STRENGTH_LIMIT;
  }
  impl UColAttributeValue {
      pub const UCOL_OFF: UColAttributeValue = UColAttributeValue::UCOL_STRENGTH_LIMIT;
  }
  #[repr(i32)]
  #[derive(Debug, Copy, Clone, Hash, PartialOrd, PartialEq, Eq)]
  pub enum UColAttributeValue {
      UCOL_DEFAULT = -1,
      UCOL_PRIMARY = 0,
      UCOL_SECONDARY = 1,
      UCOL_TERTIARY = 2,
      UCOL_CE_STRENGTH_LIMIT = 3,
      UCOL_IDENTICAL = 15,
      UCOL_STRENGTH_LIMIT = 16,
      UCOL_ON = 17,
      UCOL_SHIFTED = 20,
      UCOL_NON_IGNORABLE = 21,
      UCOL_LOWER_FIRST = 24,
      UCOL_UPPER_FIRST = 25,
      UCOL_ATTRIBUTE_VALUE_COUNT = 26,
  }
  ```
- Collation algorithm and versions:
  ICU User Guide says:
  "ICU uses the CLDR root collation order as a default starting point for ordering."
  and "The CLDR root collation is based on the UCA DUCET."
  The crate is a thin FFI wrapper over ICU4C's `ucol_*` C API and carries no Unicode or CLDR data;
  the linked ICU4C library supplies both the algorithm data and the version.
  The repository README compatibility list at `README.md:111-118` names ICU 74.1,
  76.0 and 77.0 for 5.x;
  `.github/workflows/test.yml:19-43` tests ICU 74,
  76 and 77;
  `rust_icu_sys/CHANGELOG.md:26-27,33` records bindgen for ICU 78 and upcoming 79 in 5.8.0;
  `rust_icu_sys/bindgen/` contains checked-in bindings for ICU 63,
  70 to 74,
  76,
  77,
  78 and 79 (no 75 and no unversioned `lib.rs`).
  Official ICU release notes map ICU 74 to Unicode 15.1 and CLDR 44,
  ICU 76 to Unicode 16 and CLDR 46,
  ICU 77 to CLDR 47,
  ICU 78 to Unicode 17 and CLDR 48,
  and ICU 79 to Unicode 18 and CLDR 49.
  The host's linked ICU is 78.3,
  which `icuinfo` reports with `version.unicode` 17.0 and `cldr.version` 48.0.
- Root locale,
  strength and decomposition:
  `UCollator::try_from` passes its `&str` directly to `ucol_open`;
  ICU's `ucol_open` documentation at `/usr/include/unicode/ucol.h:402-407`
  says an empty string or `"root"` returns the root collator.
  ICU's default strength is tertiary,
  and its normalization mode default depends on locale data,
  with `UCOL_OFF` for many locales and `UCOL_ON` for some
  (`/usr/include/unicode/ucol.h:290-309`).
  Primary strength and canonical decomposition can be requested explicitly by `set_strength(UCOL_PRIMARY)` and
  `set_attribute(UCOL_NORMALIZATION_MODE, UCOL_ON)`,
  or by the alias `UCOL_DECOMPOSITION_MODE`;
  both enum types live in `rust_icu_sys` and are not re-exported by `rust_icu_ucol`,
  so a consumer needs `rust_icu_sys` directly or the umbrella `rust_icu` crate.
  `set_strength` takes `&mut self`;
  `set_attribute` is generated by the setter macro and takes `&self` while mutating the ICU collator.
- Corroboration and counterevidence:
  ICU User Guide "Collation Service Architecture" confirms that the collation attributes
  include `UCOL_PRIMARY` and normalization mode,
  and the ICU documentation warns that normalization mode affects performance.
  The candidate does not pin a Unicode or CLDR version itself;
  a later measurement must name the exact ICU4C release and data version it builds.
- Command and environment:
  source reads and `pkg-config --modversion icu-i18n` (`78.3`),
  `icuinfo`,
  `rg`,
  Linux x86_64,
  no container,
  exit status 0.
- Outcome and reason:
  pass for capability:
  root locale,
  primary strength and canonical decomposition can all be asked for through ICU4C;
  the exact Unicode and CLDR versions follow whichever ICU4C library is linked.

### Evidence record: sort keys, comparisons and allocation

- Candidate and version:
  `rust_icu_ucol` `5.8.0`.
- Claim and decision relevance:
  whether the candidate gives sort key bytes comparable by plain byte comparison or only compares strings,
  and what either costs;
  the shared index sorts many names and Android caches one key per name.
- Base gate or overlay gate:
  hard constraint H2;
  sort key capability.
- Hard-gate status:
  pass;
  no speed or allocation measurement was executed.
- Primary URL,
  section and access date:
  ICU User Guide "Collation Service Architecture",
  sections "Sort Keys" and "Performance";
  ICU C header at `/usr/include/unicode/ucol.h:1009-1036`;
  read 2026-12-20.
- Clone path,
  commit and source range:
  `rust_icu_ucol/src/lib.rs:135-162`,
  `164-196`,
  `302-317`;
  `rust_icu_ustring/src/lib.rs:140-191`.
  Excerpt:
  ```text
  // rust_icu_ucol/src/lib.rs:135-162
      /// Get a sort key for a string from this collator.
      ///
      /// Returns a sort key.
      ///
      /// Implements `ucol_getSortKey`
      pub fn get_sort_key(&self, source: &ustring::UChar) -> Vec<u8> {
          // Preflight to see how long the buffer should be.
          let result_length: i32 = unsafe {
              versioned_function!(ucol_getSortKey)(
                  self.rep.as_ptr(),
                  source.as_c_ptr(),
                  source.len() as i32,
                  std::ptr::null_mut(),
                  0,
              )
          };
          let mut result: Vec<u8> = vec![0; result_length as usize];
          unsafe {
              versioned_function!(ucol_getSortKey)(
                  self.rep.as_ptr(),
                  source.as_c_ptr(),
                  source.len() as i32,
                  result.as_mut_ptr(),
                  result.len() as i32,
              )
          };
          result
      }
  ```
  ```text
  // rust_icu_ucol/src/lib.rs:174-196
      pub fn strcoll_utf8(
          &self,
          first: impl AsRef<str>,
          second: impl AsRef<str>,
      ) -> Result<Ordering, common::Error> {
          let mut status = common::Error::OK_CODE;
          // Unsafety note:
          // - AsRef is always well formed UTF-8 in rust.
          let result = unsafe {
              assert!(first.as_ref().len() <= std::i32::MAX as usize);
              assert!(second.as_ref().len() <= std::i32::MAX as usize);
              versioned_function!(ucol_strcollUTF8)(
                  self.rep.as_ptr(),
                  first.as_ref().as_ptr() as *const ::std::os::raw::c_char,
                  first.as_ref().len() as i32,
                  second.as_ref().as_ptr() as *const ::std::os::raw::c_char,
                  second.as_ref().len() as i32,
                  &mut status,
              )
          };
          common::Error::ok_or_warning(status)?;
          Ok(UCollator::to_rust_ordering(result))
      }
  ```
  ```text
  // rust_icu_ucol/src/lib.rs:302-317
      #[test]
      fn get_sort_key_test() -> Result<(), common::Error> {
          let collator = crate::UCollator::try_from("sr-Latn")?;
          let mut mixed_up = vec!["d", "dž", "đ", "a", "b", "c", "č", "ć"];
          mixed_up.sort_by(|a, b| {
              let first = ustring::UChar::try_from(*a).expect("first");
              let second = ustring::UChar::try_from(*b).expect("second");
              let first_key = collator.get_sort_key(&first);
              let second_key = collator.get_sort_key(&second);
              first_key.cmp(&second_key)
          });

          let alphabet = vec!["a", "b", "c", "č", "ć", "d", "dž", "đ"];
          assert_eq!(alphabet, mixed_up);
          Ok(())
      }
  ```
- Sort key or comparison:
  `get_sort_key` returns `Vec<u8>`;
  the test compares keys with `Vec::cmp`,
  and ICU's header says "Sort keys may be compared using <TT>strcmp</TT>."
  and ICU's user guide says comparison of sort keys is a "binary compare of strings of unsigned bytes".
  ICU's header says the terminating zero byte is counted in the key length,
  and a zero return length signals an internal error.
  `strcoll_utf8` compares two Rust strings through `ucol_strcollUTF8` with no conversion;
  it checks the `UErrorCode` and returns `Result<Ordering, common::Error>`.
  `strcoll` compares two `UChar` buffers and returns `Ordering` without an error result.
- Allocation and cost from source:
  - `get_sort_key` takes `&UChar`,
    not `&str`;
    converting a Rust `&str` with `UChar::try_from` preflights `u_strFromUTF8`,
    allocates `vec![0; dest_length]` of UTF-16 code units,
    and calls `u_strFromUTF8` again
    (`rust_icu_ustring/src/lib.rs:149-191`).
    `get_sort_key` itself calls `ucol_getSortKey` twice,
    preflight and fill,
    and allocates `Vec<u8>` of the returned length.
    Its result has no `Result` or status check,
    so an ICU error that returns zero length becomes an empty key.
    ICU's user guide explicitly advises not to call `ucol_getSortKey` twice in this way,
    and says generating sort keys for two strings is about 5 to 10 times slower than direct comparison.
  - `strcoll_utf8` passes borrowed UTF-8 slices directly to ICU and allocates nothing of its own;
    it is the comparison path that avoids per-name keys.
    `strcoll` requires caller-allocated `UChar` conversions for both operands.
    Comparing already built sort keys is a plain byte comparison with no further allocation;
    that fits Android's per-name cached key and the desktop's one-key-per-name use,
    while a `Vec<u8>` key still costs an allocation per uncached name.
- Corroboration and counterevidence:
  ICU's user guide describes sort keys as useful when strings are compared thousands or millions of times.
  No benchmark was run in this round;
  the relative cost above is from ICU's documentation and source inspection,
  not a measurement of the two music player workloads.
- Command and environment:
  source reads and ICU documentation reads on Linux x86_64,
  no container,
  exit status 0.
- Outcome and reason:
  pass for capability;
  the crate provides a bytewise-comparable `Vec<u8>` sort key and a UTF-8 comparison method,
  with the allocation and error-handling costs recorded.

### Evidence record: thread safety

- Candidate and version:
  `rust_icu_ucol` `5.8.0`.
- Claim and decision relevance:
  whether one collator value can be used from several threads at once;
  both the shared index and the ranker may compare names from more than one thread.
- Base gate or overlay gate:
  collation integration capability.
- Hard-gate status:
  source finding;
  not the gate that failed.
- Primary URL,
  section and access date:
  ICU User Guide "Collation Service Architecture",
  section "Collator";
  ICU User Guide "ICU Architectural Design",
  section "Thread-safe const APIs";
  read 2026-12-20.
- Clone path,
  commit and source range:
  `rust_icu_ucol/src/lib.rs:78-84`,
  `207-238`;
  `rust_icu_common/src/lib.rs:397-404`;
  `coverage/report.md:1-7`;
  `coverage/ucol_implemented.txt`.
  Excerpt:
  ```text
  // rust_icu_ucol/src/lib.rs:78-84
  #[derive(Debug)]
  pub struct UCollator {
      rep: ptr::NonNull<sys::UCollator>,
  }

  // Implements `ucol_close`
  simple_drop_impl!(UCollator, ucol_close);
  ```
- Thread safety findings:
  `UCollator` wraps `NonNull<sys::UCollator>`;
  the repository contains no `unsafe impl Send` or `unsafe impl Sync` for it,
  so safe Rust cannot move a `UCollator` into another thread or share a reference across threads.
  ICU's collation guide says:
  "Collator instances cannot be shared among threads.
  You should open them instead,
  and use a different collator for each separate thread.
  The safe clone function is supported for cloning collators in a thread-safe fashion."
  `rust_icu_ucol` does not wrap `ucol_clone` or `ucol_safeClone`;
  its coverage report lists only 8 implemented functions out of 51 in `ucol.h`.
  `set_strength` takes `&mut self` while `set_attribute` takes `&self` through the setter macro,
  so the latter mutates the ICU object through a shared Rust reference.
  ICU's general design page also says concurrent use of const APIs is thread-safe when no non-const API runs;
  that does not change the Rust wrapper's lack of `Send`/`Sync`,
  and configuring attributes is a non-const use.
- Corroboration and counterevidence:
  Android's current Kotlin comment says "Collators are not thread-safe,
  so each caller gets its own instance" (`FolderRail.kt:255-259`),
  and `SearchIndexRank.kt:313-314` creates a fresh collator per selection.
  ICU's user guide recommends opening or cloning one collator per thread.
- Command and environment:
  `rg` source search and documentation reads on Linux x86_64,
  no container,
  exit status 0.
- Outcome and reason:
  one `UCollator` value cannot be shared across threads in safe Rust;
  open one per thread.
  No safe clone method is wrapped by `rust_icu_ucol`.

### Evidence record: data, delivery and size

- Candidate and version:
  `rust_icu_ucol` `5.8.0` and external ICU4C.
- Claim and decision relevance:
  what data the collator needs,
  how it reaches the binary (compiled in,
  a file or system library),
  and what the source says about size.
- Base gate or overlay gate:
  hard constraint H1;
  native overlay.
- Hard-gate status:
  part of H1;
  recorded before the platform failure outcome.
- Primary URL,
  section and access date:
  repository `README.md:171-176`,
  `rust_icu_sys/build.rs:414-436`,
  `rust_icu_sys/build.rs:453-466`,
  `bazel/icu_deps.bzl:39-78`,
  `third_party/icu_74/icu.BUILD.bazel:30-36`;
  read 2026-12-20.
- Clone path,
  commit and source range:
  tag `5.8.0`,
  commit `af1ad608735015ebe893c26f526c1f966d8c6e57`;
  `README.md:171-176`:
  ```markdown
  # README.md:171-176
  *   We need a complete, reusable and painless ICU low-level library for rust.

      This, for example, means that we must rely on an external ICU library, and
      not lug the library itself with the binding code. Such modularity allows the
      end user of the library to use an ICU library of their choice, and
      incorporate it in their respective systems.
  ```
  `rust_icu_sys/build.rs:414-436`:
  ```text
  // rust_icu_sys/build.rs:414-436
  fn rustc_link_libs() {
      let (icuuc, icui18n, icudata) = if cfg!(target_os = "windows") {
          ("icuuc", "icuin", "icudt")
      } else {
          ("icuuc", "icui18n", "icudata")
      };

      if cfg!(feature = "static") {
          println!("cargo:rustc-link-lib=static={icuuc}");
          println!("cargo:rustc-link-lib=static={icui18n}");
          println!("cargo:rustc-link-lib=static:+whole-archive,-bundle={icudata}");
          // On systems such as macOS, libc++ is the default library
          if cfg!(target_vendor = "apple") {
              println!("cargo:rustc-link-lib=dylib=c++");
          } else {
              println!("cargo:rustc-link-lib=dylib=stdc++");
          }
      } else {
          println!("cargo:rustc-link-lib=dylib={icuuc}");
          println!("cargo:rustc-link-lib=dylib={icui18n}");
          println!("cargo:rustc-link-lib=dylib={icudata}");
      }
  }
  ```
- Data delivery:
  The Rust crates ship no ICU data.
  Default Cargo builds link dynamic `icuuc`,
  `icui18n` and `icudata`
  (Windows names `icuuc`,
  `icuin` and `icudt`),
  so the data comes from the supplied system or prebuilt ICU4C library.
  The optional `static` feature links static ICU libraries and a C++ runtime
  (`stdc++` or `c++`).
  The Bazel path separately downloads ICU 74,
  75,
  76,
  77 and main source archives from GitHub
  (`bazel/icu_deps.bzl:39-78`) and compiles them with `configure_make`,
  `--enable-static` and `--with-data-packaging=static`
  (`third_party/icu_74/icu.BUILD.bazel:30-36`),
  which embeds data in the ICU libraries;
  this Bazel path is not used by the Cargo build script.
  The source gives no size figure for ICU4C or its data;
  the README only states the external-library assumption.
- Measured crate and host sizes:
  crates.io metadata lists compressed crate sizes:
  `rust_icu_ucol` 18,895 bytes,
  `rust_icu_sys` 273,944 bytes,
  `rust_icu_common` 20,496 bytes,
  `rust_icu_uenum` 18,318 bytes,
  `rust_icu_ustring` 19,167 bytes,
  `rust_icu_release` 7,537 bytes.
  Extracted archive sizes from `du -sb`:
  62,035,
  2,031,294,
  65,275,
  57,066,
  59,788 and 20,836 bytes respectively;
  the large `rust_icu_sys` archive is mostly checked-in generated bindings.
  On the host,
  ICU 78.3 shared libraries `/usr/lib/libicuuc.so.78.3`,
  `/usr/lib/libicui18n.so.78.3` and `/usr/lib/libicudata.so.78.3` are 2,451,504,
  4,024,880 and 33,112,920 bytes.
  These are host observations,
  not target binary sizes;
  no target size was measured.
- Corroboration and counterevidence:
  `rust_icu_sys/Cargo.toml:11` declares `links = "icuuc"`,
  confirming a native ICU dependency.
  `rust_icu_sys/build.rs:453-466` in the non-bindgen path also calls `rustc_link_libs`
  unless `BAZEL` is set.
- Command and environment:
  `du -sb`,
  `ls -l`,
  `pkg-config`,
  `icuinfo`,
  source reads,
  Linux 7.3.9-2-cachyos x86_64,
  no container,
  exit status 0.
- Outcome and reason:
  the collation data is external to the Rust crates and arrives through linked ICU4C libraries;
  the source contains no size claim,
  and only crate archives and host ICU library sizes were measured here.

### Evidence record: build requirements and target support

- Candidate and version:
  `rust_icu_ucol` `5.8.0` and `rust_icu_sys` `5.8.0`.
- Claim and decision relevance:
  whether it builds for every named target from source alone,
  and what it needs at build time (C compiler,
  system ICU,
  build script or download);
  where ICU comes from on each target and whether Android's ICU is reachable at minSdk 26.
- Base gate or overlay gate:
  hard constraint H1;
  required platform gate;
  native overlay.
- Hard-gate status:
  fail.
- Primary URL,
  section and access date:
  Android NDK r30 at `~/Android/Sdk/ndk/30.0.16248370`;
  Android Developers page "Unicode and internationalization support",
  section "ICU4C on Android",
  `https://developer.android.com/guide/topics/resources/internationalization`;
  repository `rust_icu_sys/build.rs`,
  `rust_icu_sys/Cargo.toml`,
  `rust_icu_sys/src/lib.rs`,
  `rust_icu_sys/bindgen/macros.rs`,
  `Makefile`,
  `.github/workflows/test.yml`,
  `.github/workflows/bazel.yml`;
  accessed 2026-12-20.
- Clone path,
  commit and source range:
  tag `5.8.0`,
  commit `af1ad608735015ebe893c26f526c1f966d8c6e57`;
  `rust_icu_sys/Cargo.toml:1-11`,
  `23-27`,
  `36-42`;
  `rust_icu_sys/build.rs:218-289`,
  `383-411`,
  `414-466`;
  `rust_icu_sys/src/lib.rs:22-64`;
  `rust_icu_release/src/lib.rs:65-127`;
  `rust_icu_sys/bindgen/macros.rs:19-33`;
  `Makefile:92-111`;
  `.github/workflows/test.yml:19-76`.
- Build script and features:
  `rust_icu_sys` has `build = "build.rs"` and `links = "icuuc"`.
  The default features are `use-bindgen`,
  `renaming` and `icu_config` (`rust_icu_sys/Cargo.toml:37`).
  With them,
  `build.rs` runs `pkg-config` for `icu-i18n`
  (`rust_icu_release/src/lib.rs:65-77`,
  called from `build.rs:383-411`),
  invokes bindgen in-process with ICU headers
  (`build.rs:218-289`),
  writes generated `lib.rs` and `macros.rs` into `OUT_DIR`,
  and passes `rustc-link-search` and `rustc-flags` from pkg-config.
  It does not compile C itself,
  but bindgen needs ICU C headers and libclang,
  and the link step needs ICU4C libraries.
  The non-bindgen path
  (`--no-default-features --features renaming,icu_version_in_env`,
  with `RUST_ICU_MAJOR_VERSION_NUMBER` set) loads checked-in bindings from `rust_icu_sys/bindgen/lib_<major>.rs`
  (`rust_icu_sys/src/lib.rs:55-64`);
  files exist for majors 63,
  70 to 74,
  76 to 79,
  with no 75 and no plain `lib.rs`.
  Without `icu_version_in_env`,
  `rust_icu_sys/src/lib.rs:48-53` includes `../bindgen/lib.rs`,
  which is absent from the clone.
  The non-bindgen build script still links external `icuuc`,
  `icui18n` and `icudata` (or Windows names),
  optionally searching `RUST_ICU_LINK_SEARCH_DIR`.
  The Cargo build downloads nothing;
  only the Bazel module extension downloads ICU source archives.
  The build script checks `cfg!(target_os = "windows")` and `cfg!(target_vendor = "apple")` inside `build.rs`,
  so those conditions follow the build-script host,
  not the Cargo target;
  cross-compiling to Windows from another host would choose the wrong library names.
- Target by target:
  - Linux:
    host `pkg-config --modversion icu-i18n` reports 78.3,
    with ICU headers and shared libraries present.
    A Linux build needs those installed plus pkg-config and,
    for default features,
    libclang and headers;
    nothing is bundled.
  - `x86_64-pc-windows-gnu`:
    Windows and this repository provide no ICU4C import libraries;
    `.github/workflows` has no Windows ICU build,
    and `rust_icu_sys/build.rs:414-435` expects `icuuc`,
    `icuin` and `icudt`.
    A target-built ICU4C copy and its import libraries would have to be supplied.
  - `aarch64-apple-darwin`:
    upstream's own macOS test installs Homebrew `icu4c` and points `PKG_CONFIG_PATH` and `RUSTFLAGS` at it
    (`Makefile:92-111`);
    macOS does not supply the ICU4C development libraries the crate links.
  - Android `aarch64-linux-android` and `x86_64-linux-android` at minSdk 26:
    NDK r30's API 26 through 30 sysroot directories have no `libicu.so`;
    `meta/system_libs.json:15` lists `libicu.so` as API 31.
    API 31 and 32 `libicu.so` export no `ucol` symbols;
    API 33 and newer `libicu.so` export 25 unversioned `ucol` symbols.
    `unicode/ucol.h:396` marks `ucol_open` with `__INTRODUCED_IN(__ANDROID_API_T__)`,
    and `android/api-level.h:156` defines `__ANDROID_API_T__ 33`.
    Android Developers says:
    "Android exposes a subset of the ICU4C APIs through the libicu.so library,
    rather than libicuuc.so or libicui18n.so.",
    "The APIs are available starting with Android 12 (API level 31).",
    and "Some of the C APIs are not available."
    `rust_icu_sys` links `icuuc`,
    `icui18n` and `icudata`,
    not `icu`,
    and with renaming uses versioned symbols such as `ucol_open_<major>`,
    while Android's `libicu.so` exports unversioned names.
    At minSdk 26 Android therefore cannot provide ICU4C to this crate;
    shipping an ICU4C copy is the only path,
    and the candidate has no Android build or bundling support.
- CI evidence:
  `.github/workflows/test.yml:19-76` tests Linux Docker ICU 74,
  76 and 77 with default and feature sets,
  static bindgen,
  and static linking on Ubuntu and macOS.
  `.github/workflows/bazel.yml:24-66` tests Bazel on Linux and macOS.
  No workflow builds Windows or Android targets,
  and no workflow tests ICU 78 or 79.
- Corroboration and counterevidence:
  The README feature table at `README.md:136-142` still says `icu-config` is used,
  while `rust_icu_release/src/lib.rs:69` runs `pkg-config`;
  the code is authoritative.
- Command and environment:
  `rg`,
  `nl`,
  `pkg-config --modversion icu-i18n`,
  `icuinfo`,
  `llvm-nm -D` on NDK r30 stubs,
  `ls`,
  `pandoc` text extraction of the saved Android page,
  Linux x86_64,
  no container,
  exit status 0.
- Outcome and reason:
  fail H1 and the required-platform gate;
  the crate requires an external ICU4C library on every target,
  and Android at minSdk 26 has none that matches its link names and symbol versioning.

### Evidence record: dependency surface and license compatibility

- Candidate and version:
  `rust_icu_ucol` `5.8.0` and its dependency tree.
- Claim and decision relevance:
  what new crates and native dependency the shared index would add,
  and whether every license is accepted.
- Base gate or overlay gate:
  license and dependency surface;
  native overlay.
- Hard-gate status:
  pass for license;
  dependency surface recorded.
- Primary URL,
  section and access date:
  `rust_icu` manifests and `Cargo.lock` at tag `5.8.0`,
  crates.io API metadata for the added crates,
  2026-12-20;
  repository locks at `package/music-player/desktop-app/Cargo.lock` and
  `package/music-player/android-app/rust/Cargo.lock`;
  `package/music-player/desktop-app/about.toml:28-41`;
  `package/music-player/android-app/rust/about.toml:16-28`.
- Clone path,
  commit and source excerpt:
  tag `5.8.0`;
  `rust_icu_ucol/Cargo.toml:17-27`:
  ```toml
  # rust_icu_ucol/Cargo.toml:17-27
  [dependencies]
  log = "0.4.6"
  paste = "1.0"
  rust_icu_common = { path = "../rust_icu_common", version = "5.8.0", default-features = false }
  rust_icu_sys = { path = "../rust_icu_sys", version = "5.8.0", default-features = false }
  rust_icu_uenum = { path = "../rust_icu_uenum", version = "5.8.0", default-features = false }
  rust_icu_ustring = { path = "../rust_icu_ustring", version = "5.8.0", default-features = false }
  anyhow = "1.0.25"

  [dev-dependencies]
  anyhow = "1.0.25"
  ```
- Crates added beyond both app locks by name:
  - `rust_icu_ucol`,
    `rust_icu_common`,
    `rust_icu_sys`,
    `rust_icu_uenum`,
    `rust_icu_ustring` and build-time `rust_icu_release`,
    all `5.8.0`,
    Apache-2.0.
  - `paste` `1.0.15`,
    MIT OR Apache-2.0,
    declared normal dependency in `rust_icu_ucol`,
    `rust_icu_sys`,
    `rust_icu_uenum` and `rust_icu_ustring`.
  - `home` `0.5.9`,
    MIT OR Apache-2.0;
    `lazycell` `1.3.0`,
    MIT/Apache-2.0;
    `which` `4.4.2`,
    MIT.
    These three enter with the default-feature bindgen build tree.
- Crates added to the Android lock by name only:
  - `anyhow` `1.0.105`,
    MIT OR Apache-2.0;
    the desktop lock already holds it.
  - default-feature build tree:
    `bindgen` `0.69.5` (BSD-3-Clause),
    `cexpr` `0.6.0` (Apache-2.0/MIT),
    `clang-sys` `1.9.1` (Apache-2.0),
    `either` `1.17.0` (MIT OR Apache-2.0),
    `errno` `0.3.14` (MIT OR Apache-2.0),
    `glob` `0.3.4` (MIT OR Apache-2.0),
    `itertools` `0.12.1` (MIT OR Apache-2.0),
    `libloading` `0.8.9` (ISC),
    `linux-raw-sys` `0.4.15` (Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT),
    `minimal-lexical` `0.2.1` (MIT/Apache-2.0),
    `nom` `7.1.3` (MIT),
    `prettyplease` `0.2.37` (MIT OR Apache-2.0),
    `regex` `1.13.1` (MIT OR Apache-2.0),
    `rustc-hash` `1.1.0` (Apache-2.0/MIT),
    `rustix` `0.38.44` (Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT),
    `windows-sys` `0.52.0` and `0.59.0` (MIT OR Apache-2.0),
    `windows-targets` `0.52.6` (MIT OR Apache-2.0),
    and the eight `windows_*` target crates at `0.52.6` (MIT OR Apache-2.0).
  - Names already in both locks include `thiserror` `1.0.69`,
    `thiserror-impl`,
    `libc`,
    `log`,
    `lazy_static`,
    `proc-macro2`,
    `quote`,
    `syn`,
    `unicode-ident`,
    `regex-automata` and `regex-syntax`;
    resolved versions can unify under the app locks and catalog floors.
- Build-only crates:
  `rust_icu_release` `5.8.0` Apache-2.0 is new;
  `lazy_static` and `anyhow` are already in the app locks or listed;
  with default features `bindgen` `0.69.5` and its build tree enter the lock.
  Desktop lock has `bindgen` 0.72.1 and 0.73.2,
  not 0.69.5;
  Android lock has no bindgen.
  Both `about.toml` files set `ignore-build-dependencies = true`,
  so the build-time bindgen tree is excluded from the notices check,
  but it enters the lock and build environment.
  No lifecycle script,
  downloaded artifact or prebuilt binary exists in the Rust crates.
- Catalog and policy:
  `rust-catalog.toml` currently has no `rust_icu` crate and no `paste`,
  `log`,
  `thiserror`,
  `lazy_static` or `bindgen` entry;
  adding the dependency would require catalog entries and the generated workspace table.
  Release-age and no-downgrade trust checks were not run in this round.
- Corroboration and counterevidence:
  All listed license identifiers are in both apps' `accepted` lists.
  External ICU4C is Unicode-3.0,
  which both lists accept,
  but `cargo-about` checks Cargo crates and will not discover the C library's license;
  the notices task would need the ICU4C license recorded separately if the libraries ship.
- Command and environment:
  `rg`,
  `python3` dump of both lockfiles,
  `curl` crates.io API,
  Linux x86_64,
  no container,
  exit status 0.
- Outcome and reason:
  license passes;
  the runtime tree adds the five `rust_icu_*` crates plus `paste`,
  and `anyhow` on Android,
  with build-time `rust_icu_release` and optional default-feature `bindgen`.

### Evidence record: tests, CI, fuzzing and mutation

- Candidate and version:
  `rust_icu_ucol` `5.8.0` and the wider workspace at tag `5.8.0`.
- Claim and decision relevance:
  upstream test depth and CI coverage settle the tests and CI audit.
- Base gate or overlay gate:
  open-source tests and CI gate.
- Hard-gate status:
  inspected;
  tests are thin and no execution was run.
- Primary URL,
  section and access date:
  clone `.github/workflows/test.yml`,
  `.github/workflows/bazel.yml`,
  `rust_icu_ucol/src/lib.rs` and repository test directories;
  read 2026-12-20.
- Clone path,
  commit and source range:
  tag `5.8.0`,
  commit `af1ad608735015ebe893c26f526c1f966d8c6e57`;
  `rust_icu_ucol/src/lib.rs:257-343`;
  `.github/workflows/test.yml:19-76`;
  `.github/workflows/bazel.yml:24-66`;
  `coverage/report.md:1-7`.
- Unit tests:
  The `ucol` crate's test module has tests `basic`,
  `test_available`,
  `strcoll_utf8_test`,
  `strcoll_test`,
  `get_sort_key_test` and `attribute_setter`.
  They create collators,
  compare a fixed Latin list,
  build sort keys and set one case attribute.
  Only `rust_icu_common/tests/hygiene.rs` and `rust_icu_sys/tests/hygiene.rs`
  exist as integration tests in the workspace;
  `rust_icu_ucol` has no integration,
  end-to-end,
  property or fuzz test.
  No fuzzing,
  property-test,
  mutation-test or benchmark configuration was found by `rg`.
  The manual coverage report counts 8 of 51 `ucol.h` functions wrapped
  (`coverage/report.md:3-7`);
  no code-coverage configuration or CI coverage job was found.
- CI:
  `.github/workflows/test.yml:19-43` runs Linux Docker tests on ICU 74,
  76 and 77 with default features and feature sets `renaming,icu_version_in_env` and `renaming,icu_config,use-bindgen`;
  lines 44 to 76 run static-bindgen,
  static linking on Ubuntu and macOS,
  and ICU main tests.
  `.github/workflows/bazel.yml:24-66` runs Bazel tests on Linux and macOS
  with `--jobs=1 --test_env=RUST_TEST_THREADS=1`
  because of global ICU timezone race.
  No CI job targets Windows,
  Android,
  ICU 78 or ICU 79,
  and no workflow runs clippy or a linter.
- Corroboration and counterevidence:
  The tests cover only the happy comparison path;
  they do not test primary strength plus canonical decomposition,
  thread behavior,
  invalid locales,
  long inputs or ICU errors.
  No test ran in this round.
- Command and environment:
  `rg`,
  `find`,
  source reads,
  Linux x86_64,
  no container,
  exit status 0 (except the deliberate empty no-match branches).
- Outcome and reason:
  tests and CI are inspectable but thin and Linux/macOS only;
  no fuzzing or mutation evidence exists;
  no validation was executed.

### Evidence record: source quality, auditability and native boundary

- Candidate and version:
  `rust_icu_ucol` `5.8.0`,
  `rust_icu_sys` `5.8.0`,
  `rust_icu_common` `5.8.0`,
  `rust_icu_ustring` `5.8.0`,
  `rust_icu_uenum` `5.8.0`,
  `rust_icu_release` `5.8.0`.
- Claim and decision relevance:
  the human-auditability and native-code overlays ask for source size,
  unsafe boundary,
  error handling and lint policy.
- Base gate or overlay gate:
  open-source source quality;
  native and generated-code overlay.
- Hard-gate status:
  pass with limits;
  the wrapper is small and the external ICU4C implementation is unaudited.
- Primary URL,
  section and access date:
  clone at tag `5.8.0`,
  read 2026-12-20.
- Clone path,
  commit and source range:
  tag `5.8.0`,
  commit `af1ad608735015ebe893c26f526c1f966d8c6e57`;
  `rust_icu_ucol/src/lib.rs` (343 lines,
  test module starts at line 257),
  `rust_icu_common/src/lib.rs` (563 lines),
  `rust_icu_ustring/src/lib.rs` (357 lines),
  `rust_icu_sys/src/lib.rs` (121 lines),
  `rust_icu_sys/build.rs` (467 lines),
  `rust_icu_release/src/lib.rs` (140 lines),
  and ten checked-in generated binding files in `rust_icu_sys/bindgen/`.
- Source quality findings:
  - The `ucol` wrapper is one 343-line file;
    most of it is documented FFI calls,
    with a small exhaustive ordering match
    (`rust_icu_ucol/src/lib.rs:198-205`).
  - Unsafe calls are explicit in `ucol` at the FFI boundary;
    `simple_drop_impl!` calls `ucol_close`.
    `.rustc`-visible errors are checked with `common::Error::ok_or_warning` in some paths,
    while `get_sort_key` ignores the zero-length error signal from `ucol_getSortKey`,
    and `TryFrom` uses `assert!` and `unwrap()` after a `CString` conversion and `ucol_open`.
    `set_attribute` takes `&self` while mutating the collator;
    `set_strength` takes `&mut self`.
  - No `clippy.toml` or `rustfmt` configuration or CI lint job was found.
    Generated bindings carry selective `#[allow(clippy::...)]` attributes;
    `rust_icu_sys/src/lib.rs:17-20` allows inconsistent generated names.
  - Docs drift:
    `README.md:136-142` says `icu-config` is required and described,
    but `rust_icu_release/src/lib.rs:69` runs `pkg-config`;
    `LAST_RELEASED_VERSION:1` contains `5.7.0` while the crate manifests say `5.8.0`.
  - The native boundary is large:
    `rust_icu_sys/build.rs` invokes pkg-config and bindgen,
    and links external ICU4C C++ libraries and data;
    `rust_icu_sys/bindgen/lib_79.rs:2979-2984` shows generated `unsafe extern "C"` declarations.
    ICU4C source is not in this repository and is not audited here.
  - Recent fixes in other crates include a segfault in `umsg` formatting
    (issue 371,
    PR 408) and a dangling pointer in `Text` shallow clone
    (issue 348,
    PR 352),
    showing the wrapper family has had native memory-safety defects.
- Corroboration and counterevidence:
  The small wrapper surface is auditable;
  the external ICU4C implementation is mature and widely used,
  but its source is outside the candidate and carries the bulk of the code and data.
- Command and environment:
  `wc -l`,
  `rg`,
  `du -sb`,
  `sed`,
  GitHub issue reads,
  Linux x86_64,
  no container,
  exit status 0.
- Outcome and reason:
  pass with limits;
  source quality is acceptable for a small FFI wrapper,
  with stale documentation and limited error handling,
  while native boundary and external ICU4C remain the dominant risk.

### Evidence record: maintenance audit

- Candidate and version:
  `google/rust_icu`,
  `rust_icu_ucol` `5.8.0`.
- Claim and decision relevance:
  current maintenance,
  release cadence,
  review responsiveness and maintainer concentration.
- Base gate or overlay gate:
  open-source maintenance audit.
- Hard-gate status:
  not a hard-gate failure;
  active with a release credential blocker.
- Primary URL,
  section and access date:
  `https://api.github.com/repos/google/rust_icu` endpoints for issues,
  pull requests,
  releases,
  commits,
  contributors and security advisories;
  `https://crates.io/api/v1/crates/rust_icu_ucol`;
  accessed 2026-12-20.
- Clone path,
  commit and source range:
  tag `5.8.0`;
  repository metadata,
  `.github/workflows/auto_release.yml:17-47`,
  `.github/workflows/test.yml`,
  `.github/workflows/bazel.yml`.
- Repository and release facts:
  - Default branch `main`,
    not archived,
    pushed 2026-12-11T23:35:06Z,
    updated 2026-12-13T12:56:32Z,
    142 stars,
    38 forks,
    GitHub license Apache-2.0.
  - GitHub release `5.8.0` is the only release object,
    published 2026-08-20T19:52:36Z.
  - crates.io `rust_icu_ucol` versions include 5.8.0 on 2026-08-20,
    5.7.0 on 2026-07-06,
    5.6.0 and 5.5.0 on 2026-03-24,
    5.4.0 and 5.3.0 on 2025-10-16 and 2025-10-17,
    and 5.1.0 on 2025-07-13.
  - Issue 417 "Expired release credentials" is open since 2026-10-26,
    with 5 comments;
    `filmil` says they cannot refresh the credentials and asks for a handoff,
    `Manishearth` relayed it and was assigned.
    The release workflow depends on repository release tokens.
    Commits up to 2026-12-11 include merges after 5.8.0,
    so those changes have not reached a crates.io release.
- Issue sample (all 18 non-pull-request issues updated since 2025-12-20 inspected):
  - Open:
    issue 417 expired release credentials;
    issue 236 FreeBSD versioned functions (open since 2022,
    11 comments,
    last activity 2026-10-03 linking PR 415);
    issue 267 OpenSUSE versioned functions (open since 2023,
    4 comments,
    labeled good first issue and help wanted);
    issue 406 Bazel workflow matrix (opened 2026-08-12,
    no comments);
    issue 394 remove Bazel migration artifacts (opened 2026-08-12,
    no comments).
  - Closed in the window:
    issue 414 runtime detection and loading of ICU4C
    (closed by its author after the maintainer pointed to ICU4X or a separate project;
    not implemented);
    issue 371 `umsg` segfault;
    issue 348 `Text` dangling pointer;
    issue 392 workspace release members;
    issue 390 flaky `umsg` test;
    issue 376 Bazel migration;
    issue 302 `utrans` assertion,
    marked obsolete;
    issue 301 macOS static linking;
    issue 299 buildenv test;
    issue 81 ctags;
    issue 257 future ICU builder;
    issues 405 and 400 Bazel workflow.
  - Maintainer comments in that issue sample:
    `filmil` wrote 12 comments;
    `Manishearth` wrote 3 comments (issue 417);
    `clydegerber` wrote none in this sample.
  - Maintainer actions in the sample:
    `filmil` closed 11 issues,
    labeled issues 267 and 81,
    and merged pull requests 416,
    410,
    413,
    412 and 411;
    `Manishearth` closed issue 390,
    was assigned issue 417,
    and merged pull requests 420,
    419 and 418.
- Pull requests (10 most recently updated inspected):
  - PR 421 by Maxerns,
    open since 2026-12-13,
    no review or comment.
  - PRs 420,
    419 and 418 by erickt,
    opened 2026-12-11 and merged 2026-12-11 within minutes to about an hour;
    each was approved by Manishearth,
    with commits dated 2026-12-09 and 2026-12-10;
    no maintainer comment.
  - PR 416 by clydegerber,
    merged 2026-10-26 about 20 hours after opening,
    no recorded review.
  - PR 415 by ip1981,
    open since 2026-10-02,
    only a CLA bot comment,
    no maintainer review or reply,
    stale more than two months;
    it addresses the versioned-function detection issue.
  - PR 410 by clydegerber,
    merged 2026-08-20 about 19 hours after opening,
    no recorded review.
  - PRs 413 and 412 by filmil,
    merged within minutes to half an hour,
    no review;
    PR 411 is the release-please release merge,
    also same day.
- Commit authors since 2025-12-20:
  124 distinct commits from 2026-02-01 to 2026-12-11;
  `filmil` 70,
  `clydegerber` 30,
  `google-labs-jules[bot]` 12,
  `Manishearth` 6,
  `erickt` 3,
  `Master-Hash` 3.
  Maintainer concentration is high in `filmil`.
- Security advisories:
  GitHub security advisories endpoint returned an empty list.
  Recent merged fixes in other crates addressed unsafe FFI bugs;
  no advisory claim is made here.
- Corroboration and counterevidence:
  The project is active through December 2026,
  and recent external fixes were reviewed and merged quickly;
  against that,
  releases stopped after 2026-08-20 with an open release-credential issue,
  the portability pull request 415 is unreviewed and stale,
  and issues 236 and 267 remain open for years.
- Command and environment:
  `gh api` with pagination for issues and commits,
  `gh api` for pull requests,
  comments,
  reviews,
  events and security advisories,
  `curl` crates.io API,
  `python3` summaries,
  Linux x86_64,
  no container,
  exit status 0.
- Outcome and reason:
  active maintenance with a release-credential bottleneck and stale portability fixes;
  not abandoned,
  but recent merged source changes have not reached a release.

## Readings checked and disagreements

The brief's general-knowledge reading said:
"it links a system or bundled ICU4C through `bindgen`,
which would make the Android and Windows builds depend on a C library;
that would fail the 'no system library the NDK does not ship' line of the measured context."

Checked against source:

- Agreed:
  `rust_icu` depends on an external ICU4C native library,
  and that fails the Android minSdk 26 no-NDK-system-library line.
  The default Cargo build also runs bindgen,
  needs pkg-config and libclang,
  and links `icuuc`,
  `icui18n` and `icudata` (or Windows names).
- Corrected:
  the Cargo build links an external ICU4C library but does not bundle or download ICU;
  `README.md:171-176` explicitly relies on an external ICU library.
  Only the separate Bazel module extension downloads ICU 74 to 77 and main sources
  (`bazel/icu_deps.bzl:39-78`) and builds them;
  the Cargo build script downloads nothing.
  A non-bindgen path exists with `--no-default-features --features renaming,icu_version_in_env`,
  using checked-in bindings for ICU majors 63,
  70 to 74,
  and 76 to 79,
  but it still links external ICU4C libraries.
  The build script calls `pkg-config`,
  not `icu-config`;
  the README feature table is stale.
- Android refined:
  Android does expose a subset of ICU4C through `libicu.so`,
  starting at API 31,
  and its `ucol` functions appear in the NDK r30 stub from API 33,
  not at API 26.
  `rust_icu` links `icuuc`,
  `icui18n` and `icudata`,
  not `icu`,
  and its versioned calls expect ICU-version-suffixed symbols,
  while Android's `libicu.so` exports unversioned `ucol` names.
  So Android's own ICU is not reachable for this crate at minSdk 26 without shipping a copy,
  for both API-level and link-name reasons.
- Windows and macOS:
  both need an ICU4C library supplied externally;
  Windows GNU has no system copy,
  and upstream macOS testing installs Homebrew ICU.

No other measured-context claim in the brief conflicted with the tree:
the two lockfiles match the stated ICU4X crates,
`icu_collator` is absent from all `Cargo.lock` files under `package/`,
and the desktop and Android collation call sites are as stated.

## External execution manifest (not executed)

No execution was run.
The execution gate is not passed.
This manifest records what would be needed if an execution request came next,
so that running it is a separate approved step;
the candidate already exited on the platform hard gate.

- Candidate and pinned revision:
  `rust_icu` `5.8.0`,
  crate `rust_icu_ucol` `5.8.0`,
  upstream `https://github.com/google/rust_icu`,
  tag `5.8.0` commit `af1ad608735015ebe893c26f526c1f966d8c6e57`,
  published crates from commit `989cfaa6dd67727d159296f4f51e91c7869daf47`.
- Artifact checksums:
  the six published `.crate` SHA-256 values are those under "Evidence record:
  version,
  provenance and license":
  `rust_icu_ucol` `7c59dfa51be94645fa0bcd9d618475ddf95131967c3ad51fe4a4e0e29bbb9338`,
  `rust_icu_sys` `7bf2afe1327bd09e8d50bcf8abcea97410a10b2f10b932e994abad414038a711`,
  `rust_icu_common` `336ec4aad4d33540be93f536d1fcc9ac8296eca21095c02dfaa7e5a6b6ff9d90`,
  `rust_icu_uenum` `922df640912e383005ecf59ed6e7f7357a3e2bf125b35bc608f9eaae60eff926`,
  `rust_icu_ustring` `78e6ff3c2659716ab72ca66fcbddc9e7982a7de7ec6b691e761b5aa34f53c690`,
  `rust_icu_release` `adff2447072626b05450f000578265104ba9df89e67e781ee54add74abed97e8`.
  They were downloaded and hashed in this round;
  no artifact was executed.
- Top-level command proposed for a separate Linux validation:
  a resource-bounded container from a digest-pinned image with system ICU 78.3 headers,
  pkg-config and libclang,
  mounting the clone read-only and a private write volume,
  after an inspected offline dependency fetch:
  `podman run --rm --memory=2g --cpus=2 --pids-limit=256 --blkio-weight 10`,
  `--network=none --read-only --tmpfs /tmp:rw,noexec,nosuid,size=256m`,
  `-v <clone>:/src:ro -v <scratch-target>:/target:rw -w /src <pinned-image-and-digest>`,
  `cargo test --locked --offline --manifest-path /src/Cargo.toml -p rust_icu_ucol`.
  A separate `cargo fetch --locked` phase with network enabled and a private `CARGO_HOME` would run first,
  and the image and digest must be resolved and recorded before execution.
- Statically discovered commands reachable from the candidate tree:
  - `rust_icu_sys/build.rs:383-411` calls `pkg-config` for `icu-i18n` through `rust_icu_release/src/lib.rs:65-127`;
  - `rust_icu_sys/build.rs:218-289` runs bindgen in-process through libclang
    and writes generated files into `OUT_DIR`;
  - normal `cargo`,
    `rustc`,
    linker and test binary execution;
  - the workflow files also call Bazel,
    `bazel test`,
    Docker and apt,
    but those are not part of a Cargo test run;
  - no package lifecycle script,
    network call or runtime process exists in `rust_icu_ucol` source.
- Files inspected to establish the tree:
  `Cargo.toml`,
  `Cargo.lock`,
  all crate `Cargo.toml` files,
  `rust_icu_ucol/src/lib.rs`,
  `rust_icu_sys/build.rs`,
  `rust_icu_sys/src/lib.rs`,
  `rust_icu_sys/bindgen/**`,
  `rust_icu_common/src/lib.rs`,
  `rust_icu_ustring/src/lib.rs`,
  `rust_icu_release/src/lib.rs`,
  `rust_icu/src/lib.rs`,
  `.github/workflows/*.yml`,
  `Makefile`,
  `bazel/icu_deps.bzl`,
  `third_party/icu_74/icu.BUILD.bazel`,
  `README.md` and `LICENSE`.
- Expected reads,
  writes,
  subprocesses,
  network endpoints and outputs:
  - reads:
    clone source and Cargo manifests,
    cargo registry cache,
    system ICU headers and shared libraries,
    pkg-config metadata;
  - writes:
    Cargo target directory and build-script `OUT_DIR` in the private write volume,
    private `CARGO_HOME`,
    disposable `HOME` and `TMPDIR`;
    no repository source write;
  - subprocesses:
    `pkg-config`,
    compiler and linker for Rust crates,
    test binaries that create collators and compare strings;
    bindgen loads libclang and reads headers;
  - network:
    crates.io during the inspected fetch phase only;
    no network endpoint in the tested source;
  - outputs:
    test process exit status and logs;
    no generated artifact is kept outside the private scratch volume.
- Container or VM image and digest:
  none used in this evaluation;
  a future run must pin and record the image digest first,
  including the exact ICU4C package version and its headers and libraries.
- Resource ceilings:
  2 GiB memory,
  2 CPUs,
  256 processes,
  file-descriptor limit 1024,
  a bounded private scratch volume for disk,
  no network after the dependency-fetch phase,
  and a wall-clock deadline owned by the container or process boundary.
  These are proposed skill defaults,
  not measured from a run;
  no elapsed time exists because nothing ran.
- Credential,
  environment,
  home and mount policy:
  no ambient credentials,
  no real home-directory mount,
  disposable `HOME`,
  `XDG_RUNTIME_DIR` and `TMPDIR` under the scratch folder,
  `DBUS_SESSION_BUS_ADDRESS` unset,
  read-only source mount,
  private scratch write volume,
  network disabled after dependency fetch.
- Success,
  failure,
  cleanup and stop conditions:
  success would be exit status 0 with the expected test names `basic`,
  `test_available`,
  `strcoll_utf8_test`,
  `strcoll_test`,
  `get_sort_key_test` and `attribute_setter`;
  a nonzero status or missing test name stops the run and keeps complete output once under its own log;
  any undeclared command,
  write,
  network endpoint or native boundary stops execution and requires updating this manifest;
  cleanup removes the container and disposable scratch;
  a deadline stops the run and records partial output.
- Deviations from default isolation:
  none yet because nothing ran;
  the only planned deviation is the network-enabled dependency-fetch phase,
  which needs its own inspected step,
  and the base image is not selected or digest-pinned yet.

## Hard-gate outcomes

- Category fit:
  pass.
- Hard constraint H1,
  required target build:
  fail.
  The crate needs an external ICU4C library on Linux,
  Windows GNU,
  macOS arm64 and Android,
  and Android minSdk 26 has no NDK ICU library;
  it bundles no ICU copy.
- Hard constraint H2,
  collation behavior:
  pass for capability.
  ICU4C provides UCA with CLDR root tailoring,
  root locale,
  primary strength and canonical decomposition,
  and a bytewise sort key;
  the data version follows the linked ICU4C.
- Hard constraint H3,
  license and provenance:
  pass.
  Apache-2.0 crates,
  accepted added-crate licenses and inspectable published source;
  external ICU4C is Unicode-3.0.
- License and terms:
  pass.
- Required source:
  available and mapped.
- Native and prebuilt provenance:
  pass for the Rust crates and generated bindings;
  external ICU4C provenance is separate.
- Security boundary:
  pass with limits;
  no high-trust boundary applies and the wrapper is small,
  while the native ICU4C boundary is external.
- Reproducible validation path:
  inspectable,
  not executed.
- Required platform:
  fail,
  for the same reason as H1.

`rust_icu_ucol` exits on hard constraint H1 and the required-platform screening gate.
It is not hard-gate confirmed,
not validated,
not scored and not recommended.
Score:
not applicable.
This file stops there.

[decision]: ../decision/owner-answers-of-2026-12-20-shared-search-on-uniffis-jni-backend.md
