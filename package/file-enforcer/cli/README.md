# file-enforcer command line

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

The `file-enforcer` binary over [`monochromatic-file-enforcer`](../core-rust/README.md).
It generates and checks the files this repository derives from other files,
as described in [`doc/decision/file-enforcer-rust-rewrite.md`](../../../doc/decision/file-enforcer-rust-rewrite.md).

## What it does

`file-enforcer check` reports each generated file that is missing or differs from what its rule produces,
and `file-enforcer write` regenerates them:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/file-enforcer/cli/asset/readme/check-write-and-check.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-write-and-check-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-write-and-check-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-write-and-check-still-light.svg">
<img src="asset/readme/check-write-and-check-animated-light.svg" width="1124" height="640" alt="Terminal recording: file-enforcer check reports the missing CLAUDE.md and exits 1, file-enforcer write creates it, and a second check exits 0.">
</picture>
</a>

Each picture opens the recording in a player where you can pause,
seek and copy the text.
The recordings use a small invented project whose `file-enforcer.config.jsonc` has one `concat` rule
that builds `CLAUDE.md` from a short fixed preamble and `AGENTS.md`,
and each begins by showing both files.

`file-enforcer explain` names the rule that generates or reads a given path:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/file-enforcer/cli/asset/readme/explain-path-rule.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/explain-path-rule-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/explain-path-rule-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/explain-path-rule-still-light.svg">
<img src="asset/readme/explain-path-rule-animated-light.svg" width="1124" height="420" alt="Terminal recording: file-enforcer explain CLAUDE.md names the rule that generates it and explain AGENTS.md names the rule that reads it.">
</picture>
</a>

`file-enforcer watch` keeps the generated files current as their sources change,
and warns when a generated file is edited by hand before it regenerates it:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/file-enforcer/cli/asset/readme/watch-updates-and-warns.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/watch-updates-and-warns-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/watch-updates-and-warns-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/watch-updates-and-warns-still-light.svg">
<img src="asset/readme/watch-updates-and-warns-animated-light.svg" width="1124" height="772" alt="Terminal recording: file-enforcer watch writes the missing CLAUDE.md, regenerates it after AGENTS.md changes, and warns and regenerates after CLAUDE.md is edited by hand.">
</picture>
</a>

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
  `shell-path`,
  `browserslist`,
  `package-licenses` or `directory-path-list`).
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
`--outputs <all|committed|local>` on `check` and `write` limits the command to one side of that split;
`all` is the default and changes nothing.
The option takes exactly one value:
`--outputs committed` and `--outputs=committed` are the same,
a repeated `--outputs`,
an unknown word,
and `--outputs` on `explain`,
`outputs`,
`watch` or the `user` commands are usage errors (exit 2).
To cover both sides,
omit the option.

- The split is derived,
  not declared.
  A drifted path is local when the repository's `.gitignore` files ignore it,
  and committed otherwise.
  The evaluation follows git's rules:
  the deepest `.gitignore` with a matching line decides,
  `!` re-includes,
  and nothing below an ignored directory can be re-included.
  Only `.gitignore` files in the tree count.
  `.git/info/exclude` and the global excludes file are left out on purpose,
  so every clone and CI agree,
  and no git process or `.git` directory is needed (it works on a `git archive` copy).
- Why derived:
  a per-rule field in the config would repeat what `.gitignore` already says,
  could not split a rule whose outputs fall on both sides,
  and would go stale the day an output's ignore line changes.
- Drift outside the selected side is not reported,
  not repaired by `write`,
  and does not change the exit code.
  Rule failures are not drift:
  a failing rule fails the run under every scope.
  The final `result` line gains an `outputs` member (`committed` or `local`) and names the side in its message,
  so a clean scoped line is never read as covering more.
- A tracked file that a `.gitignore` pattern matches counts as local,
  because the index is not read.
  A plain `check` after the local outputs exist still sees it.
- A `.gitignore` line that cannot be compiled fails a scoped run with `gitignore-invalid` (exit 1) naming the file;
  an unscoped run never reads these files.
- `.gitignore` files are read through the engine's view,
  so `write` revalidates them and `watch` watches them,
  and a rule that plans a `.gitignore` is classified by the planned text.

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

## The `shell-path` kind

`shell-path` is built into the engine and writes the two files an interactive shell loads
to place the checkout's tool directories on `PATH`:

- `declaration` is the repo-relative path of the launcher's `repository-declaration.json`.
  Its `pathEntries` are the fixed folders such as `.cache/chromapm-bin`,
  read from that declaration and never copied into the file-enforcer config.
  Its optional `shellPathPrepend` array names entries from `pathEntries` that must stand
  ahead of the inherited `PATH` in agent shells,
  such as the checkout's shadow folders;
  in a person's shell they stand behind the inherited `PATH`.
- `directories` names package bin globs such as `package/*/*/node_modules/.bin`.
- `bashOutput` and `fishOutput` name the repo-relative bash and fish output files,
  and must differ.

Example config (the project's `file-enforcer.config.jsonc` gains the rule after a release that carries the kind):

```jsonc
// file-enforcer.config.jsonc
{
  "kind": "shell-path",
  "id": "shell-path",
  "declaration": "package/environment/launcher/repository-declaration.json",
  "directories": ["package/*/*/node_modules/.bin"],
  "bashOutput": ".cache/path.bash",
  "fishOutput": ".cache/path.fish"
}
```

The rule lists every declaration folder first in declaration order,
then the package bin folders derived from the committed `package.json` manifests
of the package folders matching `directories`,
in the sorted order `directory-path-list` uses.
A package bin folder is listed whether or not pnpm created its `node_modules/.bin`,
so two checkouts of one commit generate the same content.
Every entry is repo-relative and quoted for its shell where it is written;
each file finds the checkout root from its own location when sourced
(bash from `${BASH_SOURCE[0]}`,
fish from `status dirname` and `path resolve`),
so the generated files hold no checkout path.
Bash puts each existing folder on `PATH` once with a `[ -d ]` test and a `case ":$PATH:" in`
guard,
then exports `PATH`;
fish calls `fish_add_path`,
which skips missing folders.
In an agent shell (one carrying `CLAUDECODE`,
`CLAUDE_CODE_ENTRYPOINT`,
`MONOCHROMATIC_PI_SUBAGENT_DRIVER_RUNNING`,
`PI_CODING_AGENT` or `CODEX_THREAD_ID`),
the entries named in `shellPathPrepend` stand ahead of the current `PATH` and appear once,
then the remaining declaration entries,
then the sorted package bin folders;
Bash filters an existing copy from the rest of `PATH` and fish uses `--move --prepend`.
In a person's shell those entries and the remaining declaration entries stand behind the current `PATH`,
in declaration order,
followed by the sorted package bin folders.
No generated line holds a regular expression or calls `jq`,
`sed`,
`grep` or `awk`.
A folder name holding `:` or a line break is refused with `path-entry-unrepresentable` naming it.

A shell loads the generated files by sourcing them:

```bash
# ~/.bashrc
. <checkout>/.cache/path.bash
```

```fish
# ~/.config/fish/config.fish
source <checkout>/.cache/path.fish
```

The generated files are the same in every checkout of a commit,
and sourcing a file again adds no folder twice.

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
and starts it by name with
`systemctl --user --no-ask-password start file-enforcer-watch.service`.
It writes no manager reload.
A manager that has not loaded the unit reads the file this command wrote,
and a manager that already holds a copy keeps it until its next boot or a reload a person runs
(`doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`).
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
and active over `~/Monochromatic`
with that checkout's `.cache/chromapm-bin/file-enforcer`.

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
A manager that started with the unit enabled keeps its copy until the next boot on this account,
which lingers (`Linger=yes`),
or until a reload a person runs;
the install starts the older words again and ends 1 saying the written file waits for that read.
No step of this package asks for a reload
(`doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md`).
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
