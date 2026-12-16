# Mise 2026.12.6 can find the launcher's `rg` and `mpm` before the worktree shadows

Note 2026-12-15T19:07:00-05:00:
`toolchain:list` is now `chromapm:list`
(renamed on 2026-12-14 in `f6f0e0ef8b`).
This record keeps the names of its time.

## Symptom

On this workstation a task started under Codex could find the editor's copy of `rg`
and the real `mpm` under `~/.local/bin`.
Both commands existed,
so a successful start could bypass the local policies without an error.
The same task started with a fresh environment found the repository links.

## Root cause

The worktree orders its own directories in `.config/mise/conf.d/20-env.toml:42`.

```toml
# .config/mise/conf.d/20-env.toml
_.path = [
  ".cache/search-shadow-bin",
  ".cache/mpm-shadow-bin",
  ".cache/pnpm-shadow-bin",
  ".cache/cargo-shadow-bin",
  ".cache/toolchain-bin",
  ".cache/monochromatic-git-policy-cli-bin",
  "node_modules/.bin",
]
```

That relative order held in the failing task.
Directories the launcher added after activation remained ahead of the whole list.
Reading just the `PATH` field of the running Node child's environment showed where it looked first.
The child of `mise run toolchain:list -- --help` could also find the global Git link there.
That link pointed to the installed wrapper.
The first `rg` and `mpm` were different programs.

The project now requests precedence for its directories in `mise.toml:26`.

```toml
# mise.toml
[settings]
# Keep the search, mpm, pnpm, Cargo and Git links in .config/mise/conf.d/20-env.toml first.
# An editor can prepend its own rg or ~/.local/bin after activation, bypassing those links in child processes.
activate_aggressive = true
```

## Verification

Codex checked `a16b9e0a32` with `mise 2026.12.6` at 2026-12-13T11:17:58+00:00.
The results await owner review.
Use a shell with the launcher's extra directories in front of an already activated environment.
The child shell performs the lookup in both invocations.

```sh
# mise.toml
MISE_ACTIVATE_AGGRESSIVE=0 mise exec -- /usr/bin/env sh -c 'for t in mpm rg grep cargo pnpm git;do command -v "$t";done'
mise exec -- /usr/bin/env sh -c 'for t in mpm rg grep cargo pnpm git;do command -v "$t";done'
```

The control selected the outside `mpm`,
`rg` and Git link.
With the project setting all six commands resolved under the checkout's `.cache`.
Each command also ran with `--version`.
The real task started with both the inherited and the fresh environment gave the same six worktree paths.

The setting applies to all of mise's directories.
Of the seven changed executable paths in the inherited environment,
three led to the same files.
The project scripts for `spawn-pi` and `spawn-claude` called the same Node entry points as the home links.
The remaining changes were the search and package manager shadows.
A fresh environment showed no changed paths.

## Verified workarounds

For a single launch in a checkout without this change,
set `MISE_ACTIVATE_AGGRESSIVE=1` on the `mise run` command.
Check the paths again if the shell sets an explicit value for that variable.
The project setting leaves other projects and the parent shell alone.

## What does not work

Listing the links or running a shadow by its full path does not test a child's search order.
Running only the fresh environment check missed the failure here.

## Upstream filing artifact

No filing.
The repository can select the intended precedence with a project setting.
