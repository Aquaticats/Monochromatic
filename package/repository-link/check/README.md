# repository-link-check

The shared check that tells a tool whether the repository link to the 860 drive is usable
(work item W1 of `doc/planning/repository-on-the-860-drive.md`).

## What it does

The recordings use invented paths,
filesystem UUIDs and a root commit,
with the example repository at `~/Projects/example-repo`.
Before the first prompt,
each scenario creates the identity file and repository paths the check reads;
the ready recording mounts a stand-in drive with its invented filesystem UUID in a private mount namespace.

Check whether the repository link is ready:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/repository-link/check/asset/readme/link-is-ready-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/link-is-ready-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/link-is-ready-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/link-is-ready-in-zsh-still-light.svg">
<img src="asset/readme/link-is-ready-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: repository-link-check reads the recorded identity, link and root-commit marker, then reports that the repository at ~/Projects/example-repo is ready on the 860.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/repository-link/check/asset/readme/link-is-ready-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/link-is-ready-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/link-is-ready-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/link-is-ready-in-bash-still-light.svg">
<img src="asset/readme/link-is-ready-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: repository-link-check reads the recorded identity, link and root-commit marker, then reports that the repository at ~/Projects/example-repo is ready on the 860.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/repository-link/check/asset/readme/link-is-ready-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/link-is-ready-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/link-is-ready-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/link-is-ready-in-fish-still-light.svg">
<img src="asset/readme/link-is-ready-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: repository-link-check reads the recorded identity, link and root-commit marker, then reports that the repository at ~/Projects/example-repo is ready on the 860.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/repository-link/check/asset/readme/link-is-ready-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/link-is-ready-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/link-is-ready-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/link-is-ready-in-pwsh-still-light.svg">
<img src="asset/readme/link-is-ready-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: repository-link-check reads the recorded identity, link and root-commit marker, then reports that the repository at ~/Projects/example-repo is ready on the 860.">
</picture>
</a>

</details>

Each picture opens the recording in a player where you can pause,
seek and copy the text.

When the 860 drive is not mounted,
the check prints the reason and exits 75:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/repository-link/check/asset/readme/drive-not-mounted-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/drive-not-mounted-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/drive-not-mounted-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/drive-not-mounted-in-zsh-still-light.svg">
<img src="asset/readme/drive-not-mounted-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: repository-link-check reports that the invented 860 drive is not mounted yet and exits with status 75.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/repository-link/check/asset/readme/drive-not-mounted-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/drive-not-mounted-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/drive-not-mounted-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/drive-not-mounted-in-bash-still-light.svg">
<img src="asset/readme/drive-not-mounted-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: repository-link-check reports that the invented 860 drive is not mounted yet and exits with status 75.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/repository-link/check/asset/readme/drive-not-mounted-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/drive-not-mounted-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/drive-not-mounted-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/drive-not-mounted-in-fish-still-light.svg">
<img src="asset/readme/drive-not-mounted-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: repository-link-check reports that the invented 860 drive is not mounted yet and exits with status 75.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/repository-link/check/asset/readme/drive-not-mounted-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/drive-not-mounted-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/drive-not-mounted-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/drive-not-mounted-in-pwsh-still-light.svg">
<img src="asset/readme/drive-not-mounted-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: repository-link-check reports that the invented 860 drive is not mounted yet and exits with status 75.">
</picture>
</a>

</details>

The shell shows the status with `echo "exit status: $?"`.

## Bins

- `repository-link-check [--identity=<file>] [--for=git] [--deadline-seconds=<n>]`:
  prints the plain message and exits 0 when ready,
  75 (`EX_TEMPFAIL`) when not,
  or 128 with `--for=git` (Git's own fatal status).
  It creates nothing.
- `repository-link-run [--wait-seconds=<n>] [--] <command...>`:
  checks,
  then replaces itself with the command (`process.execve`).
  With `--wait-seconds` it asks again every second until the deadline.
- `repository-link-launch`,
  started through a link named like the program it stands for (`spawn-claude`,
  `spawn-pi`):
  checks,
  then replaces itself with that program (the table is `LAUNCHED_PROGRAMS` in `src/constants.ts`,
  paths below the repository link),
  run by the same Node with the arguments it was given.
  A link in `~/.local/bin` to this bin tells the person why the program is not there
  where a link into the repository would give the shell's bare "No such file or directory".
  A link name it does not know exits 2.
- `repository-link-record --phase=before|after`:
  the cut-over step that records the identity.
  The check only reads the file.

## Answers

Ready in phase `after` (a link to the recorded root on the recorded filesystem,
with the recorded marker `.git/monochromatic-root-commit`) and in phase `before` (a real folder on the NVMe);
the drive is not mounted;
the drive is mounted but the folder is missing;
a real folder replaced the link;
the link is missing;
the link resolves to the wrong filesystem or the wrong repository (the message names both values);
the identity file is missing;
the drive did not answer within the deadline.

## Library

`checkRepositoryLink`,
the identity file reader and writer,
`recordIdentity`,
the real probe,
and `openRepositoryRoot()`,
which runs the check once and returns the resolved root as a directory descriptor,
so later calls never look the link up again.

## Install outside the repository

`pants --no-pantsd export-codegen //package/repository-link/check:install.outside-repository` (after the build) copies the bins to
`~/.local/share/monochromatic-dev/repository-link/`.
The bins import only node's own modules,
so the copy runs with the repository away.

## Unverified

The stalled drive on a hung mount and a wrong filesystem mounted at the real mount point need root.
The deadline is tested against a probe that never answers;
whether the process exits promptly with a thread stuck in uninterruptible I/O is not testable here.
