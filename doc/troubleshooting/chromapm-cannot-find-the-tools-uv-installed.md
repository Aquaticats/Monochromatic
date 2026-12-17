# `mpm-shadow` 0.2.7-alpha.44 loses uv commands with a custom `XDG_DATA_HOME`

Note 2026-12-16T23:25:58-05:00:
the files under `package/mpm-shadow/cli` are now under `package/chromapm/cli`,
moved 2026-12-14 in `a0f1e99ce6`.
`package/mpm-shadow/cli/src/toolchain/layout/manager_homes.rs` is now `package/chromapm/cli/src/toolchain/layout/manager_homes.rs`,
moved 2026-12-14 in `a0f1e99ce6`.

## Symptom

In a clean Linux container,
`mpm-shadow install --frozen-lockfile` exited successfully and printed both lines.

```text
# Standard output and diagnostics from the isolated three-row plan
toolchain install: 3 installed, 0 unchanged, 0 failed
toolchain install: unresolved bins: mpm, meta-package-manager
```

The checkout's `.cache/toolchain-bin` had no `mpm` or `meta-package-manager`.
The first attempt to resolve the missing link returned `ENOENT`.
The shadow could start,
but could find no underlying command.
The installed package was intact.

## Root cause

With `XDG_DATA_HOME=/work/data` and both executable overrides unset,
uv 0.13.14 reported different directories for its environments and its commands.

- `uv tool dir` printed `/work/data/uv/tools`.
- `uv tool dir --bin` printed `/work/data/../bin`.
  Both executable names existed there.
- `uv tool list --show-paths` reported the installed tool.
  That read-back accounts for the successful installation.

In the uv 0.13.14 source at `4cfccfe`,
`crates/uv-tool-commands/src/common.rs:755` calls `uv_tool::tool_executable_dir`.
`crates/uv-tool/src/lib.rs:397` delegates to `user_executable_directory`.
`crates/uv-dirs/src/lib.rs:24-38` chooses the executable directory and keeps the parent step.

In this repository at `bd04ee4041`,
`package/mpm-shadow/cli/src/toolchain/layout/manager_homes.rs:65-73` checked `UV_TOOL_BIN_DIR`
and otherwise searched `$HOME/.local/bin`.
A successful listing could therefore leave no command to link.
The installer checks the package in `src/toolchain/install_managers.rs`
and links the programs it finds in `src/toolchain/exposure.rs`,
both under `package/mpm-shadow/cli`.

## Reproduction and checks

Codex observed this at 2026-12-12T04:12:11+00:00.
The disposable checkout had only the `mpm-shadow`,
`uv` and `mpm` rows from the plan at `bd04ee4041`.
It used the matching repository lock as input to `mpm-shadow install --lockfile-only --offline`.
The fixture used a private home,
data directory,
writable runtime directory and uv cache.

With that checkout and its locked `uv` on `PATH`,
run these commands from the checkout root.

```sh
# Disposable checkout, with HOME and XDG_RUNTIME_DIR set to the fixture's private directories
export XDG_DATA_HOME="$HOME/data"
unset UV_TOOL_BIN_DIR XDG_BIN_HOME
mpm-shadow install --frozen-lockfile
uv tool dir --bin
uv tool list --show-paths
readlink .cache/toolchain-bin/mpm
readlink .cache/toolchain-bin/meta-package-manager
```

The old installer missed both links on a fresh install and on a second checkout using the installed tool.
The build at `7b4813fc9f` exposed both names and ran `mpm --version` directly and through the shadow.
Both printed version 8.3.1.
With `UV_OFFLINE=1`,
another frozen install reported `0 installed, 3 unchanged, 0 failed`.
The resulting links kept the exact `/work/data/../bin/` prefix that uv had printed.
A separate control used a symlink for the data directory and a decoy program beside the link.
Simplifying the parent step before traversing that link would select the decoy.

## Verified workaround

For the older installer,
use the same uv and environment that installed the commands.
This one-command override restored both links and let `mpm --version` print 8.3.1.

```sh
# Disposable checkout, with the same HOME and XDG settings as the install
UV_TOOL_BIN_DIR="$(uv tool dir --bin)" mpm-shadow install --frozen-lockfile
```

The override lasts for one invocation.
An older installer needs it again when rebuilding the links.
Keep the same environment when moving between a shell and an editor.
Changing a directory setting leaves the existing files where they were.

## What did not work

A warm package cache still produced the warning.
Checking the environment directory alone missed the directory that held the commands.
The old installation count did not establish that either executable was reachable.

## Upstream filing

The error was in the repository's lookup.
Codex changed that lookup and added tests at `6f45d0931b` and `7b4813fc9f`.
There is no upstream filing.
This is an unapproved record of the tested Linux paths.
Non-UTF-8 directory settings were outside the check.
