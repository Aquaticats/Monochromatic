# jiff 1.0 renamed `Zoned` to `ZonedDateTime`, so a lock bump stops the wrapper compiling and an offline cache reports a download instead

Note 2026-12-15T18:56:48-05:00:
`toolchain.lock.json` is now `chromapm.lock.json` (renamed on 2026-12-14 in `f6f0e0ef8b`).

Evidence date 2026-11-29,
unapproved and non-final:
the owner declares work complete.
What this record observed is marked "measured here",
and what it quotes from the session's own record is marked with the file and line it came from.
The three compiler errors in the wrapper itself were captured by a round of this session on 2026-11-29
and are quoted from issue 6712,
not re-run here;
every mechanism around them was measured here on fixtures.

Versions this record is about:

- jiff `1.0.3`,
  checksum `107f2e89536b6818514025f6787b0d94d819e54fe3b40365275fc753de485b3f`
  (`package/git-policy/cli/Cargo.lock:1174-1177`,
  and the `.crate` file the machine's cargo cache holds under that name hashes to the same value).
  Its tag is commit `6251312ca1ccb078f53896e11847cd9a5decae93` (released 2026-11-24).
- jiff `0.2.45`,
  tag commit `cc8fa6cdafbbde36f3b286c4425ef3da9fe59614`,
  the version the lock held before the daily update.
- The consumer:
  `package/git-policy/cli` at `0.6.1-alpha.57`.
- cargo `1.102.0-nightly (39eba940b 2026-11-27)`,
  rustc `1.102.0-nightly (6181cc4f0 2026-11-28)`,
  the toolchain `toolchain.lock.json` names for `nightly-2026-11-29`.

## Symptom

One lock bump leaves two failures,
and the one a reader meets first hides the other.

The wrapper stops compiling,
on the tree the daily update of 2026-11-29 left,
with three errors from two call sites
(captured by the round that ran `mise run //package/git-policy/cli:native:check` at `2164f6ce21`,
quoted in issue 6712 and in `doc/handover/cli-git-rust-implementation.md`,
"What the morning of 2026-11-29 meets first"):

```text
error[E0433]: cannot find Zoned in jiff
  --> src/native/worktree_clone_removal_proof_and_plan/started_moment.rs:58:18
error[E0425]: cannot find type Zoned in crate jiff
  --> src/native/conflict/discarded_prune_stamps.rs:107:24
error[E0599]: no method named to_zoned found for struct jiff::civil::DateTime
  --> src/native/conflict/discarded_prune_stamps.rs:107:38
```

The compiler writes each name in backticks,
as the section "What fails" shows;
the issue's text and the handover's leave them off,
and this record keeps their text as it stands.

Before any of that,
a check that runs with `--locked --offline`
(`package/git-policy/cli/mise.toml:187`,
`package/git-policy/cli.fuzz/mise.toml:32-36`) stops at a crate the cache does not hold,
with no compiler line at all.
This is what the daily update's own fix-forward report carried as its first error
(issue 6712,
body,
"First error"):

```text
error: failed to download `owo-colors v4.4.1`
```

The same shape reproduces,
measured here,
with a lock naming a jiff version this machine's cache does not hold:

```text
error: failed to download `jiff v1.0.2`

Caused by:
  attempting to make an HTTP request, but --offline was specified
```

Both checks that went red,
`package/git-policy/cli` `lint:clippy` and `package/git-policy/cli.fuzz` `lint:types`,
are the same two failures:
the download error in front,
the rename behind it.
The daily update opened issues 6712 and 6713 for them,
and both were closed by one commit.

## Root cause

Two independent causes,
one per failure.
The rename explains the compile errors;
the offline cache explains why the first error a reader saw named a download.

### jiff 1.0.0 renamed the type, with no alias left behind

jiff `1.0.0` (2026-11-15) says it in its own changelog,
and the passage is one paragraph
([CHANGELOG.md#L38-L41](https://github.com/BurntSushi/jiff/blob/6251312ca1ccb078f53896e11847cd9a5decae93/CHANGELOG.md?plain=1#L38-L41)):

```md
# jiff 1.0.3, CHANGELOG.md:38-41 (tag 1.0.3, commit 6251312ca1ccb078f53896e11847cd9a5decae93)
The most significant breaking change in this release large but simple: the
`Zoned` type has been renamed to `ZonedDateTime`. This also impacts APIs like
`Timestamp::to_zoned`, which are now called `Timestamp::to_zoned_datetime`. The
remaining breaking changes are pretty minor and shouldn't impact most users.
```

The entry that names the change
([CHANGELOG.md#L65-L66](https://github.com/BurntSushi/jiff/blob/6251312ca1ccb078f53896e11847cd9a5decae93/CHANGELOG.md?plain=1#L65-L66)):

```md
# jiff 1.0.3, CHANGELOG.md:65-66 (tag 1.0.3, commit 6251312ca1ccb078f53896e11847cd9a5decae93)
* [#374](https://github.com/BurntSushi/jiff/issues/374):
**BREAKING**: Rename `Zoned` to `ZonedDateTime`.
```

The rename commit is `be2cd0a3f00d533dc6328ca50908f62c26c6cac1`,
`feat!: rename `Zoned` to `ZonedDateTime` (#374)`,
committed 2026-11-15T21:23:03Z.

In `1.0.3` the type is declared under the new name
([crates/jiff/src/zoned.rs#L322](https://github.com/BurntSushi/jiff/blob/6251312ca1ccb078f53896e11847cd9a5decae93/crates/jiff/src/zoned.rs#L322)):

```rust
// jiff 1.0.3, crates/jiff/src/zoned.rs:322 (commit 6251312ca1ccb078f53896e11847cd9a5decae93)
pub struct ZonedDateTime {
```

The crate root re-exports that name and no other
([crates/jiff/src/lib.rs#L779-L782](https://github.com/BurntSushi/jiff/blob/6251312ca1ccb078f53896e11847cd9a5decae93/crates/jiff/src/lib.rs#L779-L782)):

```rust
// jiff 1.0.3, crates/jiff/src/lib.rs:779-782 (commit 6251312ca1ccb078f53896e11847cd9a5decae93)
    zoned::{
        ZonedDateTime, ZonedDateTimeArithmetic, ZonedDateTimeDifference,
        ZonedDateTimeRound, ZonedDateTimeSeries, ZonedDateTimeWith,
    },
```

Nothing in `1.0.3` carries the old name forward,
so there is no deprecation warning to follow and no compatibility shim to switch on:
at that tag,
`git grep --count -e 'type Zoned ' -e 'Zoned =' 6251312ca1ccb078f53896e11847cd9a5decae93 -- crates/jiff/src`
names no file,
and the count of matches is zero.

Under `0.2.45` the same places carry the old names,
which is why the same two lines compiled the day before the bump
([crates/jiff/src/zoned.rs#L317](https://github.com/BurntSushi/jiff/blob/cc8fa6cdafbbde36f3b286c4425ef3da9fe59614/crates/jiff/src/zoned.rs?plain=1#L317),
[crates/jiff/src/civil/datetime.rs#L1514](https://github.com/BurntSushi/jiff/blob/cc8fa6cdafbbde36f3b286c4425ef3da9fe59614/crates/jiff/src/civil/datetime.rs#L1514)):

```rust
// jiff 0.2.45, crates/jiff/src/zoned.rs:317 (commit cc8fa6cdafbbde36f3b286c4425ef3da9fe59614)
pub struct Zoned {
```

```rust
// jiff 0.2.45, crates/jiff/src/civil/datetime.rs:1514 (commit cc8fa6cdafbbde36f3b286c4425ef3da9fe59614)
    pub fn to_zoned(self, tz: TimeZone) -> Result<Zoned, Error> {
```

`1.0.3` keeps the function and renames it
([crates/jiff/src/civil/datetime.rs#L1516](https://github.com/BurntSushi/jiff/blob/6251312ca1ccb078f53896e11847cd9a5decae93/crates/jiff/src/civil/datetime.rs?plain=1#L1516)):

```rust
// jiff 1.0.3, crates/jiff/src/civil/datetime.rs:1516 (commit 6251312ca1ccb078f53896e11847cd9a5decae93)
    pub fn to_zoned_datetime(
```

### The bump came from the lockfile and the manifest floor, in one daily-update commit

The daily update of 2026-11-29 (unit ended 01:26:27-05:00) landed `e1e04c611a`,
`chore(*): daily update of the pnpm and Cargo dependency locks`,
59 files,
2026-11-29T00:49:07-05:00.
In the wrapper's own locks it moved the crate and everything jiff pulls with it:

```text
# package/git-policy/cli/Cargo.lock, diff of e1e04c611a529c52031d940fdbf20250cba5a565
 name = "jiff"
-version = "0.2.45"
+version = "1.0.3"
 source = "registry+https://github.com/rust-lang/crates.io-index"
-checksum = "34e6d07feb763c647199bd9072192b9639da3b5ffde49afd73c08b1d5ceb1469"
+checksum = "107f2e89536b6818514025f6787b0d94d819e54fe3b40365275fc753de485b3f"
```

The same commit raised the workspace floor (`package/git-policy/cli/Cargo.toml`,
line 276 at that commit and line 281 today):

```text
# package/git-policy/cli/Cargo.toml, diff of e1e04c611a529c52031d940fdbf20250cba5a565
-jiff = { version = ">=0.2.45", default-features = false }
+jiff = { version = ">=1.0.3", default-features = false }
```

The crate's own dependency line takes jiff with `default-features = false`
(`package/git-policy/cli/Cargo.toml:174`),
with `features = ["std"]` at the tree that failed,
so the type exists and only its name moved:
no feature the bump removed took it away,
which the fixture in "Verification" shows by compiling the old names against `1.0.3` with that same set.

Resolved today,
`cargo tree --locked --offline --invert jiff --depth 1` in `package/git-policy/cli`
prints one version and two dependents:

```text
jiff v1.0.3
├── gix-date v0.19.0
└── monochromatic-git-policy-cli v0.6.1-alpha.57 (…/package/git-policy/cli)
```

`gix-date` reaches jiff through the scanner's dependency tree,
so pinning the wrapper's own line back does not by itself keep `1.0.3` out of the build:
cargo will hold both majors side by side,
which is what the pin workaround in "Verified workarounds" states as its cost.

### Why the first error named a download and not the rename

Cargo resolves and downloads before it compiles,
so a crate the offline cache is missing ends the run at the download
and no compiler diagnostic is produced at all.
The message comes from cargo's own source,
`src/workspace/package.rs:416-420`,
which wraps any failed package fetch
([#L416-L420](https://github.com/rust-lang/cargo/blob/8622af61c43f929316137954c2e1c50bef62a3b8/src/workspace/package.rs?plain=1#L416-L420)):

```rust
// rust-lang/cargo, src/workspace/package.rs:416-420 (commit 8622af61c43f929316137954c2e1c50bef62a3b8)
        let pkg = match source
            .download(id)
            .await
            .context("unable to get packages from source")
            .with_context(|| format!("failed to download `{}`", id))?
```

and the `Caused by` line is the offline guard in `src/util/network/http.rs:69-73`
([#L69-L73](https://github.com/rust-lang/cargo/blob/8622af61c43f929316137954c2e1c50bef62a3b8/src/util/network/http.rs?plain=1#L69-L73)):

```rust
// rust-lang/cargo, src/util/network/http.rs:69-73 (commit 8622af61c43f929316137954c2e1c50bef62a3b8)
        if let Some(offline_flag) = gctx.offline_flag() {
            bail!(
                "attempting to make an HTTP request, but {offline_flag} was \
                specified"
            )
```

Measured here,
a fixture whose lock names a version the cache lacks prints those two messages and stops,
with no `Compiling` line and no compiler error,
under the same `--locked --offline --all-targets -- -D warnings` the wrapper's task runs.

That is the whole of the trap:
the daily update's first reading
("Clippy only needed the crates fetched",
`doc/handover/cli-git-rust-implementation.md`,
"The daily update of 2026-11-29 ended with a success result") was a correct reading of the only line the report had,
and was wrong about the cause.
It was corrected at 2026-11-29T03:06:38-05:00,
in the same section,
after a round's `cargo fetch --locked` put the new crates in the cache
and `native:check` at `2164f6ce21` ended on the three compile errors
(issue 6712,
comment of 2026-11-29T08:01:45Z).
The download line was never the cause;
`owo-colors` is one entry of a list of 107 newly locked crate versions in 39 lockfiles
that the same commit landed
(`doc/handover/cli-git-rust-implementation.md`,
"The daily update of 2026-11-29 ended with a success result").

### Two further 1.0 changes that look like this one and are not

Both are worth naming so the next reader does not re-derive them.

The crate's clock went on answering UTC when no zone was detectable,
before the bump and after it,
so this is not a 1.0 regression.
`TimeZone::system` falls back the same way in both versions
(`crates/jiff/src/tz/timezone.rs:330-342` at `0.2.45`,
`:334-346` at `1.0.3`),
and the reason the wrapper reads this machine's zone at all is that the scanner's
`gix-date` asks jiff for its default features.
The wrapper's own manifest names `tz-system` now,
in `b1bf388b716bb6733a7a5d249d7b5ce9760750df`
(2026-11-29T08:03:59-05:00,
"the plan's stamp is held by value,
in a zone east and west of UTC and across a summer-time change"),
which is a separate finding (`The alpha.56 read's L6`),
not part of this bump.

The `jiff-core` crate appearing under jiff in the lock is not a new dependency either:
`0.2.45` already depended on `jiff-core 0.1.7`
(same lock diff of `e1e04c611a`),
and only its version moved.

## Verification

### The harness

Four fixtures and three cache arrangements,
each a directory of its own under the run's scratch folder.
Nothing here installs anything,
and neither `~/.cargo` nor the machine's shared cache is written:
every arm sets `CARGO_HOME` to a copy under the run's scratch folder,
and `CARGO_TARGET_DIR` to a target directory beside the fixture.
The toolchains are called by their absolute path
(`/home/user/.rustup/toolchains/nightly-2026-11-29-x86_64-unknown-linux-gnu/bin/cargo`)
because the fixture sits outside the repository,
where `mise` finds no task.
Each arm ran in a scope of its own:
`systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax=4G`,
`CPUQuota=400%`,
`TasksMax=1024`,
`IOWeight=1` and `RuntimeMaxSec=900`.

Three cache arrangements:
one holding this machine's full registry cache,
one holding the index alone,
and one holding the index alone that an online fetch later filled.

The fixture that keeps the wrapper's two call shapes
(`Cargo.toml`):

```toml
[package]
name = "jiff-rename-fixture"
version = "0.0.0"
edition = "2024"

[dependencies]
jiff = { version = "=1.0.3", default-features = false, features = ["std"] }
```

and its `src/lib.rs`,
which is the wrapper's two call sites reduced to their shape
(`started_moment.rs:58` and `discarded_prune_stamps.rs:107` at `2164f6ce21`,
the tree the daily update left):

```rust
// package/git-policy/cli/Cargo.toml:205 allows this lint, so the fixture does too.
#![allow(clippy::needless_return)]

const STAMP_FORMAT: &str = "%Y-%m-%dT%H:%M:%S%:z";

pub fn now_with_offset() -> String {
    return jiff::Zoned::now().strftime(STAMP_FORMAT).to_string();
}

pub fn parse_stamp(name: &str) -> Option<i64> {
    let civil: jiff::civil::DateTime = name.parse().ok()?;
    let instant: jiff::Zoned = civil.to_zoned(jiff::tz::TimeZone::UTC).ok()?;
    return Some(instant.timestamp().as_millisecond());
}
```

The second fixture is that same source with the manifest pinned to `=0.2.45`,
and the third is the same source with `1.0.3`'s names
and the manifest at `=1.0.3`.

The fourth fixture is the offline-cache shape,
a lock naming a version this machine's cache does not hold
(`1.0.2`,
released 2026-11-21 and never fetched here):

```toml
[package]
name = "jiff-offline-cache-fixture"
version = "0.0.0"
edition = "2024"

[dependencies]
jiff = { version = "=1.0.2", default-features = false, features = ["std"] }
```

Its source uses `1.0.3`'s names,
so nothing in it can fail to compile once the crate arrives:
whatever it prints is about the cache alone.

### What fails

The wrapper's call shapes against `1.0.3`
(`cargo clippy --locked --offline --all-targets -- -D warnings`,
exit status 101):

```text
error[E0433]: cannot find `Zoned` in `jiff`
  --> src/lib.rs:11:18
   |
11 |     return jiff::Zoned::now().strftime(STAMP_FORMAT).to_string();
   |                  ^^^^^ could not find `Zoned` in `jiff`

error[E0425]: cannot find type `Zoned` in crate `jiff`
  --> src/lib.rs:16:24
   |
16 |     let instant: jiff::Zoned = civil.to_zoned(jiff::tz::TimeZone::UTC).ok()?;
   |                        ^^^^^ not found in `jiff`

error[E0599]: no method named `to_zoned` found for struct `jiff::civil::DateTime` in the current scope
  --> src/lib.rs:16:38
...
error: could not compile `jiff-rename-fixture` (lib) due to 3 previous errors
error: could not compile `jiff-rename-fixture` (lib test) due to 3 previous errors
```

The three error codes are the round's three,
and the library and the test build fail separately,
which is the pair of runs the wrapper's task and the fuzz sidecar make.

A lock naming a version the cache lacks,
against the same full cache,
under the same flags
(exit status 101):

```text
error: failed to download `jiff v1.0.2`

Caused by:
  attempting to make an HTTP request, but --offline was specified
```

`cargo fetch --locked --offline` against a cache holding the index alone prints the same two lines and exits 101.

A lock file that does not exist yet fails with a third message,
measured here on the same fixture before its first build,
and it is easy to mistake for the other two:

```text
error: cannot create the lock file .../Cargo.lock because --locked was passed to prevent this
help: to generate the lock file without accessing the network, remove the `--locked` flag and use `--offline` instead.
```

### How the source links were checked

Every link to a file this repository does not own was opened in `agent-browser`,
and each landed with the quoted lines marked as the page's highlighted range:
both files in jiff and both in cargo,
each pinned to the commit named beside it.
Two things about that are worth passing on.

A blob page for a Markdown file does not carry line anchors at all,
so a `#L38-L41` on `CHANGELOG.md` or `AI_POLICY.md` selects nothing;
the same URL with `?plain=1` before the fragment renders the file's lines and marks them.
A page needs several seconds after it opens before the lines are there and marked,
and a check that reads at once finds none.

GitHub answered two of these reads with its own error page,
titled `Unicorn!`,
whose body says the site is having a bad day;
reloading the same URL a moment later served the file.
An empty answer is therefore not evidence that an anchor is wrong,
and the check was repeated until the page was the file's.

### What works

The same call shapes with `1.0.3`'s names,
against `1.0.3`,
under the same flags:
the `Finished` line for the dev profile,
then exit status 0.

The old names against `0.2.45`,
with the manifest pinned and `--offline`:
`Finished` and exit status 0.
So the failure is the rename and not the flags,
not the feature set,
and not this machine's cache.

`cargo fetch --locked --offline` against the whole cache,
for a lock the cache satisfies,
exits 0 with nothing to do.

## Verified workarounds

### Rename the call sites, as the wrapper did

The fix that landed is the smallest one:
two names at two call sites,
`dec59bb259` (2026-11-29T05:22:28-05:00,
`fix(git-policy-cli): build against jiff 1.0, which renamed Zoned to ZonedDateTime`),
one line in each of two files.
The fixture with `1.0.3`'s names in "What works" is that change.

```text
# package/git-policy/cli/src/native/conflict/discarded_prune_stamps.rs, diff of dec59bb259d798eac5f0f6209ad1d5ee8877866d
-    let instant: jiff::Zoned = civil.to_zoned(jiff::tz::TimeZone::UTC).ok()?;
+    let instant: jiff::ZonedDateTime = civil.to_zoned_datetime(jiff::tz::TimeZone::UTC).ok()?;
```

```text
# package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/started_moment.rs, diff of dec59bb259d798eac5f0f6209ad1d5ee8877866d
-    return jiff::Zoned::now().strftime(STAMP_FORMAT).to_string();
+    return jiff::ZonedDateTime::now().strftime(STAMP_FORMAT).to_string();
```

Tradeoff:
every later call site written from memory uses the old name and fails the same way,
and there is no deprecation warning to teach it,
because `1.0.3` keeps no alias.
A reader of the wrapper's git history finds the names in the commit message.

### Pin back to the 0.2 line, if a build must go out before the rename lands

Pin the crate and its floor back,
which compiles the old names again as measured in "What works":

```toml
# The pin form: package/git-policy/cli/Cargo.toml:281 with `>=1.0.3` replaced. Not what landed.
jiff = { version = "=0.2.45", default-features = false }
```

Tradeoffs:
the daily update exists to raise floors and will propose `>=1.0.3` again the next night,
so the pin is a one-day delay that has to be re-applied;
the workspace floor is shared with the other Rust packages,
so the pin has to be coordinated there;
and `gix-date 0.19.0` still takes `1.0.3`,
so the build holds both majors and compiles jiff twice,
which costs build time without buying the old names anywhere but the wrapper's own crate.

### Prefetch the lock before the offline checks run

An online `cargo fetch --locked` in the package folder,
then the offline check.
Measured here on the cache that held the index alone:
the offline fetch exits 101,
`cargo fetch --locked` downloads 12 crates
(among them `jiff v1.0.2`,
`jiff-core v1.0.2`,
`log v0.4.35`,
`serde_core v1.0.229`) and exits 0,
and the same offline fetch then exits 0.

Tradeoffs:
it needs network at a moment the rest of the run is offline by design,
it writes into the shared cache that every other build on this machine reads,
and it buys nothing for a rename:
the crates arrive and the compile errors that were behind them arrive with them,
which is what happened on 2026-11-29.
Its real value is diagnostic:
it moves the reader from "a crate is missing" to the error that a missing crate hides.

### Read the lock's own version first

When a check under `--locked --offline` reports a download,
the version in the error is a fact to check against the lock
(`rg -A3 '^name = "jiff"' package/git-policy/cli/Cargo.lock`),
because a lock and a cache that disagree can only ever be fixed on one side.
This is a habit rather than a patch,
and it costs nothing,
but it is what separates "the update broke the build" from "the update moved a version nothing has fetched".

## What does not work

- **Reading the download line as the cause.**
  It was read that way in the handover at 2026-11-29T01:28:40-05:00 and corrected at 03:06:38-05:00
  in the same section.
  The measured fixture shows why the reading is so easy:
  a `--offline` run that cannot download prints no compiler output at all,
  so the run's whole evidence is one line about a crate.
- **Fetching,
  and expecting the check to pass.**
  A round's `cargo fetch --locked` put the crates in the cache on 2026-11-29,
  and the very next check at `2164f6ce21` failed on the rename
  (issue 6712,
  comment of 2026-11-29T08:01:45Z).
- **Turning a feature on to get the old name back.**
  `Zoned` is not behind a feature in `1.0.3`;
  the crate root re-exports `ZonedDateTime` and nothing else,
  and a search of that tag's sources for a `Zoned` alias finds none.
  `default-features = false, features = ["std"]` is enough for the type to exist under its new name,
  as the passing fixture shows,
  so no feature either hides or restores it.
- **Relying on a deprecation warning.**
  `1.0.3` has no deprecated `Zoned` shim,
  so a build that still compiles on 1.0 cannot be found by watching warnings:
  the only source of truth is the compiler error or a search of the call sites
  (`rg 'jiff::Zoned|\.to_zoned\(' package/git-policy`).
- **Blaming the other 1.0 changes.**
  The zone-fallback behaviour and the `jiff-core` dependency are the same before and after the bump,
  as "Two further 1.0 changes that look like this one and are not" shows.

## Upstream filing artifact, and the decision not to file

Nothing was filed,
and nothing here is marked fileable.
Two upstreams are involved and both resolve to "nothing to file".

### `.out-of-scope/` first

Read before any drafting:
`.out-of-scope/` holds `cargo-workspace.md`,
`bun-install.md`,
`claude-code-upstream-bugs.md`,
`codex-harness.md`,
`jsr.md`,
`lightningcss.md`,
`low-impact-typescript-formatting.md`,
`module-es-monolith.md`,
`pi-gpt55-long-context.md`,
`terminal-title-fork-parity-tests.md` and `typescript-project-references.md`.
`rg --files-with-matches --ignore-case 'jiff' .out-of-scope` names no file,
and the one page that mentions cargo (`cargo-workspace.md`) is about repository layout,
which is not this bug class.
No exemption applies.

### The duplicate search

Run 2026-11-29 with `gh`,
against `BurntSushi/jiff`:

- `gh search issues --repo BurntSushi/jiff 'ZonedDateTime rename' --limit 15` returned no hit.
- `gh search issues --repo BurntSushi/jiff '"cannot find" Zoned' --limit 15` returned no hit.
  No consumer reported a build broken by the rename,
  in open or closed state.
- `gh search issues --repo BurntSushi/jiff 'ZonedDateTime' --limit 20` returned ten issues,
  of which the relevant one is #374,
  "The name 'Zoned' feels inconsistent and overly vague",
  opened 2025-05-11 and closed 2026-11-15T21:23:10Z by the rename itself.
  The rest are bug reports about the new type's behaviour (#718,
  #720) or about the old name (#205,
  #211).
- `gh search prs` on the same repository found no open pull request
  (`gh pr list --repo BurntSushi/jiff --state open` printed nothing).

So the change is upstream's own documented decision,
not a defect:
there is no duplicate to join and no new report to write.

### Whether someone is already working on it

The code path is finished work,
not work in progress:
`gh api 'repos/BurntSushi/jiff/commits?path=crates/jiff/src/zoned.rs&per_page=5'`
lists the rename at `be2cd0a3f0` (2026-11-15),
then two unrelated bug fixes (`47dee239c0` on 2026-11-21,
`44362fda98` on 2026-11-29),
and no maintainer is mid-change on the type's name.

### The six constraints

1. **Is it really upstream's fault?**
   No.
   This is a breaking change taken deliberately in a major release,
   announced in the changelog as its most significant one,
   and completed with no compatibility alias.
   Behaviour,
   wording and architecture all match what the changelog says.
2. **Can upstream fix it?**
   There is nothing to fix.
   A deprecated alias would have been possible and was not taken;
   asking for one now,
   after a release,
   is a request to change a documented decision,
   not a defect report.
3. **Are they supporting this use case?**
   Yes.
   The changelog names the migration in plain words and the issue that decided it (#374) is public.
   Consumers are expected to rename.
4. **Would the repository welcome our contribution?**
   No,
   and this is the constraint that decides it.
   `AI_POLICY.md` at `1.0.3` forbids the way this session would contribute
   ([AI_POLICY.md#L20-L23](https://github.com/BurntSushi/jiff/blob/6251312ca1ccb078f53896e11847cd9a5decae93/AI_POLICY.md?plain=1#L20-L23)):

   ```md
   # jiff 1.0.3, AI_POLICY.md:20-23 (commit 6251312ca1ccb078f53896e11847cd9a5decae93)
   This project requires a human in the loop who understands the work produced
   by AI. **Autonomous agents are not allowed to be used for contributing to our
   projects**. Pull requests that appear in violation of this will be closed,
   perhaps without notice.
   ```

   The same page says comments believed to be written by AI "may be hidden without notice",
   and the same prohibition stands at `0.2.45` (`AI_POLICY.md:21` there).
   A report generated by this session and posted by the owner would be that
   agent-generated comment unless the owner rewrote it in their own words,
   which the page requires explicitly.
5. **Will they likely fix it?**
   Nothing to fix;
   the maintainer has closed the naming question in the direction taken.
6. **Has a minimal fix been prototyped?**
   Not applicable,
   and no patch is kept:
   the change this repository needed was in this repository
   (`dec59bb259`),
   not upstream.

For cargo,
the same walk ends sooner:
`error: failed to download ...` followed by the offline guard is cargo doing exactly what `--locked --offline` asks:
the two lines are literal formats in `src/workspace/package.rs:420` and `src/util/network/http.rs:71`.
Reporting it would be reporting the flag's own contract.
The part that hurt this repository is that a first-error scan took the download line as the cause,
and that is our tool's behaviour,
already recorded from another angle in
[cargo-loop-warnings-before-the-first-error.md](cargo-loop-warnings-before-the-first-error.md).

### Risk to the poster, and the decision

There is a real risk and it is not small:
`BurntSushi/jiff` states in writing that autonomous-agent contributions are not allowed and that
AI-written comments may be hidden,
so a report posted from this session's work would put the owner's account against a stated policy,
and the project's guidance on hiding such comments means the removal would be quiet.
Nothing in this record earns that risk:
there is no defect,
no reproduction upstream does not have,
and no workaround they lack.

**Filing is the owner's decision,
and this record files nothing.**
If the owner ever wants the rename's consumer-side cost raised,
constraint 4 fails today as written,
so the only route the policy leaves is a comment the owner writes themselves,
quoting any agent context in a block quote with their own commentary beside it.

Draft artifact:
nothing to add,
and no new-issue draft.
There is no defect to report,
and a draft kept "in case" would be a draft this policy forbids.

## A new archive after a daily update at 2026-12-13T06:23:36+00:00

Issues #6938 and #6939 reported another instance of the cache problem.
The Git wrapper and its fuzz package moved from `borsh 1.8.1` to `1.9.0`.
Resolving a version and validating a lock can leave the archive absent.
The offline check then stopped before compilation.
This is separate from the source change required by the `jiff` rename.

Codex reproduced the failure with an isolated Cargo home containing the registry index
and 333 of the 334 archives named by the two current locks.
The omitted file was `borsh-1.9.0.crate`.
`mise run //package/git-policy/cli.fuzz:lint:types` exited 101 at `cargo check --all-targets --locked --offline`.
Cargo printed `` error: failed to download `borsh v1.9.0` `` and explained that the request was offline.

The regression test in `48a6da3507` recorded no fetch.
The updater in `c9bce5b293` uses the group's committed paths and the check commands
to select the Rust packages with changed locks.
It calls the existing root task with the package directories as individual arguments.
An empty list skips the task because its default is to fetch every lock.
TypeScript checks start alongside the fetch.
A failure to start,
a nonzero exit or a timeout goes into the same notification as other check problems.
Rust checks still run with the available cache and the original pass deadline.
The check results still decide which issues to report.

### Check the downloaded archive

For this pair of packages the command was `mise run fetch:rust-dependencies`
with the directory arguments in this example.

```sh
# Repository root
mise run fetch:rust-dependencies -- package/git-policy/cli package/git-policy/cli.fuzz
```

Codex ran the built comparison with scripted update and reporting effects.
The download and the offline dependency probes used the real task and the checkout's manifests.
The input locks in the scripted update came from `a42c2ba8ac` and the checkout at `e06042ffa5`.
Both packages failed their offline probe before the fetch.
The built comparison fetched only `borsh v1.9.0`.
The TypeScript check started during the download and both Rust probes succeeded offline afterwards.
The archive matched the checksum in the lock and the locks retained their hashes.
A repeat through the source entry point with `CARGO_NET_OFFLINE=true` downloaded nothing.

The package checks for the updater passed with 74 named tests across the affected suites,
TypeScript and Oxlint.
This exercise did not commit a real update,
file an issue or compile both packages in that isolated home.
It leaves the scheduled run and owner review unverified.
The record is unapproved.

## What stays open

- The wrapper's own build was not re-run here.
  `package/git-policy/cli/target` in this round's worktree held 14 MiB and no build of the crate,
  and a cold build of it was not this record's task.
  Its three errors are the round's capture (issue 6712,
  the handover) and its green build after `dec59bb259` is issue 6712's closing comment,
  which reports `lint:clippy` at status 0 on `main` at `a2f7673144`,
  with `native:check` and `native:clippy` passing on the fix commit's tree.
  This record did not repeat either run.
- The rename's reach in this repository was checked only where the record needs it:
  two call sites in the wrapper,
  found by the compiler.
  A repository-wide search of Rust sources for `jiff::Zoned` or `.to_zoned(` was not made,
  and a package outside the wrapper that used jiff would have failed its own check in the same update.
- Whether the same update moved any other crate across a major version in a way that compiles
  but misbehaves is not established here.
  Issue 6712's list of moved crates is the place to start,
  and `gix-fs`,
  `gix-lock` and `gix-tempfile` each crossed a major version there.
- The daily update's first-error scan still reports the first line a tool prints,
  which for a `--offline` check is the download line.
  Whether it should prefer a compiler error when one exists later in the output
  is a decision about this repository's tooling,
  not about cargo or jiff.
