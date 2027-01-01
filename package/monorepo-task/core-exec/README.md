# @monochromatic-dev/monorepo-task-core-exec

CLI utilities for task orchestration:
a command executor with `allowFailure` support,
a file append helper,
a make-style dependency checker,
a `tsrs` wrapper that filters `node_modules` diagnostics,
an `oxlint` wrapper that augments diagnostics while preserving every finding and exit status,
a `pnpm` wrapper that filters known-benign workspace cycle warnings,
the pull-or-build step for the Playwright container image,
the runner of the lock's `chromapm`,
and the daily update of every lock,
which checks only what the update moved and the packages depending on it,
rechecks the failed packages recorded on this machine,
runs every Rust check weekly,
and opens a fix-forward issue for each package it newly breaks.

## What it does

The commands typed in these recordings are `task-command`,
`task-append`,
`task-depends` and `task-daily-update-status`,
the package's bin names;
each scenario's shell start-up maps them to bundles built from the same entries.
The recordings use invented files and names.
The daily update status recording uses labelled stand-ins for `systemctl` and `systemd-analyze`
and an invented Git repository at `~/Projects/update-demo`;
its answers are sample data.

Wrap a command that fails and control its exit status:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/monorepo-task/core-exec/asset/readme/task-command-exit-status-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/task-command-exit-status-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/task-command-exit-status-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/task-command-exit-status-in-zsh-still-light.svg">
<img src="asset/readme/task-command-exit-status-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: task-command runs a failing command, prints its output and exit status 3, then runs it with --allowFailure and exits 0.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/monorepo-task/core-exec/asset/readme/task-command-exit-status-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/task-command-exit-status-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/task-command-exit-status-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/task-command-exit-status-in-bash-still-light.svg">
<img src="asset/readme/task-command-exit-status-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: task-command runs a failing command, prints its output and exit status 3, then runs it with --allowFailure and exits 0.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/monorepo-task/core-exec/asset/readme/task-command-exit-status-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/task-command-exit-status-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/task-command-exit-status-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/task-command-exit-status-in-fish-still-light.svg">
<img src="asset/readme/task-command-exit-status-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: task-command runs a failing command, prints its output and exit status 3, then runs it with --allowFailure and exits 0.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/monorepo-task/core-exec/asset/readme/task-command-exit-status-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/task-command-exit-status-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/task-command-exit-status-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/task-command-exit-status-in-pwsh-still-light.svg">
<img src="asset/readme/task-command-exit-status-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: task-command runs a failing command, prints its output and exit status 3, then runs it with --allowFailure and exits 0.">
</picture>
</a>

</details>

Each picture opens the recording in a player where you can pause,
seek and copy the text.

Append lines to an existing file:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/monorepo-task/core-exec/asset/readme/task-append-lines-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/task-append-lines-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/task-append-lines-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/task-append-lines-in-zsh-still-light.svg">
<img src="asset/readme/task-append-lines-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: task-append adds one line and then two lines to notes.md, and cat shows all four lines.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/monorepo-task/core-exec/asset/readme/task-append-lines-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/task-append-lines-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/task-append-lines-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/task-append-lines-in-bash-still-light.svg">
<img src="asset/readme/task-append-lines-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: task-append adds one line and then two lines to notes.md, and cat shows all four lines.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/monorepo-task/core-exec/asset/readme/task-append-lines-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/task-append-lines-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/task-append-lines-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/task-append-lines-in-fish-still-light.svg">
<img src="asset/readme/task-append-lines-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: task-append adds one line and then two lines to notes.md, and cat shows all four lines.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/monorepo-task/core-exec/asset/readme/task-append-lines-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/task-append-lines-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/task-append-lines-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/task-append-lines-in-pwsh-still-light.svg">
<img src="asset/readme/task-append-lines-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: task-append adds one line and then two lines to notes.md, and cat shows all four lines.">
</picture>
</a>

</details>

Run a command when a source file is newer than its output,
and skip it when the output is fresh.
What the command prints is hidden when it succeeds and shown when it fails,
so the word `built` does not appear:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/monorepo-task/core-exec/asset/readme/task-depends-only-when-stale-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/task-depends-only-when-stale-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/task-depends-only-when-stale-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/task-depends-only-when-stale-in-zsh-still-light.svg">
<img src="asset/readme/task-depends-only-when-stale-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: head shows src/memo newer than dist/memo, task-depends runs a copy command and hides its output, and a second verbose call reports the output is fresh and skips the command.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/monorepo-task/core-exec/asset/readme/task-depends-only-when-stale-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/task-depends-only-when-stale-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/task-depends-only-when-stale-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/task-depends-only-when-stale-in-bash-still-light.svg">
<img src="asset/readme/task-depends-only-when-stale-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: head shows src/memo newer than dist/memo, task-depends runs a copy command and hides its output, and a second verbose call reports the output is fresh and skips the command.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/monorepo-task/core-exec/asset/readme/task-depends-only-when-stale-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/task-depends-only-when-stale-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/task-depends-only-when-stale-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/task-depends-only-when-stale-in-fish-still-light.svg">
<img src="asset/readme/task-depends-only-when-stale-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: head shows src/memo newer than dist/memo, task-depends runs a copy command and hides its output, and a second verbose call reports the output is fresh and skips the command.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/monorepo-task/core-exec/asset/readme/task-depends-only-when-stale-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/task-depends-only-when-stale-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/task-depends-only-when-stale-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/task-depends-only-when-stale-in-pwsh-still-light.svg">
<img src="asset/readme/task-depends-only-when-stale-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: head shows src/memo newer than dist/memo, task-depends runs a copy command and hides its output, and a second verbose call reports the output is fresh and skips the command.">
</picture>
</a>

</details>

Read the daily update's state from the service manager and the repository's history.
The command prints nothing when all is well;
otherwise it says what is wrong and how to repair it.
In this repository it runs as `pants --no-pantsd run //:chromapm.update.daily.status`:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/monorepo-task/core-exec/asset/readme/daily-update-status-timer-off-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/daily-update-status-timer-off-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/daily-update-status-timer-off-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/daily-update-status-timer-off-in-zsh-still-light.svg">
<img src="asset/readme/daily-update-status-timer-off-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: cat shows the invented lock file and git log shows one commit, then task-daily-update-status reports that the daily update timer is off and prints the command that restores it.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/monorepo-task/core-exec/asset/readme/daily-update-status-timer-off-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/daily-update-status-timer-off-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/daily-update-status-timer-off-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/daily-update-status-timer-off-in-bash-still-light.svg">
<img src="asset/readme/daily-update-status-timer-off-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: cat shows the invented lock file and git log shows one commit, then task-daily-update-status reports that the daily update timer is off and prints the command that restores it.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/monorepo-task/core-exec/asset/readme/daily-update-status-timer-off-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/daily-update-status-timer-off-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/daily-update-status-timer-off-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/daily-update-status-timer-off-in-fish-still-light.svg">
<img src="asset/readme/daily-update-status-timer-off-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: cat shows the invented lock file and git log shows one commit, then task-daily-update-status reports that the daily update timer is off and prints the command that restores it.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/monorepo-task/core-exec/asset/readme/daily-update-status-timer-off-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/daily-update-status-timer-off-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/daily-update-status-timer-off-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/daily-update-status-timer-off-in-pwsh-still-light.svg">
<img src="asset/readme/daily-update-status-timer-off-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: cat shows the invented lock file and git log shows one commit, then task-daily-update-status reports that the daily update timer is off and prints the command that restores it.">
</picture>
</a>

</details>

## Processor allowance

`src/processor-allowance.ts` reads the smallest finite cgroup v2 `cpu.max` quota of the process and every cgroup above
it,
caps it at the affinity mask and returns at least one processor.
The root `BUILD` variable `processor_allowance` imports it for the fanout and test-file runner,
and the generated `BUILD` files embed that variable.
`src/processor-allowance.unit.test.ts` covers the quota,
fallback and malformed-file cases.

## A limit for each test file

`src/root-unit-test-discovery.ts`,
behind every package's `test.unit` and the root `//:test.unit`,
gives each test file the limit in `src/run-one-test-file-under-a-limit.ts`,
where the measurement behind it is written.
A file past it is ended with everything it started,
named,
its output printed again,
and the other files go on.
Each file is named when it starts and when it ends,
with the seconds it took,
and the files still running are named while the run lasts.
A file with `.expensive.` in its name has no limit,
because ending one can leave a rented machine running.

- A file that ends by itself while processes of its own still run has them ended,
  and a line says so.
- A process a file started outside its process group is left running;
  the run stops reading its output after a short wait and says so.
- `MONOCHROMATIC_TEST_FILE_LIMIT_MILLISECONDS` replaces the limit,
  for a run made slow on purpose.
  The `test.unit` tasks pass no such variable on,
  so it works only when the program is started directly.
- A run killed with `SIGKILL` cannot end the files it started.

## Preparing the closure check's package prerequisites

`src/prepare-rust-closure-packages.ts` prepares the package folders whose closure check needs more than the Ubuntu
packages in `RUST_UBUNTU_PACKAGES`:

```bash
node package/monorepo-task/core-exec/src/prepare-rust-closure-packages.ts package/ide/app package-paused/terminal/app
```

It reads each folder's `monochromatic-lint.prerequisites.jsonc` and acts only on the kinds no Ubuntu package provides.
`ide-runtime-artifacts` writes the placeholder runtime and crate-license artifacts that the IDE's `build.rs` embeds for
`cargo check` on a GitHub Actions runner (`GITHUB_ACTIONS=true`) only;
without that variable it writes nothing and ends red with a sentence naming the IDE's `runtime` and `notices` tasks,
because `target/crate-licenses.json` is shared by debug and release builds.
The placeholder files say so in their notices and never replace artifacts that are already present.
`libghostty-offline-inputs` checks the Zig version `chromapm.lock.json` pins is on `PATH`
(`repo-tools-setup` installs that archive on a GitHub runner and `chromapm` installs it on a developer machine),
says how to install it when it is missing,
runs `cargo fetch --locked` for the package,
then runs the package's Ghostty offline-input fetch task.
The fetch task reads `cargo metadata --locked --offline`,
which exits 101 on an empty Cargo cache,
so the fetch task runs after `cargo fetch --locked` instead of relying on a warm cache.
A `rust-target` entry adds its target from the lock to the locked toolchain with `rustup target add --toolchain`.
Every other folder gets no command and one line saying nothing was prepared for it.
Each successful folder prints its preparation seconds;
a failed command stops the program with that command's status.

The test `src/prepare-rust-closure-packages.unit.test.ts` injects the command runner and environment,
and uses a disposable checkout,
showing the commands each folder receives and that a failed command ends the program red.

## Fetching locked Rust dependencies together

`pants --no-pantsd run //:fetch.rust-dependencies` overlaps up to four directories on the same Cargo home.
Every directory still gets one `cargo fetch --locked`.
An explicit directory list replaces discovery.
With no list the task finds every tracked `Cargo.lock`.
Only `--host-only` adds `--target host-tuple`.
The lint task passes its selected directories without `--host-only`,
because the closure check reads the dependencies of other targets too.

`pants --no-pantsd run //:lint.monochromatic-lint` calls the same module from its body instead of depending on the fetch task.
Its inputs pick the lock directories through `src/lint-monochromatic-lint-rust-locks.ts` and
`src/lint-monochromatic-lint-path-walk.ts`.
No path argument selects every tracked lock,
because the linter walks the whole tree.
A path selects only the `.rs` files the linter reads from it.
Each file's nearest `Cargo.toml` and nearest `Cargo.lock` name the lock directory to ask for,
so paths without Rust select none.
Modes that read no file (`--rules`,
`--init`,
`--print-config`,
`--stdin`,
help or version),
or a refused command line,
also select none.
The selection mirrors the linter's own intake:
explicit files by extension,
directories under Git's ignore sources and the linter's `--ignore-pattern` and `--ignore-path` exclusions,
and unmatched globs as globs.
It does not read the linter's configuration ignores,
so a directory whose only Rust files its configuration ignores can still ask for that package's lock.
The closure check still skips those files and reports nothing for them.
Status:
unapproved and non-final,
written by the round of 2026-12-17,
no review by another vendor has read it.

A busy package cache can still make Cargo wait.
The task keeps Cargo's own cache locking and does not copy the cache or start a new download for a retry.
A process that cannot start counts as a failed directory.
The remaining directories still run.
The final error names all failed directories in input order,
even when they finished in a different order.

### Measurements at 2026-12-13T13:33:33+00:00

Codex checked the old task at `f14d60ab5f` and the task merged in `34cabe73ab`.
Both ran against the same disposable copy of the four tool packages and their path dependencies.
Both used the same warm Cargo home with the network disabled.
A separate system call trace confirmed that both tasks passed the target and lock flags to Cargo
and used the same package cache lock.
Every measured call checked that the four lockfiles kept their original digests.

The elapsed time ratios include `mise` startup and the installed Cargo wrapper.
Six interleaved comparisons for each mode used each ordering of the original task,
a repeat of the original task and the changed task.

- For all targets the changed task took a median 0.747 times the original time
  (0.713 to 0.761).
  Repeating the original took 0.990 times the original (0.962 to 1.009).
- For the host only the changed task took a median 0.716 times the original time
  (0.704 to 0.728).
  Repeating the original took 1.002 times the original (0.912 to 1.030).

The initial measurement isolated the Cargo fetches from the task runner.
With four fetches at once and a shared cache the median ratios across seven comparisons were
0.519 for all targets (0.425 to 0.551) and 0.437 for the host only (0.424 to 0.462).
This was the widest overlap measured on those four packages.
Neither measurement predicts a cold download or an update of the entire repository.

### Lock selection measurements at 2026-12-16T23:02:47-05:00

Three interleaved rounds compared `pants --no-pantsd run //:lint.monochromatic-lint` on this branch with the same task at branch
base `b5cbaa5b799`.
Both used a disposable checkout with the same warm Cargo home and shared package target links.
All runs used one systemd scope with `CPUQuota=300%`,
`MemoryMax=8G` and `TasksMax=4096` while other sessions loaded the host.
The spread below includes that host load.
The baseline fetches all 44 tracked lock files because its dependency task runs before selection.
The time is wall-clock seconds from the old Mise runner,
with status 0 for the path cases and status 1 from pre-existing findings for the whole-repo case.

- One Markdown file (`package/wg/cli-quicker-exempt/README.md`):
  new asked for no lock file (fetch log:
  no lock files selected;
  nothing fetched);
  base asked for all 44 tracked lock files (fetch log:
  fetched 0 and left 44 of 44 alone).
  Ratios new/base were 0.770,
  0.663 and 0.563 (median 0.663,
  range 0.563 to 0.770).
- One Rust package (`package/wg/cli-quicker-exempt`):
  new asked for 1 lock file (its own package lock),
  base asked for all 44 tracked lock files.
  Ratios new/base were 2.360,
  1.758 and 0.864 (median 1.758,
  range 0.864 to 2.360).
  The host load reversed the expected direction in some pairs,
  and the lock-count change is the reliable result at this cache temperature.
- Whole repository (no path;
  a scratch config with `rust/avoidable-closure` severity `off` so the run finished):
  both arms asked for all 44 tracked lock files,
  as expected because the linter walks the whole tree.
  Ratios new/base were 0.452,
  2.917 and 0.837 (median 0.837,
  range 0.452 to 2.917).
  A default-config whole-repo run reached package/ide/app's closure check and did not finish within 15 minutes under
  the host load,
  so no default-config whole-repo time is claimed.

## Checking the tagged rules

`pants --no-pantsd export-codegen //:lint.agents-rules` runs `src/lint-agents-rules.ts` over `AGENTS.md`,
`.agents/skills/*/SKILL.md`,
and the Markdown under `package/` whose file is a `README.md` or sits below a `doc/` folder.
A rule is a `[A-Z0-9]{3}:` line at column zero outside a code fence,
with continuation lines to the next blank line or heading.
The check reports duplicate codes,
malformed or misplaced code lines,
codes the forbidden-strings appendixes reserve or reject,
and every rule over the 200-grapheme-cluster RLM limit.
`RLM` counting skips the code prefix,
line indentation and Markdown link destinations,
keeps titles and inline code,
and counts Unicode extended grapheme clusters with `Intl.Segmenter`.
A violation that has to wait can be listed in `KNOWN_VIOLATIONS` in `src/agents-rules-types.ts`;
the list is empty.
The task exits 1 only for a violation outside that list.
Status:
unapproved and non-final,
written by the round of 2026-12-16,
no review by another vendor has read it.

## Orchestration regression tests

The root [`BUILD`](../../../BUILD) defines `buildAndTest`.
With explicit test paths,
it builds each owning package that has a `build` target
and runs the requested files through `src/root-unit-test-discovery.ts`.
For example,
`pants --no-pantsd run //:buildAndTest -- package/monorepo-task/core-exec/src/depends-exec.unit.test.ts`
exercises the command executor.

`src/dprint-toml-inline-table.unit.test.ts` runs the shared dprint configuration
through the real `dprint` binary on a multi-line TOML 1.1 inline table and on a
single-line inline table with a trailing comma,
and keeps a doubled-comma case as the rejected control.

`src/package-tasks-that-read-the-built-copy-build-it-first.unit.test.ts` was removed on 2026-12-19,
and the packages named in its `GUARDED_PACKAGES` list no longer declare a build step on any test task
([the owner's answer](../../../doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md#unit-tests-read-the-build-and-a-test-task-builds-nothing)).
Unit tests import the built `dist`,
`//:buildAndTest` builds and then tests,
and a test task builds nothing
([the testing skill](../../../.agents/skills/testing-practices/SKILL.md#test-framework)).
A package that reads its own built output is built before its tests by the caller or by `//:buildAndTest`.
The guard's report of how many tasks outside its list read built files without building first went with the guard.

`src/package-declared-imports.unit.test.ts` checks that every tracked source import
names a module its owning package manifest declares.
`src/workspace-import-built-output-sites.unit.test.ts` checks that every cross-package
workspace import names a source path rather than built output,
leaving the two documented fuzz sidecars out.
`src/package-declared-dependencies-have-references.unit.test.ts` checks that no installed
dependency declaration is absent from every tracked file of its package.
`src/pnpm-filter.unit.test.ts` checks the pnpm cycle-warning filter,
including the plain `[WARN]` prefix pnpm 12 writes and several semicolon-separated loops on one line.

```sh
# Repository root
pants --no-pantsd run //:buildAndTest -- package/monorepo-task/core-exec/src/build-and-test.unit.test.ts
```

## Pants goal and target compatibility

`src/pants-goal-target-compatibility.unit.test.ts` scans every tracked live page,
rule file,
unit template,
workflow and source string and fails when a `pants` command pairs `export-codegen` or `run`
with a concrete target whose committed `BUILD` entry has a kind that goal does not take.
Target kinds are read from the `BUILD` files,
never from a list of targets in the test;
historical records,
paused and deprecated packages,
fixtures and generated bundles keep their wording.
The test checked the repository's live scope on 2026-12-20:
it found 76 mismatched commands,
in pages and source strings including the linter's closure messages and the git wrapper's e2e notes,
and corrected them before the guard passed.

Pants 2.34.0 itself cannot be made to fail the misuse through a setting.
Its installed `pants/backend/codegen/export_codegen_goal.py` returns `ExportCodegen(exit_code=0)`
after logging `No codegen files/targets matched` when no target has a matching codegen source;
the `export-codegen` goal exposes no options,
and the global `--unmatched-cli-globs` option applies only to files and globs given on the command line.
The installed release's `run` goal does exit 1 when given an `adhoc_tool`,
with `NoApplicableTargetsException` naming the target types it accepts.
A check in this repository could make `export-codegen` exit nonzero only by wrapping `pants` on the
PATH or by shipping a Pants plugin that overrides the goal;
neither is small compared with this guard,
so both were left out.

## Binaries

### task-command

Wraps command execution to work around task runner limitations where tasks with
`allowFailure: true` can't be dependencies.
Controls exit codes while preserving all output and errors.

```sh
# Exit with the command's exit code
task-command -- oxlint

# Always exit with 0 regardless of command result
task-command --allowFailure -- oxlint
task-command -a -- oxlint

# Execute through the shell (enables pipes, &&, etc.)
task-command --shell -- "echo hello && echo world"
task-command -s -- "echo hello && echo world"

# Set a timeout in milliseconds
task-command --timeout 5000 -- npm test
task-command -t 5000 -- npm test

# Combine flags
task-command -a -s -- "oxlint && dprint check"
```

The `--` separator is required to distinguish script flags from command arguments.

### task-append

Appends text lines to a file.
Validates that the target file exists and has write permissions before appending.

```sh
# Append a single line
task-append "new line" --to output.md

# Append multiple lines as separate arguments
task-append "line 1" "line 2" "line 3" --to output.md

# Short flag
task-append "new line" -t output.md
```

### task-depends

Make-style dependency checker that replaces mise's built-in `depends`.
Runs the command only when dependencies are stale,
and collapses command output
(hidden on success,
shown on failure).

Both `-s` and `-o` accept file globs or `sh:` prefixed shell commands.
`sh:` commands must output a parseable timestamp on stdout
(`Infinity`,
`-Infinity`,
unix epoch,
or a date `Date.parse` accepts,
including ISO 8601 and legacy forms such as `March 1, 2024`).
Non-zero exit codes are errors,
not silent staleness signals.

Nothing waits forever.
Every `sh:` item and `sh:` time strategy is ended after `--query-timeout-seconds` (default 60),
and the command after `--` is ended after `--command-timeout-seconds` (default 3600;
a provisional value).
Both accept fractions of a second.
An ended child is a failure with exit code 1,
and the message names the bound and the option that changes it.
The child runs in its own process group and the whole group is killed,
so a pipeline leaves no member behind.
A stop signal also ends the whole group,
and task-depends waits for it to leave before ending with that signal.
The glob reads of `-s` and `-o` run inside task-depends itself and have no bound of their own.

```sh
# File-based: run build only when sources changed
task-depends -s "src/**/*.ts" -o "dist/**/*.js" -- pants --no-pantsd export-codegen //:build

# Command-based gate: rebuild container only when image is missing
task-depends -s "sh:echo Infinity" -o "sh:podman image exists img && echo Infinity || echo -Infinity" -- podman build .

# Timestamp from command: use git commit time as source mtime
task-depends -s "sh:git log -1 --format=%ct" -o "dist/**" -- pants --no-pantsd export-codegen //:build

# Catch missing outputs in mixed lists with oldest strategy
task-depends --output-time-strategy oldest -s "src/**" -o "dist/**" -o "sh:curl -sf localhost/health && echo Infinity || echo -Infinity" -- pants --no-pantsd export-codegen //:build

# With verbose logging
task-depends -v -s "src/**" -o "dist/**" -- pants --no-pantsd export-codegen //:build

# Allow command failure
task-depends -a -s "src/**" -o "dist/**" -- pants --no-pantsd export-codegen //:build

# Longer bounds for a slow probe and a long build
task-depends --query-timeout-seconds 120 --command-timeout-seconds 7200 -s "src/**" -o "sh:slow-probe" -- pants --no-pantsd export-codegen //:build
```

### task-tsrs

Wrapper for `tsrs` that cleans stale incremental caches and
filters out diagnostics originating from `node_modules/` paths.

**Incremental cache cleanup.
** The shared tsconfig sets `composite: true`,
which implies `incremental: true`.
This is intentional;
`composite` provides valuable constraints
(rootDir defaults to the tsconfig directory,
all source files must be matched by `include`,
and `declaration` defaults to true).
However,
The TypeScript 7 `--build` mode has a cache invalidation bug
([#2666](https://github.com/microsoft/typescript-go/issues/2666))
where stale `.tsbuildinfo` files cause false negatives after dependency updates.
To work around this,
`task-tsrs` deletes all `dist/**/*.tsbuildinfo` files
before each invocation,
forcing a clean check every time.

**`node_modules` diagnostic filtering.
** JSR packages ship `.ts` source files instead of `.d.ts` declarations.
TypeScript's resolver prefers `.ts` siblings over `.js` exports,
and `skipLibCheck` only covers `.d.ts` files.
This causes `tsrs --build` to type-check JSR package source under the consumer's tsconfig,
producing false positives
(e.g. `noUncheckedIndexedAccess` violations in `@jsr/zod__zod`).
The wrapper drops diagnostic lines whose file path contains `/node_modules/`
along with their continuation lines (indented context lines),
and exits 0 when only `node_modules` errors were found.

A compiler crash,
silent nonzero exit,
or unfamiliar remaining output preserves the failing process status.
Suppression requires that the existing filter actually removed known diagnostics;
only blank stdout lines and emitted-file `TSFILE: ` metadata may remain.
A Rust panic from `tsrs` writes `thread 'tsrs' ... panicked at ...` to standard error and exits 5;
the wrapper keeps that status (see `doc/troubleshooting/tsrs-rust-panic-exits-as-not-implemented.md`).
`test:tsrs-failure` verifies the built wrapper through disposable compiler processes,
including a simulated Rust panic that creates no actual thread pressure.
`test:tsrs-filter` runs the real-`tsrs` CLI integration tests alone,
excluded from `test:unit` by `.expensive.` because they spawn real compiler processes
and can be flaky under parallel load.
The push check `expensive-unit-tests` runs it in the list `src/expensive-unit-test-files.ts` names,
with the bash-poke terminal suite and the whole daily update path,
when a push changes what those packages read and on the daily schedule:

```sh
pants --no-pantsd export-codegen //package/monorepo-task/core-exec:test.expensive-unit-tests
```

The explicit list names no file under `package/mvm/cli` or `package/llm/image-diff`:
the three billed machines those files rent and the paid embedding APIs that one calls stay off a GitHub runner,
and each active expensive file the check leaves out stands there with its reason.

```sh
# Default: runs tsrs --build with filtering
task-tsrs --build

# Forward any tsrs arguments
task-tsrs --build --noEmit
task-tsrs --noEmit -p tsconfig.json

# Without arguments, defaults to --build
task-tsrs
```

**`TSRS_SINGLE_THREADED` requests TypeScript single-threaded mode.
**
When set to a truthy value,
the wrapper injects `--singleThreaded` unless the caller already passed it.
The root `pants --no-pantsd export-codegen //:lint` fanout sets this env var beside `OXLINT_THREADS`,
so package-local `lint:types` tasks do not stack TypeScript 7 worker pools on top of the packages Pants runs in parallel.
Values `0`,
`false`,
`no`,
and `off` opt out.

See `TROUBLESHOOTING.typescript.md` section "JSR packages ship `.ts` source files that `skipLibCheck` cannot skip" for the full root cause analysis.

### task-playwright-image

Makes the Playwright container image available locally;
it is what `pants --no-pantsd export-codegen //:prepare.playwright` runs.
CI publishes `playwright.Dockerfile` as `ghcr.io/aquaticats/monochromatic-playwright:<tag>`,
where `<tag>` is the first 16 hex digits of the SHA-256 of the file
(`.github/workflows/playwright-image.yml`,
`doc/runbook/publish-playwright-image.md`).
The command,
run from the repository root,
computes the same tag and then:

- keeps a local `monochromatic-playwright:<tag>` as it is,
- otherwise pulls the registry image and names it `monochromatic-playwright:<tag>` and `monochromatic-playwright`
  (the name the Playwright tasks run),
  but only when `podman info` reports `linux/amd64`,
  the platform CI publishes,
  because podman pulls a single-platform image of another platform with exit 0 and only a warning,
- and when the pull fails,
  or the machine reports another platform or none,
  prints why on one line and builds `playwright.Dockerfile` locally with the same two names.

Podman's own output stays hidden;
a failure prints the reason,
and the local build's output when that fails too,
and exits 1.
Any edit of `playwright.Dockerfile`,
comments included,
changes the tag.

```sh
# Repository root
task-playwright-image
```

### playwright-image.yml start check

`.github/workflows/playwright-image.yml` starts the image it built before it pushes it
(`src/playwright-image-start-check.ts`,
and `src/playwright-image-start-check-inside-the-image.ts` inside the container):
the pinned bun and `npx` answer,
and Chromium,
Firefox and WebKit each open a page and read it.
What it needs,
what a failure means and how to run it on a local image:
`doc/runbook/publish-playwright-image.md`.

### task-chromapm

The root `chromapm:*` tasks use the Node entry in `src/chromapm.ts`.
It walks up to the nearest `chromapm.lock.json` and reads the `chromapm` row.
The entry and its helpers use Node built-ins so they work before the workspace dependencies are installed.

The bootstrap checks `.cache/chromapm-bin/chromapm` and the complete version folders
below the project and account install roots.
A completed version has a regular `.chromapm-installed` marker.
The newest version at or above the lock wins.
When a newer version runs,
the diagnostic names the lock and the command that updates it.

If no installed copy qualifies,
the task fetches the locked archive for this platform,
checks the SHA-256 and publishes a complete installation.
A platform without an archive row can use a sufficiently recent executable from PATH.
A failed checksum stops the command before it starts the downloaded program.

The task passes the arguments and exit status through.
Its own diagnostics go to standard error,
so consumers of `bin --json` can read standard output directly.

```sh
task-chromapm install --lockfile-only --frozen-lockfile --offline
```

See [the package manager reference](../../chromapm/cli/README.md) for command and layout details.

### task-daily-update

The daily update of the toolchain locks and the dependency locks,
and the report of what it breaks.
`pants --no-pantsd run //:chromapm.update.daily` runs it once;
the systemd user timer installed by `pants --no-pantsd run //:chromapm.timer.install` runs it every day.

The order of its steps,
the failure rules,
the measured caps and the check bounds are in
`doc/planning/toolchain-always-latest.md` ("The daily update" and "Checking every package after the update").
The unit starts `node` with `src/daily-update.ts` itself.
Before any step the update puts the checkout's own folders in front of the `PATH` it inherited,
reading them once from `<checkout>/.chromapm/environment.list`,
the list `chromapm install` writes from `environment.folders` in `chromapm.plan.jsonc`
(`package/chromapm/cli/README.md`,
"Folders a checkout adds to PATH").
The shared reader (`@monochromatic-dev/environment-checkout-folders-on-search-path`,
`src/search-path-with-checkout-folders.ts`) keeps the list's order,
leaves out a folder the checkout does not hold,
passes over a line that is absolute,
leaves the checkout or holds a colon,
and keeps each entry once.
A checkout without the list was not installed with a chromapm that writes it,
and the error names `pants --no-pantsd run //:chromapm.install`.
The update reads the list once before its steps,
so a list that its own `chromapm install` step writes anew during the run changes no step's `PATH`.
It adds no other variable.
`RUSTUP_TOOLCHAIN` comes from rustup's default,
and `JAVA_HOME`,
`ANDROID_HOME` and `ANDROID_SDK_ROOT` come from the account through the user manager.
The Gradle checksum write runs on a rented machine,
where `mvm run-commit` exports those variables from the lock;
its local `write-library-checksums --list-moved` reads none of them,
so a computer whose account does not set them yet still runs the daily update.
An installed unit from before this change still starts the removed environment launcher and fails,
so run `pants --no-pantsd run //:chromapm.timer.install` from the main checkout to write the new unit again.
The run lock `.cache/chromapm-daily-update.lock` is kept only so two updates never run at once and no run waits for another;
the Git wrapper does not read it,
and a merge lands on the branch while an update runs.
Before the update writes or commits a file,
it reads the branch's head and the file again and hands the base,
the merged branch and its own work to a three-way merge,
so an entry a merge added stays;
a conflict refuses the group and puts the branch's own text back without losing the merge.
The journal names the commits that landed on the branch during the run,
not made by the update,
and the notification or issues written that night name them too,
so a check that turned red is not blamed on the update alone.
The controls are `src/daily-update-merge-guard.unit.test.ts`.
The timer install renders the service's `CPUQuota` from the installing machine's thread count less four
(`CPU_QUOTA_SPARE_THREADS` in `src/daily-update-cpu-quota.ts`),
so the cap follows the machine instead of the typed `200%` that issue 7117 measured throttled while the host was mostly
idle;
`MemoryMax`,
`TasksMax`,
`TimeoutStartSec`,
`IOWeight` and `Nice` keep their measured values.

One group writes the Gradle builds' files of library checksums
([the program](../../gradle/write-library-checksums/README.md)).
It does nothing on a night when each build's library declarations are those its file names a digest of.
Otherwise,
because writing a file builds its project,
`src/write-gradle-checksums-on-a-rented-machine.ts` builds it on a rented machine,
with `mvm --backend beam run-commit`,
in a second checkout of the pushed commit under `.cache`,
brings the written files back and commits only them.
On 2026-12-25 a Beam machine of 8 vCPUs and 16 GiB,
with nothing prepared,
wrote both builds' files in 494 seconds,
the same bytes as the committed ones,
at a published rate of 0.072 USD an hour.
It waits up to ten minutes for the commit to be pushed,
and up to thirty for room on Beam.
It runs before the dependency locks,
and a failure in it lands nothing and holds back no other group.
A library whose content changed under the same version is such a failure.

After the groups have committed,
the update renews the mvm images and removes expired cloud images.
For each image-keeping backend (`libvirt`,
`podman`,
`gcloud`,
`beam`) that this machine can use,
it releases the checkout's run lock and starts `mvm --backend <kind> update --only-what-changed`
in a transient user unit named `mvm-daily-image-update-<kind>.service`,
with `--collect`,
the lowest bake priority from `package/mvm/cli/src/priority-of-an-image-bake.ts`,
a four-hour `RuntimeMaxSec`,
and the repository as its working directory.
The unit runs `src/daily-update-image-unit.ts`
and the daily update does not wait for it.
A backend whose command,
`/dev/kvm` or stored cloud credentials are absent is left out with one journal line,
not an error.
A failure to start a unit,
and a failure record a unit left beside the daily update's state files for the next run,
are kept in the run's problems and do not change its exit status.
The record keeps when its run started and ended and the last standard-error line that is not a download progress line,
bounded to `IMAGE_UPDATE_FAILURE_REASON_CHARACTERS`,
and the next run's problem names the local time it ended,
that line as the reason from that run,
and the bounded `journalctl` command that shows that run's journal.
A record written before those fields existed is still read and reported in its old words.
A night that moved no lock still calls `mvm update --only-what-changed`,
because expired cloud images still have to go.
The controls are `src/daily-update-image-updates.unit.test.ts`,
`src/daily-update-image-unit.unit.test.ts`
and the whole-path fixture in `src/daily-update-whole-path.expensive.unit.test.ts`.

A machine with no machine-global toolchain is not a failed update:
when the machine-global plan is not beside its lock,
the machine-global group runs no step and writes one journal line naming the missing plan,
and the run goes on to the groups after it.
A throw anywhere in a group is that group's failure and nothing else:
nothing from the group lands,
its files go back to the state read before it began (a file that was not there is removed again),
the notification names the group,
the groups after it run,
and the exit status is the failed-group status.
A step whose command failed opens one issue in this repository,
labeled `needs-triage`,
or comments on the open issue carrying the same hidden failed-step marker instead of opening a second one.
The issue names the group and step,
the failed command,
its exit status and the last lines of its output;
a night that cannot publish it keeps it for the next run as a pending issue.
The run still does its other steps and lands what it can,
then exits 1 so `systemctl --user status toolchain-daily-update` shows the unit failed.

A package whose exact version a `patchedDependencies` entry of `pnpm-workspace.yaml` names is held at that exact version
for the dependency update through a temporary `overrides` entry written before pnpm runs and lifted afterwards.
The update reports the held package,
the patch key and file that hold it and that moving past the patched version would leave its patch unused,
and records the first night of the hold in the same hold record a peer conflict uses;
the rest of the dependency update goes on and the lock lands.
The controls are `src/daily-update-patch-hold.unit.test.ts`.

The repository toolchain group writes two files from rows of `chromapm.lock.json` in the commit that lands the lock,
because neither of them can read the lock where it is used:
the Dylint library's `rust-toolchain.toml` (`src/rust-toolchain-file.ts`)
and `playwright.Dockerfile`'s bun pin (`src/playwright-dockerfile-bun-pin.ts`).
The Playwright image file sits at the repository root,
so a Docker build of it has no `COPY` step that could read the lock,
and its `ARG BUN_VERSION`,
`ARG BUN_SHA256_LINUX_X64` and `ARG BUN_SHA256_LINUX_ARM64` restate the lock's `bun` row:
a night that moves bun rewrites those three lines and nothing else of the file,
and a night bun stands still leaves the file byte for byte.
The owner chose that the update writes them on 2026-12-07
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "The owner's answers on `playwright.Dockerfile`"),
with the cost that option names:
a merge of such a commit publishes a new image tag,
because `playwright-image.yml` tags the image by the file's own digest.
The dependency group also rewrites `sandbox-deps.json` after the lock and install are final,
through `pants --no-pantsd export-codegen //package/monorepo-task/pants-build:write.sandbox-deps`,
so the Pants sandbox manifest lands in the same commit
as a lock move and is restored with the lock when a later step fails.
The dependency group also rewrites `playwright.Dockerfile`'s `FROM` line in the commit that lands the Playwright move in
`pnpm-lock.yaml` (`src/playwright-dockerfile-image-pin.ts`):
the line names the Playwright version the lock resolves and the digest the image registry answers for that release's
`-noble` multi-platform manifest list.
When the lock keeps the version the line already names,
nothing is written and no registry request is made.
When the registry has no image for the moved version yet or does not answer,
the command says so,
leaves the line alone and ends successfully so the night goes on;
the next night tries again.
The owner chose this on 2026-12-15
(`doc/decision/owner-answers-of-2026-12-15-the-backup-client-dead-issues-the-documentation-pass-the-watcher-fix-and-a-cpu-sign.md`,
section "The daily update moves the Playwright image"),
with the same cost that a merge of such a commit publishes a new image tag.
A file whose line for one of the three bun arguments is absent or present more than once is refused with a sentence
naming the file and the line,
and that night writes nothing of it rather than half of it;
`src/playwright-dockerfile-bun-pin.unit.test.ts` and `src/playwright-dockerfile-image-pin.unit.test.ts` check all of
this,
and `src/root-build-file-toolchain.unit.test.ts` and `src/playwright-image-version.unit.test.ts` are the checks that
fail when the file's values stop matching the locks.
Status:
unapproved and non-final,
written by the round of 2026-12-07,
no review by another vendor has read it.

The dependency group answers one conflict that must not cost the night:
when a pnpm command fails with `ERR_PNPM_PEER_DEP_ISSUES`,
the update reads pnpm's block,
puts the package it names as standing at a version back to the version the lock's own `catalogs.default` record holds,
retries that command once,
and writes the declared value back,
so the packages that can move land and the lock keeps the family where it was.
Since 2026-12-06 a step whose retried command went through is reported as a step that went through,
and the hold's sentence is the night's only word about it.
The hold is a retry and never a landed pin:
the next night's update tries the move again with nothing to delete.
What it held is said once in the journal,
in the notification and in the commit body,
with the packages,
what each of them needs,
and what would end the hold;
`.cache/chromapm-daily-update-holds.json` keeps the night a hold started,
and a night that held nothing deletes it.
A conflict that names no package the lock records a catalog version for,
or no catalog entry to put back,
fails the command that met it and says why,
and the group then does what its remaining steps decide.
Since the update installs again from the lock a failed step put back
(`src/daily-update-run-steps.ts`),
the tail of such a night reads the version that lock names rather than the one the failed resolution left installed,
so the night can land where it once failed whole.
`src/daily-update-peer-hold.unit.test.ts` runs the night the 2026-11-30 journal captured,
over a scripted pnpm that answers the way pnpm 12 does;
the record of the conflict itself is `doc/troubleshooting/the-daily-updates-dependency-group-fails-whole-on-one-peer-conflict-luma-gl-10-against-deck-gl-9-4.md`.

The toolchain group answers a lookup that failed for one tool while the rest of the plan moves:
a plain `chromapm update` keeps the row the lock already holds for each tool it cannot look up,
moves every other tool,
writes the lock and ends `3`
(`package/chromapm/cli/README.md`,
"A tool whose lookup fails is held",
and "Exit codes").
The step reads that status and the `held` lines and nothing else,
so the night's report is read from the command's standard output,
which is where `chromapm` writes it (`notices::report` in `package/chromapm/cli/src/notices.rs`):
Pants logs a target's standard output to its own standard error as an `INFO` chunk and writes its lifecycle
lines around it,
so the command runner recovers that standard output from the `INFO` chunks and drops the lifecycle lines,
and a night run through Pants is read whole.
A night that held a tool lands the lock it wrote as a whole success does,
the install and the rest of the step run,
GitHub's checks are read,
and the night is not counted failed.
The owner reads each held tool's id and the reason the command printed,
once,
in the notification and the issue the night opens,
while the journal carries the night whole every time.
The first night a tool is held opens one issue,
titled `toolchain update held <tool id>`,
labeled `needs-triage`,
whose body carries the hidden line `<!-- toolchain-daily-update held=<tool id> -->`,
and a night that meets the same hold comments on that issue instead of opening another:
the tracker keeps the first night,
no file of the run does,
and a tool held in both the repository's lock and the machine-global one has one issue.
A held tool the lock has no row for leaves the plan ahead of the lock,
and `chromapm install` refuses exactly that and names `chromapm update <id>` for it;
the refusal is the hold's echo,
so the update says so and the lock still lands,
and every tool that moved is installed on the next night whose lookup of the held tool succeeds.
A night whose lookups all failed is not a hold of each tool:
with no network the command keeps every entry whose request names one exact version without a lookup and holds every
other tool,
so every tool line says `held` or `pinned`,
and the update tells that night as the step's failure,
once,
with no tool named as held and no issue opened,
because naming two hundred tools would say less than naming the one event.
A line of a `held` report that the update cannot read is named to the owner whole,
and the night is counted as one whose report it read only in part,
never as a clean night.
That holds for every line that reached the target's standard output,
so a task runner that printed its own words there would be named rather than dropped in silence;
only the target's standard error and Pants's lifecycle lines are left out of the reading.
A status `1` still lands nothing from the group and tells the owner as before,
and a status the update does not know is a failure.

The controls are `src/daily-update-toolchain-hold.unit.test.ts`,
which feeds the group captured output adapted to the current names
(`src/daily-update-toolchain-hold-fixture.ts`),
and `src/daily-update-update-report.unit.test.ts`,
whose status control reads `package/chromapm/cli/src/constants.rs` and its README and fails when either disagrees with
the number the TypeScript side carries.

#### Package checks run on GitHub

The update builds and tests no package on this computer.
`.github/workflows/push-checks.yml` checks the push of each commit the update lands,
and a later run of the update reads what it recorded.
GitHub's checks finish after the run that made the commit has ended,
so a run reports what the update's earlier commits came to,
usually the night before's.

- What is read,
  one record for each check:
  `package-tests` (every TypeScript package's build,
  type check and unit tests),
  `rust-lint` (Clippy and rustfmt of every crate),
  and `oxlint-packages` (`lint:oxlint` of every package and the root's own files).
  Each names the packages it found red in its record step,
  which the update reads with the workflow plan's own readers
  (`src/ci-push-checks-records-run-list.ts` and `src/ci-push-checks-records-run-read.ts`).
- A run records its own commits as waiting for each check.
  A later run judges them by the first listed push that holds them
  and whose job recorded a result of its own.
- A package gets an issue when that result names it red
  and the last push from before the update did not.
  A check with no such result yet is looked at again by the next run,
  and the notification says so.
  A package a job had no time left to start is asked of the next push;
  a package whose build cannot run on GitHub's runner is never reported.
- Before an issue opens or a comment is added to an open one,
  the newest finished run with a record of the same check is asked whether the package is still red.
  A passing record there means no issue and no comment,
  and the report names the package as red at one commit and green again at another,
  the journal carrying the same line.
  No later record,
  or one that cannot be read,
  counts as still red;
  when no later finished run recorded the check,
  the issue says so and names the command that runs the check again.
- An open issue with the update's own report marker is closed with a comment naming the newest passing run,
  asking only the check the marker names.
- What waits is in `.cache/chromapm-daily-update-github-checks.json`,
  written by renaming a fresh file into place after the issues are published or kept.
  When it is missing,
  nothing waits;
  when it cannot be read,
  the run tells the owner and judges nothing of what it held.
  A night with nothing waiting reads the open reports with one `gh issue list` call,
  and asks the push runs only when a waiting entry or an open report needs a record.
- Each issue is opened through `gh` in this repository,
  labeled `needs-triage` (`doc/agent/triage-labels.md`).
  It names the update commits,
  what moved in the package's lock,
  in the toolchain lock and in the root of the workspace,
  the lines of the job log that name the package,
  the other commits between the passing push and the red one (the newest twenty by name),
  and the `gh workflow run` command that runs the check again on GitHub.
  An open issue of the same package and check gets a comment instead.
- A `gh` failure is logged with its reason and the issue is kept in
  `.cache/chromapm-daily-update-pending-issues.json` for the next run;
  it never changes the exit status.
- The journal says on every run where the checks run
  and what came of each check's waiting commits.
  The owner gets at most one desktop notification per run,
  and only when there is a problem of the update to tell,
  an issue opened or not published,
  a result still missing,
  or a tool held;
  a clean night notifies nothing.
- The notification is posted through
  [`@monochromatic-dev/desktop-notification-core`](../../desktop-notification/core/README.md)
  on the channel `monochromatic-daily-update`,
  listed in System Settings as "Daily update needs a look".
  It pops up with the icon `dialog-warning`,
  at normal urgency,
  and goes away by itself.
  Its body is the first thousand characters;
  the journal has all of it.
  A notification that cannot be shown is logged with its reason and changes nothing else about the run.
  The posting library is built by `pants --no-pantsd export-codegen //package/desktop-notification/core:build`;
  without it,
  or with one older than its sources,
  the run goes on and nothing may pop up,
  so build it again after its sources change.

When this update committed a `Cargo.lock`,
`src/daily-update-fetch-changed-cargo-locks.ts` runs the direct Node fetch entry once for every committed lock,
so that a later build here needs no network for the new crates.
A fetch compiles nothing.
No committed lock skips the task.
If it fails or times out,
the notification names the command and the packages.
To retry for one package,
run `node package/monorepo-task/core-exec/src/fetch-rust-dependencies-that-are-missing.ts package/git-policy/cli`
with its own directory.

#### The plugin bundles GitHub built

When the commits this run landed moved `pnpm-lock.yaml` or `browserslist-data.lock.json`,
the check phase calls `takePluginBundlesForUpdate` in `src/daily-update-plugin-bundles.ts`.
It looks for a finished `push-checks` run of the last update commit whose `plugin-bundles` step failed,
reading only runs started by `push`,
`schedule` or `workflow_dispatch`,
never a pull request's.
When no run of that commit holds a result,
because a newer push on `main` replaced its waiting run,
it makes a temporary branch at the commit,
starts `push-checks.yml` on that branch with only `checks=plugin-bundles`,
waits for the run within the workflow's own job timeouts,
and removes the branch.
That costs one workflow run for the commit,
with the plan job and the quick job building every bundle because a manual run reads the whole tree,
plus up to the wait bound of the step.

A red run's `plugin-bundles-built` artifact is downloaded into the update's scratch folder through the same artifact
readers the take command uses,
refused whole when a path leaves the committed bundle folders or is not a regular file,
and filtered per plugin.
A plugin is left as it is,
and named in the journal and the notice,
when its own files or a lock file changed since the update commit,
so a newer state on `main` is never overwritten.
A plugin that holds uncommitted changes is left as it is too,
and a commit that is refused puts the files back as they were.
The remaining files are written and committed together with their explicit paths as
`chore(*): daily update of the plugin bundle files GitHub built`.
No bundle is built on this computer.
A missing run,
a missing artifact,
a failed bundle build,
a refused commit or GitHub not answering fails this step
with its reason in the journal and the notice and holds up nothing else the update does.

What no run of the update sees,
and the checks it ran here until 2026-12-25 did:

- the Clippy of `package/music-player/android-app`,
  whose GitHub check keeps no list of red packages;
- a break that shows only with this computer's own tools and system,
  a move of the machine-global toolchain among them;
- a package that breaks only in a later push than the first one that holds the update;
- a result on the night of the update itself.

Tests never reach a real desktop or a real GitHub:
`src/daily-update-github-checks.unit.test.ts` covers what is read and what it opens,
`src/daily-update-plugin-bundles.unit.test.ts` and
`src/daily-update-plugin-bundles-failures.unit.test.ts` cover taking the plugin bundles for the update commit,
`src/daily-update-issues.unit.test.ts` the issue and its publishing,
`src/daily-update-notification.unit.test.ts` hands the notice to a stand-in for the posting library,
whose own tests post on a private bus,
and `src/daily-update-whole-path.expensive.unit.test.ts` runs the real entry point over a disposable repository with
recording stand-ins for `gh`,
`pants` and the compilers,
and a notification service on a private bus,
and fails when the run starts a check.
That suite posts to the notification package's recording service,
so it needs Cargo,
`dbus-daemon` and that package built.
The whole-path suite is opt-in,
so a plain `test:unit` skips it,
and the push check `expensive-unit-tests` runs it with the other slow suites on every daily schedule.

```sh
# Repository root
pants --no-pantsd run //:chromapm.update.daily
pants --no-pantsd export-codegen //package/monorepo-task/core-exec:test.unit
```

#### Installing the timer without reloading the user manager

`pants --no-pantsd run //:chromapm.timer.install` renders both unit files into the account's user unit folder,
verifies them with `systemd-analyze --user verify`,
and enables the timer with `systemctl --user enable --no-reload --now`.
It never runs `systemctl --user daemon-reload`.
A reload of this workstation's user manager once ended the graphical session,
and a manager reads a unit file when it first loads that unit anyway
(`doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`).

When the manager already holds a copy of either unit,
the install clears the service's last run,
stops only the timer,
never the service,
so a daily update pass that is running is not stopped or cut,
and waits up to five seconds until the manager lists neither unit.
When the manager lets go,
the enable starts the files just written.
When it keeps its copy,
the timer is started again if it was active before,
so a pass still runs each day under the copy the manager holds,
and the command reports that copy and when the written files count:
the next boot on an account that lingers,
the next login after every session has ended on one that does not,
or after a reload the person runs.
An account that lingers reads no unit file at a login,
so the report names the boot for it.
That case exits 1,
as do the other unit installs of this repository.
When the timer was not active before,
the install leaves it off and exits 1 with the same explanation.
When the timer was active before and a later step fails,
the timer is started again,
so it is active afterwards.
`--no-enable` writes and verifies the units and asks the manager nothing.

The controls use a stand-in `systemctl` and ask no service manager.
What a manager does with a unit it holds is measured in
`doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`.

Status:
unapproved and non-final,
written on 2026-12-27,
no review by another vendor has read it.

### task-daily-update-status

The daily update's own state as a sentence a session or a person meets,
because a timer left off or a toolchain lock nobody moved is otherwise silent.
`pants --no-pantsd run //:chromapm.update.daily.status` prints it,
and the Claude Code `SessionStart` hook
(`package/claude-code-plugin/session-start-housekeeping`) runs the same entry from source,
so a session starting in this repository reads it without asking.

It is silent when both of its states hold:
the service manager reports the timer enabled and active,
and a daily update commit moved `chromapm.lock.json`
inside the period the timer's own `OnCalendar` and `RandomizedDelaySec` allow.
Otherwise it says which state is broken,
how old the lock is,
and the one command that restores it:

```text
The daily update is not landing: the timer is enabled and active, but the toolchain lock last moved 2 days 4 hours ago (commit 8b6e9c6a33, 2026-11-16T17:05:09.000Z), longer than the timer's own 1 day 2 hours allows.
Restore it with: `systemctl --user start toolchain-daily-update.service`
```

Every read is the program that owns the answer,
and each unread answer is said rather than guessed:

- The timer's state,
  its `TimersCalendar` and its `RandomizedDelayUSec` come from `systemctl --user show toolchain-daily-update.timer`,
  a read-only call.
- The delay is converted to microseconds by `systemd-analyze timespan`,
  so no time span is parsed here.
- The period is the calendar spec systemd normalized plus that delay;
  a schedule this check cannot read as one period is said,
  never approximated.
- The lock's age is read from the repository's history,
  the last commit whose subject is `chore(toolchain): daily update of the repository toolchain lock`,
  because the lock file carries no timestamp.
  A daily run that moved nothing commits nothing,
  so a stale reading can also mean a run that resolved nothing.
- A machine with no user service manager,
  or one where the units were never installed,
  is told what could not be read and is not called faulty.

### task-take-plugin-bundles

Takes the committed bundle files a red `plugin-bundles` run built into the checkout.
`pants --no-pantsd run //package/monorepo-task/core-exec:take.plugin.bundles` runs it;
the package bin is `task-take-plugin-bundles`.
Given a run number it reads that run;
given none it asks GitHub for the newest failed `push-checks` run of the branch checked out.
It refuses a run of another commit unless `--allow-another-commit` is given.
It takes only a run that a push,
a schedule or a manual start began,
never one of a pull request:
anybody can open one from a branch of any name,
and these files run on the computer that takes them.
It downloads the run's `plugin-bundles-built` artifact into a temporary folder under `${HOME}/temp/agent`,
refuses the whole write when any artifact path leaves the checkout's committed bundle folders,
writes only those files at their repository-relative paths,
prints `Wrote <path>` for each,
and commits nothing.
A run without the artifact,
or a branch with no failed run,
is refused with its reason.
The run number reaches `gh` as one argument,
never through a shell.
Its logic is in `src/take-plugin-bundles-logic.ts`,
`src/take-plugin-bundles-command-line.ts`,
`src/take-plugin-bundles-run.ts`,
`src/take-plugin-bundles-programs.ts`,
`src/take-plugin-bundles-failed-run.ts`,
`src/plugin-bundles-built-artifact.ts` and `src/plugin-bundles-artifact-files.ts`;
the controls are in `src/started-take-plugin-bundles.unit.test.ts`.

```sh
pants --no-pantsd run //package/monorepo-task/core-exec:take.plugin.bundles -- 123456
pants --no-pantsd run //package/monorepo-task/core-exec:take.plugin.bundles
```

### task-oxlint

Wrapper for `oxlint` that augments diagnostics with extra guidance from `oxlint-augment.ts`.
The repository runs lint through this wrapper,
so the Pants `lint.oxlint` target is the consumer boundary that matters.
The wrapper never removes diagnostics or converts Oxlint failures to success.

```sh
# Type-aware lint from the shared config (what the Pants lint.oxlint target runs)
task-oxlint

# Auto-fix
task-oxlint --fix

# Any oxlint arguments are forwarded
task-oxlint src/
```

Several behaviors differ from invoking `oxlint` directly.
They are intentional;
this list exists so they are not mistaken for bugs.

**`--fix` loops until the tree reaches a fixpoint instead of running one pass.
** Oxlint applies at most one fix per overlapping byte region per pass
and does not re-lint the file it just rewrote,
so a fix that uncovers a fresh fixable violation would wait for the next invocation.
`--fix` therefore repeats the pass:
each one runs `oxlint --fix`,
then a plain lint of the result as the convergence oracle,
because a `--fix` pass reports through neither its exit code nor its stdout whether it changed a file.
Two oxlint invocations per pass is roughly double the work of a single pass;
the documented baseline already accepts running `--fix` twice.
The loop stops at the first of:
an oracle with no diagnostics,
an oracle whose output stopped changing,
an oracle that returned to a state two or more passes old,
an execution failure,
or `MAX_AUTOFIX_PASSES` (`8`) passes.
The two non-convergence endings print a warning on standard error,
so a run that ends there is not mistaken for a clean fix:

```text
[task-oxlint] autofix oscillates between two states after <passes> passes; two rules' fixes conflict, so this cannot converge. Fix the rule conflict or disable one rule's autofix.
[task-oxlint] reached 8 autofix passes without converging; remaining diagnostics may be incomplete
```

The diagnostics finally printed,
and the exit status,
come from the last oracle lint,
or from the failing run when oxlint could not run at all,
so every violation a pass left behind appears as it stands.
Only `--fix` starts the loop;
`--fix-suggestions` and `--fix-dangerously` without it stay single-pass,
because the oracle is not verified to track suggestion-applied changes
and behavior-changing fixes should not be iterated on their own.

**Forces `--format=default`.
** The wrapper prepends `--format=default` unless the caller passes an explicit `--format` or `-f`.
Oxlint's piped default reporter is not stable across versions.
The guidance injector needs graphical diagnostic boundaries to place notes beside their matching findings.
Consequently,
`task-oxlint` uses the graphical reporter even when piped,
while an explicit format always wins.
Non-graphical formats may not receive added guidance,
but their diagnostics and exit status still pass through unchanged.

**`OXLINT_THREADS` overrides thread count.
**
When set,
the wrapper injects `--threads <value>`.
oxlint ignores `RAYON_NUM_THREADS`,
so this env var is the only way to pin threads without editing every call site.

**The type-aware backend is `tsrs-lint`.
** The wrapper sets `OXLINT_TSGOLINT_PATH` to the repository's `node_modules/.bin/tsrs-lint`
unless the caller already set that variable
(`src/oxlint-type-aware-backend-path.ts`).
The variable keeps Oxlint's historical name even though its value now names `tsrs-lint`.

**A crashed analysis child or a file without semantic evidence fails the run.
** Oxlint's type-aware pass runs helper programs beside itself:
`tsrs-lint`
for the `typescript/*` rules,
and the TypeScript 7 API server a JavaScript plugin reaches through `tsrs/sync`.
Both are Rust programs,
so a panic inside one prints a Rust panic report and kills an analyzer while Oxlint itself carries on
and exits on the diagnostics the survivors produced.
The `prefer-readonly-parameter-type` rule also warns
`semantic evidence unavailable for <file>: <reason>: SemanticBridgeError: ...`
and skips a file when the bridge cannot answer for it.
A run like either case looks clean and is not.
The wrapper reads the crash report the dying child writes to the inherited standard error
and reads those unavailable-evidence warnings from standard error
(`src/oxlint-semantic-evidence-loss.ts`),
then throws one `UnjudgedAnalysisError` after forwarding Oxlint's own output,
so the task fails and names every file whose evidence was lost.
Recognition needs the Rust panic header (`thread '<name>' ... panicked at <location>:`) together with
the panic hook's backtrace note or stack backtrace marker,
so output that merely mentions a panic is not treated as a crash.
Go panic recognition was removed when `oxlint-tsgolint` left the repository,
because no Go analysis child remains in an Oxlint run.
A warning whose reason is `project-not-found` is a known state of a good run,
for example a standalone script outside every configured project,
and is left out so that a package whose only semantic warning is that one stays green.
Every pass forwards Oxlint's own output first,
so the findings that did survive are still shown.
A `--fix` run is judged by its final convergence pass:
a crash or lost evidence in an earlier pass that the final pass does not repeat goes unreported.

### task-pnpm

Wrapper for `pnpm` that filters known-benign workspace cycle warnings.
Runs `pnpm` with all provided arguments,
captures stdout and stderr,
and removes the cyclic workspace dependencies warning only when every loop it names
passes through a development dependency,
read from the member packages' own manifests in `src/pnpm-output-filter.ts`.
pnpm writes several loops on one line separated by semicolons,
and the filter reads both the plain `[WARN]` prefix pnpm 12 writes and the older formed prefix.
A warning with a loop that keeps no development dependency,
and a warning naming a package whose manifest cannot be read,
passes through,
and all other output and the command's exit status are unchanged.

```sh
# Any pnpm arguments are forwarded
task-pnpm install
task-pnpm install --frozen-lockfile
```

## Starting a program from a workflow step

Every step that `.github/workflows` and `.github/actions` run as one `node` command is a program in `src/`,
and each one starts the programs it needs through `src/github-actions-step-support.ts`.
`runProgram` passes a program on a POSIX host straight to `spawn`,
as the shell steps it replaced did.
On Windows,
`spawn` without `shell` starts only a `.exe` or `.com` image,
so a `.cmd` or `.bat` shim on `PATH` such as `pnpm.cmd` ended the step with `spawn <program> ENOENT`
(`doc/troubleshooting/node-spawn-cannot-start-a-windows-cmd-shim.md`).
`src/github-actions-step-support-windows-program.ts` therefore resolves the program along `PATH` and `PATHEXT`,
starts a native image directly,
and starts a batch shim through `cmd.exe` with the batch-file quoting
`src/github-actions-step-support-windows-quoting.ts` holds.
The quoting and the lookup take the platform as an argument,
so `src/github-actions-step-support-windows-program.unit.test.ts` exercises the Windows rules,
it reaches through the built `testing-step-support.mjs` seam,
on this Linux and macOS host.
Status:
unapproved and non-final,
written by the round of 2026-12-18,
citing no owner acceptance and no review by another vendor.

## Release step programs

The steps of `.github/workflows/ide-release.yml` that decide something are programs in `src/`,
one command per step,
and each program's header lists the variables and arguments it reads.
They import only `node:` modules and their sibling files.

A release workflow of another product can run these as they are:

- `src/detect-release-from-cargo-version.ts`:
  reads one Cargo package's version,
  which is `MAJOR.MINOR.PATCH` or `MAJOR.MINOR.PATCH-alpha.N`,
  compares it with the version before a push,
  and writes `should_build`,
  `dry_run`,
  `version`,
  `tag` and `tag_exists`.
- `src/check-runner-architecture.ts`,
  `src/free-runner-disk-space.ts` and `src/record-rust-toolchain-of-container-image.ts`.
  `free-runner-disk-space.ts` removes only the named folders the machine has;
  a folder it lacks is named and left alone.
- `src/check-tracked-files-unchanged.ts`,
  `src/check-program-version-line.ts`,
  `src/check-shared-libraries-and-glibc-floor.ts` and `src/write-license-notices-of-program.ts`.
- `src/write-release-checksums.ts`:
  refuses any other set of files than the ones named and writes `SHA256SUMS`.
- `src/create-github-pre-release.ts`:
  creates the pre-release with every file of `assets/` in one call,
  or prints the command in a dry run.

The archive packaging,
archive check and checksums rules are shared by the products:
`src/product-release-layout.ts` names each product's program,
package folder,
launcher entry,
archive files and install notes,
and `src/ide-release-package.ts` and `src/ide-release-check-archive.ts` take the product as an argument.
The products' entry programs are `src/ide-release-archive.ts`,
`src/system-monitor-release-archive.ts`,
`src/browser-selector-release-archive.ts` (`package` and `check`),
`src/write-ide-release-notes.ts`,
`src/write-system-monitor-release-notes.ts` and `src/write-browser-selector-release-notes.ts`.
The product release notes of the IDE,
the system monitor and the Browser Selector share
`productReleaseNotes` and `productReleaseNotesOfText` in `src/ide-release-notes.ts`,
each with its own text file.

A job that runs a program on the runner's own Node may import nothing that needs Node 24:
the Ubuntu 24.04 runner images carry Node 22,
which cannot parse `await using` and has no `Error.isError`.
`record-rust-toolchain-of-container-image.ts`,
`check-shared-libraries-and-glibc-floor.ts` and `ide-release-archive.ts` import such a module,
so they run after the step that installs the pinned Node.

Status:
unapproved and non-final,
written on 2026-12-24,
citing no owner acceptance and no review by another vendor.

## Site publish step programs

The steps of `.github/workflows/site-publish.yml` that decide something are programs in `src/`,
one command per step,
and each program's header lists the variables it reads.
They import only `node:` modules and their sibling files,
so a job runs them with no dependency installed.

- `src/site-publish-stamp-build.ts`:
  refuses any commit input but the full hash of a commit on `origin/main`,
  checks it out,
  and writes `commit` and `build`.
- `src/site-publish-create-release.ts`:
  makes the release of the built site,
  with the archive,
  `SHA256SUMS` and its signature in one `gh release create`;
  the signing key and its passphrase reach `gpg` through standard input.
- `src/site-publish-wait-for-origin.ts`:
  asks the origin's `site-build.json` every 20 seconds for up to 20 minutes until it names the build.

`src/site-publish-build-id.ts` holds the shape of a build id,
and `src/site-publish-origin-wait.ts` the wait itself,
which the tests run with short times.
The tests are `src/site-publish-*.unit.test.ts`.
A test that runs the real `gpg` from the disposable step runner would fail on a machine whose AppArmor profile
for `gpg` leaves out the runner's scratch folder,
so the release step's tests stand `gpg` in.

Status:
unapproved and non-final,
written on 2026-12-24,
citing no owner acceptance and no review by another vendor.

## The shared setup action

Status:
unapproved and non-final,
written by the round of 2026-12-24,
citing no owner acceptance and no review by another vendor.

`.github/actions/pants-setup` runs one program,
`src/pants-setup.ts`,
once for each step,
with the step's word:

- `versions`:
  the Node and pnpm versions,
  from the action's inputs or else `chromapm.lock.json`.
- `node`:
  Node's archive,
  checked,
  unpacked and put on `PATH`.
- `pnpm`:
  pnpm,
  in npm's global folder,
  with its commands `pnpm`,
  `pn`,
  `pnpx` and `pnx`.
- `pants`:
  the Pants binary,
  on Linux and macOS,
  with the workspace's `node_modules/.bin`
  and the [`pants` command guard](#the-pants-command-guard) searched first.
- `install` and `install-filtered`:
  `pnpm install --frozen-lockfile`,
  of the whole workspace or of the selected part.

### What each download is checked against

Nothing is unpacked,
run or put on `PATH` before its check passed.

- Node,
  pnpm and Pants of the pinned versions on Linux and macOS:
  the address and SHA-256 in `chromapm.lock.json`.
- Node on Windows,
  which the lock records no archive for,
  and a Node version the `node-version` input names beside the pinned one:
  the `SHASUMS256.txt` of that release.
  It comes from the server the archive comes from,
  so it catches a damaged download and not a replaced one.
- pnpm on Windows,
  and a version the `pnpm-version` input names beside the pinned one:
  `npm install --global`,
  which checks the registry's own integrity value.

The four pnpm commands are one binary that reads the name it was started by:
`pnpx` and `pnx` run `pnpm dlx`.
Each name is therefore a hard link to the binary;
a symbolic link to `pnpm` under another name acts as `pnpm`.

### What the program may import and where it must be checked out

The first two steps run on the Node the runner image carries,
from source.
The images of 2026-12-24 carry 22.23.5 to 24.24.0,
by the `Node` line of each image's page in [actions/runner-images](https://github.com/actions/runner-images),
all of which strip types.
The program imports only `node:` modules and files of `src/`.

A job that checks out only part of the repository must therefore include `package/monorepo-task/core-exec/src`.
`src/every-checkout-before-pants-setup-holds-its-programs.unit.test.ts` holds every workflow to that
and runs the program from a checkout holding that folder alone.
On 2026-12-24 no workflow runs that suite,
so the rule is checked only where somebody runs it.

### What zizmor no longer sees

The writes to `GITHUB_PATH` and the `npm install` happen inside the program,
where zizmor does not look,
so a run of zizmor without findings says nothing about them.
What the program puts into an address,
a folder name,
a step output or `PATH` it checks first:
a Node or Pants version names one release,
a pnpm version is a version or a tag,
and a folder is one absolute path on one line.
`src/pants-setup.unit.test.ts` holds these.

## Installing locked Cargo tools through cargo-binstall

Status:
unapproved and non-final,
written by the round of 2026-12-29,
citing no owner acceptance and no review by another vendor.

`repo-tools-setup` and the music-player notices action install their locked Cargo tools through `cargo-binstall` 1.31.0,
in `src/repo-tools-setup-cargo-installs.ts` and `src/music-player-notices-action.ts`.
Both call `runCargoBinstall` in `src/cargo-binstall-run.ts`.

A failed transfer is asked again under the shared policy of
[`@monochromatic-dev/download-retry-core`](../../download-retry/core/README.md):
`DOWNLOAD_RETRY_COUNT` retries with pauses that start at `DOWNLOAD_RETRY_DELAY_SECONDS` and double.
The step warns before each retry,
echoing `cargo-binstall`'s own output as it arrives,
and the last failure ends with that output and status.
Only a failed transfer is asked again:
words reqwest prints for a failed request or broken body,
with `cargo-binstall`'s status 76 or 94,
identify it,
while a missing crate version,
a wrong checksum or a refused signature ends at once.
`src/cargo-binstall-run.unit.test.ts` covers each case with a stand-in `cargo-binstall` and hands in the wait.

## The Namespace machine setup action

Status:
unapproved and non-final,
written on 2026-12-26,
citing no owner acceptance and no review by another vendor.

`.github/actions/namespace-machine-setup` runs one program,
`src/namespace-machine-setup.ts`,
which does nothing and prints that on any runner whose name does not start with `nsc-`.
On a Namespace machine it gives the job what a GitHub machine has and what the cache volume keeps:

- `caches` (`true` by default):
  checks `/cache` and its free room.
  When it is missing or below the minimum,
  one warning line names the missing volume or room and the job continues without the cache.
  Otherwise it bind-mounts `.cargo/registry`,
  `.cargo/git`,
  `.cargo/build` and `.local/share/pnpm` from `/cache` into the runner's home folder,
  binds the file `/cache/.cargo/file-times.json` onto `<home>/.cargo/file-times.json`,
  and binds the checkout folder `package/ide/app/target` from `/cache/workspace/package/ide/app/target`
  because the IDE's test and window tasks override `CARGO_BUILD_BUILD_DIR` there.
  It writes `$RUNNER_WORKSPACE/.cargo/config.toml` with
  `[build] build-dir = "<home>/.cargo/build/{workspace-path-hash}"`,
  `[build] fingerprint = "content"` and `[unstable] checksum-freshness = true`.
  `checksum-freshness` alone does nothing:
  Cargo selects content fingerprints only when `build.fingerprint` also names `content`,
  and files a build script names keep mtime comparison.
  It clears the build folder,
  the IDE target folder and the file-time list when the marker `.namespace-toolchain` names another toolchain than the one
  `chromapm.lock.json` records,
  so the volume holds one generation.
- `containers` (`false` by default):
  installs `podman`,
  `crun`,
  `fuse-overlayfs`,
  `uidmap`,
  `passt` and `slirp4netns` beside the base packages `ninja-build` and `strace`,
  creates `/dev/net/tun` as character device 10:200 with mode 0666,
  and prints one warning line naming `namespace-features:container.privileged=true` when the device cannot be made.
- Always:
  gives a job without `XDG_RUNTIME_DIR` the folder `/run/user/<uid>` and appends the variable to `GITHUB_ENV`,
  and installs `ninja-build` and `strace`.

The machine runs a job in a container.
Without `container.privileged=true` neither `bwrap` nor a container build works in it
(run 51946432103);
with it all but two of the crates' tests pass there that failed without:
`orca_firefox_browser` of `nested-wayland-session/cli` and `du_total` of `search-shadow/cli`
(run 51947658861).
It has no `pwsh` and no systemd;
the image `ubuntu-24.04-systemd` has a user manager
(run 51938253248),
and only `cargo-shadow/cli` and `pi-shared/subagent-driver` ask for one.

`namespacelabs/nscloud-cache-action` is not among the actions the repository allows;
bind mounts of folders below `/cache` do the same.
A job on such a machine gets a token for the owner's Namespace account.
A runner profile limits what it may do
(`access_level`,
set with `nsc github profile update --spec_file`),
a label cannot.
[An unknown feature name is ignored][namespace-features-unknown],
so a job checks for what it asked for.

The file-time list at `<home>/.cargo/file-times.json`,
beside the Cargo build folder,
records for every tracked checkout file its path,
the Git content id from `git ls-files --stage -z`,
and the time that content was first seen on the volume.
When a job starts,
a file whose path and content are listed keeps the listed time,
any other tracked file gets the present time and its new entry,
and files gone from Git leave the list.
So unchanged content is never newer than a build that has seen it,
and changed content is newer than every build,
even for a crate an intermediate run did not build and for an older commit after a newer build.
A volume that holds builds with no list or a broken list counts as empty:
the builds and the IDE target folder are removed and a fresh list is written.
The list is cleared whenever the build folder is.

The list is true only while every job that builds on a volume also keeps it.
A branch that began before the list existed runs a setup without it,
and would leave builds of its contents beside a list that does not know them:
`main` could then take such a build for its own.
So the volumes with a list have names of their own,
`push-checks-<check>-with-file-times`,
which such a branch does not ask for.
A change of what the list means gives the volumes a new name again.
A new name costs a day of slow runs:
[a volume lies on the computer whose job wrote it][namespace-volumes] and spreads to the others job by job,
and a machine on a computer without it starts with an empty one.
A volume reaches the next job about a minute after the one that wrote it;
a job before that starts with an empty one.
After the rename of 2026-12-26 that met 10 of the next 14 Rust jobs,
where 3 of 18 had been empty before.
So rename only when the old builds would be wrong,
and release the old name with `nsc volume release <name>`.

After the job installs its system packages,
the watched system library folder `/usr/lib/x86_64-linux-gnu`
is treated as one more list entry whose content id is the hash of its sorted entries and their sizes,
and `sudo touch` gives it the listed time when that content is unchanged or the present time when it changed.
Cargo takes the newest time of everything below such a folder,
and an install writes small caches into folders below it,
so whatever is newer than the listed time gets that time too.
This keeps `yeslogic-fontconfig-sys` and any other build script that watches a system folder
from rerunning after an unchanged install.

### What decides whether a crate is built again

- Cargo's own sources use content fingerprints because the configuration sets
  `[build] fingerprint = "content"` under the nightly-only checksum freshness feature,
  so touching an unchanged file does not rebuild its crate.
- Build-script `rerun-if-changed` paths always use mtimes,
  and Cargo reruns a build script only when a watched path is newer than its last output.
  The file-time list makes unchanged tracked files keep a time from before that output,
  and gives changed files and the changed system folder the present time.
- The checkout's commit time takes no part:
  a cache volume can hold a build newer than the commit a later job checks out,
  and a changed file from that older commit still gets the present time and rebuilds.

Measured over all crates,
a second run compiled 77 crates where the first compiled 8,164,
and took 9.5 minutes (runs 52023140444 and 52019543841),
where a run with a full cache had taken 17.
The window apps' tests took 163 seconds at most where they had taken 387 with an empty volume
(runs 52027759717 and 52026220416).

What breaks it:

- a cache volume with builds but no list,
  or a broken list,
  which the action treats as empty and therefore rebuilds everything once;
- a toolchain change,
  which clears the build folder,
  the IDE target folder and the list;
- a build script that watches a path outside the tracked files and the watched system folder,
  such as an environment variable or a generated file whose mtime changes every job;
- a step after this action that rewrites tracked source files,
  giving them a time newer than the cached build outputs.

Its tests,
`src/namespace-machine-setup.unit.test.ts`,
run the program from source with stand-in programs for `sudo`,
the privileged commands it starts and `df`,
so no mount or package is touched.

## The build and test steps of an npm publish

The workflow offers every workspace package that is not private,
and `src/npm-publish-offers-every-public-package.unit.test.ts` fails when its list says otherwise.
npm takes a package from the workflow only once the package's trusted publisher names it
([the first publish](../../../doc/runbook/publish-npm-package-first-time.md)).

`src/npm-publish-build.ts` builds the chosen package through its `build` target,
and does nothing for a package that declares none:
its sources publish as they are.

`src/test-packed-npm-package.ts` runs in the pack job of `.github/workflows/npm-publish.yml`,
after the tarball is packed and before it is uploaded as an artifact.

- What runs:
  every target named `test` or `fuzz`,
  alone or followed by a dot,
  that Pants lists for the package's folder and its sidecars such as `<name>.fuzz`,
  so a new test target is run without anyone naming it here.
  A package with none fails.
- A `fuzz` target gets the smoke budget `push-checks.yml` gives it,
  not the campaign's default.
- Browser and end-to-end test files of those folders run through the root `//:test.browser` and `//:test.e2e` tasks,
  unless a package declares its own target of that name.
  Before the browser task it builds what `playwright/test-harness.html` imports
  and the sidecars' `bundle` targets.
- What it runs against:
  the package's `dist/` folders are replaced with the ones in the tarball,
  and compared with them again after every task,
  because a task may rebuild the package and may write only the same bytes.
  A package with no `build` target has no `dist/`:
  every file of its tarball but the manifest has to be the folder's,
  before the first task and after every one,
  and the license `pnpm pack` takes from the repository's root has to be that one.
  The tarball's manifest is not put in place:
  it drops the `./ts` entries the repository's own imports use,
  and the pack job's tarball inspection and smoke test check it.
- The Playwright tasks run in the repository's image under Podman,
  so the runner pulls it first.

Run it on a checkout after packing:

```sh
# from the repository root; it replaces package/logger/core/dist with the packed files
env NPM_PACKAGE=logger/core NPM_PACK_DIR=/path/to/npm-pack RUNNER_TEMP=/path/to/scratch node package/monorepo-task/core-exec/src/test-packed-npm-package.ts
```

## The cache prune and Kotlin linter publish steps

`.github/workflows/cache-prune.yml` runs `src/cache-prune.ts`.
The families and the rule of what stays are in `src/cache-prune-rules.ts`;
[the caching decision](../../../doc/decision/ci-caching.md) says why.
It asks GitHub through `gh`,
so its tests put a stand-in `gh` on `PATH`.
A dry run still reads the real listing.

`.github/workflows/kotlin-linter-publish.yml` runs these:

- `src/detect-kotlin-linter-version-bump.ts`:
  writes `should_publish` and `version`.
- `src/validate-kotlin-linter-central-bundle.ts`:
  checks the signed bundle with the JDK's `jar`.
  It compares the checksum files with the staged artifacts and the names in the bundle;
  it does not read the bytes inside the bundle.
- `src/upload-kotlin-linter-to-maven-central.ts`:
  uploads the bundle and waits for Sonatype.
  Its tests replace `fetch`;
  only a real release shows that Sonatype accepts the request.

Every program here imports only `node:` modules and sibling files that do.
The tests of these programs run with the package's `test.unit`,
which the push checks run for a change of this package.

Status:
unapproved and non-final,
written by Claude on 2026-12-24,
citing no owner acceptance and no review by another vendor.

## The `pants` command guard

Status:
unapproved and non-final,
written by Claude on 2026-12-24,
citing no owner acceptance and no review by another vendor.
Why it exists:
[a Pants command that would run nothing is refused](../../../doc/decision/a-pants-command-that-would-run-nothing-is-refused.md).

`pants export-codegen` on a `run_shell_command` or `system_binary` target runs nothing and exits 0.
`src/pants-command-goal-guard.ts` ends such a command with status 2 and the `pants run` command to use instead,
and becomes Pants for every other command.
It runs from source before any dependency is installed,
on Node 22.18 or later.

### How it is found

`src/on-search-path-before-the-locked-pants/` holds one link,
`pants`,
to the program.
The daily update puts that folder before the locked tools on its steps' `PATH`,
through the folder list `chromapm install` writes (`<checkout>/.chromapm/environment.list`,
from `environment.folders` in `chromapm.plan.jsonc`).
The checkout's `PATH` lists that folder before the locked tools,
and the `pants` step of `.github/actions/pants-setup` puts it before the downloaded Pants.
The folder holds nothing else,
so it hides no other program.
The package declares no `pants` bin:
publishing it must not install a `pants` command.

Which shells find it differs on a development computer.
chromapm's shell hook composes `PATH` with the folders in the declared order after `cd`.
The shell activation files that `file-enforcer` used to write (`.cache/path.bash`,
`.cache/path.fish`) are left as they were in an existing checkout and are no longer generated;
where a shell still sources one,
it appends a folder only when it is absent,
so a shell whose `PATH` already holds `.cache/chromapm-bin` gets this folder behind it and keeps running Pants directly.
It finds the guard once it starts from a `PATH` without the checkout's folders,
as a new login does.

### What it refuses

A command is refused when all of these hold,
read from the command line and the committed `BUILD` files:

-   `export-codegen` is its only goal.
-   No option asks for help or the version,
    leaves targets out,
    or reads targets from other build files.
    Such options are `--filter-*`,
    `--tag`,
    `--changed-*` and an exclusion such as `-//a:b`.
-   A target written as one address is declared by exactly one call of that folder's `BUILD` files,
    and the call is `run_shell_command` or `system_binary`.
    One address is `//a:b`,
    `a:b`,
    `:b` or `../a:b`,
    read from the current folder as Pants reads it.

A command naming several targets is refused when one of them is such a target,
since Pants would leave it out without a word;
the refusal also gives the command for the others.
Everything else goes to Pants unchanged:
a glob,
a folder,
a target a macro makes,
a name two declarations carry,
and a `BUILD` file that cannot be read,
which the guard reports on standard error.

### How it hands over

-   It starts the next `pants` on `PATH` that is not a guard,
    the one a shell would have run without the folder.
    It takes its own folder off the `PATH` it gives Pants,
    so Pants,
    its `system_binary` search and its tasks see the `PATH` they saw before the guard existed.
    A `pants` command that a task runs is therefore not checked.
-   It replaces its own process (`process.execve`),
    so signals,
    the exit status,
    the terminal and the streams are Pants'.
    It puts back the signals Node had changed:
    a `SIGUSR1` that Node left blocked is unblocked through GNU `env`,
    and stays blocked on macOS and with the uutils `env` of Ubuntu 26.04.
    [Node's process state after `execve`](../../../doc/troubleshooting/node-execve-hands-on-nodes-own-signal-state-and-non-blocking-streams.md).
-   It never starts another guard.
    A program on `PATH` that runs the guard again,
    such as the script Pants writes for a `runnable_dependencies` entry,
    is passed over the second time.
    The note that does this is `MONOCHROMATIC_PANTS_GUARD_STARTED`;
    a chain that passes eight guards is stopped.
-   Node raises its own soft limit of open files to the hard limit when it starts,
    and Pants inherits that.

### What it costs

One Node start that strips types,
on every call.
`src/pants-command-goal-guard.unit.test.ts` takes turns between a direct start of a stand-in and one through the guard,
and fails above the ratio it names,
with the measurement beside it.

## Why task-depends over mise native `depends`

Mise's built-in `depends` has three problems that make it unsuitable for
environment prerequisites like container image builds.

**`depends` always re-runs.
** Mise's `depends` field unconditionally re-executes every listed task on every invocation.
A `podman build` that takes 30 seconds runs before every test,
even when the image already exists.
Mise does offer `sources`/`outputs` for staleness checking,
but these only work with files;
they cannot check whether a container image,
a system package,
or a running service exists.

**`sources`/`outputs` is file-only.
** Mise's staleness detection compares file modification times and metadata hashes.
This works for source-to-artifact builds but cannot express conditions like
"does this container image exist" (`podman image exists`) or
"is this service healthy" (`curl --fail http://localhost:8080/health`).
`task-depends` accepts `sh:` prefixed shell commands in both `-s` and `-o`.
Commands must output a parseable timestamp (`Infinity`,
`-Infinity`,
unix epoch seconds/ms,
or a date `Date.parse` accepts).
Non-zero exit codes are treated as errors,
preventing silent misinterpretation when commands fail unexpectedly.

**`depends` output is noisy.
**
When a depended-on task runs,
its full stdout/stderr streams into the parent task's output.
For long-running builds this drowns out the actual task output.
`task-depends` captures the command's output and only shows it when the command fails,
keeping the happy path clean.

### Staleness model

Everything resolves to timestamps.
Stale when `strategy(sources) > strategy(outputs)`.

**File globs** resolve to file modification times.
Empty globs contribute no timestamps;
the aggregation strategy returns `-Infinity`
("no information"),
which means empty sources never trigger and empty outputs always trigger.

**`sh:` commands** must output a parseable timestamp on stdout:

- `Infinity` or `-Infinity` (gate pattern:
   exists/missing)
- Unix epoch seconds or milliseconds
- A date string `Date.parse` accepts,
  including ISO 8601 and legacy forms such as `March 1, 2024`

Non-zero exit codes throw an error.
To handle command failures gracefully,
use the shell gate pattern:
`sh:command && echo Infinity || echo -Infinity`.

**Aggregation strategies** reduce multiple timestamps per side to one value:

- `newest` (default):
   `Math.max`;
   any new source or any fresh output dominates
- `oldest`:
   `Math.min`;
   catches the oldest/missing item in mixed lists
- `mean`:
   arithmetic mean of all timestamps
- `median`:
   middle value,
   robust to outliers
- `sh:command`:
   custom shell command that receives millisecond timestamps
  on stdin (one per line) and must output a single millisecond timestamp,
  `Infinity`,
   or `-Infinity`

```sh
# Custom strategy using Unix sort (minimum = oldest)
task-depends --output-time-strategy "sh:sort -n | head -1" -s "src/**" -o "dist/**" -- pants --no-pantsd export-codegen //:build

# Custom strategy using awk for weighted average
task-depends --source-time-strategy "sh:awk '{s+=$1;n++} END{print s/n}'" -s "src/**" -o "dist/**" -- pants --no-pantsd export-codegen //:build
```

Commands run via `/bin/sh` (Node.
js `child_process` with `shell: true`).

## Flags

### task-command

- -a,
   --allowFailure:
   suppress the command's non-zero exit code (always exit 0)
- -s,
   --shell:
   execute the command string through the system shell
- -t,
   --timeout \<ms\>:
   kill the command after the given number of milliseconds

### task-append

- -t,
   --to \<file\>:
   target file to append to (required)

### task-depends

- -s,
   --sources \<glob | sh:
  command\>:
   source item (repeatable,
   optional)
- -o,
   --outputs \<glob | sh:
  command\>:
   output item (repeatable,
   at least one required)
- --source-time-strategy \<strategy\>:
   aggregation for source timestamps (default:
   `newest`)
- --output-time-strategy \<strategy\>:
   aggregation for output timestamps (default:
   `newest`)
- -a,
   --allowFailure:
   suppress the command's non-zero exit code (always exit 0)
- -v,
   --verbose:
   log staleness decision details to stderr

Strategies:
`newest`,
`oldest`,
`mean`,
`median`,
or `sh:command`.

### task-tsrs

No flags of its own.
All arguments are forwarded directly to `tsrs`.
Defaults to `--build` when no arguments are provided.

### task-playwright-image

No flags and no arguments;
it reads `playwright.Dockerfile` in the current directory and needs `podman` on `PATH`.

### task-chromapm

No flags of its own;
every argument is passed to `chromapm`.

### task-oxlint

No flags of its own;
all arguments are forwarded to `oxlint`.
The wrapper prepends `--format=default` unless an explicit `--format`/`-f` is present,
and reads the `OXLINT_THREADS` env var to inject `--threads <value>`.

### task-pnpm

No flags of its own;
all arguments are forwarded to `pnpm`.
The wrapper removes only cycle warnings whose every loop passes through a development dependency from both output streams.

## Shared Oxlint configuration startup

`src/ensure-oxlint-config.ts` runs at the start of a package's `lint:oxlint` and `format:oxlint` task.
It keeps the cheap warm path first:
a checkout whose built shared configuration and sidecar plugins are newer than
their sources returns without taking any lock.
When a build is needed,
the helper spawns a lock holder under `flock` on `.cache/oxlint-config-build.lock` in the same checkout,
scoped to that checkout's shared configuration.
The lock holder rechecks freshness after acquiring the lock,
so a second invocation that waited for another writer's complete build returns without building again.
A failed Rolldown build exits nonzero through the holder and its caller,
leaving the failure visible instead of retrying it.
The caller connects to the holder with a pipe;
if the caller ends,
the holder stops its Rolldown child before the kernel releases the lock,
so an interrupted writer does not block a later build.
`src/ensure-oxlint-config.unit.test.ts` exercises these paths on disposable fixtures with a stand-in `rolldown`,
including an overlapping pair,
a failed build followed by a retry,
an interrupted writer,
and two checkouts whose locks stay independent.

## Lint suppressions for the unit-test discovery and Oxlint config helpers

`src/root-unit-test-discovery.ts` and `src/ensure-oxlint-config.ts` are scripts
run directly by `node` from generated Pants target bodies.
They use synchronous filesystem calls for short repository-root and staleness checks,
one-pass parsing,
and named local values beside their code.
Their scoped oxlint disable directives name the rules and the reason at the top of each file;
the type check
and tests run without those directives.

## The quick checks before main

`src/quick-checks-before-main.ts` runs the quick checks a change needs before it goes to `main`,
chosen by the files the change touches,
prints one line per check with its result and its seconds,
names a check no changed file calls for as not needed,
prints the lines that say why and the path holding the whole output under a red check,
and exits 1 when one is red.
It compares `HEAD` with the merge base of `origin/main` and `HEAD` and fetches nothing;
`--base <commit>` compares with another commit instead,
which the throwaway-worktree controls of the command use.
The table it reads is `src/quick-checks-table.data.ts`,
one row per check:
a name,
what in a change calls for it,
and the command lines it runs as plain lists of words.
A row names path patterns,
or a small function of the change for the Rust toolchain version and the container program names,
and the three rows the push-checks catalogue already describes read that catalogue's paths and shared inputs.
The `node` command lines run at once;
the `pants` command lines run one after another in one chain beside them,
with the core-exec build as the chain's first link for the checks that read its built output.
With `--print-red-early` the command prints each red check's block as soon as that check ends,
after its whole output is written,
and prints the rest of the report when every check ends;
a run by hand without the flag prints the same report as before.
The changed paths are `git diff --name-only <base> HEAD`,
and the core-exec unit tests that name the workflow or action folder come from `git grep --files-with-matches`.
The lint row reads the changed files alone,
also when the change makes the lint check at GitHub read the whole tree,
as a linter configuration does:
that check runs after the push to `main`,
and one whole lint is enough.
The decision that names the command is `doc/decision/a-change-goes-to-main-without-a-whole-github-run-first.md`.

Clippy,
type checks and each package's own tests stay out of the command:
they are the tests for the change and belong to whoever changed it.

## Landing a branch on main

Status:
unapproved and non-final,
written by the round of 2026-12-31,
no review by another vendor has read it.

`src/land-a-branch-on-main.ts` lands a finished branch on `main` beside the quick checks:

```sh
node package/monorepo-task/core-exec/src/land-a-branch-on-main.ts \
  --worktree=<path> --message=<merge message> [--before-landing=<command>]
```

It checks that the worktree is clean and on a branch other than `main`,
fetches and merges `origin/main` into it,
runs `src/quick-checks-before-main.ts` in the worktree and then `--before-landing` when one is given,
takes the repository's landing lock,
which is `flock` on a file in its common Git folder,
held by a child that ends with the landing process,
also when that process is killed,
fetches again and repeats the checks when `main` moved anything outside `doc/`,
then merges the branch into `main` in the main checkout with the message,
and waits,
bounded,
until `origin/main` holds the head of the branch,
reporting the merge commit on `origin/main` that brought it.
Each step prints one line;
the last line is `landed <commit>` or a line starting `not landed: ` beside a nonzero exit status.
The quick checks and `--before-landing` keep their whole output under `<worktree>/.cache/land-a-branch-on-main/`.
When the quick checks are red,
`src/land-a-branch-running-the-checks.ts` reads each red check's block as it comes,
and compares that check with `origin/main` in a disposable worktree under the main checkout's `.claude/worktrees/`,
with `--base=<branch head>` so the diff names the branch's changed files,
and removes that worktree afterwards.
A check whose finding stands only on the branch ends the quick-checks process group at once,
with its children,
and refuses the landing naming every red check already red at that moment and each one's log;
a red check that also stands on `origin/main` stops nothing and the other checks keep running.
It compares each red check's output line by line,
taking out the worktree's path,
timestamps,
durations,
empty lines and log file names,
and dropping the summary lines that only count findings.
A branch output line that also stands in the output on `origin/main` is left to `main`;
a line that stands only in the branch's output refuses the landing,
so a new kind of check needs no new code and output that varies from run to run refuses by itself.
When every branch output line stands on `origin/main`,
the landing goes on and prints one line per finding as `left to main, not from this branch: <line>`.
A finding only the branch has still refuses the landing,
also when `origin/main` is red with another finding.
On this computer on 2026-12-31,
in a throwaway clone of this repository with one changed `README.md` whose bold heading made the repository linter check red,
the second quick-checks run took 0.4 s,
and the whole comparison including the disposable worktree took 13 s.
The early stop reads one check at a time as it comes,
so a second check still running when one branch-only finding is found is ended with the quick-checks process group.
Clippy,
rustfmt and each crate's tests stay out of the command:
a caller passes them with `--before-landing`.
Waiting for the GitHub run of the landed commit is not part of it:
`package/pi-shared/subagent-driver/src/wait-for-a-github-run.ts` does that from the main checkout,
with `--commit=<hash> --deadline-seconds=<n>`.
The controls are `src/land-a-branch-on-main.unit.test.ts`,
which drive throwaway repositories with a local bare origin,
each with its own `HOME`,
and hand a stand-in for the quick checks in as a value.

## The check chooser

The check chooser is the program that decides for each push which checks have to run.
It tests nothing itself.
For each check it looks up the last commit on `main` where that check passed,
asks Git which files have changed since,
and compares them with what the check reads.
Its answer for one run is the plan:
which checks start,
for which packages,
and from which commit.
At GitHub it runs in the job "choose which checks this push needs",
and every other job waits for it.
Older pages call it the push-checks plan.

Status:
unapproved and non-final,
written by the round that built it on 2026-12-06,
amended by the round of 2026-12-18 for workflow-level concurrency and the status job's removal of job-level
replacement,
no review by another vendor has read it.

`src/choose-which-checks-a-push-needs.ts` decides,
for one run of the push-checks workflow,
which checks the run needs,
where each check's range starts,
and what each check's record step must do.
The workflow runs it right after the one checkout,
on the runner's own Node and with no dependency installed,
so the checked-in TypeScript is the artifact that ships and every module it loads is a Node builtin.

It reads three things:
GitHub's own event variables,
the checkout's history through `git`,
and the Actions API through `gh api` with `actions: read`.
It writes only `GITHUB_OUTPUT`.
Nothing in it writes to GitHub,
a status,
or a tag.

The work it does comes from the plan `doc/planning/where-ci-wastes-runs-cache-and-checkout-time-measured-2026-12-06.md`,
whose owner answers of 2026-12-06 are:
one workflow with a quick job and heavy jobs,
`catalog-specifiers` on its inputs plus once a day,
builds and tests chosen among the fast-subset tasks
(widened on 2026-12-24 to every TypeScript package's unit tests,
see "Amended on 2026-12-24" of that page),
and other operating systems only where relevant.

### Games run locally

Put a game and everything built only for it under `package/game/<name>/`.
Run the local Pants targets in its README.
A push or pull request confined to that category skips the push checks.
A merge group has no path filter,
so the scope step compares its base with its head before starting the plan.
A manual request naming a game reports how to run it locally.

The [CI path filter](src/ci-repository-paths.ts) removes games from both changed paths and entire commit trees.
That covers mixed changes,
scheduled runs and manual checks of the whole tree.
The quick checks and [workspace setup](../../../.github/actions/pants-setup/action.yml)
also leave games out of the working directory for tools that walk the filesystem.
Git still lists the omitted files in its index.
A check or test using `git ls-files` to read the checkout must also exclude `package/game/`.
Use `EXCLUDE_GAMES` from the CI path filter for that Git argument in this package.
Shared code outside the category keeps its own checks.

### The workflow

`.github/workflows/push-checks.yml` is the one workflow every push check runs.
It replaced the nine per-push workflows on 2026-12-06.
Its steps are the programs beside this README.
Status:
unapproved and non-final,
written by the round that wired it,
amended by the round of 2026-12-18 for workflow-level concurrency and the toml-edit fuzz step bound,
no reviewer from another vendor has read it.

- `choose-checks`:
  on a Namespace machine whose cache volume keeps the checkout from one plan to the next,
  and on GitHub's for the daily run,
  a fork and the way back
  ([where CI runs](../../../doc/decision/ci-provider.md)),
  one checkout with every commit,
  a partial clone filtered to `blob:none`,
  then the check chooser (`choose-which-checks-a-push-needs.ts`),
  which prints one `check <id>: starts|does not start|fails without starting: <reason>` line per check in the run log
  (see "The history the check chooser deepens"),
  then one carry step per check,
  `record <id> <marker> ${{ steps.plan.outputs.check-<id>-carry }}`,
  writes what the check chooser knows on into this run:
  an unchanged check carries `passed=<head>`,
  a check that runs or is deferred carries `passed=<last pass> passedAt=<run epoch>`,
  and a check with no known pass carries nothing.
  A check that passes at its own head writes its own record step in its check's job;
  an actual pass at the head beats any carried pass in the same run.
  A failed,
  cancelled or cut-off check writes no pass at its head and only the carry of its older pass remains,
  so it starts again until it passes.
  A check the push did not need is carried here as a pass at this head,
  so its last pass advances without running it,
  and a check that runs keeps its older pass carried even if the run is cut off before its jobs finish.
  It publishes every output the quick job used to publish from the plan:
  the event,
  head,
  records,
  check lists and every check's answers.
- `quick`:
  needs `choose-checks` and runs the quick checks as they are.
  It checks out its own clone,
  fetches `main` and the commit each quick check starts at when its range is a commit,
  then runs the scan,
  the lint of the changed static files,
  the drift checks,
  the root lint tasks after the dependency preparation,
  `catalog-specifiers` when the check chooser selects it,
  and the container-limit ledger test,
  which reads every tracked file.
  No check stops the job early:
  each step carries `continue-on-error`,
  so a failed one leaves the checks and record steps behind it running,
  and the job's last step turns the job red (see "What a red check shows").
  Each starts on the check chooser's own answer alone
  (`!cancelled() && needs.choose-checks.outputs.check-<id>-runs == 'true'`),
  never on an earlier setup step's success,
  so a setup step that fails fails only the checks that need it instead of skipping every check behind it.
  Each check is followed by its own `record <id> <marker>` step,
  guarded by `steps.<id>.outcome == 'success'`,
  and its outcome is published in the quick job's own `outputs`.
  The scanner install is one check's own prerequisite:
  it carries the token `gh attestation verify` reads
  and `continue-on-error`,
  so its failure reaches the scan and the last job names that one check red.
- every job that runs a heavy check needs `choose-checks`
  and starts under an `if` that reads only `needs.choose-checks.outputs.check-<id>-runs`
  and `!cancelled()`,
  so a red quick check never skips one.
  When a quick check is red,
  the other jobs still run on:
  one push then names everything red,
  and the last job reports them together.
  The registry publish still waits for the plan,
  the quick job and the other jobs it needs.
  The heavy Linux checks run in two jobs:
  `heavy-linux` and `cargo-shadow-suite`.
  `heavy-linux` holds the checks the publish to the private registry waits for among them,
  the frozen-lockfile check,
  the fuzz checks and the fast-subset tasks.
  The scanner's and the linter's tests,
  the Git wrapper's sidecar tests,
  the wrapper fuzz sidecar's Clippy type check and the scanner's release build
  run in the Rust tests and Rust lint checks.
  No check compiles the linter for release:
  its tests and Clippy compile the same source,
  and `cargo-publish.yml` compiles it for every system before it publishes
  ([why](../../../doc/decision/owner-answers-of-2026-12-28-on-waste.md#no-job-that-only-compiles-the-linter-for-release)).
  `heavy-linux` runs its selected fast-subset tasks through `ci-push-checks-heavy-linux.ts`
  as one loop over the tasks the catalogue gives the job,
  which bills one minute where a matrix bills one per leg,
  and the loop publishes one `<check id>-outcome` answer per task.
  Each job's `outputs:` block,
  the task's own record step,
  and the last job's comparison all read that one name.
  The frozen-lockfile check
  and the three fuzz and conformance checks run through `ci-push-checks-check-tasks.ts`,
  which starts each task as a Pants target and translates a forwarded usage word into the target's
  `usage_*` environment variable.
  It fails a step whose `TASKS` names no task,
  which would otherwise pass and record a pass having run nothing.
  The macOS and Windows semantic bridge jobs run `ci-push-checks-semantic-bridge-host.ts`,
  a direct Node program,
  because Pants has no Windows archive and the setup action installs it on Linux only.
  The `expensive-unit-tests` check runs the explicit slow suites of `src/expensive-unit-test-files.ts`
  as its own step,
  and installs `tmux` and `dbus` before it starts,
  with its own record step.
  The `cargo-shadow-suite` job runs its check alone:
  it installs `pkg-config`,
  gives the job a lingering user manager,
  writes a `user@.service` drop-in that delegates `pids memory cpu io` and restarts the user manager after reloading the
  system manager,
  keeps `strace` and `sqlite3` installed as a guard for its private-namespace tests,
  disables AppArmor's unprivileged user namespace restriction when the runner has that setting,
  and runs `ci-push-checks-cargo-shadow-suite.ts` as its own step:
  that program asks once whether a transient user service can start,
  starts `pants --no-pantsd export-codegen //package/cargo-shadow/cli:test.push-check` as one in `app.slice`,
  so the suite and the scopes it makes share the account-owned parent,
  says in one line whether the suite runs as a transient service of the user manager or directly and why,
  passes the suite's output,
  exit status and six named environment variables through,
  kills the service on a termination signal,
  and runs the suite directly where no transient user service can start.
  The Oxlint package check is its own job,
  `oxlint-packages`,
  which needs only `quick`.
  No quick check and no heavy job waits behind the linter;
  the last job reads its outcome like any other heavy job.
  Its matrix expands the shards the check chooser writes in `check-oxlint-packages-matrix`,
  and the job's conclusion is the aggregate every shard reports to the last job.
  The Rust tests check is its own job too,
  `rust-tests`,
  sharded the same way
  (see "The Rust tests check").
  The four small Linux host-evidence checks,
  `env-local-json-host`,
  `env-local-json-container`,
  `fs-id-linux` and `semantic-bridge-linux`,
  share one job,
  `host-evidence-linux`,
  with one checkout and one `pants-setup` step,
  conditional age,
  sops and podman setup,
  and one step and one record step per check.
  The browser tests check is its own job,
  `browser-tests`,
  which needs only `quick`
  (see "The browser tests check").
  The other jobs are the macOS and Windows jobs of the two host-evidence checks,
  the Android app check's job,
  the desktop player tests check's two jobs,
  the desktop player's keyboard end-to-end check's job,
  the Windows firewall tests job and the Windows crate tests job.
- each heavy Linux job installs only the tools its checks use:
  `heavy-linux` installs `cargo-shadow`,
  the Rust toolchain and the Rust trust cache,
  and `cargo-shadow-suite` installs `pkg-config`,
  `strace`,
  `sqlite3`,
  the Rust toolchain with `rustfmt` and `nextest`.
  The trust cache is saved only from `main`.
- the heavy Linux checks were one job until it took 38 to 61 minutes in runs of `main`
  while every other job was done after about 30.
  `src/ci-push-checks-heavy-linux-times.data.ts` holds the measured time of each check of the heavy Linux jobs,
  and `src/ci-push-checks-heavy-linux-times.unit.test.ts` holds each job to ten minutes.
  A check added to a heavy Linux job needs a time there.
  A check that only got slower is noticed when somebody measures it again.
- `status` needs every other job and runs with `if: always()`.
  `ci-push-checks-status.ts` compares the plan's answers with each job's own `outputs` and conclusion,
  and gives the one status the finishing run's commit gets.
  A job that concluded anything other than `success` or `skipped`,
  and a planned check whose step did not succeed,
  stay red;
  "What a red check shows" says which check is called failed.
  No annotation is read and no job is treated as replaced.
- the whole workflow takes one running run and one waiting run per event and ref,
  under `cancel-in-progress: false`:
  the group names the workflow,
  the event and the ref.
  A newer push replaces only the waiting run before any of its jobs start,
  and the running run finishes every job it selected.
  The replaced waiting run writes no plan,
  no carry and no check run,
  so its commit shows no status from this workflow;
  the next run that starts plans every check at its carried pass over the range that includes the overtaken changes.
  A push,
  pull request,
  merge group or branch-check job carries a concurrency group named for its run,
  its job and its matrix shard,
  so it never waits behind another job of its own run.
  The check chooser writes `bounded=true` for the schedule and for a hand-started run that names no checks,
  packages or cases over the whole tree,
  and `bounded=false` for a branch check that names checks or packages;
  only a job with `bounded=true` takes one of the numbered nightly slots below,
  and no other job shares a slot with it.
- a whole run nobody waits for holds at most 12 of GitHub's 20 machines at once:
  the bound is `NIGHTLY_GITHUB_MACHINES` in `src/ci-push-checks-nightly-machines.ts`,
  leaving 8 free for push runs,
  branch checks,
  product releases and the account's other repositories.
  The check chooser's job itself holds no slot.
  The check chooser writes each running matrix leg's numbered slot into the check's matrix answer,
  and every single-machine job of the workflow holds a numbered slot too,
  in a run-scoped concurrency group with `queue: max`.
  A leg on a Namespace machine holds none of GitHub's machines and takes no slot.
  The desktop player's Windows job called from
  `.github/workflows/music-player-tests-on-windows-and-mac.yml` holds one machine outside the slots,
  so a run that starts it shares 11 slots instead of 12.
  Fixed single-job slots and counted matrix slots both start at 0;
  the long single jobs hold slots 7 to 10,
  while the short single jobs hold slots 0 to 6,
  so the first seven matrix legs do not fall on the long single jobs' slots.
  Simulated with the job times of run 51937708363 plus four guard-inspection legs of two hours each,
  the old consecutive single-job slots gave a peak of 12 machines at once and an end after 201.4 minutes,
  and the spread slots give the same peak of 12 and an end after 200.3 minutes,
  against 1433.4 machine minutes of work.
  The run 51937708363 jobs alone took 953.4 machine minutes and ended after 123 minutes.
  `src/ci-push-checks-nightly-machines.unit.test.ts` counts every single-machine job and every matrix leg
  from the workflow and the plan's answers,
  and fails for a job that breaks the bound or takes a slot on a branch check.
- A newer commit of a pull request ends the run of the older one:
  each of its runs looks at all the request changes and leaves no record,
  so the older run says nothing the newer does not.
- A download of the repository that stays under 1 MB each second for a minute is ended and started again,
  three times at most,
  because one crawling connection held a machine for 11 minutes where others needed 39 seconds.
  Every workflow that checks out sets the two values at its top level,
  with a short comment pointing to the reason in `push-checks.yml`;
  the hand-start input `no-enforce-download-speed` stays in `push-checks.yml` alone.
  `scorecard.yml` sets them on its checkout step,
  because the Scorecard API refuses the results of a workflow that sets `env` at its top level or on that job
  ([its restrictions](https://github.com/ossf/scorecard-action#workflow-restrictions)).
  On a connection that is always slow all three tries end with "Operation too slow" and the job is red.
  Let it take as long as it needs with
  `gh workflow run push-checks.yml --ref <branch> --field no-enforce-download-speed=true`,
  or for every run,
  pushes and pull requests included,
  with `gh variable set NO_ENFORCE_DOWNLOAD_SPEED --body true`.
  A job whose checkout has `filter` or `sparse-checkout` sets the limit to `0` with its reason:
  it asks for its files after the fetch,
  which the checkout action tries only once.
  The jobs `choose-checks`,
  `quick`,
  `windows-firewall-tests`,
  `windows-crate-tests` and `status` set the limit to `0` at job level:
  `choose-checks` and `quick` set it on their first manual try and start over without it,
  since they download every file that way.
  `src/every-checkout-has-the-download-limit.unit.test.ts` holds every workflow to the rule,
  with a `0` and its reason as the exception,
  and names the workflow or job that breaks it.
- A run started by hand has a group of its own since 2026-12-25,
  so several on one branch work at the same time:
  each was asked for its own checks,
  and no newer one covers them.
  Before,
  the second waited for the first,
  43 minutes behind a fuzz run on that day,
  and a third cancelled the second.
- every step is one command,
  because a new workflow file gets the repository shell rules' default budget:
  two code lines and no pipe,
  chain,
  substitution or separator.
  `ci-push-checks-lint-changed.ts` holds the changed-file selection the replaced `advisory-core.yml` wrote in shell,
  `ci-push-checks-drift-check.ts` holds the drift checks and the sentence that repairs each,
  and `forbidden-strings-cli-install.ts` holds the scanner's release download and provenance check.
- `src/push-checks-workflow.unit.test.ts` pins the file:
  the triggers,
  the workflow-level concurrency group and its `cancel-in-progress`,
  that every job running on a machine carries a concurrency group of its own,
  the toml-edit fuzz step's own timeout,
  one record step per check guarded by that check's own outcome,
  the last step of every job with a check,
  which names what failed,
  a command that runs each check again,
  matched against the step that runs it,
  every quick check's own `if`,
  the scanner install's token,
  the toolchain's components,
  that every `outputs:` entry reads a step the job declares,
  that every value naming a runner value is an expression,
  each heavy job's `if`,
  the status job's own inputs and that it has no annotation token.
- `src/ci-push-checks-heavy-linux-status.unit.test.ts` runs the loop program of each heavy Linux job that has loop tasks
  and the comparison program on one set of outputs,
  resolving each job's `outputs:` block the way the runner does,
  so a name one program writes and another reads is checked before a push.

### What a red check shows

Status:
unapproved and non-final,
written by the round of 2026-12-24,
no review by another vendor has read it.

A check step carries `continue-on-error`,
which makes the runner report a failed step,
and the job around it,
as a success.
So every job that runs a check ends with one step,
`ci-push-checks-job-gate.ts`,
which runs whatever the steps before it did,
names each check of the job that did not pass,
and ends with status 1 when there is one.

- A check of the job counts when the check chooser selected it or when its step ran,
  and it did not pass when its outcome is anything but `success`,
  so a check that a failed setup step left unstarted is named too.
- The step is given `CHECKS_RUN`,
  the plan's `checks-run`,
  and `STEPS`,
  which is `toJSON(steps)`.
  It takes no other part of the plan:
  Windows holds
  [at most 32,767 characters in one environment variable](https://learn.microsoft.com/en-us/windows/win32/procthread/environment-variables),
  and the whole plan's JSON was already longer than that in a run of 2026-12-24.
- Each failed check is one error annotation,
  which the run's summary page lists under the job's name.
  GitHub annotates [at most ten errors of one step](https://docs.github.com/en/rest/checks/runs#create-a-check-run),
  so the step's last line names every failed check of the job.
- An annotation carries the commands that run its check again at the repository root:
  the commands of the tasks that failed,
  which a task-list step publishes;
  the task of a fast-subset check;
  or the command `src/ci-push-checks-repeat-commands.ts` writes down for the check.

The last job's log starts with the checks that did not pass,
each with its job.
A check's own step outcome is its answer there,
so a check that passed is not called failed because another check turned its job red.
A check the plan split into shards,
which it tells by writing `check-<id>-matrix`,
takes its job's conclusion too,
and that also names such a check when a shard's job failed outside the check itself.
The Rust tests and Rust lint jobs publish each Namespace leg's outcome under `<id>-outcome-<shard>`,
with a static output name for each of at most `MOST_NAMESPACE_LEGS` Namespace legs
because GitHub evaluates output keys without a matrix value,
and the status job asks for the outcome of every Namespace leg the plan's matrix names,
failing one that wrote none so a leg that never started does not look green.
A leg on a GitHub machine that is red turns the job red,
and the job conclusion answers for all of those legs together.
Each other sharded job publishes one `<id>-outcome`,
which says what one shard did,
so the job conclusion says what all of them did.
A job whose result the workflow did not hand over is never read as a pass.

### The history the check chooser deepens

Status:
unapproved and non-final.

The check chooser job's checkout is a partial clone filtered to `blob:none` that holds every commit since 2026-12-26,
so the check chooser deepens nothing there,
and what follows is for a checkout that holds less.
It must hold them all because it is kept:
fetched one commit at a time,
a kept checkout would collect commits whose parents it does not hold,
and a later plan would measure its ranges only as far as the newest of them.
On an empty folder all commits at once took 49 seconds,
one commit and then the history of `main` 78
(run 51948310189).

Until then the checkout was one commit deep,
and the `git fetch` after it refreshed `origin/main` without deepening anything:
measured on 2026-12-06,
the clone stayed one commit deep after it.
`git merge-base --is-ancestor` answers a commit behind that boundary with the same quiet "no"
it answers a commit on another line,
so every earlier run was skipped without a word,
every push ran all 30 checks,
and every run before 2026-12-06 printed "0 run(s) read" even when its record steps fired
(run 47677233709 fired all fourteen heavy ones).

`src/ci-push-checks-history.ts` deepens the one ref the store reads,
and no further:

- the record store reads the run list first,
  as the record contract says,
  and hands the moment of the oldest run its jobs reads can reach to `deepenHistoryTo`,
  and the moment of the oldest run listed only when the reading goes further back;
- that function runs one
  `git fetch --no-tags --prune --shallow-since=<the oldest run less a day> origin +refs/heads/main:refs/remotes/origin/main`,
  and only when `git rev-parse --is-shallow-repository` says the checkout holds less than the whole history.
  A checkout that already holds it is left alone,
  and a fetch Git refuses leaves the checkout as it was and says so in the run's log.
- the margin is a day because a run's `created_at` is GitHub's moment and a commit's date is Git's:
  measured over the twenty newest push-checks runs on 2026-12-06,
  each head commit was 4 to 8 seconds older than the run that pushed it,
  so a day is three orders of magnitude more slack than an ordinary push needs.
- a recorded commit is then one of three things to this head:
  `ancestor` (Git reaches it),
  `elsewhere` (this checkout holds it and this head does not descend from it,
  which a replaced or reverted push leaves behind),
  or `missing` (its own date is older than the cut the deepening used,
  or this checkout cannot read it at all on a shallow clone).
  A `missing` run is counted,
  and the line the run's log carries says "`<n>` run(s) skipped:
  head not in the fetched history",
  so the run is named instead of vanishing.
- the daily run deepens to the earlier daily run it compares with
  (see "The daily run's comparison"),
  and to no further.
- a pull request and a merge group read no record.
  They deepen the commit under test back to their base
  (see "A request's comparison base"),
  and a manual dispatch runs every check and deepens nothing.

What it costs,
measured at 2026-12-06T17:52Z against GitHub's copy of `main`
(twenty runs of this workflow,
oldest created at 2026-12-06T15:43:42Z,
so the proposed cut is 2026-12-05T15:43:42Z,
and every arm is its own depth-one,
blobless,
no-checkout clone with one fetch,
two rounds interleaved):

- the step's own fetch as it stands now:
  204 ms and 209 ms,
  one commit,
  1,323,580 bytes of `.git`;
- the deepening this plan does:
  738 ms and 745 ms,
  618 commits,
  2,539,265 bytes of `.git`;
- a two-day margin instead of one:
  1,020 ms,
  1,574 commits,
  4,137,806 bytes (one round);
- the `--shallow-since='3 days ago'` the plan measured before:
  1,157 ms and 1,243 ms,
  2,283 commits,
  5,189,721 bytes;
- `--unshallow`,
  the arm that costs:
  12,514 ms and 17,693 ms,
  61,884 commits,
  79,254,695 bytes.

So the deepening adds about half a second and 1.2 MiB to a step that already takes 0.2 s,
and the whole history costs 17 to 24 times as long and 31 times the bytes.
Two days would cost 0.3 s and 1.6 MiB more than the day the measurements justify.

`src/ci-push-checks-history.unit.test.ts` guards it on a real shallow fixture:
a source repository with dated commits,
`git clone --depth=1 --filter=blob:none` over `file://`,
the workflow's own fetch step read out of `.github/workflows/push-checks.yml` and run as written,
and then the plan run as the workflow runs it.
Its cases are the record behind the depth (found,
and the check not rerun),
the run the deepened history cannot reach (named as skipped,
and the check reading its whole tree),
and the daily run's comparison
(a change the clock window of a day would lose,
a cancelled run passed over,
nothing new,
no earlier run,
and a run list that cannot be read).
Each Git command there runs in the fixture's own `HOME` and `XDG_RUNTIME_DIR`.

### The daily run's comparison

Status:
unapproved and non-final,
written by the round of 2026-12-24.

The daily run starts a macOS or Windows job only when something the check reads changed since the daily run before it
(`src/ci-push-checks-previous-daily-run.ts`).
It lists the finished runs of this workflow on `main` whose event is `schedule`,
twenty of them,
and takes the newest one that ended `success` or `failure` and whose head this head descends from.
A cancelled run is one a newer run replaced before it started,
or one stopped part way,
so the run before it answers.
With no such run,
or with a list that cannot be read,
every macOS and Windows check reads the whole tree and runs,
and the run's log says why.

A window counted back from the clock is what this replaced.
GitHub starts the run scheduled for 04:17 UTC hours late,
by a different number of hours each day:
the runs of 2026-12-07 to 2026-12-24 started between 09:59 and 20:47,
two of them 27 hours 33 minutes apart,
and on 2026-12-15 there was none
(`gh run list --workflow push-checks.yml --event schedule`,
read 2026-12-24).
Whatever landed between two windows was never checked on macOS or Windows.

What it does not cover:

- A daily run whose own jobs did not finish
  (its plan failed,
  or an operating system's job was cancelled) still ends `failure`,
  and the next one starts from its head,
  so that day's changes are not checked again.
- A check that failed is not started again until something it reads changes.
  The daily run writes a record only for the checks that run at night
  (see "The container tests check"),
  because only a push to `main` writes one for the others.

A check marked `nightly` is decided from its own record instead,
on the daily run as on a push to `main`:
its range starts at the commit of its last green night,
a night with nothing it reads changed writes `always` and carries a pass at the head,
and a red night writes no record so the older anchor stands and the next night runs again.
Its own job records the pass on success,
and a record that cannot be read fails the check without running it.

### A request's comparison base

Status:
unapproved and non-final,
written by the round of 2026-12-24.

A merge group is compared with `merge_group.base_sha`
([webhook payloads][webhook-merge-group]),
read from the event payload,
the file `GITHUB_EVENT_PATH` points at.
A pull request is compared with the first parent of the commit under test,
GitHub's test merge,
whose second parent is `pull_request.head.sha`.
`pull_request.base.sha` names where the base stood when the event happened,
and the merge can be past it:
on pull request 7058,
read 2026-12-24,
it was one commit behind the merge's first parent.
It is used only when the commit under test is no such merge.
`src/ci-push-checks-request-base.ts` reads these,
fetches the base by its identifier when the checkout lacks it,
and deepens the commit under test back to the base's own date less a day.

The deepening is for the merge base.
`actions/checkout` takes one commit,
which for a pull request is GitHub's test merge of the branch into its base,
so without it neither the plan nor the forbidden-strings scan,
which compares a request with `origin/main...HEAD`,
can read one:
on a fixture of that checkout the comparison ended `fatal: origin/main...HEAD: no merge base`.

With no base,
a base that is no commit identifier,
or one that cannot be fetched,
every check reads the whole tree,
Oxlint and the closure rule take every package,
and the run's log says why.

`src/ci-push-checks-request-run.unit.test.ts` guards it on such a checkout over `file://`,
for a pull request and for a merge group behind another one in the queue.

[webhook-merge-group]: https://docs.github.com/en/webhooks/webhook-events-and-payloads?actionType=checks_requested#merge_group

### The carried record chain

Status:
unapproved and non-final,
written by the round of 2026-12-17,
citing no owner acceptance and no review by another vendor.

The record steps of one push run are also the next push run's carried state.
Every check's successful record step either passed at that run's head
(a step without a `passed=` token,
or a token naming that head) or carries the last pass observed before it:
`passed=<commit>` and `passedAt=<run epoch>` in the step name.
The Oxlint check's state token rides along the carry step unchanged.
The reader lists the finished runs (see "Which runs the store reads"),
skips a run whose head this head does not descend from without reading its jobs,
reads jobs for at most nineteen runs that can hold a record,
and takes an actual pass at a run's head over any carried pass.
After the run window it falls back to the carried passes,
deepens the checkout to the oldest carried `passedAt` it needs,
and accepts a carried commit only when it is an ancestor of this head.
The reader reads the steps of every job of a run and never selects a job by name,
so a record written by an older run whose steps stand in the old `quick` job still counts
alongside one whose carry and record steps stand in the `choose-checks` and `quick` jobs.

What a broken run does to the chain:

- A failed check writes no record at its head;
  its carry from the check chooser's job keeps the older pass,
  so the range still holds the change that failed and the check starts again.
- A cancelled job writes no pass;
  its run's plan carry keeps the older pass.
  A waiting run a newer push replaced never starts,
  so it writes neither a plan nor a carry,
  and no list the store asks for holds it.
  If the check chooser's job is cut off before writing carries,
  the next plan finds the carries of an older run,
  and a token that cannot be read or names a non-ancestor commit is ignored,
  so the check reads its whole tree instead.
- A commit this head does not descend from,
  a reverted or force-pushed run,
  is skipped by ancestry before its jobs are read.
  A revert commit on `main` is an ancestor and changes the reverted paths,
  so the range since the older pass includes it and the check starts.
- No pass is invented:
  a carry token names only a commit the check chooser already saw pass,
  never the head of the run that carries it,
  and only a successful record step at a run's head is an actual pass.
  A check whose record could not be read writes no record at all.

Before 2026-12-24 the reader listed every push run,
replaced ones too,
in one page of a hundred.
Replayed with the job steps and timestamps GitHub kept for the 325 push runs on `main` on 2026-12-16,
one plan of that design asked at most 20 requests in both plans
(run list plus jobs reads:
today maximum 20,
carried plan maximum 20;
the carried plan reads more on average because it looks for a delayed actual pass across the window:
today 15.76,
carried 20.00 including the run list).
The older plan read 16 to 19 runs on the busy hours;
the carried plan reads no more than 19 jobs,
and finds an ancestor run behind newer non-ancestor pushes in the same page.

### Which runs the store reads

Status:
unapproved and non-final,
written by the round of 2026-12-24,
no review by another vendor has read it.

The workflow takes one run at a time,
and a newer push replaces the waiting one before it starts,
so most push runs on `main` conclude `cancelled` with no job.
The store asks for the push runs of `main` that ended in `success` and,
apart,
for those that ended in `failure`,
since the API's `status` parameter takes one value a request.
It merges the two,
newest first,
and looks through at most a hundred.
A replaced run is in neither list,
so however many lie between two finished runs,
none is read or counted against a limit.

- A run counts against the limit of nineteen jobs reads only when it can hold a record:
  it lists a record step,
  or its jobs could not be read.
- A plan asks for two lists,
  the jobs of at most nineteen runs that hold records,
  and one count of the runs left out.
- The line the run's log carries says how many push runs since the oldest run reached were left out,
  and how many listed runs it read or skipped without a record,
  each with why.
  GitHub was seen to stop counting a filtered list at 2,500 on 2026-12-24,
  so a window of several days can be counted short.

What the lists leave out:

- A run cancelled as a whole after some of its jobs had passed,
  by a person or by GitHub.
  Its passes are not read,
  so those checks start from an older pass and read more,
  never less.
  A job GitHub cancels by itself does not cancel its run:
  run 51683396797 of `cargo-publish.yml` concluded `failure` with one job cancelled and none failed,
  and the last job here fails for a cancelled job as well.
- A run not yet finished.
  Under the workflow's concurrency that is the run planning and the one waiting behind it.
  A rerun of an older run is missing while it runs.
- A rerun is listed under the conclusion of its latest attempt,
  so an earlier attempt's passes are not read when the latest one was cancelled.

On 2026-12-24 the newest 100 push runs of `main` held one finished run,
and a plan of the older design found no record for any check (run 51690219096).
Replayed at 2026-12-24T21:12:00-05:00 in a depth-one clone of `main`,
with finished runs up to 51699631507,
this store found a record for 36 of 43 checks with 22 requests.
The seven without one were the four macOS and Windows checks,
which no push records,
the package tests and Rust lint checks,
which no finished run had held yet,
and the Oxlint check,
whose marker changed after the newest finished run.

### How the lint step reaches the linter

`ci-push-checks-lint-changed.ts` starts `monochromatic-lint` by name,
as the drift checks start `file-enforcer`,
and never through Pants or another task runner.
A task runner joins the paths it is given into one string before the child starts,
and the kernel refuses one argument longer than its own limit:
with no record the check chooser hands this check the whole tree,
which on 2026-12-06 was 11,914 paths and 814,151 bytes,
and run 47677572586 of the workflow ended on `Error: spawn E2BIG`
(`doc/troubleshooting/a-task-runner-joins-forwarded-paths-into-one-argument.md`).
So the step has these arms,
and the log says which one ran:

- `whole-tree` passes the linter **no path at all**,
  so it walks the checkout and applies its own configuration's ignore sources.
  Two lines say what that covers:
  the number of tracked files the check's pathspecs name,
  and how many of them an ignore source matches,
  or how many static files are untracked and not ignored,
  which a walk reads and a pathspec list does not.
  Measured 2026-12-06 on this checkout:
  the pathspecs name 11,914 tracked static files,
  the linter's walk selects 11,847 of them,
  and the 67 it leaves out are all in trees the repository's own linter configuration ignores
  (`package-paused/`,
  `package-deprecated/`,
  `.out-of-scope/` and the fuzz seed folder),
  which is what `pants --no-pantsd export-codegen //:lint` skips too.
  Every `.github` workflow and composite action is selected,
  which the walk answered itself.
- a commit range passes each changed file as an argument of its own.
- a commit range that changes what the linter reports on unchanged files lints the whole tree instead,
  and the log names what changed (see "A range that changes what the linter reports").
- a range whose whole argument list the kernel refuses (`E2BIG`) lints the whole tree instead,
  which covers every file the range names,
  and the log says the kernel refused the list and how long it was.
  The limit is never written down in the program:
  the refusal is the owner's own answer,
  so a runner with other limits needs no change here.

One thing the step still needs from the job,
recorded here because it is a red the check cannot mend by itself:
the linter's closure rule `rust/avoidable-closure` runs `cargo dylint`,
which needs the compiler `chromapm.lock.json` names in `RUSTUP_TOOLCHAIN`,
plus the `rust-src` component.
`advisory-core.yml` gave both,
through `./.github/actions/rust-toolchain-setup` with `components: rust-src`,
and the `quick` job of `push-checks.yml` installs neither.
Measured 2026-12-06 on this checkout with the locked toolchain unset,
on one Rust file and on the whole tree:
`rust/avoidable-closure could not check this package: cargo dylint exited with 1`,
`core/processing-failure` at error severity,
and the linter ends with status 2,
so a range holding a `.rs` file is red for the missing toolchain and not for its own change.
A range of Markdown and workflow files alone never loads the Rust rules and passes.
The two ways to close it:
give the `quick` job that setup step,
which the plan's "setup only where heavy jobs need it" line then has to be amended for,
or run this check where the toolchain already is.
A closure processing failure fails this check:
a rule that could not run is no pass.
That holds on a machine that has `cargo-dylint`,
such as the workstation it was measured on.
A runner has none,
because no job installs it,
and there the linter skips the rule with a warning,
"rust/avoidable-closure skipped … because cargo-dylint is not installed",
names the omission in its closing line on standard error,
and ends with status 0 when nothing else is wrong
(measured 2026-12-06 on `package/chromapm/cli/src/toolchain/error.rs` with `cargo-dylint` absent:
`EXIT=0`).
Status 3 is the linter's `DRIVER_GAP_STATUS`,
a rule left out because its Dylint driver is missing where `cargo-dylint` exists
(`package/linter/monochromatic-lint/src/run_output.rs`),
and the step treats it as a run it cannot judge.

A run on the main checkout reads whatever other sessions have uncommitted there:
the whole-tree arm walks the checkout,
so a page CI names can lint clean here while its edits are in flight.
To see what CI read,
read the file at the CI commit with `git show <commit>:<path>`.

### A range that changes what the linter reports

Status:
unapproved and non-final,
written by the round that added it on 2026-12-25,
no review by another vendor has read it.

A push run lints the static files its range changed,
so a rule that starts to apply to an unchanged file would show up in the daily run alone.
`ci-push-checks-lint-rule-changes.ts` has the step lint the whole tree when the range added,
changed or removed one of these:

- a `monochromatic-lint.config.jsonc`,
  in any folder;
- a file a configuration gives an option,
  such as a layout rule's allow list
  (a file a configuration only lists under `files` or `ignores` is linted as any changed file is);
- a program of the check itself,
  `ci-push-checks-lint-*.ts`,
  because its judgement decides which findings fail and the selection which files are read;
- the `cargo:monochromatic-lint` row of `chromapm.lock.json`,
  which is the release the quick job installs.
  The rest of the lock changes far more often and starts nothing.

The linter's sources are not in this list:
the step runs the release the lock names,
so a change under `package/linter/monochromatic-lint` reaches this check with the lock's row.
The linter cannot say which rules a new release or configuration changes,
so no narrower set of files can be chosen than all of them.

Two things stay as they were.
The runner has no `cargo-dylint`,
so `rust/avoidable-closure` is skipped here with a warning per package,
and `closure-rust` is the check that runs it.
A new release of zizmor does not start it over unchanged workflows.

The quick job's clone holds no file of an older commit,
so Git fetches the lock of the range's start on demand,
as it does for the plan,
and a lock that cannot be read counts as a changed release.

Measured 2026-12-25:
the whole-tree lint step took 15 to 23 s in the daily runs of 19 to 24 December,
and the selection,
replayed over the first-parent commits of `main` since 2026-11-25,
would have read the whole tree for 119 of 9,442 of them.

### The Oxlint package check

Status:
unapproved and non-final,
written by the round of issue 6986 on 2026-12-15,
amended by the round of 2026-12-16 that lints only what changed and what was red,
amended by the round of 2026-12-19 that shards a large selection across a matrix,
no review by another vendor has read it.

`oxlint-packages` is a check of its own job,
`oxlint-packages`,
which needs only `quick`.

No other check and no heavy job waits on it.

One job runs one shard of the plan's matrix.
The check chooser writes the matrix in `check-oxlint-packages-matrix`,
which the workflow's `matrix.include` expands,
and every shard reads the same `PACKAGES` plan value and takes its round-robin part of the sorted folders.

`ci-push-checks-oxlint-shards.ts` sizes the shards from two trial runs of 2026-12-31
that took all 225 packages on one machine with four processors:
635 seconds of lint with nothing kept from earlier runs (run `53010415521`),
83 seconds of builds (run `53015007846`),
and 48 seconds of job setup.
With the kept results of the slowest rule the lint took 192 seconds and the whole job 331.
Before,
the same work took four machines and 1,857 seconds of machine time (run `53008255065`).
The plan's target is 15 minutes of wall time per shard,
half of the job's 30-minute limit,
so one shard holds every package.
A manual dispatch,
a schedule run,
a push to another branch,
and a push without a usable record select every package.

`ci-push-checks-oxlint-package-selection.ts` decides which packages a push lints:
the packages changed since the check's record commit,
the root's own files when one of them changed,
every package whose lint reads a changed package through the workspace dependency graph,
every package when a path in `ci-push-checks-oxlint-inputs.data.ts` changed,
and every package the record says was red.
The list holds only what the job and its tools open:
the job's workflow and setup actions,
its Pants settings and workspace install files,
`file-enforcer`'s configuration and output inputs,
the root `oxlint.config.ts` and `.eslintignore`,
the shared Oxlint configuration package and its rolldown build configuration,
the plugin packages and the workspace packages their sources import,
the TypeScript configuration packages.
A file the job runs selects core-exec and the package of each build way with the fewest files;
the reason names it.
The two lock files and every changed `package.json` are read by their content:
a change of `pnpm-lock.yaml` selects the packages whose resolved dependencies changed and their dependents,
a change of `chromapm.lock.json` selects every package only when a row that runs the lint changed,
a changed `package.json` whose two texts differ only in their top-level `version` value selects nothing,
as neither a shared input nor its own package and dependents,
and a changed `CHANGELOG.md` selects nothing.
Any other difference in a manifest,
a new or removed manifest,
and one that cannot be parsed stay changes.
The `version` read of the `prefer-readonly-parameter-type` plugin is only its installed-package identity gate,
which workspace packages never pass because the lock links them as `link:` rather than as a `name@version` key;
no Oxlint rule,
shared configuration or plugin reads a workspace package's version for a lint answer.
The root `BUILD`,
a shared input of the plan,
is read by its content instead,
as "A change of the root `BUILD`" says.
The daily run lints every package whatever changed.
Of the changed packages and their dependents,
only those whose `BUILD` file declares an Oxlint task,
chosen by what its targets run,
are listed.
A red package that no longer declares it stays listed and stays red;
one that left the tree is let go.
The root's own files are one more linted unit,
named by `.` in the package list and the record state:
the tracked source files with the extensions Oxlint reads,
outside `package/`,
`package-paused/`,
`package-deprecated/` and `doc/`,
derived from Git's listing by the job.
That unit is selected when one of its files changed or when a shared input selects every package,
and a red unit stays listed by the same rule as any red package.
A leg whose list names no package fails and records nothing,
because the check chooser starts the job only for packages to lint.

A package that passed and has not changed since is not looked at again.

A lost,
unreadable or malformed record lints every package,
so a package can never drop out unseen.

The check chooser writes the selected package list in `check-oxlint-packages-packages`,
or `*` when every package is selected,
and the lint step reads `SINCE` and `PACKAGES` from the plan,
beside `SHARD` from its matrix leg.

The check's marker is `ci-push-checks-oxlint-packages-v6`.
Its record step name carries a state token after the marker:
`state=0` when no package is red,
and `state=<count>:<folder>,...` when some are.
When the matrix has more than one shard,
each shard's record step also carries `part=<index>/<total>`.
Each shard records the red packages it found even when its own lint step failed;
a shard job then ends failure through its final gate step,
while the check step keeps `continue-on-error` so its record step still runs.
The check chooser reads an Oxlint record at a commit only when every shard part is present,
joining the parts' states with `mergeOxlintRecordStates` into one sorted red list;
a missing shard part makes the record partial,
so the check chooser keeps reading older runs and the next push covers the work again.
The record step runs even when a package is red,
so the packages that passed are recorded at this head while the red ones stay selected for the next push.
The last job reads the matrix job's aggregate result,
so one red shard reddens the check while every other shard still finishes.

The check fails while any selected package is red;
its error lines name every red package,
including those this push did not touch.

The known-red list that used to leave packages out of the failure list was removed from this check.
`src/known-red-oxlint-packages.ts` is an empty list that no check and no report reads;
`ci-push-checks-testing.ts` still re-exports it.

`ci-push-checks-oxlint-changed.ts` reads the plan's values and hands them to `ci-push-checks-oxlint-packages.ts`.
A changed path under a package maps through `folderOfPath` to its package folder;
a changed root source path maps to the root mark `.`.
For every selected package with the task it runs Oxlint once,
through `oxlint-wrapper` with the package folder as its working directory,
after building the Oxlint config once through Pants target `//package/config/oxlint:build.js.node`.
All builds the lint reads come first,
in one Pants call for the imported packages and one for the rest (`ci-push-checks-oxlint-builds.ts`).
When such a call fails,
each package is built by itself and tells its own failure.
Then as many packages are linted at once as the machine has processors.

The rule `prefer-readonly-parameter-types` takes over 95% of the lint time in a package it has not seen.
Its results are kept between runs
([the caching policy](../../../doc/decision/ci-caching.md#what-the-slowest-lint-rule-worked-out)).
For the root mark it derives the root's own files once from `git ls-files`,
runs `oxlint-wrapper` at the checkout root with those paths as its arguments,
and prints each of those files as passed when the run is clean;
an empty list fails the unit red instead of running Oxlint over the whole tree.
`ci-push-checks-oxlint-build-needs.ts` reads every linted TypeScript import of a package before deciding whether to build
it:
a package is built only when a source or test imports its own `dist` output,
a generated source module the checkout does not hold,
or a workspace package whose published export target lies under `dist`;
a package whose imports reach none of those is linted from its sources with no build.
Where a build is needed the check runs it through Pants (`doc/decision/mise-free-ci.md`):
`build` when the lint imports generated source and the package declares it,
otherwise `build:js` when declared,
otherwise `build` for a package without a `Cargo.toml`;
a `Cargo.toml` package with no JavaScript build task runs no build.
An imported workspace dependency is built first,
each folder once per run,
and a dependency's failed build stops that package's lint.
A package whose needed build declares no build target in its `BUILD` is named by the check as not looked at,
which fails the check and is neither a pass nor a finding of the package.
A package with no generated `BUILD` file likewise has no Pants target to ask for its build,
so the check names it as not looked at instead of failing a Pants resolution.
A failed build fails the check without linting stale output,
and the package is recorded red.
The lint itself needs no task entry,
because only the wrapper body the root `lint:oxlint` template runs is invoked.
The linter may work on one package for 300 s,
where the slowest of 225 took 56 s alone;
then it is ended with everything it started,
the package is red as stopped,
and the next one is linted
(`limit-of-a-started-program.ts`,
which holds the tasks of the package,
Rust,
container and browser tests to their limits as well).
A container that a stopped task started still runs until its job ends.

Each run's exit status and its last `Found <warnings> warnings and <errors> errors.` summary line decide the verdict:
a run not exiting zero or with no summary fails the check,
and its full output is printed.

The measurement of each package's lint and the cost of a TypeScript push are in the round's report and in
`doc/planning/toolchain-always-latest.md`,
section "Linting every package when the linter moves".
`src/ci-push-checks-oxlint-package-selection.unit.test.ts` controls the state token and the per-package selection;
`src/ci-push-checks-oxlint-packages.unit.test.ts` controls the selection,
the summary reading,
the red verdict,
the build-before-lint order,
the imported-dependency build order,
the not-looked-at line for a missing build task and a missing `BUILD` file,
the recorded red list,
and the preparation order;
`src/ci-push-checks-oxlint-build-needs.unit.test.ts` controls the import scanner and the build-task choice;
`src/ci-push-checks-oxlint-root-files.unit.test.ts` controls which paths are the root's own,
how the listing becomes their set,
the root mark and the paths a root run hands the wrapper.

### The package tests check

Status:
unapproved and non-final,
written by Claude on 2026-12-24,
no review by another vendor has read it.

`package-tests` builds and type checks every TypeScript package a push can have changed,
and runs its `test.unit` target and its other test,
check and verify tasks,
in its own job,
`package-tests`,
which needs only `quick`.
Each matrix leg is one shard;
`ci-push-checks-package-tests-shards.ts` sizes the shards from each package's and each file's measured time
(`ci-push-checks-tested-package-times.data.ts` and `ci-push-checks-tested-package-file-times.data.ts`),
which only load their JSON lists (`ci-push-checks-tested-package-times.data.json` and
`ci-push-checks-tested-package-file-times.data.json`) and hold their defaults,
with what its type check adds,
and gives each shard its packages and package parts longest first.
A shard aims for ten minutes
(`PACKAGE_TESTS_SHARD_TARGET_MILLISECONDS`),
and for seven while six shards or fewer reach that
(`PACKAGE_TESTS_SHORT_SHARD_TARGET_MILLISECONDS`,
`PACKAGE_TESTS_SHARDS_WHILE_MACHINES_ARE_FREE`):
a usual push run ends with these shards while GitHub has machines free,
and a run over everything would only wait for more.
A further shard costs its setup,
about 100 seconds,
and builds again what two shards both need.

#### Big packages alone, small packages side by side

Status:
unapproved and non-final,
written by Claude on 2026-12-31,
no review by another vendor has read it.

A package with a measured time of 30 s or more,
or with none,
runs alone,
one after another in today's order;
the others run through the bounded pool,
as many at once as the machine's processors and memory hold
(2 GiB for a package beside 2 GiB for the runner).
The border is `PACKAGE_TESTS_RUNS_ALONE_MILLISECONDS` in `src/ci-push-checks-package-tests-run-packages.ts`,
and each package's output still prints as one `::group::` when it ends.
A small package whose unit test uses a time-judging helper of `package/test-harness/core-expect` runs alone too.
Such a test compares a program with one that does nothing.
Neighbours slow the program down more than the control.
GitHub run 52913130860 failed `package/claude-code-plugin/statusline` at 3.82 times a control whose limit is 3.5.
A failed checkout read runs every package alone and logs it.

Why:
a big package's test files already fill the four processors,
so it has to run alone,
while the small packages gain beside each other.
Four pairs of runs of the same 39 packages at the same time
(runs 52905120792 to 52908492488,
state `b7c77506d25` against `ffb69ee6983` which ran all packages side by side) took these seconds of the step:
the job with `pi-shared/subagent-driver` `409, 282, 304, 321` one after another
and `397, 318, 388, 291` side by side;
the job of middle and small packages `236, 314, 353, 255` and `151, 162, 200, 186`;
the third job `225, 242, 232, 347` and `196, 263, 209, 258`.
Per package in the third pair:
`pi-shared/subagent-driver` 261 s alone and 356 beside others,
`music-player/design` 72 and 126,
`test-harness/core-expect` 42 and 72,
`pi-plugin/rate-limit-fallback` 32 and 62.
The 32 packages under 30 s add up to 301 s of 888 s,
and take one to two times as long beside others.

A time measured beside another package is not reported to the package-times table
(`measured-time package-tests`).
Its small-package times renew only when a small package runs with none beside it,
while its file times still renew from every passed file's `measured-time package-test-files` line.

#### Its parts

Every file time is in one unit:
the seconds the file runs.
A package whose measured file times stay under the part target,
16 minutes,
or four on the clock (`PACKAGE_PART_TARGET_MILLISECONDS` in `ci-push-checks-package-test-parts.ts`),
stays whole,
so nothing changes for all other packages.
A package over it is divided into parts:
the number comes from the sum of its files' measured times and the target,
never from a fixed count or a list of packages,
and no part holds more file time than the target or the slowest file,
whichever is more.
`ci-push-checks-tested-package-file-times.data.json` holds each file's last known GitHub time,
measured from the `measured-time package-test-files` line the discovery program prints for a passed file;
a file with no measured time counts as the average of its package's measured files.
`ci-push-checks-package-test-parts.ts` reckons a part's time on the clock as the greater of its slowest file
and its file sum divided by how many files `root-unit-test-discovery.ts` runs at a time on the job's machine
(`PACKAGE_TESTS_RUNNER_PROCESSORS` and `unitTestFilesAtATime` in `root-unit-test-discovery-workers.ts`),
plus what the package has beside its unit test files on the first part.
A passed package,
Rust crate,
Clippy crate or closure package prints
`measured-time <list> <item> <milliseconds>` through `ci-push-checks-measured-time.ts`,
which also warns when an item took more than twice and five minutes longer than its list says;
a divided package's files come from the discovery program's passed line.
`node package/monorepo-task/core-exec/src/ci-push-checks-renew-measured-times.ts` renews the JSON lists from the newest
finished scheduled runs of `main` (at most three),
taking the middle measurement and writing a number only when it moved past the spread among those runs;
an unmeasured item keeps its number and a gone package leaves the list.
and the daily update runs it each night as a step of its own that commits the
changed lists with explicit paths and never blocks the update.
`ci-push-checks-package-test-parts.ts` hands files out longest first by that time,
each to the part with the least file time so far,
and `partitionProblemsOf` checks the parts together:
a file in no part or in two parts,
or a part holding no file,
fails.
A part for which the discovery program finds no file fails before it starts.

What a package has beside its unit test files,
its type check,
its window test and its other test,
check and verify tasks,
runs in the part that carries the package's other work,
the first part.
Every part builds what its unit test files import and the package itself;
on one machine the check's `buildingOnce` shares that build among all parts of the package it runs,
while parts on different machines each build once,
which is the cost a part cannot avoid when it cannot share another machine's build.
Each part runs its files through `root-unit-test-discovery.ts` with the file paths,
stopped at its part limit,
and `ci-push-checks-package-tests-shards.ts` gives the parts to the same longest-first shard assignment as the packages,
so parts of one package may share a machine or stand on different ones by time.

A package is recorded as passed only when all its parts passed:
a red part names its files and the command that runs them again at the checkout root,
the package folder is in the state token,
and the next push selects the whole package again.

The type check runs in this job and not in one of its own,
because it reads the builds the tests are built from.
In run 51696884631,
which left the unit tests out,
212 type check runs across the seven legs took 450 s of Pants time,
a median of 2.2 s each,
of which the compiler took a median of 0.4 s,
and the builds those legs made took 623 s,
which a job of its own would have spent again.

#### What it can test

No list names the packages.
The check chooser reads every package's `BUILD` file from the commit,
and a package is testable when it declares a task this check runs.
Its unit tests are its `test.unit` target,
unless that runs `cargo`.
It is type checked when a target of its own runs the TypeScript compiler and no `cargo`:
`lint.types`,
or `lint.types.tooling` where `lint.types` also compiles Rust
(`package/linter/monochromatic-lint`,
`package/search-shadow/cli` and `package/zfs/request-to-openzfs-kernel-device`).
A `lint.types` that runs only `cargo` is not run here.

It also runs every other test,
check and verify task the package declares,
one after another,
after the unit tests
(what a test task is:
["Test, lint and inspection tasks no job runs"](#test-lint-and-inspection-tasks-no-job-runs)),
and every other lint task the package declares
whose own targets all run Node and do no work with `cargo`,
Oxlint,
the repository linter or Podman,
that a task it already runs does not cover,
after those tests and before the window test.
A task added later runs with nothing else changed.
It also runs a package's lint tasks whose every body runs one repository tool the package's runner needs:
`toolsNeededBy` reads the package's `tool:<name>` needs from `ci-push-checks-tested-package-runner-needs.data.ts`,
and `packageTasksOf` takes each lint task whose bodies all run one of those tools.
`package/config/tofu`'s `lint.tofu` runs this way,
after the package's tests and window test,
with the `tofu` that `repo-tools-setup` installs from the lock's `opentofu` row.
The Oxlint job runs every Oxlint task a package declares.
Not run here:
a task that does any of its work with `cargo`;
the target named `test`,
which is a package's whole suite,
run by the Rust tests check for a crate and by `test.unit` otherwise,
and everything a crate's `test` runs;
a task named for fuzzing,
mutation,
smoke or end-to-end runs,
which a push does not pay for unless a job is given it;
and a task the list of tasks no job runs names.

Two more things are left out:
a task another job already runs,
which is one the catalogue names,
one of the Android app's host checks,
one a step or a drift check runs
(`TASKS_RUN_AMONG_OTHER_STEPS` in `ci-push-checks-chooser-package-inputs.ts`),
or one the container tests job runs
(`testableContainerTasksOf` with the same inputs the check chooser gives it),
compared by its Pants address,
and a task an entry of `ci-push-checks-tested-package-exemptions.data.ts` names with what keeps it from running on a hosted runner.
`src/ci-push-checks-package-tests.unit.test.ts` fails when an entry names a task that no longer exists,
and when a type check left to a step of the workflow is no longer run by one.

#### Running a package's small tasks in one Pants call

A package's other lint tasks and other test tasks that may run side by side run together in one
`pants --no-pantsd export-codegen` call when there are two or more of them
(`ci-push-checks-package-tests-judged-runs.ts`,
`ci-push-checks-package-tests-joint-call.ts`).
The call runs before the window test when it holds a lint task,
and after the window test when only test tasks share it.
A package with one such task runs that task alone as before.
Each task's `task-time <task> <milliseconds>` line holds the time Pants prints on its own completed line for that
address in the joint call or in an earlier call of the package,
not the whole call's time;
when Pants cached an empty wrapper's own line,
its dependencies' completed times are added.

A joint call is green only when it ends with status 0,
prints no line that Pants ran no target,
and prints a completed line for every task or one of the targets it runs after.
Otherwise,
including when one address matched nothing while another ran,
each task in the call runs once more alone,
so the red task is named with its own output and a task that ran nothing becomes red with `its test task ran no target`.
When the call failed and every task then passes alone,
the task Pants named as failed stays red:
it shares something with the others or judges by time,
and a pass alone would hide that until the next run.

Tasks that cannot share a call run alone,
each with its reason in `src/ci-push-checks-package-tests-serial-tasks.data.ts`:

- `//package/music-player/design:verify:cover-picker:revisit` writes `questions/cover-picker-revisit.html`,
  which `//package/music-player/design:lint:cover-picker:revisit` reads.
- `//package/music-player/design:verify:first-run:access` writes `questions/first-run-access.html`,
  which `//package/music-player/design:lint:first-run:access` reads.
- `//package/music-player/design:verify:search:filename-comparison` writes `questions/search-filename-comparison.html`,
  which `//package/music-player/design:lint:search:filename-comparison` reads.
- `//package/music-player/design:verify:template-editor` writes `questions/template-editor.html`,
  which `//package/music-player/design:lint:template-editor` reads.
- A `run_shell_command` target,
  as `//package/monorepo-task/core-exec:lint:parse` is,
  runs alone because Pants runs it through `run`,
  one target a call,
  and `export-codegen` runs nothing for it.

The cases are in `src/ci-push-checks-package-tests-joint-call.unit.test.ts`.

#### Window tests

A package with TypeScript unit tests that also declares a `test.wayland` target has that run after them,
in the same job,
where its build output is made already.
The window test starts the nested compositor itself,
headless,
through `package-paused/electron-infra/core`,
and it counts as passed only when it prints the harness's line that says so
(`ci-push-checks-package-tests-window.ts`).
The runner needs of such a package name what the compositor and Electron need,
and the locked Rust toolchain that builds the compositor
(`ci-push-checks-tested-package-runner-needs.data.ts`).
The compositor's build is among what the target runs after,
so a change to the compositor selects these packages.
A red run uploads a picture of the screen from each window test that failed,
as the artifact `window-test-evidence-package-tests-<shard>-of-<shards>`.
A crate's window test runs in the Rust tests check instead.

#### What a push selects

- The packages whose files changed,
  and every package that imports a changed file,
  directly or through other files,
  in the file import graph of the commit.
  That graph follows relative paths,
  workspace package names through each manifest's `exports` with the `/ts` subpath and its subpaths,
  each manifest's `imports` map,
  and imports with `type: 'text'` (`src/ci-push-checks-package-tests-import-graph.ts`).
  A changed package itself is always selected,
  also when only a test file or a text file changed in it,
  except a `package.json` whose only change is its top-level `version`
  and a `CHANGELOG.md`,
  which select no package.
  A file that names another package's path in text,
  including a built path or a folder,
  selects the package that holds that text alone and is not followed to that package's users;
  such a text says nothing about who imports the naming file.
  What the graph cannot see is kept by declared edges:
  a task a target runs first in a `BUILD` file,
  a relative path a `tsconfig.json` names in another package,
  an unmapped built output read through a package name,
  a program started by its path in another package's `BUILD` file,
  and a file a target or the root `BUILD`'s `external_inputs_package_<path with / as _>` target declares it reads.
  A program-start edge is left out when the program is one of the files the job itself runs,
  so one rule decides about it.
  Those edges select the packages whose tasks,
  tests or type checks read the reached package or file.
  One package's selection falls back to the present rule,
  its users through the manifests and task and tsconfig edges,
  when its files hold an import the graph cannot resolve,
  a file it cannot parse,
  a manifest it cannot read,
  or a changed `package.json` whose `exports`,
  dependencies or `scripts` changed (`src/ci-push-checks-package-tests-import-selection.ts`).
- Every package whose test or type check declares that it reads a changed file,
  the root `BUILD`'s `external_inputs_package_<path with / as _>` target,
  and the `sources` and `workspace_invalidation_sources` of those targets and of every target they run after,
  beyond what the root `BUILD`'s `sandbox_root_inputs` and `sandbox_tools` give every test.
  This is the reading `src/ci-push-checks-catalogue-coverage.unit.test.ts` holds the other checks to;
  `src/ci-push-checks-package-tests.unit.test.ts` holds this check to it.
- Every package the record names red.
  A red package that no longer declares a test or a type check target stays red;
  one that left the tree,
  that another check now runs or that an exemption names is let go.
- `package/monorepo-task/core-exec`,
  whatever else the push reaches,
  and one package for each way the tests run,
  when a file the job itself runs changes.
  The sample chooses,
  from the commit under test,
  the tested package of each way with the least measured time
  (`src/ci-push-checks-package-tests-sample.ts`).
  The ways are what `src/ci-push-checks-package-tests-one-package.ts` and the runner needs tell apart:
  type check,
  unit test,
  window test,
  other test task and no unit test task,
  and each kind of need the runner's needs separate:
  user manager,
  user namespaces,
  system node,
  rust toolchain,
  rust component,
  tool,
  Ubuntu package,
  Pants task,
  container image,
  LFS files and environment variable.
  A package measured at more than `SAMPLE_PACKAGE_LIMIT_MILLISECONDS` is not tried for its way alone.
  The daily run tests every package,
  and so tries the ways only such packages fill.
  The plan's reason line names the changed program,
  those ways,
  and how many packages the sample adds.
- Every testable package when a change reaches them all:
  `BUILD` and `pants.toml`,
  which Pants reads for every target it runs,
  the compiler options of `package/config/typescript/`,
  which some packages take without declaring the dependency,
  the packages `package/pnpm-override/` puts in place of others in every sandbox,
  `.browserslistrc` and `browserslist-data.lock.json`,
  which `file-enforcer write` resolves into the file every build reads its targets from,
  a change of `node`,
  `pnpm` or `pants` in `chromapm.lock.json`,
  and a change of `pnpm-lock.yaml` that reaches them all.
  The list is `src/ci-push-checks-package-tests-inputs.data.ts`,
  and each path there names the line or tool that reads it.

The files the job itself runs are read from the commit under test by `ci-push-checks-package-tests-job-files.ts`,
so no list of them is kept:
the programs the job's judging and preparing steps and their composite actions start,
the programs the preparation and every package's type check and test targets start,
and the exact files those import,
directly or through other files,
resolved through each workspace package's `exports`;
no whole source folder of another package is taken.
A file a program imports only types from does not count:
Node drops an `import type` before it runs the program.
The steps that only read out the job's result,
record its state or upload an artifact count for nothing.
A change to one of them is no longer one that selects every package:
it selects `package/monorepo-task/core-exec`,
whatever else the push reaches,
and the sample described under "What a push selects".
The rest of the package that holds most of them,
`package/monorepo-task/core-exec`,
is tested like any other package.
This check does not use the plan's other shared inputs,
nor the root files `sandbox_root_inputs` gives every test as cache inputs:
a change to a root file the check's programs and tools do not open selects no package,
or only a package whose own tasks declare that file.
So `.gitignore`,
`oxlint.config.ts` and `chromapm.plan.jsonc` are not shared inputs of this check,
and `speed_test_entries.json` is read by the package test kinds check alone
(`src/package-test-kinds-check.ts`),
not by this one.
Every one of them is still checked by the daily run,
which starts this check over the whole tree whatever changed
(`src/ci-push-checks-per-package-decision.ts`,
the `schedule` branch).

The root `BUILD` is read by its content,
as "A change of the root `BUILD`" says.
The inputs that change many times a day are read more closely:

- `.github/workflows/` and `.github/actions/` select only the packages that declare they read them,
  by the project's choice:
  starting every package's tests for each workflow change would cost far more than it finds.
  The composite actions this job itself uses are among them,
  so a change to one that breaks other packages' tests is found by the daily run.
- `pnpm-lock.yaml` selects the packages whose own lock entry changed or whose resolved dependencies changed,
  direct or through other packages,
  and every package when the lock's settings,
  its pnpmfile checksums or the repository root's own dependencies changed.
  Replayed over the 159 commits without a second parent that changed the lock in the fourteen days before 2026-12-24T17:11:34-05:00,
  15 reached every package and the rest a median of one.
  `ci-push-checks-per-package-lock-layout.ts` reads pnpm's layout line by line;
  a test compares its reading of the repository's lock with a YAML parser's.
- `pnpm-workspace.yaml` is read by its content:
  a change of one `catalog` entry selects the packages whose manifest declares that tool from the catalog and their
  dependents,
  and any other change of the file selects every package
  (`src/ci-push-checks-package-tests-per-entry-inputs.ts`).
- `sandbox-deps.json` is read by its content:
  it holds one entry for each package and `package/monorepo-task/pants-build/src/sandbox-setup.ts` reads it for every
  target that runs in a sandbox,
  so an entry's change selects that package and its dependents,
  and a change of the root entry selects every package.
- `unit_test_exempt_packages.json` is read by its content:
  it holds one entry for each package and `src/root-unit-test-discovery.ts` reads it for every package's `test.unit`,
  so an entry's change selects that package alone.

An input that cannot be read selects every package,
and the browser tests check keeps its own selection over the package tests check's shared patterns
and the root files the root `BUILD` gives every test.

The declared inputs are not complete:
they were written by a generator that was removed and are kept by hand since.
A change to a file no entry names starts the tests that read it only when another change selects their package,
and each start of the suite and the nightly run,
which runs everything,
notices it meanwhile.
The root `BUILD`'s `external_inputs_package_monorepo-task_core-exec` target names every file outside the package that
the unit tests open,
as narrowly as the rented-machine recording showed,
except workspace dependency sources that `workspace_sources_package_monorepo-task_core-exec` already names,
the root files and tools every test is given,
and the wide reads listed next.
The two crate-release step tests start the planner through
`new URL('../../../crate-release/cli/src/', import.meta.url)` and dynamic imports inside a string,
so `package/crate-release/cli/src/**` is declared for them:
a change to any file there starts core-exec's suite.
The `package-test-kinds` check (`src/package-test-kinds-foreign-reads.ts`) runs on every push over the whole checkout:
it refuses a TypeScript unit test or Rust test that names a tracked file outside its package in a string literal,
or a relative folder outside its package,
and no declaration covers,
naming the test,
the file or folder and the line to add to the root `BUILD`'s
`external_inputs_package_<path with / as _>` target.
A Rust test is an integration test under `tests/`,
a file named `*_test.rs`,
`*_tests.rs` or `tests.rs`,
or a source file that declares a test.
The Rust reader reads the string literals `package-test-kinds-rust.ts` collects,
`include!`,
`include_str!`,
`include_bytes!` and `#[path]` paths relative to the source file,
and paths assembled from literal pieces by `.join(...)` or `concat!`.
It accepts a declaration in the crate's test target `workspace_invalidation_sources`,
in the root `BUILD`'s `external_inputs_package_<path with / as _>` target,
in `ci-push-checks-rust-tests-extra-reads.data.ts`,
or through a crate's Cargo `path =` dependency.
A test that reads much of the repository,
such as every package manifest,
every `BUILD` file or every TypeScript file,
stays in the unit suite;
its wide reads are not declared,
and it is named in `WIDE_REPOSITORY_READ_TESTS` with what it reads and who notices meanwhile:
each start of the suite and the nightly run,
which runs everything.
The Rust test `package/dependency-catalog/core-native/tests/golden.rs` reads every manifest outside `package/game`,
`rust-catalog.toml` and the `rust-catalog` rule of `file-enforcer.config.jsonc` as well,
and the root `BUILD`'s `external_inputs_package_dependency-catalog_core-native` target declares them,
so a change to one starts that crate's tests alone in the Rust tests check.
A test that only names sample paths,
such as a fixture path passed to a selection function or a path written into a fixture checkout,
stands in `FOREIGN_READ_EXEMPTIONS` as a test with the reason
`hands made-up changes to a selection`,
not path by path;
an exemption that no longer matches a foreign literal in its test fails the check.
The check still refuses an excused test's literal passed directly to a file-reading call,
such as `readFile(...)`,
`readFileSync(join(root, '...'))` or Rust's `fs::read_to_string(...)`.
It does not see a path held in a variable,
built by a template,
returned by a helper that reads the file,
built by `format!` with a value or `env!`,
opened by a child process,
or made by a macro other than the ones named;
a test that gains such a read stays invisible until a change selects its package.
The `package-test-kinds` quick check runs `repository-document-claims.unit.test.ts` on every push
(`src/package-test-kinds-quick-checks.ts`),
not in the package's unit test task:
it takes under a second in the quick job,
and all tests moved there stay under three seconds together,
and nothing else notices a document that says something false.
The unit test runner leaves that file to the quick check.

#### What counts as a pass

A package passes when each of its tasks that the check runs ends with status 0 and Pants ran a target,
and its type check printed a `TSFILE:` line,
which the compiler writes for the build information it emits
(`listEmittedFiles` in `package/config/typescript/tsconfig.options.json`).
A target that is the compiler itself,
with no `tsrs-filter` wrapper,
prints nothing when it finds nothing
(`package/zfs/request-to-openzfs-kernel-device`,
with `composite` off),
so its status alone answers.
The tests run whatever the type check answered,
so one push names both,
and the further tasks run in one call when they may share one,
alone otherwise,
and each alone once more when a joint call is red.
The log holds a `task-time <task> <milliseconds>` line for each of those further tasks,
from its completed line in the joint call or from its own run,
which is what a task's place on the list of tasks no job runs is weighed by.
The check reads no `[PASS]` line,
and needs none:
a test file that ends with status 0 without having run or skipped a test fails its package,
by the harness and by the preload the discovery program starts every file with
([the line a test file ends with](../../test-harness/core/README.md#the-line-a-test-file-ends-with)).
Each passing file ends with `[PASS] <file>: <n> tests`.
The discovery program names each file as it ends,
which the check quotes for a file that failed,
and fails a package with no unit test file,
except a package `unit_test_exempt_packages.json` names,
which passes having run nothing and says so in a warning line.

#### What the Oxlint check reports as well

The shared Oxlint configuration sets `typeCheck: true`,
so the Oxlint package check already reports compiler errors in the files it lints.
Errors planted in `package/numeric-format/core` on 2026-12-24 were reported by both checks
(an assignment of the wrong type,
a missing module,
a missing return,
an unused parameter,
a changed signature in an imported package,
a file left out of `include`,
and an unknown `types` entry).
Only the type check reported an error in a file under a folder Oxlint ignores (`src/logs/`),
and no tracked source file lay in such a folder that day.
What the type check adds is therefore:
packages with a `lint.types` target and no Oxlint task,
files Oxlint ignores,
diagnostics a dependency's source gets under its consumer's compiler options,
and the package's own declared check run as it declares it.

#### The record

The record step's name carries `state=0` or `state=<count>:<folder>,...`,
with `part=<index>/<total>` when the matrix has more than one leg,
as the Oxlint check's does.
The count and the folder shape let a cut name be told from a whole one,
and a name that reads as malformed tests every package.
A record store that cannot be read fails the check without running it,
as for every heavy check.

One part of a package is stopped after twenty minutes,
with everything it started,
and the package is red for it,
so a test that never ends does not take the rest of its leg.
That limit is the limit of a part (`PART_LIMIT_MILLISECONDS` in `ci-push-checks-package-tests-task.ts`),
with its reason beside it:
the slowest measured file took 376 s on a rented machine,
the part target is 8 minutes,
and 1,200 s ends before the leg's 30-minute start limit.
A printed line is cut after 32,000 characters,
because a failed test of one package printed a line of a million characters
that held its leg for minutes (run 51688631828).

A leg stops starting packages and parts after `START_LIMIT_MINUTES` and records the ones it did not start as red,
so its record step still runs inside the job's time limit and the next push tests them.
A leg whose package or part list is empty fails and records nothing.

The leg's last step is the one every job with a check ends with:
it turns the job red and prints the command that runs each red package again.
The commands are what the leg's step publishes:
the type check or the tests that failed,
the discovery command of a red part,
or the build or needed task that kept them from running.

#### What a package needs of the runner

`ci-push-checks-tested-package-runner-needs.data.ts` holds one entry for each package whose tests need something before they start,
with its reason:
a lingering user manager,
unprivileged user namespaces,
the job's Node on the system path,
a control group of the process's own,
a tool of `chromapm.lock.json` that the repository-tools action installs,
a component of the locked Rust toolchain,
an Ubuntu package,
a Pants task run first,
the released forbidden-strings scanner installed,
a container image pulled first,
a variable in the environment of the package's own tests
or Git LFS files fetched first.
`ci-push-checks-package-tests-prepare-runner.ts` gives the leg what its packages need,
and the test loop runs the tasks,
pulls the images,
fetches the files and gives each package's tests their variables,
so a task that fails,
a pull a registry refuses or a fetch that fails is that package's red alone,
and a variable one package states reaches no other.
The checkout holds a Git LFS file only as its pointer,
so a package whose tests read one names the pattern that fetches it,
or makes what it reads itself.
A leg whose packages name the scanner need gets the release installed before its tests start,
through `forbidden-strings-cli-install.ts` with `GH_TOKEN` on that step alone,
and the scan tests then take the installed scanner from `PATH`.
A leg without such a package installs nothing.
When the release cannot be downloaded,
the install step fails and names the download,
so the leg ends red before any test starts.

A package whose tests fail without what they need is given it,
and no variable that says an absence is known is set for what a hosted runner can have.
`package/pi-shared/subagent-driver` needs a user manager,
Podman,
which the runner image holds,
its container test's image and `systemctl` and `systemd-run` in `/usr/bin`,
which the runner image holds too,
so it runs with none of its `_ABSENT_ACKNOWLEDGED` variables for them.
One test of one of its files needs this repository's Git wrapper as the `git` on `PATH`,
which the runner's `git` is not,
so its tests alone are given `PI_SUBAGENT_GIT_WRAPPER_ABSENT_ACKNOWLEDGED=1`
and that test is skipped and counted as skipped.

#### What is built first

The workspace packages whose built output a package's TypeScript files import are built first,
each before the one that imports it,
read the same way as for the Oxlint check.
The package is then built by its own `build` target when it declares one,
as its `buildAndTest` target does,
because a test that runs the built program imports nothing a scan of imports can see;
its `build.js` runs first when its `build` target does not run it.
Where the package's `test.unit` target runs that build itself,
as most do since 2026-12-25,
the check leaves the build to it and runs the type check after the tests,
which may read what was built.
Building such a package twice took 2.9 s of each,
19% of the time the check spent on 82 packages (run 51833298502).
A build that fails is then named by the test task's lines.
A package that is only type checked here is built only as far as its own imports need.
`ci-push-checks-tested-package-runner-needs.data.ts` names the packages built otherwise,
each with its reason.

Every package of a leg is built and tested in one checkout,
so a test that walks the repository sees what the leg built before it.
Nothing keeps packages that share a costly build together on one machine yet.

### The browser tests check

Status:
unapproved and non-final,
written by Claude on 2026-12-24,
no review by another vendor has read it.

`browser-tests` runs the browser and end-to-end test files of every package a push can have changed,
in its own job,
`browser-tests`,
which needs only `quick`.
It is a job of its own because it pulls the Playwright image,
which the unit tests must not wait for.
A file's name says what it is
(`src/ci-push-checks-browser-tests-kinds.ts`):

- `*.browser.test.ts` runs by `//:test.browser` (`playwright.browser.config.ts`),
  in Chromium,
  Firefox and WebKit;
- `*.e2e.test.ts` runs by `//:test.e2e` (`playwright.e2e.config.ts`),
  in Chromium and Firefox.

No list names the packages or the files:
a package is one with a tracked test file of either name.

#### What a push selects

The selection is the one the package tests check uses,
over the packages with browser or end-to-end tests:

- A package whose files changed,
  or that depends on a changed package,
  through its manifest,
  through a task its `build` or `bundle` targets run first,
  through what the harness server gives its pages,
  or through a relative path its `tsconfig.json` names.
- A package whose build targets declare they read a changed file.
- Every package the record names red.
- The suites the push reaches and one suite for each test kind,
  the suite with the least measured time,
  when a file the job runs changes;
  the plan's reason line names the changed program and how many packages the sample adds.
- Every suite when an input all suites share changes:
  what selects every package for the package tests check,
  `playwright.Dockerfile`,
  `playwright.browser.config.ts`,
  `playwright.e2e.config.ts`,
  `playwright/`,
  and the two files the root tasks `//:test.browser` and `//:test.e2e` load to start their container,
  `package/container-limit/core/src/` and `package/test-harness/core-matrix/src/pnpm-store-mount.ts`.

The root `BUILD` is read by its content,
as "A change of the root `BUILD`" says,
rather than selecting every package as it does for the plan's other checks.

#### What is built

For each package,
in order:

- each package whose built files the harness server gives its pages,
  and then the package itself,
  by its `build` target,
  each after the workspace packages whose built output its TypeScript imports,
  as the package tests check builds them;
- the package's `bundle` targets.

What the harness server gives a suite's pages is read from `playwright/harness-routes.json`,
the table of URL prefixes to built folders that `playwright/serve.ts` reads too.
A suite whose test opens `/` gets the packages `playwright/test-harness.html` imports,
and a suite whose test names a prefix of the table gets that package.
Only the test files themselves are read for this,
not the files they import.
An end-to-end file opens its page from disk,
so it gets what its own package's build writes
(`package/dom/core`'s `build` target makes the neutral bundle its page loads).

#### What runs and what passes

One package after another,
and for each kind of file it holds `pants --no-pantsd run <task> -- --reporter=list --retries=0 <files>`,
with that kind's task,
so a test that fails once is red and no second attempt hides it.
The job sets `CONTAINER_LIMIT_DISK_WEIGHT=off`,
because a hosted runner refuses a container with a disk weight.

A package passes when each of its runs passes:
the task ends with status 0,
every one of the run's files has a test the reporter listed,
each browser of that kind has one,
at least one test passed and none failed.
The reporter's line shapes are Playwright's own
(`src/ci-push-checks-browser-tests-report.ts`);
an upgrade that changes them turns every package red,
since no test is then read as listed.

A red package's error line names it and the first tests that failed,
the run's last lines name all of them,
and the job's last step prints the command that runs its files again.

#### The record

As the package tests check's:
`state=0` or `state=<count>:<folder>,...`,
with `part=<index>/<total>` when the matrix has more than one leg.
A selected package that holds no test file of either kind any more is red,
and stays red until it holds one again or leaves the tree.

#### Naming packages in a manual run

```sh
# package/monorepo-task/core-exec/README.md, one branch's browser tests of two packages
gh workflow run push-checks.yml --ref <branch> --field checks=browser-tests --field packages='package/wc/app package/rss/app'
```

#### Shards and time

`ci-push-checks-browser-tests-shards.ts` sizes the shards from each suite's measured time
(`ci-push-checks-browser-tests-times.data.ts`),
aiming at 15 minutes a shard,
and each further shard pulls the image again.

On hosted `ubuntu-latest` runners,
in runs 51713914393 and 51718066724 of 2026-12-25 UTC:

- pulling the image took 25,
  29 and 35 s in the three legs;
- a suite took from 10 to 32 s with its builds;
- every suite of run 51718066724 passed with no retry,
  and its slowest case took 7.2 s,
  against Playwright's bound of 30 s for one case.

One passing run of each suite does not show that none is flaky.

In run 51729054385 of 2026-12-25 UTC,
`package/dom/core`'s 48 end-to-end cases and its build took 18 s,
the slowest case 3.1 s,
and the job that held only that suite took 2 min 9 s.
On a developer machine at load average 127,
each worker's first Chromium context once passed Playwright's default of 30 s,
so `playwright.e2e.config.ts` allows a case 90 s.

#### What it does not run

End-to-end suites under `package-paused/`,
which the Playwright configurations leave out.

### Where the Oxlint and package tests run

Status:
unapproved and non-final,
written by Claude on 2026-12-27,
citing no owner acceptance and no review by another vendor.

A hand-started run with `machines=namespace` sends `oxlint-packages` and `package-tests` to Namespace machines only when
the check chooser itself runs on one.
`src/ci-push-checks-where-the-typescript-jobs-run.ts` holds that choice and names the runner needs a Namespace machine
cannot meet.
Oxlint reads source and runs no package test,
so every package can run there.
Package tests split the selected work into two groups:
one leg holds only packages whose needs a Namespace machine meets and takes a Namespace machine,
and another holds only packages whose needs it cannot meet and stays on GitHub.
An Ubuntu package,
a JDK's `jar`,
the Android tools,
a browser,
a lingering systemd user manager,
a control group of a process's own,
the hardware monitoring sysfs folder `/sys/class/hwmon`,
a `/proc` mount in a PID namespace of its own,
Podman in a privileged container,
a container image pull,
Git LFS files
and the released scanner all keep a leg on GitHub.
The check chooser writes each leg's `group` into the matrix,
and the leg's preparation and test steps read only that group's
packages.
`package/mvm/cli` names `own-control-group` because its libvirt placement tests refuse the root cgroup `/`,
where every
process on a Namespace machine stands.
`package/claude-cpu-cap/daemon` names `hwmon` for `/sys/class/hwmon`,
`package/pnpm-override/shim-proper-lockfile` names `mount-proc` for its PID namespace's `/proc` mount,
and `package/agent-wall/cli` and `package/terminal-recording/readme-images` name `podman` for their container tasks.

For the whole tree the package tests check makes thirteen legs:
six stay on GitHub and seven take Namespace machines.
Before this split nine of eleven stayed on GitHub,
because a single package whose needs a Namespace machine cannot meet
kept its whole leg there.
Oxlint takes two processors on a Namespace machine.
Package tests takes two processors:
in the whole-tree run 52134042516 the longest Namespace leg took 503 s,
and the
longest leg on GitHub in run 52086901771 took 468 s,
so 503 s is below the 702 s that is half as long again as 468 s.

Each Namespace leg publishes the check's outcome under `<id>-outcome-<shard>`,
with static output names for the most legs the check can make,
and the last job reads every Namespace leg the matrix names.
A Namespace leg that wrote no outcome or ended failure turns the commit red there,
though the job stays green so Namespace keeps its cache.
On GitHub's machines the job conclusion answers for every leg.

### Where the Rust checks run

Status:
unapproved and non-final,
written by Claude on 2026-12-26,
revised by Claude on 2026-12-27,
no review by another vendor has read it.

The check chooser decides once for the whole run which checks take Namespace machines:
`ci-push-checks-which-checks-take-namespace.ts` gets every selected check's end on GitHub's machines
(longest shard and setup included) and on Namespace machines,
and moves the smallest set of checks that ends the whole run at least twelve minutes sooner.
Checks whose machine is fixed count with the time they end,
and after each move the checks that now end last are asked about.
The check chooser hands that answer to each shard matrix and logs the run's end,
what moved,
and any assumed time.
A check that takes Namespace machines takes one of 16 processors for the closure rule,
and one or two for the Rust lint and Rust tests checks.
The closure rule check takes one when it takes any.
When the time one of the two other checks is expected to take on a Namespace machine is above ten minutes,
it takes two Namespace machines and cuts its crates over them;
below that it keeps one.
`ci-push-checks-where-the-rust-jobs-run.ts` decides that number for both checks,
from the measured times of the selected crates and never more machines than crates.
The Rust tests check runs several crates at once there:
with an empty cache one machine took 1,537 seconds for its whole step over 83 crates
(run 51985617526),
where 78 crates took 2,179 seconds one after another
(run 51965926356),
and with the last run's build in the cache several at once took 661 seconds
(run 51974561335).
`RUST_TESTS_TIMES_FASTER_ON_NAMESPACE` holds the figure for an empty cache
(`ci-push-checks-rust-tests-shards.ts`).
There the crate with the longest listed time starts first,
and the crates whose needs name `runs-alone` run after all others.
Those times come from runs over every package,
where an earlier crate has compiled what a later one shares.
A part run took Clippy more than twice as long for the same crates
(runs 52038703240 and 52046965297),
so the check chooser counts them twice
(`RUST_LINT_TIMES_LONGER_IN_A_PART_RUN` in `ci-push-checks-rust-lint-shards.ts`).
The check chooser writes each leg into the check's matrix with its `shard` and `shards` and `namespace`,
which the job's `runs-on`,
its name and its last step read,
so the number of legs and the machine always fit each other.
Each leg finds its share of the crates through the check's shard reader,
which deals the crates longest first onto the lightest machine and breaks ties by folder path,
so the same selection gives the same crate to the same machine on every run as far as the times allow.
Two machines keep two cache volumes,
so a crate whose build a machine already holds finds it there on the next run.
A crate whose needs name `runs-alone` stays in one leg,
where the pool runs it while no other crate of that leg runs.
A plan that itself runs on a GitHub machine sends them there:
the daily run,
a request from a fork,
and every run while the repository variable `PUSH_CHECKS_ON_GITHUB_MACHINES` is `true`.

On such a machine `.github/actions/namespace-machine-setup` binds the folders the cache volume keeps:
Cargo's registry and Git folders,
pnpm's store,
the build folder of the locked toolchain,
the file-time list file and the IDE target folder.
The list gives unchanged tracked files and an unchanged watched system library folder a time older than the cached build,
and gives changed content the present time,
while Cargo's configuration selects content fingerprints for crate sources.
Each check has a volume of its own for every machine it takes,
and one leg takes every selected package,
or each of two legs takes its share,
so the volume holds what its crates built.

Namespace keeps the volume only of a job that ends green
(run 51950381251).
On one machine and on each of two the last step of such a job names the red packages and does not turn the job red.
The step of the check stays red,
each Namespace leg publishes the check's outcome under a name with its shard number
(`rust-tests-outcome-<shard>` or `rust-lint-outcome-<shard>`),
with a static output name for each of at most `MOST_NAMESPACE_LEGS` Namespace legs
since GitHub takes no matrix value in an output key,
and the job `status` asks for the outcome of every Namespace leg the plan's matrix names.
A Namespace leg that wrote no outcome is not passed,
so a leg that never started does not look green,
and a red leg turns the run red while Namespace keeps the volume.
On GitHub's machines the job conclusion answers for every leg.
A job with a green mark on a Namespace machine therefore does not say that its check passed:
read the job "one status for this commit".
On GitHub's machines the last step still turns the job red when a check failed.
Each leg records its part of the pass as `part=<index>/<total>`,
and the check chooser joins the parts when every one is present.

The 75 crates of run 52071599303,
dispatched by hand with only `rust-tests` and `rust-lint`,
took two Namespace machines on branch `perf/monorepo-task-core-exec-two-namespace-machines-for-a-long-rust-job`
in runs 52083386231 (the first,
filling the volumes) and 52087038391 (the measurement),
both at commit `ee0fb526432`:

- The Rust tests job:
  leg 1 ended in 563 and 813 seconds,
  its test step in 414 and 674 seconds,
  where its crates' own times add to 877 and 1,804 seconds
  and the longest is 158.8 seconds (`package/chromapm/cli`) in the first run
  and 265.8 seconds (`package/ide/app`) in the second;
  leg 2 ended in 331 and 345 seconds,
  its test step in 239 and 256 seconds,
  where its crates add to 970 and 1,002 seconds
  and the longest is 238.4 and 255.9 seconds (`package/music-player/desktop-app`).
  One machine took 1,215 seconds for the same crates in run 52071599303,
  so leg 1 in the measurement ended 33.1 percent sooner,
  three seconds short of a third.
- Clippy:
  leg 1 ended in 155 and 157 seconds,
  its lint step in 44 and 49 seconds;
  leg 2 ended in 165 and 408 seconds,
  its lint step in 47 and 302 seconds,
  where one machine took 974 seconds in run 52071599303.

Each leg takes the same listed sum,
3,862 and 3,861 seconds for the 75 crates,
but the times beside other crates are not the listed one-after-another times,
so the real work differed between the legs (1,804 against 1,002 seconds of tests in the measurement).
Another run's leg 1 took 1,052 seconds (run 52084566887),
and its crates' listed sums are what the cut still balances.

### The Rust lint check

Status:
unapproved and non-final,
written by Claude on 2026-12-24,
revised by Claude on 2026-12-26,
no review by another vendor has read it.

`rust-lint` runs the rustfmt check and the Clippy targets of every Rust crate a push can have changed,
in its own job,
`rust-lint`,
which needs only `quick`.
Each matrix leg is one shard;
`ci-push-checks-rust-lint-shards.ts` sizes the shards from each crate's measured time
(`ci-push-checks-rust-lint-times.data.ts`,
which loads `ci-push-checks-rust-lint-times.data.json`) and gives each shard its crates longest first.
`ci-push-checks-rust-lint-job-run.ts` runs up to the machine's share of crates at once,
read from the machine's processors and memory by `ci-push-checks-rust-crates-at-once.ts`,
the pool both Rust checks share.
Each crate reserves two and a half processors and 4 GiB,
beside 2 GiB for the runner,
Node and Pants:
a hosted GitHub machine of 4 processors and 16 GiB runs one crate after another,
and a Namespace machine of 16 processors and 32 GiB runs six at once.
Two at once on GitHub saved nothing,
115 machine-minutes against 117
(run 51952473669),
because one crate's compilers keep its four processors busy.
Six at once on Namespace took 623 seconds for all 91 crates with nothing built before
and 264 with what the last run built
(runs 51946926452 and 51948528397).
Each crate's own targets still run in order,
because they share its build folder,
and the crates run in the bounded pool of `run-in-a-bounded-pool.ts`,
wrapped by the shared `runCratesInBoundedPool`.

Each crate's output is buffered while it runs and printed as one `::group::` when it is done,
so two crates' lines never mix.
While crates run,
a line names the crates still running every tenth of one task's limit,
with the seconds each has run,
so a hanging crate is visible before its task is stopped.
`cargo fetch --locked`,
each target through Pants,
and the Clippy runs for other systems
(see "Code Linux does not compile") all write into that one group.
The error annotation,
the red list,
the state token,
the summary lines,
the start limit and the task limits are unchanged.
A prerequisite task that only prepares a container image is left out in a job that runs the crate on the runner itself,
which is `rust-lint`,
`rust-tests` and the release workflows' `tests` job for `package/ide/app`.
The measured-time line keeps the form `measured-time rust-lint <folder> <milliseconds>`.

#### What the measured times mean for the shards

The list `ci-push-checks-rust-lint-times.data.json` holds GitHub's times,
one crate after another.
A new crate has no listed time until a night has run;
`package/system-monitor/app` alone took 410 seconds in run 52073946953 where the check chooser expected 60.
The job prints the measured-time line only when it ran one crate at a time,
which is how GitHub's machines of 4 processors and 16 GiB run,
and prints none when crates ran beside each other,
so a time measured beside others never enters the list as if it were the same thing.
The nightly renewal reads the scheduled runs of `main`,
which run on GitHub's machines,
so it renews the list with one-after-another times.
The warning for a crate far longer than its listed time compares the same shape of run.
The Rust tests check shares the pool and prints its measured-time line under the same rule,
so a time measured beside other crates never enters `ci-push-checks-rust-tests-times.data.json`.
The sum of the times is how long one leg takes on GitHub,
and `ci-push-checks-rust-lint-shards.ts` sizes the shards from that sum,
giving each shard its crates longest first.
A single crate longer than a leg's target still bounds that leg's wall time,
and no extra shard shortens it.

#### Why it is a job of its own

The closure rule job selects nearly the same crates and compiles them,
so its legs were the first place to put Clippy.
Measured on one runner,
in run 51689544824 of 2026-12-24,
on `before-enter/cli`,
`file-manager/app`,
`fs-id/core-rust`,
`git-policy/cli` and `forbidden-strings/cli`:
the closure rule check took 629 s,
and the same crates' format check and Clippy,
each through its own target,
took 628 s more.
Its legs would have run about twice as long,
and a crate red for Clippy would have been checked again by the closure rule on every push,
because the two would share one record.

The two checks share no build as they stand:
29 of the 83 `lint.clippy` targets lint the release profile (counted on 2026-12-25),
and Pants hands a task no `CARGO_TARGET_DIR`.
Pants gives Cargo only `PATH`,
`HOME`,
`CARGO_HOME` and `RUSTUP_HOME`,
so a build folder set in the job's environment does not reach Clippy;
a `.cargo/config.toml` one folder above the checkout does.
`cargo clippy` in the dev profile,
run by hand in the folder the closure rule had just built,
took 72 s for `git-policy/cli` where its target took 310 s,
which the check gives up to run each crate's own target.
One target folder for all crates,
set in the Cargo home's configuration,
saved nothing:
the same five crates took 23,
45,
7,
333 and 250 s with it and 22,
47,
7,
310 and 242 s without.

A leg spends about 163 s before its first crate.
The first run over every crate,
run 51699312042 of 2026-12-24,
took 98 runner-minutes in eight legs,
20 of them for `package/ide/app` alone.

#### What it lints

No list names the crates.
Every folder under `package/` that holds a `Cargo.toml` is a crate of the check,
the fuzz and bench sidecars too,
except two:
a test's own crate,
whose path holds `tests` or `fixtures`,
and `package/music-player/android-app/rust`,
whose `lint.clippy` the `music-player-android-app` check runs with the Android NDK.

A crate's targets are read from its own `BUILD` file:

- `format.rust.check`,
  where the crate declares it.
  A crate that was not formatted when this check was added declares none,
  so its formatting is not checked.
- `lint.clippy`,
  or `lint.types` where the crate has no `lint.clippy` and the steps of `lint.types` run `cargo clippy`.
- `lint.clippy.windows`,
  where the crate declares it.

Beside those targets it runs each other lint task of a crate whose every body runs `slint-viewer`,
whose Cargo `check` asks for features its host Clippy does not compile,
or whose Cargo `run` is the sidecar lock check.
`crateLintTargetsOf` chooses them by what their targets run,
and `extraLintManifestFoldersOf` names another manifest an extra task reads,
whose locked dependencies the job fetches before the task runs.
A sidecar compile check is not run:
the Clippy of every direct sibling crate compiles what it compiles,
which `lintTasksClippyCovers` counts as covered only when every sibling has a Clippy run.
When a selected crate runs `slint-viewer`,
`ci-push-checks-rust-lint-job-libraries.ts` adds the tool and the Ubuntu packages it links,
and `repo-tools-setup` installs them before the crates' tasks run.

A crate is red,
named in an error annotation and in the run's last lines,
when a target or a run for another system ends with a status,
when Pants says it ran nothing,
when its dependencies cannot be fetched with `--locked`,
and when it declares no target that runs Clippy.

#### Code Linux does not compile

No list names these crates either.
`rust-code-for-other-systems.ts` reads the `cfg` and `cfg_attr` predicates of a crate's own `.rs` files,
and a crate has code for Windows or macOS
when a predicate is false for the job's machine and is not false for that system.
Its build script is left out,
because it is compiled for the machine that builds.

The job then runs the cargo arguments of the crate's own Clippy targets again,
in the crate's folder,
with `--target x86_64-pc-windows-msvc` or `--target aarch64-apple-darwin`,
which are targets releases build.
A crate whose Clippy target starts cargo through a script gets
`cargo clippy --locked --all-targets -- --deny warnings`.
Clippy links nothing,
so no Windows or macOS machine is needed,
unless a dependency's build script compiles C for that system.

A crate gets no such run for a system when one of these holds:

- its own Clippy targets name a compiler target of that system,
  as `lint.clippy.windows` does;
- `unit_test_exempt_packages.json` holds `rust-windows-clippy` or `rust-macos-clippy` for it,
  with why.
  The run prints the reason each time it passes the crate over.

`package-test-kinds.ts` refuses an entry that no longer leaves anything out,
and a changed entry lints its crate again.

Read from the sources,
so not covered:

- code for another CPU on Linux alone,
  such as `all(target_os = "linux", target_arch = "aarch64")`;
- what a macro other than `cfg_select!` chooses without writing a `cfg` predicate in the crate.

#### What a push selects

- A crate whose sources,
  `Cargo.toml` or `Cargo.lock` changed,
  and every crate that depends on it.
- A crate whose `BUILD` file,
  `clippy.toml`,
  `rustfmt.toml`,
  toolchain file,
  `.cargo/config.toml` or `.slint` files changed,
  that crate alone.
- Every crate the record names red.
  A red crate the tree no longer holds is let go,
  because its step could only fail on it for ever.
- A crate whose `rust-windows-clippy` or `rust-macos-clippy` entry changed.
- One crate for each way the job treats crates when its own program,
  a composite action it uses,
  or the lines of its job in `push-checks.yml` changed:
  plain crates,
  crates needing Ubuntu packages,
  crates with a build prerequisite,
  and crates with a Windows Clippy target,
  with the least measured time of each way
  (`src/ci-push-checks-rust-sample.ts`).
  The plan's reason line names the changed program and says how many crates the sample adds.
- Every crate when a change reaches them all:
  the root `.cargo/config.toml`,
  `clippy.toml` or `rustfmt.toml`,
  the Rust toolchain action and `rust-toolchain-setup.ts`,
  the programs that decide which code other systems get,
  the `rust` or `zig` row of `chromapm.lock.json`,
  and the lists read by their entries
  (`ci-push-checks-rust-lint-inputs.data.ts`,
  `src/rust-ubuntu-packages.ts` among them).

A change to the workflow outside this job's lines or to another program of this package selects nothing,
by the same reasoning the Android app check narrows its inputs with:
it cannot change a crate,
and the daily run lints every crate whatever changed.

The crates are reached as the closure rule check reaches them
(`ci-push-checks-rust-crates.ts`).
The two checks keep separate records,
so a crate that is red for Clippy is not checked again by the closure rule until something it reads changes.

#### The record

The record step's name carries the red crate folders,
as the package tests check's does.
A record store that cannot be read fails the check without running it.

A leg stops starting crates after `START_LIMIT_MINUTES` and records the ones it did not start as red.

#### What a crate needs of the runner

- Ubuntu packages,
  through `crateLegNeedsOf` of `src/ci-push-checks-rust-tests-leg-needs.ts`,
  so a host Clippy has every package its tests install,
  including `RUST_UBUNTU_PACKAGES` of `src/rust-ubuntu-packages.ts`,
  which the closure rule job reads too.
- The locked toolchain as rustup's default,
  because Pants runs a task without `RUSTUP_TOOLCHAIN`,
  and the compiler targets the crate's Clippy commands name after `--target`,
  such as `x86_64-pc-windows-gnu`,
  and those of the runs for code Linux does not compile.
  `ci-push-checks-rust-lint-job-toolchain.ts` does both.
- Zig,
  which `package-paused/terminal/app` builds its terminal library with,
  `dylint-link`,
  the linker the Cargo settings of `package/linter/monochromatic-lint-closure` name,
  and `cargo-about`,
  which `package/ide/app:notices` runs on the runner.
- No incremental cache and no debugging data,
  in the Cargo home's `config.toml`,
  which Pants passes on.
- Outside `rust-lint`,
  `rust-tests` and the release workflows' `tests` job,
  for `package/ide/app`,
  the terminal's container image,
  which its `lint.clippy` builds its own image from
  (`ci-push-checks-rust-job-prerequisites.data.ts`,
  which the Rust tests check reads too).

### The Rust tests check

Status:
unapproved and non-final,
written by Claude on 2026-12-24,
revised by Claude on 2026-12-26,
no review by another vendor has read it.

`rust-tests` runs the `test` target of every Rust crate a push can have changed,
on Linux,
in its own job,
`rust-tests`,
which needs only `quick`.
Each crate test puts this package's `cargo-nextest` link first on `PATH`,
and `CARGO_HOME/bin` on `PATH` after it,
which adds `--no-fail-fast` to a `nextest run` that names no fail-fast option,
so every red test of a red crate is named.
It also hands nextest `src/cargo-nextest-wrapper-ends-a-hanging-test.toml`,
which ends a test after five minutes and names it,
unless the crate's own `.config/nextest.toml` says otherwise:
a crate whose task is stopped as a whole prints no test's name.
Each matrix leg is one shard,
which fetches each of its crates' locked dependencies and runs the target through Pants.
`ci-push-checks-rust-tests-run.ts` runs up to the machine's share of crates at once,
read by the shared `ci-push-checks-rust-crates-at-once.ts`:
a hosted GitHub machine of 4 processors and 16 GiB runs one crate after another,
and a Namespace machine of 16 processors and 32 GiB runs six at once.
Each crate's output is buffered while it runs and printed as one `::group::` when it is done,
and a line names the crates still running every tenth of one task's limit.
After its tests and window test,
a crate's `inspect.*` tasks run too,
as the `Crate inspections` heading describes.
A crate whose needs name `runs-alone` waits for the others to end and runs while no other crate runs:
`package/nested-wayland-session/cli`,
whose Orca test of a Slint window heard nothing within 30 seconds beside others,
and `package/podman-shadow/cli` and `package/nearest-vectors/core-rust`,
whose speed tests say nothing or fail there.
The reason beside each need gives its measurement.
The measured-time line is printed only when one crate ran at a time,
so a time measured beside others never enters the list.

#### Which crates it can test

No list names the crates.
The check chooser reads every package's `BUILD` file from the commit,
and a folder with a `Cargo.toml` whose `BUILD` declares a `test` target is testable,
as is one that declares no `test` target and a `test.unit` target running Cargo,
which `package/wg/cli-quicker-exempt` alone does.
The scanner's and the linter's crates and the Git wrapper's sidecars were left out while their own jobs ran their tests,
and now their `test` targets run here,
once those jobs are gone.
Two kinds are left out:

- a crate whose `test` target another check's task runs,
  when a change in the crate's folder starts that check;
- a task an entry of `ci-push-checks-rust-tests-exemptions.data.ts` names:
  `package/cargo-shadow/cli`,
  whose suite `cargo-shadow-suite` runs as `test.push-check`,
  and `windows-access-rust` of `package/windows-firewall`,
  whose every test also runs on Windows in the Windows firewall tests check.

The `package/fy/cli-rust` tests run here,
and its runner needs fetch two sets of crates before its suite starts:
`crates-without-lock:package/fy/cli-rust/tests/runner-registry-prefetch`
for the registry crates its disposable fixtures resolve,
and `crates:package/fs-id/core-rust`
for the locked crates its fs-id calls need.

The firewall's other crates are tested on both systems:
they hold tests or expectations compiled only for systems other than Windows,
which a run on Windows cannot reach.
Their other tests therefore run twice,
once on each system.

A crate's Rust tests under any other target name are not run by this check:
`package/git-policy/cli` declares its library tests as `test`,
which a push runs,
and the tests that need more than a hosted runner has under `native.test.*`.
[Its README](../../git-policy/cli/README.md) says where those run.

#### Which crates a push selects

- A crate whose folder holds a changed file,
  and every crate that depends on it through `path =` entries of `Cargo.toml`.
  A `workspace:*` entry of a `package.json` selects nothing here:
  the crates declare only tooling there.
- A crate whose test target runs a changed package's task first,
  or declares that it reads a changed path outside its folder.
  The window test of a crate that has one counts too,
  so a change of `package/nested-wayland-session/cli` selects every such crate.
- Every crate the record names red.
- One crate for each way the job treats crates when its own program,
  a composite action it uses,
  or the lines of its job in `push-checks.yml` changed:
  plain crates,
  crates with a window test,
  crates needing Ubuntu packages,
  crates with a build prerequisite,
  and each kind of runner need a crate names
  (`src/ci-push-checks-rust-sample.ts`).
  The plan's reason line names the changed program and says how many crates the sample adds.
- A crate a changed entry of a list names
  (`ci-push-checks-package-list-changes.ts`,
  `src/rust-ubuntu-packages.ts` and the runner needs among them).
- Every crate when `.cargo/` or `pants.toml` changes,
  the Rust toolchain action or `rust-toolchain-setup.ts` changes,
  or when `chromapm.lock.json` moves the compiler,
  cargo-nextest or Pants.
  A tool only some crates name,
  such as zig,
  selects those crates when it moves.

A change to a workflow outside this job's lines or to a lint or format setting selects no crate.

Replayed over the 5,067 first-parent commits of `main` in the 14 days before 2026-12-24T18:49-05:00,
2,625 selected no crate,
744 one,
1,364 two or three,
247 four to ten,
65 more,
and 22 every crate,
13 of them for the tool lock alone.
The two sidecars of `package/git-policy/cli` that this check tests,
`cli.fuzz` and `cli.bench`,
were selected most,
1,513 and 1,360 times,
because they depend on the wrapper's crate.

A manual run of `rust-tests` may name the crates to test in its `packages` input.
It records nothing the check chooser reads.
Its record step names the red crates and,
as `looked=<count>:<folder>,...`,
the crates it looked at.

#### What passes

A crate passes when its target ends with status 0,
Pants ran it,
and each nextest summary it printed ran at least one test.
A filter that matches nothing is red:
nextest ends with status 4,
and where a target passes `--no-tests=pass` the summary still says that no test ran.
A crate whose inspection ends red is red too,
and the step names the task,
its exit status,
and the lines of output that state the cause.

#### The source navigator's program tests

`package/ide/app` compiles tests into `src/main.rs` and the modules it declares,
including `src/native` and `src/gpu_device_tests.rs`.
Its `test` target runs them on the runner in the test profile with `cpu-vulkan-for-tests` and `SLINT_EMIT_DEBUG_INFO=1`,
after the release library and integration tests,
so they draw through Mesa's llvmpipe CPU Vulkan adapter and none needs a graphics card.
The program tests in `test.native` and `test.annotations-native` rerun them in a container that takes the host's graphics card,
so no job starts those tasks.

#### Window tests

A crate whose `BUILD` declares a `test.wayland` target has a window test:
it starts the built program in the nested Wayland compositor (`package/nested-wayland-session/cli`),
with no window on anybody's screen,
and expects the program to open its window.
A leg tests every crate first and then runs the window test of each of its crates that has one,
in the same job,
so that a program built for its tests is not built again on another runner,
and no crate waits for the compositor's build before its tests start.
The compositor and every task two crates or a window test need are met once a leg,
and every crate waiting for one waits until it finishes,
or the compositor is taken from the GitHub cache when its key matches a build `main` saved.
The workflow's `hashFiles` hashes its own source and build,
its Cargo manifest and lock file,
the locked Rust toolchain
and the Cargo config the build reads into the key,
so a changed part never restores an older build.
Its only path dependency is a dev-dependency absent from the release build,
and a test fails if that changes.
A restored build is checked before a test uses it:
its `--version` must end with status 0.
A missing,
unreachable or unusable cached build makes the leg build the compositor as before,
and the step's log says so.
A leg that tests the compositor crate itself always builds it fresh.

A hosted runner has no graphics card.
The compositor draws with Mesa's software rasterizer,
and the job's log says which driver it lists (`--list-gpus`).
A window test is red,
never skipped,
when its session cannot start,
when it ran no test
and when the compositor cannot be built.
A crate with a red window test is red:
the step names the task,
carries the crate to the next push,
and keeps under `target/window-test-evidence` the task's output,
the program's and the compositor's logs
and a picture of the window when the compositor still ran to make one.
Only a red run uploads that folder,
as an artifact kept seven days,
as long as the releases keep theirs.

#### Crate inspections

After a leg's window tests,
it runs every `inspect.*` task of each selected crate that declares one,
read by name from the crate's `BUILD` file,
unless a group of the no-job-runs list names it or another workflow names it,
because that workflow runs it already.
That runs inspections no test replaces and leaves out those that need a graphics card or a running Plasma session,
which the list names with the reason.
The runner needs of `package/nested-wayland-session/cli` include `slint-viewer` and `wl-clipboard` for its inspections.
The crate's inspection tasks need its release binary,
so the first one on a machine with no cached compositor build pays that build once.
The source navigator's three inspections no test replaces run here too:
`package/ide/app`'s runner needs already include `slint-viewer` for `inspect.layout-constraints` and
`inspect.search-accessibility`,
and include `agent-browser` and `user-namespaces` for `inspect.find-reference`,
whose Chrome sandbox needs a user namespace.
Run 52031126754 of 2026-12-27 ran the three after the crate's tests and window test on a hosted machine:
`inspect.find-reference` took 4.0 s,
`inspect.layout-constraints` 2.5 s,
and `inspect.search-accessibility` 2.4 s,
beside the time the runner spends installing `agent-browser` and its Chrome.

Run 52021300570 of 2026-12-26 ran all eight of that crate's runnable inspections on a hosted machine with no graphics
card and no desktop,
and every one passed.
The tasks took 260.0 s together,
so `inspect.accent-color` does not fit under three minutes:
its 203.7 s includes 200.8 s building the release binary and 0.8 s running the inspection.
The other seven tasks took 56.3 s together
(`inspect.clipboard` 2.8 s,
`inspect.color-scheme` 5.4 s,
`inspect.input` 15.4 s,
`inspect.pointer-title` 8.7 s,
`inspect.resize-callbacks` 7.7 s,
`inspect.scale` 11.1 s,
`inspect.stalled-parent` 5.2 s),
and the eight inspection bodies took 40.6 s together.

#### What the runner is given

- The toolchain `chromapm.lock.json` records,
  made rustup's default,
  because Pants hands a task only the environment variables its target names and `RUSTUP_TOOLCHAIN` is not one of them.
- `$CARGO_HOME/config.toml` with no incremental cache,
  no debugging data,
  and `build-dir` in a folder of each workspace's own outside the checkout,
  as the developers' machine has it.
- The Ubuntu packages `rust-ubuntu-packages.ts` lists for a crate's compile,
  which the closure rule and Rust lint checks share.
- For a crate with a window test,
  the libraries the compositor builds with,
  Mesa's EGL and OpenGL ES with its software rasterizer,
  `dbus-daemon` and a font,
  named for each such crate.
- Mozilla's current Firefox package when a crate's `firefox` need is present and `PATH` has none,
  because Ubuntu 26.04's own `firefox` package installs the snap and a Namespace container has no snapd.
  `ci-push-checks-rust-tests-install-firefox.ts` compares Mozilla's signing key fingerprint before it writes the
  repository source, then installs through APT from `packages.mozilla.org`,
  asking again with growing pauses when that server fails.
  When Firefox cannot be installed the step says so and goes on:
  the crates of the leg are tested,
  and only the test that needs Firefox is red
  (see [`doc/troubleshooting/ubuntu-26-04-firefox-package-installs-the-snap.md`](
  ../../../doc/troubleshooting/ubuntu-26-04-firefox-package-installs-the-snap.md)).
- A Git at least as new as a crate's `git:<release>` need,
  with the page of its hooks,
  because the images of the machines carry different releases
  and Namespace's has no manual pages.
  When the runner's own Git will not do,
  `ci-push-checks-rust-tests-install-git.ts` installs the current one from the Ubuntu archive Git's own site names,
  after it has compared the fingerprint of the archive's key.
- A private `XDG_RUNTIME_DIR` for the window tests,
  where the runner has none.
- The tasks and the longer time limit `ci-push-checks-rust-job-prerequisites.data.ts` gives a crate,
  which the Rust lint check reads too;
  its container-only tasks are left out in `rust-lint` and `rust-tests`.
- What its tests need beyond that,
  in `ci-push-checks-rust-tests-runner-needs.data.ts`:
  Ubuntu packages,
  repository tools,
  a lingering user manager,
  unprivileged user namespaces,
  Firefox,
  a new enough Git,
  a task that has to run first,
  another crate whose locked dependencies are fetched,
  a fixture manifest whose dependencies are fetched without a lock,
  and `runs-alone`,
  a crate whose tests run while no other crate's tests run.
- `skip_global_compinit=1` in `/etc/zsh/zshenv`,
  so that Ubuntu's global `zshrc` loads no completions:
  on the hosted image it stops a test's shell with a question about insecure folders.

#### Shards and time

Run 51689012866 of 2026-12-24 tested 55 crates,
each compiled from nothing.
Their fetches,
builds and tests took 4,213 s,
of which 218 s were test runs
(a crate red in that run stopped at its first failing test),
and each leg spent about 2 minutes before its first crate.
It ran seven legs and billed about 93 minutes.
The longest were `package-paused/terminal/app` at 803 s,
`package/git-policy/cli.bench` at 345 s and `package/chromapm/cli` at 246 s.
`ci-push-checks-rust-tests-times.data.ts` holds each crate's time in `ci-push-checks-rust-tests-times.data.json`,
from which `ci-push-checks-rust-tests-shards.ts` sizes and fills the shards.
A leg stops starting crates after `START_LIMIT_MINUTES` and records the ones it did not start as red.

Run 51723767836 of 2026-12-24 tested the six crates that have a window test,
in two legs,
all green.
The compositor's release build took 2 to 3 minutes in each leg,
and the window tests took 4 to 11 seconds each,
because the crate's own test had built the program in release.
`package/browser-selector/desktop-app` is the exception:
its `test` builds in debug and its `test.wayland` in release,
so its window test took 292 s,
almost all of it compiling.
The job's log named the driver as `llvmpipe (LLVM 22.1.2, 256 bits)`,
the compositor's software rasterizer.

A run over every crate happens about once a day on a push,
when the tool lock moves the nightly compiler,
and once more in the daily run.

#### No cache of crate builds

No crate build folder is cached between runs.
The build folders of one run over every crate held 12,184 MiB without debugging data,
and the repository's cache cap is 10 GB,
about 9 GB of it in steady use
([the caching policy](../../../doc/decision/ci-caching.md)).
What the crates of one leg would save by sharing a build directory is not measured.
The one entry this check writes is the nested compositor's release binary,
restored only when the `hashFiles` key matches,
saved only by a run of `main` after a fresh build,
and pruned under the `nested-compositor-v1` family.
The key carries the runner's operating system and architecture,
so a leg never restores a binary built for the other architecture,
and the cache pruning groups each operating system and architecture under a family of its own.

#### The record

The record step's name carries the red crates in the same state token as the package tests check's,
and a record store that cannot be read fails the check without running it.

#### The publish workflow runs the same tests

The `test-crate` job of `.github/workflows/cargo-publish.yml` tests one crate before anything of it is uploaded
or released,
except an alpha,
which has no such job and no record (`package/crate-release/cli/README.md`,
"A crate's tests come before its upload and release"),
through this check's preparing step,
runner and tables.
`crate-publish-test-step.ts` is its step program,
`crate-publish-test-plan.ts` picks the task,
`crate-publish-speed-tasks.ts` reads the crate's speed tasks from its `BUILD` file through `measuresSpeed`,
and `crate-tested-record.ts` writes the records the publish and release jobs require.
The separate `speed-crate` job runs every speed task of a crate that has one and no `speedCheck` job of its own,
for alphas and rehearsals too,
through `crate-publish-speed-step.ts` and `speedTasksRedReasonOf`.
A red speed task writes no `speed.<crate>` record,
so only that crate is kept from being uploaded or released.
Where this check leaves a crate to another check,
the job runs that check's task;
where an exemption names no other check,
the crate is published with a warning that says it was not tested.
`package/cargo-shadow/cli` has an entry in `ci-push-checks-rust-tests-runner-needs.data.ts`,
which that job alone uses.

What the release side does with the record:
[the release package](../../crate-release/cli/README.md#a-crates-tests-come-before-its-upload-and-release).

### The container tests check

Status:
unapproved and non-final,
written by Claude on 2026-12-25,
no review by another vendor has read it.

`container-tests` runs the test tasks that need nothing but Podman,
in its own job,
`container-tests`,
which needs only `quick`.
It runs at night and in a manual run that names it,
never for a push or a request.
It is a job of `push-checks.yml` rather than a workflow of its own,
because GitHub accepts a manual run only of a workflow that is already on `main`,
and the plan,
the record store,
the status job and the suites that pin them exist for the jobs of that file.

#### Which tasks it runs

No list names them.
The check chooser reads every package's `BUILD` file from the commit,
and a task is one of them when all of these hold:

- its name has a word that says it tests or checks,
  such as `test` or `verify`,
  and it starts no other family,
  such as `lint`;
- its target,
  or a step of its own,
  declares `//:podman` in `runnable_dependencies`,
  or its name has the word `container`;
- its name has none of `mutation`,
  `fuzz` and `smoke`,
  and is not `test`,
  `test.unit` or `test.wayland`,
  which other jobs run or will run;
- no other check names it,
  and no exemption in `ci-push-checks-container-tests.data.ts` does.
  An exemption says what the task needs beyond Podman:
  a graphics card,
  arguments,
  `sudo`,
  or a sound server.

A new task that starts containers declares `//:podman`,
and is run from the next night on.
A task whose name or `BUILD` entry does not choose it can be named with its reason in
`ci-push-checks-container-tests-extra-tasks.data.ts`;
that list holds the source navigator's `inspect.*` tasks,
its release Clippy and its nextest config check.
The package tests job leaves these tasks to this job,
reading the same `testableContainerTasksOf` result,
so no task runs in both jobs.

#### What a night selects

The night reads what the last night recorded,
and selects each task that reads something changed since its last pass,
and each task that was red.
A task reads:

- the folder of its package,
  and of every package its package,
  its `BUILD` dependencies or its needs depend on;
- what it declares in `workspace_invalidation_sources` outside the folder,
  beyond the files every task is given;
- the resolved dependencies the pnpm lock gives its package;
- the tool lock rows every container task runs with
  (Node,
  pnpm,
  Pants,
  the Rust nightly,
  cargo-nextest and cargo-shadow),
  and the rows its package's images build with;
- the shared inputs in `ci-push-checks-container-tests-selection.ts`:
  the programs its script loads to build and bound images,
  and Cargo's,
  Pants' and the formatter's root settings.

A newer upstream CachyOS image changes none of these,
so a build it breaks is seen at the next night some other change selects the task.

The repository changes fast enough that most nights select every task:
the Rust nightly moves almost daily,
and a tool lock that moves it selects everything.

#### What a night costs

Measured on 2026-12-24 and 2026-12-25 in the manual runs that brought the tasks up,
and added up,
since no one run has run all of them.
The tasks take about 190 minutes of hosted runner,
planned as five legs of 32 to 58 minutes,
four at a time.
Each leg adds about two minutes of setup,
and the plan and the quick job about two each,
so a night that selects every task costs about 205 runner minutes and a little over an hour of waiting.
The IDE's language runtime,
which its tasks now prepare first,
was not measured apart and comes on top.
A task that is red today may take longer once it passes,
as the Git wrapper's gate did,
from 12 minutes to 32.
A night that selects nothing costs the plan and the quick job alone.
Replaying the fifteen nights to 2026-12-25 over the tasks and dependencies of that day selected every task on thirteen,
and 21 and 5 tasks on the other two,
so at that pace a usual night costs what a whole one does.

#### How a leg runs

The tasks of one package run in one leg,
one after another,
so they share its images and caches,
and at most four legs run at once.
Before a task,
the leg fetches its crate's locked dependencies and meets its needs
(`ci-push-checks-container-tests.data.ts`):
a repository tool,
an Ubuntu package,
a Pants task such as an image another image starts from,
another crate's locked dependencies,
or the pull of the CachyOS image the runner's processor supports.
`CONTAINER_LIMIT_DISK_WEIGHT` is `off`,
because a hosted runner gives the job no `io` controller.
The source navigator's package needs `apt:bubblewrap`,
its `inspect.search-runtime` needs `tool:ripgrep` for the root `rg` system binary,
and a leg whose libraries name bubblewrap installs `rust-analyzer` into the locked Rust toolchain before its tasks run.

A task passes when its command ends with status 0,
Pants ran it,
and no nextest summary it printed ran no test.
A task with no nextest of its own,
such as an image build,
is judged by its status.

A leg stops starting tasks after `START_LIMIT_MINUTES` and records the ones it did not start as red.
Each red task is an `::error::` annotation of the run that names its address.

#### The record

The daily runs write and read it,
not the pushes:
each leg's record step carries the red tasks by address,
and the daily run joins the legs' states.
A night that selects nothing carries the pass forward in the check chooser's job.
A record store that cannot be read fails the check without running it.
The marker of the check is bumped with any change to how the job runs its tasks,
which selects every task.

A manual run that names the check runs every task,
or the packages and tasks its `packages` input names,
as `package/a/b` or `//package/a/b:test.container`,
and records nothing:

```sh
# repository root
gh workflow run push-checks.yml --ref '<branch>' --field checks=container-tests --field packages='package/search-shadow/cli //package/ide/app:test.cli'
```

### The fuzz check

Status:
unapproved and non-final,
written by Claude on 2026-12-25,
no review by another vendor has read it.

`fuzz` runs the fuzz and smoke tasks of the `.fuzz` packages,
and the controls that plant a fault to show that a campaign would find it.
Until 2026-12-25 no job ran them,
but for two short runs beside the push checks.
It runs at night and in a manual run that names it,
never for a push or a request.

#### Which tasks it runs

The check chooser reads every `BUILD` file of a `.fuzz` package
and takes the tasks named `fuzz`,
`smoke` or `test.planted`,
and what those names begin.
So a new package is fuzzed from the next night on.
`ci-push-checks-fuzz.data.ts` holds what the `BUILD` files cannot say:
the tasks a hosted runner cannot run,
each with its reason,
and the tools and crates a package's tasks need first.

#### What a night selects

As for the container tests:
each task that reads something changed since its last pass,
and each that was red.
A night with no change runs nothing.

#### Its machines

`ci-push-checks-fuzz-task-times.data.ts` holds the time each task took,
and the check chooser fills machines from it so that each works for about 45 minutes;
at most four work at once,
because the account's other runs wait for the same ones.
The tasks of one package stay together,
since they share what it builds.
The first whole run took one machine more than an hour and a half
for the two tasks of the Git wrapper alone.

#### Starting it by hand

Everything,
one package,
or one task:

```sh
# run from anywhere
gh workflow run push-checks.yml --ref <branch> --field checks=fuzz
gh workflow run push-checks.yml --ref <branch> --field checks=fuzz --field packages='package/upstream-fork/conf.fuzz'
gh workflow run push-checks.yml --ref <branch> --field checks=fuzz --field packages='//package/upstream-fork/conf.fuzz:fuzz'
```

#### When a task is red

The job's log and its summary name the task,
and for a property of a TypeScript package the seed,
the path and the smallest input that fails.
Handing `{ seed, path, endOnFailure: true }` to that property in its test runs the same input again.
A campaign of `cargo fuzz` prints the file it wrote under `artifacts/`;
`cargo fuzz run <target> <file>` runs it again.
The run keeps that file for seven days,
with the target's log where the package writes one,
as the artifact `fuzz-findings-<shard>-of-<shards>`:
`gh run download <run> --pattern 'fuzz-findings-*'`.
A red task is run again the next night whether anything changed or not.

What the first whole run showed (51808412880):
no property and no campaign failed.
Three tasks were red for themselves,
which nobody had seen because no job ran them:
the scanner's smoke run deleted files of its corpus that Pants lists,
the Git wrapper's instrumented build was ended for memory,
and a planted control of the repository's linter looked for a line that had moved.
A fourth had no end:
the campaign over `deepmerge-ts` runs until someone stops it,
so the night runs `smoke` of that package,
which ends after ten rounds,
and leaves `fuzz` to a person.

### The guard inspections check

Status:
unapproved and non-final,
written by Claude on 2026-12-27,
no review by another vendor has read it.

`guard-inspections` runs the eleven guard inspections of the source navigator at night,
each for the cases whose code or test changed.
It runs in its own sharded job of `push-checks.yml` on GitHub's own machines,
and in a manual run that names it,
never for a push or a request.
Its cases come from the case lists under `package/ide/app/bin`,
listed in `src/ci-push-checks-guard-inspections-cases.ts`.

#### What a night selects

The check chooser reads the case lists of the commit under test,
and selects a case when:

- its `file` changed;
- a changed file under `package/ide/app` holds a Rust function its `test` names,
  taking the last `::` part of the test filter;
- its own entry in its case list changed,
  compared by name and whole entry with functions compared by source;
- it was red at the last run;
- the shared runner `package/ide/app/bin/guard-inspection-container.ts`
  or one of the eleven scripts changed,
  which runs the first case of every script and not all cases.

A change to a shared input of the check's own programs or container helpers selects every case.
A night with no change and no red case records a pass at its head and runs nothing.

#### Its legs

`GUARD_INSPECTIONS_CASES_PER_LEG` in `src/ci-push-checks-guard-inspections-cases.ts` says how many cases one leg takes.
Most of a short leg is preparation:
a GitHub machine builds for 27 minutes before its first case (run 52076219147),
and a case then takes about 15 seconds.
So the legs are long and few,
and the four that run at once hold every case.

Before its cases a leg runs `//package/ide/app:image`,
`:fetch`,
`:runtime` and `:notices`,
then runs each script's selected cases in one Pants call,
which builds the package copy once and goes on after a red case.
The shared runner uses the hardware Vulkan driver only when `/dev/dri/renderD128` exists;
the job sets `MONOCHROMATIC_GUARD_RENDER_MODE=cpu-vulkan-for-tests` on GitHub's hosted runner,
whose virtual display has no usable hardware renderer,
so the guard scripts build and render on Mesa's CPU Vulkan adapter.
Each script ends with one line for each case,
`{"guardCase":"theme-repaint","verdict":"red","reason":"its test stays green without the safeguard"}`,
and the leg takes its verdicts from those lines alone:
a case without one is red,
and so is every case of a script that ended red without a red verdict.
A red case is an `::error::` annotation and a line of the leg's summary.

#### The record and a manual run

Each leg's record step carries its red cases by token,
`//package/ide/app:inspect.<script>#<case>`.
The daily run reads and writes that state,
and a record store that cannot be read fails the check without running it.
The marker is `ci-push-checks-guard-inspections-v1`.

The eleven guard tasks are no longer on the list of tasks no job runs,
and the task-list check counts them as run by this job through `GUARD_INSPECTION_TASK_ADDRESSES`.

A manual run that names the check runs the cases in its `cases` input,
or every case when it names none:

```sh
# repository root
gh workflow run push-checks.yml --ref <branch> --field checks=guard-inspections \
  --field cases='theme-repaint inspect.language-guards#fence-file'
```

### The mvm unit tests under Node check

Status:
unapproved and non-final,
written by Claude on 2026-12-31,
no review by another vendor has read it.

`mvm-cli-unit-tests-under-node` runs the unit tests of `package/mvm/cli` with every TypeScript stand-in forced under
Node at night and in a manual run that names it,
never for a push or a request.
It runs in its own job of `push-checks.yml` on GitHub's own machines,
which installs Bun and PowerShell so Bun is there for the forcing to override.
The nightly checks that run at night share the numbered concurrency slots of
`ci-push-checks-nightly-machines.ts`;
this job takes slot 6.

The environment variable `MVM_STAND_IN_RUNTIME` names the wished runtime in words,
`node` or `bun`,
and is read only in `package/mvm/cli/src/fixture.stand-in-runtime.ts`.
Unset,
the stand-ins still start under Bun when it is on `PATH` and under Node otherwise.
The job runs `//package/mvm/cli:test.unit` with `MVM_STAND_IN_RUNTIME=node` and
`MONOCHROMATIC_TEST_STAND_IN_RUNTIME_CHECK=1`.
Each test file appends its chosen runtime to a record under the run's log folder,
and `root-unit-test-discovery.ts` fails the check when no test file started,
when no test file recorded a runtime,
or when any recorded runtime is Bun,
and a red test file is named by the discovery program.
The plan selects the check when something it reads changed since its last green night,
and a first night checks the whole tree.
The marker is `ci-push-checks-mvm-cli-unit-tests-under-node-v1`.

A manual run that names the check runs it whole:

```sh
# repository root
gh workflow run push-checks.yml --ref <branch> --field checks=mvm-cli-unit-tests-under-node
```

### The closure rule check

Status:
unapproved and non-final,
written by the round of 2026-12-23 that gave `rust/avoidable-closure` a job of its own,
citing the owner's answer in `doc/decision/owner-answers-of-2026-12-23-on-the-repository-linter.md`,
no review by another vendor has read it.

The quick job's lint step keeps skipping the closure rule because `cargo-dylint` is not installed there.
The `closure-rust` job beside it checks the Rust packages a push changed,
installing the pinned Rust toolchain with `rustc-dev`,
the locked `cargo-dylint` and `dylint-link`,
and the Ubuntu packages the selected package folders need before any package runs.
`src/rust-ubuntu-packages.ts` holds that map as `RUST_UBUNTU_PACKAGES`,
and `src/ci-push-checks-system-libraries.ts` reads it through `systemLibrariesFor`.
The install step is `src/ci-push-checks-system-libraries-install.ts`,
whose logic lives in `src/ci-push-checks-system-libraries-install-logic.ts`.
It runs `apt-get update`,
then `apt-get install --download-only` for `pkg-config` and the leg's libraries,
then `apt-get install` from the archives already downloaded.
The download is bounded at 300 seconds:
run 51378725186 of 2026-12-23 measured the same 225 MB at 3 seconds,
at 252 seconds when it arrived at 891 kB/s,
and at 1602 seconds when it arrived at 140 kB/s from the first mirror,
which kept sending bytes so APT's own timeout never moved.
When the bound is reached the step puts the second mirror of `/etc/apt/apt-mirrors.txt` first and retries,
keeping the archives already downloaded in `/var/cache/apt/archives`;
when the second mirror reaches the bound too,
it ends red naming the packages,
the bound and both mirrors.
`src/ci-push-checks-system-libraries-install.unit.test.ts` controls that step with a stand-in `sudo` and `apt-get`.

`src/ci-push-checks-closure-package-selection.ts` selects the changed Rust packages,
every package whose check reads a changed package or shared input,
and the packages that were red at the last run that looked at them and still hold a crate;
a leg whose list names no package fails and records nothing;
`src/ci-push-checks-closure-check-decision.ts` turns that selection into the plan's answer,
and the check chooser writes the package list and shard matrix into the check chooser job's outputs.

#### What a push selects

`src/ci-push-checks-closure-rust-inputs.data.ts` names the paths whose change selects every Rust package:
the Rust toolchain composite action and `rust-toolchain-setup.ts`,
`.cargo/config.toml`,
`.gitignore` and `monochromatic-lint.config.jsonc`,
the rule library's manifest,
lock,
toolchain file,
Cargo configuration and the source files compiled into its cdylib,
and the root `BUILD` only as the fallback a plan without its content reader keeps.
A change to the job's own program,
of a composite action it uses,
or of its lines in `push-checks.yml` selects the crate sample instead:
plain crates,
crates needing Ubuntu packages,
and crates prepared before the check,
with the least measured time of each way
(`src/ci-push-checks-rust-sample.ts`),
and the plan's reason line names the changed program and says how many crates the sample adds.
A change of an entry in `src/rust-ubuntu-packages.ts` selects the crate that entry names.
A change to another workflow or action,
to a root file no step reads (`pnpm-lock.yaml`,
`sandbox-deps.json`,
`speed_test_entries.json`,
`rust-catalog.toml`),
to a README or `package.json`,
or to a program of the task folder the job does not run selects nothing.
The daily run checks every Rust package whatever changed,
in `src/ci-push-checks-closure-check-decision.ts`,
where `kind === 'schedule'` returns the whole tree.

The tool lock is read by its rows (`src/ci-push-checks-closure-tool-lock.ts`):
a change to the Rust toolchain,
Zig,
`cargo-dylint`,
`dylint-link`,
`monochromatic-lint` or `cargo-binstall` row selects every Rust package,
a change to another tool's row selects none,
and a lock whose rows cannot be read selects every package.
The rule library is read for every package with its compiled sources,
manifest,
lock,
toolchain file and Cargo configuration;
its `BUILD`,
README,
bin script and `#[cfg(test)]` test modules are read by no step of the closure job.

`src/ci-push-checks-closure-shards.ts` sizes the shards from the measured time of each package,
which `src/ci-push-checks-closure-package-times.data.ts` loads from
`src/ci-push-checks-closure-package-times.data.json` with where it comes from.
The packages of one folder below `package/`,
such as the crates of `package/git-policy`,
go to one shard while the family fits a leg beside the shared build a cut would repeat:
they depend on much the same,
and a shard compiles a dependency they build alike once.
A family past what a leg aims for is cut into its largest crate against the rest,
with that shared build counted again on the rest's part.
Each such family or part goes,
longest first,
onto the lightest shard,
so every selected package is in exactly one shard
and no run starts more shards than it has parts;
`src/ci-push-checks-closure-rust.unit.test.ts` controls those properties.
A shard aims for twenty minutes.
A run that one shard would hold for longer than ten takes a second one,
because GitHub has machines to spare then
(`CLOSURE_SHORT_SHARD_TARGET_MILLISECONDS` and `CLOSURE_SHARDS_WHILE_MACHINES_ARE_FREE`).
`src/ci-push-checks-closure-changed.ts` warms the driver with the same command `lint-monochromatic-lint.ts` runs,
fetches each package's locked Cargo dependencies,
then runs `monochromatic-lint` over the package folder with the repository's own `monochromatic-lint.config.jsonc`,
which gives each finding the severity that configuration selects for its file.

`src/ci-push-checks-closure-packages.ts` reads from that output only findings of `rust/avoidable-closure` and runs that
cannot be trusted:
a closure finding at warning severity passes and the count of warnings is printed,
a closure finding at error severity turns the job red,
and a processing failure,
a line naming the rule as skipped or unable to run,
unreadable output,
or a status other than the linter's completed finding statuses turns it red,
even when the linter ended with 0.
A finding of another rule is left to the step that lints the changed Markdown,
Rust and workflow files.
A package that cannot fetch its Cargo dependencies is red without running the linter.
Measured on this checkout on 2026-12-23:
the check passed `package/before-enter/cli` with 103 warnings printed and `package-paused/terminal/app` with no warning,
after `pants --no-pantsd export-codegen //package/terminal/app:fetch.ghostty-offline-inputs` prepared that package's offline
inputs.
The job does not yet prepare a package's own lint prerequisites:
a package whose prerequisite is missing is skipped and turns the job red,
which `package-paused/terminal/app` did before its offline inputs were fetched.
The red packages are written into the record step's state token so the next push checks them again;
`src/ci-push-checks-closure-rust.unit.test.ts` controls the plan's selection cases,
the judgement cases,
and the system-library mapping.

#### One target folder for each family of packages

Written by Claude on 2026-12-25,
no review by another vendor has read it,
and no owner acceptance is recorded.

`src/ci-push-checks-closure-build-folder.ts` names one folder for each family under
`<runner temporary folder>/closure-rule-target/<family>`,
and `src/ci-push-checks-closure-changed.ts` gives a family's packages that folder as `CARGO_TARGET_DIR`.
`cargo dylint` builds the rule's library under the target folder of the package it checks,
and every Rust package here is a workspace of its own with a folder of its own.
Families run beside each other in `src/ci-push-checks-closure-package-pool.ts` through `runInBoundedPool`,
as many as the machine's processors and memory hold,
and the packages of one family run one after another in its folder because Cargo locks a target folder.
The pool removes a family's folder when its packages are done.
A GitHub machine of four processors checks one family at a time,
so there all families share the folder `closure-rule-target` itself:
a folder for each cost about 33 seconds of building the rule's library again for every family
(run 52046965297,
where even `package/waiting-in-tests/core-rust` took 33).
Each package's output stays one group,
and a measured time is reported only when the pool ran one package at a time.
Before that,
each package had a folder of its own,
so each compiled the library again,
and every dependency another package already had.

On 2026-12-26 run 51983480556 checked all 80 packages on one Namespace machine of 16 processors and 32 GiB,
six families beside each other,
in 598 seconds of check time,
where run 51970761269 took 835 seconds with one package after another.
Every package passed and the record state was `state=0` in both runs.
The check time is 1.40 times faster,
not the two times the task asked for:
its packages use most of the 16 processors even one at a time,
and every family target folder builds the rule's library again.
Run 51981369264,
with the same packages and a temporary sampler every 5 seconds,
held at most 234,218,262 bytes in six family target folders under `closure-rule-target`,
well below the 86 GB a GitHub runner had free (`doc/planning/github-hosted-runners-for-package-checks-and-a-guest.md`).
That sampler ran only in that run and was removed in commit ff8e3ff9b1c.

Measured on a rented 4-processor machine on 2026-12-25T04:50:00-05:00,
each package into an empty folder of its own,
as the job then did,
over the 69 packages the job checked,
5,023 s of linter time in all:

- The rule's library,
  about 32 s in every package:
  2,204 s.
- The packages' dependencies:
  2,618 s.
- The packages' own crates,
  checked from scratch without the rule:
  157 s.
  With the rule,
  after touching their sources,
  they took 115 s,
  so the rule itself costs nothing that these runs can show.

With one folder the 57 packages that machine reached before its 19 GB disk filled took 1,781 s,
where each in a folder of its own they took 4,290 s.

On GitHub on 2026-12-25,
over the same commit,
every finding of both ways was printed and one violation was planted in `package/jsonc-edit/core-rust`:
runs 51785226513 (a folder per package) and 51785346971 (one folder per shard) printed the same 2,642 finding lines
for 71 packages,
the planted one among them.
They took 111 and 73 job minutes,
and their longest shards 23 and 15 minutes,
with the shards sized as before.
Run 51794114335 kept the packages of one folder below `package/` together
and sized three shards where there had been six:
56 job minutes,
and 22 minutes for the longest shard.
Run 51798123629,
with the times of run 51794114335 in the table as they are now,
checked 72 packages in 54 job minutes,
21 for its longest shard.
The two `main` runs before this,
51739747663 and 51733266028,
took 104 and 113 job minutes on six shards,
with 21 and 29 minutes for the longest.

Two further savings were weighed and left:

- Keeping the folder between runs.
  The library's build folder is 160 MB,
  and a shard spends about a minute and a half building the library and the Dylint driver,
  so a cache would save a few job minutes a run.
- Running the rule in the Rust lint job,
  where Clippy compiles most of these crates.
  It could share the dependency builds of the crates Clippy lints in the dev profile,
  which hold most of what is left of this job's time.
  It needs the Clippy tasks to be given the folder (Pants passes them no `CARGO_TARGET_DIR`),
  one plan and one shard table for both checks with a record each,
  and 29 crates lint the release profile,
  which shares nothing with this check.

### The Android app check

Status:
unapproved and non-final,
written by the round of 2026-12-24 for issue 1024,
no review by another vendor has read it.

`music-player-android-app` is one of the two checks of the job `music-player-android-app`,
which needs only `quick`;
the other is `linter-kotlin`
(see "The Kotlin linter's tests").
It runs every host check of `package/music-player/android-app`,
each through its own task of that package's `BUILD`:

- `test:native`,
  the Rust tests of the native library on the host.
- `lint:clippy`,
  Clippy for both ABIs.
- `test:unit:app`,
  the app's own suite:
  `:app:testDebugUnitTest` with no `--tests` filter.
- `test:unit`,
  the TypeScript tests of the device test runner.
- `lint:detekt` and `lint:android`,
  detekt and Android Lint.
- `test:instrumented:build`,
  the app's debug APK and the APK of the device tests.
  They are built here and run by the separate `music-player-android-device-tests` check
  (see "The Android device tests check").

The job runs the app check as a matrix job of three legs when the app check runs.
`src/ci-push-checks-android-app-shards.ts` sizes and fills the legs from the measured task times
(`src/ci-push-checks-android-app-times.data.ts`),
longest first,
with `test.instrumented.build` carrying its Pants `build.native` dependency and paying both times.
The longest task,
`test:unit:app`,
takes one leg alone;
the other two share every other task.
A task no run has measured gets a 60 s default.
The Kotlin linter's test stays with `lint:detekt`,
because both build `package/linter/kotlin` and detekt reuses the Gradle output the tests left.

`src/ci-push-checks-android-app-toolchain.ts` installs only the locked tools the leg's matrix row names
(`src/ci-push-checks-android-app-tools.ts`),
through `chromapm` from a plan narrowed to those tools beside a copy of the committed lock.
The `test:unit:app` leg installs the Rust toolchain,
JDK and Android SDK;
each other leg installs what its own tasks need;
a run that selects only `linter-kotlin` installs only the JDK.
`src/ci-push-checks-android-app-checks.ts` records the source revision and the tool versions,
runs only its matrix leg's tasks whatever the ones before it came to,
and writes a summary to the run's page.
Each leg's record step carries `part=<shard>/<total> state=0`,
so the record reader counts the check recorded only when every leg wrote its part,
and one red leg leaves the check unrecorded.
The status job reads the Kotlin linter's outcome from a one-file artifact,
because a matrix job's outputs keep only the last leg's value.
A task passes when it exits 0 and also shows that it did its work
(`src/ci-push-checks-android-app-tasks.ts` names what each one shows).
The app's suite has to report at least one test class for each `*Test.kt` file under `app/src/test`,
so a `--tests` filter or a moved folder turns the check red instead of passing on a handful of classes.

The app's Rust build and Clippy are keyed by GitHub's own `hashFiles` over the job's `ANDROID_APP_RUST_INPUTS`
(`.github/workflows/push-checks.yml`) and by the digest of the `chromapm.lock.json` rows the two tasks use,
which `src/ci-push-checks-android-app-rust-key.ts` writes to the key step's output.
The patterns cover every crate folder the app's native manifest reaches through `path` entries,
the one file outside them named by `#[path]` in `search-core`,
the root `.cargo/config.toml` and `clippy.toml`
and the app's `BUILD`,
and exclude `**/target/**` and the app's build outputs.
`chromapm.lock.json` is not among the patterns,
because a change of another tool's row must leave the key.
`src/ci-push-checks-android-app-rust-tool-rows.ts` names the rows the tasks use
(`rust`,
`cargo:cargo-ndk`,
`cmake` and `android-sdk`),
and the unit test reads the two tasks' own scripts and fails when a locked tool one starts is missing from the list.
`src/ci-push-checks-android-app-rust-inputs.ts` follows each crate's `Cargo.toml` and reads every `#[path]`,
`include!`,
`include_str!` and `include_bytes!`.
`src/ci-push-checks-android-app-checks.ts` calls the input check before its first task,
so the Android checks turn red and name each uncovered path when a new crate or file is missing from the list,
and `src/ci-push-checks-android-app-rust-inputs.unit.test.ts` holds the same check over the repository.

The `build` entry holds `app/src/main/jniLibs` and a mark;
the `clippy` entry holds one mark line.
A task that finds its mark restored prints `RUST PART CACHED: <task>` and exits 0,
and `clippyEvidenceOf` accepts that line while `nativeTestEvidenceOf` never does.
`test.native` is never skipped,
because its tests read files outside the crates.
Both tasks read and write the mark only when `GITHUB_ACTIONS` is `true`,
because on a person's computer a restored mark would outlive the source change it was made for,
keeping the old library and Clippy checking nothing.
`src/ci-push-checks-android-app-checks.ts` writes `rust-build` and `rust-clippy` for the leg's tasks,
and the workflow saves each entry only on `main`,
on the leg that ran its task,
and only after a restore miss,
under the key the restore step asked for.
`src/cache-prune-rules.ts` groups the two roles under the runner and role families.

A task that ended because a repository did not serve a download is printed as `DOWNLOAD REFUSED`,
with the address,
the status and
[the record of the Maven Central refusal](../../../doc/troubleshooting/gradle-compose-plugin-rate-limit.md),
and not as a failing test.
Each leg restores the Gradle download cache of the release's Android job under the same key and saves none
([the caching policy](../../../doc/decision/ci-caching.md),
"Gradle downloads for the player").
What it would save is larger than that policy allows for one entry:
the two Gradle paths held 1,201,623,933 bytes compressed after run 51681402680,
against the 474,961,951 bytes of the release's entry and the policy's 650 MB,
because the tests,
Android Lint and detekt need artifacts a release does not.
Every run therefore downloads those artifacts again.

Before the split,
measured on a GitHub runner in run 51681402680 (2026-12-24),
with the crates built cold:
the toolchain step took 63 s
(the whole plan took 262 s in the release job of run 50713146799),
and the checks took 19 minutes,
of them the app's suite 549 s and the instrumented build 250 s.
Its suite reported 2,379 tests in 301 classes for 298 `*Test.kt` files.

The job asks for much more than any other quick or heavy check,
so it does not start on every shared input.
It starts on the app;
on each crate its native library is built from,
which the dependency graph finds through `rust/Cargo.toml`;
on the desktop player's `Cargo.toml`,
whose version the app's build takes;
on detekt's rules;
on the toolchain plan and lock,
`pants.toml`,
and the root `clippy.toml` and `.cargo/config.toml`,
which Cargo and Clippy read for the native crate;
and on the workflow,
the setup actions and the programs its own steps run.
A change to any other shared input is caught by the daily run,
which starts the check whatever changed.
The narrowing is the decision of the round that wrote it,
not the owner's.
`src/ci-push-checks-android-app-selection.unit.test.ts` holds these.

### The Android device tests check

Status:
unapproved and non-final,
written by Claude on 2026-12-31,
no review by another vendor has read it.

`music-player-android-device-tests` is one check in a job of its own.
It runs `test:instrumented`,
the 19 instrumented cases in six classes under `app/src/androidTest`,
and `test:instrumented:device`,
which runs `PeakSweepWorkerTest`,
against a debug APK of the app and its native library.
`src/ci-push-checks-android-app-device-tests.ts` installs the emulator and the `aosp_atd` API 37.2 x86_64 system image
into the locked Android SDK,
creates a disposable AVD under `RUNNER_TEMP`,
boosts it headless with software rendering,
checks that `adb emu avd path` names that AVD,
runs the two tasks in order and ends the emulator whatever happened.
It passes a task only when its exit status is 0 and `bin/instrumented-runner.ts` prints its summary line with every
case passed and none skipped;
otherwise the job gate ends the job red and names the task to run again.
The check shares the host-check job's inputs,
its programs,
the toolchain lock and plan.
It runs at night and in a manual run that names it,
never for a push or a request.
A night starts it only when something it reads changed since its last green night,
a red night writes no record so the next night runs it again,
and no record yet reads the whole tree.

Measured on a GitHub-hosted `ubuntu-latest` runner in run 53030471073 on 2026-12-31
with a filtered install of `package/monorepo-task/core-exec`:
the job took 10 minutes 0 seconds after a 4 minute 34 second queue wait,
and its setup steps before the check took 1 minute 31 seconds.
The check step took 8 minutes 28 seconds:
Android SDK package install 24.0 s,
AVD creation 1.6 s,
emulator boot 26.5 s,
the native build 3 minutes 42 seconds,
the Gradle APK build 3 minutes 17 seconds,
`test:instrumented` 7 minutes 17 seconds including both builds and its 14 s suite,
`test:instrumented:device` 18.4 s,
and emulator stop 0.8 s.
The emulator's own setup and stop was 52.8 seconds of the run.
The failure proof in run 53032894394 broke `readLicenseNoticesAsset` in `LicensesPage.kt`:
the check exited 1 naming the two failing `LicenseNoticesAssetTest` cases,
while the other instrumented task passed.

### The Windows firewall tests check

Status:
unapproved and non-final,
written by Claude on 2026-12-24,
no review by another vendor has read it.

`windows-firewall-tests` is one check in a job of its own,
on `windows-latest`,
which needs only `quick`.
It runs `cargo nextest run` in each crate of `package/windows-firewall` the check chooser selected,
one crate after another,
because tests of two crates change the same audit setting of Windows.
The Windows code of these crates compiles and runs in no other job.

#### What a push selects

- A crate whose own files changed.
  Documents,
  pictures,
  videos,
  licence texts,
  `BUILD`,
  `package.json` and `tsconfig.json` are no inputs of a test.
- Every crate that depends on a changed one through the `path` entries of the `Cargo.toml` files.
  A dependency's `tests/`,
  `benches/`,
  `examples/` and `.config/` select only itself,
  and `package.json` dependencies select nothing,
  because they name what the README videos are recorded with.
- Every crate when the job itself changed:
  Cargo's configuration,
  a composite action the job uses,
  a program one of its steps runs or a module that program imports
  (the last step of the job,
  which only reports what the test step ended as,
  is left out),
  the job's own lines of `push-checks.yml` and the settings at its top that reach every job (comments aside),
  or the Rust toolchain or cargo-nextest version of `chromapm.lock.json`.
  A change to the rest of the workflow or of the lock selects nothing.
  `src/ci-push-checks-windows-crate-tests-job-inputs.ts` holds the list.
- Every crate the record names red.

The job runs on Windows and still starts on a push,
unlike the macOS and Windows host-evidence jobs,
because these crates are built for Windows and a change to them is what makes Windows relevant.
The daily run does not start it:
every change that reaches a crate started it on its own push.
The push start,
the daily run leaving it out and the narrowed job inputs are decisions of the round that wrote it,
not the owner's;
the owner's "Include other OSes only where relevant."
was confirmed as a daily-run rule for the other jobs.
A manual dispatch tests every crate,
and `checks: windows-firewall-tests` starts it alone.

The record step's name carries `state=0` or `state=<count>:<folder>,...`,
as the package tests check's does.

#### What the job needs

The crates share one build folder under the runner's temporary folder and are built without incremental caches and
debugging data.
Nothing is cached between runs.
The repository's tool setup publishes programs for Linux alone,
so `src/nextest-release-from-lock.ts` reads cargo-nextest's version from `chromapm.lock.json`,
checks a runner's archive against the SHA-256 its release publishes,
which the lock does not record,
and unpacks it after printing the version it installed.
`src/windows-nextest-setup.ts` and `src/windows-nextest-install.ts` add the Windows path setup,
and the player's Windows,
macOS and Flatpak test steps share the same download.

#### What it runs and reads

Some tests add,
change and remove rules of the runner's firewall,
switch its audit setting and write to its registry.
A hosted runner is thrown away after the job,
so none is left out,
and the tests marked `ignore`,
which are helper processes and long measurements,
are not run.
Before the tests the step switches the runner's firewall on with `Set-NetFirewallProfile -All -Enabled True`
and prints its state before and after,
because Windows with the firewall off refuses nothing and two tests expect a refused connection.
The step also removes `PSModulePath` from the environment it hands on,
so that the Windows PowerShell a test starts can load its modules
(`doc/troubleshooting/windows-powershell-started-through-another-program-from-pwsh-cannot-load-its-modules.md`).
The tests of `firewall_windows::fast_removal_tests` print how long Windows needed also when they pass.
A crate is green only when nextest ended with status 0 and its summary line says that tests ran.
A red crate is named in an error annotation with the tests that did not pass.

### The Windows crate tests check

Status:
unapproved and non-final,
written by the Writer pool model (id `writer`,
provider `rate-limit-fallback`) on 2026-12-27,
no review by another vendor has read it.

`windows-crate-tests` is one check in a job of its own,
on `windows-latest`,
which needs only `choose-checks`.
It runs `cargo nextest run` in each of its crates the check chooser selected,
one crate after another.
The crates are `package/async-prompt/cli`,
`package/forbidden-strings/cli` and `package/putting-a-hook-into-every-shell/core-rust`,
listed in `src/ci-push-checks-windows-crate-tests-groups.data.ts`,
where another crate is one line.
Their tests that exist on Windows alone run in no other job.

The job shares its selection and test step with the Windows firewall tests check
(`src/ci-push-checks-windows-crate-tests-selection.ts` and `src/ci-push-checks-windows-crate-tests-changed.ts`),
and unlike that job it leaves the runner's firewall as it is.
Its `SWITCH_FIREWALL_ON` variable is unset;
the firewall job's step sets it to `true`.

#### What a push selects

It selects the same way the Windows firewall tests check does,
over its own crate list:
a crate whose own files changed,
a crate whose tests read a changed file outside it in `CRATE_TEST_EXTRA_READS`,
every crate that depends on a changed one through the `path` entries of the `Cargo.toml` files,
every crate when the job itself changed,
and every crate the record names red.
Its sparse checkout holds each of its crates,
every folder their `Cargo.toml` files reach,
and every file `CRATE_TEST_EXTRA_READS` declares their tests read;
`src/ci-push-checks-windows-crate-tests-selection.unit.test.ts` fails when one is missing.
The job's own lines of `push-checks.yml` and its shared inputs are in
`src/ci-push-checks-windows-crate-tests-job-inputs.ts`.

The daily run does not start it:
every change that reaches a crate starts it on its own push.
A manual dispatch tests every crate,
and `checks: windows-crate-tests` starts it alone.
The `packages` input of a manual run can name its crates,
as it can name the firewall's.

The record step's name carries `state=0` or `state=<count>:<folder>,...`,
as the package tests check's does.
The crates share one build folder under the runner's temporary folder,
built without incremental caches and debugging data.

### The desktop player tests check

Status:
unapproved and non-final,
written by Claude on 2026-12-26,
no review by another vendor has read it.

`music-player-desktop-tests` runs the desktop player's Windows x64 and macOS arm64 tests,
and no release build or package,
at night and in a manual run that names it,
never for a push or a request.
It is one catalogue check whose job `music-player-desktop-tests` waits for the job `music-player-desktop-tests-run`,
which calls `.github/workflows/music-player-tests-on-windows-and-mac.yml` with `machines: github`.
The called workflow keeps its Namespace machines when started by hand while the repository variable
`PUSH_CHECKS_ON_GITHUB_MACHINES` is false,
and takes GitHub's `windows-2025` for Windows when `machines` is `github`.
The Mac job runs on Namespace also then,
because GitHub gave no Mac in four tries of 15 minutes on 2026-12-26.
While `PUSH_CHECKS_ON_GITHUB_MACHINES` is `true`,
no job starts on a Namespace machine:
Windows takes GitHub's `windows-2025`,
the Mac takes GitHub's arm64 `macos-15` when a person watches a run started by hand or by a release,
and the Mac job is left out of the nightly schedule,
because a job that waits for GitHub's Mac is not ended by `timeout-minutes`.
A night whose Mac job was left out fails at its judge and records no pass,
so the first night after the variable is cleared runs both systems.
Its Windows and macOS test caches name the runner label in their keys,
so a Namespace entry never reaches a GitHub runner or the reverse.

#### What a night selects

The check's `reads` are the desktop inputs of `src/music-player-release-platform-inputs.ts`,
from which the releases read the same list,
plus the workflow and composite actions the tests call,
their step programs and the root toolchain inputs.
The catalogue narrows the check's shared inputs to that list,
so a change elsewhere starts nothing.
A night compares what the check reads since the commit of its last green night:
a change starts both jobs,
nothing starts nothing and carries a pass at the head,
a red night writes no record so the older anchor stands and the next night runs again,
and no record yet reads the whole tree.
The called workflow's two jobs run side by side on GitHub's machines,
and the waiting job reads their result as the check's own answer.
When `PUSH_CHECKS_ON_GITHUB_MACHINES` is `true` at night,
Windows runs and the Mac job is left out;
the judge fails and writes no pass,
so the older green night stays the anchor and the first night after the variable is cleared runs both systems.

#### The record and the run status

The job `music-player-desktop-tests` carries the check's record step,
which runs only when both called jobs passed,
and its last step is the gate every other job with a check carries.
A night where the Mac job did not start at all records no pass,
and the status job names the red check like any other red night.
The status job reads that job's outcome,
so a red night names `music-player-desktop-tests` in the run's status like every other daily check.
A manual run that names the check runs the whole tree on GitHub's machines and records nothing:

```sh
# run from anywhere
gh workflow run push-checks.yml --ref <branch> --field checks=music-player-desktop-tests
```

`src/music-player-desktop-tests-check.unit.test.ts` holds the changed,
unchanged,
red-night and no-record decisions.

### The desktop player's keyboard end-to-end check

Status:
unapproved and non-final,
written by Claude on 2026-12-31,
no review by another vendor has read it.

`music-player-desktop-e2e` runs `//package/music-player/desktop-app:test.e2e`:
it builds the desktop program and runs the whole keyboard suite of `package/music-player/desktop-e2e` in a nested Wayland
compositor with PipeWire and software rendering.
It runs at night and in a manual run that names it,
never for a push or a request.
A night starts it only when something it reads changed since its last green night:
a red night writes no record,
so the next night runs it again,
and no record yet reads the whole tree.

#### What selects the check

The check's `reads` are the desktop inputs of `src/music-player-release-platform-inputs.ts`,
the keyboard runner `package/music-player/desktop-e2e/`,
and the five crate folders the desktop task declares beyond those inputs.
The check narrows its shared inputs to its own workflow job,
the composite actions it uses,
its step programs,
the pnpm workspace files and the lock and root configuration files its build reads,
so a change to another workflow or another check's program starts nothing.
`ci-push-checks-catalogue.data.ts` names the list and
`src/ci-push-checks-catalogue-coverage.unit.test.ts` holds the check to every input its task declares.

`src/music-player-desktop-e2e-check.unit.test.ts` holds that a change to any desktop input,
the keyboard runner or the check's own program starts it,
and that a night starts it only when something it reads changed since its last green night,
while a push or a request never starts it.

#### The job and its setup

The job `music-player-desktop-e2e` runs on `ubuntu-24.04`,
the runner the release job's setup and apt package names are proven on.
It restores the release job's cargo and target cache,
installs the pinned Rust toolchain,
installs the locked `cargo-nextest` the sound tests run through the repository tools action,
and runs `src/music-player-desktop-e2e-push-check.ts`,
which enters `src/music-player-desktop-e2e-job.ts` in its Pants-task mode.
That program installs the Ubuntu build libraries and suite packages,
downloads and checks the locked nested compositor,
starts the lingering user manager and the PipeWire null sink,
and runs the Pants task with `E2E_GPU=software`.
The `desktop-app` `BUILD` file forwards those variables into the task's step.
A setup that did not come up ends the step red with a `SETUP FAILED:` line,
and a red check ends it with `FAILED` lines last,
as the release job's desktop end-to-end step does.

#### The record and the run status

The job carries the check's record step,
its last step is the gate every other job with a check carries,
and the status job reads its outcome.
On a night with nothing it reads changed the check chooser carries a pass at the head;
a red night writes no record,
so the next night runs it again and the status job names the check red like every other
daily check.
A branch check that runs only this check is:

```sh
# run from anywhere
gh workflow run push-checks.yml --ref <branch> --field checks=music-player-desktop-e2e
```

The release workflow's `desktop-e2e` job still runs the same suite against the packed Linux x64 release file.
The push check runs the suite once a night when something it reads changed since its last green night,
where the release runs it only before a release is built.

#### Minutes and where they go

Run 53025827152 (2026-12-31,
manual named check,
cold cache) passed 156 checks in a 15 min 49 s job:
1 min 29 s setup (9.4%),
8 min 07 s release build (51.4%),
6 min 08 s suite (38.8%) and 3 s to judge and finish.
Run 53028521309 with `Space` rebound away from play/pause failed 9 checks in a 17 min 09 s job:
1 min 24 s setup (8.2%),
10 min 22 s release build (60.6%),
5 min 17 s suite (30.8%) and 5 s to judge and finish.
The cargo and target cache was not found in either run,
because the key names the daily Rust toolchain and no release
built that day.

A changed-only push check would cost about 15 to 17 runner minutes per player change.
In December 2026,
512 of the 8,142 first-parent commits on `main` touched the desktop inputs or the keyboard runner,
which at those two runs' lengths would be 8,100 to 8,800 machine-minutes a month.
The check runs once a night instead:
a night runs it only when something it reads changed since its last green night,
so it costs at most about 500 machine-minutes a month and still catches a broken shortcut within a day,
while the release workflow's own `desktop-e2e` job keeps gating releases.

#### The sound-output check

`music-player-desktop-sound` runs `//package/music-player/desktop-app:test:sound`
in the same job as the keyboard suite,
so it reuses the runner's installed packages and toolchain without installing them twice.
It follows the same nightly rule as the keyboard check:
a night starts it only when something it reads changed since its last green night,
and neither a push nor a request starts it.
Its step `src/music-player-desktop-sound-push-check.ts` installs the same build libraries and suite packages,
gives the tests a short folder under `RUNNER_TEMP` in `TMPDIR` for their private servers' sockets,
and runs the ignored sound tests of the desktop player:
they start their own PipeWire,
WirePlumber and PulseAudio servers and never reach a person's session.
A red task ends the step with a `FAILED music-player-desktop-sound:` line and keeps its log in
`${{ runner.temp }}/desktop-sound-out`.

### The Kotlin linter's tests

Status:
unapproved and non-final,
written by the round of 2026-12-24,
no review by another vendor has read it.

`linter-kotlin` runs `//package/linter/kotlin:test`,
the tests of `package/linter/kotlin`,
as a step of one leg of the job `music-player-android-app`,
the leg that runs `lint:detekt`,
before the app's checks.
The linter's `test` target runs after its `lint.detekt` target,
so the step also runs Detekt over the linter's own sources,
with the JDK and Gradle the leg already has.
That leg already installs the JDK,
restores the Gradle cache and builds the linter for the app's detekt check.
The job starts when the check chooser selects either check,
and each check's step runs only when the check chooser selected that check.
A run that selects `linter-kotlin` alone runs one leg and installs only the JDK.
The last step of the other leg reads `CHECKS_ELSEWHERE`,
which names `linter-kotlin` there,
so the skipped step does not turn that leg red.
A step that ran and failed always does.
The outcome reaches the status job as the artifact `linter-kotlin-outcome`,
because a matrix job keeps the outputs of its last leg alone.

It is selected by what the tests open,
much of it outside the linter's package:

- `package/linter/kotlin/`.
- `.idea/kotlinc.xml`,
  whose compiler version `IdeKotlinCompilerVersionTest` holds to the linter's.
- `package/music-player/android-app/BUILD` and every `.kt` file under `package/`,
  because `KotlinSourceCoverageTest` holds the Kotlin sources of each package that runs detekt
  against the paths its `BUILD` file gives detekt.
- What builds or runs the job,
  as for the Android app check,
  and the step's own programs.

Only the `BUILD` files of the packages that run detekt are listed,
because reading every package's `BUILD` file would start the job on most pushes.
A new package that runs detekt is added to `reads`;
`src/ci-push-checks-linter-kotlin-selection.unit.test.ts` fails until it is,
and until then a change to its `BUILD` file alone is caught by the daily run.

The step is green only when the task ended green,
Gradle printed a test line for every `*Test.kt` file that holds a test,
and no line says `FAILED`.
Each failed test is named in an error annotation.
A download a repository refused is reported as that,
and not as a failing test.

Measured on GitHub runners on 2026-12-24,
with the release's Gradle entry restored and no Android check in the run:
the step took 43 s in run 51689774775 and 63 s in run 51691259732.
In the first,
the step downloaded 182 MB that the restored entry does not hold,
all but at most 2.2 MB of it what the app's detekt task downloads too.
What the step adds to a run of both checks was not measured.

### The workflow permission check the lint step runs

Status:
unapproved and non-final,
written by the round that landed it on 2026-12-16,
citing no owner acceptance beyond `doc/decision/npm-publishing.md`,
no review by another vendor has read it.

The owner's decision of 2026-12-16,
"The version pull request opens by itself,
and publishing stays by hand",
switches on the repository setting that lets a workflow open a pull request and guards the permission it needs.
The lint check of `.github/workflows/push-checks.yml` runs the guard with the static files it already checks:
a workflow file its range changes,
or every tracked and untracked workflow in a whole-tree run,
is read by `src/ci-push-checks-workflow-permissions.ts`
from the parser in `src/ci-push-checks-workflow-permissions-parse.ts`.
The check fails when any workflow other than `.github/workflows/npm-release.yml` asks for `pull-requests: write`
at its top level or in a job,
asks for `permissions: write-all`,
or declares no permissions while the repository default grants write access to pull requests.
Each failure prints one `::error::` line naming the workflow file,
the job,
and `doc/decision/npm-publishing.md`.
A permission form the parser cannot read fails closed.

The parser reads each workflow with the workspace's `yaml` library,
which is declared in this package's dependencies from the catalog and keeps anchors and aliases as GitHub Actions
reads them.
[GitHub's workflow reuse documentation][reuse] documents anchors and aliases;
GitHub Actions does not support YAML merge keys (`<<`),
as GitHub staff said in [the merge-key feature request][github-merge-keys];
so a merge key in a permission declaration,
an unresolved alias,
malformed YAML,
or a permission access the parser does not know is a violation,
never read as no write access.
The quick job of `push-checks.yml` runs the `pants-setup` action before the lint step;
that action installs the workspace dependencies by default,
so `yaml` is present when the step starts the checked-in source on the runner's Node,
and the built testing seam leaves declared dependencies external.

Its controls are in `src/ci-push-checks-workflow-permissions.unit.test.ts`:
the allowed workflow,
top-level and job-level grants,
both `write-all` forms,
read-only and empty declarations,
a missing declaration,
a job overriding a granting top level,
comments and quoted values,
an unreadable value,
an unknown permission access,
anchor and alias sharing within and across jobs,
the unsupported merge key,
an unresolved alias and malformed YAML,
one job of several offending,
the step's printed lines and status,
and the lint step's range and whole-tree calls.
The permission check took the lint check's marker to `ci-push-checks-static-changed-v4`,
so a record written before it ran whole-tree first.

The repository default is not read by the check:
the push-checks job holds no permission for the settings API,
so a workflow that declares no permissions anywhere is treated as inheriting a default that grants
`pull-requests: write`,
which is the case this guard is written for.

[reuse]: https://docs.github.com/en/actions/reference/workflows-and-actions/reusing-workflow-configurations
[github-merge-keys]: https://github.com/orgs/community/discussions/185877

### The apt-get update check the lint step runs

GitHub's Ubuntu runner images carry package lists of other vendors in `/etc/apt/sources.list.d`,
and `apt-get update` fails when one of them does not answer
([it happened][tests-red-audit]).
So a workflow step writes `node package/monorepo-task/core-exec/src/apt-get-update-for-ubuntu-package-lists.ts`,
which asks only Ubuntu's own lists and tries a failed one again;
the CI programs that run the command take the same arguments from
`src/apt-get-update-arguments-for-ubuntu-package-lists.ts`,
which says what each option is for.

The lint step refuses a workflow or composite action that writes `apt-get update` itself,
and names the program to write instead
(`src/ci-push-checks-workflow-apt-get-update.ts`).
It reads line by line,
so it does not see a command split over two lines.

[tests-red-audit]: ../../../doc/audit/tests-red-now-and-then-on-github-2026-12-25.md

### Every error finding fails this check

Status:
unapproved and non-final,
rewritten on 2026-12-27 when the exemption was removed,
no review by another vendor has read it.

`ci-push-checks-lint-files.ts` prints every finding the linter wrote and then answers with the status
`ci-push-checks-lint-judgement.ts` decides from the findings and the status the linter ended with.
Every error finding fails the check wherever its file stands,
and the failure line names the first five by code and path;
the git wrapper's `rust/folder-uses-links` and `rust/max-lines` findings fail it like any other.
A `core/processing-failure` from `rust/avoidable-closure` fails it too,
because a rule that could not run is no pass.

A run whose findings the step cannot read fails with its reason:
a line that is not JSON,
a line without a finding's `code`,
a `severity` the linter never prints,
a `filename` or a `message`,
a linter that ended in any way that is no completed lint,
a run that ended with status 1 and printed no finding,
and a run that reported a processing failure without printing one.
So a crash is never read as a pass with nothing to report,
and neither is a refused start.
A clean run says how many findings the linter printed and that none of them is an error finding.

### A replaced waiting run

Status:
unapproved and non-final,
rewritten by the round of 2026-12-18 for the owner's "One at a time" answer of 2026-12-18,
no review by another vendor has read it.

The owner's decision of 2026-12-18 (`doc/decision/ci-provider.md`,
its amendment of 2026-12-18):
one whole run on main at a time,
plus one newer run waiting;
a newer push replaces only the waiting run,
before it starts.
The workflow's own `concurrency` block therefore holds one group per event and ref with `cancel-in-progress: false`,
and no job competes with that workflow group:
nightly and whole-tree manual jobs share numbered slot groups of their own run,
and push runs and branch checks carry unique groups of their own.

What a commit whose run was replaced shows:
its waiting run is cancelled before any job starts,
so it owns no check run and no `one status for this commit` job;
the commit shows no check result from this workflow at all,
while Actions lists its run cancelled.
The next run that starts plans from the carried record chain,
whose ranges include every change since the last carried pass,
so the newest state still gets a whole result and a green status only from the run that finishes.

A run that starts finishes every job it selected,
because `cancel-in-progress` is false.
The last job compares the plan with each job's own `outputs` and with the check chooser job's and the quick job's own conclusions.
It is red when either the check chooser's job or the quick job did not end green.
A job that concluded anything other than `success` or `skipped`,
and a planned check whose step did not succeed,
keep the run red.
No annotation is read,
so the workflow asks for no `checks: read` permission.

Before 2026-12-18 each job had its own one-running-one-waiting group,
and the last job treated a cancelled job whose check-run annotation carried GitHub's replacement message as green
with its checks "moved to a later run" (owner's "Not red" answer of 2026-12-06).
The planning page `doc/planning/push-runs-on-main-finish.md`,
under "How the current design came to cancel",
records the measured replacement rate and why the owner replaced that design.

### What the step is given

The step that runs the program sets these,
from GitHub's own variables unless it says otherwise:

- `GITHUB_EVENT_NAME`:
  the event the run was started by.
  The program has a rule for `push`,
  `pull_request`,
  `merge_group`,
  `schedule` and `workflow_dispatch`,
  and refuses any other name without writing a line.
- `GITHUB_SHA`:
  the commit this run validates,
  which the checkout must hold.
- `GITHUB_EVENT_PATH`:
  the event payload,
  which names the base of a pull request or a merge group.
- `GITHUB_REF`:
  the ref the run was started for.
  Only `refs/heads/main` writes records.
- `GITHUB_REPOSITORY` and `GITHUB_RUN_ID`:
  the repository the API is read from,
  and this run's own identifier,
  which is never read as a record of itself.
- `GITHUB_WORKFLOW_REF`:
  GitHub's own reference for the run,
  whose file name the program takes as the workflow whose past runs it lists.
- `GITHUB_OUTPUT`:
  where the answers are appended,
  once,
  after every check has one.
  A refusal writes nothing there.
- `GITHUB_TOKEN` in `GH_TOKEN`,
  with `actions: read`,
  which `gh` reads and the program never prints.

Some overrides exist for a replay and for a test:
`CI_PUSH_CHECKS_EVENT`,
`CI_PUSH_CHECKS_REF`,
`CI_PUSH_CHECKS_HEAD`,
`CI_PUSH_CHECKS_BASE`,
`CI_PUSH_CHECKS_RUN_ID`,
`CI_PUSH_CHECKS_RUNS` and `CI_PUSH_CHECKS_WORKFLOW_FILE`.
Each replaces what the program would otherwise read,
and none is meant to be set by a workflow.

### What the step writes

One line per answer,
in `name=value` form,
so the check chooser's job reads them with `steps.plan.outputs.<name>` and every other job reads them with `needs.choose-checks.outputs.<name>`:

- `event`,
  `head`,
  `records`:
  the event,
  the commit,
  and one line saying how many runs of the record store were read,
  how many checks they settled,
  what deepening the checkout's history did,
  how many runs the fetched history could not reach,
  and what a read could not look for.
- `checks-run`,
  `checks-failed`:
  the checks to run and the checks reported as failed without running,
  one space-separated list each.
- `check-<id>-runs`:
  `true` or `false`,
  whether the workflow must run the check.
- `check-<id>-since`:
  the commit the check's range starts at,
  or `whole-tree` when its range is the whole tree.
- `check-oxlint-packages-packages`:
  the package folders the Oxlint check lints,
  space-separated,
  or `*` for every package.
- `check-oxlint-packages-matrix`:
  the legs of the Oxlint job's shard matrix,
  as one JSON array with `shard` and `shards` on each leg.
- `check-music-player-android-app-matrix`:
  the legs of the Android app job's matrix,
  as one JSON array with `shard`,
  `shards`,
  `linter` and `tools` on each leg.
- `check-<id>-record`:
  `on-success`,
  `always`,
  or `never`,
  what the check's record step must do at this head.
- `check-<id>-fail`:
  `true` only for a heavy check whose record could not be read,
  which must be reported as failed rather than run.
- `check-<id>-reason`:
  one sentence,
  in words a person reads,
  saying why.

When a check that decides package by package selects every package,
its reason line names the changed files of that check's shared inputs that made it do so,
the first three by path and how many more there are,
so a range of many changed files still gives one readable line
(`src/ci-push-checks-reason-lists.ts`).
For a file the check reads by its content,
the line says what changed there as far as the check reads it:
the row of `chromapm.lock.json`,
the changed section or root dependency row of `pnpm-lock.yaml`,
the catalog entry of `pnpm-workspace.yaml`,
the root entry of `sandbox-deps.json`,
or the changed target of the root `BUILD`.

A reason line and every other value hold no newline,
so the step appends plain lines rather than a heredoc.

### A push every minute

Status:
unapproved and non-final,
written by the round of 2026-12-17 under the job-level design,
with the dated note of 2026-12-18 that workflow-level concurrency replaced that design,
and the first measurement of the workflow-level runs added on 2026-12-18T18:03:54-05:00;
the job-level measurements remain the record the 2026-12-18 owner answer rests on;
no review by another vendor has read it.

#### What the workflow-level runs showed

Measured from GitHub's runs and jobs API over every push run of this workflow on `main`
from the commit that made concurrency workflow-level (`8ae8fb683f8`,
2026-12-18T16:13:53Z) to 2026-12-18T23:00:14Z:

- 121 push runs:
  101 were replaced while waiting,
  19 finished and 1 was still running.
- None of the 101 replaced runs had a job that got a runner,
  so a replaced run cost no runner minute.
  The test that a job got a runner (a runner name or steps on the job) was checked on a finished run,
  where it found 5 of that run's 9 jobs on runners.
- At most one run executed jobs at any moment,
  from the earliest job start to the latest job end of each of the 20 runs that got a runner.
- The 19 finished runs took a median 28.5 minutes from start to their last update
  (4.9 to 39.1).
  18 concluded `failure` and 1 `success`;
  that conclusion comes from the checks a run selected,
  not from the concurrency.
- The job-level run timing that GitHub reports as billable is 0 for this public repository,
  so it says nothing about cost here;
  the runner test is the evidence.

#### The job-level design before 2026-12-18

The observations and measurements below were made under the job-level groups that the owner replaced on 2026-12-18.
Seen there in the first ten minutes:

- The quick job of 113d004c4 was replaced while it waited.
  Its run ended green and took no runner for the quick job.
- The heavy jobs of 40854c9f5aa were replaced,
  and its status named their twenty checks as moved to a later run.
  It was red for another reason:
  the whole-tree lint found missing line breaks.

Measured from GitHub's own runs and jobs API over 2026-12-16T04:03Z to 2026-12-17T04:03Z,
392 push runs of this workflow on `main`,
with the workflow changing under the window
(the Oxlint package check became its own job at 22:22Z,
the four Linux host-evidence checks shared one job and the carry steps landed earlier in the day):

- Every quick job got a runner:
  392 of 392,
  with wait p50 3 s,
  p90 856 s,
  max 1,411 s (23.5 min),
  and run p50 146 s,
  max 1,676 s;
  the newest 60 runs waited p50 2 s,
  p90 448 s,
  max 554 s,
  and took 136 runner minutes.
  Quick jobs consumed 3,244 runner minutes and 3,477 billed minutes,
  68 percent of the workflow's 4,779 runner minutes.
- Heavy Linux jobs:
  361 of 392 were cancelled while waiting for a runner,
  30 got a runner and ended with a result (all `success`),
  and the wait of those that got a runner was p50 77 s,
  p90 792 s,
  max 1,127 s;
  their run median was 1,078 s and their billed minutes 555.
  The last heavy result in the window was run 49969239538 at commit `fc946f06b5`,
  created 03:38:01Z and completed 04:02:24Z.
- Oxlint package lint:
  217 of 234 cancelled while waiting,
  16 got a runner (wait p50 55 s,
  max 265 s,
  run median 1,173 s,
  323 billed minutes).
- Shared Linux host-evidence checks:
  50 of 114 cancelled while waiting,
  44 got a runner (wait p50 36 s,
  max 517 s,
  run median 144 s,
  127 billed minutes).
- The last job ran on 390 of the 392 runs:
  wait p50 3 s,
  p90 821 s,
  max 1,184 s (19.7 min),
  run p50 8 s,
  390 billed minutes,
  and all 390 concluded `failure` on the checks their logs name.
- Account-wide across 2,137 runs in the window (1,619 skipped `claude` event runs),
  1,523 jobs ran on runners,
  at most 20 at once,
  the account's concurrent-job limit,
  with 118 minutes at the 20-concurrent-job limit
  and 7,266 billed minutes in the day.

What the 2026-12-17 change saved:
replaying the measured push times and each quick job's measured duration through a one-running-one-waiting group
(the durations are real;
the replay is a simulation,
not a live run):

- After the Oxlint split (233 pushes from 22:22Z to 04:03Z,
  5 h 41 m):
  101 waiting quick jobs are replaced,
  132 run,
  quick billed minutes fall from 684 to 386,
  saving 298 billed minutes in 5 h 41 m,
  about 1,260 billed minutes a day at that push rate,
  and 231 runner minutes (about 977 a day).
- The newest two hours alone:
  122 billed minutes saved in two hours,
  about 1,464 a day.
- The full mixed day:
  3,477 quick billed minutes fall to 612,
  saving 2,865 billed minutes;
  that larger figure includes the earlier workflow where a 20-minute Oxlint run sat inside the quick job.
- No job is added,
  and the heavy,
  Oxlint,
  host-evidence and status jobs keep their measured durations and counts,
  so the change costs nothing and removes quick-job runner minutes only.

Why the newest state still gets a whole result with a push every minute under the workflow-level concurrency:

- The workflow takes one running run and one waiting run per event and ref under `cancel-in-progress: false`.
  Pushes a median 57 s apart are much shorter than a run's measured 20 to 27 minutes,
  so each newer push replaces only the waiting run before it starts,
  and the running run keeps its group and finishes every job it selected.
- A commit whose waiting run was replaced gets no check run or status from this workflow;
  the newest waiting run's plan starts every check at the carried pass,
  whose range includes every path the overtaken commits changed.
  A failed check still writes no pass,
  so a red never disappears behind a carried pass.
- The run that finishes pays every job it selected and its status job,
  and a replaced waiting run bills no runner minute.
  With the measured job durations one run takes a median 24.5 min or 23.8 billed minutes,
  so the 8,784 billed minutes per two days hold about 108 to 117 finished runs
  (`doc/planning/push-runs-on-main-finish.md`).
- `src/ci-push-checks-many-pushes.unit.test.ts` holds the case:
  sixty pushes at one-minute spacing,
  and the newest head's plan starts the changed check at the carried pass over the whole range,
  ending its status green while a cancelled job of a run that did start stays red.

### The record contract

Each check keeps its own last passing commit,
and the store is the workflow's own past runs,
read with `actions: read`.
A commit status could forge a required check and a tag could rewrite a branch,
which is why the watermark decision rejects both (`doc/decision/forbidden-strings-ci-scan-watermark.md`,
"Rejected alternatives").

The contract is six rules,
and the wiring round must keep all six:

1. A check's record step is named `record <id> <marker>`,
   spelled exactly as `node src/choose-which-checks-a-push-needs.ts --print-record-steps` prints it,
   and it is a step of its own,
   never the step that runs the check.
   The program reads a run's jobs and steps and takes,
   for each check,
   the newest finished run of this workflow on `main` whose head is an ancestor of this head and whose job holds a step of that exact name with conclusion `success`.
   A skipped twin of the same name never counts.
1. Only a push to `main` writes a record.
   Pull requests and merge groups never establish one,
   because a pull-request head can sit in `main`'s ancestry after a merge while having been validated for its own diff alone.
1. A record is written after the result is known,
   never from the selection:
   `on-success` asks the step to write it only when the check passed.
   The Oxlint package check is the one exception:
   its record step name carries the packages that are red after its lint step wrote its state,
   and the step runs even when the check is red,
   because the packages that passed must be recorded at this head while the red ones stay selected.
1. A check the push did not need is recorded as passing at that head (`always`),
   because nothing it reads changed since its last pass,
   so an unselected check never ages out of the window the store is read from.
   A check that FAILED writes nothing,
   so it stays selected until it passes,
   except the Oxlint package check whose record names its red packages as above.
1. A check on macOS or Windows writes nothing on a push when something it reads changed (`never`).
   The daily run reads no record for it:
   it compares with the daily run before it
   (see "The daily run's comparison").
1. Every check with a known pass also writes a carry step in the check chooser's job right after the plan,
   named `record <id> <marker> passed=<commit> [passedAt=<epoch>]`,
   carrying a pass at this head when the check was not needed and its older pass otherwise.
   The reader prefers an actual pass at a run's head over a carried one,
   falls back to carried passes after the window,
   and accepts a carried commit only when it is an ancestor of this head.
   See "The carried record chain".

The check's own step conclusion is not a usable record.
In `advisory-core.yml` run 47659907688 the step `pnpr config drift` carries `continue-on-error: true`,
its outcome was `failure`,
and the step that enforces the profile printed `The PNPR_CONFIG_DRIFT step failed`,
while `gh run view --json jobs` reported that same step's conclusion as `success`
(measured by the coordinating session on 2026-12-06T14:31Z).
The jobs API reports a step that continues on error as a success,
so a step's conclusion cannot tell a failed check from a passed one.
The store reads step conclusions alone,
so a job its last step turned red still gives the records its record steps wrote.
What the store reads is therefore a step that exists only to write the record:
it carries no `continue-on-error`,
and its own `if:` tests the check's outcome
(`success() && steps.<id>.outcome == 'success'`,
or the outcome of the loop that ran its job's tasks),
so a run of a check that failed writes nothing at all,
except the Oxlint package check,
whose record step runs when the lint step wrote its state,
whose token names the red packages,
and whose check's own outcome the last job still reads as failed.

The store also needs the checkout's history,
and the depth-one clone the workflow checks out does not hold it:
the oldest run the store may read sets how far back one `git fetch --shallow-since` reaches,
and a run whose head is still behind that boundary is counted and named in the line the run's log carries
(see "The history the check chooser deepens").

A read that fails is retried three times and told apart from an empty read:

- With no record at all,
  a quick or Linux heavy check reads the whole tree,
  because "nothing on record" is the coverage-safe answer.
- With a record read that failed every attempt,
  a quick check reads the whole tree and a heavy check is reported as failed without running (`check-<id>-fail=true`),
  because running blind on billed minutes is the one thing the check chooser refuses.
- Only a check that the failed read could have answered counts as unread.
  A macOS or Windows check never does:
  no push run starts its job,
  so no run in the store holds a pass for it.
  Neither does a check that no record step of a newer run names,
  because it was added after the run that could not be read.
- Checks that were already settled by an earlier run keep their record:
  a partial read is still evidence.

### The committed plugin bundle check

Status:
unapproved and non-final,
written by the round of issue 6265 on 2026-12-16,
citing no owner acceptance;
no review by another vendor has read it.

`plugin-bundles` is one quick check,
run after `Prepare the pnpm dependencies and the gitignored local outputs`.
Its program is `src/ci-push-checks-plugin-bundles-changed.ts`;
discovery,
range selection and report lines live in the `src/ci-push-checks-plugin-bundles-*.ts` siblings.

The subjects come from `git ls-files`,
not from a list:
every tracked file under a package's `bundle/node/` or `dist/` folder marks that package as a committed build.
Today that finds the Claude Code plugin bundle folders,
and a package added later is found the same way.
For each package the program runs its own `build` task through Pants,
then asks `git status --porcelain=v1 -z` what the build changed under that built folder.
A red line names the plugin,
the file,
`pants --no-pantsd export-codegen //<package>:build` and the command that takes what GitHub built,
`pants --no-pantsd run //package/monorepo-task/core-exec:take.plugin.bundles`.
Finding no committed build at all is red too:
a moved build folder would otherwise end green having built nothing.
A build failure prints the task's output and names the plugin and the bundle build command.

When a bundle differs,
the check copies only that bundle's changed files into `target/plugin-bundles-built/` at their
repository-relative paths.
The workflow keeps that folder as the artifact `plugin-bundles-built` for seven days only when the check step's
outcome is `failure`.
A green run removes the folder and uploads nothing;
a bundle whose build failed is named in the log and none of its files is kept.
The command `pants --no-pantsd run //package/monorepo-task/core-exec:take.plugin.bundles` takes that artifact,
with a run number or the newest failed `push-checks` run of the checked out branch,
writes only paths under the checkout's committed bundle folders,
refuses another commit's run unless `--allow-another-commit` is given,
takes no run of a pull request,
says each path it wrote,
and commits nothing.
Its bin is `task-take-plugin-bundles` (`src/take-plugin-bundles.ts`).
The daily update takes the same artifact for the update commit with `src/daily-update-plugin-bundles*.ts`,
applying the same path and commit refusals and committing the files it writes with explicit paths;
a run whose commit is not the update commit is refused by the take command and never taken by the update.

The build is deterministic across folders and machines:
the committed files built byte for byte the same in a second checkout at another path,
where the build ran again against a copy of the workspace packages and their node_modules links,
and every bundle file's SHA-256 matched the worktree.
No path,
time or order appears in a bundle.
A push whose range changes no package with a committed bundle,
no workspace dependency and no root build input runs no build:
the program exits after `git ls-files`,
`git diff` and the manifest reads.
Measured on 2026-12-16 in a 400% CPU scope on this worktree,
a `SINCE=HEAD` run (one `git ls-files` and one empty `git diff`) took 1086 ms and 1210 ms on two of three arms
(the third,
under load,
took 255 ms),
and a document-only range (adding the manifest reads and matching) took 291,
341 and 383 ms;
node startup alone was 21 to 34 ms.
Its `reads` patterns name the plugin cluster,
its source package,
the rolldown config,
`.browserslistrc`,
`**/bundle/node/**` and `**/dist/**`,
so a push that changes none of them does not start the step.

The controls are in `src/ci-push-checks-plugin-bundles.unit.test.ts`.
Each guard was shown red and restored:
discovery from Git's tracked paths,
the dependency reads of the plugin source package,
the range's no-build decision,
the plugin,
file and command in a red line,
a second plugin's committed bundle,
the keep of built files for a stale bundle and nothing for a fresh or failed one,
the refusal of a path that would leave its bundle folder,
and the workflow's step order,
record and artifact step.

### The package test kinds check

Status:
unapproved and non-final,
written on 2026-12-24,
citing no owner acceptance of its design;
no review by another vendor has read it.

`package-test-kinds` is one quick check.
It fails for a package without a kind of test it needs,
for a package without a speed test and no entry that says why (`HFM`),
for an entry of the excuse list that no longer holds,
for a test file no task runs,
for a TypeScript unit test or Rust test that names a tracked file of another package and no declaration covers it,
for a test exemption that no longer holds,
for a repository-reading test whose quick check failed
("The declared inputs are not complete" below),
for a Rust crate without a format check,
for a crate whose Rust tests no push check runs ("Rust tests a push check runs" below),
for a test,
lint or inspection task no job runs that no list names
(["Test, lint and inspection tasks no job runs"](#test-lint-and-inspection-tasks-no-job-runs)),
and for `BUILD` files Pants cannot read
(["BUILD files Pants cannot read"](#build-files-pants-cannot-read)).
Its program is `src/package-test-kinds.ts`,
and its parts are the `src/package-test-kinds-*.ts`,
`src/ci-push-checks-test-tasks*.ts`,
`src/ci-push-checks-pants-reads-build-files.ts` and
`src/package-test-kinds-foreign-reads.ts` siblings.
Its own program imports Node builtins only.
The tests that read much of the repository start as child Node processes from source
(`src/package-test-kinds-quick-checks.ts`),
using the workspace dependencies the quick job installs before its checks.
Run it on a checkout with:

```sh
# from the repository root
node package/monorepo-task/core-exec/src/package-test-kinds.ts
```

A folder under `package/` that holds a README alone is no package:
it says where its package went,
so that links to it still lead somewhere.

It judges the files a commit of everything would hold:
tracked files still on disk,
and untracked files Git does not ignore,
so a new package is judged before it is added.

#### Which packages are judged

Every folder `package/<category>/<name>`,
except `test-fixture` packages and sidecars.
A sidecar is `<name>` with `.bench`,
`.conformance`,
`.container-tests`,
`.e2e`,
`.fixture`,
`.fuzz`,
`.matrix` or `.mutation` beside a package `<name>`;
its tests count toward its sibling where the kind says so.

#### What a package needs and what supplies it

A test file counts only when some task runs it.
A comment never counts.

- A package with code needs a test of its own (`PKG`).
  A folder with code and no manifest is refused,
  because the check cannot tell what it is.
- Each command needs a test that starts it (`VB1`):
  each `bin` of `package.json`,
  each `[[bin]]`,
  `src/main.rs` and `src/bin/`.
  A Rust test starts one with `CARGO_BIN_EXE_<name>`,
  `cargo_bin`,
  or `Command` on a `target/release/` or `target/debug/` path.
  A TypeScript test starts one by naming its entry in a string literal and being able to start a process;
  `index`,
  `main` entries and built binaries have to be named with their folder.
  A string an assertion compares with,
  and an import of the module,
  do not count.
- A plugin or a server needs a test that uses the built file its users get (`VB1`,
  `VUB`):
  an import or a string under `dist/` or `bundle/`,
  the source file the manifest ships as it is,
  `CARGO_BIN_EXE_`,
  or a hook run as its manifest runs it.
  A package is one by `pi.extensions`,
  a plugin manifest,
  a dependency on `@oxlint/plugins` or on a server library,
  a `codex-plugin` folder,
  or a folder named `mcp` or ending `-mcp`.
- A web page needs a test in a browser (`VB5`):
  a `*.browser.test.ts` or `*.e2e.test.ts` a task runs,
  a test that imports Playwright or the Wayland window test,
  or one that starts `agent-browser`.
  A package is one by `index.html` at its root or in `src/`,
  a `rolldown.client.config.ts`,
  or component sources.
- A package that reads text of any length needs a test with large or hostile input (`RG2`,
  `STB`):
  a test file whose name says so
  (`adversarial`,
  `broken`,
  `deep`,
  `fuzz`,
  `growth`,
  `hostile`,
  `huge`,
  `large`,
  `malformed`),
  a test that uses `fast-check`,
  `proptest` or another input generator,
  a `.fuzz` or `.conformance` sidecar,
  or a file named in the package's statement.
  A package is taken to read text by a word of its folder name
  (`edit`,
  `lint`,
  `parse`,
  `scan`,
  `toml` and their like).
- Every package needs a speed test (`HFM`),
  or an entry in `speed_test_entries.json` that says why not.
  A speed test is a test file a task runs whose code uses one of the repository's speed-test helpers,
  never a file named for speed:
  - a command a person waits for (`A`):
    `expectDiskWorkOfRunWithin`,
    `countDiskWork`,
    `expectDiskWorkWithin` or `readingEachFileOnce` for disk work,
    `expectWithinTimesOfControl` or `timeAProgramRun` for processor time taken in turns,
    or the crate `package/speed-comparison-in-turns/core-rust` in Rust;
  - a hook or an on-call process (`B`):
    `expectAnswerWithinTimesOfDoingNothing` for a Claude Code plugin,
    `expectExtensionWithinTimesOfAnEmptyOne` for a Pi plugin,
    `expectToolListWithinTimesOfAnEmptyServer` for an MCP server,
    or `expectWithinTimesOfControl`;
  - a function over large input (`C`):
    `expectLinearTimeGrowth` or `expectLinearTimeGrowthAsync` in TypeScript,
    the crate `package/time-growth-with-input-size/core-rust` in Rust,
    `assertTimeGrowsWithInputSize` in a Gradle test package's test sources in Kotlin,
    or `countDiskWork` where disk work is the cost;
  - a window's or page's first picture (`D`):
    `expectWithinTimesOfControl` in TypeScript,
    `expectBuiltPageWithinTimesOfAnEmptyOne` from `@monochromatic-dev/test-harness-core` for a built web page against an empty page,
    or `package/speed-comparison-in-turns/core-rust` in Rust;
  - the Android app's cost tests:
    `liveHeapBytes`,
    `liveHeapClasses` or `allocatedBytes`.
  A Rust test may also read `package/time-growth-with-input-size/core-rust` through a `#[path]` attribute,
  or start `count-disk-work-for-a-test-in-another-language.ts` through Node.
  A test named for speed that calls none of these does not count.

#### The package's statement

A manifest cannot show that a package reads text.
`package-kind.json` in the package folder says what the manifests do not:

```jsonc
// package/<category>/<name>/package-kind.json
{
  "alsoIs": ["reads-text"],
  "largeOrHostileInputTests": ["src/splitting.unit.test.ts"]
}
```

`alsoIs` takes `command`,
`plugin-or-server`,
`web-page` and `reads-text`.
An unknown word is refused,
so a misspelling is never silent.

#### Test files no task runs

A task runs a file when a Pants target names it,
a folder listing in its script takes it,
the unit test runner or a Playwright config finds it,
`cargo` compiles it into a test,
Gradle runs its class,
or a test that is run imports it.
A command a package's `README.md` documents counts for an `.expensive.` test file only.

#### Format checks of Rust crates

Every crate under `package/` needs a `format.rust.check` target in its own `BUILD`
that asks rustfmt to check (`--check`),
because a push runs a changed crate's format check by that name,
and a crate without one can stay unformatted unseen.
A crate is a `Cargo.toml` with a package name.
Sidecars are asked too;
`test-fixture` packages,
and folders under `fixtures/` or `tests/`,
are not.
A crate somebody else is changing is left out with an entry of the excuse list,
`rust-format-check`,
whose words say who has it.

#### Rust tests a push check runs

Every crate under `package/` with a Rust test file needs a task that a push check runs for its tests.
A task tests the crate when its own work runs Cargo tests for it,
from a parent folder or through a script included,
or when a Windows crate-test check selects the crate.
A task that only runs another crate's tests after itself tests none of its own.
A crate another session is bringing into a push check is left out with an entry of the excuse list,
`rust-tests-not-run`,
whose words say who has it.

#### Rust tests compiled for release

Rust tests are compiled with Cargo's quick profile,
so a task that runs `cargo nextest` with `--release` is refused,
and so is a program under `bin/` that does.
A release build optimises across every library again for each test program:
after one changed file that took 367 processor seconds for `package/async-prompt/cli` and 368 for `package/chromapm/cli`,
where the quick profile took 17 and 16
(measured 2026-12-31).
A task that measures speed keeps `--release`,
because it measures what a user gets;
one of the words of its name is `bench`,
`limits`,
`speed` or `timing`.
A crate whose speed tests need the optimised program has them in a `test.speed` task of their own,
which compiles only those test programs,
and its `test` task leaves them out.
A task with another reason,
such as tests that start the release build their job makes anyway,
has an entry by its name in the list of excuses,
`rust-tests-for-release`.
Tests that are too slow without optimisation get `opt-level = 1` under `[profile.test]` in their crate's `Cargo.toml`,
or a longer time limit.

#### The list of excuses

`unit_test_exempt_packages.json` at the repository root is the one list,
read by this check and by the unit test runner (`own-tests`).

```jsonc
// unit_test_exempt_packages.json
{
  "package/a/b": {
    "own-tests": "why there is nothing to test",
    "starts-the-command": { "the-command": { "closingBranch": "test/a-branch-that-adds-the-test" } },
    "unrun-test-files": { "app/src/test/**": "why no task runs these" },
    "rust-tests-for-release": { "test.window": "why this task's tests are compiled for release" }
  }
}
```

The other kinds are `uses-the-built-file`,
`runs-in-a-browser`,
`large-or-hostile-input`,
`rust-format-check` and `rust-tests-not-run`.
An entry that excuses nothing any more is refused,
so it goes when its gap closes.

#### The list of speed-test entries

`speed_test_entries.json` at the repository root holds every package that has no speed test,
read by this check and by the check chooser as a root configuration file.
Each entry names exactly one of three kinds,
with its reason in a sentence a stranger understands:

```jsonc
// speed_test_entries.json
{
  "package/a/b": {
    "covered-by": {
      "package": "package/c/d",
      "reason": "its cost is the caller's: package/c/d's speed test runs through it"
    }
  },
  "package/e/f": { "nothing-takes-time": "why nothing in it takes time" },
  "package/g/h": { "test-still-to-be-written": "why its speed test is still to be written" }
}
```

`covered-by` names the caller whose speed test runs through this package,
`nothing-takes-time` says the package has no work of its own to time,
and `test-still-to-be-written` says a speed test,
of the package or of its caller,
is still to be written.
An entry for a package that has a speed test is refused,
so is one that names a covering package without a speed test,
and so is one for a package that is gone.
Entries of the kind `test-still-to-be-written` are for the packages that were here before this rule,
so their number only goes down:
a speed test ends its package's entry,
and a new package comes with its test.

#### What it cannot see

- Whether the program a test names is reached when the test runs,
  or whether the test checks anything.
- A test that can start a process and writes a command's entry somewhere else than the start reads as starting it.
  So does one that spawns a script importing the built entry,
  where the library entry and the command's entry are one file.
- A package that reads text without its folder name or statement saying so.
- A Rust test every task filters out by name,
  or one marked `#[ignore]`:
  its file is compiled,
  so it counts.
- A module a macro declares.
- A speed test that uses a package's own timing helper and none of the shared helpers above,
  so the package still needs an entry until its test uses a shared helper.

The controls are in `src/package-test-kinds.unit.test.ts`
and `src/package-test-kinds-program.unit.test.ts`.
Seen red with the rule broken:
comments read in either language,
a compared string taken as a start,
no process needed,
any test taken to use the built file,
unrun files and stale entries let through,
untracked files not seen,
and both rules for `.expensive.` files.
The browser and hostile-input rules have planted cases and were not broken on purpose.
The speed-test rule was:
a planted package without a speed test and without an entry ended the check red.

#### Test, lint and inspection tasks no job runs

Status:
unapproved and non-final,
written by Claude on 2026-12-25,
no review by another vendor has read it.

The check accounts for three kinds of task of a `BUILD` file.
It reads the root file and those under `package/`,
and none of a paused or deprecated package,
which nothing builds,
lints or tests.
A test task's name has `test`,
`check`,
`verify`,
`smoke`,
`fuzz`,
`mutation`,
`conformance` or `e2e` among its dot-separated words.
A lint task's first word is `lint`,
and an inspection's first word is `inspect`;
a fixer (`lint.oxlint.fix`) and a fixture (`lint-fixture*`) are none.
Tasks of the `format`,
`build` and `watch` families and the other measurements (`bench`,
`audit`) are none,
and neither is a wrapper with an empty body:
what it runs after counts by its own name.
A composite task named `lint` whose own body is empty counts by its members,
so it is none itself.

The check fails for:

- a task that no job runs and no entry names;
- a member of the list that names a task a job runs;
- a member,
  or a program entry,
  that names no task any more,
  or whose program is no longer in the file it names.

What a job runs is worked out from the same places the jobs take their tasks from,
and everything those run after:
the addresses written in the workflow and action files,
comments aside;
the catalogue,
the Android app's host checks (Clippy,
Detekt and Android Lint),
the Playwright tasks of the browser tests job and the drift checks' tasks;
the type checks of the package tests job;
the Oxlint tasks of each package whose `BUILD` file declares one,
chosen by what its targets run,
and every other lint task of a package with `lint.oxlint` whose every body runs the Oxlint wrapper alone,
which that whole-package task covers (`ci-push-checks-lint-tasks-other-checks-cover.ts`);
the Rust lint job's Clippy tasks (`lint.clippy`,
`lint.clippy.windows`,
or `lint.types` where it runs Clippy),
its extra lint tasks chosen by what their targets run (`ci-push-checks-lint-tasks-run-with-their-tools.ts`),
and every other lint task of such a crate that does nothing but `cargo check` or Clippy
for the features its host Clippy compiles,
does the same body work as a lint task a job runs,
or whose inline Node script only runs Cargo `check` or `clippy` through `runCargo`,
which that job's run covers (`ci-push-checks-lint-tasks-clippy-covers.ts`),
its Clippy runs for the Windows and macOS code
and its `format.rust.check` checks;
the package tests job's lint tasks whose every body runs a repository tool the package's runner needs,
and what the Kotlin linter's test target runs after its `lint.detekt` target;
the repository linter tasks whose name is `lint.monochromatic-lint`;
and what the Rust tests job and the container tests job would choose from the `BUILD` files,
window tests and inspections included,
and container tasks read by `testableContainerTasksOf` with the same inputs the check chooser gives it.
The Rust tests job runs every `inspect.*` task of each selected crate after its tests,
chosen by the task's name from its `BUILD` file unless a group of the list names it or another workflow names it,
so a new inspection runs without an edit to the job or the list.

`src/ci-push-checks-test-tasks-no-job-runs.data.ts` spreads the list over sibling data files:
`ci-push-checks-test-tasks-no-job-runs-groups.data.ts` holds the test task groups,
`ci-push-checks-lint-inspect-tasks-no-job-runs.data.ts` the lint and inspection groups,
and `ci-push-checks-test-tasks-run-as-program.data.ts` the tasks a job runs as a program without naming them,
each with the file and the text that runs it.
One group stands for each thing that keeps tasks out,
with its reason.
A member is a Pants address or a glob over addresses
(`*` does not cross a `/`,
`{a,b}` is either),
so a group found by name or folder takes a new task of the same kind without an edit.
A group whose reason is that no job runs its members yet keeps a `needs` entry for each member saying what it would need
to run in a job:
its tools,
and its time where a record gives one.
The crate test tasks `ci-push-checks-rust-tests-exemptions.data.ts` leaves out count as listed.
The list names the test,
lint and inspection tasks no job runs;
the package tests job also leaves out the tasks the container tests job runs.

What it cannot see:
whether a step a job selects is reached when the job runs,
and a program that builds a task's address at run time from parts.

Seen red on planted checkouts with the rule broken:
the list not applied to the job's choice,
what a task runs after not followed,
an unrun task not reported,
an unrun lint task not reported,
an unrun inspection not reported,
a wrapper taken for a task,
a composite `lint` with an empty body taken for a task,
the job running what a crate's `test` runs,
an unlisted crate inspection not run by the Rust tests job,
a listed crate inspection taken as run by the Rust tests job,
the browser job's task not read,
the plan's reading of the root `BUILD` leaving a package's other test tasks out,
a container task not counted as run,
a listed container task passing,
and a container task left in the package tests job.

#### BUILD files Pants cannot read

When the range the check was given in `SINCE` changed a `BUILD` file or `pants.toml`,
or without `SINCE`,
the check runs `pants --no-pantsd list ::`,
which reads every `BUILD` file,
and fails when it ends with an error or lists no target.
Pants prints the file and the line;
the listing itself is counted and not printed.
It asks before the other parts of the check,
and then leaves the test tasks unjudged,
since a file that cannot be read may have lost targets.
A break that loses a target another one runs after can end the plan step,
which reads the crates' targets the same way,
before this check runs:
the error then names the missing target and not the line
(seen in this check's own reading,
not in the plan step).
On 2026-12-24 a line cut in one `BUILD` file left Pants unable to read that package,
and no check named it.

### The root lint tasks

The quick job runs five root lint tasks through their Pants targets after `//:prepare.pnpm`:
`//:lint.agents-rules`,
`//:lint.chromapm-cache-folder-names`,
`//:lint.forced-removal-record-amendments`,
`//:lint.pnpm-overrides` and `//:lint.skills`.
Each is a quick check in `src/ci-push-checks-catalogue.data.ts` with the paths its task reads,
its own marker,
one step,
one record step and one quick-job output.
`//:lint.skills` is a `run_shell_command` target,
so its step runs `pants --no-pantsd run //:lint.skills`.
`//:lint.chromapm-cache-folder-names` reads every tracked file and runs on every push.
The others start when their reads change:
`AGENTS.md`,
the skills,
package README and doc Markdown and `forbidden-strings.append.txt` for `//:lint.agents-rules`;
the two decision records and the two build files for `//:lint.forced-removal-record-amendments`;
`pnpm-workspace.yaml`,
`pnpm-lock.yaml` and `**/package.json` for `//:lint.pnpm-overrides`;
and `.agents/skills/` for `//:lint.skills`.

`//:lint.oxlint`,
the sweep over the whole tree for a changed rule,
runs in no job,
with its reason in `src/ci-push-checks-lint-inspect-tasks-no-job-runs.data.ts`.
The Oxlint push check lints the root's own source files a push changed,
so this whole-tree sweep stays only for a rule change.
Nothing checks the layout of TOML,
JSON,
YAML,
CSS,
HTML and SVG files
([why](../../../doc/decision/nothing-checks-the-layout-of-data-files.md)).

### The semantics markers

A marker is the handshake a record must carry.
It is bumped in the same commit as any change to what the check covers:
its `reads` patterns,
its `wholeTree` flag,
or what its own steps run.
A record written under an older marker never satisfies a newer one,
so a bump makes the check read the whole tree once and then record again.

Every marker starts with `ci-push-checks-`,
which names the catalogue that wrote it.
Checks that read the same thing on purpose share a marker,
and the id in the step's name is what tells their records apart:

- `ci-push-checks-changed-tree-v1`:
  `forbidden-strings`,
  the whole tree.
- `ci-push-checks-static-changed-v6`:
  `lint`,
  the changed Markdown,
  Rust and workflow files,
  or the whole tree when the plan's range is the whole tree,
  when the range changes what the linter reports on unchanged files,
  or when the range's argument list is refused.
  `v2` is the bump that route and that whole-tree coverage took:
  a `v1` record was written by a step that handed a task runner the paths.
  `v3` is the bump the exemptions took,
  first by coming in and then by losing the family of the closure rule:
  they change what a pass means.
  `v4` is the bump the workflow permission check took:
  the step now fails a workflow that asks for or inherits pull-request write access.
  `v5` is the bump the whole-tree run on a rule change took:
  a `v4` record could be written by a push that changed a configuration or the linter's release
  and read none of the unchanged files they judge.
  `v6` is the bump removing the git wrapper's layout exemption took:
  a `v5` record could be written by a push whose wrapper layout findings passed while they were exempted.
- `ci-push-checks-oxlint-packages-v6`:
  `oxlint-packages`,
  the packages the check chooser selected or every package when the record is absent or unreadable,
  and the state token the record step carries,
  with a `part=<index>/<total>` token when the check ran in matrix shards.
  `v2` is the bump the build-need rule took:
  a `v1` record was written by a check that built every changed package before linting.
  `v3` is the bump the per-package selection and its record state took:
  a `v2` record has no state token and its check linted the whole range.
  `v4` is the bump the matrix shards took:
  a `v3` record has no `part` token and its check ran as one job.
  `v5` is the bump the plan's shared inputs took:
  a `v4` record could be written by a push that changed only a workflow and was never linted.
  `v6` is the bump the root's own files took:
  a `v5` record could be written by a push that changed only a root source file and was never linted.
- `ci-push-checks-package-tests-v2`:
  `package-tests`.
  `v2` is the bump the type check took:
  a `v1` record was written by a check that ran unit tests alone.
- `ci-push-checks-rust-tests-v3`:
  `rust-tests`,
  the crates the check chooser selected,
  and the state token the record step carries.
  `v2` is the bump that moved the scanner's,
  the linter's and the Git wrapper's sidecar tests into this check:
  a `v1` record was written while the check left those crates to the two jobs that ran them.
  `v3` is the bump that moved the `package/fy/cli-rust` tests into this check:
  a `v2` record was written while the removed `rust-cli-fy` check ran them.
- `ci-push-checks-closure-rust-v2`:
  `closure-rust`,
  the Rust packages the check chooser selected,
  and the state token the record step carries.
  `v2` is the bump that made the check judge `rust/avoidable-closure` by the severity the repository configuration gives
  each file,
  read from a linter run without `--config`:
  a `v1` record was written by a check that ran the rule at error severity for every file.
- `ci-push-checks-committed-outputs-v1`:
  `committed-file-drift`.
- `ci-push-checks-plan-lock-v1`:
  `toolchain-lock-drift`.
- `ci-push-checks-local-outputs-v1`:
  `local-file-drift`.
- `ci-push-checks-pnpr-config-v1`:
  `pnpr-config-drift`.
- `ci-push-checks-sandbox-deps-v1`:
  `sandbox-deps-drift`,
  which checks `sandbox-deps.json` against the manifest built from `pnpm-lock.yaml` without a build,
  and runs only when the lock,
  the manifest,
  its generator or a file that every check shares changed.
- `ci-push-checks-plugin-bundles-v2`:
  `plugin-bundles`.
- `ci-push-checks-package-test-kinds-v2`:
  `package-test-kinds`.
  `v2` is the bump the Rust tests a push check runs rule took:
  a `v1` record was written before a crate whose Rust tests no push check ran turned the check red.
- `ci-push-checks-manifests-v1`:
  `catalog-specifiers`.
- `ci-push-checks-task-v1`:
  the fast-subset tasks that remain,
  `build-` and `unit-` by id.
- `ci-push-checks-cargo-and-catalog-v1`:
  `rust-frozen-lockfile`.
- `ci-push-checks-logger-fuzz-v2`:
  `logger-fuzz`.
  `v2` is the bump that added `//package/logger/core:test:burst-capacity` to its task list:
  a `v1` record was written by a check that did not run the memory-retention guard.
- `ci-push-checks-toml-edit-fuzz-v1`:
  `toml-edit-fuzz`.
- `ci-push-checks-expensive-unit-tests-v1`:
  `expensive-unit-tests`.
- `ci-push-checks-cargo-shadow-suite-v1`:
  `cargo-shadow-suite`.
- `ci-push-checks-semantic-bridge-v3`:
  the three `semantic-bridge-<platform>` checks.
  `v2` is the bump the corrected `package/ownership-marker/foreign-borrowed/` read path took:
  a `v1` record was written while the plural misspelling selected nothing for that package.
  `v3` is the bump that dropped `package/config/oxlint/` and `package/oxlint-plugin/no-restricted-syntax/`
  from their reads,
  because the host tasks those checks run never read either folder (issue 1845).
- `ci-push-checks-fs-id-v3`:
  the three `fs-id-<platform>` checks.
  `v2` is the bump that made them test and build the Rust crates beside `package/fs-id/core/`,
  which a `v1` record says nothing about.
  `v3` is the bump that made a change to what those crates depend on select them,
  such as one to `package/mounted-volumes/core-rust/`,
  which a `v2` record was written without.
- `ci-push-checks-env-local-json-host-v1` and `ci-push-checks-env-local-json-container-v1`:
  the two `env-local-json` jobs.
- `ci-push-checks-music-player-android-app-v1`:
  `music-player-android-app`.
- `ci-push-checks-music-player-android-device-tests-v1`:
  `music-player-android-device-tests`.
- `ci-push-checks-linter-kotlin-v1`:
  `linter-kotlin`.
- `ci-push-checks-windows-firewall-tests-v1`:
  `windows-firewall-tests`,
  the crates the check chooser selected,
  and the state token the record step carries.
- `ci-push-checks-windows-crate-tests-v1`:
  `windows-crate-tests`,
  the crates the check chooser selected,
  and the state token the record step carries.
- `ci-push-checks-music-player-desktop-tests-v1`:
  `music-player-desktop-tests`.
- `ci-push-checks-music-player-desktop-e2e-v2`:
  `music-player-desktop-e2e`.
  `v2` is the bump the repository tools action took:
  a `v1` record was written by a job that did not install the `cargo-nextest` its sound step runs.
- `ci-push-checks-music-player-desktop-sound-v2`:
  `music-player-desktop-sound`.
  `v2` is the bump the repository tools action took:
  a `v1` record was written by a job that did not install the `cargo-nextest` its step runs.
- `ci-push-checks-guard-inspections-v1`:
  `guard-inspections`,
  the cases the check chooser selected,
  and the state token the record step carries.
- `ci-push-checks-mvm-cli-unit-tests-under-node-v1`:
  `mvm-cli-unit-tests-under-node`.

### A change of the root `BUILD`

Status:
unapproved and non-final,
written on 2026-12-24,
no review by another vendor has read it.

The root `BUILD` is generated and changes many times a day,
mostly in lists that name one package's files.
The package tests,
the browser tests,
the Oxlint package check and the closure rule check read what a change of it reaches instead of selecting everything,
in `src/ci-push-checks-what-a-root-build-change-reaches.ts`.
Every fixed check with a Pants task reads the file the same way,
as a change of the targets its task reaches;
a fixed check that runs no task counts no target,
and a file that cannot be read counts whole,
as `src/ci-push-checks-fixed-check-coverage.ts` does:

- Every package when a target the job itself runs changed,
  directly or through another target of the root:
  the targets its steps,
  composite actions and their programs name,
  the environment `pants.toml` names,
  and `sandbox_root_inputs`.
  A job that puts no Pants on the runner runs none of them,
  which is so for the closure rule check.
- The packages whose own run names a changed target,
  through their targets or another package's,
  and what depends on them.
- For a changed `workspace_sources_` or `external_inputs_` list,
  the package the list is for and those whose run names it.
- Otherwise nothing:
  a task someone runs by hand,
  a new target nothing names,
  a comment or a layout.
- Every package when either end of the range cannot be read as targets:
  no file,
  a text the reader cannot follow,
  a name given twice,
  or a changed declaration with no name.
  A package whose own `BUILD` file cannot be followed counts as naming every changed target.

`src/ci-push-checks-build-file-declarations.ts` reads the file as Python does as far as strings,
comments and brackets need,
because the root holds scripts of many lines that a reader of line starts would cut.
`src/ci-push-checks-root-build-reading-of-each-check.ts` says what each check's job runs.
`src/ci-push-checks-what-a-root-build-change-reaches.unit.test.ts` holds each way a change reaches a package,
on an invented file and on this repository's own.

A wrong answer of nothing passes the change without a look,
until the daily run,
which checks everything.
The Rust tests and Rust lint checks never took the root `BUILD` as a shared input,
so a change of a target their crates run selects no crate until the daily run.
A check added with the root `BUILD` in its shared inputs and no reader keeps selecting everything.

### A change under `package/monorepo-task/`

Status:
unapproved and non-final,
written on 2026-12-25,
no review by another vendor has read it.

`package/monorepo-task/` is a shared input of the plan.
The closure rule,
Rust lint,
Rust tests,
Oxlint package and browser tests checks judge it more closely,
because most changes there touch a program their jobs never run,
a release or a publication among them,
and a check that selects everything holds several runners for an hour.
The closure rule,
Rust lint and Rust tests checks select the crate sample described under their sections
when one of their job's files changes;
the Oxlint package and browser tests checks still select everything.

- A file of the folder that the job runs still selects everything:
  the programs of its steps and composite actions,
  those the targets it runs start,
  the program the link on its search path points to,
  and everything those import.
  They are read from the commit under test,
  only for a range that changed the folder
  (`src/ci-push-checks-job-files-of-the-other-checks.ts`).
- Any other file of the folder is judged like a file of any package.
  What a job imports from outside the folder is judged as before,
  through the dependency graph.
- A job that cannot be read keeps the whole folder
  (`src/ci-push-checks-job-files-as-shared-inputs.ts`).

The checks that run as a whole and take every shared input,
such as `logger-fuzz` and `cargo-shadow-suite`,
count only the shared files their job uses
(`src/ci-push-checks-job-files-of-the-fixed-checks.ts`):

- The files found as in the list of this section,
  and those the targets of the check's own task start,
  name or declare.
- Of `.github/actions/` the actions the job's steps use,
  and of `.github/workflows/` only the job's own lines of `push-checks.yml`.
- The root configuration and lock files,
  all of them.

Only checks that the daily run starts whatever changed are read this way.
The checks on macOS and Windows,
which a night starts only when something changed,
keep every shared input.
A program a job starts by its name alone would be missed,
so `src/ci-push-checks-job-files-as-shared-inputs.unit.test.ts` fails for each new one that names another program,
until somebody says what the name is for.

The package tests check reads its own job the same way,
as "What a push selects" under "The package tests check" says.
A wrong answer passes a change to a job without trying the job,
until the daily run,
which checks everything.
`src/ci-push-checks-job-files-as-shared-inputs.unit.test.ts` holds each job's programs to be among its files.

Only the steps whose programs can change what a package's check says count:
a step that prepares the machine or runs the check counts,
while a step that only reads out a job's results,
records a state token or uploads an artifact does not.
The judgement of each step of the four jobs stands in `src/ci-push-checks-job-step-judgements.data.ts`,
and a step the table does not name counts until someone judges it.
`src/ci-push-checks-job-steps.unit.test.ts` fails for a step of those jobs that the table lacks.

A list the jobs load with one entry for each package or task is read by its entries
(`src/ci-push-checks-package-list-changes.ts`,
which names those lists):
both versions are loaded as modules and their entries compared,
a changed entry chooses the packages it names,
and a changed `reason` or another order chooses nobody.
A list that does not load,
one that holds more than data,
and a changed entry that names no package choose every package.
A list of measured times (`*-times.data.json`) chooses nobody,
because it only divides the packages over machines.
The lists include `rust-tests-runner-needs.data.ts`,
the two records of `rust-ubuntu-packages.ts`,
and the crate release registry `releasable-crates.json`.
For a fixed check a changed list counts only when a changed entry names a package that check runs,
and a changed layout block of `monochromatic-lint.config.jsonc` counts only for a check that runs the linter and its
package;
a file that cannot be read or compared counts whole,
as `src/ci-push-checks-fixed-check-coverage.ts` decides.
`rust-tests` and `rust-lint` read `rust-ubuntu-packages.ts` and the runner needs by their entries
through the same comparison when a job file loads them.
The closure rule reads only the configuration blocks that set `rust/avoidable-closure`,
so a renamed layout block selects no crate.

The check catalogue,
`src/ci-push-checks-catalogue.data.ts`,
is read by its content,
because it changes many times a day and every job imports it,
for the report at its end if for nothing else.
One thing in it changes what a job runs:
the tasks its checks name,
which the package tests job leaves to them.
So a change of the file tests the packages whose named tasks were added or removed,
and selects nothing for the closure rule,
Oxlint package and browser tests checks
(`src/ci-push-checks-what-a-catalogue-change-reaches.ts`).
A commit that does not hold the file keeps it a program the jobs run,
which selects everything.
`src/ci-push-checks-what-a-catalogue-change-reaches.unit.test.ts` holds every task of a check to be found in the
file's own source,
so a task built by a program instead of written would fail the test.

### What selects a check

A check runs when anything it reads changed in its range.
What it reads is the union of three things:

- Its `reads` patterns.
  A pattern ending in a folder separator reads every path under that folder;
  a star pair crosses folders and a single star stops at one.
- The dependency graph:
  every package and crate folder its named folders declare through `workspace:*` entries in `package.json` files and `path =` entries in the dependency tables of `Cargo. toml` files,
  closed over the whole graph.
  A `path =` entry starts from the folder its manifest sits in,
  which may lie below the package folder,
  as `package/music-player/android-app/rust` does.
  A pattern that names a folder of packages,
  such as `package/fs-id/`,
  names every package in it.
  The graph is read from the commit's own tree,
  so a generated file no commit tracked can never add an edge.
- The shared inputs,
  which select every check:
  the `.github/workflows/` and `.github/actions/` folders,
  `package/monorepo-task/`,
  and the repository's root configuration and lock files,
  the pnpm hook files,
  the root `BUILD` and `sandbox-deps.json` among them.
  The list is `ROOT_CONFIGURATION_FILES` in `src/ci-push-checks-catalogue.data.ts`.
  Of the three folders a check that runs as a whole counts only what its job uses
  (see "A change under `package/monorepo-task/`").
  `monochromatic-lint.config.jsonc` and `rust-catalog.toml` are not shared inputs:
  the linter configuration is read by the checks that run the linter and by the linter's own tests,
  and the Rust dependency catalog only by `rust-frozen-lockfile`'s own reads.
  A check whose job costs too much to start on every one of those names its own patterns in their place
  (`sharedInputs`),
  which the two checks of the job `music-player-android-app`,
  `music-player-android-device-tests`,
  `closure-rust`,
  `rust-lint`,
  `windows-firewall-tests` and `windows-crate-tests` do
  (see "The Android app check",
  "The Android device tests check",
  "The Kotlin linter's tests",
  "The closure rule check",
  "The Rust lint check",
  "The Windows firewall tests check" and "The Windows crate tests check").
  The checks that look at packages one by one apply them in their own selection,
  because they never read `reads`:
  `oxlint-packages` looks at every package on such a change,
  `closure-rust` reads its own shared inputs,
  `package-tests` reads the workflows,
  the actions and the two lock files more closely (see "The package tests check"),
  and `rust-lint` reads its own shared inputs and the crate sample (see "The Rust lint check").
  `rust-tests` reads its own shared inputs,
  the crate sample and the lists by their entries
  (see "The Rust tests check").

A changed `package.json` whose two texts differ only in their top-level `version` value and a changed `CHANGELOG.md`
select no check and no package,
read by `src/ci-push-checks-ignored-range-changes.ts` once per range.
Fixed checks apply that to their coverage and the package-by-package checks to their selections;
the always-running,
whole-tree checks are untouched,
so the repository lint still reads a changed changelog as Markdown and the forbidden-strings scan still walks it.
`env-local-json-host` stays selected by a version-only change of `package/search-fetch/cli/package.json` or
`package/search-fetch/mcp/package.json`,
because its steps run the search-fetch tests that compare those manifests' versions with the server identity and the
commands' `--version` output;
every other manifest in its range is ignored.
`src/ci-push-checks-version-and-changelog-only-changes.unit.test.ts` holds each check kind and the recorded range of
the last version pull request to that rule.
A list of measured times only divides work over machines,
so a change to one selects no check and no package.

A change of `.github/workflows/push-checks.yml` is judged per check.
The check's job comes from the `job` of its `CHECK_CATALOGUE` entry.
What counts is that job's own lines,
`needs`,
`if` and `timeout-minutes` among them,
and every top-level setting that reaches all jobs.
Comments,
another job,
`name`,
`on` and `concurrency` select nothing.
The file is cut by its indentation and not parsed,
so whatever that cannot follow selects everything:
a file that cannot be read,
a missing job,
an alias,
or the same keys in another order.
`src/ci-push-checks-what-a-workflow-change-reaches.ts` holds this.

`src/ci-push-checks-catalogue-coverage.unit.test.ts` holds the catalogue to the repository:
a pattern written without a wildcard names a tracked file,
and every tracked file a check's tasks declare in their `BUILD` files selects the check,
apart from the declared inputs the suite lists as not read,
each with its reason.

Every replaced workflow's own `paths:` list is kept path by path,
and `src/ci-push-checks-workflow-paths.unit.test.ts` reads those lists out of the workflows and requires each entry to select its check.
The exception is `readonly-semantic-bridge.yml`'s `package/config/oxlint/**` and `package/oxlint-plugin/no-restricted-syntax/**`,
which the test records as unread because the job never exercises those folders (issue 1845).

`unit-container-limit-core` runs on every push,
because the ledger it tests reads every tracked file.

### How each event decides

- A push to `main` reads the record store and gives each check the range from its own record to this head.
- A push to any other branch runs the same selection as `main` and records nothing,
  because only `main`'s pushes write records;
  the workflow does not start on such a branch today.
- A pull request and a merge group compare cumulatively against their base,
  with the merge base as the range's start,
  and record nothing.
  A check that runs on every push runs on them too.
  See "A request's comparison base".
- The daily schedule starts the whole Linux profile over the whole tree and the full `catalog-specifiers` check,
  and starts a macOS or Windows job only when something it reads changed since the daily run before it
  (see "The daily run's comparison").
  The Windows firewall tests and Windows crate tests jobs are the exceptions:
  pushes start them and the daily run does not
  (see "The Windows firewall tests check" and "The Windows crate tests check").
- A manual dispatch starts every check over the whole tree,
  which is what makes it the qualification run the plan's step zero asks for.
  Its `checks` input may name the ids of the checks to start,
  separated by spaces,
  which starts those alone;
  a name the workflow does not have fails the plan.
  Its `cases` input may name guard inspection cases,
  separated by spaces,
  for `guard-inspections`,
  as a unique case name,
  `script#case`,
  or a full `//package/ide/app:inspect.<script>#<case>` token.
  Its `packages` input may name package folders,
  separated by spaces,
  for the named checks that look at packages one by one:
  `package-tests`,
  `browser-tests`,
  `oxlint-packages`,
  `closure-rust`,
  `rust-tests`,
  `rust-lint`,
  `windows-firewall-tests` and `windows-crate-tests`.
  Each looks only at the named folders it can check,
  so a mend can be proven without checking every package:
  `gh workflow run push-checks.yml --ref <branch> --field checks=package-tests --field packages='package/or-throw/core'`.
  The check chooser fails for a folder none of the named checks can check,
  for packages without `checks`,
  and when none of the named checks looks at packages one by one.
  A named check that cannot be narrowed to packages runs whole.
  Like every manual run,
  it records nothing the check chooser reads.

### Checking a branch before it lands

Before landing a branch,
check it by hand with the one word `changed` in the `packages` input:
this is the way to check a branch before it lands,
because it selects for every check exactly the packages a push of that branch to `main` would select,
including the packages whose tests read a changed file of another package.

```sh
# package/monorepo-task/core-exec/README.md, the push checks of a branch as a push of it would select them
gh workflow run push-checks.yml --ref <branch> --field packages=changed

# package/monorepo-task/core-exec/README.md, the same selection for two named checks only
gh workflow run push-checks.yml --ref <branch> --field checks='rust-tests package-tests' --field packages=changed
```

`changed` reads the changed paths between the merge base of `origin/main` and the branch's head,
then gives every check the selection rule a push to `main` uses.
It uses no recorded pass:
a pass recorded on `main` anchors `main`'s changes beside the branch's,
or none at all when the branch stands behind the recorded commit,
so the merge base alone covers this branch's changes.
The plan's log names the merge base and each check's chosen packages and the file that chose them.
Naming `changed` together with a package folder fails the plan with a plain sentence,
and naming checks keeps only those checks.
When `checks` is empty,
every check that such a push would start runs.

### Product releases run their own tests

`.github/workflows/browser-selector-release.yml`,
`.github/workflows/ide-release.yml`,
`.github/workflows/music-player-release.yml` have a `tests` job beside their builds,
and the jobs that attest and publish need it.
`src/product-release-products.data.ts` names the crate folders each product is built from.
`src/product-release-tested-crates.ts` selects the crates the Rust tests check tests in the released files,
closed through `path =` entries,
and refuses a crate whose tests another check has and a product with no tested crate.
`src/product-release-tests-packages.ts` writes the selection as the `packages` output,
and `.github/actions/release-rust-tests/action.yml` runs the steps of the push checks' `rust-tests` job
in the same order,
saving no cache and writing no record step.
After the ordinary tests,
`src/product-release-speed-tasks.ts` runs every speed task of the product's crates one after another,
through `speedTasksRedReasonOf` of `src/crate-publish-speed-tasks.ts`,
the same function the crate publish workflow's speed step calls.
A red speed task ends the tests job red,
so nothing of the release is attested,
tagged or published.
Every release that runs the action runs this step,
alphas included:
the action's `alpha` input leaves the ordinary tests out for an alpha and still runs the speed tasks.
The system monitor release runs the same selection and speed steps in its `build` job after the build.

- Both releases' `tests` jobs have an `x64` and an `arm64` leg.
  The Browser Selector release's `tests` and `build` jobs have the same two legs,
  on GitHub's `ubuntu-24.04` and `ubuntu-24.04-arm`.
  The IDE release's `build` job has the same two legs.
  The IDE's `arm64` legs run on GitHub's `ubuntu-24.04-arm`.
  The IDE's `x64` legs run on Namespace machines of 16 processors and 32 GiB,
  Ubuntu 24.04 with the privileged container feature and no cache volume or cache label,
  and every run stays on GitHub's runner while the repository variable `PUSH_CHECKS_ON_GITHUB_MACHINES` is `true`.
  `.github/actions/namespace-machine-setup` prepares each machine with `caches: 'false'` and `containers: 'true'`.
  The container bound follows the machine through `package/ide/app/bin/container-bounds-for-ci-runner.ts`.
  The music player's `x64` tests leg stays on `ubuntu-latest`,
  and its `arm64` tests leg runs on GitHub's `ubuntu-26.04-arm`,
  because Ubuntu 24.04 has no KDE Frameworks 6 that the desktop notification tests call.
- The Browser Selector release tests `package/browser-selector/desktop-app` and every crate it reaches;
  the IDE release tests `package/ide/app` and every crate it reaches;
  the music player release tests `package/music-player/desktop-app`,
  `package/music-player/android-app` and every crate they reach.
- The music player's `android-checks` job runs the Android host checks (`music-player-android-app`),
  divided over runners by `src/music-player-release-android-checks-matrix.ts` as the push checks divide them.
  `build-android` needs it and `tests`,
  so no APK is signed with the release key before both passed.
- No job looks for,
  waits for,
  or starts another run.
  No job holds `actions: write` or `contents: write` except `release`,
  which creates the tag and the release.
- A red test fails its job,
  and the run names the failing test in that job's log.
  Nothing is attested,
  tagged,
  published or signed with the release key before it passed.
- A dry run runs the tests too.

The owner's decision and the proof design it replaced are
[the release decision](../../../doc/decision/a-product-release-runs-its-own-tests.md).

### Limits

- The store lists one page of a hundred finished runs for each conclusion
  and reads jobs for at most nineteen runs that can hold a record,
  which `CI_PUSH_CHECKS_RUNS` lowers for a test.
  A check whose last pass is older than those nineteen and that no newer run carries is read as never passed.
  Each jobs read lists one page of a hundred jobs.
- The checkout is deepened to the oldest run the jobs reads reach when each listed run counts,
  further only to the oldest run listed when the reading goes past it,
  and again to the oldest carried pass it falls back to,
  which a shallow checkout does not hold;
  the check chooser's own step still fetches `main` once.
  A commit the checkout does not hold after both deepenings is never treated as an ancestor.
- `gh` must be on `PATH` with a token that carries `actions: read`.
- The program reads the tree of the commit under test,
  not the working tree,
  so a dirty checkout changes nothing it decides.
bash-output-filter:
  output passed the filter's 120000-byte bound,
  forwarding 94464 bytes after it unfiltered

[namespace-volumes]: https://namespace.so/docs/architecture/storage/cache-volumes#cache-hits-and-misses
[namespace-features-unknown]: ../../../doc/troubleshooting/namespace-features-in-github-jobs-have-other-names-than-in-nsc-and-an-unknown-one-is-ignored.md
