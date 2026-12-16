# Plan: eliminate generic package categories

Note 2026-12-15T18:20:44-05:00:
the plan landed in two commits on 2026-10-29:
`113633b259` moved the `cli` packages and `592d78b143` moved the remaining categories.
`package/` holds none of the eleven categories today.
The Status section and the Next action section record the state before those commits.

Status:
grilling in progress (started 2026-10-29),
executing per category as each category's mapping settles.

## Request

The user asked to eliminate these first-level categories under `package/`:
`cli`,
`module`,
`shim`,
`stub`,
`build-tool`,
`dev-script`,
`desktop-app`,
`desktop-daemon`,
`rust-module`,
`webapp-productivity`,
`git`.
Reason given:
the words are too generic,
and products should be owned by a product category.

This supersedes the "keep broad utility buckets broad" decision
(Rule 4 and the `module`,
`dev-script`,
`shim`,
`stub` entries) in [the package category rebalance plan](package-category-rebalance.md).
That plan's other rules still apply:
category means ownership boundary,
exactly `package/<category>/<project>`,
adapter to core to neutral utility dependency direction.

## Decisions

### Scope

Only the eleven listed categories for now.
`config`,
`mcp`,
`test-fixture`,
`linter`,
`runtime-error`,
and `learning` were offered;
the user will handle them later.
Consequence:
a product cluster created here may start without its members from those categories
(for example `mvm` gets `cli` now while `mcp/mvm` stays until the later wave).

### Product versus host

When pieces of one product live in several categories and share code,
they belong to one product category.
Pieces that only share a name stay where they are.
The user cited `music-player` as the prime example of the target shape.
Host categories outside the eleven are out of scope for this wave.

### Shared libraries

A library moves into the product that is its main consumer.
With no main consumer,
it joins a domain family category (for example `async`,
`test`).
It becomes its own category only when no family fits.

### Project names

The second segment is an artifact role:
`core` (library),
`cli`,
`mcp`,
`app`,
`daemon`,
`plugin-*`,
`fixture-*`,
`variant-*`.
A language suffix (`core-ts`,
`core-rust`) appears only when two implementations coexist.
Never repeat the product name (`package/done/done`).
npm names follow the path per `AGENTS.md` rule SGD;
Rust crate names stay unchanged,
as in [the singular dir name plan](singular-dir-name-invariant.md).

### Execution

The user overrode the grilling default of acting only after every branch settles:
each category executes as soon as its own mapping is settled.

## Peer holds

Recorded 2026-10-29 from peer session replies.
Do not move these until the named session reports them idle.

- `monochromatic-ec` (IDE and compositor work):
  `package/desktop-app/ide` and `package/cli/nested-wayland-session`;
  release workflows (`ide-release.yml`,
   compositor tags) and its scratch branches assume current paths.
  It also edits `package/desktop-app/terminal/task.ts`.
- `monochromatic-fb` (issue #1800,
   Rust dependency catalog):
  `package/dev-script/file-enforcer` (uncommitted),
  `package/module/rust-catalog`,
  `package/dev-script/catalog-tighten`,
   a new `package/dev-script/` package,
   root `file-enforcer.config.ts`,
   `mise.no-env.toml`,
  and every first-party `Cargo.toml`
  (24 manifests across `cli`,
   `desktop-app`,
   `git-policy`,
   `linter`,
   `music-player`,
   `rust-module`,
   `codex-plugin`).
  Its sync derives internal path-dependency versions from relative paths,
  so moving any Rust package during that work breaks it.
- Translation-repair session:
  wait until its two branches (`83a854a2ab` cooldown,
   `a7bab35fac` round 8) land.
  It imports `module-async-time`,
   `module-caught-value`,
   `module-llm-type`,
   `module-logger`,
   `module-or-throw`,
   `module-test`,
   and `git-executable` by name;
  its docs cite `package/module/logger` by path.
  It also loads `package/shim/katex` as `katex` through the
  `'micromark-extension-math>katex': 'link:package/shim/katex'` override in `pnpm-workspace.yaml`,
  so that shim is held too and its `link:` path must move in the same commit.
  The peer will annotate its historical ledger mentions of the shim path after the move.
  One gate takes about 20 to 25 minutes.
  Released 2026-10-29:
   both branches landed (`b95d7cf83d`,
   `c6185d4086`);
  only the katex override rule still applies.

Uncommitted main-worktree changes owned by none of these peers:
`toolchain.lock.json`,
`mpm.managers.toml`,
`mpm.packages.toml`,
`.projenrc.ts`,
`package/dev-script/file-enforcer/src/toolchain/plan.artifacts.ts`,
`package/dev-script/file-enforcer/src/toolchain/plan.tools.ts`.
Leave them alone.

## Measured facts

Measured 2026-10-29 at `5b9ef0444f`;
full report and raw data in `~/temp/agent/package-category-elimination/blast-radius.md`.

- None of the rebalance plan's cluster moves (`mvm`,
   `oxlint`,
   `done`,
   `music-player/native-core`) has landed;
  `package/mcp/mvm` still imports `cli-mvm` internals.
- Every existing npm name already equals `@monochromatic-dev/<category>-<project>`.
- `package/cli/markdown-lint`,
   `package/rust-module/rust-linter-core`,
   and `package/rust-module/rust-linter-pattern` are untracked build debris,
   not packages.
- Published on npmjs:
   `module-logger` (0.4.5) and `module-fs-path` (git tags 0.1.0 to 0.2.1).
  Renaming them creates new npm packages;
  trusted publishing needs a manual first publish per name (`doc/decision/npm-publishing.md`).
  No `cli` package is published to npm.
- The private pnpr registry (`package/config/pnpr/config.yaml`,
   generated by `file-enforcer.config.ts`) lists 71 names from these categories;
  external repo `Aquaticat/labwc-config` depends on `module-or-throw`.
- `mise.toml`,
   `mise.no-env.toml`,
   and `.github/workflows/npm-publish.yml` hardcode `module-$NPM_MODULE` and `//package/module/$NPM_MODULE`.
- Rust crates without `publish = false`:
   `cli/forbidden-strings`,
   `cli/nested-wayland-session`,
   `cli/wg-quicker-exempt`,
   `rust-module/forbidden-regex`,
   `rust-module/jsonc-edit`;
  crate names stay,
   but `cargo-publish.yml` and `ide-release.yml` path filters change.
- External reference outside the repo:
  `~/.config/systemd/user/claude-cpu-watch.service` is a symlink into
  `package/dev-script/claude-cpu-cap/systemd/` and hardcodes that path.
- Hand-edit hotspots beyond `rg` of `package/<category>/`:
   `pnpm-workspace.yaml` `link:package/shim/*` overrides,
   `.pnpmfile.mjs` stub names,
   root `package.json`,
   `.changeset/config.json` ignores,
   `file-enforcer.config.ts` (including `CARGO_PROFILE_BY_DIR`),
   `Dockerfile`,
   `.gitignore`,
   `.cargo/config.toml`,
   `monochromatic-lint.config.jsonc`,
   12 `.github` files,
   `.depot/workflows/weekly-native.yml`,
   and joined path segments such as `'package', 'dev-script'` in 9 files.
- `package-paused/` reuses `desktop-daemon`,
   `dev-script`,
   and `module` names (4 packages);
  per precedent the frozen tree is not re-laid out,
   only stale references swept.

## Naming rules adopted during the `cli` round

- npm names rename in lockstep with paths (`AGENTS.md` rule SGD);
  this supersedes Rule 6 of the rebalance plan for this wave.
  No `cli` package is published on npmjs,
   and the pnpr list is generated,
   so `cli` has no compatibility cost.
- When one product holds two projects with the same role,
  the qualifier follows the role:
   `cli-allowedips`,
   `core-allowedips`,
   `cli-unused-export`
  (same order as `plugin-*`,
   `fixture-*`,
   `variant-*`).
- Sidecars keep sidecar form beside their subject:
   `mutation-test/cli.fixture`,
   `forbidden-strings/cli.fuzz`.
- Bin names and Rust crate names stay unchanged.
- The user does not own the WireGuard brand,
  so no category is named `wireguard`;
  `wg` is acceptable because WireGuard did not register it.

## Per-category mapping

Research reports:
`~/temp/agent/package-category-elimination/` (`apps-and-tools.md`,
`modules.md`,
`blast-radius.md`).

### `cli` (settled 2026-10-29)

- `cli/android-exempt-unused` to `android-exempt-unused/cli`.
- `cli/forbidden-strings` to `forbidden-strings/cli`;
  `cli/forbidden-strings.fuzz` to `forbidden-strings/cli.fuzz`.
  The regex engine joins the same product:
  `rust-module/forbidden-regex` to `forbidden-strings/core`,
  with `.bench` and `.fuzz` to `core.bench` and `core.fuzz`.
  This reverses Phase 7 of the rebalance plan,
  which assumed `cli` stayed.
- `cli/fy` to `fy/cli` (zero consumers;
   the user chose to move rather than pause it).
- `cli/git-clone-size` to `git-clone-size/cli`.
- `cli/markdown-lint`:
   untracked build debris (source deleted in `5bc05682ec`);
  list with `git clean --dry-run -d -X`,
   then remove.
- `cli/mutation-test` to `mutation-test/cli`;
  `cli/mutation-test.fixture` to `mutation-test/cli.fixture`.
- `cli/unused-export` to `mutation-test/cli-unused-export`,
  because it imports `mutation-test` engine internals (shared code).
- `cli/mvm` to `mvm/cli` now;
  the `mvm/core` extraction becomes a later separate task,
  deviating from the rebalance plan's core-first order by user decision.
  `mcp/mvm` stays in `mcp` this wave and switches its import to the new name.
- `cli/nested-wayland-session` to `nested-wayland-session/cli`,
  after `monochromatic-ec` releases it.
- `cli/open-code-review-issue` to `open-code-review-issue/cli`.
- `cli/rgffplay` to `rgffplay/cli` (zero consumers;
   moved by user choice).
- `cli/terminal-exec` to `terminal-exec/cli`.
- `cli/vmsync` to `vmsync/cli`:
  its e2e drives `mvm` but it imports no `mvm` code.
- `wg` family (the shared library has no single owner):
  `module/wg-allowedips` to `wg/core-allowedips`,
  `cli/wg-allowedips` to `wg/cli-allowedips`,
  `cli/wg-quicker` to `wg/cli-quicker`,
  `cli/wg-quicker-exempt` to `wg/cli-quicker-exempt`.

### `shim` and `stub` (settled 2026-10-29)

All seven are owned by one mechanism (workspace dependency overrides),
so they form one family:
`shim/<name>` to `pnpm-override/shim-<name>`
(`katex`,
`node-domexception`,
`proper-lockfile`,
`readable-stream`,
`ungap-structured-clone`) and `stub/<name>` to `pnpm-override/stub-<name>` (`silent`,
`throwing`).
The `link:` overrides in `pnpm-workspace.yaml` and the names in `.pnpmfile.mjs`,
`.pnpmfile.policies.json`,
and `.changeset/config.json` move in the same commit.
After the move,
tell the translation-repair session so it can annotate its katex ledger lines.

Published names (`shim-node-domexception`,
`shim-ungap-structured-clone`,
`stub-silent`,
`stub-throwing`) rename with their paths.
The user first said the task is only to move,
then confirmed (2026-10-29) that deprecating the old names on npm is fine.
So:
after the user's manual first publish of each new name
(trusted publishing needs it,
`doc/decision/npm-publishing.md`),
the old names get `npm deprecate` pointing to the new ones;
the user runs the npm-authenticated steps.
Nothing is paused.

### `webapp-productivity`,
`desktop-daemon`,
`build-tool` (settled 2026-10-29)

- `webapp-productivity/done` to `done/app`;
  `webapp-productivity/done-postcss` to `done/variant-postcss`.
- `webapp-productivity/doodle-widget` to `doodle-widget/app`.
- `webapp-productivity/rss` to `rss/app`
  (`module/async-iter` and `module/memoize` may join `rss` in the `module` round).
- `webapp-productivity/syllable-break-demo` to `syllable-break-demo/app`.
- `webapp-productivity/wc` to `wc/app`
  (the user's Polypane state keeps the old live path;
   nothing breaks).
- `desktop-daemon/hall-monitor` to `hall-monitor/daemon`.
- `build-tool/css` to `css/cli`
  (`module/css-edit` and `test-fixture/css-*` may join `css` later).

### `git` (settled 2026-10-29)

`git/executable` to `git-executable/core`:
nothing in `git-policy` imports it,
and finding the real git binary is useful to any repo tool.

### `module` and `rust-module` (settled 2026-10-29)

Rules the user set in this round:

- No limit on top-level categories;
  generic family names (for example `diagnostics`) are rejected.
- Place a library by its potential consumers,
  not by today's sole consumer.
- A category groups libraries only when one is built on another,
  or when parts exist only for one product;
  otherwise each library is its own product.
  Being used by many (as `logger`,
   `or-throw`,
   `caught-value` are) does not group anything.
- Leaves:
   an all-library family uses the library name;
   a category mixing roles uses role prefixes;
   a single-library product uses `core`.

Mapping (sidecars follow their subject,
for example `logger.fuzz` to `logger/core.fuzz`):

- Own products with leaf `core`:
   `logger`,
   `or-throw`,
   `throws`,
   `array-at`,
   `caught-value`,
   `async-time`,
   `async-iter`,
   `const`,
   `numeric-format`,
   `pipe`,
   `function-arity`,
   `fs-path`,
   `fs-id`,
   `toml-edit`,
   `zip-writer`,
   `hyperscript`,
   `dom`,
   `observable`,
   `i18n-compose`,
   `env-local-json`.
- `jsonc-edit/core-ts` (from `module/jsonc-edit`,
   with `.bench`,
   `.conformance`,
   `.fuzz`) and `jsonc-edit/core-rust` (from `rust-module/jsonc-edit`,
   with `.fuzz`;
   crate name unchanged).
- `kv-store/core` and `kv-store/memoize` (memoize is built on kv-store).
  Changed 2026-10-29 from `cache/kv-store` and `cache/memoize`:
   `.gitignore` line 67 (`cache/`) ignores every directory named `cache`,
   and `doc/decision/gitignore-negations.md` fixes such collisions at the source,
   so the user chose the `kv-store` family over a `!` re-include.
- `llm/llm-type`,
   `llm/token-count`,
   `llm/image-diff`.
- `css/core-edit` (from `module/css-edit`,
   with its three sidecars),
  beside `css/cli`.
- `test-harness/core` (from `module/test`),
   `core-diagnostic`,
   `core-expect`,
   `core-sandbox`,
   `core-matrix`.
- `upstream-fork/<name>` with `<name>.fuzz` for the eight `*-fork` packages;
  `module/deepmerge-ts.fuzz` to `upstream-fork/deepmerge-ts.fuzz`.
  `<name>` drops the `-fork` suffix (`module/p-limit-fork` to `upstream-fork/p-limit`;
   user decision 2026-10-29,
   since the category already says it).
- The commit guard's final-newline autofix must honor git's `text` attribute
  (user decision 2026-10-29):
   fuzz seeds marked `-text` keep their bytes wherever the package moves,
   instead of relying on the policy's hardcoded path list.
  Rejected by the user:
   committing past the policy with `--no-enforce-final-newline`,
   and `.gitignore` negations.
  The `module` batch waits for guard 0.2.12 with that change;
  `jsonc-edit/core-rust.fuzz` gains the same `.gitattributes` as `forbidden-strings/cli.fuzz`.
- `module/wg-allowedips` moves with the `cli` batch (`wg/core-allowedips`).
- `rust-module/forbidden-regex` moves with the `cli` batch (`forbidden-strings/core`).
- `rust-module/rust-linter-core` and `rust-linter-pattern` are untracked build output:
   list with `git clean --dry-run -d -X`,
   then remove.
- `module/pnpm-workspace-catalog` and `module/rust-catalog` move with this batch,
   together with the `dependency-catalog` tools and `file-enforcer` from the `dev-script` mapping,
   in `monochromatic-fb`'s window (2026-10-29),
   so its file-enforcer cleanup lands on final paths.

Publishing consequences:

- `module-logger` and `module-fs-path` are on npmjs:
   they rename with their paths,
   and the old names get `npm deprecate` after the new names' first publish,
   as for the shims.
- `mise.toml`,
   `mise.no-env.toml`,
   and `.github/workflows/npm-publish.yml` assume `module-$NPM_MODULE` and `//package/module/$NPM_MODULE`;
  the workflow input becomes a package path.
- `Aquaticat/labwc-config` imports `module-logger` and `module-test` in `deno.json`
  (and `module-or-throw` per `doc/decision/private-npm-registry.md`,
   possibly transitively);
  the user will update it,
   tracked by [labwc-config issue 3](https://github.com/Aquaticat/labwc-config/issues/3).

### `dev-script` (settled 2026-10-29)

- `dependency-catalog` product:
   `module/pnpm-workspace-catalog` to `dependency-catalog/core-pnpm`,
   `module/rust-catalog` to `dependency-catalog/core-rust`,
   `dev-script/catalog-tighten` (+ `.matrix`) to `dependency-catalog/cli-tighten` (+ `cli-tighten.matrix`),
   `dev-script/deps-cube` to `dependency-catalog/cli-cube`,
   `dev-script/rust-catalog-update` to `dependency-catalog/cli-rust-update`.
  `catalog-tighten` is built on both catalog libraries.
  Held by `monochromatic-fb` until released.
- `dev-script/deps-update` to `deps-update/cli` (shares no code with the catalogs).
- `monorepo-task` product (user-chosen name;
   `task` alone is too generic):
   `dev-script/task-cli` to `monorepo-task/cli`,
   `dev-script/task-util` to `monorepo-task/core-exec`.
  The 20 `package/*/*/task.ts` imports keep the same depth.
- `dev-script/backup-path` to `backup-path/cli`.
- `dev-script/claude-cpu-cap` to `claude-cpu-cap/daemon`;
  right after the move commit,
   re-point `~/.config/systemd/user/claude-cpu-watch.service`,
   fix the in-repo unit,
   run `systemctl --user daemon-reload`,
   restart the unit,
   and confirm it is active (user-approved).
- `dev-script/file-enforcer` to `file-enforcer/core` (held by `monochromatic-fb`).
- `dev-script/page-weight` to `page-weight/cli`.
- `dev-script/vm-builder` to `vm-builder/cli` (built on `file-enforcer`,
   not `mvm`).
- `dev-script/watch-restart` to `watch-restart/cli`.

### `desktop-app` (settled 2026-10-29)

- `desktop-app/electron-infra` to `electron-infra/core`;
  `desktop-app/electron-counter` to `electron-infra/app-counter` (a demo built on it).
- `desktop-app/file-manager` to `file-manager/app`;
  `-gtk-sticky`,
   `-qt`,
   `-electron` to `file-manager/variant-gtk-sticky`,
   `variant-qt`,
   `variant-electron`.
- `desktop-app/ide` to `ide/app` and `desktop-app/terminal` to `terminal/app`,
  after `monochromatic-ec` releases them.

These batches run after the `cli` batch lands.

The uncommitted toolchain refactor in main
(`file-enforcer/src/toolchain`,
`toolchain.lock.json`,
`mpm.*.toml`,
`.projenrc.ts`,
`pnpm-workspace.yaml`,
`pnpm-lock.yaml`,
two `dsh-plugin` manifests) belongs to the user,
who allowed committing it as-is so the batch can regenerate the lockfile.

Correction:
commit `56178d85ed` says it holds the user's toolchain refactor,
but only `src/toolchain/plan.artifacts.ts` and `plan.tools.ts` do;
the other 25 files are an accidental oxlint autofix from the `monochromatic-fb` session
(a corrective GitHub commit comment is posted).
Known break the user chose to fix later:
`package/dev-script/file-enforcer/src/toolchain/update.ts:632-633` TS7006 fails that package's `lint:types`;
batch verification treats this as preexisting.
That package moved to `package/file-enforcer/core` on 2026-10-29,
in `592d78b143`,
and the TypeScript core was deleted on 2026-10-31,
in `e7b5130459`;
`src/toolchain/update.ts` has no successor in the Rust rewrite (`package/file-enforcer/core-rust`),
so the break it records cannot recur.

`monochromatic-fb` released Rust crate moves after `fd0bd03540`.
It also approved path-only edits in `check-mode.ts`,
`cargo/catalog/*.ts`,
`file-enforcer.config.ts`,
`package/dev-script/file-enforcer/mise.toml`,
`mise.no-env.toml`,
`.github/workflows/advisory-core.yml`,
and `rust-catalog.toml` comments,
and wants a message when the move commit lands.
`package/dev-script/file-enforcer/src/cargo/catalog/types.ts` is left out of the batch commit:
`monochromatic-fb` commits its path edit together with its own fix.

### Commit guard blocks the scanner rename

The first batch commit was refused by `security/forbidden-strings`:
renaming `package/cli/forbidden-strings` re-stages the scanner's own data,
and 19 lines self-match
(`data/builtin-rules.txt:118`,
the vendored `data/betterleaks-default-config.toml`,
`src/port-betterleaks-relaxations.ts:141`).
The policy has no escape hatch,
and merges of pre-move branches would be refused the same way.
User decision:
teach the guard to skip scanning a path whose blob already exists in a parent commit's tree,
then land the whole batch.
That guard change is being built in a separate worktree;
the staged batch waits in the main worktree index until it lands.
Its notes for crate moves:
`file-enforcer.config.ts` discovers crates via `package/*/*/Cargo.toml` and `package/*/*/*/Cargo.toml`;
rewrite relative `path` dependencies and let the catalog sync re-derive versions;
afterwards run `mise run sync:files`,
`node package/dev-script/file-enforcer/src/cli.ts --check`,
and `cargo metadata --locked --offline` per crate.

## Next action

Every category's mapping is settled.
Execution queue,
in order:

1.   `cli` batch:
     staged in the main worktree index
     (pathspec lists in `~/temp/agent/package-category-elimination/pathspec.txt` and `add-pathspec.txt`,
      message in `cli-commit-msg.txt`);
     commit once the guard skips blobs already in a parent tree,
     then `mise run //:sync:files`,
      `mise run //:prepare:pnpm:install`,
      file-enforcer `--check`,
      `cargo metadata --locked --offline` for moved crates,
      `lint:types` for moved packages and direct dependents,
      and a follow-up commit;
     remove `package/cli/markdown-lint` after `git clean --dry-run -d -X`;
     message `monochromatic-fb`.
2.   Batch 2 (`~/temp/agent/package-category-elimination/batch2-moves.json`):
      `shim`,
      `stub`,
      `webapp-productivity`,
      `desktop-daemon`,
      `build-tool`,
      `git`,
      unheld `desktop-app` and `dev-script`;
     then the systemd re-point for `claude-cpu-cap`,
      and tell translation-repair the katex shim moved.
3.   `module` and `rust-module/jsonc-edit` batch,
     in a window agreed with `monochromatic-fb` (it rewrites imports inside `file-enforcer`).
4.   Held moves as peers release them:
      `file-enforcer` and the `dependency-catalog` members (`monochromatic-fb`),
      `ide`,
      `terminal`,
      `nested-wayland-session` (`monochromatic-ec`).
5.   After each publishable rename:
      the user's first publish of new npm names,
      then `npm deprecate` of the old names.
