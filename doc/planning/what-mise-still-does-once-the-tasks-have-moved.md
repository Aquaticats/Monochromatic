# What Mise still does once the tasks have moved

Status:
unapproved and non-final owner proposal,
written by a Pi run on 2026-12-17 at the owner's request.
It changes no code,
no setting and no issue.
Checked against the tracked tree and this host's installed `mise` 2026.12.8 (linux-x64).
No macOS probe was run.
Open:
the owner's answers to the questions at the end,
and the implementation and checks of whatever the owner picks.
No other model vendor has reviewed it.

## What the owner decided on 2026-12-17

- None of this starts before the tasks have moved to Pants
  ([the decision](../decision/pants-takes-over-the-tasks-and-agents-use-task-run-until-then.md),
  section `The other jobs of Mise wait for the tasks`).
- "Also chromapm shouldn't own env var injection.",
  and to that:
  "Yes it doesn't already inject env vars.
  It merely configures and declares them.
  There is a difference."
  Declaring stays with it.
  That rules out the first two ways of section `Search path and environment variables`,
  a `chromapm env` with a hook and a `chromapm exec`,
  and what other sections build on them.
  Before the question comes up again,
  look at programs made for this job,
  `direnv` among them,
  which this page does not compare.

## What already stands decided

- Tasks move to Pants 2.33.x,
  with the migration plan in [`task-slice-pants-migration.md`](task-slice-pants-migration.md)
  and the owner's decision in [the Pants decision][pants-decision].
  Agents use `task-run` until a task moves;
  `task-run` and its `task.ts` mirrors are a stopgap to drop,
  not an owner to extend.
  People keep `mise`,
  its tasks and their commands until the migration reaches them.
- Tools belong to `chromapm`
  ([`chromapm-adoption.md`](../decision/chromapm-adoption.md),
  current decision of 2026-12-14).
  `chromapm.lock.json` is the pinned-tool record;
  `mise.lock` was deleted and `toolchain.lock.json` was replaced on 2026-12-14.
- CI has been Mise-free since 2026-10-25
  ([`mise-free-ci.md`](../decision/mise-free-ci.md)).
  Every workflow uses `task-run` and direct tool setup;
  no workflow installs,
  configures or invokes Mise.
- The TypeScript `file-enforcer` was deleted on 2026-10-31;
  `package/file-enforcer/core-rust` and `package/file-enforcer/cli` are the managed-file generator,
  configured by `file-enforcer.config.jsonc`.
  The root `mise.toml` is hand-written,
  not generated from `mise.no-env.toml`.
- Full Mise removal remains the endpoint,
  as [`mise-removal-coverage.md`](mise-removal-coverage.md) says.
  Removing Mise from local development was left as a separate decision there;
  the owner opened it on 2026-12-16 in the Pants decision,
  while keeping Mise for people until the task migration reaches them.
- The owner's warning choice stands
  ([the warning decision][mise-warning-decision]):
  the root configuration lists no `[monorepo].config_roots`,
  so task discovery warns while it stays fast.
- The open question "Shall mise be told why it is slow with many packages"
  in [`questions-for-the-owner.md`](../handover/questions-for-the-owner.md)
  (written 2026-12-16T23:01:51-05:00) still stands and this page does not reopen it.

## What was measured

Measured in the worktree at 2026-12-17T10:38:51-05:00,
with tracked files and the installed Mise:

- Active tracked Mise configuration files:
  the root `mise.toml` (2,225 lines),
  260 active `package/**/mise.toml` files,
  and the committed `.config/mise/conf.d/20-env.toml`:
  262 files and 23,963 lines.
  The count leaves out the 51 paused and 2 deprecated package files and the 4 files under `doc/`.
- `mise tasks --all --hidden --json` reports 3,368 effective tasks from 252 configuration sources.
  Of them,
  237 have a non-empty `depends` (256 edges),
  333 a non-empty `usage`,
  29 are hidden,
  and none has `sources`,
  `outputs`,
  `depends_post`,
  `wait_for`,
  task-local `tools`,
  or `raw` or `interactive` true.
- 161 active packages have a `task.ts`;
  99 active packages with a `mise.toml` have none.
- The root `mise.toml` declares no `[tools]`,
  and no package `mise.toml` does either.
  `mise which node` answers `node is not a mise bin`.
- 15 tracked workflow files exist.
  None invokes Mise.
  Four name Mise only in comments or a generated-file path;
  two action files name it only in a comment or description.
- `mise trust --show` reports the main checkout and this worktree trusted.
- `mise doctor` reports `activated: no` for its noninteractive call,
  `shims_on_path: yes`,
  and the shim directories it names do not exist:
  neither `/usr/local/share/mise/shims` nor `~/.local/share/mise/shims` nor `~/.local/share/mise` is present.
- `mise run nosuchtask` prints the deprecation warning quoted under "The deprecation warning".
  `mise tasks --all --hidden --json` prints it too;
  `mise exec -- true` and `mise tasks ls` printed none in these probes.
- 225 active `package.json` files exist.
  One has a `scripts` block,
  `package/ssg/aquati.cat/fastly-serve/package.json`;
  `package/figma/to-penpot/package.json` has none.
- `~/.bashrc` line 14 calls `mise activate`.
  The owner's fish configuration and its `conf.d` files contain no Mise line;
  they append the machine-wide toolchain exposure to `PATH`
  ([the 2026-11-28 owner answers][owner-answers-2026-11-28],
  "Behind the system's copies").
  This run's bash carried the checkout's `.cache/*` paths and a shim directory path on `PATH`.

## What the repository already has

- `chromapm` owns tool plans,
  locks and the exposure directory.
  Its plan and lock carry each tool's `env` block
  (`RUSTUP_TOOLCHAIN`,
  `JAVA_HOME`,
  `ANDROID_HOME`,
  `ANDROID_SDK_ROOT` today),
  and `chromapm bin --json` prints `exposureDir`,
  `pathDirs` and `bins` for the IDE.
  It currently writes the tool environment only as the Mise fragment `.config/mise/conf.d/30-toolchain-env.local.toml`.
  Its lock records the four Linux platforms only;
  `install` on macOS refuses with the platform refusal
  (`package/chromapm/cli/README.md`,
  "Lock rows").
- `task-run` adds each ancestor `node_modules/.bin` to `PATH`,
  sets `TASK_REPO_ROOT`,
  `TASK_AVAILABLE_PROCESSORS` and `TASK_PACKAGE_PATH`,
  and passes task definitions' own `env` fields.
  It does not read `.config/mise/conf.d/`,
  root `[env]`,
  package `[env]` or `.env.local.json`.
  It hands unknown tasks to `mise run`.
  The owner called it an ugly stopgap to drop.
- `@monochromatic-dev/env-local-json-core` reads requested keys from the sops/age-encrypted `.env.local.json`,
  resolves the age identity,
  writes and edits the store,
  and never logs or throws a value.
  It does not inject keys into a child environment or redact child output.
  Consumers including search-fetch,
  stop-reminder and neuralwatt already read it directly.
- `file-enforcer` is the Rust generator for `file-enforcer.config.jsonc`.
  Its `mise-path-list` rule writes the existing non-empty `package/*/*/node_modules/.bin`
  directories as `.config/mise/conf.d/10-bin.local.toml`.
  It generates files and watches their sources;
  it is not a runtime environment or task owner.
- `package/fs-path/core` exports `GIT_REPOSITORY`,
  `PNPM_WORKSPACE` and `MISE_MONOREPO`.
  The first handles `.git` directories and linked-worktree gitfiles.
- `watchexec` is listed as a locked tool in `chromapm.lock.json`,
  with Linux artifacts only.

## The duties beside running tasks

### Task discovery and execution

Today:
Mise discovers the root and 260 active package configurations,
expands the root templates,
and runs tasks for people and for root commands.
Agents call `task-run`,
which uses `task.ts` where it has the task
and otherwise prints one line on standard error and runs `mise run <task>`.
Pants owns this duty by the 2026-12-16 decision.

Who depends on it:
the owner's root commands in `README.md` and `AGENTS.md` rule `CM3`,
agents following `AGENTS.md` rules `CM5` and `CM6`,
`task-run`'s handover,
the Pi plugin refresh in `package/pi-shared/subagent-driver/src/steps-a-plugin-declares-before-its-bundle.ts`,
the daily update and its timer,
rented-machine gates,
and the many task bodies in `mise.toml` files that call `mise run` recursively.

What would notice if Mise went before the tasks moved:
every root task and every package task not in a `task.ts` fails;
`task-run`'s handover refuses;
the root fanout scripts that call `mise tasks` and `mise run` fail;
the daily update's task discovery and check commands fail;
the Pi plugin refresh fails before bundling;
the rented gate's preparation and checks fail.

Ways without Mise:

- **Pants with the generated task layer and dispatcher** (decided;
  recommended).
  Generate Pants targets from today's `mise.toml` corpus,
  keep the acceptance boundary in `package/monorepo-task/core-exec`,
  and retire `task-run` and `task.ts` at wave 3.
  Cost:
  the rollout waves and the carry-ins in the migration plan,
  including watch and cache configuration.
  Rollback:
  deletion,
  as the migration plan's "Reversal" says.
  What rules out:
  nothing new;
  the owner decided it on 2026-12-16.
- **Extend `task-run` to own every task**.
  It already resolves `task.ts` without Mise.
  Cost:
  it is a stopgap the owner asked to drop,
  its 161 `task.ts` files mirror only part of the corpus,
  and extending it keeps two task definitions in step.
  What rules out:
  the owner's "dropping it asap" answer and the migration decision.
- **Keep Mise for tasks**.
  It works today.
  What rules out:
  the owner's 2026-12-17 question and the accepted endpoint of removing Mise;
  every start also pays the whole-repository task load described in the Pants decision.
- **Wait for meow instead of Pants**.
  Meow is the later hop named by the plan.
  What rules out:
  its task model and ordering are still unsettled,
  and the owner chose Pants for the task slice.

### Search path and environment variables

Today:
Mise discovers configuration upward from the working folder.
The root sets `monorepo_root = true`,
`task.monorepo_depth = 3`,
`task.monorepo_respect_gitignore = false`,
and excludes `doc`,
`package-paused` and `package-deprecated` from task discovery.
A worktree nested under the main checkout loads both roots' configs;
`mise config ls` in this worktree listed the main checkout's `mise.toml`,
its `conf.d` files and `.env.local.json`,
and the worktree's copies.

For a child process,
Mise builds this environment:

- `PATH` from `.config/mise/conf.d/20-env.toml`'s `_.path`:
  `.cache/search-shadow-bin`,
  `.cache/pnpm-shadow-bin`,
  `.cache/cargo-shadow-bin`,
  `.cache/toolchain-bin`,
  `.cache/monochromatic-git-policy-cli-bin`,
  `node_modules/.bin`.
- The existing package bin directories from `.config/mise/conf.d/10-bin.local.toml`,
  written by `file-enforcer`'s `mise-path-list` rule.
- Tool variables from `.config/mise/conf.d/30-toolchain-env.local.toml`,
  written by `chromapm install`:
  `ANDROID_HOME`,
  `ANDROID_SDK_ROOT`,
  `JAVA_HOME`,
  `RUSTUP_TOOLCHAIN`.
- Root variables from `.config/mise/conf.d/20-env.toml`:
  `PNPM_CONFIG_STORE_DIR`,
  `SLINT_ENABLE_EXPERIMENTAL_FEATURES`,
  `SLINT_EMIT_DEBUG_INFO`,
  `FORBIDDEN_STRINGS_RULES`.
- The secret variables `.env.local.json` declares,
  described under "Secrets in the environment and redaction".
- Package `[env]` variables in five active configs:
  `CARGO_BUILD_JOBS` in `package/linter/monochromatic-lint` and `monochromatic-lint-closure`,
  `SLINT_ENABLE_EXPERIMENTAL_FEATURES` in `package/browser-selector/desktop-app`,
  `package/music-player/desktop-app` and `package/terminal/app`,
  and `LIBCLANG_PATH` in `package/terminal/app`.
- Task-level `[tasks.*.env]`:
  `OXLINT_THREADS` and `TSC_SINGLE_THREADED` on root `lint`,
  and the three `verify:host` markers in the Pi plugin packages.
- Mise variables for task bodies:
  `MISE_CONFIG_ROOT`,
  `MISE_MONOREPO_ROOT`,
  `MISE_TASK_NAME` and `MISE_ORIGINAL_CWD`.
  The root `[vars]` table holds task templates,
  not process variables.

Who depends on it:
Mise tasks and `mise exec` commands;
the bash shells whose `.bashrc` calls `mise activate`;
the Pi subagent driver,
which asks `mise exec` for `PATH` and `node`
(`the-session-path-of-a-start.ts`,
`start-a-batch-in-its-own-unit.ts`,
`unit-request-of-a-start.ts`);
`task-run` locally only adds `node_modules/.bin` and task-declared `env`,
so it does not reproduce this environment;
the `pi-as-subagent` skill's `mise exec` instructions;
the error remedy in `package/config/rolldown/src/bundle-import-resolution.ts`.

What would notice if Mise went:
every child started through `mise exec`,
`mise run` or an activated bash loses the checkout-first `PATH`,
the toolchain variables and the root and package variables;
container-shadow ordering could pick another tool;
`task-run` tasks without their variables in `task.ts` lose them;
the driver cannot find `node` or the checkout's `PATH`;
secrets stop reaching tasks;
the owner's fish shell already lacks all of this except the machine-wide toolchain exposure.
On macOS,
`chromapm` has no lock rows for downloaded tools today,
so the Linux toolchain exposure is not a Mac replacement.

Ways without Mise:

- **Extend `chromapm` with an environment command and an optional shell hook** (recommended).
  `chromapm env --shell bash|fish` or `chromapm exec -- <command>` computes `PATH`,
  the tool `env` blocks and a neutral package-bin list;
  `file-enforcer`'s `mise-path-list` becomes a general path-list output it reads;
  the five package `[env]` blocks move to one repository-owned configuration;
  a small fish/bash/Mac hook can call it on directory change or the caller can invoke it explicitly.
  Pros:
  one owner already owns `PATH`,
  tool exposure,
  lock `env` blocks and `bin --json` for the IDE.
  Cons:
  shell hooks differ between fish and bash and need care on macOS;
  `chromapm` must be installed before a fresh clone can use it;
  the package `[env]` values need a new home;
  chromapm's macOS lock gap remains.
  What it rules out:
  keeping Mise as the environment owner,
  and leaves the activation choice to the owner question.
- **Extend `chromapm` and use it explicitly only,
  with no directory hook**.
  The same command,
  called as `chromapm exec -- <tool>` or through named fish/bash functions;
  IDE keeps using `chromapm bin --json`.
  Pros:
  no per-shell hook,
  no stale environment when leaving a folder,
  same behaviour in fish,
  bash and Mac terminals.
  Cons:
  plain `node` or `cargo` in an interactive shell no longer picks the checkout's toolchain;
  interactive tools and editors need a wrapper or configured paths;
  the owner changes habits.
  What it rules out:
  relying on shell activation,
  but still needs a source for package `[env]`.
- **Generate static shell files from `file-enforcer`**.
  A new rule writes `.cache/repo-env.bash` and `.cache/repo-env.fish` from `file-enforcer.config.jsonc`,
  including the package-bin list and package `[env]`;
  `chromapm` writes its tool `env` into a neutral fragment the rule includes;
  a shell hook sources the file.
  Pros:
  uses the existing generator and watch;
  plain data files are readable.
  Cons:
  env generation is split between two owners,
  watch updates can lag while the disk is busy (issue 7024),
  secrets must never enter static files,
  and the shell hook still needs writing.
  What it rules out:
  one owner for environment computation.
- **Keep Mise's environment configuration until the tasks move,
  then decide**.
  No new code now.
  Pros:
  everything works today.
  Cons:
  every task and `mise exec` stays coupled to Mise,
  its trust and its warning;
  the driver keeps spawning Mise;
  does not answer what replaces it.
  What it rules out:
  removal before the next decision.

Ranking:
extend `chromapm` with an optional hook > extend `chromapm` explicitly only > `file-enforcer` shell files > keep Mise,
because one environment owner serves shells,
scripts,
IDE and tasks best;
explicit use is simpler than shell hooks and removes hidden state;
`file-enforcer` shell files split the owner and add watch lag;
keeping Mise leaves the visibility and coupling the owner asked about.

### Secrets in the environment and redaction

Today:
`.config/mise/conf.d/20-env.toml` loads the optional encrypted `.env.local.json` into every Mise child with
`_.file = [{ path = ".env.local.json", redact = true }]`.
Mise decrypts it through its sops/age integration,
using the identity at `~/.config/mise/age.txt` or the variables `MISE_SOPS_AGE_KEY`,
`MISE_SOPS_AGE_KEY_FILE`,
`SOPS_AGE_KEY_FILE` and `SOPS_AGE_KEY`,
with `MISE_CONFIG_DIR` and `XDG_CONFIG_HOME` honored.
Mise marks those values for output redaction.
The root tasks `secrets:edit` and `secrets:migrate` use `mise run --raw secrets:edit`
and `mise run //package/...:build` around the `env-local-json` CLI.

Who depends on it:
tasks and commands that expect a secret variable in their inherited environment,
including the OpenTofu tasks,
the mvm and guest-driver commands that need the OVH names,
and anything running through `mise exec` or an activated bash;
every `mise exec` in this tree reads the configuration and can decrypt the store,
including the driver's `mise exec -- printenv PATH`;
`@monochromatic-dev/env-local-json-core` readers already decrypt directly without Mise;
the Pi driver's masking reads the same identity candidate path in
`package/pi-shared/subagent-driver/src/secret-values-the-driver-holds.ts`;
`package/git-policy/cli/e2e/guest-driver-commands-name-mise-exec.unit.test.ts`
requires every printed guest-driver command to carry `mise exec -- node`.

What would notice if Mise went:
tasks and children that rely on injected secret variables fail or see blank values;
child output redaction disappears unless the new launcher provides it;
`mise run --raw secrets:edit` and `secrets:migrate` disappear,
while `env-local-json edit .env.local.json` remains;
the direct readers keep working as long as the identity path stays valid;
guest drivers printed without a replacement launcher fail their own command guard;
moving the identity path breaks the direct reader's default,
the driver's declaration check and the docs that name `~/.config/mise/age.txt`.

Ways without Mise:

- **Extend `@monochromatic-dev/env-local-json-core` with a child launcher and redaction** (recommended).
  Add a narrow command such as `env-local-json exec --keys A,B -- <program> <args>`
  that resolves the identity,
  decrypts only requested keys,
  builds a child environment without mutating the parent,
  and redacts those values from the child's standard output,
  standard error and failure messages.
  Pros:
  the package already owns decryption,
  identity order,
  validation,
  curated child environment,
  editing and writing,
  and never logs values;
  direct readers keep working;
  tests already use real `sops` and `age` in throwaway fixtures.
  Cons:
  streaming redaction and child signal/status handling need tests;
  every wrapped command pays one Node start and one decrypt;
  a key list must be declared by each caller or task;
  Node and `sops` must exist before it runs.
  What it rules out:
  Mise as the injector and redactor.
- **Let each consumer read its own keys and set only its child's environment**.
  The direct readers already do this for search-fetch,
  stop-reminder and neuralwatt;
  OpenTofu,
  mvm and the guest drivers would each call the reader and pass the requested keys to the program they start.
  Pros:
  no central child launcher and no plaintext file;
  the package APIs already exist;
  each caller sees only what it requests.
  Cons:
  touches many callers;
  redaction has to be repeated or given up;
  external tools that read many environment names still need a wrapper;
  `mise run --raw secrets:edit` is replaced only by the existing edit CLI.
  What it rules out:
  one place to audit child redaction.
- **Keep Mise only as a secret-injecting `mise exec` wrapper**.
  Minimal change now.
  Pros:
  everything that needs injected secrets keeps working;
  redaction stays.
  Cons:
  keeps Mise installed,
  trusted,
  warning on task starts and explored by every exec;
  contradicts the endpoint;
  only masks the remaining callers.
  What it rules out:
  finishing removal.
- **Change the store to dotenv and call `sops exec-env`**.
  Uses `sops` directly in place of the custom reader.
  Pros:
  no JSON reader or child launcher to own for simple commands.
  Cons:
  breaks `.env.local.json`,
  the direct reader,
  validation,
  edits,
  writes and their tests;
  does not provide the existing no-log guarantee;
  is a store-format change outside this duty.
  What it rules out:
  preserving the existing encrypted JSON contract.

Ranking:
extend `env-local-json-core` with a child launcher > per-consumer direct reads >
keep Mise as the secret wrapper > replace the store with dotenv,
because one existing owner keeps decryption and redaction together and preserves the direct readers;
per-consumer reads remove Mise but spread redaction;
the Mise wrapper still keeps Mise visible;
changing the store breaks working consumers and tests.

### Hooks on entering a folder and shell activation

Today:
The root `[hooks]` table holds only the commented-out `enter = { task = "bootstrap" }`.
No active package `mise.toml` declares `[hooks]`.
So entering the repository folder runs no Mise project hook.
What exists instead is shell activation:
`~/.bashrc` line 14 calls `mise activate`,
and the root sets `activate_aggressive = true`.
An activated bash shell recomputes environment on directory change and carries Mise session variables;
fish has no Mise line and no automatic repository environment.
`mise doctor` reported `activated: no` in its noninteractive call,
while this run's bash carried the checkout's `.cache` paths.
The Pi driver's README notes `__MISE_DIFF` and `__MISE_SESSION` carriers in its environment.

Who depends on it:
interactive bash shells and agents that source `.bashrc`;
tasks started through `mise run` do not need activation;
the driver and scripts call `mise exec` explicitly;
the owner's fish shell does not depend on it;
the IDE plugin's command lines depend on Mise settings,
described under "Other calls and surfaces".

What would notice if it went:
an interactive bash shell would stop changing `PATH` and variables on `cd`
and could see variables removed on leaving a folder only if a replacement unsets them;
the owner's fish shell would look the same as today;
`mise run` and `mise exec` would still set their own environment.

Ways without Mise:

- **No directory-entry hook;
  run tools through an explicit command** (recommended).
  `cd` does nothing;
  tools run through `chromapm exec --`,
  a task runner or named shell functions;
  the IDE uses `chromapm bin --json`.
  Pros:
  no hidden directory transition,
  no stale variables,
  same fish/bash/Mac behaviour;
  matches the owner's fish shell today.
  Cons:
  interactive tools need a wrapper or configured paths;
  every shell needs its own alias or function if convenience is wanted.
  What it rules out:
  ambient activation as a requirement for repository tools.
- **A repository-owned shell hook for fish and bash,
  including the Mac**.
  A generated fish `conf.d` file uses an on-variable `PWD` handler;
  bash uses a `PROMPT_COMMAND` hook;
  each calls the new environment command and unsets values when leaving.
  Pros:
  mirrors today's automatic environment in agents' bash and gives the owner fish the same;
  convenient for interactive tools.
  Cons:
  per-shell code and prompt latency;
  unsetting stale values is error-prone;
  sourcing generated values can need an ownership check;
  Mac shells must be checked separately.
  What it rules out:
  the simplest no-hook design.
- **Keep only a bootstrap-on-entry hook**.
  Restore the commented `enter` task to run `chromapm install` when the lock changed,
  either as a Mise hook while Mise exists or as a shell hook later.
  Pros:
  fresh worktrees converge without a manual command.
  Cons:
  runs on every entry in a hook,
  and the owner commented it out to reduce daily delays;
  it does not solve environment activation.
  What it rules out:
  running no code on directory entry.
- **Keep Mise activation until the tasks move**.
  No new work.
  Pros:
  agents' bash keeps its environment.
  Cons:
  keeps Mise hooks,
  trust,
  warning and shell coupling.
  What it rules out:
  removing Mise from shells before the task migration.

Ranking:
no directory-entry hook with an explicit command > a repository-owned hook > bootstrap-only hook > keep Mise activation,
because explicit commands remove hidden state and work the same in fish,
bash and Mac;
a hook adds convenience at the cost of per-shell complexity;
bootstrap-only saves installing size but the owner already turned it off;
keeping Mise keeps the coupling.

### Trust in a folder

Today:
Mise refuses to evaluate environment variables,
templates and path versions in an untrusted configuration,
and refuses tasks in a new detached worktree until its path is trusted.
The root header and `README.md` tell a person to run `mise trust`.
`mise trust --show` reports the main checkout and this worktree trusted;
the trusted state lives under `~/.local/state/mise/trusted-configs`,
with tracked configuration under `tracked-configs`.
`MISE_TRUSTED_CONFIG_PATHS` can mark roots for a child process.
Troubleshooting pages record detached and disposable worktree failures.

Who depends on it:
Mise itself,
on every clone and new worktree before tasks or env are evaluated;
the README's setup steps;
the troubleshooting records;
no other repository program checks Mise trust.

What would notice if it went:
a new clone or worktree fails Mise tasks and environment until trusted;
if Mise is gone,
nothing else asks for or stores trust;
if a future environment hook executes shell snippets from the checkout,
it would need an ownership decision of its own.

Ways without Mise:

- **No replacement;
  read plain environment data from the user-owned checkout with an ownership check** (recommended).
  Environment values are plain data,
  not templates or code;
  the new environment command can refuse a file not owned by the current user or writable by others.
  Pros:
  removes prompts and state;
  no new trust store;
  no config-template execution.
  Cons:
  a shell hook that sources shell text still trusts the checkout's files;
  shared or multi-user checkouts rely on file permissions.
  What it rules out:
  reimplementing Mise's trust list.
- **Keep a trust allow-list in the new environment loader**.
  Ask once per checkout and record the path under the user's state.
  Pros:
  protects a future config that evaluates code or templates.
  Cons:
  new state,
  prompts,
  docs and failure modes like Mise's;
  the new environment data does not need code execution.
  What it rules out:
  a simple plain-data reader.
- **Keep Mise and its trust only until tasks and environment move**.
  No new work.
  Pros:
  no gap while both systems run.
  Cons:
  every new worktree still needs `mise trust`.
  What it rules out:
  removing trust before Mise.

Ranking:
no replacement with an ownership check > keep Mise trust as an interim > a new trust list,
because plain data needs no trust mechanism;
interim Mise trust already works;
a new allow-list repeats complexity without a code-execution need.

### Shims

Today:
No shim provides a tool on this host.
`mise doctor` reports `shims_on_path: yes`,
but `/usr/local/share/mise/shims`,
`~/.local/share/mise/shims` and `~/.local/share/mise` do not exist.
`mise which node` says `node is not a mise bin`.
`node`,
`pnpm`,
`cargo`,
`rustc`,
`task-run` and `monochromatic-git-policy-cli` resolve in `.cache/toolchain-bin`,
`.cache/pnpm-shadow-bin`,
`.cache/cargo-shadow-bin` and system paths under `chromapm` and the shadows.
This run's bash still has a shim directory path on `PATH` from activation.

Who depends on it:
nothing on this host;
`mise doctor` only reports the path;
the coverage ledger's old tool-acquisition entry described shims that are no longer installed.

What would notice if it went:
nothing functional;
only one empty directory path leaves the shell `PATH`
and the `mise doctor` line changes.

Ways without Mise:

- **No replacement;
  remove the shim directory entry with activation** (recommended).
  Nothing else creates Mise shims;
  `chromapm` already exposes tools in `.cache/toolchain-bin`.
  Pros:
  no new process or directory;
  nothing to maintain.
  Cons:
  none on this host;
  a machine with an old Mise tool install must be checked for its own shims.
  What it rules out:
  keeping a shim mechanism for tools no longer installed.
- **Use the existing shadow/wrapper pattern where a tool really needs dispatch**.
  `pnpm-shadow`,
  `cargo-shadow` and `search-shadow` already wrap their tools in `.cache/*-bin`;
  a tool needing version dispatch can get the same treatment.
  Pros:
  follows a pattern already in the repository.
  Cons:
  each wrapper is tool-specific;
  not needed for any tool this duty names.
  What it rules out:
  a generic Mise-style shim farm.
- **Keep Mise shims**.
  No benefit with no installed tools;
  only leaves empty paths and a Mise dependency.
  What it rules out:
  removal.

Ranking:
no replacement > existing shadow pattern > keep shims,
because no shim exists to replace;
the shadow pattern is only for a real dispatch need;
keeping empty shims helps nothing.

### `mise exec` and other calls outside task files

Today:

- `task-run`'s handover in `package/monorepo-task/cli/src/mise-handover.ts`
  calls `mise run <task>` with the caller's words and exit status
  whenever the package has no `task.ts` or lacks the task:
  99 active packages with a `mise.toml` have no `task.ts`.
  It prints one line on standard error first,
  and Mise then prints its warning on task discovery.
- The Pi subagent driver calls Mise on every start and refresh:
  `the-session-path-of-a-start.ts` and `start-a-batch-in-its-own-unit.ts` run `mise exec -- printenv PATH`;
  `unit-request-of-a-start.ts` runs `mise exec -- bash --noprofile --norc -c 'command -v node'`;
  `steps-a-plugin-declares-before-its-bundle.ts` runs
  `mise tasks --hidden --json` and `mise run --raw --quiet <depends>` while rebuilding Pi plugin files;
  `secret-values-the-driver-holds.ts` reads the age identity path.
  The module comments and tests record that Mise starts package tasks in the package folder
  and that long-lived starts avoid a Mise parent.
- The daily update and its timer:
  `package/monorepo-task/core-exec/src/daily-update-check-effects.ts` runs `mise tasks ls --all --json`;
  `daily-update-package-check-discovery.ts` builds `mise run //package/...` commands;
  `daily-update-plan-shapes.ts` builds `mise run` and `mise exec` commands;
  `daily-update-check-command.ts` runs the command whose default program is `mise`;
  `daily-update-state.ts` names `mise run chromapm:timer:install`;
  `daily-update-effects.ts` logs `running: mise run chromapm:update`.
  The tracked unit `package/monorepo-task/core-exec/systemd/toolchain-daily-update.service`
  has `ExecStart=@MISE@ run chromapm:update:daily`;
  the installed `~/.config/systemd/user/toolchain-daily-update.service` has `/usr/bin/mise run chromapm:update:daily`;
  a second user unit outside this repository starts `mise run preview`.
- Rented machines:
  `package/git-policy/cli/bin/native-rented-machine-preparation-downloaded-releases.ts`
  pins and installs Mise 2026.12.10 on each rented machine,
  `native-rented-gate-prepare.ts` installs it so checks run through `mise run`,
  and `package/git-policy/cli/e2e` drivers and README print `mise exec -- node`
  so the OVH provider names reach the program;
  `guest-driver-commands-name-mise-exec.unit.test.ts` enforces that printed form.
- `package/config/rolldown/src/bundle-import-resolution.ts`
  shows `mise exec -- pnpm install --offline --frozen-lockfile` as its relink remedy.
- Instructions to agents and people:
  `AGENTS.md` and `CLAUDE.md` rules `CM3`,
  `CM5`,
  `CM6`,
  `CM7` and `UPN`;
  `.agents/skills/pi-as-subagent/SKILL.md` runs `mise exec -- pi`,
  `mise exec -- printenv PATH` and `mise exec -- bash`;
  `.agents/skills/testing-practices/SKILL.md`,
  `README.md` (install,
  trust,
  task commands),
  and many package READMEs teach `mise run`.
  The shell-command analyzer's refusal in `package/agent-harness-shared/shell-command-analyzer/src/bun-test.ts`
  tells agents to use `mise run //package/<path>:test:unit` and edit `mise.toml`.
- The editor:
  `.idea/mise.xml` sets `useMiseInAllCommandLines=true`,
  and `.idea/jsonSchemas.xml` maps `mise.toml` and the `conf.d` files to Mise's schema.
  `.idea/dprintProjectConfig.xml` and `.idea/opentofu_settings.xml` already point at
  `$PROJECT_DIR$/.cache/toolchain-bin/dprint` and `tofu`,
  not at Mise shims.
- The VM image:
  `package/vm-builder/cli/Containerfile` installs Mise 2026.12.10 from a checksummed archive
  and uses it only to run repository tasks.
  It seeds no global Mise configuration,
  and `package/config/dotfiles/README.md` says the image's Mise serves only task running.
- Workflows:
  no workflow invokes Mise.
  `playwright-image.yml`,
  `site-publish.yml` and `crate-release.yml` name it in comments;
  `music-player-release.yml` reads `.config/mise/conf.d/30-toolchain-env.local.toml`
  that `chromapm install` wrote,
  not the Mise binary.
- Tests and fixtures:
  `package/monorepo-task/core-exec/src/build-and-lint-types-fixture.ts`
  and `daily-update-whole-path-fixture.ts` resolve and run a real Mise;
  `package/monorepo-task/cli/src/mise-handover.unit.test.ts`
  and the Pi driver tests mostly use stand-ins;
  the `package/env-local-json/core/src/mise.container-test.ts` file name is historical,
  while its matrix uses the chromapm lock and a container.

Who depends on it:
each caller above;
most visibly the owner's IDE,
the installed daily timer unit,
the Pi driver's every start,
the rented-machine gate preparation,
and people or agents following docs and skills.

What would notice if Mise went before each caller moved:
the handover stops working for 99 packages and all omitted tasks;
every Pi run start and plugin refresh fails;
the daily timer and daily update fail;
rented gates fail or print commands that cannot reach provider names;
the editor's command lines fail or stop using the environment;
the VM image cannot run tasks;
the printed relink advice fails;
agents and people follow commands that do not exist;
the shell-command analyzer gives dead advice.

Ways without Mise:

- **One repository environment and command runner,
  plus Pants for tasks** (recommended).
  `chromapm env` or `chromapm exec` owns the checkout environment,
  `env-local-json` owns secret child injection and redaction,
  Pants or its dispatcher owns tasks,
  and every caller calls one of those:
  the driver asks `chromapm`/`PATH` for `node` and `PATH`,
  the daily update uses Pants or the dispatcher and `chromapm`,
  the timer starts the dispatcher,
  rented machines and the VM image install the dispatcher/Pants instead of Mise,
  the IDE uses `chromapm bin --json` and the Pants/task launcher,
  guest drivers use the secret launcher,
  and docs/skills name those commands.
  Pros:
  one place computes each thing;
  no caller embeds its own copy of Mise's behavior.
  Cons:
  needs the environment command and secret launcher before callers switch;
  the rented machine and VM image need a new installation recipe;
  Mac waits on the chromapm decision.
  What it rules out:
  Mise outside task files.
- **Replace each caller's small need directly**.
  The driver reads `chromapm bin --json` and builds `PATH` itself;
  the daily update uses Pants/task-run and `chromapm` directly;
  the timer starts direct node or the dispatcher;
  guest drivers call `env-local-json`;
  the IDE uses `chromapm bin`;
  the VM and rented machines install task-run/Pants instead of Mise;
  docs and tests update per caller.
  Pros:
  no general environment command needed for these callers;
  each change is small and independently reversible.
  Cons:
  many small implementations and no common environment for interactive tools;
  package `[env]` still needs the environment choice;
  drift between callers.
  What it rules out:
  a shared owner,
  and still needs the shell draft for interactive tools.
- **Keep Mise only for `mise exec` outside tasks while tasks move**.
  Narrow the installed surface to `mise exec` and its env/secrets.
  Pros:
  driver,
  units,
  rented machines and printed commands keep working with no code now.
  Cons:
  Mise stays installed,
  trusted,
  and starts for every driver run and secret use;
  the warning still appears on task starts;
  does not remove the owner-visible Mise.
  What it rules out:
  removing Mise from the owner's editor and process list.
- **Leave all callers until after the tasks move,
  then replace them**.
  Least work during the task migration.
  Pros:
  one migration wave stays focused.
  Cons:
  driver,
  timer,
  rented machines,
  IDE and docs keep Mise and its warning until the end;
  the owner still sees Mise everywhere.
  What it rules out:
  any early disappearance from owner-visible surfaces.

Ranking:
one shared environment and command runner with Pants > per-caller small replacements >
keep Mise as a narrow exec wrapper > leave callers until after tasks,
because one shared command prevents drift across shells,
driver,
units and rented machines;
per-caller changes are simpler now but duplicate the same environment logic;
the narrow Mise wrapper still leaves Mise in the process list and editor;
leaving callers keeps every visible surface.

### The deprecation warning

Today:
The root `mise.toml` has `[monorepo]` with no `config_roots`.
Mise 2026.12.8 therefore prints on task discovery:

```text
mise WARN  deprecated [monorepo_auto_discovery]: Automatic monorepo discovery is deprecated. Please define [monorepo].config_roots in your root mise.toml. See https://mise.jdx.dev/tasks/monorepo.html#explicit-config-roots
```

`mise run nosuchtask` and `mise tasks --all --hidden --json` printed it;
`mise exec -- true` and `mise tasks ls` printed none in these probes.
The owner chose it on 2026-12-16 over restoring `config_roots`,
which made a small `mise run` cost 7 to 9 seconds of processor time instead of 2.1 to 2.5.
The shell output filter in `package/claude-code-plugin/source/src/handler/bash-output-filter/filter-patterns.ts`
filters bootstrap echoes,
tool summaries,
release-age warnings and sandbox cache warnings,
but not this `monorepo_auto_discovery` warning.

Who depends on it:
nobody functionally;
the owner and agents see it on task starts;
the open owner question asks whether to report the slow discovery to Mise.

What would notice if it went:
nothing breaks;
task output and error output lose one warning line.

Ways without Mise:

- **Let the warning end when the tasks move to Pants** (recommended).
  No repository change now.
  Pros:
  keeps the faster discovery;
  touches no setting;
  the warning disappears root aggregate by root aggregate as tasks move.
  Cons:
  the warning stays on any `mise run` for people until the tasks move;
  it stays in the daily timer until its unit changes.
  What it rules out:
  hiding warnings or reintroducing the slow resolution.
- **Restore `config_roots = ["package/*/*"]` now**.
  Mise finds explicit roots and stops warning.
  Pros:
  removes the warning immediately.
  Cons:
  the owner's measured 7 to 9 seconds of processor time for a small task returns;
  it reverses the 2026-12-16 owner choice.
  What it rules out:
  the fast discovery that choice bought.
- **Set `MISE_LOG_LEVEL=error` for agents or the shell**.
  Hides the warning.
  Pros:
  one variable.
  Cons:
  hides every other Mise warning and error-level diagnostic;
  the owner explicitly did not choose this on 2026-12-16.
  What it rules out:
  seeing other Mise faults.
- **Report the slow discovery upstream**.
  This is the open question in `questions-for-the-owner.md`,
  not a repository change.
  If the owner answers "report it",
  the fix would also remove the warning once released.
  Pros:
  helps other monorepos and this one if Pants takes longer.
  Cons:
  owner's name and time on the report.
  What it rules out:
  nothing;
  it is external.

Ranking:
end with the task move > restore `config_roots` > hide with `MISE_LOG_LEVEL` > report upstream,
because ending it costs neither speed nor diagnostics;
restoring `config_roots` trades measured speed for silence;
hiding loses other warnings;
upstream reporting is the separate open question and changes nothing here now.

### Repository-root discovery with `MISE_MONOREPO`

Today:
`package/fs-path/core/src/root-marker.ts` exports `MISE_MONOREPO`,
which matches a `mise.toml` containing a `[monorepo]` table header.
Callers use it to find the repository root.
Production callers are:

- `package/doodle-widget/app/src/source-url.ts`
- `package/env-local-json/core/src/discovery-paths.ts`
- `package/fy/cli/src/resolve.ts`
- `package/ssg/aquati.cat/src/lib/git-dates-command.ts`
- `package/ssg/aquati.cat/src/lib/git-dates-github-api.ts`
- `package/test-harness/core-diagnostic/src/format-error.ts`
- `package/test-harness/core-matrix/src/matrix.ts`
- `package/vm-builder/cli/src/build-and-import.ts`
- `package/vm-builder/cli/src/image-build.ts`
- `package/vm-builder/cli/src/sign-and-push.ts`

`package/fs-path/core` also exports `GIT_REPOSITORY`,
which handles a `.git` directory and a linked-worktree gitfile,
and `PNPM_WORKSPACE`.

Who depends on it:
the callers above and their tests;
no Mise binary is invoked to read the marker,
but the marker reads `mise.toml`.

What would notice if Mise went:
if the root `mise.toml` is removed before these callers switch,
`findRootCached({ marker: MISE_MONOREPO })` fails or falls back to a wrong root;
source archives without `.git` need another boundary.

Ways without Mise:

- **Move each caller to `GIT_REPOSITORY` or `PNPM_WORKSPACE`** (recommended).
  Use `GIT_REPOSITORY` for a checkout root and the workspace marker where the workspace boundary is meant.
  Pros:
  existing markers,
  worktree-safe,
  no new file.
  Cons:
  each caller needs a boundary check and tests for nested checkouts and source archives.
  What it rules out:
  keeping `mise.toml` as a marker.
- **Add one dedicated root marker file**.
  For example a small file under `.config/monochromatic-dev/` and a new `RootMarker`.
  Pros:
  works in a source archive and names the project explicitly.
  Cons:
  a new file and marker to maintain;
  every caller and browser fixture changes.
  What it rules out:
  reusing existing boundaries.
- **Keep `mise.toml` only as an empty `[monorepo]` stub after the tasks move**.
  Callers keep working.
  Pros:
  no caller changes now.
  Cons:
  keeps a Mise-named file,
  its schema and any Mise config discovery;
  blocks full disappearance.
  What it rules out:
  removing all Mise files.
- **Keep the marker as it is until each caller moves**.
  Same as the stub while Mise remains.
  What it rules out:
  deleting `mise.toml` early.

Ranking:
existing `GIT_REPOSITORY`/`PNPM_WORKSPACE` > a new dedicated marker > Mise stub > leave the marker until deletion,
because existing markers need no new file;
a dedicated marker helps only source archives;
the stub keeps a Mise file visible;
leaving it blocks deletion.

### Watchers

Today:
Five active package configurations invoke `mise watch` in task bodies:

- `package/done/app/mise.toml`
- `package/done/variant-postcss/mise.toml`
- `package/kwin/key-helper/mise.toml`
- `package/rss/app/mise.toml`
- `package/ssg/aquati.cat/mise.toml`

The root `watch:*` tasks fan out through Node scripts in `mise.toml`,
and several package `watch:build` bodies run `rolldown --watch` directly;
`file-enforcer` has its own watch mode.
Watching belongs to the task slice in the Pants migration plan,
whose parity gate names watched roots,
ignore rules,
restart,
signals and child cleanup.

Who depends on it:
the five package watch tasks and whoever runs them;
the root watch tasks through the task runner;
the Pants watch carry-in item.

What would notice if Mise went:
the five `mise watch` task bodies fail;
other `watch:build` bodies that call `rolldown --watch` keep working once their task runner exists.

Ways without Mise:

- **Replace the five `mise watch` bodies with `watchexec` or direct watchers** (recommended).
  `watchexec` is already a locked `chromapm` tool on Linux;
  `mise watch -w src -r -- node src/index.ts` becomes a `watchexec` invocation with the same roots and restart behavior.
  Pros:
  small and reversible per task;
  no Mise invocation in these tasks;
  can land before the tasks move.
  Cons:
  `chromapm.lock.json` has only Linux rows for `watchexec`,
  so macOS needs its own tool or waits;
  five bodies and their signal behavior need checks.
  What it rules out:
  Mise watching commands.
- **Let Pants own watch for the task slice**.
  Pants configuration carries watch and cache settings from the migration plan.
  Pros:
  one owner for tasks and watch;
  no stopgap watcher.
  Cons:
  waits for the Pants watch work;
  the five bodies keep Mise until then.
  What it rules out:
  a separate watcher dependency for these tasks.
- **Keep `mise watch` until Pants watch lands**.
  No work now.
  Pros:
  no new behavior.
  Cons:
  keeps Mise in five task bodies.
  What it rules out:
  removing Mise from watch before Pants.
- **Use `file-enforcer` watch**.
  It watches managed files,
  not arbitrary source trees and commands.
  What it rules out:
  fitting the subject.

Ranking:
`watchexec` or direct watcher for the five bodies > Pants watch > keep `mise watch` > `file-enforcer` watch,
because it removes Mise from the five tasks independently and reversibly;
Pants watch is the right end owner but not built yet;
keeping it leaves Mise in place;
`file-enforcer` is the wrong owner.

## What a person would type and see

The "after" lines below are intended results of the recommended steps;
they are not built or run yet.
The "today" lines rest on real invocations on this host or on the cited source.

### Entering the folder

Today,
fish:

```sh
cd ~/Monochromatic
```

Fish prints nothing;
its `conf.d` file appends the machine-wide toolchain exposure to `PATH`,
and no Mise line runs.
A plain `command -v node` in fish shows whichever Node that PATH has,
not the checkout's `.cache/toolchain-bin/node`.

Today,
an activated bash shell:

`~/.bashrc` line 14 runs `mise activate`;
on entering a trusted checkout it changes `PATH` and variables,
adding the checkout's `.cache/*-bin` directories and the shim directory path.
No project `enter` hook runs.

After the recommended steps,
fish,
bash and a Mac shell:

```sh
cd ~/Monochromatic
chromapm exec -- node --version
v26.15.0
```

`command -v node` answers the checkout's node only with the optional shell hook;
without it,
plain `node` resolves from the shell's own `PATH`.

`cd` prints nothing and runs no repository hook.
With the optional shell hook chosen,
`command -v node` answers `<checkout>/.cache/toolchain-bin/node` without a line of output;
without it,
the owner types `chromapm exec -- node ...` or uses a named function.
On a Mac,
`chromapm install` currently refuses the downloaded tools because its lock has no macOS rows,
so the owner's Mac needs the separate choice below before `chromapm exec` can replace Mise there.

### Starting a tool

Today:

```sh
$ mise which node
mise ERROR node is not a mise bin. Perhaps you need to install it first.
$ mise exec -- node --version
v26.15.0
```

In the owner's fish shell `mise exec --` is how a tool receives the repository's environment and secrets.
In agents' bash the same works,
and the shell also has the activated environment.
`mise exec` prints no deprecation warning in the probe,
but it reads and can decrypt the secret store.

After the recommended steps:

```sh
$ chromapm exec -- node --version
v26.15.0
$ env-local-json exec --keys <names> -- <program> <args>
```

The proposed `env-local-json exec` command resolves the identity,
injects only the named keys into the child and redacts them from its output.
The proposed `chromapm exec` builds the checkout `PATH` and tool variables without Mise.
A person who keeps the optional shell hook just types `node --version` or the program name.
`mise exec` no longer appears in the skills,
README or printed remedies.

### Starting a task

Today,
a root command:

```sh
$ mise run nosuchtask
mise WARN  deprecated [monorepo_auto_discovery]: Automatic monorepo discovery is deprecated. Please define [monorepo].config_roots in your root mise.toml. See https://mise.jdx.dev/tasks/monorepo.html#explicit-config-roots
mise ERROR no task //:nosuchtask found
```

Today,
an agent's package command:

```sh
task-run //package/const/core:build
```

When the package's `task.ts` names `build`,
this runs without Mise and prints `task-run` lifecycle lines.
When it does not,
`task-run` prints one line naming the missing task or `task.ts`,
then `mise run` prints the deprecation warning and runs the task.

After the recommended steps and the Pants task move:

```sh
$ pants --version
2.33.2
$ <the chosen Pants dispatcher> //package/const/core:build
```

The command name is the open dispatcher choice in the migration plan;
the task output has no Mise warning and no Mise parent.
Until wave 3 rewrites call sites,
a migrated root task uses the Pants surface,
and an unmigrated package task through `task-run` still reaches Mise and prints the handover line and warning.
After wave 3,
`task-run` and the handover are gone.

## Order of steps and what can be taken back alone

Every step below is reversible by reverting its own commit,
restoring the named file or switching the named setting back.
Each can land alone,
and a later step can wait without undoing earlier ones.

1.  **Move `MISE_MONOREPO` consumers to `GIT_REPOSITORY` or `PNPM_WORKSPACE`.**
    Before tasks move:
    yes.
    Rollback:
    revert the consumer commits and their tests.
    Checks:
    the callers' unit tests and a worktree plus nested-checkout fixture.
    Owner-visible Mise change:
    none,
    but it lets `mise.toml` be deleted later.
2.  **Replace the five `mise watch` task bodies with `watchexec` or direct watchers.**
    Before tasks move:
    yes.
    Rollback:
    restore the five `run` lines.
    Checks:
    start each watch task,
    touch a source file,
    stop it and check no child survives.
    Owner-visible Mise change:
    watch tasks stop naming Mise.
3.  **Build the environment owner in `chromapm`,
    with a neutral package-bin list and package `[env]` source.**
    Before tasks move:
    yes;
    it can be tested beside Mise while Mise keeps generating the old files.
    Rollback:
    remove the new command and config;
    keep the old Mise fragment until cutover.
    Checks:
    fresh checkout,
    worktree,
    fish,
    bash,
    IDE paths,
    and missing-chromapm refusal.
    Owner-visible Mise change:
    none until callers switch;
    it makes steps 5 and 6 possible.
4.  **Build the secret child launcher and redaction in `env-local-json-core`.**
    Before tasks move:
    yes;
    tested beside `.env.local.json` and Mise.
    Rollback:
    remove the subcommand and tests;
    direct readers are unchanged.
    Checks:
    disposable encrypted store,
    missing identity,
    missing `sops`,
    child failure,
    stdout/stderr/error redaction,
    signal handling and no plaintext file.
    Owner-visible Mise change:
    none until callers switch.
5.  **Switch the non-task callers and the editor.**
    This covers the Pi driver's `mise exec` PATH and node questions,
    guest-driver printed commands and their guard,
    the rolldown relink remedy,
    the IDE plugin's `useMiseInAllCommandLines`,
    its toolwindow setting and any schema mapping no longer useful,
    and the skills/README/AGENTS passages once their new commands exist.
    Before tasks move:
    yes.
    Rollback:
    revert each caller's commit,
    re-enable the IDE option,
    restore the docs.
    Checks:
    start a Pi run and a batch,
    run a guest driver,
    run the driver refresh,
    open the IDE project and build,
    and render the changed Markdown.
    Owner-visible Mise change:
    the driver stops spawning Mise on every start;
    the IDE stops running command lines through Mise;
    agents read new commands instead of `mise exec` and `mise run`.
    This step removes Mise from most places the owner sees,
    except root task starts,
    the timer unit and unmigrated tasks.
6.  **Switch the shells and interactive tools to the environment owner.**
    Remove `mise activate` from `~/.bashrc` (an account change,
    not a repository commit),
    add the optional fish/bash hook only if the owner chose it,
    and remove the old shim directory path.
    Before tasks move:
    yes,
    once step 3 works;
    Mise tasks continue to set their own environment.
    Rollback:
    restore the `.bashrc` line and the old shell source.
    Checks:
    fish and bash in a fresh terminal,
    `cd` in and out of a worktree,
    plain `node`,
    `chromapm exec`,
    and no stale variables.
    Owner-visible Mise change:
    the owner's fish shell is unchanged;
    agents' bash stops running `mise activate` and shows no shim path.
7.  **Migrate tasks to Pants in the planned waves.**
    Before tasks move:
    this is the task move.
    Rollback:
    the migration plan's deletion/reversion per wave.
    Checks:
    the acceptance boundary,
    dual-run diffs and the carry-in items.
    Owner-visible Mise change:
    root task starts stop printing the deprecation warning;
    as packages move,
    `task-run` handovers disappear;
    at wave 3,
    `task-run` and `mise run` instructions retire.
8.  **Move the daily update,
    timer,
    rented machines and VM image off Mise.**
    Before tasks move:
    partly only;
    the daily update runs tasks and checks,
    so it is safest after the Pants dispatcher exists.
    Rollback:
    restore the unit templates,
    daily-update code,
    rented-machine preparation and VM Containerfile.
    Checks:
    render and install the timer units into a disposable folder,
    run one daily update in a fixture,
    prepare a rented machine or inspect its script,
    build the VM image's Mise-free layers.
    Owner-visible Mise change:
    the installed user timer stops starting Mise;
    the VM image and rented machines no longer install it.
    The unit outside this repository is the owner's to change.
9.  **Delete the Mise configuration and install surfaces.**
    Before tasks move:
    no.
    Delete the root `mise.toml`,
    the 260 active package `mise.toml` files,
    `.config/mise/conf.d/20-env.toml`,
    the `mise-path-list` rule and its `10-bin.local.toml` output,
    `chromapm`'s writing of `30-toolchain-env.local.toml`,
    Mise install lines in the VM and rented-machine preparation,
    remaining Mise docs/guards/filters,
    and the `.idea` Mise files.
    Rollback:
    restore the deleted files from Git and regenerate `10-bin.local.toml`;
    Mise task definitions remain in Git history.
    Checks:
    a broad search for active Mise invocations,
    file-enforcer regeneration,
    `file-enforcer check`,
    and a clean checkout exercise without Mise.
    Owner-visible Mise change:
    Mise files and warnings disappear from the tree.
10. **Remove Mise from the host and Mac.**
    This is account work,
    not a repository commit:
    remove `/usr/bin/mise`,
    its state folder,
    and the Mac's Mise if it is replaced there;
    keep the age identity path only if the owner chose to keep it.
    Before tasks move:
    no.
    Rollback:
    reinstall the pinned Mise release and restore trust if needed.
    Checks:
    shell tools,
    IDE,
    timer units and a task run in a disposable checkout.
    Owner-visible Mise change:
    no `mise` binary on `PATH`.

Steps that make Mise vanish from most of what the owner sees:
step 5 (driver,
IDE,
docs and callers),
step 6 (shell activation),
and step 7's root aggregate move.
The timer unit and the rented/VM surfaces remain visible until step 8,
and the last files remain until step 9.

## Recommendation

The path to take is:
build the `chromapm` environment owner and the `env-local-json` secret launcher,
move the driver and callers in parallel with the Pants waves,
move the root marker and the five watch bodies now,
and delete Mise only after both the task move and the non-task callers are finished.

Reasons between the overall neighbours:

- Keeping tasks moving with Pants while the environment work proceeds in parallel >
  waiting for Pants before starting environment work,
  because the driver,
  IDE,
  shells and callers do not need the task runner to change,
  and removing them early makes Mise disappear from the owner's daily surfaces sooner.
- Doing the environment work before task migration ends >
  keeping Mise as a narrow environment and secret wrapper after tasks move,
  because that wrapper still runs on every driver start and task start,
  keeps trust and the warning,
  and leaves the owner seeing Mise in the process list.
- A narrow Mise wrapper after tasks move > deleting Mise right after tasks with no replacement for environment,
  secrets,
  units and callers,
  because the wrapper keeps those callers working while the last replacements land;
  deleting without replacements breaks the driver,
  timer,
  IDE and guest drivers.

## Questions for the owner

Each question has its options ranked,
with the reason between neighbours.
The recommendation is marked.

### Should automatic shell environment activation stay

1.  **Explicit command only,
    no directory hook (Recommended).**
    `cd` does nothing;
    tools run through `chromapm exec --` or named shell functions;
    `chromapm bin --json` serves the IDE.
    Pros:
    no hidden state,
    same fish/bash/Mac behaviour,
    matches the owner's fish shell today.
    Cons:
    plain tool names do not pick the checkout's toolchain;
    the owner must type a launcher or define functions.
    Why first:
    it is the smallest surface that still gives every tool the checkout environment.
2.  **Repository-owned hook in fish and bash (and Mac).**
    A shell snippet calls `chromapm env` on directory change and unsets on leave.
    Pros:
    automatic environment like Mise in agents' bash,
    plus the owner's fish.
    Cons:
    per-shell code,
    prompt latency,
    stale-value handling and trust of sourced files.
    Why second:
    convenient,
    but adds back the shell complexity and failure mode removal removes.
3.  **Static machine PATH only,
    no repository environment.**
    Add only the stable tool exposure path to the shell.
    Pros:
    simplest PATH change.
    Cons:
    per-worktree `.cache` shadows,
    tool variables,
    package `[env]` and secrets stay missing;
    interactive tools still need an explicit command.
    Why third:
    it leaves most of the environment problem unsolved.

### Who should own the repository environment

1.  **Extend `chromapm` with `env` or `exec` (Recommended).**
    It already owns the lock's tool `env` blocks,
    the exposure folder and `bin --json`.
    `file-enforcer`'s package-bin list becomes a neutral input it reads.
    Pros:
    one tool owner;
    no duplicate parser;
    the IDE already reads its output.
    Cons:
    a new command and shell surface;
    the package `[env]` source needs a new home;
    macOS lock rows are missing.
    Why first:
    the environment is mostly tool environment,
    which this owner already owns.
2.  **Generate shell files from `file-enforcer`.**
    A new rule writes bash and fish environment files;
    `chromapm` writes its fragment into them.
    Pros:
    uses the existing generator and watch.
    Cons:
    two owners,
    watch lag,
    and shell hooks still needed.
    Why second:
    workable,
    but splits the computation and adds generation delay.
3.  **Keep Mise's environment configuration until after task migration.**
    Decide later.
    Pros:
    no work now.
    Cons:
    Mise stays on the owner's shell and task path;
    the driver and callers stay coupled.
    Why third:
    it defers the duty without removing anything.

### How should secrets reach children and output

1.  **Extend `env-local-json-core` with a child launcher and redaction (Recommended).**
    `env-local-json exec --keys ... -- <program>` decrypts only the requested keys and redacts them.
    Pros:
    existing owner of decryption,
    identity,
    validation and edits;
    one audit point for redaction;
    direct readers stay.
    Cons:
    streaming redaction and child handling need tests;
    each caller names its keys;
    Node and `sops` are prerequisites.
    Why first:
    it keeps secrets and redaction together in the package that already guarantees no value leaks.
2.  **Each consumer reads its own keys and builds its own child environment.**
    Use the existing reader in each program.
    Pros:
    no central runner.
    Cons:
    repeated redaction and many changed callers.
    Why second:
    safe but spreads one duty across packages.
3.  **Keep Mise only as a secret-injecting wrapper.**
    Pros:
    no new code.
    Cons:
    Mise stays installed and runs on every secret use.
    Why third:
    it works but contradicts removal.

### Should the age identity stay at `~/.config/mise/age.txt`

1.  **Keep the path through Mise removal (Recommended).**
    `env-local-json-core`,
    the Pi driver mask and the docs already look there.
    Pros:
    no migration and no risk to the existing encrypted store.
    Cons:
    the path keeps the name `mise` in errors and docs.
    Why first:
    it is a path name only;
    moving it risks the decrypt path for no functional gain.
2.  **Move it to the XDG configuration directory with a fallback and migration.**
    For example under `~/.config/monochromatic-dev/`.
    Pros:
    removes the Mise name from the path.
    Cons:
    updates the reader,
    driver mask,
    tests and docs;
    a failed move makes the store unreadable;
    rollback needs the old copy kept.
    Why second:
    cleaner naming,
    but real breakage risk for a cosmetic change.

### What should the owner's Mac use

1.  **Keep Mise on the Mac until `chromapm` records macOS tool rows (Recommended).**
    Do the local Linux removal first;
    the Mac keeps its working tool provisioning.
    Pros:
    no Mac breakage and no new toolchain work now.
    Cons:
    the Mac still sees Mise and its warning until chromapm supports it.
    Why first:
    `chromapm.lock.json` records only Linux platforms and `chromapm install` refuses on macOS.
2.  **Wait for `chromapm` macOS rows and include the Mac in the switch.**
    Extend chromapm and the environment command to macOS before removing Mise there.
    Pros:
    one removal for both machines.
    Cons:
    blocks the Mac on macOS provisioning parity,
    which stays unverified in the chromapm decision.
    Why second:
    clean end state,
    but slower and expands this task.
3.  **Give the Mac its own separate environment and tool setup.**
    Use system tools or a separate installer on the Mac while Linux uses chromapm.
    Pros:
    removes Mise on the Mac without waiting for chromapm.
    Cons:
    a second tool provisioning path to keep in step.
    Why third:
    it removes Mise there,
    at the cost of another owner.

### Should the published guest-driver commands switch to the secret launcher before the tasks move

1.  **Yes,
    switch them with the secret launcher (Recommended).**
    Replace `mise exec -- node e2e/...` with the new launcher and update the guard test that pins the word.
    Pros:
    removes Mise from printed commands and the e2e guard early;
    tests the secret launcher on a real caller.
    Cons:
    the new launcher must land first.
    Why first:
    it is a small independent caller that proves the secret replacement.
2.  **No,
    leave them until after the tasks move.**
    Pros:
    one migration wave stays focused.
    Cons:
    printed commands and docs keep naming `mise exec`.
    Why second:
    safe,
    but leaves Mise in the text the owner and agents read.

[pants-decision]: ../decision/pants-takes-over-the-tasks-and-agents-use-task-run-until-then.md
[mise-warning-decision]: ../decision/mise-searches-for-packages-until-its-own-fault-is-mended.md
[owner-answers-2026-11-28]: ../decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md
