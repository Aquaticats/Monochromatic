# @monochromatic-dev/monorepo-task-pants-build

Writes and checks the repository's Pants `BUILD` files from the `mise.toml` corpus,
as wave 0 of [`doc/planning/task-slice-pants-migration.md`](../../../doc/planning/task-slice-pants-migration.md).
The `mise.toml` files stay the source of truth until a later wave retires Mise.

## Commands

The two commands are the package tasks and the same flags on the generator:

```sh
# writes every package and root BUILD file
task-run //package/monorepo-task/pants-build:write:builds
node package/monorepo-task/pants-build/src/generate.ts --all --write

# writes only the root BUILD and sandbox-deps.json
task-run //package/monorepo-task/pants-build:write:root-builds
node package/monorepo-task/pants-build/src/generate.ts --write --root-only

# writes only the root BUILD without writing package BUILD files or sandbox-deps.json
task-run //package/monorepo-task/pants-build:write:root-build
node package/monorepo-task/pants-build/src/generate.ts --write --root-build-only

# writes only sandbox-deps.json from the lock and installed node_modules
task-run //package/monorepo-task/pants-build:write:sandbox-deps
node package/monorepo-task/pants-build/src/generate.ts --write --sandbox-deps-only

# compares every BUILD file and sandbox-deps.json with what stands there and fails naming each missing or differing file
task-run //package/monorepo-task/pants-build:check:builds
node package/monorepo-task/pants-build/src/generate.ts --all --check
```

`write` and `check` are also accepted as the first word.
`check` compares `sandbox-deps.json` with the manifest built from the lock and
the installed `node_modules`,
and names it as missing or differing when it no longer
matches;
the daily update's dependency group runs `write:sandbox-deps` after the
lock and install are final so the file lands in the same commit as the lock.
`--package <path>` limits writing or checking to one package and the root `BUILD`;
`--root-only` and `--root-build-only` are write-only modes that skip every package `BUILD` file,
the first also writing `sandbox-deps.json` and the second leaving it alone.
`builtFiles` in `monochromatic-git-policy-cli.config.jsonc` names `write:root-build` for `/BUILD`
and `write:sandbox-deps` for `/sandbox-deps.json`,
not the combined `write:root-builds`,
because the wrapper judges each entry's task against that entry's pattern alone
and a task that writes both files would write outside either single-file pattern.
`--report` prints the covered,
unsupported and restricted counts with every task name.
The built command is `dist/final/node/generate.mjs` (`pants-build`).

The compare command runs every task the generator emits for one package or the
root through `task-run` and through Pants on the same commit,
each runner in its own fresh clone copy of a source snapshot made once before
the comparison starts,
so commits landing in the source checkout while it runs
never reach the copies or appear as differences:

```sh
# compares every emitted task of one package
task-run //package/monorepo-task/pants-build:compare:runners -- --package package/logger/core

# compares the root aggregates the generator emits
task-run //package/monorepo-task/pants-build:compare:runners -- --root-tasks --only build --only test --only lint --only 'watch:*'
```

It writes the generated `BUILD` files and `sandbox-deps.json` in both copies,
and copies the workspace and pnpm store `node_modules` links and each package's
`dist` and Cargo `target` build output folders from the source checkout,
re-pointing pnpm command shims at the fresh copy,
so both arms start
from the same built tree without a fresh install;
build each compared package before the comparison,
as the repository's rule for tests and lint asks.
The `node_modules` copy leaves the logger's log folder and its debris out:
under any `node_modules/.monochromatic` it skips day directories matching
`YYYY-MM-DD`,
the `.logger-retention-sweep` stamp,
`*.log.jsonl` files and
`*.probe.tmp` files,
and an unreadable `.monochromatic` folder is treated as empty.
Other `.monochromatic` subfolders are still copied.
Those logger files are no input of any task,
and a root-owned mode 0600 log from a privileged run would otherwise make
`copyFile` fail with `EACCES`.
After each arm ends the comparison also widens a read-only directory tree only
when removal is refused,
so a Pants sandbox's read-only immutable-input folders
do not leave the temporary work directory undeletable.
The task-run arm runs the fresh copy's `package/monorepo-task/cli/src/run.ts`.
The Pants arm runs `pants --no-pantsd` with a fresh `--local-store-dir`
and a fresh `--local-execution-root-dir` under the temporary work directory,
then `export-codegen <address>`,
so no daemon outlives the comparison and each task starts with an empty local store.
After each arm ends the comparison kills any process whose working directory lies
in that arm's copy or Pants sandbox directory,
so a watch task ended at the deadline cannot keep writing into the copy while it
is snapshotted or removed.
`--only <name-or-prefix*>` is repeatable;
`--work-dir`,
`--log-dir`,
`--timeout`,
`--watch-timeout` and the two runner
override flags are described by `pants-build compare --help`.
Watch tasks end at the comparison deadline (15 seconds by default) and both
statuses are reported.
The command exits 1 when any compared task has a different exit status or
timeout state,
or any real file difference;
unsupported tasks are listed with the generator's reason and are not run.
Targets tagged `manual` are skipped by default and the report names each one on
a `skipped <spec>: manual tag` line;
they are never started unless probe mode is requested.
The summary line counts compared,
probed,
skipped and unsupported tasks.
Pants exits 1 whenever an adhoc tool fails and prints the tool's own exit
status on its `ProcessExecutionFailure` line;
the comparison reports that tool status as the Pants arm's exit status,
so a task that fails the same way in both arms matches.

### Probing tasks that must not run

`--probe` replaces execution for every selected task,
including the `manual` targets that are otherwise skipped,
with a probe that compares the command and environment each runner would start
and stops before any of it runs.
The comparison installs executable shims for the planned commands and every
`system_binary` named by the root `BUILD` into each copy's `node_modules/.bin`
folders.
Each shim records its command,
arguments,
working directory and environment as
JSON and exits 0 without running the real program;
a `--version` or `-Version` fingerprint probe is answered without recording.
The `bash` and `sh` shims instead run their body through the host bash in
restricted mode,
with `PATH` holding only the directory of probe shims,
so task-run's `bash -c <body> task-run` wrapper runs the task body and its
inner commands hit their own stand-ins while a command without one cannot run.
The handler records the caller's original `PATH` from the marker the shell shim
sets.
Because that bash is restricted,
a body that changes directory,
redirects output or names a command by path stops with an error instead of
running.
The `mise` shim runs a `mise run` task-run handover through the host mise with
only the probe shims on `PATH` so the task body's own command reaches its
stand-in,
while any other mise invocation is recorded and stops before it runs.
Commands that are only Pants' no-op wrapper (`node -e ''`) or its
`sandbox-setup.ts` setup are ignored,
and copy roots are replaced with `<COPY_ROOT>` before comparing.
When an arm captures the selected task's own planned command,
only commands matching that plan are compared,
so dependency runnables and a mise fanout script do not differ as commands;
Pants' shim directory and the copy's own `.cache` tool folders are removed
from `PATH`,
relative path values are resolved against the command's working directory,
and each remaining `PATH` entry is compared after replacing its copy root,
so an entry differing only by the copy's root is equal.
The report prints a `probed <spec>` line and one `probe difference:` line for
each difference in the command arguments or defined environment variable names,
never printing environment values;
a probe difference fails the comparison.
The defined environment is what the repository Mise configuration sets for the
task (`.config/mise/conf.d/` and its `mise.toml`) on the task-run side and the
target's `extra_env_vars` on the Pants side;
variables present in neither are reported on an `ambient-only environment` line
and do not count as a mismatch,
while a variable the task-run side defines that Pants does not pass still counts.
The comparison arms receive the copy's Mise environment values,
so a declared
`extra_env_vars` name resolves without the invoking shell;
relative values are resolved against the invocation working directory before
comparing.
A variable whose name holds `TOKEN`,
`SECRET`,
`KEY`,
`PASSWORD`,
`CREDENTIAL` or `AUTH` has no value printed,
and `.env.local.json` is never read.
A task body that runs entirely inside the runner without starting a command
has nothing to intercept and is reported as differing in command count.

### Naming changing fields to mask

A package,
or the repository root for root tasks,
may carry a
`pants-compare.json` file naming fields whose values change between two runs.
Path globs are repository-relative and support `**`,
`*` and `?`:

```jsonc
// package/<category>/<name>/pants-compare.json
{
  "maskFields": [
    {
      "paths": ["package/<category>/<name>/dist/report.json"],
      "fields": ["generatedAt"],
      "kind": "timestamp"
    },
    {
      "paths": ["package/<category>/<name>/dist/report.json"],
      "fields": ["id", "requestId"],
      "kind": "generated-id"
    },
    {
      "paths": ["package/<category>/<name>/dist/listing.txt"],
      "fields": ["*"],
      "kind": "listing-order"
    }
  ],
  "maskPaths": ["package/<category>/<name>/dist/pagefind/**"]
}
```

`maskFields` rules match files by `paths` and apply to one of three `kind`s:
`timestamp` and `generated-id` replace the scalar value after each named key or
const assignment with `<MASKED:kind>`;
`listing-order` sorts the top-level elements of a named bracketed array or
object value,
and with `fields` set to `*` sorts the file's lines.
`maskPaths` classifies differences at matching repository-relative paths as
`masked` without reading them,
which covers generated binary index files and generated file names.
A difference becomes `masked` only when the fields or paths named by the package
cover it;
an unmasked difference in the same file stays `real` and fails the comparison.
Masked differences are reported but do not fail,
and the timestamp classification runs first as before.

### Telling path and timestamp differences from real ones

Each arm's copy sits at a different absolute path,
so build tools may record
that path or the time of generation in otherwise equal outputs.
The comparison hashes every file before and after the task in both copies,
excluding `.cache` tool caches,
`.git`,
`node_modules`,
`.pants.d`,
Cargo's `target` build folder and Pants' `dist/codegen` export
materialization,
then compares the after states.
`.cache` is excluded because it holds tool caches such as TypeScript's
incremental build info,
which a sandboxed task writes inside its sandbox and a workspace task writes in
the checkout.
Cargo's `target` folder is excluded because its fingerprints,
incremental folders and some artifacts embed the copy's absolute path;
a Cargo task is compared by its exit status and by the files outside `target`.
For a differing text file under the classification size bound,
the task-run copy's absolute root and the Pants copy's absolute root are each replaced by
`<COPY_ROOT>`.
If the texts then match the difference is `absolute-path-only`.
Otherwise ISO 8601 and RFC 2822 timestamps,
date-only tokens and keyed numeric
`mtime`,
`timestamp`,
`builtAt`,
`generatedAt`,
`createdAt` and `updatedAt`
values are replaced by `<TIMESTAMP>` and compared again:
equality classifies the
difference as `timestamp-only` or `absolute-path-and-timestamp-only`.
Package masks are applied next and equality classifies the difference as
`masked`.
Anything still differing,
a binary or oversized file,
and a file present in
only one copy is `real`.
`path-only` and timestamp-only differences are reported but do not fail the
comparison;
real differences and status differences do.
The per-arm logs go to `--log-dir` when given.
While it runs,
the command prints one `progress <scope>: starting <spec>` line before
it prepares each task's fresh copies and one `progress <scope>: ...` line when
that task ends,
then the final report,
so a long comparison shows where it stands
and a stopped run names the last task it started.

## What a target carries

- Every `adhoc_tool` has `timeout=900` unless the task's own `timeout` field names
  a positive number of seconds or duration;
  a watch task gets 86400 seconds
  (one day) by default,
  because watch tasks run through `pants run` and must not
  be cut off at the short default.
- Every `system_binary` target probes its candidate with `--version`
  (except `ip`,
  which takes `-Version`),
  except `ffplay`,
  which takes `-version`,
  because Pants runs a candidate without arguments to test it and a tool that expects a subcommand
  exits non-zero;
  `sh` is probed with `-c true`,
  because Ubuntu's dash rejects `--version`.
  A host program whose every probe invocation exits nonzero
  (`dbus-monitor`,
  `dbus-send`,
  `gdbus`)
  gets no `system_binary` target:
  Pants skips every candidate whose probe fails,
  and the workspace task finds the program on `PATH`.
- Every target has `//:gitignore` in `execution_dependencies`.
  The root `BUILD`
  declares `files(name="gitignore", sources=[".gitignore"])`,
  so a sandbox sees the
  root ignore file that keeps tools from walking `node_modules/`.
- `depends` entries become Pants dependency addresses;
  cross-package `//package/<path>:<task>` entries resolve to the other package's target.
- Leading `NAME=VALUE` environment assignments before `mise run <task>` become
  `extra_env_vars` on the referenced inline target,
  including when fixed arguments follow `--`.
- Writers (formatters,
  committed-file generators,
  sync and fix tasks) run with
  `environment="workspace"` and `cache_scope="session"`,
  so they are never answered from the local store.
  Only the task body decides:
  a description or usage that names `--write` or `--fix`
  does not make a read-only default run a writer.
  A task whose package manifest declares `pants.tasks.<task>.outputs`
  is a writer too:
  its declared paths or globs are excluded from the package `:sources`
  and from the package invalidation entries,
  the task runs in the workspace with session scope and no invalidation list,
  and a sequence that runs a writer becomes a writer itself.
  The declaration covers tracked files a task rewrites in the checkout
  and a product file the task leaves in the package.
  Builds,
  watch builds,
  Cargo packages,
  OpenTofu packages,
  git-invoking tasks and `check:bundle` tasks also run in the workspace,
  with `cache_scope="success"` and
  `workspace_invalidation_sources` listing the package entries,
  workspace dependency entries and root configuration files they can read.
  OpenTofu packages run there because provider cache,
  lock file and state land in the checkout,
  git-invoking tasks run there because a sandbox has no Git metadata,
  `check:bundle` runs there because it reads Git metadata from the checkout,
  a sequence step resolves its workspace environment and declared dependencies
  from the task it names,
  and `check:bundle` also invalidates on `bundle/**` changes.
  Workspace invalidation sources list each Oxlint plugin's `src/**`,
  `package.json`,
  `tsconfig.json` and `rolldown.node.config.ts`
  rather than the whole plugin folder,
  so a plugin build that rewrites its own `dist/` does not retrigger itself.
  Their files stay where the checkout expects them,
  and an unchanged repeat is a Pants cache hit;
  an invalidated workspace hit does not restore deleted outputs.
  A task whose body writes the TypeScript build info into `.cache/typescript`,
  runs the Oxlint wrapper that builds the shared Oxlint config into the checkout,
  is a watch-build task,
  or reads outputs after a build dependency also runs in the workspace,
  and top-level `run` tasks run there with session scope so they read the
  checkout's Git and workspace and are never replayed from a cache.
  The generator records the workspace reason beside each target as
  `# Workspace: ...`.
  Workspace targets take no sandbox setup,
  manifest or `build_outputs`
  dependencies,
  and a Cargo build declares no `build_outputs` target because it writes
  `target/`,
  not `dist/`.
  A task whose body writes the TypeScript build info into `.cache/typescript`,
  runs the Oxlint wrapper that builds the shared Oxlint config into the checkout,
  is a watch-build task,
  or reads outputs after a build dependency also runs in the workspace.
  The generator records the workspace reason beside each target as
  `# Workspace: ...`.
  Other targets,
  including read-only tasks of packages with a `package.json`,
  run in the local sandbox with `cache_scope="success"`.
- A tracked `bundle/` folder is a build output:
  package `sources` excludes it,
  a `files(name="bundle", sources=["bundle/**"])` target holds it,
  sandboxed tasks depend on `:bundle`,
  and build targets neither read nor invalidate on it,
  so a workspace build that rewrites its bundle does not retrigger itself.
- A sandboxed task has no implicit `:build` dependency;
  dependencies come only from the mise `depends` entries.
  A leaf task that declares a dependency on its own `build` or `build:*` stays
  in the sandbox and receives both the named build target and `:build_outputs`,
  so it reads the built files without writing into the checkout.
  A task that depends on another package's build task,
  on its own build task when some build task of its package depends on another
  package's build task (whose generated files may land outside `dist`),
  or a sequence whose run array starts a build,
  still runs in the workspace,
  with session scope when its package declares that placement or when any
  sequence or array step starts a host program or a package script that runs one.
  A sandboxed task's package `build_outputs` target reads `dist/**`.
  A package whose `package.json` lists `dist` in `files` or `exports` also declares
  `build_outputs` when its build task is a plain Node script,
  so its sandboxed tasks receive the built files.
  Sandboxed tasks of packages with `package.json` run through
  `src/sandbox-setup.ts`,
  which creates the workspace and pnpm store
  `node_modules` links from `sandbox-deps.json` shipped in the root `BUILD`.
  The manifest records the store entries of the installed dependencies and is
  written by `write:builds` or `write:sandbox-deps`;
  `check:builds` reports it
  when it differs from the lock and installed store.
  `pants.toml` sets `pants_ignore_use_gitignore = false` and does not ignore `dist/`,
  because `:build_outputs` must see build outputs;
  `.*`,
  `node_modules/`,
  `target/` and the retired package folders stay ignored.
- Workspace dependency entries include `package.json` workspace links and
  Cargo `path` dependencies;
  a change to a dependency package invalidates both
  workspace and sandbox tasks that declare it.
- A package manifest may declare repository inputs and per-task placement in a
  `pants` table;
  a package without a `package.json` puts the same `inputs` and `tasks` fields
  in a `pants-tasks.json` sidecar at its root.
  `pants.inputs` lists repository-relative files or directories its tasks read
  outside the package;
  existing files become `:external_inputs_<package>`
  sources,
  sandboxed tasks depend on them,
  and workspace tasks invalidate on
  them.
  `pants.tasks.<task>` with `workspace: true` places that task in the checkout
  workspace with the reason `package declares this task runs in the workspace`;
  `session: true` gives it `cache_scope="session"`;
  `manual: true` adds `tags=["manual"]` so ordinary runs and comparisons skip it;
  `env: ["NAME_ONE", "NAME_TWO"]` adds each named environment variable to the
  task's `extra_env_vars` beside the names the generator finds in its shell body
  and host signals,
  passes through only a value the invoking shell already has,
  never reads `.env.local.json`,
  and refuses a name that is not a valid environment variable name with a
  message naming the task;
  a credential the package can read from `.env.local.json` with
  `@monochromatic-dev/env-local-json-core` is read in its program instead,
  and a passthrough name is declared only with its reason beside it;
  `binaries: ["ip", "ip6tables", ...]` declares the host programs that task
  runs,
  adding each as a root `system_binary` target and a `runnable_dependency`
  and placing the task in the workspace with session scope,
  alongside the generator's literal scan of task argv and package source.
  That scan ignores comments in the task's script language:
  `//` and `/* */`
  comments of an inline TypeScript body and `#` comments of a shell line,
  while real commands and quoted text stay part of the scan.
  A package uses these declarations instead of adding to the generator's fixed
  root configuration list.
  `outputs: ["questions/current.html", "questions/evidence/gboard-*"]`
  declares package-relative paths or globs the task writes in the checkout,
  marks the task as a writer,
  excludes the declared outputs from package `sources` and package invalidation entries,
  and refuses a non-list,
  non-string,
  absolute or parent-traversing entry with a message naming the task;
  a trailing slash means the folder's `**` files.
- `extra_env_vars` passes `PATH`,
  `HOME`,
  `CARGO_HOME` and `RUSTUP_HOME` from the
  invoking process,
  alongside the `MISE_*` variables and the task's `env` table.
  A `usage` spec's argument and flag defaults also become
  `usage_<name>` entries there,
  the variables mise supplies for them.
- `{{config_root}}` in a run body expands to a path relative to the task's
  Pants workdir,
  prefixed with `./` when needed so Node reads it as a relative module
  specifier instead of a package name.
- `dir` resolves `{{config_root}}`,
  sibling directories and repository-root paths to
  a Pants `workdir`;
  `env` tables become `extra_env_vars`;
  package-local `[vars]` and `{{vars.*}}` expand recursively.
- `run` arrays become ordered sequence targets,
  object `{ tasks = [...] }` entries
  become dependency groups,
  wildcards expand against the root or package task names,
  and fanout templates become dependency targets over their direct children.
  A sequence step naming a fanout whose children are argv or inline Node tasks
  runs each child after the previous step,
  with a barrier for parallel children,
  because Pants has no order between sibling dependencies.
- Root tasks are generated in the root `BUILD`.
  Repository-wide fanout tasks depend
  on every matching package target;
  a root task that cannot be expressed is named
  with its reason.
- A task that cannot be expressed gets an `adhoc_tool` target that throws an error
  containing the sentence saying why,
  an `# Unsupported:` comment in its `BUILD`
  file,
  and a line on standard error whenever the generator runs.
  No task is left
  out silently.
- Tasks whose `usage` spec takes arguments after `--` get a target for the
  no-argument case and a notice saying Pants cannot forward arguments;
  watch tasks get a notice saying the timeout ends them,
  with a one-day default
  timeout unless the task sets its own.

### Tasks that launch a desktop terminal through a library

`package/pi-plugin/ask-user-question`'s `verify:terminal` and
`verify:terminal:run`
launch the default terminal through `@monochromatic-dev/terminal-exec-cli`,
whose source and the task body name no display variable and no terminal binary.
The generator therefore emits `verify:terminal.run` as a sandbox target whose
`extra_env_vars` holds only the standard names and the `MISE_*` entries.
On a desktop the `task-run` arm inherits `WAYLAND_DISPLAY`,
`DISPLAY`,
`XDG_RUNTIME_DIR`,
`DBUS_SESSION_BUS_ADDRESS`,
`XDG_SESSION_TYPE` and `XDG_CURRENT_DESKTOP`;
the terminal opens and the answer helper connects.
The Pants arm strips those variables:
the terminal exits before the helper
connects,
`requestExternalAnswer` waits for an answer that never comes,
and the target's `timeout=900` ends the task with exit status 124.
In a container with no desktop both arms fail fast or both time out,
so the comparison matches there while a desktop run differs.

Declaring `binaries: ["odytty"]` under `pants.tasks` makes the target a host
tool in the workspace,
adds the system binary,
and copies the six host session variables,
because a declared display terminal marks the task as a Wayland task in
`package/monorepo-task/pants-build/src/plan.ts`.
`package/pi-plugin/ask-user-question` declares `odytty` for `verify:terminal`
and `verify:terminal:run`.

## Which generated files are committed

The root `BUILD` and the generated `BUILD` files of the packages cut over so far
are committed:
the pilot's `package/pi-shared/model-pool/BUILD`,
the TypeScript library packages under `package/<category>/core`
and the command-line tool packages
whose task comparison matched in wave 2,
`package/music-player/truepeak-core.bench`,
and these Pi plugins under `package/pi-plugin`,
whose wave 2 comparison matched `task-run` on every task in exit status and files:
`agent-settled-notification`,
`auto-mode`,
`bash-poke`,
`current-time-context`,
`refresh-before-load`,
`spawn`,
`statusline`,
`terminal-title`
and `thinking-default`.
These apps,
plugins in other categories,
forks and remaining TypeScript packages
also matched `task-run` on every task in exit status and files in wave 2:
`package/backup-path/cli`,
`package/deps-update/cli`,
`package/doodle-widget/app`,
`package/figma/kiwi`,
`package/figma/to-penpot`,
`package/intellij-plugin/islands-black`,
`package/ownership-marker/foreign-borrowed`,
`package/page-weight/cli`,
`package/rss/app`,
`package/scratch/parent`,
`package/syllable-break-demo/app`
and `package/wc/app`.
The lint,
config,
dependency-catalog,
Oxlint plugin and pnpm override packages
whose wave 2 comparison matched `task-run` on every task in exit status and files
are committed too:
`package/config/dprint`,
`package/config/lfs-r2-worker`,
`package/config/rolldown`,
`package/config/typescript`,
`package/css/core-edit`,
`package/dependency-catalog/cli-tighten`,
`package/dependency-catalog/core-pnpm`,
`package/dependency-catalog/core-rust`,
under `package/oxlint-plugin`:
`no-restricted-syntax`,
`shared`,
`stylistic`,
`test-import`,
`test-support`
and `tsdoc`,
and under `package/pnpm-override`:
`shim-katex`,
`shim-node-domexception`,
`shim-proper-lockfile`,
`shim-readable-stream`,
`shim-ungap-structured-clone`
and `stub-silent`.
The test fixture packages whose wave 2 comparison matched `task-run` on every
task in exit status and files are committed too:
`package/mutation-test/cli.fixture`,
and under `package/test-fixture`:
`css-imported`,
`css-imported-no-exports`,
`css-importing`,
`css-importing-filepath`,
`data-sequence`,
`effect-subject-toml-edit`,
`oxlint-no-restricted-syntax`,
`oxlint-stylistic`,
`oxlint-test-import`,
`oxlint-tsdoc`
and `toml-edit`.
The four pseudo-packages under `package/test-fixture/oxlint-test-import/case`
emit no tasks and no `BUILD` file because the generator mirrors the package
depth of the mise task list.
Several `lint-fixture` tasks exit 1 in both arms because their fixtures hold
deliberate lint errors;
the comparison matched their exit status and files.
The fuzz,
bench and conformance sidecars whose comparison matched `task-run`
on every task in exit status and files are committed too:
`package/css/core-edit.bench`,
`package/css/core-edit.conformance`,
`package/css/core-edit.fuzz`,
`package/fuzz/coverage-gate`,
`package/jsonc-edit/core-rust.bench`,
`package/jsonc-edit/core-ts.bench`,
`package/jsonc-edit/core-ts.fuzz`,
`package/logger/core.fuzz`,
`package/upstream-fork/conf.fuzz`,
`package/upstream-fork/make-asynchronous.fuzz`,
`package/upstream-fork/matcher.fuzz`,
`package/upstream-fork/p-limit.fuzz`,
`package/upstream-fork/p-map.fuzz`,
`package/upstream-fork/p-memoize.fuzz`,
`package/upstream-fork/pify.fuzz`
and `package/upstream-fork/quick-lru.fuzz`.
On the sized comparison container,
`package/logger/core.fuzz:fuzz` timed out after 90 seconds at the same two
scheduled-orchestration property checks in both arms,
and `package/upstream-fork/make-asynchronous.fuzz:fuzz` timed out at the
300 second comparison deadline in both arms after the first property file
ran for 270 seconds and the second property file had started;
their exit status and files agreed.
The packages cut over by the missing-inputs step are committed too:
`package/config/oxlint`
and `package/pi-plugin/cost-dismissal`.
Their manifests declare the sibling packages whose files their tests read,
so the Pants sandbox carries those files and the workspace invalidation
sources that depend on them.
The packages cut over by the declared inputs,
build dependency and task
placement step are committed too:
`package/pnpm-override/stub-throwing`
declares its two repository-root inputs in `pants.inputs`,
`package/oxlint-plugin/prefer-readonly-parameter-type`
declares the effect-subject fixture and statusline packages its unit tests read
and runs its build-dependent `test:unit` in the sandbox with `:build_outputs`,
and `package/fs-path/core`
declares its `test:unit` workspace and session placement.
The package cut over by the per-task placement and masked comparison
step is committed too:
`package/pi-plugin/neuralwatt`
declares `check:pi-default-limits` workspace and session placement,
depends on the listing package's `check:listing-recording` in the same
placement,
keeps `install:global` manual,
and masks the live listing's timestamp and order-changed generated and built
files in its `pants-compare.json`.
`package/nested-wayland-session/cli` is committed too:
its normal comparison matched `task-run` on every emitted task in exit status and files,
its build-context temporary files run on tmpfs for an overlay root,
and its `release` and `release:wait` targets stay manual with probes matching command,
arguments and environment
with nothing created or published.
`package/crate-release/cli` is committed too:
its release programs resolve their tools from the checkout's `.cache/chromapm-bin`
exposure directory and the system program directories instead of the runner's
`PATH`,
and its release tasks declare the repository Mise environment names.
The five host service packages are committed too:
`package/claude-cpu-cap/daemon`,
`package/garage-file-sync/linux-client`,
`package/plasma/systemtray-two-rows`,
`package/repository-link/check`
and `package/terminal-exec/cli`,
with their manual tasks,
environment names and repository inputs declared.
The packages cut over by the mutation,
hardware watcher and KWin step are
committed too:
`package/hardware-error/watch`
declares `since-boot` and `check:installed-unit` in the workspace with session
scope and matched all seven tasks,
and `package/mutation-test/cli`
declares `run` and `test:integration` in the workspace with session scope,
declares the fixture package in `pants.inputs`,
and matched all fifteen tasks.
On the root Beam guest its `test:unit` exits 1 in both arms because its podman
block-weight control expects the io controller,
and its `test:integration` exits 1 in both arms.
The packages cut over by the declared host programs,
configuration input and manual targets step are committed too:
`package/upstream-fork/conf`
declares `podman` for its container tasks,
marks `test:mutation` manual,
and orders its linting step before the type check so the build both read
finishes first;
it matched 14 compared tasks with 0 mismatched and skipped 1 manual target.
`package/music-player/readme-gallery`
declares `monochromatic-lint.config.jsonc` in `pants.inputs`,
runs `library` in the workspace with session scope,
and marks its capture,
avif and gallery targets manual;
it matched 7 compared tasks with 0 mismatched and skipped 4 manual targets.

The four packages of the remaining host-tool retry are committed too:
`package/codex-plugin/bash-limit` declares its repository document inputs and the
`codex` host program for `test:host`,
`package/rgffplay/cli` keeps `run` manual and declares `rg`,
`ffplay` and `xdg-user-dir` for `test:unit`,
`package/runtime-error/bun` keeps the eight `run:*` inspection tasks manual and
declares `bun` for `test:unit`,
and `package/pi-plugin/openai-fast` keeps `install:global`,
`verify:live` and `verify:installed` manual,
declares the repository Mise environment names for those three tasks,
and defines the live verification body once as the package
`verify_live_script` variable that `verify:installed` runs directly with
`PI_OPENAI_FAST_VERIFY_INSTALLED=1` in its task environment instead of a nested
`mise run`,
so all three manual probes match.

The six packages of the browser and GUI batch are committed too:
`package/browser-selector/desktop-app`,
`package/electron-infra/app-counter`,
`package/file-manager/app`,
`package/file-manager/variant-electron`,
`package/file-manager/variant-gtk-sticky`
and `package/file-manager/variant-qt`.
Each comparison matched `task-run` in exit status and files:
browser-selector compared 6 tasks,
app-counter 6,
variant-electron 5,
file-manager/app 5,
variant-gtk-sticky 6
and variant-qt 5.
`test:wayland` starts the repository compositor in both arms;
file-manager/variant-gtk-sticky exits 100 in both arms because the
comparison copy path is longer than a Unix socket path,
and variant-qt `test` times out on one QML probe in both arms under host load.
The two file-manager GTK `run` tasks now read `WAYLAND_DISPLAY` so the generator
passes the host session variables to their Pants targets.

The two container fuzz sidecars are committed too.
`package/upstream-fork/deepmerge-ts.fuzz` compared 24 tasks with
0 mismatched and 1 skipped manual task (`surface:install`):
`recall:report` runs in the workspace with session scope,
`fuzz` gets a one-day timeout for its unbounded campaign and timed out at the
comparison deadline in both arms,
and `fuzz:declared-types` and `recall:packaging` now refuse their missing
required arguments in the task body as mise already did.
The two declared-type corpus tasks differed only by copy paths.
`package/zfs/request-to-openzfs-kernel-device.fuzz` compared its 7 tasks with
0 mismatched after the guest installed `g++` and `cargo-fuzz`:
all seven tasks exit 0 in both arms,
and its new package manifest declares podman for `build` and `smoke` with
workspace and session scope.
Neither package needed a comparison mask.

The configuration and catalog packages are recorded as follows.
`package/config/opensnitch-ebpf-module-rebuild` is committed:
its 12-task comparison matched with 0 mismatched before the merge,
and its targeted rerun of `buildAndTest`,
`test:unit` and `control:container`
matched 3 compared with 0 mismatched after it.
`buildAndTest` and `test:unit` exit 1 in both arms because the fixture refuses
the Beam guest's root user,
and `control:container` exits 0 in both arms.
`package/dependency-catalog/cli-tighten.matrix` is committed:
its 6-task comparison matched with 0 mismatched before the merge,
and `test:matrix` matched 1 compared with 0 mismatched after it,
exiting 1 in both arms because the `/repo` container has no shared pnpm store
mount and resolves no `nano-spawn`.
`package/env-local-json/core` is committed:
its 14-task comparison matched with 0 mismatched after the merge,
with `watch:build*` timing out in both arms and `test:container` exiting 1 in
both arms;
`test:unit` and `buildAndTest` exit 0 in both arms after the no-output fixture
control stopped depending on a shell loop finishing inside its 500 ms window.
`package/config/pnpr` stays on `task-run` with its declarations and no committed
`BUILD`:
its 14 normal tasks matched with 0 mismatched and its four manual tasks
were skipped;
its `--probe` comparison had all 4 manual tasks probed and mismatched.
`publish`,
`publish:dry-run` and `build:image` each had 2 probe differences
(`start:image` had 4):
the task-run arm wraps commands in `bash -c ... task-run`
or an inline script where Pants runs the command directly,
and the arms differ in runner and ambient environment names including `PATH`,
`MISE_*`,
`TASK_*`,
`_PANTS_*` and `__PANTS_*`.
It waits on a comparison that probes only the selected task's command and
variables,
or a generator that matches task-run's command and environment shape.

The packages cut over by the application container step are committed too:
`package/ide/app`,
`package/music-player/desktop-app`,
`package/search-shadow/cli`
and `package/terminal/app`.
Their comparisons matched `task-run` on every deterministic task run for each,
the release and credential targets are tagged `manual` and probed without
creating anything,
and the GUI,
host-tool and nested compositor targets use the host-tool route.
`package/terminal/app` and `package/ide/app` now call `mise run` instead of
`task-run` from their task mirrors.

The package cut over by the declared workspace outputs step is committed too:
`package/kwin/key-helper`.
Its comparison matched 15 compared tasks with 0 unsupported and 0 mismatched:
`build:generate` declares `kwin-script/contents/code/main.js` and `sea` declares
`key-helper-service` as outputs,
so both run as workspace session writers with those paths excluded from package
sources and invalidation entries;
`lint` runs `build:js:node`,
`lint:oxlint` and `lint:types` in order in the
workspace;
`test:unit` runs from the root `.gitignore` without repository Git metadata;
`sea` and `binary` leave the same `key-helper-service` product in the package
with its path masked in `pants-compare.json`;
the manual `run`,
`run:dev` and `install` targets stay tagged manual.
Its `--probe --only run:dev` probe records
`mise watch -w src -r -- node src/index.ts` in both arms and differs in the
environment names `FORBIDDEN_STRINGS_RULES`,
`PNPM_CONFIG_STORE_DIR`,
`SLINT_EMIT_DEBUG_INFO` and `SLINT_ENABLE_EXPERIMENTAL_FEATURES`,
the root Mise variables the package manifest does not declare.

The package cut over by the declared outputs mechanism for the design pages
is committed too:
`package/music-player/design`.
Its comparison matched 61 compared tasks with 0 unsupported and 0 mismatched:
every generated question page and the Gboard evidence files are declared
outputs of their build and verify tasks,
so those tasks run as workspace session writers with the output paths excluded
from package sources and invalidation entries;
the browser and image tools resolve through
`//:agent-browser`,
`//:fc-match` and
`//:magick` system binary targets;
`evidence:gboard` exits 1 in both arms because
`MUSIC_PLAYER_GBOARD_INPUT` is unset;
and a focused rerun of `test:offline-pages:render` with a short home folder
matched 1 compared task with 0 differing files,
after the full run's long container home made its browser session socket path
exceed the limit in both arms.

The shared TypeScript library packages whose wave 2 comparison matched
`task-run` on every task in exit status and files are committed too:
`package/agent-harness-shared/advisor`,
`package/agent-harness-shared/current-time-context`,
`package/agent-harness-shared/model-selection`,
`package/agent-harness-shared/session-discovery`,
`package/agent-harness-shared/shell-command-analyzer`,
`package/agent-harness-shared/terminal-title`,
`package/agent-harness-shared/text-scan`,
`package/agent-harness-shared/truncate`,
`package/agent-harness-shared/usage-projection`,
`package/dsh-plugin/advisor`,
`package/dsh-plugin/cost-dismissal`,
`package/kv-store/memoize`,
`package/llm/llm-type`,
`package/mcp/stdio`,
`package/pi-shared/extension-verification`,
`package/pi-shared/model-review`,
`package/search-fetch/pi-plugin`,
`package/test-harness/core-diagnostic`,
`package/test-harness/core-sandbox`,
`package/wg/core-allowedips`
and `package/zip-writer/core`.
The other generated package `BUILD` files are not committed until their
package is cut over and its tasks match under both runners.
`package/music-player/truepeak-core` is not committed yet:
`bench:cache` differs in exit status only,
with `task-run` exit 100 and Pants exit 1,
no differing files,
and both arms panicking at
`package/music-player/truepeak-core/src/cache_tests.rs`
because `CACHE_BENCH_DIR` is unset;
its other tasks matched.

The other packages under `package/pi-plugin` are not committed yet.
`advisor`,
`ask-user-question`,
`goal`,
`guardrail`,
`model-retirement`,
`qwen-token-plan-individual`
and `rate-limit-fallback` stay on `task-run` under wave 2's allowance
for a plugin whose tasks start Pi,
a container or another host tool:
`advisor`'s and `model-retirement`'s `verify:host`,
`goal`'s and `guardrail`'s `verify:pi-runtime`,
`ask-user-question`'s `verify:terminal`,
`qwen-token-plan-individual`'s `verify:host` and `install:global`,
and `rate-limit-fallback`'s `verify:quota-deadline`
start a real Pi or the default terminal.

The wave 2 lint,
config,
catalog,
Oxlint plugin and pnpm override packages left
on `task-run` are:

- `package/config/pnpr`:
  its 14 normal tasks matched with 0 mismatched and its four manual tasks were
  skipped;
  its `--probe` comparison had all 4 manual tasks probed and mismatched
  in command shape and runner and ambient environment names.
- `package/config/tofu`:
  `test:hosts-resolver:network` writes `src/cache_resolved_hosts.json`,
  a gitignored cache of live DNS answers whose contents differ between the two
  compared copies.

The other wave 2 apps,
forks and remaining TypeScript packages stay on
`task-run` under wave 2's allowance for tasks that start a container,
VM,
browser or another host tool,
or because their task output is
non-deterministic:

- `package/claude-cpu-cap/daemon`:
  `install` writes `~/.local/share/claude-cpu-cap/daemon` and runs its start check,
  and `check:installed-unit` reads
  `~/.config/systemd/user/claude-cpu-watch.service`.
  Its normal comparison read 0 mismatched,
  with `test:unit`,
  `buildAndTest` and `check:installed-unit` exiting 1 in both arms,
  and the `install` probe differs in command and environment:
  the `task-run` arm's mise build dependency records its fanout node script
  while Pants records `rolldown`,
  and the arms differ in runner and ambient environment names,
  `PATH` included.
  It needs `install` manual,
  workspace and session,
  and `check:installed-unit` workspace and session.
- `package/cloudflare-worker/rand`:
  `deploy` and `deploy:dry-run` start Wrangler;
  `deploy` needs a Cloudflare login.
- `package/done/app`:
  `dev` runs `dev:llama`,
  which starts `llama-server`,
  and `dev:site`;
  `serve:site` starts the site server.
  Its four server and llama tasks
  (`serve:site`,
  `dev:site`,
  `dev` and `dev:llama`)
  are declared manual,
  workspace and session with `timeout = "24h"`,
  `dev:site` declares `mise` and `dev:llama` declares `llama-server`,
  and the address-source unit test reads
  `package/done/variant-postcss/src` declared in `pants.inputs`.
  Its normal comparison read 0 mismatched,
  with `watch:build*` ending at the comparison deadline in both arms
  and `test:unit` passing in both.
  Its four probes differ in runner and ambient environment names
  (`PATH`,
  `MISE_*`,
  `__MISE_*`,
  `_PANTS_*`,
  `__PANTS_*` and the host's variables),
  and `dev:site`'s `task-run` arm records the mise handover command
  instead of `mise watch --watch src --restart serve:site`.
  It waits on a comparison that compares only the selected task's command and
  the variables it reads,
  or a generator change passing the same environment and dependency commands for
  both.
- `package/done/variant-postcss`:
  `dev`,
  `dev:llama` and `dev:site` start `llama-server` or the site server,
  and `serve:site` starts the site server.
  Its four server and llama tasks are declared manual,
  workspace and session with `timeout = "24h"`,
  `dev:site` declares `mise` and `dev:llama` declares `llama-server`,
  and the address-source unit test reads
  `package/done/app/src` declared in `pants.inputs`.
  Its normal comparison read 0 mismatched,
  with `watch:build*` ending at the comparison deadline in both arms
  and `test:unit` passing in both.
  Its four probes differ in the same runner and ambient environment names
  as `package/done/app`,
  and `dev:site`'s `task-run` arm records the mise handover command
  instead of `mise watch --watch src --restart serve:site`.
- `package/garage-file-sync/linux-client`:
  `install` and `check:installed` write and read `~/.config`.
  Its normal comparison read 0 mismatched,
  with `check:installed` exiting 1 in both arms,
  and the `install` probe differs only in runner and ambient environment names
  (`PATH`,
  `MISE_*`,
  `TASK_*`,
  `__MISE_*`,
  `__PANTS_*` and the host's variables).
  It needs `install` manual,
  workspace and session,
  and `check:installed` workspace and session.
- `package/mutation-test/cli-cargo-mutants`: 
  the manual `campaign:parallel` and `campaign:gate-slot` tasks declare
  `MUT_ROOT`,
  `GATE_SLOT_COUNT` and `GATE_SLOT_DIRECTORY` passthrough,
  are probed and differ in `PATH`,
  `MISE_*` and ambient Beam variables;
  the other five tasks matched,
  with `test:unit` exiting 1 in both arms on the
  Beam guest.
- `package/music-player/desktop-app`:
  `image`,
  `image:windows-gnu`,
  `build:container`,
  `lint:clippy:container`,
  `test:container`,
  `test:alpine`,
  `verify:container`,
  `build:windows-gnu`,
  `test:windows-gnu`,
  `gen:icons` and `sign:windows` start podman containers;
  `build`,
  `build:debug`,
  `lint`,
  `lint:clippy`,
  `format:clippy` and `test`
  fall back to that container;
  `test:e2e` starts the nested Wayland compositor,
  PipeWire and the app;
  `run`,
  `run-quick`,
  `run-debug` and `mcp` start the app on the host;
  `notices`,
  `gen:fixtures`,
  `screenshot` and `lint:slint` call host tools;
  and `bundle:macos`,
  `sign:macos`,
  `notarize:macos` and `verify:signing`
  need macOS or Windows artifacts and credentials.
- `package/pi-shared/subagent-driver`:
  its tasks start and stop Pi runs in systemd user units,
  list process and unit state,
  handle worktrees,
  write briefs and read remote machine listings;
  its 28 tasks that touch running Pi runs,
  systemd units,
  worktrees,
  briefs or rented machines are declared manual,
  workspace and session,
  with the programs they run outside this package declared as `binaries`,
  `test:unit` is declared workspace and session with
  `sops`,
  `age` and `age-keygen` because it reads the checkout's `.git` and runs
  those fixtures,
  and the manifest declares `package/git-policy/cli/src` and its README in
  `pants.inputs` for the wrapper-source test.
  Its normal comparison read 0 mismatched;
  many deterministic helpers (including
  `check-a-start-after-a-merge-to-the-drivers-source`,
  `list-processes-whose-command-line-holds-text` and
  `list-running-units-whose-worktree-is-gone`),
  `test:unit` and `buildAndTest` exit 1 in both arms on the Beam guest
  with 0 differing files,
  and `format:dprint` needed the locked `dprint` on the guest.
  Its 28 manual probes match in command and differ in runner and ambient
  environment names (`PATH`,
  `MISE_*`,
  `__MISE_*`,
  `_PANTS_*`,
  `__PANTS_*` and the host's variables).
  It waits on the same comparison change as the two Done packages.
- `package/plasma/systemtray-two-rows`:
  `install` and `uninstall` call `qdbus6` against plasmashell and write
  `~/.local/share/plasma/plasmoids`.
  Its normal comparison read 0 mismatched,
  and each manual task's probe differs only in runner and ambient environment names,
  `_PANTS_SHIM_ROOT` included.
  It needs both tasks manual,
  workspace and session with `binaries: ["qdbus6"]`.
- `package/upstream-fork/make-asynchronous`,
  `package/upstream-fork/matcher`,
  `package/upstream-fork/p-limit`,
  `package/upstream-fork/p-map`,
  `package/upstream-fork/p-memoize`,
  `package/upstream-fork/pify`
  and `package/upstream-fork/quick-lru`:
  `test:mutation` starts a podman container through the mutation-test CLI.
- `package/repository-link/check`:
  `install:outside-repository` copies built binaries to a data folder outside the repository,
  and the unit tests spawn the built binaries and read
  `package/git-policy/cli/src/repository_link_check/repository_link_shared_table.json`.
  Its normal comparison read 0 mismatched with that file in `pants.inputs`
  and `test:unit` in the workspace with session scope,
  and the manual install probe differs only in runner and ambient environment names.
  It needs that input,
  that placement and `install:outside-repository` manual,
  workspace and session.
- `package/terminal-exec/cli`:
  `install` writes the built launcher into `~/.local/bin` or updates an existing copy.
  Its normal comparison read 0 mismatched,
  with `run` exiting 1 in both arms and the three watch tasks timing out in both,
  and the `install` probe differs in command and environment:
  the `task-run` arm's mise build dependency records its fanout node script
  while Pants records `rolldown`,
  and the arms differ in runner and ambient environment names,
  `PATH` included.
  It needs `install` manual,
  workspace and session.
- `package/typeface/aquaticat`:
  `build` and `build:font` run opentype.js,
  which stamps `head.created` and `head.modified` from the current time,
  so two builds produce different OTF and WOFF2 bytes,
  and `buildAndLint:types` runs the font build too;
  its sandboxed `test:unit` passes on both runners with the `build_outputs` fix.
- `package/agent-harness-shared/neuralwatt-listing`:
  `generate:listing-recording` reads the live Neuralwatt listing into
  Git-ignored `src/generated`,
  so the two comparison arms fetch at different instants and their recording
  modules and bundles differ.
- `package/agent-harness-shared/qwen-token-plan-individual-listing`:
  `build:generate` writes Git-ignored `src/generated/pi-owned-model-facts.ts`;
  fresh comparison copies lack the facts for later lint and test tasks,
  `build`,
  `buildAndLint:types`,
  `buildAndTest` and `refresh-snapshot` hit the
  Pants timeout,
  and `lint` differs in the shared Oxlint config output.
- `package/caught-value/core`:
  `test:unit` forwards test file paths to
  `package/test-harness/core:test:unit` after `--`,
  which the generator cannot express and marks unsupported,
  and `buildAndTest` exits 1 under Pants and 0 under task-run.
- `package/container-limit/core`:
  `test:unit` fails in both runners because
  `src/container-start-sites.unit.test.ts` expects 179 ledger entries with one
  duplicate and misses 11 tracked files naming podman or docker;
  the earlier wave's reason is not gone.
- `package/dsh-plugin/neuralwatt`:
  `build:js:node` and `watch:build:js:node` depend on
  `neuralwatt-listing:generate:listing-recording`,
  whose live read differs between the two comparison arms and writes into the
  dependency package.
- `package/dsh-plugin/qwen-token-plan-individual`:
  `build:js:node` fails in a fresh copy without the Git-ignored generated
  listing facts,
  and `lint` differs in 20 shared Oxlint config files because `lint:types`
  fails before the fanout's `lint:oxlint` sibling writes the config under
  Pants while task-run finishes it.
- `package/jsonc-edit/core-ts`:
  `test:mutation` starts a podman container through the mutation-test CLI.
  Its normal comparison read 0 mismatched,
  and with `test:mutation` tagged manual its probe matches the command and
  differs in the environment variables Mise and Pants add
  (`FORBIDDEN_STRINGS_RULES`,
  `HOSTNAME`,
  the `MISE_*` bookkeeping names,
  `PATH`,
  `PNPM_CONFIG_STORE_DIR`,
  the two `SLINT_*` names,
  `__MISE_DIFF`,
  `container`,
  `_PANTS_SHIM_ROOT` and `__PANTS_WORKSPACE_INVALIDATION_SOURCES_HASH`).
  It needs `test:mutation` manual.
- `package/search-fetch/core`:
  `test:unit` fails in both runners because the guest lacks `sops` and `age`;
  the earlier wave's reason is not gone.
- `package/test-harness/core`:
  `test:browser` starts `podman run` with the Playwright image.
  Its normal comparison read 0 mismatched,
  though `test:unit` and `buildAndTest` exit 1 in both arms on their
  concurrency timing assertion in the comparison container;
  with `test:browser` tagged manual its probe matches the browser target's
  command and its two bundling dependencies and differs in the same Mise and
  Pants environment names as `package/jsonc-edit/core-ts` above.
  It needs `test:browser` manual.
- `package/test-harness/core-expect`:
  `test:unit` fails in both runners on the two-size timing harness's
  `base thread CPU time timing 0 ms` floor,
  and `buildAndTest` exits 1 under task-run and 0 under Pants in fresh copies.
- `package/toml-edit/core`:
  `test:mutation` starts a podman container through the mutation-test CLI.
  Its normal comparison read 0 mismatched with
  `package/test-fixture/toml-edit/src` in `pants.inputs`,
  and with `test:mutation` tagged manual its probe differs in command because
  the `task.ts` body's shared prelude differs from the `mise.toml` body the
  Pants target expands,
  and in the environment variables `HOSTNAME`,
  `MISE_CONFIG_ROOT`,
  `MISE_MONOREPO_ROOT`,
  `MISE_TASK_NAME`,
  `MISE_TRUSTED_CONFIG_PATHS`,
  `PATH`,
  `TASK_AVAILABLE_PROCESSORS`,
  `TASK_PACKAGE_PATH`,
  `TASK_REPO_ROOT`,
  `usage_args`,
  `_PANTS_SHIM_ROOT`,
  `__PANTS_WORKSPACE_INVALIDATION_SOURCES_HASH` and `container`.
  It needs `test:mutation` manual and the fixture input.

These fuzz and conformance sidecars stay on `task-run`:

- `package/jsonc-edit/core-ts.conformance`:
  `test:shared-fixtures` reads
  `package/jsonc-edit/core-rust/fixtures/jsonc-conformance.json`,
  which is outside its package and not declared as a workspace dependency;
  the Pants sandbox fails with `ENOENT` while `task-run` passes.
- `package/toml-edit/core.conformance`:
  `test:conformance` builds the runtime package through
  `package/monorepo-task/cli/src/run.ts`,
  which the package's `package.json`
  does not declare;
  the Pants sandbox stops with `MODULE_NOT_FOUND` before `toml-test` starts,
  while the `task-run` arm reaches `toml-test` and exits 1 on its test
  failures.
- `package/toml-edit/core.fuzz`:
  its property test files read shared fixtures outside the package;
  the Pants sandbox lacks them and fails with
  `fc.constantFrom expects at least one parameter`,
  while `task-run` passes.
- `package/jsonc-edit/core-rust.fuzz` and
  `package/xml-edit/core-rust.fuzz`:
  `smoke` runs in the Pants workspace environment because the package is
  Cargo,
  and libFuzzer writes new `corpus/` files into the checkout,
  so Pants retries `Filesystem changed during run` until the deadline
  while `task-run` writes the corpus files and passes;
  their `run` task is unsupported because `{{ target }}` is not a Pants
  build-time variable.
- `package/forbidden-strings/core.fuzz`:
  its `smoke` task is the same workspace Cargo fuzz script that writes
  `corpus/` into the checkout,
  so it stays with the other two Rust fuzz
  sidecars.
- `package/forbidden-strings/cli.fuzz`:
  `lint:clippy:container` and `smoke:embedding:container` start podman
  containers.
- `package/linter/monochromatic-lint.fuzz`:
  `build` and `smoke` start podman containers.
- `package/forbidden-strings/core.bench`:
  its comparison did not complete in the sized container;
  the `run` benchmark task finished in the `task-run` arm and exceeded the
  300 second comparison deadline in the Pants arm,
  so the package stays on `task-run` until it is compared on the host.

## The two Android packages still on `task-run`

These packages have no committed `BUILD` file because their comparisons did not
reach 0 mismatched.
Their declarations are committed:
`package/music-player/android-app/package.json` marks `test:instrumented` and
`test:instrumented:device` manual alongside the generator's manual
`install`,
`build:release` and `run:release` targets.

- `package/linter/kotlin`:
  the generator emits its tasks and tags the Maven Central publish and
  verification tasks manual.
  Its `--probe` comparison had 8 probed and 8 mismatched.
  Its normal comparison also mismatched after the locked Android SDK and JDK
  were installed:
  every shell task failed in the Pants arm before Gradle started,
  because the root `system_binary` target for `sh` probes candidates with
  `--version`,
  which dash refuses with exit 2,
  so Pants skipped `/usr/bin/sh` and `/bin/sh` and exited 1,
  while the task-run arm exited 0 and wrote the Gradle build files.
  Probe mode finds these command differences:
  task-run runs a string body as `bash -c <body> task-run`,
  while the generator emits `sh -c <body>`;
  task-run wraps an inline Node body in its prelude and block,
  which the Pants target omits;
  the detekt argument reads `src/main/kotlin` in `task.ts` and
  `./src/main/kotlin` from the expanded `{{config_root}}`;
  and `verify:central`,
  which has no `task.ts` entry,
  hands over to `mise`,
  so its command and environment carry mise's variables.
  The environments also differ in every task:
  the task-run arm inherits the process environment,
  adds `TASK_REPO_ROOT`,
  `TASK_PACKAGE_PATH`,
  `TASK_AVAILABLE_PROCESSORS` and its node_modules `PATH`,
  while the Pants target gets only its declared environment names plus
  `MISE_CONFIG_ROOT`,
  `MISE_MONOREPO_ROOT`,
  `MISE_TASK_NAME`,
  `__PANTS_WORKSPACE_INVALIDATION_SOURCES_HASH` and sometimes
  `_PANTS_SHIM_ROOT`.
- `package/music-player/android-app`:
  the generator emits all its tasks in the workspace with session scope and the
  Android environment.
  Its `--probe` comparison had 16 probed and 16 mismatched,
  and its normal comparison of `lint:detekt` failed the same shell startup in
  the Pants arm.
  The probe differences are the same `bash -c <body> task-run` against
  `sh -c <body>` shell form,
  the task-run wrapper around run-array and simple `node` commands,
  the omitted Node prelude and block wrapper,
  the expanded `{{config_root}}` text (`./app/src` against
  `$TASK_REPO_ROOT/$TASK_PACKAGE_PATH/app/src`),
  the `mise` handover of `test:heading` with its `MISE_*` variables and
  `sh -o errexit -c` form,
  and the same environment differences,
  with `usage_class` on
  `test:instrumented:device`.
  A rerun needs a generator that matches task-run's shell argv,
  Node prelude and `{{config_root}}` spelling,
  a `sh` fingerprint dash accepts,
  and either a comparison that ignores runner-scaffolding variables or a
  generator that passes the environment task-run gives.

## The rented-machine packages still on `task-run`

These packages have their Pants declarations committed and no committed `BUILD` file,
because their normal tasks matched `task-run` but each manual task's probe differs
in runner and ambient environment names.

- `package/mvm/cli`:
  its normal comparison read 0 mismatched for 15 tasks,
  with `run`,
  `test:unit` and `buildAndTest` exiting 1 in both arms,
  `scan:branch` exiting 2 in both arms,
  and the three watch tasks timing out in both arms;
  the manual `test:hetzner` and `test:ovh` tasks were skipped.
  The manifest declares `test:hetzner` and `test:ovh` manual with
  `binaries: ["scp", "ssh", "ssh-keygen"]`,
  and `scan:branch` workspace and session.
  The two manual tasks' probes had 4 differences each:
  the task-run arm's mise build dependency records its node fanout script
  while Pants records `rolldown`,
  and the arms differ in runner and ambient environment names,
  `FORBIDDEN_STRINGS_RULES`,
  `HOSTNAME`,
  the `MISE_*` names,
  `PATH`,
  `PNPM_CONFIG_STORE_DIR`,
  `PNPM_STORE_DIR`,
  the two `SLINT_*` names,
  `_PANTS_SHIM_ROOT`,
  `__MISE_DIFF`,
  `__PANTS_WORKSPACE_INVALIDATION_SOURCES_HASH` and `container` included.
  It needs a comparison that compares only the selected task's command and the
  variables it reads,
  or a generator that passes the same environment and dependency commands for both.
- `package/vm-builder/cli`:
  its normal comparison read 0 mismatched for 13 tasks,
  with the three watch tasks timing out in both arms
  and the manual `run`,
  `image:build`,
  `image:check`,
  `import` and `push` tasks skipped.
  The manifest declares those five tasks manual,
  workspace and session,
  declares `run` binaries `flatpak`,
  `podman`,
  `sudo` and `virsh`,
  `image:build` and `image:check` binaries `podman` and `sudo`,
  `import` binaries `flatpak`,
  `sudo` and `virsh`,
  `push` binaries `cosign`,
  `podman` and `sudo`,
  and `pants.inputs` names `package/config/dotfiles/odytty`,
  `package/config/dotfiles/kdeglobals` and
  `package/config/dotfiles/xdg-terminals.list`,
  which the image build copies.
  All five manual probes matched on command and differed only in environment:
  `FORBIDDEN_STRINGS_RULES`,
  `HOSTNAME`,
  the `MISE_*` names,
  `PATH`,
  `PNPM_CONFIG_STORE_DIR`,
  `PNPM_STORE_DIR`,
  the two `SLINT_*` names,
  `_PANTS_SHIM_ROOT`,
  `__MISE_DIFF`,
  `container` and,
  for every task except `run`,
  `__PANTS_WORKSPACE_INVALIDATION_SOURCES_HASH`.
  It needs the same comparison or generator change as `package/mvm/cli`.
- `package/vmsync/cli`:
  its normal comparison read 0 mismatched for 14 tasks,
  with `run`,
  `test:unit` and `buildAndTest` exiting 1 in both arms,
  the three watch tasks timing out in both arms,
  and the manual `test:e2e` task skipped.
  The manifest declares `test:e2e` manual,
  workspace and session,
  with `binaries: ["flatpak", "qemu-img", "systemd-run", "virsh"]`.
  Its probe matched on both commands,
  `node src/lifecycle.expensive.unit.test.ts` and its `rolldown` build dependency,
  and differed only in environment:
  `FORBIDDEN_STRINGS_RULES`,
  `HOSTNAME`,
  the `MISE_*` names,
  `PATH`,
  `PNPM_CONFIG_STORE_DIR`,
  `PNPM_STORE_DIR`,
  the two `SLINT_*` names,
  `_PANTS_SHIM_ROOT`,
  `__MISE_DIFF`,
  `container` and `__PANTS_WORKSPACE_INVALIDATION_SOURCES_HASH`.
  It needs the same comparison or generator change as `package/mvm/cli`.

## Packages of the second browser, emulator and media step still on `task-run`

`package/ssg/aquati.cat` stays on `task-run`
because the probe comparison of its publish targets still differs;
the generator source is not this step's to change.
Its `BUILD` file is not committed.

- `package/ssg/aquati.cat`:
  its 25 non-manual tasks matched with 0 mismatched and 8 manual targets were
  skipped,
  and its `publish:*` targets are manual.
  `compare --probe --only 'publish:*'` on the five manual publish targets had
  5 probed and 5 mismatched:
  both arms record the same `node publish/<task>.ts` command,
  and each differs in the environment names `FORBIDDEN_STRINGS_RULES`,
  `PATH`,
  `PNPM_CONFIG_STORE_DIR`,
  `SLINT_EMIT_DEBUG_INFO` and `SLINT_ENABLE_EXPERIMENTAL_FEATURES`,
  the four root Mise variables the package manifest does not declare and the
  ancestor `node_modules/.bin` PATH entries task-run adds;
  its `pants-compare.json` masks `dist/pagefind/**`.

## Why not file-enforcer

`file-enforcer` is a generic rule engine (`concat`,
`split-lines`,
`mirror`,
`toml-keys`,
`json-keys`,
`publish-exports`,
`mise-path-list`,
`rust-catalog`,
`browserslist`).
Its rules plan literal text from known inputs;
none reads mise
`extends`,
templates,
package-local variables and the task graph to run a command.
Adding that kind would move the whole generator into the Rust rule engine without
reusing any existing rule,
so the generator owns its two commands and
`file-enforcer` stays the owner of the files its existing rules plan.

## Lint suppressions

The source files carry scoped `/* oxlint-disable ... */` directives for generator
boundaries whose code shape follows one pass over untyped TOML decoded by the
repository parser:
`no-sync`,
`no-regex`,
`no-nullish-union`,
`no-unsafe-type-assertion`,
`no-function-root-let`,
`prefer-named-capture-group`,
`prefer-destructuring`,
`no-magic-numbers`,
`strict-boolean-expressions`,
`init-declarations`,
`catch-binding`,
`no-unused-expressions`,
`require-returns-check`,
`require-param`,
`check-param-names`,
`require-example`,
`max-lines`,
`prefer-describe-function-ref-name`,
`no-immediate-mutation`,
`no-await-in-loop`,
`promise/avoid-new` and `unicorn/no-array-sort`.
Each directive names its scope;
the linter's forbidden-suppression rules (`require-tsdoc`,
`prefer-readonly-parameter-types`,
`require-destructured-params`,
`no-arrow-function`) are not suppressed:
their requirements are met directly in the source.

Checked by the package's unit tests,
`lint:types` and `lint:oxlint`,
and by running
the generator on the full corpus and checking its written files in the measured
container.
The fresh-checkout write measured 0.71 to 1.60 seconds and the 258
BUILD files take 12.7 MB raw and 336 KiB packed in Git.
The decision of 2026-12-17 records that a generated `BUILD` file is committed
when its package is cut over.
Status:
unapproved and non-final,
written by the round of 2026-12-17 and updated by the wave 2 round of 2026-12-18,
the comparison probe,
mask and manual-skip round of 2026-12-18,
the generator gaps round of 2026-12-18,
and the runner comparison progress,
snapshot and terminal diagnosis round of
2026-12-18,
the task-comment host-scan round of 2026-12-18,
the browser batch round of 2026-12-18,
the host service install packages round of 2026-12-18,
the test harness and edit libraries round of 2026-12-18,
the Android packages round of 2026-12-19,
the container fuzz batch round of 2026-12-18,
the development servers and subagent driver round of 2026-12-19,
the rented-machine batch round of 2026-12-19,
the defined-environment probe round of 2026-12-19,
the configuration and catalog batch round of 2026-12-19
and the probe shell and mise handover round of 2026-12-19;
no other-vendor review has read it,
and it cites no owner acceptance.
