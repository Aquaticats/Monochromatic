# Git for Windows 2.55.0.windows.5 fails a Depot harness checkout at a long fixture path

Status:
unapproved and non-final.
The section "The runs after the first recovery and the test that holds it" was added on 2026-12-16 by the round
that added the Windows checkout test;
no owner acceptance is cited for that section.

## Symptom

Depot Windows desktop jobs `117578793896` and `117578794032`
in [run `39094767696`](https://github.com/Aquaticats/Monochromatic/actions/runs/39094767696)
stop in `Checkout frozen trial provenance harness`.
Git for Windows `2.55.0.windows.5` emits `Filename too long`
for deeply nested Git-policy fixture objects and exits with code `1`.
The affected jobs do not execute the desktop consumers.
The unchanged GitHub ARM row checks out the same harness revision successfully.

The complete original logs and artifact digest checks are retained in the private
`depot-native-followup-artifacts/desktop.windows/collection.json` receipt.
The original source case remains unchanged.

## Root cause and verification boundary

The immediate failing operation is Git's working-tree checkout.
The [Git for Windows documentation][long-paths] states that long-path support is disabled by default
and that `core.longpaths=true` enables support in C-based Git commands.
The prior run did not probe its effective configuration,
so an unset or false setting on those particular runners is not yet a measured fact.
Do not generalize this checkout failure to Windows build or test compatibility.

The measured checkout paths (removed file `depot-native-checkout-paths-2026-10-18.evidence.json`)
explain why the rows differed without assuming different Git configuration:
the same fixture path occupies 260 characters under Depot's long harness directory,
247 under the GitHub ARM workspace,
and 243 under Depot's shorter native harness directory.
The longer Depot checkout fails;
the other original checkouts succeed.

The read-only source clone is Git for Windows release `v2.55.0.windows.5`,
commit `32c4f7689275d233577576630e1ac5b7eb354eb0`.
In `compat/mingw.h:211`,
the long-path wrapper passes the effective configuration to path conversion:

```c
/* git-for-windows/git v2.55.0.windows.5, compat/mingw.h:211 */
static inline int xutftowcs_long_path(wchar_t *wcs, const char *utf)
{
    return xutftowcs_path_ex(wcs, utf, MAX_LONG_PATH, -1, MAX_PATH,
                           are_long_paths_enabled());
}
```

In `compat/mingw.c:4252`,
the long-path handler rejects a path requiring expansion when expansion is disabled:

```c
/* git-for-windows/git v2.55.0.windows.5, compat/mingw.c:4252 */
if (!expand || result >= MAX_LONG_PATH - 6) {
    errno = ENAMETOOLONG;
    return -1;
}
```

This source trace supports the documented opt-in and the measured checkout recovery.
It does not reconstruct the unprobed effective configuration of the first failed runner instances.

## Verified recovery

The recovery harness starts with a Node command before either checkout.
It queries the effective `core.longpaths` value and origin,
enables the option in the disposable runner's user configuration,
and verifies that the effective value is `true`.
The [Git configuration documentation][git-config] defines the user configuration scope used by `--global`.

The executed configuration change,
inside the disposable Windows runner,
is:

```sh
# Executed by the recovery bootstrap on a disposable CI runner.
git config --global core.longpaths true
```

Its tradeoff is a user-scoped setting for subsequent Git operations on that runner.
It neither changes other tools' path support nor modifies a human workstation's configuration.

Harness revision `20b7e331ad5a4e29bd493aba1829fff5f07d27a8`
preserves every existing consumer step value and every matrix row.
The recovery adds only the bootstrap and changes the workflow name.
Its historical source-case manifest hashes are unchanged.
The first failed allocations remain part of the evaluation cost.

The real recovery is complete in
[run `39095647113`](https://github.com/Aquaticats/Monochromatic/actions/runs/39095647113).
All matrix rows record an unset effective `core.longpaths` value before the bootstrap
and `true` afterward.
Both Depot desktop checkouts then succeed at the same 260-character fixture path.
Their original nextest consumers each pass 1432 executed cases,
with one additional summary skip.
The native binary,
PE inspection,
Bash runtime and launch checks succeed.
The original PowerShell file assertion remains failed;
the independent merged-stream and uncaptured-console probes verify the actual version.
The consumer evidence (removed file `depot-native-consumers-and-variation-2026-10-18.evidence.json`)
keeps those outcomes separate.

The unchanged full checkout and original consumers establish recovery beyond configuration readback.
The declared `depot-windows-2025-4` label is retained.
The original full checkout is retained as the positive control for the reported path failure.

## What does not work

The unchanged long harness checkout failed before any consumer ran.
Shorter successful checkouts alone did not verify recovery at the failing path length.
The recovery therefore retained the original long checkout and original consumers.
Attributing the difference to a Depot-specific Git default was rejected:
all recovery rows,
including GitHub ARM,
reported the setting unset before bootstrap.

## The runs after the first recovery and the test that holds it

Three later Windows checkouts failed the same way,
and each time the step was added to the job that had failed and to no other job:

- Run [47217363381][run-47217363381] (the music player dry run) failed at checkout before adding the step;
commit `5966bda7f6d33f4ccf2018ccc1e85c590383b527` added
`git config --global core.longpaths true` before the checkout of `build-desktop`,
`build-desktop-musl` and `test-windows` in `.github/workflows/music-player-release.yml`.
- Run [49328322648][run-49328322648] (the linter release)
failed both Windows `ml-build-binary` checkouts in `.github/workflows/cargo-publish.yml`;
commit `60faf645e58bc9fb569f758947079fad566d9901` added the step before that job's checkout,
and [the linter checkout record](monochromatic-lint-windows-checkout.md) holds the symptom and recovery.
- Run [49969467725][run-49969467725] (the `forbidden-strings` 0.7.0 release)
failed both Windows `build-binary` checkouts in `.github/workflows/cargo-publish.yml`,
so its GitHub release lacked the Windows archives;
commit `b71f2a2d537f90e1fc9bc7c1e1e7eae20d4c987f` added the step before `build-binary`'s checkout
and before the checkouts of `semantic-bridge-windows` and `fs-id-windows` in `.github/workflows/push-checks.yml`.

The step every Windows job that checks the repository out needs before its checkout is:

```yaml
# .github/workflows/<workflow>.yml, in a job that runs on a Windows runner
- name: Let Git write long paths
  run: git config --global core.longpaths true
```

In a matrix job whose legs include other operating systems,
the step also carries `if: runner.os == 'Windows'`.
The global setting persists for the rest of the disposable runner's Git work.

`package/monorepo-task/core-exec/src/windows-checkout-long-paths-workflows.unit.test.ts` now holds the
rule for every workflow file under `.github/workflows/`.
It finds every job whose `runs-on` names a Windows runner or whose matrix has a Windows leg,
including the matrices the music-player release plan publishes through the built platform table,
and for each job that checks the repository out it requires a step whose command runs
`git config --global core.longpaths true` before the first checkout.
Its failure message names the workflow file,
the job and the step to add.
No job of any workflow lacked the step when the test first passed,
so that round changed no workflow.

[run-47217363381]: https://github.com/Aquaticats/Monochromatic/actions/runs/47217363381
[run-49328322648]: https://github.com/Aquaticats/Monochromatic/actions/runs/49328322648
[run-49969467725]: https://github.com/Aquaticats/Monochromatic/actions/runs/49969467725

## Upstream filing decision

Git's documented opt-in is not evidence of an upstream Git defect.
The documentation also limits its claim to supported Git operations;
other tools still need their own real consumer verification.
No Windows registry or account setting is changed.
The supported configuration and real consumers pass the checkout recovery boundary.
No upstream Git defect is established by this evidence.

- Upstream fault is unestablished:
  the supported configuration recovers the real checkout and consumers.
- A configuration opt-in already exists;
  no additional causal source fix is identified.
- Long paths are supported within the documented operations after opt-in.
- Contribution acceptance was not assessed because no filing is proposed.
- Maintainer intent to change the documented default was not established.
- The consumer configuration patch was verified;
  no upstream patch is required for this recovery.

The `.out-of-scope/` catalog has no Git for Windows exemption.
The tracker search `repo:git-for-windows/git "Filename too long" "core.longpaths"`
returned [issue 3318][different-issue],
whose `git status --ignored` performance regression is a different operation and failure boundary.
There is nothing to add to that thread from this checkout recovery.
No upstream message was sent.

[long-paths]: https://gitforwindows.org/git-cannot-create-a-file-or-directory-with-a-long-path
[git-config]: https://git-scm.com/docs/git-config
[different-issue]: https://github.com/git-for-windows/git/issues/3318
