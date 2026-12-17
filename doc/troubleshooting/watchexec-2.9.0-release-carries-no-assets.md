# watchexec `v2.9.0` publishes its GitHub release before its binaries,

Note 2026-12-16T23:25:58-05:00:
`package/mpm-shadow/cli/README.md` is now `package/chromapm/cli/README.md`,
moved 2026-12-14 in `a0f1e99ce6`.
`package/mpm-shadow/cli/src/toolchain/update_github/the_newest_older_release_with_assets.rs` is now `package/chromapm/cli/src/toolchain/update_github/the_newest_older_release_with_assets.rs`,
moved 2026-12-14 in `a0f1e99ce6`.

so a lookup for its Linux archives finds a release with no asset at all

Note 2026-12-15T18:59:01-05:00:
the plan and lock files this record names as `toolchain.plan.jsonc` and
`toolchain.lock.json` are now `chromapm.plan.jsonc` and `chromapm.lock.json`
(renamed 2026-12-14 in `f6f0e0ef8b`);
the verification and the quoted output keep the names of the run they record.

## Symptom

The toolchain nightly of 2026-12-10 held `watchexec` (issue 6935) and left it at `2.8.0`:

```text
held      watchexec  github.com/watchexec/watchexec v2.9.0 has no Linux asset (platforms looked for: linux-arm64, linux-arm64-musl, linux-x64, linux-x64-musl)
```

Re-read with a build of this repository's `mpm-shadow` on 2026-12-10
(`mpm-shadow outdated watchexec`):

```text
failed    watchexec  github.com/watchexec/watchexec v2.9.0 lists no release asset at all, so no platform can have one (platforms looked for: linux-arm64, linux-arm64-musl, linux-x64, linux-x64-musl)
```

Both sentences describe one state:
the release exists and carries no files.
`GET https://api.github.com/repos/watchexec/watchexec/releases/latest` answered tag `v2.9.0`,
name `CLI v2.9.0`,
`draft: false`,
`prerelease: false`,
`"assets": []`,
published 2026-12-09T10:25:06Z.
Of the hundred newest releases that list holds on 2026-12-10,
nineteen carry no asset and every other one carries from 2 to 132,
and the two newest of the nineteen are `v2.9.0` and `v2.6.0`
(the other seventeen are `lib-*` releases of 2021 and 2022).
The eight newest read:
`v2.9.0` 0,
`v2.8.0` 132,
`v2.7.4` 132,
`v2.7.3` 132,
`v2.7.2` 132,
`v2.7.1` 132,
`v2.7.0` 132,
`v2.6.1` 132.

## Root cause

watchexec splits one release into two steps,
and the second one did not run for this tag.

### The release is created by release-plz, with no files

`release-plz.toml` at the `v2.9.0` commit `65012d66ac4c` disables releases for the workspace
and enables one for the CLI crate alone
([`release-plz.toml#L1-L16`](https://github.com/watchexec/watchexec/blob/65012d66ac4caadb0c0ebce772d779709b474e14/release-plz.toml#L1-L16)):

```toml
[workspace]
git_release_enable = false
git_tag_enable = true

[[package]]
name = "watchexec-cli"
git_release_enable = true
git_release_name = "CLI v{{ version }}"
git_tag_name = "v{{ version }}"
```

So the library tags (`watchexec-v8.5.0` and its kind) carry no GitHub release at all:
no `watchexec-v*` tag appears among the hundred newest releases,
and the workspace sets `git_release_enable = false` for every package but the CLI.
`releases/latest` can therefore only answer a CLI release,
and the release-plz job creates that release as published,
with a name and a tag and no asset.

### The files are attached by a second workflow, after the release exists

`.github/workflows/release-cli.yml` builds every target and attaches the archives in its last job,
which needs every build entry
([`release-cli.yml#L255-L256`](https://github.com/watchexec/watchexec/blob/65012d66ac4caadb0c0ebce772d779709b474e14/.github/workflows/release-cli.yml#L255-L256)):

```yaml
  upload:
    needs: [build, info]

    name: Checksum and publish
```

and the only step that puts files into the release is `softprops/action-gh-release`
([`release-cli.yml#L294-L310`](https://github.com/watchexec/watchexec/blob/65012d66ac4caadb0c0ebce772d779709b474e14/.github/workflows/release-cli.yml#L294-L310)):

```yaml
      - uses: softprops/action-gh-release@8a0cd651e5b2365bd640854a3fa5dfc70e4875f3
        with:
          tag_name: v${{ needs.info.outputs.cli_version }}
          name: CLI v${{ needs.info.outputs.cli_version }}
```

The v2.9.0 run of that workflow is [run 48280899149](https://github.com/watchexec/watchexec/actions/runs/48280899149),
and its jobs,
read on 2026-12-10,
say why nothing was attached:

- two entries of the `build` matrix failed,
  `Binaries for linux-loongarch64-gnu` and `Binaries for illumos-x86-64`,
  both declared `experimental: true`,
  whose `continue-on-error` keeps a failure from failing the matrix,
- `Binaries for mac-x86-64`,
  declared `experimental: false`,
  was cancelled on 2026-12-10T06:22:26Z
  (`started_at` and `completed_at` one second apart) after waiting since 2026-12-09T10:25Z,
- `Checksum and publish` then ran on 2026-12-10T06:22:27Z with the conclusion `skipped`,
- the run's own conclusion is `cancelled`.

A `needs: [build, info]` job is skipped when any matrix entry of `build` ends cancelled or failed,
and the two experimental failures were tolerated,
so the cancelled macOS entry is the one that cost this release its files.

### The same shape resolved itself on a later release

`v2.6.0` (2026-08-22T07:31:19Z) also carries no asset,
and `v2.6.1` (2026-08-22T10:05:21Z,
two hours and 34 minutes later) carries 132.
So the state is transient by design,
and the fix a publisher normally applies is a re-run of the cancelled job or the next release.

## Verification

- `mpm-shadow` 0.2.7-alpha.43 (this worktree's `target/release/mpm-shadow`),
  2026-12-10,
  `mpm-shadow outdated watchexec` over this repository's own `toolchain.plan.jsonc` and `toolchain.lock.json`:
  the `failed` line quoted in "Symptom",
  ending `toolchain update: 1 lookups failed; toolchain.lock.json was not written`.
- `gh api repos/watchexec/watchexec/releases?per_page=100` on 2026-12-10:
  the asset count per release quoted in section `Verification`.
- `gh api repos/watchexec/watchexec/actions/runs/48280899149` and its `/jobs` on 2026-12-10:
  the conclusions quoted in section `Verification`.
- Releases whose lookup works:
  `v2.8.0`,
  whose 132 assets include `watchexec-2.8.0-x86_64-unknown-linux-gnu.tar.xz` and the three other Linux tarballs
  this repository's lock names for it.
- The one release of 2026 whose lookup fails:
  `v2.9.0`,
  with no asset to name.

## Verified workarounds

The consumer-side answer is one of these,
and the first is what the nightly already does.

### Let the nightly hold the tool

`mpm-shadow update` holds a tool whose lookup fails,
keeps the row the lock has for it,
moves every other tool,
and writes the lock (`package/mpm-shadow/cli/README.md`,
"A tool whose lookup fails is held").
The next night asks the same request again,
so the release's own upload or the next release ends the state with no local change.

Tradeoff:
`watchexec` stays at `2.8.0` until then,
and every night that still meets the empty release ends `3` and files the hold.

### Pin the plan entry to the release that carries files

This is no longer needed for an empty release:
the resolver falls back on its own (see section `Pin the plan entry to the release that carries files`).
It is still the way to put a version back after a fallback picked one a person does not want.

Write the tag into the entry beside a comment saying why,
as the `llama.cpp` entry does
(`chromapm.plan.jsonc`,
`"request": "github:ggml-org/llama.cpp@b9829"`):

```jsonc
// Pinned to 2.8.0: v2.9.0 was published with no asset (see
// doc/troubleshooting/watchexec-2.9.0-release-carries-no-assets.md), so `@latest` fails the whole entry.
// Unpin once a release carries its files.
"watchexec": {
  "request": "github:watchexec/watchexec@2.8.0",
  "route": "bin-sourced",
  "bins": ["watchexec"]
}
```

Tradeoff:
the row stops floating,
so every later `watchexec` version is a hand edit,
and a pinned request keeps every row the lock holds for it,
so the lock keeps whatever platform rows it already has.

### Look for the newest release that carries files

`mpm-shadow` does this itself since 2026-12-11,
when the owner chose it
(`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`,
"`mpm-shadow` asset-less latest GitHub releases (issue 6935)"):

- A `github:` request that names no version (`@latest`) whose newest release carries no asset at all
  is answered by the newest older release that is neither a draft nor a prerelease
  and that carries an asset for a platform `mpm-shadow` records,
  and one warning on standard error names every release the fallback walked past and the version it answered with.
  `package/mpm-shadow/cli/README.md`,
  "The `github:` resolver",
  holds the rule and the sentence.
- A request that names a version does not fall back:
  a pin that carries no asset still fails,
  so the tag a plan entry writes into its `request` is always the tag it installs.

The record of the state before that day,
kept because its tradeoff is the one the warning names:
a resolver could walk back from `releases/latest` to the newest release whose assets match the platforms,
and this repository decided against that,
because `package/mpm-shadow/cli/README.md`,
"A tool whose lookup fails is held",
said "Nothing is retried,
no older version that has every target is looked for,
and the next run tries the same version again by itself".
Changing that was an owner decision,
not a defect fix.

Tradeoff:
a tool whose publisher renames its assets now locks an older version,
so the warning names every release the fallback walked past together with the reason each gave:
a silent fallback would let the nightly stop saying that anything is wrong.

### When the list changes between requests on 2026-12-11T16:01:20-05:00

Codex reproduced the ordering error with release responses in `mpm-shadow`'s test network.
The controls in `update_resolve_tests.rs` and `update_github_prefix_tests.rs`
at `fa72c41365` all failed on the previous resolver.
For example a list starting with `v3.0.0` allowed that release to answer a fallback from an empty `v2.9.0`.
The resolver treated every other tag as an older candidate.
The live `watchexec` request demonstrated an empty release,
while the changing list was a test case.

In `package/mpm-shadow/cli/src/toolchain/update_github/the_newest_older_release_with_assets.rs`,
`newest_older_release_with_assets` now starts an unprefixed search after the selected tag.
An absent tag leaves the order unproved and fails the lookup.
A prefixed search compares each candidate with the version from the first read,
so a later upload cannot move the search past it.
The tests also cover a qualifying backport listed before the selected tag.

At `4777b81a4b` the suite reported 1612 passes and 9 skips.
The release binary's `outdated watchexec` warned about `v2.9.0`,
selected `v2.8.0` and left both the temporary plan and lock unchanged by SHA-256.
The repository's nightly update and the publisher's next upload are separate observations.
This is Codex's unapproved verification record.

## What does not work

- Reading `v2.9.0` as a library-only tag:
  `release-plz.toml` gives the workspace `git_release_enable = false`,
  so `watchexec-v8.5.0` and its kind have no GitHub release,
  and `releases/latest` can only return a CLI release.
  The resolver picked the right release family.
- Reading it as renamed assets:
  the lookup has no name to match against,
  because the release carries no asset (`"assets": []`,
  read 2026-12-10),
  and the naming `v2.8.0` uses is unchanged in the workflow of `v2.9.0`.
- Re-running the resolver on the same night:
  two runs of `mpm-shadow outdated watchexec` read the same release object,
  so the answer is the same until upstream changes.

## Upstream filing decision

Nothing to file.
The six constraints,
walked on 2026-12-10:

1. Is it really upstream's fault?
   Yes,
   as an unfinished release,
   not as a code defect:
   a non-experimental matrix entry was cancelled and the job that attaches files needs it.
2. Can upstream fix it?
   Yes,
   by re-running the cancelled job of run 48280899149 or by publishing the next release.
3. Are they supporting this use case?
   Yes:
   every earlier release attaches Linux tarballs by the same convention.
4. Would the repo welcome our contribution?
   Not applicable:
   there is no code change to contribute.
   `CONTRIBUTING.md` was not read,
   because nothing is being filed.
5. Will they likely fix it?
   Yes:
   `v2.6.0`'s empty release was followed by `v2.6.1` with files two hours later.
6. Have we prototyped a minimal fix?
   Not applicable:
   the defect is a cancelled CI job,
   and no source change fixes it.

`gh search issues --repo watchexec/watchexec 'release assets 2.9.0'` on 2026-12-10 returned nothing,
so nothing is even wrong in their tracker from their own point of view.
A person who wants the files sooner can write to that project;
this record says what to tell them and claims nothing from them.
