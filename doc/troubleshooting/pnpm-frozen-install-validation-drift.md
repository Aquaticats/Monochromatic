# pnpm 12.14.0 `pnpm install --frozen-lockfile` rejects a lockfile whose recorded state is not committed (`ERR_PNPM_PACKAGE_MANAGER_NO_IMPORTER`, `ERR_PNPM_LOCKFILE_CONFIG_MISMATCH`)

## Symptom

A CI install (`mise exec node pnpm -- pnpm install --frozen-lockfile`,
the pack step of
`.github/workflows/npm-release.yml` and `.github/workflows/npm-publish.yml`) stops before installing anything
with one of two diagnostics.

Variant 1,
a workspace manifest changed without its lockfile regen (`ERR_PNPM_PACKAGE_MANAGER_NO_IMPORTER`):

```text
// ~/temp/agent/repro-noimporter.txt
  × installing dependencies
  ╰─▶ Cannot install with "frozen-lockfile" because pnpm-lock.yaml has no
      `importers["package/dsh-plugin/neuralwatt"]` entry. Regenerate the
      lockfile with `pnpm install --lockfile-only`.
```

Variant 2,
a lockfile regen committed while the config it encoded stayed uncommitted
(`ERR_PNPM_LOCKFILE_CONFIG_MISMATCH`):

```text
// ~/temp/agent/repro-checksum.txt
  × installing dependencies
  ╰─▶ Cannot proceed with the frozen installation. The current
      "packageExtensionsChecksum" configuration doesn't match the value found
      in the lockfile
  help: Update your lockfile using "pnpm install --no-frozen-lockfile"
```

Surface patterns that trigger them:

- Committing an added,
  removed,
  or renamed workspace package,
  or changed package dependencies,
  without `pnpm install --lockfile-only`:
  variant 1,
  naming the missing importer id.
- Committing `pnpm-lock.yaml` after a regen that ran while `pnpm-workspace.yaml` (or the root `package.json`)
  held uncommitted `packageExtensions` edits:
  variant 2.
- Both were observed 2026-10-22 in this repository's release workflows on runs 39747926280,
  39748789348,
  39749506245 (variant 1 then variant 2,
  sequentially).

## Root cause

`--frozen-lockfile` validates the lockfile against the manifests and config in the checkout and refuses to
install on any drift;
pnpm's own docs state the rule
("In a CI environment,
installation fails if a lockfile is present but needs an update",
<https://pnpm.io/cli/install#--frozen-lockfile>).
The two diagnostics are two validators on that path.

### Step 1: each workspace project's manifest must have an importer entry

`check_lockfile_freshness` walks the workspace projects and calls `check_importer_satisfies`
(pnpm/pnpm `pnpm/crates/package-manager/src/install/lockfile_freshness/manifest.rs:52-59`,
source read at commit `f0982d4f11`,
Rust rewrite tree):

```rust
// pnpm/crates/package-manager/src/install/lockfile_freshness/manifest.rs:52-59
pub(crate) fn check_importer_satisfies(
    check: &ImporterSatisfactionCheck<'_>,
) -> Result<Vec<(String, String)>, FreshnessCheckError> {
    let importer = check.lockfile.importers
        .get(check.importer_id)
        .ok_or_else(|| FreshnessCheckError::NoImporter {
            importer_id: check.importer_id.to_string(),
        })?;
```

The error is built at `pnpm/crates/package-manager/src/install/errors.rs:345-351`:

```rust
// pnpm/crates/package-manager/src/install/errors.rs:345-351
#[display(
    r#"Cannot install with "frozen-lockfile" because pnpm-lock.yaml has no `importers["{importer_id}"]` entry. Regenerate the lockfile with `pnpm install --lockfile-only`."#
)]
#[diagnostic(code(ERR_PNPM_PACKAGE_MANAGER_NO_IMPORTER))]
NoImporter { importer_id: String },
```

### Step 2: the recorded `packageExtensionsChecksum` must match the current config

The lockfile records a top-level `packageExtensionsChecksum` key (an earlier reading in this investigation
placed it under `settings:`;
that was wrong.
Evidence:
`pnpm11/lockfile/types/src/index.ts:19-27` puts it in `LockfileBase` beside `settings`,
and `pnpm11/lockfile/fs/src/sortLockfileKeys.ts:31-41` emits it top-level).

The value is a sha256 over the `packageExtensions` map:
`pnpm/crates/package-manager/src/install_with_fresh_lockfile/lockfile_build.rs:416-422` and
`pnpm/crates/graph-hasher/src/object_hasher.rs:39-49`:

```rust
// pnpm/crates/package-manager/src/install_with_fresh_lockfile/lockfile_build.rs:416-422
pub(crate) fn compute_package_extensions_checksum(config: &Config) -> Option<String> {
    let extensions = config.package_extensions
        .as_ref()
        .filter(|extensions| !extensions.is_empty())?;
    let value = serde_json::to_value(extensions).ok()?;
    pnpm_graph_hasher::hash_object_nullable_with_prefix(&value)
}
```

The frozen path recomputes that value from the checkout's config
(`pnpm/crates/package-manager/src/install/lockfile_freshness/settings.rs:124-125`) and compares it with the
recorded one (`pnpm/crates/lockfile/src/freshness.rs:424-428`):

```rust
// pnpm/crates/lockfile/src/freshness.rs:424-428
if lockfile.package_extensions_checksum.as_deref() != check.package_extensions_checksum {
    return Err(StalenessReason::PackageExtensionsChecksumChanged {
        lockfile: lockfile.package_extensions_checksum.clone(),
        config: check.package_extensions_checksum.map(str::to_string),
    });
}
```

Mismatch becomes the error at `pnpm/crates/package-manager/src/install/errors.rs:302-309`:

```rust
// pnpm/crates/package-manager/src/install/errors.rs:302-309
#[display(
    r#"Cannot proceed with the frozen installation. The current "{setting}" configuration doesn't match the value found in the lockfile"#
)]
#[diagnostic(
    code(ERR_PNPM_LOCKFILE_CONFIG_MISMATCH),
    help(r#"Update your lockfile using "pnpm install --no-frozen-lockfile""#)
)]
LockfileConfigMismatch { setting: &'static str },
```

The explicit `--frozen-lockfile` path runs these checks at
`pnpm/crates/package-manager/src/install/run/dispatch.rs:333`;
without the flag the same drift falls through to a fresh resolve (`dispatch.rs:404-410`),
which is why only CI-style runs see these errors.

### Why the two variants surface one after the other

Both validators run over the same drift pair (manifests plus config versus what the lockfile recorded).
When a regen and the state it encodes land in separate commits,
or only one of them lands,
each validator reports its own half:
first the missing importer,
then the checksum.
Fixing one half alone reproduces the other error on the next run (verified:
run 39749506245 failed with variant 2 right after variant 1 was fixed by commit `774d1dbd67`).

pnpm 11 (TypeScript tree in the same source checkout) keeps the checksum comparison
(`pnpm11/lockfile/settings-checker/src/getOutdatedLockfileSetting.ts:85-86`,
`pnpm11/installing/deps-installer/src/install/frozenInstallErrors.ts:3-9`) but reports a missing importer as
`ERR_PNPM_OUTDATED_LOCKFILE` with `Failure reason: no importer`
(`pnpm11/lockfile/verification/src/satisfiesPackageManifest.ts:39`,
`pnpm11/installing/deps-installer/src/install/verifyFrozenLockfile.ts:85-101`).

## The workspace catalog variant, 2026-11-23

The same message names `"catalogs"` when the default catalog in `pnpm-workspace.yaml` moved
and the lockfile kept the values it recorded before the move.
pnpm records,
per catalog entry,
both the specifier it saw and the version it resolved,
so a raised `>=` floor is drift even when the resolution is unchanged.
Three spots in the lockfile carry it:
`catalogs.default` per entry,
the `overrides` value of an entry referenced as `catalog:` there,
and each importer's recorded specifier for such an entry.

Observed on `aead90ed51`
(2026-11-23T05:41:01-05:00,
`chore(*): daily update of the pnpm lock and the pnpm and Slint catalog floors`):
24 catalog entries were raised and the lockfile kept the floors from before the raise,
plus the two derived lines in section `The workspace catalog variant, 2026-11-23`,
26 specifier lines in all,
with no version moved.
What that commit had in common with the 2026-10-22 incidents is the shape,
not the tool:
the catalog half landed without the install that records it,
just as the lockfile regen then landed without the config it encoded.

Verified 2026-11-23T20:30:00-05:00:

- A clean copy of `main` in a rootless podman container stops at
  `pnpm install --frozen-lockfile` with the quoted message.
- `pnpm install` (12.21.0 and 12.22.0,
  plain and `--lockfile-only`,
  `--offline`) rewrites those 26 lines from `pnpm-workspace.yaml`,
  and the frozen install then passes on the same tree.
- `pnpm install --frozen-lockfile --lockfile-only` refuses the stale pair in 0.13 s on a warm store,
  against 0.27 s for the full frozen install,
  and neither touches `node_modules` before the refusal.

The daily update's tail
(`package/monorepo-task/core-exec/src/daily-update-plan.ts`) now ends its pnpm half with the frozen install,
so a run that leaves the lockfile out of step with the catalog fails that hard step and lands nothing.
Its whole-path fixture's stand-in `pnpm`
(`daily-update-whole-path-scripts-fixture.ts`)
records the catalog on a plain install and refuses the frozen one when the pair differs;
the control test `lands no dependency lock when the install left the pnpm lock out of step with the catalog`
passes no run without the new command.

The wrapper meets the same error when it relinks a worktree
(`pnpm --dir <worktree> install --offline --frozen-lockfile`,
issue 6339):
the relink is a frozen install,
so a checkout whose lockfile and catalog disagree refuses it.
On 2026-11-23 the worktree at `fix/mise-daily-update-leaves-the-pnpm-lock-out-of-step-with-the-catalog`
printed exactly that,
with `package state ... was not relinked` and the same quoted message,
before the lockfile was regenerated.

## A merged package without its importer, 2026-11-30

Written 2026-11-30T06:39:53-05:00.
The first variant again,
from a branch a Pi round wrote.
The merge `2d88ede193` (2026-11-30T06:27:07-05:00) carried commit `2fc8771956`,
which added the workspace package `package/pi-plugin/refresh-before-load` and no change of `pnpm-lock.yaml`.
The release dry runs of `pnpm-shadow` and `search-shadow`,
dispatched at 06:32 and 06:33,
were the first workflows to install after it,
and both stopped in the step "Install Node,
pnpm and the workspace dependencies":

```text
Error: ERR_PNPM_PACKAGE_MANAGER_NO_IMPORTER
  × installing dependencies
  ╰─▶ Cannot install with "frozen-lockfile" because pnpm-lock.yaml has no `importers["package/pi-plugin/refresh-before-load"]` entry.
```

The release of `mpm-shadow` dispatched at 05:59 the same morning had installed without it,
which bounds the cause to the merges between the two.
`mise exec -- pnpm install --lockfile-only` in the main checkout (pnpm 12.23.0) added that one importer block and nothing else,
committed as `67603bd2a5`.

Nothing had checked the branch:
no workflow runs on a round's branch,
the round's own checks do not install with a frozen lock,
and the merge read reports and diffs.
Two checks were added that day:
the rules every Pi brief carries tell a round that adds a package or changes a manifest's dependencies to regenerate and commit the lock
(`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`,
"Committing"),
and the session that merges rounds refuses a branch whose added manifest has no importer in the branch's own lock.
Neither is a guard in code;
a check that fails a merge by itself is not built.

## An install ahead of the lock after a failed daily update, 2026-11-30

Written 2026-11-30T08:38:49-05:00 by the session that met it;
unapproved and non-final.

The main checkout's installed dependencies named newer versions than its `pnpm-lock.yaml`
from 01:56 until 08:37 (-05:00) on 2026-11-30.
`node_modules/.pnpm/lock.yaml`,
which pnpm writes from the lock it installed,
carried that day's 01:56 as its time,
and differed from `pnpm-lock.yaml` in three families:
`@luma.gl/engine` 10.0.0 against 9.4.2,
`sharp` 0.35.6 against 0.35.5,
and `jsonc-eslint-parser` 3.3.2 against 3.3.1.

The cause is in the journal of `toolchain-daily-update.service`:
the daily update's `pnpm update --recursive --no-save` installed what it resolved,
then failed,
and at 02:48:35 the update said `"update the pnpm lock" failed and its files were put back`.
The files it puts back are the tracked ones.
The install stayed.

What it broke:
since the merge `8a5b19f582` the Pi driver's refresh of the built Pi plugins compares the two lock files
(`installDiffersFromTheLock` in `package/pi-shared/subagent-driver/src/reading-the-main-checkout-before-a-refresh.ts`)
and builds nothing while they differ,
saying so in one line:
`the dependencies installed in <checkout>/node_modules were not installed from <checkout>/pnpm-lock.yaml`.
So no merged plugin change reached a new run,
among them the change that moves a request on from a pool member's server error.

The repair is the one the line names:
`mise run prepare:pnpm:install` in the main checkout.
It took three seconds,
moved the three families back,
left `pnpm-lock.yaml` and every tracked file unchanged,
and `cmp` then found the two lock files equal.
Nine rounds were running before and after it,
and no unit of a round failed.
Pi's own package (`@earendil-works/pi-coding-agent`) and the driver's nine dependencies were not among the lines that differed,
checked before the install with a count of each name in the lock as the positive control.

Amended 2026-12-07T16:46:24-05:00 by the round that made the change;
still unapproved and non-final,
because only the owner closes what the issue asked for.

A step of the daily update that fails after one of its commands laid the dependency tree down
now installs again from the lock it has just put back,
before the night reports,
so a failed night no longer leaves the main checkout ahead of its `pnpm-lock.yaml` with no run of its own to mend it,
unless that install fails too,
which the night then says,
or the group throws,
which this paragraph comes to.
The branch that carries the change and the controls that hold it is
`fix/monorepo-task-core-exec-a-failed-pnpm-step-installs-from-the-lock-it-put-back`.

What holds it:
the plan declares which of its commands lay the tree down
(`installsDependencies` in `package/monorepo-task/core-exec/src/daily-update-plan-shapes.ts`),
the group's steps remember that one of them ran,
and the install that follows a restore is `mise exec -- pnpm install` over the files as they now stand,
the command the 08:37 repair above ran by hand.
Five controls stand in that file,
and each is red on `main`'s source by name before the change:
three in the two lock files,
where the pnpm update fails after installing,
where the tail fails at its own install,
and where the tail fails at the frozen install,
and two for a re-install that fails,
one where it laid the tree down before it failed,
so the two lock files are in step and the night still says the tree is not known to be,
and one where it refused before laying anything down,
so the two differ and the night says the same.
The first of the three also holds the sentence a repaired night's notification carries,
so a reader of the notification learns the tree is in step without opening the journal.
Two more keep the plan's shape,
and both are red on `main`'s source:
the declaration that a command laying the tree down says so,
and the install's own words and time bound.
Three guards stand beside them:
a night whose every step goes through runs exactly the commands it ran before the change,
and a night that first fails in a group that installs none pays no install,
which is every toolchain night,
both of them green on `main`'s source,
and a dependency night whose failed step laid nothing down pays one install and no other,
which expects the repair and so cannot pass on `main`;
that one is red there.
The rules this paragraph rests on were read on both trees,
by running this branch's test file against `main`'s source as well as against the branch's.

The path where a group throws is not covered:
`daily-update-run.ts:300-330` runs the same restore,
and no install follows it,
so a throw after an install still leaves the state this section records.
Covering it would mean the same install between that restore and the failure it reports,
and no run has met that state yet.
The other way the issue names is not built either:
`mise run deps:update` is still `pnpm update --recursive --no-save`
(`package/deps-update/cli/src/update.ts:51-55`),
and the Pi driver's `installDiffersFromTheLock` is unchanged.
One night reads differently on the branch,
and the peer hold's control records it
(`package/monorepo-task/core-exec/src/daily-update-peer-hold.unit.test.ts`):
a night whose pnpm update meets a conflict naming no family the lock can put back
used to fail whole at the tail's own install,
because the tree the failed resolution left installed still held the version that resolution failed on;
now the failed step installs again from the lock it put back,
the tail's install reuses the version that lock names,
and the group lands what the tail proves,
still telling the owner that the family could not be held.
That is a change of outcome on a failing night and not only a repair of the install,
so it is the owner's to confirm or veto.
The machine the failure left the state on is not mended by this:
its next install is still the one `mise run prepare:pnpm:install` makes.

## Verification

Version under test:
pnpm 12.14.0 (`mise exec node pnpm -- pnpm --version`,
the `mise.toml` pin in this repository).
Source read from `pnpm/pnpm` commit `f0982d4f11`
(`gh repo clone pnpm/pnpm "${HOME}/temp/agent/pnpm-src-20261022" -- --depth 1`),
whose Rust rewrite tree reports 12.15.0 and whose `pnpm11/` TypeScript tree reports 11.28.7.
The clone was read-only scratch;
nothing in it was modified.

Harness:
two throwaway worktrees of this repository,
one per drift half.
Both reproduce as written.

```sh
// variant 1: manifest committed without its lockfile importer
git worktree add "${HOME}/temp/agent/repro-noimporter" c05a869682
cd -- "${HOME}/temp/agent/repro-noimporter" && mise exec node pnpm -- pnpm install --frozen-lockfile
```

```sh
// variant 2: lockfile regen committed, the packageExtensions it encoded not
git worktree add "${HOME}/temp/agent/repro-checksum" 774d1dbd67
cd -- "${HOME}/temp/agent/repro-checksum" && mise exec node pnpm -- pnpm install --frozen-lockfile
```

Catalog,
fails:

- `c05a869682` (workspace package `package/dsh-plugin/neuralwatt` committed,
  `pnpm-lock.yaml` without its `importers` entry):
  variant 1,
  importer id quoted in section `Verification`.
- `774d1dbd67` (lockfile regen committed;
  the `packageExtensions` entry it hashed left uncommitted):
  variant 2,
  `packageExtensionsChecksum` quoted in section `Verification`.

Catalog,
passes cleanly:

- `451c369859` (regen and its config committed together):
  `mise exec node pnpm -- pnpm install --frozen-lockfile` exits 0 (`Done in 622ms using pnpm v12.14.0`,
  recorded in `~/temp/agent/pnpm-frozen-check.txt`).
- `774d1dbd67` with the uncommitted `packageExtensions` present in the working tree (the state where the regen
  was produced):
  passes locally and fails on a clean checkout,
  showing the drift is about what is committed.

## Verified workarounds

### Commit the regen and the state it encodes together

```sh
// the repair that unblocked release 0.4.5 (commits 774d1dbd67 + 451c369859)
git add pnpm-workspace.yaml pnpm-lock.yaml
git commit -m "chore(*): ..."
```

Verified:
the frozen install then exits 0 locally and the CI pack job of run 39749801676 succeeds.
Tradeoffs:
none for semantics;
the committer must know which uncommitted manifest or config the regen encoded.
When concurrent work owns one half,
committing it on its behalf splits provenance across authors.

### Regenerate against exactly the committed state

```sh
// clean-tree regen, e.g. in a throwaway worktree at HEAD
git worktree add "${HOME}/temp/agent/regen" HEAD
cd -- "${HOME}/temp/agent/regen" && mise exec node pnpm -- pnpm install --lockfile-only
```

Verified:
the produced `pnpm-lock.yaml` passes the frozen install on a clean checkout of the same commit.
Tradeoffs:
it drops the influence of any uncommitted local config,
so it must be re-run and recommitted when
that config lands later.

### Let CI update the lockfile (`pnpm install --no-frozen-lockfile`, the error's own hint)

Verified mechanically:
the install proceeds and rewrites `pnpm-lock.yaml` in the runner's workspace.
Tradeoffs:
the rewrite is discarded with the runner,
CI stops detecting drift,
and the repository can stay inconsistent indefinitely;
not suitable as a standing release-pipeline setting.

## What does not work

- Hand-editing `pnpm-lock.yaml` fields (importer entries,
  the checksum):
  the checksum is a sha256 over the parsed config,
  so hand-written values only accidentally match.
  The repository rule `LFW` in `AGENTS.md`
  (never hand-edit lockfiles;
  regenerate via the owning package manager) covers this.
- Fixing only one half of the drift pair:
  run 39749506245 still failed with variant 2 after the importer half was fixed.
- Re-running the failed workflow unchanged:
  same checkout,
  same diagnostics (runs 39747926280,
  39748789348).
- Regenerating locally while the config is still uncommitted,
  then committing only the lockfile:
  that is exactly the variant 2 trap,
  reproduced by `774d1dbd67`.

## Upstream filing artifact

### Upstream filing decision

1.  Is it really upstream's fault?
    No. Both validations enforce documented,
    intended behavior
    (pnpm.io `--frozen-lockfile` docs:
    "fails to install if the lockfile is out of sync with the manifest").
    The incidents came from this repository committing a drift pair in halves.
    Behavior,
    not wording.
2.  Can upstream fix it?
    Not applicable;
    there is nothing broken to fix.
    The guards do exactly what their messages say.
3.  Are they supporting this use case?
    Yes.
    Frozen CI installs of a committed lockfile are the documented CI mode,
    and both remedies the diagnostics name (`--lockfile-only`,
    `--no-frozen-lockfile`) are documented options.
4.  Would the repo welcome our contribution?
    Policy check run:
    `CONTRIBUTING.md` exists at pnpm/pnpm,
    issues are enabled (184 open),
    and no ban on external or assisted filings was found in the searched surfaces.
    Not applicable anyway,
    since nothing is being filed.
5.  Will they likely fix it?
    Not applicable;
    no request to make.
    No won't-fix signal is needed for behavior we are not asking to change.
6.  Have we prototyped a minimal fix?
    No,
    and none is required:
    constraint 1 fails,
    so the auto-prototype trigger (constraints 1-5 holding) does not fire.

### Duplicate search

- `ERR_PNPM_LOCKFILE_CONFIG_MISMATCH` in pnpm/pnpm:
  no hits.
- `packageExtensionsChecksum` in pnpm/pnpm:
  five closed issues,
  none about the frozen-install mismatch
  (they cover `verifyDepsBeforeRun` rewrites,
  `pnprServer` ignoring extensions,
  lockfile merging,
  pnpmfile dep removal,
  and settings-change resolution).
- `ERR_PNPM_PACKAGE_MANAGER_NO_IMPORTER` across GitHub:
  the closest is pnpm/pnpm#15875,
  "`--frozen-lockfile` fails after adding a workspace package with no dependencies" (closed).
  That is a different trigger (a regenerated lockfile still lacking a dependency-less package's importer).
  Here regeneration recorded the importer correctly;
  the error only appeared because the regen was not committed.

### Filing artifact

Nothing to add upstream:
no new issue,
no comment on pnpm/pnpm#15875.
Default policy (do not file) holds.

Out-of-scope check:
`.out-of-scope/` holds no exemption for pnpm lockfile or install behavior;
`.out-of-scope/bun-install.md` exempts Bun install bugs only,
on the grounds that this workspace installs with pnpm,
which is the tool in scope here.
