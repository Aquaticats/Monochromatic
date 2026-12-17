# Every task sorted by what it needs from Pants

Status:
unapproved,
non-final,
written by the Pi run on 2026-12-16 (America/Toronto).
Checked:
the inventory program on this checkout and on a made-up fixture repository,
its unit test,
the package type check and Oxlint.
Owner acceptance:
none recorded;
no task,
workflow,
`mise.toml` or `task.ts` changed.

## What the program reads

The program is
`package/monorepo-task/core-exec/src/task-inventory.ts`,
beside the daily-update and task-mirror code that already reads mise tasks.
Run it from the repository root:

```sh
# repository root
node package/monorepo-task/core-exec/src/task-inventory.ts --root . --format json
```

`--format summary` prints the short report this page summarizes,
and `--no-info` skips the representative `mise tasks info` reads.

The program runs `mise tasks ls --all --json` and
`mise tasks ls --all --hidden --json`,
compares both with every root and
active package `mise.toml` (all 254 files,
248 with task declarations and 6 without),
and calls `mise tasks info --json` once for one task of each distinct non-empty
usage string,
76 tasks in this checkout.
`ls --all --json` alone omits the 29 hidden tasks,
so the inventory uses the hidden listing and the comparison names any
declaration mismatch.
The file set and the hidden listing agree on all 3,325 task names:
0 declared but unlisted,
0 listed but undeclared,
0 duplicate names and 0 duplicate declarations.

`mise tasks info --json` adds `usage_spec`,
and compared with `mise tasks ls --json` it omits `args`,
`global`,
`timeout` and `usage`.
The program stores the parsed usage spec for each usage string.
It reads repository references from tracked text files through `git ls-files`,
reading 34,669 files and skipping 5,778 binary or oversized files in this checkout.

## The data one task has

Each task in the JSON report carries:

- `name`,
  `source`,
  `localName`,
  `packagePath` (absent for a root task),
  `hidden`,
  `aliases`,
  `description`,
  `usage`,
  `shell` and `dir`;
- `start`:
  `words`,
  `shell-text`,
  `node-text`,
  `task-chain`,
  `fanout`,
  `no-body` or `mixed`,
  with each step's words,
  task names or fanout kind;
- `depends`,
  `dependsPost`,
  `waitFor`,
  `declaredWaitsFor`,
  `bodyWaitsFor`,
  `fanoutTargets`,
  `waitsFor`,
  `waitedForBy` and `unresolvedReferences`;
- `varsUsed` (placeholders in the task's own fields and body),
  `varsAll` (including variables those reference),
  and `varsUnresolved`;
- `usageSpec` when the task declares `usage`;
- `reads` and `writes` with each path's scope
  (`own-package`,
  `other-package`,
  `root`,
  `outside-repository` or `unknown`),
  and `readScopes` and `writeScopes`;
- `capabilities`:
  evidence terms per capability,
  `network`,
  `podman`,
  `display`,
  `gpu`,
  `password`,
  `person` and `userServices`;
- `lifetime`:
  `stays` or `ends`,
  with its evidence;
- `github`:
  `direct` and `reachable`,
  plus `references`:
  `workflow`,
  `command`,
  `code`,
  `taskBody` and `pages`;
- `pantsKind`;
- `sharedTextGroup` when the task's effective text matches another package's.

The fixture test is
`package/monorepo-task/core-exec/src/task-inventory.unit.test.ts`.
It builds a small repository with root variables,
a hidden task,
fanout,
task chains,
capability words,
sibling packages,
a workflow and a page,
and runs the program against real mise.

## What the text says and what needs a run

These answers are read from task fields,
expanded variables,
the mise listing
and repository files alone:

- the start shape,
  declared dependencies,
  body task references and fanout
  targets;
- the variables a task names and the variables those expand to;
- explicit path mentions and their scopes,
  explicit output flags and file-write calls,
  and explicit capability terms;
- watch,
  serve and dev name segments and explicit long-running flags;
- literal task names and aliases in repository commands,
  code and pages;
- GitHub direct references and reachability through the resolved wait graph;
- identical effective task text across packages.

These cannot be known from the text without running the task:

- the actual files a tool reads or writes through its configuration or code
  (for example a `rolldown` configuration's output folder,
  or Cargo's `target` folder);
- runtime network access,
  credentials,
  display or GPU use,
  user-service use and whether a person must answer;
- whether a task really ends or stays,
  and how long it takes;
- dynamic task names built from variables or arguments,
  and tasks a script computes at run time;
- side effects outside the working directory and the result or cacheability
  of a run.

`reads` and `writes` therefore list only paths the task text names;
an empty `writes` list means the text states no write,
not that the task writes nothing.
Capabilities and lifetime are likewise evidence from terms and names,
never a claim about a run.

## Counts at 2026-12-16T23:59:00-05:00

- Tasks:
  3,325,
  of which 71 are root,
  3,254 package and 29 hidden.
- Config files:
  254 (248 with tasks,
  6 without).
- Distinct usage strings:
  76;
  tasks carrying a usage spec: 330.
- Tasks using `{{vars.*}}`:
  1,809.
- Tasks declaring `depends`: 230.
- Tasks with at least one reverse waiter:
  2,033.
- Tasks GitHub names directly:
  62;
  reachable through the wait graph: 108.
- Tasks named by a page:
  3,209;
  tasks named by a command or workflow:
  1,187.
- Shared-text groups:
  99 groups covering 2,510 package tasks.

## Kinds needing a different Pants answer, hard first

### Stays alive (444 tasks)

Long-running watchers,
servers and dev loops have no finite target in Pants;
the body needs a loop or watch path and a timeout answer.
Examples:
`//package/agent-harness-shared/advisor:watch:build` and `//package/agent-harness-shared/advisor:watch:build:js`.

### Uses a path outside the repository (48 tasks)

The text names an absolute or home path that no sandbox or cache can declare.
Examples:
`//package/cargo-shadow/cli:test` (a header path) and
`//package/config/lfs-r2-worker:client:add` (`/tmp`).

### Needs a machine capability (210 tasks)

The text names network,
podman,
a display,
a graphics card,
a password,
a person or the user's own services;
sandbox permissions and environment differ per capability.
Examples:
`//package/agent-harness-shared/qwen-token-plan-individual-listing:refresh-snapshot` (names an `https://` URL) and
`//package/android-exempt-unused/cli:run` (interactive CLI).

### Runs in a custom working directory (10 tasks)

The task sets `dir` away from its package or root folder,
which the generated target must carry as its workdir.
Examples:
`//package/music-player/android-app:format:clippy` and `//package/music-player/android-app:lint:clippy`.

### Crosses package or root boundaries (912 tasks)

The task reads or writes another package or the root,
waits for another scope,
or is a root task;
Pants needs a dependency edge for each input and side effect.
Examples:
`//package/agent-harness-shared/advisor:format:oxlint` (calls the
core-exec helper and reads root config files) and
`//package/agent-harness-shared/advisor:lint:oxlint`.

### Takes forwarded arguments (45 tasks)

A usage spec consumes words after `--`,
so Pants needs an argv or environment mapping.
Examples:
`//package/chromapm/cli:test:filter` and `//package/claude-code-plugin/statusline:generate:wordnet-nouns`.

### Chains or fans out over other tasks (754 tasks)

The body is a task edge,
an array of task runs or a fanout,
not one process.
Examples:
`//package/agent-harness-shared/advisor:build` (fanout) and
`//package/agent-harness-shared/advisor:build:js` (fanout).

### Needs a shell or multiple commands (22 tasks)

The body is shell text or a command list that cannot become one argv without
a shell or a rewrite.
Examples:
`//package/cargo-shadow/cli:release:wait` and `//package/chromapm/cli:lint:types`.

### Is an inline Node program (49 tasks)

The body is a Node `-e` script needing a node runnable and argv instead of a
shell string.
Examples:
`//package/agent-harness-shared/neuralwatt-listing:check:listing-recording`
and `//package/browser-selector/desktop-app:install`.

### Declares no run body (3 tasks)

The task is only dependencies or an empty declaration.
Examples:
`//package/codex-plugin/bash-limit:lint` and `//package/cpu-temperature/cli:lint`.

### Is a plain argv command (828 tasks)

The ordinary `adhoc_tool` argv target.
Examples:
`//package/agent-harness-shared/advisor:build:js:node` and
`//package/agent-harness-shared/current-time-context:build:js:browser`.

## Capability counts, overlapping

- Network:
  83 tasks (`//:bootstrap`,
  `//:changeset:version`).
- Podman:
  122 tasks (`//:test:browser`,
  `//:test:browser:chromium`).
- Display:
  20 tasks (`//package/file-manager/app:run`,
  `//package/file-manager/variant-gtk-sticky:run`).
- Graphics card:
  7 tasks (`//package/ide/app:test:annotations-native`,
  `//package/ide/app:test:native`).
- Password or secret:
  16 tasks (`//:secrets:edit`,
  `//:secrets:migrate`).
- Person:
  8 tasks (`//:changeset:add`,
  `//package/android-exempt-unused/cli:run`).
- User's own services:
  34 tasks (`//package/firewall/ivpn-ipv6-rule-repair:check:installed`,
  `//package/git-policy/cli:e2e:deferred-origin-check`).

## Tasks with the same text that could share one definition

The full report has 99 shared-text groups covering 2,510 tasks.
The largest groups,
by package count:

- 204 packages,
  205 tasks:
  `lint:types` (196),
  `lint:scripts:types` (6),
  `lint:types:check` (3).
- 195 packages,
  716 tasks:
  `lint` (167),
  `build:js` (139),
  `build` (137),
  `watch:build` (134),
  `watch:build:js` (133).
- 195 packages,
  196 tasks:
  `lint:oxlint` (195).
- 194 packages,
  196 tasks:
  `format:oxlint` (194),
  `lint:oxlint:fix` (2).
- 185 packages,
  186 tasks:
  `test:unit` (185).
- 166 packages,
  166 tasks:
  `buildAndLint:types` (166).
- 113 packages:
  `build:js:node`.
- 108 packages:
  `watch:build:js:node`.
- 77 packages:
  `buildAndTest`.
- 42 packages:
  `build:js:browser`.
- 41 packages:
  `watch:build:js:browser`.

These groups are generated per package from the same template body;
one macro or generator definition can emit them all.

## Tasks nothing starts and no page names

The program found 39 such tasks;
none was changed:

- `//:chromapm:outdated:global`
- `//package/browserslist/core-rust:format:scripts:oxlint`
- `//package/claude-code-plugin/source:verify:guardrail-hook-deadline`
- `//package/claude-code-plugin/source:verify:guardrail-watcher`
- `//package/claude-code-plugin/source:verify:hook-deadline`
- `//package/config/pnpr:check:docs`
- `//package/cpu-temperature/cli:lock:generate`
- `//package/electron-infra/app-counter:distribute`
- `//package/electron-infra/app-counter:distribute:dry-run`
- `//package/forbidden-strings/cli:dependencies:fetch`
- `//package/forbidden-strings/cli:format:scripts:oxlint`
- `//package/forbidden-strings/cli:test:scripts`
- `//package/forbidden-strings/cli.fuzz:format:scripts:oxlint`
- `//package/forbidden-strings/core:format:scripts:oxlint`
- `//package/forbidden-strings/core:test:mutation:snapshot`
- `//package/git-policy/cli:native:clippy:without-zfs-retry`
- `//package/git-policy/cli:native:move:every-source-file`
- `//package/ide/app:inspect:search-runtime`
- `//package/ide/app:test:design`
- `//package/linter/monochromatic-lint:format:scripts:oxlint`
- `//package/linter/monochromatic-lint.fuzz:format:scripts:oxlint`
- `//package/logger/core:test:burst-capacity`
- `//package/music-player/design:test:candidate-catalog`
- `//package/music-player/design:test:command-question`
- `//package/music-player/design:test:crease:floor`
- `//package/music-player/design:test:evidence-html-scan`
- `//package/music-player/design:test:evidence-text-scan`
- `//package/music-player/design:test:prose:dashes`
- `//package/music-player/design:test:prose:emphasis`
- `//package/music-player/design:test:text-scan`
- `//package/nested-wayland-session/cli:format:rust:container`
- `//package/nested-wayland-session/cli:inspect:cli`
- `//package/nested-wayland-session/cli:run:built`
- `//package/nested-wayland-session/cli:test:cli:container`
- `//package/pi-plugin/auto-mode:dependencies:lock`
- `//package/pi-shared/subagent-driver:rebuild-pi-plugins-while-main-moves`
- `//package/wg/cli-quicker-exempt:test:functional:protocols`
- `//package/wg/cli-quicker:test:integration:lifecycle`
- `//package/wg/cli-quicker:test:integration:watcher-readiness`
