# Git for Windows 2.56.1.windows.2 rejected long paths during the linter release checkout

## Symptom on 2026-12-14T15:58:29+00:00

The [x64 checkout][x64] and [ARM64 checkout][arm] stopped before compiling `monochromatic-lint` 0.5.2-alpha.32.
Both jobs reported `Filename too long`.
Codex counted the same 32 distinct paths in each log.

- Git printed `error: unable to create file` for 22 files,
  including handover briefs and Git wrapper sources.
- Git printed `error: unable to create symlink` for ten links under the Git wrapper's `uses` directories.
- Git exited with code 1.
  The failure precedes the Rust build and gives no evidence about compiler compatibility.

[x64]: https://github.com/Aquaticats/Monochromatic/actions/runs/49328322648/job/151790825602
[arm]: https://github.com/Aquaticats/Monochromatic/actions/runs/49328322648/job/151790825536

## Root cause

In the release commit `d1e841dd71`,
the first step in `ml-build-binary` checked out the full repository.
The runner downloaded one commit of history and still had to create the entire tree.

```yaml
# .github/workflows/cargo-publish.yml at d1e841dd71, lines 2110 to 2114
steps:
- name: Checkout
  uses: actions/checkout@de0fac2e4500dabe0009e67214ff5f5447ce83dd
  with:
    fetch-depth: 1
```

The logs show the checkout action running `git.exe checkout --progress --force -B main refs/remotes/origin/main`.
The working directory was `D:\a\Monochromatic\Monochromatic`.
Codex added that prefix and one separator to each failing path.
The resulting absolute paths ranged from 260 to 282 characters.
The [Git for Windows source trace](depot-windows-long-path-checkout.md#root-cause-and-verification-boundary)
describes the opt-in for long paths and the limits of that evidence.

## Verified recovery

Codex used the Windows setup from `.github/workflows/music-player-release.yml:396-401`.
Commit `60faf645e5` added the following step before the linter's checkout.

```yaml
# .github/workflows/cargo-publish.yml at 60faf645e5, lines 2112 to 2114
- name: Let Git write long paths (Windows)
  if: runner.os == 'Windows'
  run: git config --global core.longpaths true
```

The setting applies to Git for the rest of that disposable Windows job.
Other programs can still impose their own limits.
The Linux and macOS jobs skip the setting.
No tracked files were renamed and the checkout kept the full tree.

The first publication run could no longer produce all the required archives.
Codex canceled its remaining jobs after starting the replacement.
The [replacement x64 job][fixed-x64] and [replacement ARM64 job][fixed-arm]
both passed the configuration step and the checkout and reached `Build binary`.
The Git tree of the linter package was identical in both runs.
Codex later canceled that retry before publication to fix formatting defects reproduced with the Linux artifact.
The [corrected build](https://github.com/Aquaticats/Monochromatic/actions/runs/49332461778)
kept the same Windows setup.
The [published build](https://github.com/Aquaticats/Monochromatic/actions/runs/49339621039) passed both Windows jobs.
Codex verified the archive digests,
the workflow attestations and the PE headers for x64 and ARM64.
The published x64 executable formatted the Markdown and MDX controls correctly under Wine 11.23.
This did not exercise either executable on a native Windows desktop.

[fixed-x64]: https://github.com/Aquaticats/Monochromatic/actions/runs/49329476812/job/151796014924
[fixed-arm]: https://github.com/Aquaticats/Monochromatic/actions/runs/49329476812/job/151796014894

## Verification

Run the following from the repository root to compare the recorded jobs.
The first command reads the original failed checkout.
The second shows the actions and conclusions on the retry.

```bash
# Read-only verification of the linter release jobs.
gh run view 49328322648 --job 151790825602 --log-failed
gh run view 49329476812 --json jobs --jq '.jobs[] | select(.name | contains("windows-msvc")) | .steps'
git diff --exit-code d1e841dd71 60faf645e5 -- package/linter/monochromatic-lint
```

Codex also checked the release registry,
the workflow contract and the wait command with their package tests.
The local workflow comparison removed the added Windows step in memory and compared the rest of the build job for equality.

## What does not work

The failed jobs already used a shallow fetch.
That does not shorten the path of any tracked file.
Repeating the original run would reuse the original workflow.
Since the bump was already on `main`,
Codex started the publication workflow from the corrected commit for the same version,
following the [crate release recovery instructions](../../package/crate-release/cli/README.md).

## Upstream filing decision

Codex reviewed the [existing checkout recovery][known] and the related Windows path reports.
The Git for Windows issue search returned an unrelated performance report about `git status --ignored`.
The Actions checkout search found the same configuration change in issue 242.
The repository's out-of-scope catalog listed no matching exclusion.

- The failure comes from this workflow omitting a documented opt-in.
- Git already provides the configuration needed to support these paths.
- Both hosted Windows runners demonstrated the supported behavior.
- An existing upstream discussion records the same remedy.
- These logs identify no additional upstream behavior that needs changing.
- The verified local workflow patch resolves the checkout.
  An upstream prototype would address no further requirement.

There is nothing to add to the upstream report.
No upstream issue or comment was sent.
This record cites no owner acceptance,
rejection or requested edits for the workflow patch.

[known]: https://github.com/actions/checkout/issues/242#issuecomment-627501270
