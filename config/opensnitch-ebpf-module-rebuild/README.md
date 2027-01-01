# @monochromatic-dev/config-opensnitch-ebpf-module-rebuild

Builds OpenSnitch's eBPF kernel programs from the local recipe whenever the default CachyOS kernel's headers are installed or upgraded.

The package contains the program the pacman hook runs (`dist/final/node/rebuild.mjs`),
the hook file,
the configuration template and the license texts.
The install steps for the host are in `doc/runbook/rebuild-opensnitch-ebpf-module-on-kernel-headers-change.md`.

## What it does

Run the same program by hand with `sudo opensnitch-ebpf-module-rebuild --release <release>`.
The recordings type `opensnitch-ebpf-module-rebuild` for the installed `/usr/bin/node /usr/lib/opensnitch-ebpf-module-rebuild/rebuild.mjs`,
and use invented kernel releases with a stand-in recipe,
an invented headers tree and installed objects prepared in the throwaway recording.

The manual run builds and installs all three objects for the new headers release,
and a second run with the same release builds nothing:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/config/opensnitch-ebpf-module-rebuild/asset/readme/rebuild-for-new-kernel-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/rebuild-for-new-kernel-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/rebuild-for-new-kernel-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/rebuild-for-new-kernel-in-zsh-still-light.svg">
<img src="asset/readme/rebuild-for-new-kernel-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: the manual rebuild builds the OpenSnitch kernel programs against invented kernel 42.0.0-1-cachyos, installs them, and a second run builds nothing.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/config/opensnitch-ebpf-module-rebuild/asset/readme/rebuild-for-new-kernel-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/rebuild-for-new-kernel-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/rebuild-for-new-kernel-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/rebuild-for-new-kernel-in-bash-still-light.svg">
<img src="asset/readme/rebuild-for-new-kernel-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: the manual rebuild builds the OpenSnitch kernel programs against invented kernel 42.0.0-1-cachyos, installs them, and a second run builds nothing.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/config/opensnitch-ebpf-module-rebuild/asset/readme/rebuild-for-new-kernel-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/rebuild-for-new-kernel-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/rebuild-for-new-kernel-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/rebuild-for-new-kernel-in-fish-still-light.svg">
<img src="asset/readme/rebuild-for-new-kernel-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: the manual rebuild builds the OpenSnitch kernel programs against invented kernel 42.0.0-1-cachyos, installs them, and a second run builds nothing.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/config/opensnitch-ebpf-module-rebuild/asset/readme/rebuild-for-new-kernel-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/rebuild-for-new-kernel-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/rebuild-for-new-kernel-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/rebuild-for-new-kernel-in-pwsh-still-light.svg">
<img src="asset/readme/rebuild-for-new-kernel-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: the manual rebuild builds the OpenSnitch kernel programs against invented kernel 42.0.0-1-cachyos, installs them, and a second run builds nothing.">
</picture>
</a>

</details>

Each picture opens the recording in a player where you can pause,
seek and copy the text.

When `bc` is missing,
the run prints how to install it,
exits 1,
and leaves the installed objects as they were:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/config/opensnitch-ebpf-module-rebuild/asset/readme/missing-bc-keeps-old-program-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/missing-bc-keeps-old-program-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/missing-bc-keeps-old-program-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/missing-bc-keeps-old-program-in-zsh-still-light.svg">
<img src="asset/readme/missing-bc-keeps-old-program-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: the manual rebuild stops because bc is missing, exits 1, and leaves the installed objects naming invented kernel 41.0.0-1-cachyos.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/config/opensnitch-ebpf-module-rebuild/asset/readme/missing-bc-keeps-old-program-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/missing-bc-keeps-old-program-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/missing-bc-keeps-old-program-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/missing-bc-keeps-old-program-in-bash-still-light.svg">
<img src="asset/readme/missing-bc-keeps-old-program-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: the manual rebuild stops because bc is missing, exits 1, and leaves the installed objects naming invented kernel 41.0.0-1-cachyos.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/config/opensnitch-ebpf-module-rebuild/asset/readme/missing-bc-keeps-old-program-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/missing-bc-keeps-old-program-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/missing-bc-keeps-old-program-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/missing-bc-keeps-old-program-in-fish-still-light.svg">
<img src="asset/readme/missing-bc-keeps-old-program-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: the manual rebuild stops because bc is missing, exits 1, and leaves the installed objects naming invented kernel 41.0.0-1-cachyos.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/config/opensnitch-ebpf-module-rebuild/asset/readme/missing-bc-keeps-old-program-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/missing-bc-keeps-old-program-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/missing-bc-keeps-old-program-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/missing-bc-keeps-old-program-in-pwsh-still-light.svg">
<img src="asset/readme/missing-bc-keeps-old-program-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: the manual rebuild stops because bc is missing, exits 1, and leaves the installed objects naming invented kernel 41.0.0-1-cachyos.">
</picture>
</a>

</details>

The hook runs in `PostTransaction` for paths matching `usr/lib/modules/*-cachyos/build/Makefile`,
with `NeedsTargets` so pacman writes the matched paths on standard input.
The `-cachyos` suffix deliberately excludes the fallback kernel's `-cachyos-lts` tree.

The program:

1. Reads the target path or the manual `--release` flag to learn the new kernel release.
2. Checks that `/usr/lib/modules/<release>/build/Makefile` exists and that the tree's `include/config/kernel.release` names the same release.
3. Checks the three installed objects in `/usr/lib/opensnitchd/ebpf/`.
   When every object already contains `/usr/lib/modules/<release>/build/`,
   it prints that nothing was built and runs no build.
4. Reads `/etc/opensnitch-ebpf-module-rebuild.conf`,
   finds the configured ordinary user in `/etc/passwd`,
   refuses root,
   and checks that the user owns the recipe folder.
5. Runs `makepkg` as that user,
   through `runuser`,
   with a short-lived `uname` shim earlier in `PATH` and `KERNEL_DIR` and `KERNEL_HEADERS` naming the new tree.
   The recipe's own `uname -r` line therefore resolves to the new tree,
   not the running kernel.
6. Extracts the built package into a short-lived folder under `/run`,
   verifies that all three objects carry the new tree's marker,
   and copies them into `/usr/lib/opensnitchd/ebpf/` through temporary files and `rename`.
7. Records success or failure in pacman's output and in `/var/log/opensnitch-ebpf-module-rebuild.log`.

The program requires Node at `/usr/bin/node`.
It runs the bundled `.mjs` file directly,
without workspace dependencies.

## Failure behaviour

A failed build or install never makes pacman fail and never replaces the previously installed objects.

- In hook mode the program exits `0` after printing a plain message and writing the technical output to the log.
- A manual run (`--release <release>`) exits `1`.
- The message says that the old program was left as it was and names the log path.
- Missing `bc` is named in the message with the command that installs it explicitly:
  `sudo pacman --sync --needed --asexplicit bc`.
- A second hook run with the installed objects already naming the new kernel builds nothing and records that fact.
- Two default `*-cachyos` headers trees in one transaction are refused as ambiguous rather than building against either one.
  An LTS tree alongside a default tree is ignored because the hook's target does not match it.

## How the objects are installed, and what that gives up

`pacman --upgrade` cannot run inside this hook.
A run inside a `PostTransaction` hook failed with:

```text
error: failed to init transaction (unable to lock database)
error: could not lock database: File exists
  if you're sure a package manager is not already
  running, you can remove /var/lib/pacman/db.lck
```

The outer pacman transaction holds `/var/lib/pacman/db.lck` while its hooks run,
so the hook replaces the three files itself after verifying them.
Pacman still owns every path in its package database:
`pacman --query --owns /usr/lib/opensnitchd/ebpf/opensnitch.o` still names `opensnitch-ebpf-module-git`,
and uninstalling that package removes the files.
What this gives up:

- Pacman's recorded metadata for those three files goes stale.
  `pacman --query --check --check opensnitch-ebpf-module-git` reports a modification time mismatch and a SHA256 checksum mismatch for all three objects.
- The package database version is unchanged.
  A later reinstall or upgrade of `opensnitch-ebpf-module-git` overwrites the rebuilt objects with its own copies until the next headers update or manual rebuild.
- No package signature or pacman transaction record is created for the rebuilt objects.

The container control checks `pacman --query --owns` and reports the altered-file check as the evidence for this tradeoff.

## What the host must have

- Linux with pacman and the default CachyOS headers package exposing `/usr/lib/modules/*-cachyos/build/Makefile`.
- Node at `/usr/bin/node` from the `nodejs` package.
- The recipe at the configured folder,
  owned by the configured ordinary user,
  with its `PKGBUILD` and local source clone.
- The recipe's build dependencies:
  `git`,
  `clang22`,
  `llvm22`,
  `libelf`,
  `rsync`,
  `coreutils`,
  plus `bc` installed explicitly so it stays installed.
- Root to install the hook and program,
  and an ordinary account to own and build the recipe.

## Tests

From the repository root:

```bash
pants --no-pantsd export-codegen //package/config/opensnitch-ebpf-module-rebuild:build
pants --no-pantsd export-codegen //package/config/opensnitch-ebpf-module-rebuild:test.unit
pants --no-pantsd export-codegen //package/config/opensnitch-ebpf-module-rebuild:lint.types
pants --no-pantsd export-codegen //package/config/opensnitch-ebpf-module-rebuild:lint.oxlint
pants --no-pantsd export-codegen //package/config/opensnitch-ebpf-module-rebuild:control.container
```

The unit tests use a throwaway recipe,
headers tree,
passwd file and installed objects and a stand-in command runner.
The container control runs the installed hook and program in `docker.io/cachyos/cachyos-v4:latest` with `--network=none`,
2 CPUs,
2 GiB of memory,
512 processes,
and the shared `@monochromatic-dev/container-limit-core` disk weight when the machine offers `io.weight`.
It builds stand-in headers packages and a stand-in recipe whose own `uname -r` line must name the new tree;
the image has no `clang22` or `bc`,
so the missing-`bc` case is real and the successful builds use the stand-in recipe rather than the real compiler.
The control covers a successful upgrade,
a second run,
a failed build,
missing `bc`,
and two kernels installed in one transaction.

## Removing it

The runbook's `Restore` section lists the files to remove.
Leave `bc` installed unless it is no longer wanted;
because it was installed with `--asexplicit`,
an orphan sweep does not remove it.

## Licensing

The package's program is LGPL-3.0-or-later;
its license text and the GPL-3.0-or-later text are in `LICENSES/`.
