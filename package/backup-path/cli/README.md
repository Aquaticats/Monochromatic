# @monochromatic-dev/backup-path-cli

> **Quiet** since 2026-12-26.
> It works and stays in the workspace,
> but nobody starts work on it unasked.
> What a shared change breaks in it is repaired.
> [What quiet means](../../../doc/decision/when-a-package-is-active-quiet-paused-or-deprecated.md#quiet).

Copies a file or directory into `./bak/<timestamp>/`,
preserving file timestamps.
Useful before destructive edits to a path you do not want to lose.

## What it does

Back up one file:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/backup-path/cli/asset/readme/backup-file-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/backup-file-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/backup-file-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/backup-file-in-zsh-still-light.svg">
<img src="asset/readme/backup-file-in-zsh-animated-light.svg" width="1144" alt="Terminal recording: backup-path copies notes.md into the timestamped bak folder, and cat shows the saved text.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/backup-path/cli/asset/readme/backup-file-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/backup-file-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/backup-file-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/backup-file-in-bash-still-light.svg">
<img src="asset/readme/backup-file-in-bash-animated-light.svg" width="1144" alt="Terminal recording in bash: backup-path copies notes.md into the timestamped bak folder, and cat shows the saved text.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/backup-path/cli/asset/readme/backup-file-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/backup-file-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/backup-file-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/backup-file-in-fish-still-light.svg">
<img src="asset/readme/backup-file-in-fish-animated-light.svg" width="1144" alt="Terminal recording in fish: backup-path copies notes.md into the timestamped bak folder, and cat shows the saved text.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/backup-path/cli/asset/readme/backup-file-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/backup-file-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/backup-file-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/backup-file-in-pwsh-still-light.svg">
<img src="asset/readme/backup-file-in-pwsh-animated-light.svg" width="1144" alt="Terminal recording in PowerShell: backup-path copies notes.md into the timestamped bak folder, and cat shows the saved text.">
</picture>
</a>

</details>

Each picture opens the recording in a player where you can pause,
seek and copy the text.

Back up a directory tree with its nested folders:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/backup-path/cli/asset/readme/backup-directory-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/backup-directory-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/backup-directory-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/backup-directory-in-zsh-still-light.svg">
<img src="asset/readme/backup-directory-in-zsh-animated-light.svg" width="1144" alt="Terminal recording: backup-path copies the notes directory into the timestamped bak folder with its nested private folder, and cat shows the saved nested file.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/backup-path/cli/asset/readme/backup-directory-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/backup-directory-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/backup-directory-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/backup-directory-in-bash-still-light.svg">
<img src="asset/readme/backup-directory-in-bash-animated-light.svg" width="1144" alt="Terminal recording in bash: backup-path copies the notes directory into the timestamped bak folder with its nested private folder, and cat shows the saved nested file.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/backup-path/cli/asset/readme/backup-directory-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/backup-directory-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/backup-directory-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/backup-directory-in-fish-still-light.svg">
<img src="asset/readme/backup-directory-in-fish-animated-light.svg" width="1144" alt="Terminal recording in fish: backup-path copies the notes directory into the timestamped bak folder with its nested private folder, and cat shows the saved nested file.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/backup-path/cli/asset/readme/backup-directory-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/backup-directory-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/backup-directory-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/backup-directory-in-pwsh-still-light.svg">
<img src="asset/readme/backup-directory-in-pwsh-animated-light.svg" width="1144" alt="Terminal recording in PowerShell: backup-path copies the notes directory into the timestamped bak folder with its nested private folder, and cat shows the saved nested file.">
</picture>
</a>

</details>

Known issue:
a path that does not exist prints a Node.js error with its stack trace instead of a short message
([issue 7201](https://github.com/Aquaticats/Monochromatic/issues/7201)).

1. Takes one positional argument:
    the path to back up.
2. Logs `Backing up <path>` to stdout.
3. Computes a timestamp from `new Date().toISOString()` with colons stripped
   (e.g. `2026-05-14T061711.030Z`).
4. Creates `./bak/<timestamp>/` relative to the current working directory,
   creating `./bak/` too when it is missing.
5. Recursively copies the source into `./bak/<timestamp>/<basename>`,
   preserving file mtimes and atimes and rejecting a copy whose destination already exists.
   Each copied file and folder gets the times its source had before the copy read it.

## Usage

Run directly against the source:

```sh
node package/backup-path/cli/src/index.ts ./some/file-or-dir
```

Or against the built output once the package is installed as a workspace dependency:

```sh
node node_modules/@monochromatic-dev/backup-path-cli/dist/final/node/index.mjs ./some/file-or-dir
```

There is no Pants task wrapper;
invoke `node` directly.

## Arguments

- positional `<path>`:
   file or directory to back up.
   Required.
- `--help`:
   print usage and exit.

No environment variables are read.

## Quirks

- An existing destination is rejected,
  not replaced.
  The copy runs `fs.cp` with `force: false` and `errorOnExist: true`,
  which raises `ERR_FS_CP_EEXIST` and leaves the earlier copy as it was.
  Both options are needed:
  `force` defaults to `true`,
  and on its own it leaves `errorOnExist` inert,
  so a collision would replace the earlier copy in silence.
- `./bak/<timestamp>/` is created with a non-recursive `mkdir`,
  so an invocation whose timestamped folder already exists fails there first,
  with `EEXIST` from `mkdir`.
  The millisecond-resolution timestamp makes that happen only for a second invocation inside the same millisecond.
- The copy uses Node's `fs.cp` and sets the times itself,
  not through `fs.cp`'s `preserveTimestamps`:
  that option reads the source's access time after copying it,
  so on a file system mounted with `relatime`,
  the usual Linux default,
  the backup carried the moment of the copy
  ([diagnosis](../../../doc/troubleshooting/node-fs-cp-preserve-timestamps-takes-the-access-time-after-reading.md)).
  A symbolic link is copied as a link and keeps the times of its creation.
- File permissions and ownership follow the platform default of `fs.cp`
  and are not explicitly preserved.
