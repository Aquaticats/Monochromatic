# file-enforcer command line

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

The `file-enforcer` binary over [`monochromatic-file-enforcer`](../core-rust/README.md).
It generates and checks the files this repository derives from other files,
as described in [`doc/decision/file-enforcer-rust-rewrite.md`](../../../doc/decision/file-enforcer-rust-rewrite.md).

## What it does

`file-enforcer check` reports each generated file that is missing or differs from what its rule produces,
and `file-enforcer write` regenerates them:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/file-enforcer/cli/asset/readme/check-write-and-check-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-write-and-check-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-write-and-check-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-write-and-check-in-zsh-still-light.svg">
<img src="asset/readme/check-write-and-check-in-zsh-animated-light.svg" width="1124" alt="Terminal recording: file-enforcer check reports the missing CLAUDE.md and exits 1, file-enforcer write creates it, and a second check exits 0.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/file-enforcer/cli/asset/readme/check-write-and-check-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-write-and-check-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-write-and-check-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-write-and-check-in-bash-still-light.svg">
<img src="asset/readme/check-write-and-check-in-bash-animated-light.svg" width="1124" alt="Terminal recording in bash: file-enforcer check reports the missing CLAUDE.md and exits 1, file-enforcer write creates it, and a second check exits 0.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/file-enforcer/cli/asset/readme/check-write-and-check-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-write-and-check-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-write-and-check-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-write-and-check-in-fish-still-light.svg">
<img src="asset/readme/check-write-and-check-in-fish-animated-light.svg" width="1124" alt="Terminal recording in fish: file-enforcer check reports the missing CLAUDE.md and exits 1, file-enforcer write creates it, and a second check exits 0.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/file-enforcer/cli/asset/readme/check-write-and-check-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-write-and-check-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-write-and-check-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-write-and-check-in-pwsh-still-light.svg">
<img src="asset/readme/check-write-and-check-in-pwsh-animated-light.svg" width="1124" alt="Terminal recording in PowerShell: file-enforcer check reports the missing CLAUDE.md and exits 1, file-enforcer write creates it, and a second check exits 0.">
</picture>
</a>

</details>

Each picture opens the recording in a player where you can pause,
seek and copy the text.
The recordings use a small invented project whose `file-enforcer.config.jsonc` has one `concat` rule
that builds `CLAUDE.md` from a short fixed preamble and `AGENTS.md`,
and each begins by showing both files.

`file-enforcer explain` names the rule that generates or reads a given path:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/file-enforcer/cli/asset/readme/explain-path-rule-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/explain-path-rule-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/explain-path-rule-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/explain-path-rule-in-zsh-still-light.svg">
<img src="asset/readme/explain-path-rule-in-zsh-animated-light.svg" width="1124" alt="Terminal recording: file-enforcer explain CLAUDE.md names the rule that generates it and explain AGENTS.md names the rule that reads it.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/file-enforcer/cli/asset/readme/explain-path-rule-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/explain-path-rule-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/explain-path-rule-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/explain-path-rule-in-bash-still-light.svg">
<img src="asset/readme/explain-path-rule-in-bash-animated-light.svg" width="1124" alt="Terminal recording in bash: file-enforcer explain CLAUDE.md names the rule that generates it and explain AGENTS.md names the rule that reads it.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/file-enforcer/cli/asset/readme/explain-path-rule-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/explain-path-rule-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/explain-path-rule-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/explain-path-rule-in-fish-still-light.svg">
<img src="asset/readme/explain-path-rule-in-fish-animated-light.svg" width="1124" alt="Terminal recording in fish: file-enforcer explain CLAUDE.md names the rule that generates it and explain AGENTS.md names the rule that reads it.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/file-enforcer/cli/asset/readme/explain-path-rule-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/explain-path-rule-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/explain-path-rule-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/explain-path-rule-in-pwsh-still-light.svg">
<img src="asset/readme/explain-path-rule-in-pwsh-animated-light.svg" width="1124" alt="Terminal recording in PowerShell: file-enforcer explain CLAUDE.md names the rule that generates it and explain AGENTS.md names the rule that reads it.">
</picture>
</a>

</details>

`file-enforcer watch` keeps the generated files current as their sources change,
and warns when a generated file is edited by hand before it regenerates it:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/file-enforcer/cli/asset/readme/watch-updates-and-warns-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/watch-updates-and-warns-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/watch-updates-and-warns-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/watch-updates-and-warns-in-zsh-still-light.svg">
<img src="asset/readme/watch-updates-and-warns-in-zsh-animated-light.svg" width="1124" alt="Terminal recording: file-enforcer watch writes the missing CLAUDE.md, regenerates it after AGENTS.md changes, and warns and regenerates after CLAUDE.md is edited by hand.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/file-enforcer/cli/asset/readme/watch-updates-and-warns-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/watch-updates-and-warns-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/watch-updates-and-warns-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/watch-updates-and-warns-in-bash-still-light.svg">
<img src="asset/readme/watch-updates-and-warns-in-bash-animated-light.svg" width="1124" alt="Terminal recording in bash: file-enforcer watch writes the missing CLAUDE.md, regenerates it after AGENTS.md changes, and warns and regenerates after CLAUDE.md is edited by hand.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/file-enforcer/cli/asset/readme/watch-updates-and-warns-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/watch-updates-and-warns-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/watch-updates-and-warns-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/watch-updates-and-warns-in-fish-still-light.svg">
<img src="asset/readme/watch-updates-and-warns-in-fish-animated-light.svg" width="1124" alt="Terminal recording in fish: file-enforcer watch writes the missing CLAUDE.md, regenerates it after AGENTS.md changes, and warns and regenerates after CLAUDE.md is edited by hand.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/file-enforcer/cli/asset/readme/watch-updates-and-warns-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/watch-updates-and-warns-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/watch-updates-and-warns-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/watch-updates-and-warns-in-pwsh-still-light.svg">
<img src="asset/readme/watch-updates-and-warns-in-pwsh-animated-light.svg" width="1124" alt="Terminal recording in PowerShell: file-enforcer watch writes the missing CLAUDE.md, regenerates it after AGENTS.md changes, and warns and regenerates after CLAUDE.md is edited by hand.">
</picture>
</a>

</details>

Stop `watch` with Ctrl-C.
A line that starts with `[outside the terminal]` is the recording's own note that a file was changed.

## Commands

```sh
file-enforcer write                         # regenerate every drifted file
file-enforcer check                         # report drift, exit 1 when anything differs
file-enforcer check --expected-dir /tmp/d   # also write /tmp/d/actual and /tmp/d/expected for diff tools
file-enforcer check --outputs committed     # only outputs that no .gitignore rule matches (CI, before generating)
file-enforcer check --outputs local         # only outputs that a .gitignore rule matches (after generating)
file-enforcer write --outputs local         # regenerate only the gitignored outputs
file-enforcer watch                         # keep files current, warn on hand edits
file-enforcer watch-service install         # install and start the login user service that runs watch here
file-enforcer explain CLAUDE.md             # which rules read or write this path
file-enforcer outputs                       # every generated path, one JSON line each
file-enforcer user write                    # rules that write outside the repository
file-enforcer user check
```

- `--config <path>` names the repository config;
  without it the nearest `file-enforcer.config.jsonc` above the current directory is used,
  and its directory is the worktree root.
- `--user-config <path>` names the per-user config;
  the default is `<config dir>/monochromatic-dev/file-enforcer/user.config.jsonc`.
- Unknown flags are rejected.

## Listing every generated path

`file-enforcer outputs` prints one JSON line for each path a rule of the repository config generates
and writes nothing.
A path is listed whether or not the file exists and whether or not it has drifted:
the plan's owners and declared rule outputs are read without comparing file contents.
Each line has `"type":"outputs"`,
`"code":"generated-path"`,
`path` (relative to the worktree root),
`rule`,
`kind`,
and `wholeFile`:

- `wholeFile` is `true` when the rule writes the whole content of the file
  (such as `concat`,
  `mirror`,
  `split-lines`,
  `browserslist`
  or `package-licenses`).
- `wholeFile` is `false` when the rule only owns some keys,
  lines or the mode of a file somebody else writes
  (such as `json-keys`,
  `toml-keys`,
  `publish-exports`,
  `rust-catalog`,
  `jetbrains-harper` or `mode-only`).

Order is the sorted path order.
A path owned by composing rules names the last rule that planned it.
Warnings are still printed as their own lines;
a rule failure prints its error lines and exits 1 instead of listing paths,
as `explain` does.

## Committed and local outputs

A fresh checkout holds every committed output and none of the gitignored ones,
so a plain `check` there exits 1 with a `drift-missing` line for each gitignored output.
`--outputs <all|committed|local>` on `check` and `write` selects which outputs the command considers:
`committed` for paths no `.gitignore` file matches,
`local` for paths one matches,
and `all`,
the default,
for both.
The option takes exactly one value:
`--outputs committed` and `--outputs=committed` are the same,
a repeated `--outputs`,
an unknown word,
and `--outputs` on `explain`,
`outputs`,
`watch` or the `user` commands are usage errors (exit 2).
To cover both sides,
omit the option.
Drift outside the selected side is not reported,
not repaired by `write`,
and does not change the exit code;
rule failures are not drift and fail the run under every scope.
[The engine's Committed and local outputs section](../core-rust/README.md#committed-and-local-outputs)
defines the split,
what a scoped run reports,
and why the split is derived rather than declared.

Order for CI on a fresh checkout:

Note 2026-12-06T15:40:00-05:00:
the workflow named in the comment below was deleted this day,
and the same order is the quick job of `.github/workflows/push-checks.yml`,
whose checks are `committed-file-drift` and `local-file-drift`.

```sh
# the order .github/workflows/advisory-core.yml runs
file-enforcer check --outputs committed   # exit 0: every committed output matches the checked-in files
pants --no-pantsd export-codegen //:prepare.pnpm # writes the local outputs
file-enforcer check --outputs local       # exit 0
file-enforcer check                       # exit 0: nothing anywhere
```

## Rule kinds linked here

The engine (`monochromatic-file-enforcer`) does not link the libraries behind three rule kinds;
this binary does,
through `production_registry` in `src/kinds.rs`,
which the server uses.

- `rust-catalog`:
  `monochromatic-dependency-catalog`.
  Reads `rust-catalog.toml` and every manifest the globs match through the view,
  so it sees what the `toml-keys` rules planned,
  and plans the catalog and every `[workspace.dependencies]` table in one pass.
  It composes,
  and belongs after the `toml-keys` rules.
- `browserslist`:
  `monochromatic-browserslist`.
  Reads the query file and the data `lock` (a repository-root `browserslist-data.lock.json`) and owns its output.
  The pinned data comes from the user cache,
  and a missing pinned tarball is fetched once from the npm registry and verified against the lock;
  nothing unpinned is ever fetched.
  The resolver implements no config sections,
  so `environment` selects nothing:
  a query file without sections resolves its default queries,
  and a `[section]` line is refused as `not implemented`.
- `jetbrains-harper` (per-user config only):
  `monochromatic-xml-edit` and `serde_json`.
  The view root is the home directory;
  the rule reads `<config>/JetBrains/<product>/options` of the newest product matching `productPrefixes`,
  where `<config>` is `XDG_CONFIG_HOME` (read when the binary starts) if it is an absolute path below the home directory,
  and `.config` under the home directory if it is unset,
  empty or relative
  (the XDG Base Directory rule;
  the retired TypeScript tool used any set value as it stood).
  An absolute value outside the home directory is a `jetbrains-harper-skipped` warning naming it,
  because the view cannot read outside its root.
  It edits `option` values attribute by attribute,
  so comments inside managed entries survive,
  and it skips with a `jetbrains-harper-skipped` warning when the IDE,
  its settings files or the base Harper server are absent.
  The base server match,
  the options copied to scoped servers,
  the schema default and the `harper-ls.excludePatterns` key are fixed in the rule,
  carried over from the retired TypeScript policy.

## The `publish-exports` kind

`publish-exports` is built into the engine and keeps every published `package/*/*/package.json`'s
`publishConfig.exports` equal to its `exports` map without the `./ts` and `./ts/*` subpaths,
which `doc/decision/npm-publishing.md` promises is the publish-time surface.
A private package and a manifest without a `./ts` export are left untouched,
and a `publishConfig` that is not an object is a `manifest-shape` finding that changes nothing.

## The `json-keys` kind

`json-keys` is built into the engine rather than linked from another crate,
so the binary needs no library for it.
`file-enforcer.config.jsonc` owns every `package/*/*/package.json` repository object and homepage link through it,
so the pre-transfer owner cannot come back to generated metadata (issue 1124).
What a `check` run says about one manifest:

- `drift-content` when the manifest still names the pre-transfer owner or lacks the directory and homepage the
  rule derives from where the file sits.
- `manifest-shape` when `repository` is there but is not an object (a string,
  `null`,
  an array,
  a number or a boolean),
  naming the file and the value it holds.
  `write` then changes nothing in that manifest,
  because appending a homepage beside a repository the rule never made current is exactly how the old owner survived.
- `manifest-invalid`,
  `not-utf8` or `file-too-large` when the rule cannot read the manifest;
  the message says what the parser accepts and the other rules still run.

`tests/binary/rule_kinds.rs` runs the built binary over a manifest carrying the pre-transfer URL and over one whose
`repository` is a string.

## The removed `shell-path` and `directory-path-list` kinds

`shell-path` and `directory-path-list` are gone.
chromapm's shell hook now adds a checkout's folders to `PATH` after `cd`,
and a checkout names them under `environment.folders` in its `chromapm.plan.jsonc`
([Folders a checkout adds to PATH](../../chromapm/cli/README.md#folders-a-checkout-adds-to-path)).
`file-enforcer` no longer writes `.cache/path.bash`,
`.cache/path.fish`
or `.cache/package-bin-dirs.json`,
and it leaves any of those files an older run left in a checkout.
A config that still names either kind fails with a message saying the kind is gone
and that chromapm's plan holds its folders now.

## Output

Standard output is JSON lines only,
including clap's help,
version and usage errors (event types `help`,
`version`,
`error` with code `usage-error`).
Each line has `schemaVersion`,
`sequence` (per process),
`type`,
`code`,
`message`,
and optionally `hint`,
`path`
and `rule`.
Exit codes:
0 clean,
1 drift (within the selected `--outputs` side),
rule failure,
or a server that could not be started or reached,
2 bad command line or config.

## The server

Each command is a client of a server that starts on demand,
one per worktree (and one for the per-user config),
and exits
when idle.
`FILE_ENFORCER_IDLE_SECONDS` sets the idle time of servers a command starts (default 120);
containers and CI set it low for deterministic shutdown.
A value that is not a whole number of seconds is a usage error (exit 2)
whose diagnostic names the variable and the rejected value,
never a silent fall back to the default.
The socket lives under `$XDG_RUNTIME_DIR/file-enforcer`,
or `<cache dir>/file-enforcer/run` when that variable is unset
or unusable.
The hidden `serve` command is what the first client runs,
detached.

## Running watch at login

`file-enforcer watch-service install` writes the systemd user unit `file-enforcer-watch.service`,
links it into `default.target.wants` with
`systemctl --user --no-ask-password enable --no-reload file-enforcer-watch.service`,
and starts it by name with `systemctl --user --no-ask-password start file-enforcer-watch.service`.
It writes no manager reload.
A manager that has not loaded the unit reads the file this command wrote;
a manager that already holds a copy keeps it until its next boot or a reload a person runs
([how a user manager reads unit files](../../../doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md#a-unit-already-loaded-keeps-the-configuration-it-read-until-a-reload)).
The owner chose this service on 2026-12-19
(`doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`,
section "file-enforcer's watch at login").
The session-start hooks of Claude Code (`package/claude-code-plugin/session-start-housekeeping`)
and Pi (`package/pi-plugin/refresh-before-load`) stay as backstops,
and so does the push checks' file check
(`.github/workflows/push-checks.yml`,
steps `committed-file-drift` and `local-file-drift`).

The unit runs `<repository>/.cache/chromapm-bin/file-enforcer watch` with `WorkingDirectory=<repository>`,
and asks the login target to start it (`WantedBy=default.target`).
It confines the process in nothing but the two limits of this section,
so the watch reaches the session bus the user manager supplies,
and writes its notification's channel file under the home folder
(`knotifications6/monochromatic-generated-file-put-back.notifyrc` in the data folder,
on Plasma).
That checkout link is the only path the install uses:
when it is missing,
the install refuses with a diagnostic naming it and writes no unit.
It carries two limits sized from measurements of the whole cgroup of the installed service on 2026-12-19:
`MemoryMax=128M`,
about 2.4 times the whole cgroup's `memory.peak` of 56,868,864 bytes after hand-edit rounds at a 256M runtime cap,
and `CPUQuota=100%`,
one core;
three whole-cgroup hand-edit rounds used 0.432 s of processor time in `cpu.stat` with no throttling,
while an earlier 25% quota was throttled 45 periods (3.43 s) across five edits.
The measurements are written in comments beside the values in the unit.
`Restart=on-failure` starts a failed watch again at the manager's default pace;
the manager's default start limit stops a persistent failure,
and the session-start hook remains the backstop.

The command writes the unit into `$XDG_CONFIG_HOME/systemd/user` when that variable is an absolute path,
and `~/.config/systemd/user` otherwise.
`--unit-directory <dir>` writes the unit elsewhere,
`--binary <path>` names another executable,
and `--no-enable` writes the unit without asking the manager.
On this workstation the service is installed at `~/.config/systemd/user/file-enforcer-watch.service`,
linked in `default.target.wants`,
and active over `~/Monochromatic` with that checkout's `.cache/chromapm-bin/file-enforcer`.

A running watch keeps the version it started with.
After an update of `file-enforcer` start it again,
or it goes on writing what the older version demands:

```sh
systemctl --user --no-ask-password restart file-enforcer-watch.service
```

To stop the service without removing it:

```sh
systemctl --user --no-ask-password stop file-enforcer-watch.service
```

To stop it and remove it:

```sh
systemctl --user --no-ask-password disable --no-reload --now file-enforcer-watch.service
rm ~/.config/systemd/user/file-enforcer-watch.service
systemctl --user --no-ask-password reset-failed file-enforcer-watch.service
```

When the manager already lists the unit,
the install clears its last run,
stops it,
waits up to 5 s for the manager to let it go,
and then enables and starts the newly written file.
A manager that started with the unit enabled keeps its copy,
so on this lingering account (`Linger=yes`) it reads the new file only after the next boot or a reload a person runs
([the measurements of a held unit](../../../doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md#a-manager-that-started-with-the-unit-enabled-keeps-it-and-no-reload-free-step-makes-it-read-the-new-file));
the install starts the older words again and ends 1 saying the written file waits for that read.
No step of this package asks for a reload
([the record of this workstation's reload](../../../doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md)).
`file-enforcer watch-service install` runs again the same way to restore it.

Unapproved and non-final:
the owner accepted the service on 2026-12-19;
the `file-enforcer-watch-runs-at-login` run wrote and checked this section and the install on this workstation,
with no separate reviewer.

## Tests

```sh
pants --no-pantsd export-codegen //package/file-enforcer/cli:test
```

The tests run the built binary in scratch worktrees with their own runtime directories,
and a guard stops any server a test leaves.
The watch notification test runs the binary on the private session bus of
`package/nested-wayland-session/cli`'s notification recorder
(`pants --no-pantsd export-codegen //package/nested-wayland-session/cli:build.debug`)
and reads the watcher's `Notify` call from that recorder's log.
Every other command of the tests is given a session bus address that leads nowhere,
and its own home,
config and data folders,
so no test reaches the desktop of the person who runs it.

## Closure lint suppression

The unified linter runs `rust/avoidable-closure` over this crate,
and the rule accepts no comment directive and no per-line configuration.
One module carries the rustc `expect` attribute the rule accepts:

- `src/args.rs`:
  the inner `#![cfg_attr(dylint_lib = "monochromatic_lint_closure", expect(avoidable_closure, reason = "..."))]`
  covers the six closures that clap's derive generates in `FromArgMatches` for the required fields.
  Their spans are the field types the author wrote
  (`String`,
  `u64`,
  `PathBuf`,
  `bool`),
  so no closure exists in the source to refactor,
  and the derive output cannot be edited.
  Configuration cannot replace the attribute:
  the only lever is a path exemption,
  which would also exempt the author-written code of the file.
  The linter's own `src/cli_options.rs` carries the same attribute for the same reason
  (`package/linter/monochromatic-lint/README.md`,
  section "Suppression record").
  A lint that skipped closures inside items marked `#[automatically_derived]` would make the attribute unnecessary.

## Owner answers of 2026-11-10

- Asked whether the repository links in `package.json` (issue 1124) should be owned by a rule,
  the owner answered at 2026-11-10T08:19:14-05:00:
  "A file-enforcer rule (Recommended)",
  for `repository` and `homepage`.
- Asked whether the 30 packages with no `license` field (issue 2994) declare one,
  the owner answered at 2026-11-10T08:19:14-05:00:
  "LGPL-3.0-or-later (Recommended)",
  for the 27 that declared none.
- Asked whether `file-enforcer` writes one MIT text per package,
  the owner answered at 2026-11-10T05:40:16-05:00:
  "One text per package (Recommended)".
  Agent `file-enforcer-mit-text-per-package` builds it,
  and `fix/file-enforcer-issue-1645` stays off main.
