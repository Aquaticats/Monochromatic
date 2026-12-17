# MPM toolchain migration: recorded workarounds and rollback path

Note 2026-12-16T23:25:58-05:00:
`package/mpm-shadow/cli/src/toolchain/tool_env.rs` is now `package/chromapm/cli/src/toolchain/tool_env.rs`,
moved 2026-12-14 in `a0f1e99ce6`.

Note 2026-11-09T16:38:44-05:00:
these citations in this record name paths that no longer exist.
`package/file-enforcer/core/src/toolchain` is not in the tree;
its files were deleted over several commits,
most of them on 2026-10-31 in `e7b5130459`.
`package/file-enforcer/core/src/toolchain/providers.ts` left the tree on 2026-10-31 in `e7b5130459`.
`package/file-enforcer/core/src/toolchain/plan.artifacts.ts` left the tree on 2026-10-29 in `71ff15994f`.
`package/file-enforcer/core/src/toolchain/mpm-manifest.ts` left the tree on 2026-10-31 in `e7b5130459`.
`package/file-enforcer/core/src/toolchain/` is not in the tree;
its files were deleted over several commits,
most of them on 2026-10-31 in `e7b5130459`.

Note 2026-12-15T18:54:01-05:00:
the toolchain files and tasks were renamed on 2026-12-14 in `f6f0e0ef8b`:
`toolchain.lock.json` is today `chromapm.lock.json`,
`toolchain.plan.jsonc` is today `chromapm.plan.jsonc`,
`toolchain:sync` did the work `chromapm:install` does today,
`toolchain:status` did the work `chromapm:list` does today,
and `toolchain:install` is today `chromapm:install`.
Where this record reports a past moment it keeps the names of its time.

## Scope

This file collects migration workarounds observed while toolchain management moved from Mise `[tools]`,
`mise.lock`,
`mise install`,
and `mise upgrade` to Meta Package Manager plus repository providers
(`doc/decision/chromapm-adoption.md`,
`doc/planning/previous-tool-manager-toolchain-migration.md`).
Each workaround names the emitting tool and its verbatim message.
The file also records the rollback path the adoption decision requires here.
Live provisioning instructions live in `README.md`,
and ownership lives in `doc/planning/mise-removal-coverage.md`.

## Workarounds observed

Four workarounds were observed while the toolchain implementation landed on 2026-10-26
(`doc/planning/previous-tool-manager-toolchain-migration.md`,
section `Implementation record (toolchain-core, 2026-10-26)`).
Each entry names the emitting tool and its verbatim message,
and later entries follow the same shape.

### `bin` first run prompts for a download directory and exits 0 on EOF

Surface:
the first `bin` invocation during `toolchain:sync` staging on a machine with no `bin` configuration.

Emitting tool and message:
`bin` (marcosnils/bin 0.29.4) prompts `Pick a default download dir:` and,
on EOF,
prints `⨯ Error loading config file Invalid input`
while exiting 0 with nothing installed.
An empty `$HOME/.bin/config.json` also silently shadows `$XDG_CONFIG_HOME/bin/config.json`,
which the same resolution order explains
(`BIN_CONFIG`,
`$HOME/.bin/config.json`,
`$XDG_CONFIG_HOME/bin/config.json`,
`$HOME/.config/bin/config.json`).

Workaround:
the sync pre-seeds `{"default_path": ..., "bins": {}}` at the configuration path `bin` resolves
(`seedBinConfig` in `package/file-enforcer/core/src/toolchain/providers.ts:206`).
Tradeoff:
an existing configuration file is left alone,
so an empty `$HOME/.bin/config.json` still wins and a human must remove it.

`package/file-enforcer/core/src/toolchain` is not in the working tree;
the newest commit touching it is `5f5debe2f0` (chore(toolchain):
move the branch pins up to the newest releases,
monochromatic-lint 0.4.0 to 0.5.0 among them) on 2026-11-01.
`package/file-enforcer/core/src/toolchain/providers.ts` was removed on 2026-10-31 in `e7b5130459`
(feat(*):
delete the TypeScript file-enforcer and file-enforcer.config.ts;
pnpr names its own generator);
no file in the working tree carries it now.
`package/file-enforcer/core/src/toolchain/plan.artifacts.ts` was removed on 2026-10-29 in
`71ff15994f` (refactor(file-enforcer-core):
name the toolchain plan data modules *.data.ts and render the artifacts lint-clean);
no file in the working tree carries it now.

### `bin install` prompts for an asset on multi-file archives

Surface:
`bin install` of a source whose release archive holds more than one file.

Emitting tool and message:
`bin` (marcosnils/bin 0.29.4) prompts `Showing 7 assets out of 7. Select an option`
and exits 1 on EOF.
It also re-downloads the release asset on every invocation.

Workaround:
one `bin install` per primary binary with `-n` fallback globs
(`bin install <release-tag-url> -n '<asset>/**/<bin>'`),
and the single-binary payload routing rule sends multi-binary or whole-tree payloads to the `archive` provider instead.
Tradeoff:
`bin` covers only single-binary payloads,
and one archive holding several tools needs several `-n` fallbacks.

### MPM 8.2.0 drops restore versions for configuration-defined managers

Surface:
`mpm restore` of a versioned entry through a trusted local manager definition.

Emitting tool and message:
`mpm` 8.2.0 warns
`Configuration-defined managers do not support version pinning. Letting the package manager choose the version.`
on each such entry
(`doc/troubleshooting/previous-tool-manager-manager-extensibility.md`).

Workaround:
only `--version` literals or package ids carrying the pin survive,
so `mpm.managers.toml` bakes each `cargo:` pin into a `--version` argument
and npm tools stay provider-owned at the repository boundary
(`package/file-enforcer/core/src/toolchain/mpm-manifest.ts`).
Definitions belong under `[mpm.overrides.<id>]` in 8.2.0;
the `[mpm.managers.<id>]` path of the 7.6.1 record is historical.
Tradeoff:
one definition cannot forward each restore entry's version field,
so the pin lives in the generated definition and in `toolchain.lock.json`.

### The taplo lock row carried a blake3 digest

Surface:
seeding `toolchain.lock.json` artifact provenance from `mise.lock`.

Emitting tool and message:
the `mise.lock` taplo row for `linux-x64` recorded
`checksum = "blake3:4871fab0e60275a1eb46e7190726e144f56c9a9527f59b0d1da5a042baead8e2"`
while its sibling rows recorded `sha256` digests.

Workaround:
`toolchain.lock.json` records the SHA-256 of the same artifact bytes
(computed 2026-10-26),
so every artifact row is a checkable SHA-256
(`package/file-enforcer/core/src/toolchain/plan.artifacts.ts:12`).
Tradeoff:
the digests no longer match `mise.lock` row for row,
so comparing the two records needs the artifact bytes.

### Stale Mise shims shadow unprovisioned tools

Surface:
running a repository task on a machine that still carries the old Mise shim
directory on `PATH` before `toolchain:sync` has populated `.cache/toolchain-bin`
(observed 2026-10-26 mid-sync,
`mise run lint:monochromatic-lint`).

Emitting tool and message:
`mise` shim resolution,
which then exits non-zero:

```text
mise ERROR No version is set for shim: monochromatic-lint
Set a global default version with one of the following:
mise use -g cargo:monochromatic-lint@0.1.0
```

Workaround:
run `mise run chromapm:install` first,
which links every declared binary into `.cache/toolchain-bin`;
that directory precedes the shim directories in the generated `_.path`.
Alternatively drop the retired shim directory from `PATH`.
Tradeoff:
until the sync completes,
tasks on such machines resolve through the retired shims and fail with this
diagnostic instead of a missing-binary error;
the exposure directory is also rebuilt during a sync,
so tasks racing a running sync can see the same window.

### Rclone's user service still called a retired Mise shim, 2026-11-07T10:40:29-05:00

The hourly `rclone-bisync-garage.timer` remained enabled and waiting,
but its service exited with status `1` before starting rclone.
The service journal's last successful sync before repair was `2026-10-28T03:00:31-04:00`.
The first recorded launcher failure in the search from `2026-10-20` was `2026-10-28T04:00:45-04:00`;
the inspected hourly runs through `2026-11-07T10:00:21-05:00` still failed.

The emitter was Mise `2026.10.23`,
invoked through the service's absolute `%h/.local/share/mise/shims/rclone` path:

```text
# journalctl --user --unit=rclone-bisync-garage.service
mise ERROR No version is set for shim: rclone
```

The global `~/.config/mise/config.toml` explicitly says Mise manages no tools,
and its `PATH` entry points to the global toolchain exposure directory.
The service bypassed that directory by naming the retired shim directly.
Running that exact shim with `version` from the account's home reproduced status `1`.
Running the exposed `rclone` with `version` succeeded and printed `rclone v1.76.0`.
This is a service configuration defect;
it does not establish a failure in rclone or the Garage server.

The owner confirmed that the repository's mpm shadow manages toolchains
and that systemd should select the first command on the user's login-shell `PATH`.
Restoring a Mise tool declaration would conflict with that ownership decision.

The installed `systemd.service(5)` manual documents the `|` executable prefix
as invoking the account's default shell,
with `@` additionally enabling login-shell startup.
A disposable user service with the following command completed successfully under systemd `262.1-1.fc45`:

```ini
# ~/temp/agent/rclone-login-path-fixture.service
[Service]
Type=oneshot
WorkingDirectory=%h
ExecStart=|@rclone version
```

Its journal printed `rclone v1.76.0`.
An additional `ExecStart=|@echo LOGIN_SHELL=$$0 BASH_VERSION=$$BASH_VERSION`
reported `LOGIN_SHELL=-/bin/bash BASH_VERSION=5.3.15(1)-release`,
confirming the actual login shell rather than relying on the manager's displayed executable path.
A separate systemd probe running `/bin/bash --login -c 'type -a rclone && exec rclone version'`
listed the global toolchain exposure command before the retired Mise shim
and exited with status `0`.
These probes used a CPU quota of `100%`,
`MemoryMax=256M`,
`TasksMax=64`,
and `IOWeight=10`.

The deployed correction changes the service's executable prefix to `|@rclone`,
preserving its existing bisync arguments,
including `--conflict-resolve newer`.
The current unit recipe is in [the Garage sync record](../handover/garage-file-sync.md).
Tradeoff:
service startup now executes the account's login initialization,
so those startup files must work without an interactive terminal.
`systemd-analyze --user verify` accepted the changed unit.
After `systemctl --user daemon-reload`,
the production service ran from `2026-11-07T10:41:27-05:00` to `2026-11-07T10:41:47-05:00`
and exited with `Result=success` and `ExecMainStatus=0`.
Its journal reported `Bisync successful`,
`20 / 20` transfers totaling `335.743 MiB`,
and `21061 / 21061` checks.
The service is idle after completion;
the hourly timer remains the scheduler for subsequent runs.

No upstream filing is warranted:
this is the previously documented retired-shim failure at a user-service call site,
with no newly established upstream defect.

### `mpm` warns "Unrecognized Linux distribution" on Bazzite

Surface:
any `mpm` invocation on Bazzite
(a Fedora Kinoite derivative,
`/etc/os-release` reports `NAME="Bazzite"`,
observed 2026-10-26 with mpm 8.2.0).

Emitting tool and message:
`mpm`,
printed before the command output while still exiting 0:

```text
Unrecognized Linux distribution: Environment:
  sys.platform:          'linux'
```

Workaround:
none is required;
the toolchain's routes never rely on `mpm`'s platform-manager adapters,
and `mpm installed`,
`mpm outdated`,
`mpm sbom`,
and `mpm restore` all work.
Tradeoff:
`mpm`'s brew,
dnf,
and similar system adapters stay unavailable on unrecognized derivatives,
so a future route that needs one must extend `mpm`'s platform map or call the manager directly.

### Leftover Mise plugins keep `mise self-update` in the toolchain pass

Surface:
`mise self-update` or `mise plugins update` on a machine that still holds
pre-cutover Mise plugins after the toolchain cutover
(observed 2026-10-27 with the `cmake` vfox plugin set that the removed root `cmake = "latest"` declaration pulled in).

Emitting tool and message:
`mise` 2026.10.20,
which updates installed plugins unless `--no-plugins`:

```text
mise ERROR Failed to update plugins: cmake, vfox-cmake, vfox-jdx-vfox-cmake
```

The plugin update's forced checkout then collides with the `git` wrapper's `linked-worktree-only` policy
(`doc/troubleshooting/mise-plugin-update-linked-worktree-guard.md`).

Workaround:
remove the unused plugins
(`mise plugins uninstall --yes cmake vfox-cmake vfox-jdx-vfox-cmake`,
applied 2026-10-27),
or pass `mise self-update --no-plugins`.
Tradeoff:
the recorded rollback path reinstalls plugins on demand,
and a worktree still declaring a plugin-backed tool
(the pre-cutover `tr-*` worktrees carry `cmake = "latest"`) resurrects them,
which brings the failure back while the exposed `git` wrapper predates `monochromatic-git-policy-cli` 0.2.9.

### The trial's cmake and slopo Mise warnings came from the retired `[tools]` block, checked 2026-11-10

Surface:
the cloud trial's runtime installation of 2026-10-16T00:57:05Z,
whose step log is GitHub run 38832349057,
and any later `mise install` against a worktree carrying the pre-cutover tool declarations.

Messages:

```text
mise WARN  preserving unavailable dependency sidecar: dependency sidecar .mise/locks/pipx-slopo/0.9.0: No such file or directory (os error 2); run `mise lock` to repair it
mise WARN  failed to load vfox plugin metadata deps for cmake: runtime error: crates/vfox/src/plugin.rs:357:2: module 'metadata' not found
```

Cause:
both tools were Mise tool declarations of the era,
`cmake = "latest"` at `mise.toml:169` and `"pipx:slopo" = "latest"` at `mise.toml:309` of the trial commit.
`mise.toml` declared them in a `[tools]` block that commit `a5cdc3158d` (2026-10-26)
removed for `doc/decision/chromapm-adoption.md`,
and commit `4cb480344f` deleted `mise.lock`.
The sidecar itself was never tracked:
`git check-ignore --verbose .mise/locks/pipx-slopo/0.9.0/uv.lock` answered `.gitignore:47:locks/`,
so a fresh checkout never had it.
The cmake warning is the same superseded `vfox:cmake` backend recorded in
`doc/troubleshooting/mise-2026-10-19-cmake-lock-resolution.md`.

State now:
`rg '^\[tools\]' --glob '**/mise*.toml'` finds no declaration in the repository,
and neither tool comes from Mise:

- `cmake` is `github:Kitware/CMake@latest` with the `archive` route in `chromapm.plan.jsonc`.
- `pipx:slopo` is `pipx:slopo@latest` with the `mpm-uvx` route in `chromapm.plan.jsonc`.

`mise run chromapm:install` installs both from `chromapm.lock.json` through `mpm-shadow`,
so no Mise lockfile,
no dependency sidecar and no vfox plugin takes part.
Both warnings therefore describe a configuration this repository no longer has;
no lockfile was regenerated and no ignore rule was changed.

### The tool environment named the JDK's version directory, not the JDK, 2026-11-08T16:10:00-05:00

Surface:
`package/music-player/android-app`,
run as `mise exec -- bash -c 'cd package/music-player/android-app && ./gradlew --version'`.

Message:

```text
ERROR: JAVA_HOME is set to an invalid directory: /home/user/.local/share/monochromatic-dev/toolchain/java/temurin-21.0.13+9.0.LTS
```

Cause:
the plan declares `"JAVA_HOME": "java/{version}"`,
and `tool_env.rs` wrote that value as the tool's version directory.
Adoptium's archive unpacks the whole JDK into the release's own folder below it:
`.../java/temurin-21.0.13+9.0.LTS/jdk-21.0.13+9`,
which is the directory holding `bin`,
`conf` and `lib`.
Gradle refuses a `JAVA_HOME` one level above that.

Fix:
`tool_home` in `package/mpm-shadow/cli/src/toolchain/tool_env.rs` writes a directory value as the inner directory
when the value names a directory holding exactly one directory
and that directory holds the tool's first declared program in its own `bin`.
The `bin` requirement keeps a directory that merely holds one package
(`android-sdk/<version>/platform-tools`) from being taken for the home:
on this machine `ANDROID_HOME` keeps the SDK root,
which holds six directories,
and only `JAVA_HOME` moves down one level.
The fragment is rewritten whole from the lock on every full `install`,
so the next `install` of a release carrying this fix writes the right value,
with no re-download of the JDK.

Tests:
`a_tool_directory_that_holds_only_the_unpacked_jdk_exports_the_jdk_directory`
(red before the fix:
the line named `.../java/temurin-21.0.13+9.0.LTS`)
and its control `a_tool_directory_that_is_the_home_itself_is_exported_as_it_is_named`
(`tool_env_tests.rs`).
No release was dispatched from the branch that carries it.

## Rollback path

The adoption decision requires the rollback path to be recorded here
(`doc/decision/chromapm-adoption.md`,
section `Exit and rollback`).

1.  Each migration step lands as its own commit series,
    so `git revert` of the cutover commits restores the Mise-owned toolchain
    (`[tools]`,
    `mise.lock`,
    and the `mise.lock` CI scrapers) without touching task,
    `[env]`/`[vars]`,
    or secret behavior.
2.  With `[tools]` and `mise.lock` back,
    `mise install` and `mise upgrade` provision tools again.
    `mise run` task behavior never changed across the migration,
    so tasks run in both states.
3.  `mpm`-side removal is `mpm`-side:
    delete the restore manifest (`mpm.packages.toml`),
    the manager definitions (`mpm.managers.toml`),
    and the sync entry (`package/file-enforcer/core/src/toolchain/`),
    then reinstall the tools through any manager.

Exercise status:
not yet exercised as of 2026-10-26.
The removal gates of `doc/planning/mise-removal-coverage.md` require the
rollback path to be exercised before the Mise files are deleted at the removal endpoint,
and this entry records the exercise when it runs.

## Verification

The migration's verification gates
(`doc/planning/previous-tool-manager-toolchain-migration.md`,
section `Verification`) are:

1.  `mise run chromapm:list` clean on a machine after a sync.
2.  A disposable home (`mktemp -d`,
    `HOME=` and `XDG_DATA_HOME=` overrides,
    container with 2 GiB and 2 CPUs) syncs the Linux x64 slice,
    then runs one TypeScript task,
    one Rust task,
    and one lint task through `mise run`.
3.  `mpm installed` and `mpm outdated` list the manager-backed tools.
4.  No synthetic host load,
    and every probe reports the command,
    working directory,
    and exit status.

## What does not work

- Restoring every entry through `mpm restore` alone:
  MPM drops restore versions for some managers
  and cannot express Rust components and targets,
  Cargo features,
  postinstall links,
  per-tool OS filters,
  release-tag pins,
  or Android SDK components
  (`doc/research/mpm-run-capabilities.md`,
  `doc/troubleshooting/previous-tool-manager-manager-extensibility.md`).
  The confirmed per-family routes
  (`doc/planning/previous-tool-manager-toolchain-migration.md`,
  section `Routing (user-confirmed 2026-10-26)`) cover those entries;
  that is the adopted design,
  not a migration workaround.
- Running the sync entry without Node:
  `node package/file-enforcer/core/src/toolchain/sync.ts` is TypeScript executed by an already-present `node`.
  Node and Mise stay the manually installed bootstrap prerequisites.
  The sync then stages `bin`
  (a standalone release binary,
  SHA-256 checked against the release `checksums.txt` values),
  `uv`,
  and `mpm`
  (the PyPI wheel `meta-package-manager` 8.2.0,
  SHA-256 checked against PyPI's published digest,
  installed with `uv tool install`).

## Upstream filing decision

Nothing to add upstream from this record.
The external-tool gap that shaped the composition
(restore version drops and the bounded TOML manager definitions) carries its own audit and filing decision in
`doc/troubleshooting/previous-tool-manager-manager-extensibility.md`.
This file records no new external-tool defect,
so there is no new-issue draft here.

## `mise run sync:files` cannot find `file-enforcer` (seen 2026-11-25T18:18:47-05:00)

Symptom,
from `mise run sync:files` in the main checkout:

```text
[//:sync:files] $ file-enforcer write
sh: line 1: file-enforcer: command not found
[//:sync:files] ERROR task failed
```

What was on disk at the time:
the binary existed at
`~/.local/share/monochromatic-dev/toolchain/cargo-monochromatic-file-enforcer-cli/0.1.3/monochromatic-file-enforcer-cli-0.1.3-x86_64-unknown-linux-gnu/file-enforcer`,
`~/.local/share/monochromatic-dev/toolchain/bin/` held no `file-enforcer` entry (it did hold `watchexec`),
and `mise exec -- sh -c 'command -v file-enforcer'` printed nothing.

Workaround used that day:
run that binary by its full path (`file-enforcer check` worked and listed the drift).
Root cause not investigated;
`mise run chromapm:install` is the repository's repair route and was not tried.

## Related records

- `README.md`,
  section `Initial setup`:
  the live provisioning and inventory commands.
- `doc/planning/mise-removal-coverage.md`:
  ownership rows,
  parity gates,
  and the removal endpoint.
- `doc/planning/previous-tool-manager-toolchain-migration.md`:
  the interface spec and verification gates.
- `doc/troubleshooting/mise-rust-components.md`,
  `doc/troubleshooting/mise-cargo-backend-needs-rust-installed.md`,
  and the other provisioning-half `doc/troubleshooting/mise-*.md` records:
  historical Mise-era tool provisioning,
  kept as written.
