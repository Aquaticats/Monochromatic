# `mpm-shadow` 0.2.0 exits 2 on `tools.mpm-shadow.options.tagPrefix is not a known field` in an existing checkout

Note 2026-12-16T23:25:58-05:00:
`package/monorepo-task/core-exec/src/mpm-shadow.ts` is now `package/monorepo-task/core-exec/src/chromapm.ts`,
moved 2026-12-14 in `f6f0e0ef8b`.

Note 2026-12-15T18:59:01-05:00:
this record keeps the toolchain names of its time.
`toolchain.plan.jsonc` and `toolchain.lock.json` are now `chromapm.plan.jsonc`
and `chromapm.lock.json`.
The `toolchain:<word>` tasks of `mise.toml` are now `chromapm:<word>`
(renamed 2026-12-14 in `f6f0e0ef8b`).

## Symptom

Observed 2026-10-31 in a disposable repository root that reproduces an existing checkout:
`toolchain.plan.jsonc` has the `mpm-shadow` entry with `options.tagPrefix`,
and both `mpm-shadow` on `PATH`
and `.cache/toolchain-bin/mpm-shadow` (a link to `~/.cargo/bin/mpm-shadow`) are the released 0.2.0.
Any command that reads the plan prints this and exits 2,
even after `toolchain.lock.json` names a newer `mpm-shadow`:

```text
mpm-shadow: <repository>/toolchain.plan.jsonc: tools.mpm-shadow.options.tagPrefix is not a known field; the known fields are rustComponents, rustTargets, cargoFeatures, asset, allowBuilds, androidPackages, postinstall, binAliases, bootstrap
```

The 0.2.0 binary reports itself with `mpm-shadow --version` as `mpm-shadow 0.2.0`.

## Cause

`tagPrefix` is a resolver option that the plan's `mpm-shadow` entry needs
(`"request": "github:Aquaticats/Monochromatic@latest"` floats over the repository's per-crate release tags,
and the prefix `monochromatic-mpm-shadow-v` selects the ones that belong to `mpm-shadow`).
The option was added after 0.2.0 was released (it lands with 0.2.1,
which was not released when this was written),
so 0.2.0 decodes the plan's options against a fixed list and refuses the field:

```rust
// package/mpm-shadow/cli/src/toolchain/model_decode_support.rs:81-89
pub(super) fn reject_unknown_keys(map: &Map<String, Value>, allowed: &[&str], path: &str) -> DecodeResult<()> {
    for key in map.keys() {
        if !allowed.contains(&key.as_str()) {
            return Err(format!("{path}.{key} is not a known field; the known fields are {}", allowed.join(", ")));
        }
    }
    return Ok(());
}
```

The `mpm-shadow` that runs matters because an existing checkout keeps its old copy:
`.cache/toolchain-bin/mpm-shadow` was linked by an `install` made before the lock moved,
and `.config/mise/conf.d/20-env.toml` puts `.cache/toolchain-bin` first on `PATH`,
so a task that runs `mpm-shadow` by name ran 0.2.0 no matter which version the lock named.

## Verification

In the disposable root,
with the 0.2.0 copy first on `PATH` and behind the link:

```sh
mpm-shadow --version
mpm-shadow install --lockfile-only --frozen-lockfile
```

printed `mpm-shadow 0.2.0`,
then the `tagPrefix` message of the Symptom section,
exit 2 (also through the link).

With the fix in place,
`mise run toolchain:lock:check` in the same root printed
`[toolchain] toolchain.lock.json names mpm-shadow 0.2.1 and no installed copy is at that version or above (<root>/.cache/toolchain-bin/mpm-shadow is mpm-shadow 0.2.0, older than the lock's 0.2.1, and never runs); fetching its archive for linux-x64`,
then `fetched and verified mpm-shadow 0.2.1 (SHA-256 ...)`,
then the 0.2.1 program's `toolchain lock is current: 64 tools, digest verified (...)`,
exit 0.
The fetched copy sat in `<data home>/monochromatic-dev/toolchain/mpm-shadow/0.2.1/` with a `current` link to `0.2.1`,
and the 0.2.1 `toolchain:list` that followed reported 63 of 64 tools drifted in the empty home,
so it counted the fetched `mpm-shadow` as installed.
A second run fetched nothing.
The stand-in for the release archive was served from a local address,
with its real SHA-256 in the lock.

## Fix

The root `toolchain:*` tasks of `mise.toml` no longer run `mpm-shadow` from `PATH`.
They run `package/monorepo-task/core-exec/src/mpm-shadow.ts`,
which follows the owner's rule "At least the lock's version":
it runs the newest installed copy of this repository's `mpm-shadow`
(`.cache/toolchain-bin/mpm-shadow` or a finished version folder of the toolchain root)
whose version is at or above the version `chromapm.lock.json` records,
with a note naming `mise run chromapm:update mpm-shadow` when that copy is newer than the lock,
and a copy older than the lock never runs.
Only when no copy is at or above the lock's version does it download the lock's archive for the platform,
check its SHA-256 against the lock,
and install it where `mpm-shadow install` puts an archive-route tool,
`<toolchain root>/mpm-shadow/<version>/` with the completion marker and the `current` link.
`mise run chromapm:install` is therefore the whole recovery on an existing checkout that has Node 24 or newer.
Without the task,
fetch the archive the lock names (see the README section "Clone and bootstrap")
and run that binary by its path for the first `install`;
that `install` rewrites `.cache/toolchain-bin/mpm-shadow` to the installed copy.

## What does not work

- Running `mpm-shadow` by name,
  or through `.cache/toolchain-bin`:
  both reach the stale 0.2.0.
- Editing `chromapm.plan.jsonc` to drop `tagPrefix`:
  the plan entry would then float to the newest release of any crate in the repository.
- `mpm-shadow update` with 0.2.0:
  it reads the plan first and exits 2 the same way.

## Upstream filing decision

No upstream filing:
the program is this repository's own,
and the behavior is its strict plan decoder working as designed.

## The same refusal for every later plan field, and the order a release must land in

Recorded 2026-12-03T07:50:00-05:00.
The cause is the decoder's fixed list,
so every field added to `options` after a release reproduces this refusal.
On that date the field was `options.cargoNoDefaultFeatures`
(`doc/troubleshooting/ssimulacra2-rs-default-video-feature-links-a-missing-vapoursynth-symbol.md`),
and the binary on this machine was `mpm-shadow 0.2.7-alpha.32`,
while `toolchain.lock.json` named `0.2.7-alpha.28`:

```text
mpm-shadow: <repository>/toolchain.plan.jsonc: tools.cargo:ssimulacra2_rs.options.cargoNoDefaultFeatures is not a known field; the known fields are rustComponents, rustTargets, cargoFeatures, asset, tagPrefix, allowBuilds, androidPackages, postinstall, binAliases, bootstrap
```

Exit 2,
from `mise run chromapm:outdated` and from every other `chromapm:*` task,
because each of them runs an `mpm-shadow` through `package/monorepo-task/core-exec/src/mpm-shadow.ts`,
and the rule "at least the lock's version" is satisfied by the installed `alpha.32`:
a copy newer than the lock is the one that runs,
and it is the copy that cannot read the field.

So a commit that adds a plan field which its own `mpm-shadow` decoder accepts is not enough.
The release carrying that decoder has to be published,
and the lock's `mpm-shadow` row has to name it,
before a checkout can run `mise run chromapm:install` or any other `chromapm:*` task.
Until then,
`mise run chromapm:install` fails in exactly the way this document's Symptom section describes.

The order that works:

1. Land the decoder change and publish `monochromatic-mpm-shadow` (`mise run //package/mpm-shadow/cli:release`).
2. Let the daily lock move pick the new version into `tools.mpm-shadow`,
   or move it with `mise run chromapm:update -- mpm-shadow`.
3. Only then land a plan row that sets the new field.

A single commit that holds both,
as the row for `ssimulacra2_rs` did on branch `feat/toolchain-cargo-rows-install-without-default-features`,
leaves every machine that runs the older `mpm-shadow` unable to read the plan until step 1 finishes.

How the row landed,
recorded 2026-12-04T08:21:00-05:00:
no session had bumped `monochromatic-mpm-shadow` since the decoder merged as `99faab99d3`,
and the crate publishes only when its version moves,
so a wait for "the next release" ended after 24 hours with none.
Step 1 was then run by hand:
`mise run //package/mpm-shadow/cli:release -- --dry-run 0.2.7-alpha.32 0.2.7-alpha.33 <note>` (run `47341056665`,
green),
then the same command without `--dry-run` (crate-release run `47341329399`,
cargo-publish run `47341533250`),
which published `monochromatic-mpm-shadow-v0.2.7-alpha.33`.
Step 2's daily route did not move the row:
the daily update's repository toolchain group has landed nothing since `25d45433e1` (2026-11-30),
because each night `toolchain:update` ends with "1 lookups failed;
toolchain.lock.json was not written".
`mise run toolchain:update -- mpm-shadow` looks up only the named row,
so it moved `0.2.7-alpha.28` to `0.2.7-alpha.33` and kept every other row.
Step 3 followed:
`mise run toolchain:update -- cargo:ssimulacra2_rs` added the row under `alpha.33`,
and `toolchain:install -- --lockfile-only --frozen-lockfile` reported 69 tools with the digest verified.
The merge `6c6bd232b8` carries both rows;
`mise run toolchain:install` on `main` then reported "1 installed,
68 unchanged,
0 failed",
`mpm --version` named `mpm-shadow 0.2.7-alpha.33`,
and `ssimulacra2_rs image <png> <same png>` scored `100.00000000`.
