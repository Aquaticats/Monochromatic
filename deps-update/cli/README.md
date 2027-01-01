# @monochromatic-dev/deps-update-cli

Runs `pnpm update --recursive --no-save`
and explains the one refusal pnpm leaves unexplained.

```shell
# ~/Monochromatic
pants --no-pantsd export-codegen //:deps.update
```

## Why it exists

With `minimumReleaseAgeStrict: true`,
pnpm refuses `update --no-save` whenever it picks a version younger than `minimumReleaseAge`
that `minimumReleaseAgeExclude` does not cover:

```text
Error: ERR_PNPM_STRICT_MIN_RELEASE_AGE_REQUIRES_SAVE
```

pnpm 12.4.2 names no package in that error.
The usual culprit is a same-day dependency of an excluded package.
See `doc/troubleshooting/pnpm-update-no-save-strict-release-age.md`.

## What it does

The command typed in these recordings is `deps-update`,
the short name for `pants --no-pantsd export-codegen //:deps.update` in this repository.

Show the workspace manifests,
then run the command to update the workspace:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/deps-update/cli/asset/readme/successful-update-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/successful-update-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/successful-update-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/successful-update-in-zsh-still-light.svg">
<img src="asset/readme/successful-update-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: deps-update shows the workspace manifests, runs pnpm update, shows the stand-in&#39;s sample successful update output, and prints pnpm update succeeded before returning to the prompt.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/deps-update/cli/asset/readme/successful-update-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/successful-update-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/successful-update-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/successful-update-in-bash-still-light.svg">
<img src="asset/readme/successful-update-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: deps-update shows the workspace manifests, runs pnpm update, shows the stand-in&#39;s sample successful update output, and prints pnpm update succeeded before returning to the prompt.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/deps-update/cli/asset/readme/successful-update-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/successful-update-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/successful-update-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/successful-update-in-fish-still-light.svg">
<img src="asset/readme/successful-update-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: deps-update shows the workspace manifests, runs pnpm update, shows the stand-in&#39;s sample successful update output, and prints pnpm update succeeded before returning to the prompt.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/deps-update/cli/asset/readme/successful-update-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/successful-update-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/successful-update-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/successful-update-in-pwsh-still-light.svg">
<img src="asset/readme/successful-update-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: deps-update shows the workspace manifests, runs pnpm update, shows the stand-in&#39;s sample successful update output, and prints pnpm update succeeded before returning to the prompt.">
</picture>
</a>

</details>

When pnpm's strict release-age gate refuses the update,
the command explains which version is too young,
when it passes the age gate,
and who pulls it in:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/deps-update/cli/asset/readme/explain-strict-refusal-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/explain-strict-refusal-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/explain-strict-refusal-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/explain-strict-refusal-in-zsh-still-light.svg">
<img src="asset/readme/explain-strict-refusal-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: deps-update shows the strict minimumReleaseAge refusal, then names @invented/rocket@1.4.0 with its publish and maturity times, its dependents and both choices.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/deps-update/cli/asset/readme/explain-strict-refusal-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/explain-strict-refusal-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/explain-strict-refusal-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/explain-strict-refusal-in-bash-still-light.svg">
<img src="asset/readme/explain-strict-refusal-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: deps-update shows the strict minimumReleaseAge refusal, then names @invented/rocket@1.4.0 with its publish and maturity times, its dependents and both choices.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/deps-update/cli/asset/readme/explain-strict-refusal-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/explain-strict-refusal-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/explain-strict-refusal-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/explain-strict-refusal-in-fish-still-light.svg">
<img src="asset/readme/explain-strict-refusal-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: deps-update shows the strict minimumReleaseAge refusal, then names @invented/rocket@1.4.0 with its publish and maturity times, its dependents and both choices.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/deps-update/cli/asset/readme/explain-strict-refusal-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/explain-strict-refusal-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/explain-strict-refusal-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/explain-strict-refusal-in-pwsh-still-light.svg">
<img src="asset/readme/explain-strict-refusal-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: deps-update shows the strict minimumReleaseAge refusal, then names @invented/rocket@1.4.0 with its publish and maturity times, its dependents and both choices.">
</picture>
</a>

</details>

Each picture opens the recording in a player where you can pause,
seek and copy the text.
The recordings use an invented workspace at the invented home folder and an invented package name.
Before the first prompt,
the scenario's `.bashrc` sample puts a labelled stand-in `pnpm` first on `PATH`
and starts a local stand-in registry server on `127.0.0.1:8123`;
both return sample data.

Known issue:
pnpm's `ERR_PNPM_STRICT_MIN_RELEASE_AGE_REQUIRES_SAVE` names no package,
which is why this command exists
([issue 557](https://github.com/Aquaticats/Monochromatic/issues/557)).

Known issue:
both recordings write tagged `[info]` log lines to standard output
([issue 7226](https://github.com/Aquaticats/Monochromatic/issues/7226)).

Known issue:
the strict refusal recording prints its report inside an uncaught Node.js error with a stack trace
([issue 7221](https://github.com/Aquaticats/Monochromatic/issues/7221)).

1.  Runs the real update with pnpm's output shown live.
2.  On success,
     exits 0.
3.  On any failure other than `ERR_PNPM_STRICT_MIN_RELEASE_AGE_REQUIRES_SAVE`,
     exits with pnpm's output already shown and a message naming pnpm's exit status,
     the signal that ended it,
     or the spawn error when pnpm could not start at all
     (with the check to install pnpm or put it on the search path);
     it points at pnpm's output only when pnpm actually ran.
4.  On that refusal,
     copies the resolution inputs
     (root `package.json`,
     `pnpm-workspace.yaml`,
     `pnpm-lock.yaml`,
     `.npmrc`,
     `.pnpmfile*`,
     and every workspace project's `package.json`) into a temporary directory,
     and runs `pnpm update --recursive --lockfile-only --config.minimum-release-age-strict=false` there.
     In loose mode pnpm appends each immature pick to that copy's `minimumReleaseAgeExclude`.
5.  Reports each appended version with its registry publish time,
     when it passes the age gate,
     and its direct dependents (`pnpm why --depth 1`).
6.  Ends with the two choices:
     add the package name or scope glob to `minimumReleaseAgeExclude`,
     or rerun after the latest maturity time.

The real checkout's manifests are never modified by the diagnosis;
the temporary copy is deleted afterwards.

Example report:

```text
pnpm update refused 1 version(s) younger than minimumReleaseAge:

@earendil-works/chord@0.87.1
  published: 2026-09-22T19:38:00.606Z
  passes the age gate: 2026-09-23T19:38:00.606Z
  pulled in by: @earendil-works/pi-agent-core@0.87.1, @earendil-works/pi-coding-agent@0.87.1

Choose one:
  - Trust the publisher: add the package name (or its scope glob) to
    minimumReleaseAgeExclude in pnpm-workspace.yaml, then rerun.
  - Wait: rerun after 2026-09-23T19:38:00.606Z.
```

When the loose resolution also fails after recording picks
(for example `ERR_PNPM_PEER_DEP_ISSUES`),
the report names that failure too,
since the real update will stop on it next.

When pnpm fails for a reason other than the strict release-age refusal,
the command shows pnpm's output and names pnpm's exit status.

## Limits

- Publish times come from the registry packument,
   using `@scope:registry` or `registry` from pnpm config.
   One request is aborted after 60 seconds,
   the same bound as the repository's browserslist registry fetch,
   and the failure names the packument URL and that the bound ended the wait.
   Registry authentication is not sent,
   so private registries needing a token fail that pick's publish-time lookup.
   A failed publish-time or dependents lookup marks only that fact unknown with its reason;
   the pick and every other pick are still reported with the remediation choices,
   and no retry time is claimed while a publish time is unknown.
- `pnpm view <name>@<version> time` is not used:
   on pnpm 12.4.2 it returned a `time` map missing recent versions.
- pnpm output that is not valid JSON is refused with an error naming the pnpm command that printed it
   and an excerpt of the output,
   never a bare parser error.

## Development

```shell
pants --no-pantsd export-codegen //package/deps-update/cli:test.unit
pants --no-pantsd export-codegen //package/deps-update/cli:lint
```
