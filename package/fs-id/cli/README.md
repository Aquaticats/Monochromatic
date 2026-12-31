# fs-id

Prints the filesystem identity of each path,
and says whether that identity survives a reboot.

`fs-id` is the command-line front end of [`monochromatic-fs-id`](../core-rust/README.md).
It starts at once and needs no Node.

## What it does

Give it one or more paths:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/fs-id/cli/asset/readme/print-identities-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/print-identities-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/print-identities-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/print-identities-in-zsh-still-light.svg">
<img src="asset/readme/print-identities-in-zsh-animated-light.svg" width="984" alt="Terminal recording: fs-id prints the runtime filesystem identity and reason for . and /proc.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/fs-id/cli/asset/readme/print-identities-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/print-identities-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/print-identities-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/print-identities-in-bash-still-light.svg">
<img src="asset/readme/print-identities-in-bash-animated-light.svg" width="984" alt="Terminal recording in bash: fs-id prints the runtime filesystem identity and reason for . and /proc.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/fs-id/cli/asset/readme/print-identities-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/print-identities-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/print-identities-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/print-identities-in-fish-still-light.svg">
<img src="asset/readme/print-identities-in-fish-animated-light.svg" width="984" alt="Terminal recording in fish: fs-id prints the runtime filesystem identity and reason for . and /proc.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/fs-id/cli/asset/readme/print-identities-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/print-identities-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/print-identities-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/print-identities-in-pwsh-still-light.svg">
<img src="asset/readme/print-identities-in-pwsh-animated-light.svg" width="984" alt="Terminal recording in PowerShell: fs-id prints the runtime filesystem identity and reason for . and /proc.">
</picture>
</a>

</details>

Each picture opens the recording in a player where you can pause,
seek and copy the text.
The recording's container stores no UUID on either filesystem,
so both lines are runtime identities with the reason `findmnt` gave.

A missing path prints its error on standard error and does not stop the other paths;
the command ends with status 1:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/fs-id/cli/asset/readme/failed-path-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/failed-path-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/failed-path-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/failed-path-in-zsh-still-light.svg">
<img src="asset/readme/failed-path-in-zsh-animated-light.svg" width="1064" alt="Terminal recording: fs-id prints the identities of /proc and /home/recorder, reports missing-notes.txt on standard error, and exits with status 1.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/fs-id/cli/asset/readme/failed-path-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/failed-path-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/failed-path-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/failed-path-in-bash-still-light.svg">
<img src="asset/readme/failed-path-in-bash-animated-light.svg" width="1064" alt="Terminal recording in bash: fs-id prints the identities of /proc and /home/recorder, reports missing-notes.txt on standard error, and exits with status 1.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/fs-id/cli/asset/readme/failed-path-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/failed-path-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/failed-path-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/failed-path-in-fish-still-light.svg">
<img src="asset/readme/failed-path-in-fish-animated-light.svg" width="1064" alt="Terminal recording in fish: fs-id prints the identities of /proc and /home/recorder, reports missing-notes.txt on standard error, and exits with status 1.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/fs-id/cli/asset/readme/failed-path-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/failed-path-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/failed-path-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/failed-path-in-pwsh-still-light.svg">
<img src="asset/readme/failed-path-in-pwsh-animated-light.svg" width="1064" alt="Terminal recording in PowerShell: fs-id prints the identities of /proc and /home/recorder, reports missing-notes.txt on standard error, and exits with status 1.">
</picture>
</a>

</details>

The shell shows the status with `echo "exit status: $?"`.

`--no-canonicalize` names a file that was deleted while it stayed open on a file descriptor:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/fs-id/cli/asset/readme/deleted-open-file-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/deleted-open-file-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/deleted-open-file-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/deleted-open-file-in-zsh-still-light.svg">
<img src="asset/readme/deleted-open-file-in-zsh-animated-light.svg" width="1064" alt="Terminal recording: fs-id cannot canonicalize /proc/self/fd/3 of a deleted open file, then --no-canonicalize prints its runtime identity.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/fs-id/cli/asset/readme/deleted-open-file-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/deleted-open-file-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/deleted-open-file-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/deleted-open-file-in-bash-still-light.svg">
<img src="asset/readme/deleted-open-file-in-bash-animated-light.svg" width="1064" alt="Terminal recording in bash: fs-id cannot canonicalize /proc/self/fd/3 of a deleted open file, then --no-canonicalize prints its runtime identity.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/fs-id/cli/asset/readme/deleted-open-file-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/deleted-open-file-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/deleted-open-file-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/deleted-open-file-in-fish-still-light.svg">
<img src="asset/readme/deleted-open-file-in-fish-animated-light.svg" width="1064" alt="Terminal recording in fish: fs-id cannot canonicalize /proc/self/fd/3 of a deleted open file, then --no-canonicalize prints its runtime identity.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/fs-id/cli/asset/readme/deleted-open-file-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/deleted-open-file-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/deleted-open-file-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/deleted-open-file-in-pwsh-still-light.svg">
<img src="asset/readme/deleted-open-file-in-pwsh-animated-light.svg" width="1064" alt="Terminal recording in PowerShell: fs-id cannot canonicalize /proc/self/fd/3 of a deleted open file, then --no-canonicalize prints its runtime identity.">
</picture>
</a>

</details>

The first `fs-id` call refuses the path because it cannot be canonicalized;
the second prints the runtime identity of the filesystem that still holds the open file.

## Use

Install the command from the repository root.

```bash
# Monochromatic/
cargo install --locked --path package/fs-id/cli
fs-id / /proc
```

Each path that resolves prints one line on standard output with four tab-separated fields:
the path as the user gave it,
the identity,
`stable` or `runtime`,
and the reason when there is no stable identity.
A stable line ends with an empty fourth field,
so it ends in a tab after `stable`.

```text
# four fields, shown with \t for a tab; a stable line ends in a tab
<path>\t<identity>\tstable\t
<path>\t<identity>\truntime\t<reason>
```

Those identities are placeholders.
Run `fs-id .` on this checkout to print real identities.

`--no-canonicalize` skips canonicalizing each path.
It is meant for paths that cannot be canonicalized,
such as `/proc/<pid>/fd/<number>` of a deleted file.
[The library's `preserve_target_path`](../core-rust/README.md#use) says what happens to relative paths and links.

Paths and reasons are escaped so one record is always one line and two different paths never print the same text.
Backslash prints as `\\`,
tab as `\t`,
line feed as `\n`,
carriage return as `\r`,
Unicode line separators as `\u{2028}` and `\u{2029}`,
other ASCII control characters as `\xNN`,
other Unicode control characters as `\u{...}`,
and bytes that are not UTF-8 as `\xNN`.
On Windows paths are UTF-16;
paired code units print as their characters,
and the bytes of an unpaired surrogate that form no valid UTF-8 print as `\xNN` each.

A path that cannot be resolved prints one escaped error line on standard error naming the path,
the other paths still print,
and the command ends with status 1.
The path is named once in that line.

Exit statuses:

- `0`:
  every path resolved,
  or standard output was closed as a pipe.
- `1`:
  at least one path failed,
  or standard output could not be written for another reason.
- `2`:
  the command line was not valid.

The library's README says where an identity comes from on each system,
what its text looks like,
and why some volumes have none.

## Build and install

Build from the repository root.

```bash
# Monochromatic/
pants --no-pantsd export-codegen //package/fs-id/cli:build
```

The built binary is this package's `target/release/fs-id`.

`cargo install --locked --path package/fs-id/cli` puts `fs-id` on `PATH`.

## Checks

```text
pants --no-pantsd export-codegen //package/fs-id/cli:lint.types
pants --no-pantsd export-codegen //package/fs-id/cli:test
```

The tests start the built binary on real paths and compare each line with what the library answers for the same path.

## Status

Unapproved and non-final (rule `SGO`).
Written by Pi on 2026-12-18T23:03:16-05:00;
updated by Pi on 2026-12-18T23:31:34-05:00 after the gate review;
terminal recordings added by Pi on 2026-12-22T11:20:00-05:00;
no reviewer from another vendor has read it.
Built,
linted and tested on Linux;
the macOS and Windows builds were not run here.
