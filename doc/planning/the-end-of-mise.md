# The end of Mise

The environment launcher this page proposed was built and then deleted on 2026-12-27.
`chromapm`'s shell hook adds a checkout's folders to `PATH` after `cd`,
and nothing of ours sets other variables in a terminal
([the decision](../decision/chromapm-adds-folders-to-path-after-cd-and-the-environment-launcher-goes.md)).

## Active checkout verification on 2026-12-20T21:53:37-05:00

The owner requested “Eliminate any task-cli or mise still in use;
migrate to what we are supposed to be using.”
The owner also requested “Coordinate with other sessions.”
Codex implemented and checked the migration and queued notices for the other active Codex sessions.
This record cites no owner acceptance of the implementation or independent review.
The proposal and its questions are preserved as planning history.
The [decisions](../decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md)
and the [Pants runbook](../runbook/pants.md) describe the current division of work.

- `13cfca9e2a2` moved the shared CI action to [`pants-setup`](../../.github/actions/pants-setup/action.yml).
  All 28 uses in the workflows and composite actions resolve.
  Comparing the action text with `91a4f6c18bc` after substituting its names preserved the Apple silicon changes.
- The linter tests in `dcb9a97bab9` failed against the retired lock reader.
  After `c06bfbd5e58`,
  `pants --no-pantsd export-codegen //package/linter/monochromatic-lint:test` passed 1,418 tests and skipped 3.
  The package's `lint.rustfmt` check still reported differences in five untouched files.
  A diff from the parent of `13cfca9e2a2` confirmed those files had not changed.
- `9bc33599900` removed the unused Windows downloader from `mvm`.
  The interrupted-download and cache migration tests passed.
  The migration leaves files it no longer recognizes in place.
- `0a262f4bbc8` renamed 27 scripts and updated plugin discovery.
  `65e00bdc140` aligned the binary lists with the committed targets.
  The scan read 278 `BUILD` files and decoded 144 forwarded commands.
  No task invoked either retired runner.
  The `TROUBLESHOOTING.mise-sources.md` input is a historical document.
- The installed host probes needed the guardrail bundle and watcher in the workspace.
  With the Pants launcher for `claude` in the way,
  the workstation watcher logged `HOOK-RUN-ENDED` for the probes before their own deadline.
  With the probes resolving the host on `PATH`,
  both reported the expected refusal and the watcher reported `markerExists: false`.
  The Pi check also failed with the old script name.
  Its offline registry omitted the final pool member and reported `Provider is not configured: vercel-ai-gateway`.
  After `611142d4408` the SDK and CLI checks passed with all providers represented locally.
- The affected package type checks passed.
  The targeted TypeScript runs reported 198 passing cases for CI,
  13 for VM images,
  18 for verification discovery and registration,
  and 246 for task helpers and session checks.
  The container reader passed as root and an ordinary user.
  `ffe7be5d5a7` and `9b332b58230` updated the operating instructions.

The checks did not publish a release or run the hosted jobs.
Paused packages,
recorded fixtures and the encrypted store's legacy identity fallback keep their original paths.

## Original proposal

Status:
unapproved and non-final proposal,
written 2026-12-18T23:05:00-05:00 by the Pi session on branch `docs/plan-the-end-of-mise-after-task-run`.
It changes no code and no configuration.
No other-vendor review has read this page.
Open:
the owner's answers to `Open questions`,
and the implementation and checks of `Order of steps`.

## What this page finishes

The owner decided on 2026-12-16 that Pants takes over the tasks
([the decision](../decision/pants-takes-over-the-tasks-and-agents-use-task-run-until-then.md)).
On 2026-12-17 the owner chose "Migrate now" for the tasks and
"After Pants" for the other jobs of Mise,
and wrote that `chromapm` "shouldn't own env var injection" and "merely configures and declares them".
On 2026-12-18 the owner wrote:
"task-run must be completely removed for Pants migration to be done."
The same day the owner held every old issue until Mise is completely removed:
"Sorry,
changed my mind - the old issues must not be started before mise is completely removed."
The hold covers every issue filed before 2026-12-18T22:51:20-05:00,
not only the review issues:
asked then whether other ready-for-agent issues (for example 1618,
1649 and 1762) may fill free agent places before Mise is removed,
the owner chose "Hold all old issues (Recommended)",
so free places go to the Pants and Mise work.
On 2026-12-19 the coordinating session misread this line's earlier wording ("every old review issue")
and started issues 7022 and 7030,
both filed on 2026-12-17;
both landed before the misreading was found,
and the owner chose to keep both fixes
("Keep both (Recommended)",
2026-12-19,
recorded in `doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`).

The plan for removing `task-run` is [`the-end-of-task-run.md`](the-end-of-task-run.md).
This page lists what Mise still does after that plan's last step,
what replaces each duty,
every place that starts or names Mise,
and the order that removes the rest.
It also states the gate that releases the old-issue hold.

## What stands decided

- Pants 2.33.x owns tasks.
  `task-run` and its `task.ts` mirrors are a stopgap and retire with the migration.
  People keep `mise`,
  its tasks and their commands until the migration reaches them.
- Every other job of Mise moves after Pants.
  No implementation step of this page starts before the last step of
  [`the-end-of-task-run.md`](the-end-of-task-run.md),
  which deletes `package/monorepo-task/cli`.
- `chromapm` declares the variables its tools need in its plan and lock and in a neutral file for whoever reads them.
  It does not inject them into a shell or a child process.
- A variable that differs between two runners is judged in the program first.
  A tool path that only worked because a runner put a folder on `PATH` is fixed in
  the program or its own configuration.
  A program that can read a secret from the SOPS store reads it itself with `@monochromatic-dev/env-local-json-core`;
  passing a credential's name through a runner is an exception with its reason beside it.
- New packages are allowed where an existing package or tool does not fit.
  A new package goes under `package/<category>/<name>` and is placed under Pants from the start.
- Watch tasks become runnable Pants targets with a long timeout and run through `pants run`.
- The generated `BUILD` files are committed.
- The owner's warning choice stands:
  the root configuration lists no `[monorepo].config_roots`.
- The open question "Shall mise be told why it is slow with many packages"
  in [`questions-for-the-owner.md`](../handover/questions-for-the-owner.md)
  still stands and this page does not reopen it.

## What was measured

Measured in this worktree at 2026-12-18T22:58:50-05:00 with tracked files and
the installed `mise 2026.12.11 linux-x64 (2026-12-18)`.

- `rg --files --glob '**/mise.toml'` finds 324 files:
  the root `mise.toml`,
  267 package `mise.toml` files outside `package-paused` and `package-deprecated`,
  51 under `package-paused`,
  two under `package-deprecated`,
  and three under `doc/`.
  This page calls the root file and the 267 package files the active configuration.
- No active `mise.toml` declares `[tools]`.
  The root `mise.toml` has no `[env]` table;
  the root environment is in `.config/mise/conf.d/20-env.toml`.
  `mise which node` answers `node is not a mise bin`.
- The root `mise.toml` sets these `[settings]`:
  `activate_aggressive = true`,
  `env_shell_expand = false`,
  `experimental = true`,
  `task.monorepo_depth = 3`,
  `task.monorepo_respect_gitignore = false`,
  `task.monorepo_exclude_dirs` with `node_modules`,
  `target`,
  `dist`,
  `build`,
  `doc`,
  `package-paused` and `package-deprecated`,
  and `task.disable_spec_from_run_scripts = true`.
  Its `[hooks]` holds only the commented-out `enter = { task = "bootstrap" }`.
  `mise.local.toml` sets only `[settings] jobs = 16`.
- `.config/mise/conf.d/20-env.toml` sets the root environment:
  `_.file = [{ path = ".env.local.json", redact = true }]`,
  `PNPM_CONFIG_STORE_DIR`,
  `_.path` with `.cache/search-shadow-bin`,
  `.cache/pnpm-shadow-bin`,
  `.cache/cargo-shadow-bin`,
  `.cache/chromapm-bin`,
  `.cache/toolchain-bin`,
  `.cache/monochromatic-git-policy-cli-bin` and `node_modules/.bin`,
  `SLINT_ENABLE_EXPERIMENTAL_FEATURES = "internal-types"`,
  `SLINT_EMIT_DEBUG_INFO = "1"`,
  and `FORBIDDEN_STRINGS_RULES` naming the two appendixes at the repository root.
  `.config/mise/conf.d/10-bin.local.toml` is written by the Rust `file-enforcer` from its `mise-path-list` rule.
  `.config/mise/conf.d/30-toolchain-env.local.toml` is written by `chromapm install`
  from the `env` blocks of the tool lock.
- Five package `mise.toml` files carry `[env]`:
  `package/terminal/app` (`SLINT_ENABLE_EXPERIMENTAL_FEATURES`,
  `LIBCLANG_PATH`),
  `package/linter/monochromatic-lint` and `package/linter/monochromatic-lint-closure` (`CARGO_BUILD_JOBS`),
  `package/browser-selector/desktop-app` (`SLINT_ENABLE_EXPERIMENTAL_FEATURES`),
  and `package/music-player/desktop-app` (`SLINT_ENABLE_EXPERIMENTAL_FEATURES`).
  Nine package `mise.toml` files carry `[vars]`:
  `package/browser-selector/desktop-app`,
  `package/ide/app`,
  `package/music-player/android-app`,
  `package/music-player/design`,
  `package/music-player/desktop-app`,
  `package/nested-wayland-session/cli`,
  `package/terminal/app`,
  `package/upstream-fork/deepmerge-ts.fuzz`,
  and the root file.
  No package file declares `[tools]`,
  `[settings]` or `[hooks]`.
- Five package `mise.toml` bodies call `mise watch`:
  `package/done/app`,
  `package/done/variant-postcss`,
  `package/kwin/key-helper`,
  `package/rss/app` and `package/ssg/aquati.cat`.
- Many package task bodies call `mise run` recursively for dependencies and sequences,
  and their error messages print `mise run` or `mise install` as the remedy.
- The root `mise.toml` embeds Node fanout and test-discovery bodies that call
  `mise tasks --all --hidden --json` and `mise run`,
  and its variables read `MISE_CONFIG_ROOT`,
  `MISE_MONOREPO_ROOT`,
  `MISE_TASK_NAME` and `MISE_ORIGINAL_CWD`.
  Its `processor_allowance` variable imports `package/monorepo-task/cli/src/processor-allowance.ts`.
- The tracked Pants `BUILD` files carry the generator's Mise surface:
  228 contain a `MISE_` variable name and 233 contain the word `mise`,
  its forwarded-argument marker,
  or a `mise run` call.
  The generator `package/monorepo-task/pants-build` reads the active `mise.toml` files as its source of truth.
- No tracked workflow invokes Mise.
  Four workflow files name it only in comments or in the generated-file path
  `.config/mise/conf.d/30-toolchain-env.local.toml`:
  `.github/workflows/playwright-image.yml`,
  `.github/workflows/crate-release.yml`,
  `.github/workflows/site-publish.yml` and `.github/workflows/music-player-release.yml`.
  `.github/actions/task-cli-setup/action.yml` names it only in its description.
- Rules,
  skills and root documentation name Mise in `AGENTS.md` and its generated mirror `CLAUDE.md`,
  `.agents/skills/pi-as-subagent/SKILL.md`,
  `.agents/skills/testing-practices/SKILL.md` and `.agents/skills/dum-dum-non-ts/SKILL.md`,
  and the root `README.md`.
- The live tree has Mise callers in scripts and package sources:
  the Pi subagent driver and the Pi plugin refresh,
  the daily update and its two systemd unit sources,
  the Pants `BUILD` generator and its task-body fixtures,
  the rented-machine preparation and gate scripts,
  the guest-driver test commands and their guard,
  the shell-command analyzer's refusal text,
  the rolldown relink remedy,
  the IDE language-toolchain remedies and leftover shim filter,
  the VM builder image and its pin test,
  `package/fs-path/core`'s `MISE_MONOREPO` marker and its callers,
  and `package/env-local-json/core`'s Mise-compatible identity lookup.
- Every active package `README.md` that teaches its own task commands names `mise run`;
  the same is true of the root `README.md` and `.changeset/README.md`.
  A search with
  `rg -l -P '(?<![a-z])mise\\s+(run|exec|watch|tasks|trust|install|which|activate|doctor|config|env|ls|version)\\b'`
  over `.github`,
  `.agents`,
  the root docs and the live `package` tree names every one of them,
  including the files in the sections below.

## What the end of `task-run` already removes

[`the-end-of-task-run.md`](the-end-of-task-run.md) already assigns or removes:

- `task-run` and every `task.ts` file,
  and the package `package/monorepo-task/cli`.
  Its `mise-handover.ts`,
  which ran `mise run` for packages without `task.ts`,
  leaves with it.
- The rules `CM3`,
  `CM5` and `CM7` that send tasks to `task-run` or `mise run`,
  and the generated `CLAUDE.md` mirror.
- The `install-task-run.ts` entry in the root `mise.toml`,
  the node postinstall entry in `chromapm.plan.jsonc`,
  and the `task-run` shim in the CI setup action.
- The `compare:runners` arm in `package/monorepo-task/pants-build`.
- The package task definitions are converted to Pants targets by the generator,
  including the root and package `[env]` values that the generator writes into Pants `extra_env_vars`.
- The `task.ts` readers in `package/linter/monochromatic-lint/mise.toml` and
  `package/music-player/desktop-app/mise.toml`,
  and the `task.ts` descriptions in `package/forbidden-strings/cli/mise.toml`.

It does not remove the active `mise.toml` corpus or any other Mise duty:
the generator still reads those files,
the root settings,
variables,
templates,
tasks and root environment remain,
the `mise` calls in the generated `BUILD` files remain,
and every caller listed under `Every place that starts or names Mise` remains on Mise unless this page moves it.

## Duty by duty, and what replaces each

### Task definitions and the `mise.toml` corpus

Today:
the active `mise.toml` files declare the tasks,
templates,
variables and settings
that the Pants generator reads and compiles into committed `BUILD` files.
The root `mise.toml` also carries repository fanout,
test discovery,
lint,
chromapm,
secrets and changeset tasks,
and root `[settings]` and `[vars]`.
Package `mise.toml` files carry task bodies,
`[env]`,
`[vars]`,
`depends` and `usage` specifications.

Replacement:
Pants owns the tasks,
and the committed `BUILD` files become the task definitions
(for the open question on the source,
see `Open questions`).
The generator `package/monorepo-task/pants-build` stops reading `mise.toml`,
after one final rewrite that:

- replaces `MISE_CONFIG_ROOT`,
  `MISE_MONOREPO_ROOT`,
  `MISE_TASK_NAME` and `MISE_ORIGINAL_CWD` in task environments with neutral values derived by the target
  or by the program reading its own configuration;
- replaces the Mise forwarded-argument parser and `// mise appends forwarded
  arguments after this comment` marker in every generated task with Pants `run` arguments or target arguments;
- replaces the root Node bodies that call `mise tasks`,
  `mise run` or `mise watch` with Pants target dependencies,
  Pants target selection,
  or direct Node programs;
- turns the root `mise.toml` tasks into root Pants targets in `//BUILD`;
- moves the root `chromapm:*`,
  `secrets:edit`,
  `secrets:migrate`,
  `deps:update`,
  `catalog:tighten`,
  `page:weight`,
  `npm:package:*`,
  `changeset:*`,
  `prepare:*`,
  `test:*`,
  `lint:*`,
  `format:*`,
  `validate` and `watch:*` entries into root Pants targets;
- retires the root `[settings]` task discovery settings,
  because Pants target discovery replaces them;
- retires the root `[hooks]` comment,
  which activates nothing today;
- keeps `sandbox-deps.json` generation as a small program without the `mise.toml` reader,
  or moves that writer to the surviving package that owns Pants configuration.

A program that reads its own configuration replaces the remaining root variables:
`FORBIDDEN_STRINGS_RULES` is read by the forbidden-strings CLI and the Git wrapper
from the repository's own appendix files;
`PNPM_CONFIG_STORE_DIR` is supplied by the `pnpm-shadow` command from
`pnpm-workspace.yaml`'s `storeDir` with the canonical home path;
`SLINT_ENABLE_EXPERIMENTAL_FEATURES` and `SLINT_EMIT_DEBUG_INFO` stay in the Pants targets that need them,
and reach slint-lsp from the account settings in `~/.config/environment.d`.
The five package `[env]` blocks are already emitted by the generator into Pants `extra_env_vars`,
so their values survive the deletion of their `mise.toml` files.

### Environment, search path, and shell activation

Today:
Mise reads `.config/mise/conf.d/20-env.toml` and the generated `10-bin.local.toml`
and `30-toolchain-env.local.toml` files,
puts the checkout's `.cache/*-bin` folders and package bin folders on `PATH`,
sets the root and package variables,
and can be activated in an interactive shell.
`chromapm` currently writes its declarations as a Mise fragment.

Replacement:
`chromapm` keeps declaring the tool variables,
in a neutral file under `.cache/chromapm.env.json` that it rewrites on every full `install`
(the name `cargo-shadow` already reads for the toolchain record).
`file-enforcer` replaces its `mise-path-list` rule with a neutral directory list
for the same package bin folders,
for example `.cache/package-bin-dirs.json`.
A new package,
proposed as `package/environment/launcher`,
owns the computation
and injection of the repository environment:
it reads `chromapm`'s declaration,
`file-enforcer`'s package-bin list,
and a small repository-owned declaration for the fixed `PATH` entries and root
variables such as the Slint LSP variables.
It offers an explicit command (`exec -- <program> <arguments>` and a shell-output form) and,
if the owner asks for it,
a small fish and bash hook.
`chromapm` does not exec,
export or hook anything itself.
The existing `direnv` program is the main alternative for the hook;
`Open questions` compares it with the new package.

### Secrets in the environment and redaction

Today:
`.config/mise/conf.d/20-env.toml` loads the optional encrypted `.env.local.json` through Mise's SOPS integration,
marks the values for redaction,
and injects them into every Mise child.

Replacement:
`@monochromatic-dev/env-local-json-core` already resolves the identity,
decrypts requested keys,
writes and edits the store,
and never logs or throws a value.
It gains a narrow child command such as
`env-local-json exec --keys <names> -- <program> <arguments>` that builds the child
environment from only the requested keys and redacts them from the child's standard output,
standard error and failure text.
Programs that can read the store themselves use the direct reader instead,
which follows the owner's rule that a program reads its own credentials where it can.
`MISE_*` compatibility names in the reader and the driver's masking are removed with Mise,
except the age identity path while that question is open.

### Repository root discovery

Today:
`package/fs-path/core` exports `MISE_MONOREPO`,
which matches a `mise.toml` with a `[monorepo]` table.
Production callers are `package/doodle-widget/app/src/source-url.ts`,
`package/env-local-json/core/src/discovery-paths.ts`,
`package/fy/cli/src/resolve.ts`,
`package/ssg/aquati.cat/src/lib/git-dates-command.ts`,
`package/ssg/aquati.cat/src/lib/git-dates-github-api.ts`,
`package/test-harness/core-diagnostic/src/format-error.ts`,
`package/test-harness/core-matrix/src/matrix.ts`,
and `package/vm-builder/cli/src/build-and-import.ts`,
`package/vm-builder/cli/src/image-build.ts` and `package/vm-builder/cli/src/sign-and-push.ts`.
Several tests and the oxlint fixture path helper use it too.

Replacement:
each caller selects `GIT_REPOSITORY` for a checkout boundary or `PNPM_WORKSPACE` for a workspace boundary.
`MISE_MONOREPO` and its matcher leave `package/fs-path/core`.
A caller that needs a source archive without `.git` uses the workspace marker or its own configured root;
no Mise-named marker stays.

### Watch tasks

Today:
five package task bodies call `mise watch`.
The root `watch:*` tasks fan out through Mise through the root fanout scripts.

Replacement:
Pants owns watch:
the five bodies become Pants runnable targets with a long timeout,
started with `pants run`;
the root watch targets are emitted in the root `BUILD` by the task-definition step.
`mise watch` disappears with the active `mise.toml` files.

### Shims and trust

Today:
no Mise shim directory exists on this host,
and `mise doctor` reports shim paths that do not exist.
Mise keeps a trust store for new worktrees and refuses task or environment evaluation in an untrusted folder.

Replacement:
no shim mechanism;
the old empty shim path leaves with shell activation.
No trust store is recreated:
the environment launcher reads plain data from the user-owned checkout with an
ownership check that refuses a file writable by others.
`mise trust` instructions leave README and setup docs.

### Callers outside task files

Today:
Mise is started by:

- the Pi subagent driver:
  `package/pi-shared/subagent-driver/src/the-session-path-of-a-start.ts`,
  `required-output-of-a-command.ts`,
  `start-a-batch-in-its-own-unit.ts` and `unit-request-of-a-start.ts` ask `mise exec` for `PATH` and `node`;
  `steps-a-plugin-declares-before-its-bundle.ts` and `index-of-the-built-files-of-the-pi-plugins.ts` ask
  `mise tasks --hidden --json` and run `mise run --raw --quiet`;
  `building-every-pi-plugin-that-owes-a-build.ts` and `building-the-drivers-built-files.ts` name the same route;
  `the-pi-plugins-rebuild-unit-command.ts` and `systemd/pi-plugins-refresh.service` and `.path` comment on it;
  `parse-retry-start-options.ts` prints a `mise exec -- node` remedy;
  `material-of-a-review.ts` skips `mise.toml` and `mise.local.toml`;
  `worktrees-of-a-finished-branch.ts` runs `mise exec -- pnpm install --offline --frozen-lockfile`;
  `secret-values-the-driver-holds.ts` and `secret-value-masking.ts` carry Mise identity and variable names;
  `environment-without-credentials.ts` and the brief templates name Mise variables and commands;
- the daily update and its timer:
  `package/monorepo-task/core-exec/src/daily-update-check-effects.ts`,
  `daily-update-check-command.ts`,
  `daily-update-package-check-discovery.ts`,
  `daily-update-plan-shapes.ts`,
  `daily-update-effects.ts`,
  `daily-update-state.ts`,
  `daily-update-fetch-changed-cargo-locks.ts`,
  `daily-update-first-error.ts`,
  `daily-update-held-tool-words.ts`,
  `daily-update-held-tool-issue.ts`,
  `daily-update-hold-words.ts`,
  `daily-update-timer-install-logic.ts` and its unit tests,
  `systemd/toolchain-daily-update.service`
  (`ExecStart=@MISE@ run chromapm:update:daily`) and `systemd/toolchain-daily-update.timer`;
- the rented-machine and guest-driver paths in `package/git-policy/cli`:
  `bin/native-rented-machine-preparation-downloaded-releases.ts`,
  `bin/native-rented-gate-prepare.ts`,
  `bin/native-rented-gate-script.ts`,
  `bin/native-rented-gate-options.ts`,
  `bin/native-rented-gate-machine-size.ts`,
  `bin/native-rented-branch.ts`,
  `bin/native-rented-gate.ts`,
  `bin/native-rented-machine-command.ts`,
  `bin/native-rented-machine-pins.ts`,
  `bin/native-install.ts`,
  `bin/native-gate-clippy-toolchain.ts`,
  `bin/native-sidecar-lock-check.ts`,
  the `e2e/*-guest.ts` drivers,
  and `e2e/guest-driver-commands-name-mise-exec.unit.test.ts`,
  which requires every printed guest command to carry `mise exec -- node`;
  the tests that read task words out of `mise.toml` are `bin/native-rented-gate-script.unit.test.ts`,
  `bin/native-rented-machine-command.unit.test.ts`,
  `bin/native-rented-machine-sidecar-check.unit.test.ts` and `bin/native-rented-machine.unit.test.ts`;
- the root `package/monorepo-task/pants-build` generator and its emitted targets:
  `src/repository.ts`,
  `src/toml.ts`,
  `src/plan.ts`,
  `src/render.ts`,
  `src/render-target.ts`,
  `src/workdir.ts`,
  `src/sandbox-setup.ts`,
  `src/sandbox.ts` and `src/types.ts` read `mise.toml`,
  emit `MISE_*` variables
  and handle Mise forwarded arguments;
- the IDE:
  `package/ide/app/src/language/toolchain.rs`,
  `state.rs`,
  `search.rs`,
  `locate.rs`,
  `notice_tests.rs` and the `bin/` scripts look for or print `mise run chromapm:install`,
  and `package/ide/app/src/language/toolchain/search.rs` filters leftover Mise shims;
- the VM image and its tests:
  `package/vm-builder/cli/Containerfile` installs Mise 2026.12.10 from a checksummed archive,
  `package/vm-builder/cli/src/containerfile-mise-archive-pin.unit.test.ts` pins that recipe,
  and `package/config/dotfiles/README.md` explains it;
- other package sources and messages that name a Mise command:
  `package/config/rolldown/src/bundle-import-resolution.ts`
  (`mise exec -- pnpm install --offline --frozen-lockfile`),
  its stale-built-copy guards,
  `package/agent-harness-shared/shell-command-analyzer/src/bun-test.ts`,
  the readme-validation tests in `package/agent-harness-shared/text-scan/src/readme-validation.unit.test.ts`
  and `package/agent-harness-shared/usage-projection/src/readme-validation.unit.test.ts`,
  `package/agent-harness-shared/neuralwatt-listing/src/listing-recording-emission.ts`
  and its messages,
  `package/agent-harness-shared/qwen-token-plan-individual-listing/src/` messages,
  `package/pi-plugin/neuralwatt/src/mise.generate-pi-default-limits.ts`,
  `package/pi-plugin/rate-limit-fallback/src/generate-pi-fallback-limits.ts`,
  `package/pi-plugin/refresh-before-load/src/refreshing-the-pi-plugins-before-pi-loads-them.ts`,
  `package/music-player/readme-gallery/src/`,
  `package/music-player/desktop-app/build.rs`,
  `package/terminal/app/bin/` and its task scripts,
  `package/wg/cli-quicker/src/update-policy-notice.ts`,
  `package/wg/cli-quicker-exempt/src/update_entry_points.rs` and its tests,
  `package/mutation-test/cli-cargo-mutants/src/golden-task-source.ts`,
  `package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/`,
  `package/forbidden-strings/cli/bin/port-betterleaks.ts` and its task body,
  `package/ssg/aquati.cat/sweep/read-the-sweep-command-line.ts`,
  `package/dependency-catalog/cli-tighten/src/cargo/run.ts`,
  `package/deps-update/cli/src/index.ts`,
  `package/typeface/aquaticat/src/build-font.ts`,
  `package/repository-move/cli/src/guided-*.data.ts`,
  `package/test-harness/core-diagnostic/src/format-error.ts`,
  `package/test-harness/core-matrix/src/matrix.ts`,
  `package/claude-code-plugin/source/src/handler/bash-output-filter/filter-patterns.ts`
  and `filter-transforms.ts` with their tests and README,
  `package/claude-code-plugin/source/src/handler/guardrail.ts` example,
  and the generated bundle `package/claude-code-plugin/stop-reminder/bundle/node/index.mjs`;
- `package/env-local-json/core`:
  `src/identity.ts`,
  `src/constants.ts`,
  `src/discovery-paths.ts`,
  `src/bin/env-local-json.ts`,
  `src/errors.ts` and `src/fixture.ts` read `MISE_CONFIG_DIR`,
  `MISE_SOPS_AGE_KEY*`,
  `MISE_MONOREPO` and the `~/.config/mise/age.txt` default,
  and its README teaches the same order;
- generated files and tests:
  the tracked `BUILD` files with `MISE_*`,
  the root `BUILD` bodies that call `mise run`,
  `package/monorepo-task/core-exec/src/build-and-test-fixture.ts`,
  `build-and-lint-types-fixture.ts`,
  `daily-update-whole-path-fixture.ts`,
  `daily-update-checks-fixture.ts` and `daily-update-whole-path-programs-fixture.ts`,
  `package/monorepo-task/pants-build/src/generator.unit.test.ts` and `compare.unit.test.ts`,
  `package/ide/app/bin/container-bounds.test.ts`,
  `package/ide/app/bin/task-scratch-root.test.ts`,
  `package/terminal/app/bin/container-clippy-targets.test.ts`,
  `package/music-player/desktop-app/src/task_definition_tests.rs`,
  `package/fs-path/core` marker tests,
  `package/env-local-json/core/src/discovery.unit.test.ts` and `identity.unit.test.ts`,
  and `package/linter/monochromatic-lint/fixtures/music-player-release.yml`.

Replacement:
each caller moves to the new environment launcher for `PATH` and `node`,
to Pants target listing and running for tasks,
to `env-local-json` direct reads or its child launcher for secrets,
and to Pants targets or direct programs for its own work.
The timer unit starts the Pants target or its direct Node entry.
The rented machines install the locked Pants instead of Mise.
Guest drivers use the secret launcher or direct readers,
and their guard test requires the new form instead of `mise exec`.

### The deprecation warning

Today:
the root `mise.toml` has no `[monorepo].config_roots`,
so Mise prints the `monorepo_auto_discovery` warning on task discovery.

Replacement:
nothing.
The warning ends when the active `mise.toml` files and task starts leave,
and no new configuration restores the slower discovery.

### Root marker, hooks, shims and trust

The repository-root marker is replaced per caller by `GIT_REPOSITORY` or `PNPM_WORKSPACE`.
The commented root `enter` hook activates nothing and leaves with `mise.toml`.
No shim is installed on this host,
so the shim path leaves with shell activation.
No trust mechanism is recreated for plain environment data.

## Every place that starts or names Mise

The inventory scope is the live tree:
`.github`,
`.agents`,
the root documentation and configuration,
and `package` excluding `package/**/doc/**` and dated package records.
Historical records,
paused and deprecated packages,
and recorded fixtures are listed separately at the end of this section.

### GitHub workflows and actions

No tracked workflow invokes Mise.
The files that name it only in comments or generated paths are `.github/workflows/playwright-image.yml`,
`.github/workflows/crate-release.yml`,
`.github/workflows/site-publish.yml`,
`.github/workflows/music-player-release.yml`
(which reads `.config/mise/conf.d/30-toolchain-env.local.toml`),
and `.github/actions/task-cli-setup/action.yml`.

### Rules and skills

- `AGENTS.md` and its generated mirror `CLAUDE.md`:
  rule `UPN` names `mise run chromapm:update`,
  `CM7` names `mise run chromapm:install`,
  `SCR` names `mise.<action>.ts`,
  `CM2` names `mise.toml`,
  and `AP1` names a `mise.toml` for a new package.
  Rules `CM3`,
  `CM5` and `CM6` are already changed by [`the-end-of-task-run.md`](the-end-of-task-run.md).
- `.agents/skills/pi-as-subagent/SKILL.md`:
  `mise run`,
  `mise exec -- pi`,
  `mise exec -- printenv PATH`,
  `mise exec -- bash`,
  and `mise run chromapm:install`.
- `.agents/skills/testing-practices/SKILL.md`:
  `mise run buildAndTest`,
  `mise run test`,
  `mise run watch:test`,
  `mise run prepare:playwright`,
  `mise run test:browser`,
  `mise run test:e2e`,
  and `mise.toml` build-task checks.
- `.agents/skills/dum-dum-non-ts/SKILL.md`:
  a `mise.toml` example.

### Root configuration and generated files

- `mise.toml`:
  the task corpus,
  templates,
  variables,
  `[settings]` and the commented `[hooks]`.
- `mise.local.toml`:
  the machine-specific `[settings] jobs = 16`.
- `.config/mise/conf.d/20-env.toml`,
  `10-bin.local.toml` and `30-toolchain-env.local.toml`.
- `file-enforcer.config.jsonc`:
  the `mise-path-list` rule and its comments.
- `monochromatic-lint.config.jsonc`:
  comments naming `mise run lint` and `mise.toml`.
- `chromapm.plan.jsonc`:
  comments about the Mise environment and `mise run`.
- `.gitignore`:
  a comment naming a `mise run` task.
- `.changeset/README.md`:
  `mise run changeset:add` and `changeset:status`.
- `BUILD`:
  228 files with `MISE_*` and 233 with the word `mise`,
  its forwarded-argument marker or a `mise run` call.

### Package configuration and source

- Active `mise.toml` files:
  the root file and 267 package files,
  including the five with `[env]`,
  the nine with `[vars]`,
  and the five with `mise watch`.
- `package/monorepo-task/cli`:
  the CLI,
  `mise-handover.ts`,
  its tests and task file are deleted by [`the-end-of-task-run.md`](the-end-of-task-run.md);
  the `task.ts` mirrors retire there too.
- `package/monorepo-task/core-exec`:
  the daily-update sources,
  fixtures,
  unit tests,
  `mise.toml` and systemd units listed under `Callers outside task files`.
- `package/monorepo-task/pants-build`:
  the generator sources,
  tests,
  README and task file listed under `Callers outside task files`.
- `package/pi-shared/subagent-driver`:
  the driver sources,
  brief templates,
  systemd unit comments,
  README,
  tests and `mise.toml` listed under `Callers outside task files`.
- `package/git-policy/cli`:
  the rented-machine and gate scripts,
  guest e2e drivers,
  tests,
  README,
  SPEC and `mise.toml` listed under `Callers outside task files`.
- `package/vm-builder/cli`:
  `Containerfile`,
  the archive-pin test,
  messages,
  `mise.toml` and README.
- `package/fs-path/core`:
  `src/root-marker.ts`,
  `src/root-discovery.ts`,
  `src/index.ts`,
  tests,
  README,
  `DECISIONS.md` and `CHANGELOG.md` for `MISE_MONOREPO`.
- `package/env-local-json/core`:
  `src/identity.ts`,
  `src/constants.ts`,
  `src/discovery-paths.ts`,
  `src/bin/env-local-json.ts`,
  `src/errors.ts`,
  `src/fixture.ts`,
  tests,
  README and `mise.container-test.ts`.
- The other live source files and tests listed under `Callers outside task files`,
  including the shell-command analyzer,
  rolldown remedies,
  IDE remedies,
  readme validation tests,
  plugin messages,
  guest command guard,
  workflow fixture and task-word readers.
- Package `README.md` files that teach a Mise command:
  every package `README.md` found by the `mise run` search in `What was measured`,
  including `package/monorepo-task/core-exec/README.md`,
  `package/monorepo-task/pants-build/README.md`,
  `package/monorepo-task/cli/README.md` (deleted with the CLI),
  `package/config/dotfiles/README.md`,
  `package/config/dprint/README.md`,
  `package/env-local-json/core/README.md`,
  `package/file-enforcer/core-rust/README.md`,
  `package/git-policy/cli/README.md`,
  `package/git-policy/cli/e2e/README.md`,
  `package/music-player/README.md`,
  `package/music-player/android-app/README.md`,
  `package/music-player/desktop-app/README.md`,
  `package/pi-shared/subagent-driver/README.md`,
  `package/chromapm/cli/README.md`,
  `package/ssg/aquati.cat/README.md`,
  and the root `README.md`.

### Editors, VM and account surfaces

- `.idea/mise.xml`:
  `useMiseInAllCommandLines=true` and its tool window state.
- `.idea/jsonSchemas.xml`:
  the Mise schema and its file mappings.
- `~/.bashrc` line 14 calls `mise activate` on this account.
- The installed user unit `~/.config/systemd/user/toolchain-daily-update.service`
  starts `/usr/bin/mise run chromapm:update:daily`.
- A second user unit outside this repository starts `mise run preview`.
- The owner's Mac keeps its Mise unless the owner answers `Open questions`.

### Historical records, paused packages and recorded fixtures

Historical records keep their original text unless the owner answers otherwise:
`doc/decision`,
`doc/audit`,
`doc/planning`,
`doc/research`,
`doc/troubleshooting`,
`doc/runbook`,
dated handovers and dated package records.
`package-paused` and `package-deprecated` hold their own `mise.toml` files and Mise wording.
The recorded fixtures that quote Mise text are `package/git-policy/cli/src/merge/word_merge_corpus/`,
`package/container-limit/core/src/rust-source-fixtures/words-the-tool-in-a-message-only.rs`,
and the generated bundles under `package/*/bundle/node/` that are rebuilt from their sources.

## Order of steps

Every step ends with a commit of its explicit paths before the next step starts.
No step starts before the last step of [`the-end-of-task-run.md`](the-end-of-task-run.md),
which deletes `package/monorepo-task/cli`,
because the owner chose "After Pants" and defined the Pants migration done only when `task-run` is gone.

A gap found while measuring must close in that earlier plan or in this plan's first repair:
the root `mise.toml` variable `processor_allowance` imports `package/monorepo-task/cli/src/processor-allowance.ts`,
and root `BUILD` tasks embed that path.
Step 29 of [`the-end-of-task-run.md`](the-end-of-task-run.md) deletes that package,
so the module must move to a surviving package,
such as `package/monorepo-task/core-exec`,
and the root `BUILD` must be regenerated before that step lands;
otherwise Pants root test and lint targets fail after `task-run` is gone.

### 1. Move the `MISE_MONOREPO` callers to `GIT_REPOSITORY` or `PNPM_WORKSPACE`

Change the production callers named under `Repository root discovery` to the boundary each one means:
a checkout boundary uses `GIT_REPOSITORY`,
a workspace boundary uses `PNPM_WORKSPACE`,
and a caller that also serves source archives uses its own configured root.
Remove `MISE_MONOREPO` from `package/fs-path/core`,
update its README and tests,
and update `package/env-local-json/core/src/discovery-paths.ts`,
`package/test-harness/core-diagnostic/src/format-error.ts`,
`package/ssg/aquati.cat/sweep/read-the-sweep-command-line.ts` and
`package/oxlint-plugin/test-support/src/fixture-paths.ts`.
This step can run in parallel with steps 2,
3 and 4.

Check:
the unit tests of every changed package pass,
a disposable Git worktree and a nested checkout resolve the intended root,
and `rg --fixed-strings 'MISE_MONOREPO'` over the live scope prints nothing.

### 2. Write neutral environment declarations and build the environment launcher

Change `chromapm` to write its resolved tool variables to `.cache/chromapm.env.json` instead of
`.config/mise/conf.d/30-toolchain-env.local.toml`
and keep its tests and README on the declaration boundary.
Change `file-enforcer`'s `mise-path-list` rule to a neutral `directory-path-list`
rule writing `.cache/package-bin-dirs.json`.
This lands in two parts with a release between them,
because the push checks' `//:check:files`,
the session-start hooks and `file-enforcer-watch.service` run the installed file-enforcer from `chromapm.lock.json`,
and on 2026-12-19 the installed 0.1.4-alpha.7 answered a config naming `directory-path-list` with `config-invalid`,
"unknown kind":
first the code that accepts both kinds lands with the config unchanged,
then file-enforcer is released and the lock updated,
then the config switch lands.
Create `package/environment/launcher` as a new package placed under Pants from the start;
it reads the two declarations and its own repository declaration for the
fixed `.cache` `PATH` entries and root variables,
and exposes an explicit `exec` command and a shell-output form.
Do not add any env injection to `chromapm`.
This step can run in parallel with steps 1,
3 and 4.

Check:
`chromapm` and `file-enforcer` build,
unit tests and lint tasks pass,
`chromapm install` in a disposable fixture writes `.cache/chromapm.env.json` and no file under `.config/mise`,
`file-enforcer write` and `file-enforcer check` write and check `.cache/package-bin-dirs.json`,
the launcher's package build,
unit tests and lint tasks pass,
and a clean checkout without Mise runs `launcher exec -- node --version` and
prints the same `PATH` entries and tool variables as Mise did before.

### 3. Extend `env-local-json-core` with a child launcher and redaction

Add the narrow `exec --keys <names> -- <program> <arguments>` command to `@monochromatic-dev/env-local-json-core`,
building the child environment from only the named keys and redacting those values from standard output,
standard error and failure messages.
Keep the direct reader for programs that can read the store themselves.
Tests use real `sops` and `age` in a disposable encrypted store and cover missing identity,
missing `sops`,
child failure,
signal and status handling,
streaming redaction,
and the absence of a plaintext file.
This step can run in parallel with steps 1,
2 and 4.

Check:
the package build,
unit and container tests and lint tasks pass,
a disposable store and child prove stdout,
stderr and error redaction,
and no test or log prints a value.

### 3b. Move the age identity under `~/.config/monochromatic-dev/`

The owner chose this on 2026-12-19.
`env-local-json-core`'s reader,
the agent driver's mask and the docs read the identity from `~/.config/monochromatic-dev/age.txt`,
fall back to reading `~/.config/mise/age.txt` when the new file is missing,
and a migration step copies the old file to the new path with the same mode,
leaving the old copy in place for rollback.
The `MISE_*` environment fallbacks in `env-local-json` and the driver go.
This step can run in parallel with steps 1,
2 and 4,
and touches `env-local-json-core` beside step 3,
so the later of the two merges the other.

Check:
a disposable home with only the old file,
only the new file,
and both,
decrypts a disposable store in each case;
the migration copies the file with mode `0600` and leaves the old one;
and no test or log prints the identity or a value.

### 4. Move root environment variables into programs that own them

Make the forbidden-strings CLI and the Git wrapper find the repository's two
appendixes without `FORBIDDEN_STRINGS_RULES`,
or through their own committed configuration,
and update their tests and README.
Make `pnpm-shadow` read `storeDir` from `pnpm-workspace.yaml`,
canonicalize the home spelling and supply it to the pnpm it starts,
and update `package/test-harness/core-matrix/src/pnpm-store-mount.ts` and its tests.
Move the root Slint LSP variables into the environment launcher declaration and keep the task-level Slint,
Clang and Cargo variables in Pants targets.
This step can run in parallel with steps 1,
2 and 3;
the Slint part needs step 2's launcher.

Check:
the forbidden-strings CLI and Git wrapper scan a checkout without the variable and find both appendixes,
a symlinked-home fixture runs pnpm with a canonical store path and no broken relative link,
the environment launcher supplies the Slint LSP variables,
and no new code reads `FORBIDDEN_STRINGS_RULES`,
`PNPM_CONFIG_STORE_DIR`,
`SLINT_ENABLE_EXPERIMENTAL_FEATURES` or `SLINT_EMIT_DEBUG_INFO` from the root Mise configuration.

### 5. Convert the Pants task definitions and make `BUILD` the task source

Change `package/monorepo-task/pants-build` and the root `BUILD` in one change:

- replace `MISE_CONFIG_ROOT`,
  `MISE_MONOREPO_ROOT`,
  `MISE_TASK_NAME` and `MISE_ORIGINAL_CWD` in target environments with neutral values
  or values the target's workdir and program derive;
- remove the Mise forwarded-argument marker and parser from every generated body;
- replace each root body that calls `mise tasks`,
  `mise run` or `mise watch` with Pants target dependencies,
  Pants target selection or direct Node programs;
- replace the root `test:unit` discovery that reads package `mise.toml` files with
  Pants target dependencies and a root discovery program that reads no Mise file;
- move `processor_allowance` to a surviving package or inline its behavior;
- regenerate every `BUILD` file and then remove the generator's `mise.toml`
  reader and Mise task planner from `package/monorepo-task/pants-build`,
  keeping only a small `sandbox-deps.json` writer and checker;
- update the generator's tests,
  README and package tasks to the new boundary.

After this step the committed `BUILD` files are the task definitions.
This step waits for the last step of [`the-end-of-task-run.md`](the-end-of-task-run.md)
and for step 4 where a root body reads a root variable.
It can run in parallel with steps 1,
2,
3 and 6 once those dependencies land.

Check:
`pants --no-pantsd list ::` lists every target the generator listed before,
representative package and root `build`,
`test.unit`,
`lint` and `lint.types` tasks pass,
`rg --fixed-strings 'MISE_' BUILD` prints nothing,
`rg -P 'mise( run| tasks| watch)?|mise appends forwarded' BUILD` prints nothing in the live scope,
and `pants --no-pantsd run //package/monorepo-task/pants-build:check.builds`
passes if the sandbox-deps checker keeps the name.

### 6. Switch the Pi subagent driver and plugin refresh off Mise

Change the driver sources named under `Callers outside task files` to ask the
environment launcher for `PATH` and `node`,
read plugin build dependencies from Pants targets and the package manifests,
run plugin build steps through `pants --no-pantsd export-codegen <address>`,
and use `env-local-json` for secrets and masking.
The step first said `pants run`;
on 2026-12-19 step 6's agent found that Pants 2.33.2's `run` goal accepts only `system_binary` targets
and refuses the `adhoc_tool` targets the plugin steps are
(`NoApplicableTargetsException`),
so the steps run through `export-codegen`,
the repository's documented way to run a task target.
Remove `MISE_PROGRAM`,
`mise tasks --hidden --json`,
`mise run --raw --quiet`,
the `mise.toml` exclusions in `material-of-a-review.ts`,
and the `mise exec` and `mise run` remedies in messages,
brief templates and unit comments.
This step depends on steps 2,
3 and 5;
it can run in parallel with steps 7,
8,
9 and 10.

Check:
the subagent-driver package build,
unit tests and lint tasks pass,
a driver start in a disposable fixture finds `PATH` and `node` without Mise,
a plugin refresh builds a fixture plugin through Pants,
the long-lived start tests still pass,
and `rg -P '(?<![a-z])mise (run|exec|tasks|watch|install)' package/pi-shared/subagent-driver/src` prints nothing.

### 7. Switch the daily update and timer off Mise

Change `package/monorepo-task/core-exec` to list Pants targets instead of running `mise tasks ls --all --json`,
to build and run Pants target commands instead of `mise run` and `mise exec`,
to use the environment and secret launchers where a command needs the repository environment or a secret,
and to recognize Pants output in the first-error formatter.
Change `systemd/toolchain-daily-update.service` so `ExecStart` starts the Pants target or its direct Node entry,
and update the timer comments,
`daily-update-state.ts`'s install command,
the hold and issue words,
the unit tests and the README.
The installed unit outside the repository is the owner's to reinstall.
This step depends on steps 2,
3 and 5;
it can run in parallel with steps 6,
8,
9 and 10.
On 2026-12-19 at 10:49 steps 7,
8 and 11 started beside step 5 rather than after it:
step 5 changes how the `BUILD` files are produced,
not the Pants target addresses these steps call,
so each agent calls targets by their addresses on `main`,
merges `main` often and follows any rename step 5 makes.
Step 6 still waits for step 5,
because the driver reads the task definitions step 5 changes.

Check:
the core-exec package build,
unit tests and lint tasks pass,
a disposable timer install renders a unit with no `@MISE@`,
one daily update in a fixture selects Pants targets and runs without Mise,
and `rg -P '(?<![a-z])mise (run|exec|tasks)|MISE_'` over `package/monorepo-task/core-exec/src` and
`package/monorepo-task/core-exec/systemd` prints nothing live.

### 8. Switch rented machines, guest drivers and Git wrapper callers off Mise

Change `package/git-policy/cli`:

- remove the Mise release constants,
  install lines and trust variables from `bin/native-rented-machine-preparation-downloaded-releases.ts`,
  `bin/native-rented-gate-prepare.ts` and `bin/native-rented-gate-script.ts`,
  and install the locked Pants and the environment launcher instead;
- replace every `mise run` in the rented-machine and gate scripts with its Pants target or direct Node program;
- replace the `mise exec -- node` commands printed by the e2e guest drivers with
  the `env-local-json` child launcher or direct SOPS reads,
  and replace `guest-driver-commands-name-mise-exec.unit.test.ts` with the guard for the new command;
- update tests that read task words out of `mise.toml` to read the committed Pants
  targets or the surviving task declarations;
- update `bin/native-install.ts`,
  the sidecar checks,
  README and SPEC.

This step depends on steps 2,
3 and 5;
it can run in parallel with steps 6,
7,
9 and 10.

Check:
the git-policy package build,
unit tests and lint tasks pass,
the guest command guard passes on the new command,
the rented-gate preparation tests pass,
a probe of each rented preparation command compares the command before anything is created,
and the live `package/git-policy/cli/bin` and `e2e` files name no Mise command.

### 9. Switch the remaining scripts and programs that print or run Mise

Change the other live sources listed under `Callers outside task files`:
the rolldown relink remedy and stale-built-copy guards,
the shell-command analyzer refusal,
the readme-validation tests,
the plugin message strings and remedies,
the IDE remedies and the leftover Mise shim filter,
the music-player and terminal messages,
the `wg` task parser and tests,
the mutation-test golden task source,
the fix-packages repair words,
the forbidden-strings task body,
the sweep and dependency-catalog messages,
the `repository-move` stage text,
and the bash-output-filter Mise noise transforms and their tests.
Each package can land its own commit and checks in parallel.

Check:
each changed package builds,
passes its unit tests and lint tasks,
its tests assert the new command or program,
and a search over the changed package's live source finds no Mise command.

### 10. Switch documentation, rules, skills and editor configuration

Update `AGENTS.md` rules `UPN`,
`CM7`,
`SCR`,
`CM2` and `AP1`,
regenerate `CLAUDE.md` with `file-enforcer write`,
and update the three skills that name Mise.
Update the root `README.md`,
every package `README.md` that teaches a Mise command,
the `.changeset/README.md`,
the package docs named in the inventory,
and the comments in `chromapm.plan.jsonc`,
`file-enforcer.config.jsonc`,
`monochromatic-lint.config.jsonc` and `.gitignore`.
Change `.github/workflows/music-player-release.yml` away from `.config/mise/conf.d/30-toolchain-env.local.toml`,
and update the workflow comments in `playwright-image.yml`,
`crate-release.yml` and `site-publish.yml`
and the description in `.github/actions/task-cli-setup/action.yml`.
Delete `.idea/mise.xml` and remove the Mise schema mappings from `.idea/jsonSchemas.xml`.
This step depends on steps 4,
5 and the command names settled in steps 6 to 9;
it can run in parallel across those packages.

Check:
`rg -P '(?<![a-z])mise (run|exec|watch|tasks|trust|install|which|activate)'`
over the live scope prints only historical records and recorded fixtures,
`file-enforcer check` exits 0,
the Pants tasks for agent rules and skills lint pass,
`pandoc --from=commonmark --to=html --output=/dev/null` exits 0 on each changed Markdown file,
and `monochromatic-lint` reports no finding on the changed Markdown files.

### 11. Remove the VM image's Mise installation and other install surfaces

Remove the Mise archive arguments and installation lines from `package/vm-builder/cli/Containerfile`,
replace its pin test with the check for the image's new task and environment tools
if any,
and update `package/config/dotfiles/README.md` and the VM builder README.
If the VM image still needs a task runner for people,
install the locked Pants release there from a named archive and checksum;
do not install Mise.
This step depends on steps 2 and 5;
it can run in parallel with steps 6 to 10.

Check:
the vm-builder package build,
unit tests and lint tasks pass,
`Containerfile` names no Mise archive,
binary or command,
and a container build or a disposable build test of the image layers that install the runner passes.

### 12. Delete the active Mise configuration and generated fragments

Delete the root `mise.toml`,
the 267 active package `mise.toml` files,
and `.config/mise`,
including `20-env.toml`,
`10-bin.local.toml` and `30-toolchain-env.local.toml`.
Delete the `mise-path-list` rule kind and its output from `package/file-enforcer/core-rust`,
`package/file-enforcer/cli` and `file-enforcer.config.jsonc`.
Delete `chromapm`'s writing of the old fragment while keeping its neutral `.cache/chromapm.env.json` declaration.
Remove the remaining `MISE_*` fallbacks from `env-local-json`,
the driver masking
and the root marker tests,
subject to the age identity answer.
Remove `mise.local.toml` from this checkout and write the deletion into the workstation cleanup step.
This step waits for steps 2 to 11,
because a caller or a program still reading a Mise file would break first.

Check:
`rg --files --glob '**/mise.toml'` prints only files left by the owner's answer on
paused and deprecated packages and historical records,
a search of the live scope finds no `mise.toml`,
`.config/mise`,
`mise run`,
`mise exec`,
`mise watch`,
`mise tasks`,
`mise install` or `MISE_`,
`pants --no-pantsd list ::` succeeds,
representative Pants build,
test and lint targets pass,
`file-enforcer check` exits 0,
`chromapm lock:check` or its Pants target exits 0,
and a clean checkout without Mise runs the representative tasks.

### 13. Remove Mise from the workstation and release the old-issue hold

This is account work,
not a repository commit:
remove the Mise binary and its state and trust folders,
remove any `mise.local.toml` left in existing checkouts
(ignored,
so `git status` does not show it;
the copy in this worktree went in step 12),
remove the `mise activate` line from `~/.bashrc`,
reinstall the daily-update unit and the Pi plugin refresh unit from their updated templates,
and change or remove the user unit outside this repository that runs `mise run preview`.
The owner's Mac is handled by the Mac answer in `Open questions`.

Check:
`command -v mise` prints nothing in a fresh shell,
`~/.bashrc` has no `mise activate`,
a fresh checkout in a disposable folder runs Pants build,
test and lint,
`node` starts from the checkout's `PATH`,
the secret launcher reads a disposable store,
the IDE's tool paths resolve without Mise,
and a broad search finds no active Mise invocation or configuration outside historical records and recorded fixtures.

## When the old issues may start

The old issues stay held until the gate in step 13 passes:
no active Mise configuration or invocation remains in the repository,
the live-tree search is clean,
the clean-checkout exercise passes without Mise,
and this workstation has no Mise binary,
activation or installed unit that starts it.
The owner keeps Mise on the Mac for now and chose "Wait for the Mac too" on 2026-12-19,
so the hold also stays until Mise is gone from the Mac.
The coordinating session moves the Mac off Mise itself over `ssh m1`
as soon as a chromapm release with macOS arm64 rows is out
(the owner's "You do it over ssh (Recommended)" of 2026-12-19,
quoted in the decision record):
it installs that chromapm and the locked tools into the Mac's checkout,
which it made on the Mac's data volume at the owner's word
("Feel free to make mac have the checkout."),
checks that node,
pnpm and pants start from `.cache/chromapm-bin`,
moves Claude Code,
which the Mac's Mise also provides,
to Homebrew's stable `claude-code` cask
(the owner's "Homebrew claude-code (stable)" of 2026-12-19),
then removes the Mise activation from the Mac's shell startup file and uninstalls Mise and its folders,
keeping a copy of everything it removes.

The gate has one more condition,
the owner's of 2026-12-19 at about 16:16:
every open task and initiative outside the held issues is handled first,
because "splitting your attention is bad for everyone"
(quoted in the decision record).
The held issues start only when that work is finished,
handed to its own record,
or waiting on the owner alone.

## Open questions

The owner answered every question here on 2026-12-19:
[the record](../decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md)
quotes each chosen option.
In short:
the new launcher package,
an explicit command with no shell hook,
`env-local-json exec`,
the age identity moved under `~/.config/monochromatic-dev/` with a fallback read of the old path and the old copy kept,
the `BUILD` files as the task source,
Mise kept on the Mac for now,
and the old issues held until the Mac is clear too;
the last two questions were settled by the owner's answers of 2026-12-18.
The options stay below as written when they were asked.

### Which program injects the repository environment

1.  New `package/environment/launcher` with an explicit command and optional shell hook (Recommended).
    It reads `chromapm`'s neutral declaration,
    `file-enforcer`'s package-bin list and a repository declaration,
    and offers `exec` plus a fish and bash hook if wanted.
    Pros:
    one owner computes the environment,
    plain data needs no trust list,
    the same command serves shells,
    the driver,
    the IDE and units,
    `chromapm` keeps declaring only.
    Cons:
    a new package to write,
    and a hook per shell for automatic activation.
2.  `direnv` driving the launcher or a generated `.envrc`.
    Pros:
    an existing shell hook for bash and fish,
    familiar to people who use it.
    Cons:
    `.envrc` is shell code and `direnv allow` repeats a trust list,
    a static generated `.envrc` adds file-enforcer watch lag,
    and a launcher is still needed for the driver and units.
3.  Static shell files from `file-enforcer` with a shell hook.
    Pros:
    uses the existing generator and watch,
    no new command.
    Cons:
    generation is split between `chromapm` and `file-enforcer`,
    watch updates lag under disk load,
    and the driver and units still need a command.
4.  Keep Mise's environment until later.
    Pros:
    no new code now.
    Cons:
    keeps Mise in every shell,
    driver start and task start,
    and contradicts the removal endpoint.

Ranking:
1 > 2 > 3 > 4,
because the launcher keeps one owner for the computed environment while leaving the injection out of `chromapm`;
`direnv` gives a hook but still needs the launcher and adds its own trust state;
static files split the declaration and lag;
keeping Mise keeps the coupling the owner is removing.

### Whether shell directory-entry activation stays

1.  Explicit command only,
    no directory hook (Recommended).
    `cd` changes nothing;
    tools run through the launcher or named shell functions.
    Pros:
    no hidden state,
    the same in fish,
    bash and a Mac shell,
    no stale variables.
    Cons:
    plain tool names do not pick the checkout's toolchain.
2.  Repository-owned hook in fish and bash.
    A shell hook calls the launcher on directory change and unsets values on leave.
    Pros:
    automatic environment like an activated Mise shell.
    Cons:
    per-shell code,
    prompt latency,
    and stale-value handling.
3.  Static machine `PATH` only.
    Pros:
    simplest change.
    Cons:
    leaves the checkout shadows,
    tool variables and package variables missing.

Ranking:
1 > 2 > 3,
because explicit commands remove hidden state and work across all shells;
a hook is convenient but adds prompt and stale-state risk;
a static `PATH` leaves most of the environment unresolved.

### How secrets reach children and output

1.  Extend `env-local-json-core` with a child launcher and redaction (Recommended).
    Programs that can read the store themselves do so directly;
    external tools that need variables go through `env-local-json exec --keys`.
    Pros:
    one package keeps decryption,
    identity and redaction together,
    direct readers stay,
    and values never enter the parent environment.
    Cons:
    streaming redaction and child status handling need tests,
    and every caller names its keys.
2.  Each consumer reads its own keys and builds its own child environment.
    Pros:
    no central launcher,
    uses the existing reader.
    Cons:
    redaction is repeated or lost,
    and many callers change.
3.  Keep Mise only as a secret wrapper.
    Pros:
    no new code.
    Cons:
    keeps Mise installed and started,
    and contradicts removal.

Ranking:
1 > 2 > 3,
because one audit point preserves the existing no-value-leak contract;
per-consumer reads keep secrets local but spread redaction;
a Mise wrapper defeats the removal.

### Where the age identity lives

1.  Keep `~/.config/mise/age.txt` through Mise removal (Recommended).
    The direct reader,
    the driver mask and the docs already resolve it.
    Pros:
    no migration and no risk to the encrypted store.
    Cons:
    the path keeps the word `mise`.
2.  Move it under `~/.config/monochromatic-dev/` with a fallback and migration.
    Pros:
    removes the Mise name from the path.
    Cons:
    updates the reader,
    driver,
    tests and docs,
    and a failed move makes the store unreadable.
    The old copy must be kept for rollback.

Ranking:
1 > 2,
because the path is a name only until the owner wants it changed,
and keeping it costs no risk to the store.
This plan also removes the `MISE_*` environment fallbacks in `env-local-json`
and the driver once Mise is gone;
say if you want them kept.

### What replaces `mise.toml` as the task source

1.  Committed Pants `BUILD` files are the task definitions (Recommended).
    The generator retires after one final rewrite;
    only the small `sandbox-deps.json` writer remains if Pants still needs it.
    Pros:
    one source,
    Pants-native edits,
    no Mise-named compiler.
    Cons:
    task edits are Starlark edits,
    and the generator's convenience checks are gone.
2.  A new neutral task manifest compiled into `BUILD` files.
    For example a JSON or TOML task file per package and a generator.
    Pros:
    keeps generated files and a central checker.
    Cons:
    adds a second task format to keep in step with Pants,
    and the generator already exists only because of Mise.
3.  Keep the generator reading a renamed Mise-like TOML file.
    Pros:
    smallest rewrite of the generator.
    Cons:
    keeps a private task compiler and a format that is not Pants' own.

Ranking:
1 > 2 > 3,
because Pants' own committed targets are the decided owner's native form;
a neutral manifest adds a layer that must describe what Pants already describes;
a renamed TOML keeps a private compiler for no requirement.

### What happens to the owner's Mac

1.  Keep Mise on the Mac until `chromapm` records macOS tool rows (Recommended).
    Remove Mise on the Linux workstation first;
    the Mac keeps working tool provisioning.
    Pros:
    no Mac breakage and no new provisioning parity work here.
    Cons:
    the Mac still sees Mise until `chromapm` supports it.
2.  Wait for `chromapm` macOS rows and include the Mac in the switch.
    Pros:
    one removal for both machines.
    Cons:
    blocks everything on macOS provisioning parity.
3.  Give the Mac its own separate environment and tool setup.
    Pros:
    removes Mise there sooner.
    Cons:
    adds a second provisioning path to maintain.

Ranking:
1 > 2 > 3,
because the Linux removal has no Mac dependency and the Mac's `chromapm` rows remain unverified;
waiting makes the whole removal wait on another project;
a second path costs more than it saves.
Say whether a Mac copy still holding Mise delays the old-issue hold;
by default this plan says yes until the owner answers.

### Paused packages, historical records and fixtures

1.  Keep their wording as history and check only the live scope (Recommended).
    `package-paused`,
    `package-deprecated`,
    `doc/**`,
    dated package records,
    the merge word corpus and recorded fixtures keep their text.
    Pros:
    no rewrite of historical evidence or recorded captures,
    and the live check names its scope.
    Cons:
    the repository still contains the string `mise` in historical files.
2.  Remove or rename every remaining `mise` mention and paused `mise.toml` file.
    Pros:
    a repository-wide string search is empty.
    Cons:
    rewrites historical records and recorded fixtures,
    and turns them into worse evidence.

Ranking:
1 > 2,
because the removal is about active configuration and programs,
not editing history;
choose 2 only if "completely removed" is meant as a repository-wide string ban.

### What proves a task after `mise.toml` is gone

1.  Reuse the owner's 2026-12-18 probe and masked-field rules for any moved task
    (the rules in [`the-end-of-task-run.md`](the-end-of-task-run.md) and the Pants decision),
    plus direct Pants runs of representative packages (Recommended).
    Pros:
    no second comparison runner and the owner already accepted these checks.
    Cons:
    a live provider task is still proven only by a probe before any resource is created.
2.  Run one live call per backend after removal.
    Pros:
    proves the external service end to end.
    Cons:
    creates resources and spends money or credentials,
    which the owner did not choose for the earlier migration.

Ranking:
1 > 2,
because the accepted probe rules already settle the comparison and a live call is
costly and unnecessary for the removal gate.

## What this page does not decide

- It does not change any code,
  task,
  workflow,
  package or configuration.
- It does not reopen the Pants task decision or the later meow hop.
- It does not decide the open questions in `Open questions`;
  those need the owner's answers.
- It does not remove the installed user units outside this repository;
  step 13 names that account work for the owner.
- It does not rewrite history or the paused and deprecated packages unless the owner chooses that option.
