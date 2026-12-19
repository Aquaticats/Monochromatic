# Monorepo task CLI

Runs the repository's existing task definitions in CI,
where Mise is not installed.
The task-system replacement remains a separate proposal in
[`doc/planning/task-slice-pants-migration.md`](../../../doc/planning/task-slice-pants-migration.md).

## Execution

Use `task-run //package/<category>/<name>:<task>` or a root task name.
The source entry used by GitHub Actions is `src/run.ts`;
the published command is `dist/final/node/run.mjs`.
A task's `PATH` adds the `node_modules/.bin` of each existing `node_modules`
folder from its working directory up to the repository root;
ancestor folders with no `node_modules` add nothing.

## The checkout command

The `node` row of `chromapm.plan.jsonc` runs `src/install-task-run.ts` after every install.
That script strips the types from `src/task-run-launcher.ts`,
then writes the result,
executable,
as `.cache/chromapm-bin/task-run` in the checkout the install runs in.
The file is a regular file rather than a symbolic link,
because the exposure farm removes symbolic links no lock row declares;
a regular file survives the next install,
and is copied with `.cache` into a new worktree.

The launcher finds the checkout from the caller's working folder,
and imports that checkout's `src/run.ts`.
It therefore runs the tasks and the source of the checkout it is called in,
from any folder of that checkout.
A checkout whose `src/mise-handover.ts` is missing,
as in a branch from before this launcher,
keeps the installed checkout's source,
while still reading its own root tasks.
It never reads `dist/final/node/run.mjs`,
so a checkout whose packages were never built starts without a build,
a missing built file cannot fail with a module error,
and an old built file cannot run silently.
Running `src/run.ts` directly costs a median 1.64 times the processor time of the built file on a no-op task
(0.127 s against 0.077 s),
which is small beside a task build,
so the checkout command uses the source.

The launcher needs one `mise run chromapm:install` in a checkout to appear there;
a new worktree copies the installed file from the checkout it was made from,
and an agent's `PATH` from the main checkout finds the main checkout's copy for every worktree.

### Tasks that no `task.ts` names

Many packages name in `task.ts` only the tasks GitHub runs,
and some have no `task.ts`.
Every other task is handed to `mise run` with the same task name,
the same words after it,
and `mise`'s own exit status.
One line on standard error says what the package lacks,
the file or the task in it,
and that `mise run` is carrying the request.
Where `mise` is not on `PATH`,
as on GitHub's runners,
the refusal is the ordinary error of a missing task file or a missing task.

### Words after `--`

Words after `--` reach the task as they do under `mise run`:
shell bodies receive them as positional arguments,
a Node-inline body receives them in `process.argv` after its script,
and still in `usage_args` when it has no `usage` declaration,
and paths,
spaces and empty words all survive the handoff.

Status:
unapproved and non-final,
written by the round that landed it on 2026-12-16,
citing no owner acceptance for this change,
no review by another vendor has read it.
Checked by the package's unit tests,
type check and Oxlint,
by a real `task-run` run in the main checkout,
the run's worktree,
a new worktree without `.cache` or `node_modules`,
and an older worktree.
Open:
the installed `chromapm` plan reaches main only when the branch merges,
and the checkout runs `mise run chromapm:install`.

## Test discovery

The shared `test:unit` template in root `mise.toml` and root `task.ts`
discovers `*.unit.test.ts` when no file paths are given.
When the pattern finds no active unit test file,
the template fails and names the package;
it says to add a `*.unit.test.ts` file,
or to add the package's path and the reason it has no unit tests
to the repository-root `unit_test_exempt_packages.json` list.
That one file is the single exemption list both the mise and task-run templates read.
A package in the list passes its discovery run without executing a file and prints its reason;
an entry whose package holds a unit test file is refused and says to remove the entry,
so an exemption cannot outlive its reason.
Both checks judge only a discovery run:
a request naming files still runs those files,
even when no file matches the pattern,
and neither check applies to it.
No package gets an empty test only to satisfy the template.

## Package entries

`package.json` declares three entries alongside the `task-run` command.

- `.` is the library:
  the task shapes and loader helpers from `src/index.ts`,
  built to `dist/final/node/index.mjs`,
  so importing the package name loads no command line.
- `./ts` is the TypeScript source of the same library,
  the subpath workspace packages import
  ([workspace TypeScript source imports](../../../doc/decision/workspace-ts-source-imports.md)).
- `./ts/*` is any other module under `src/`.

`src/run.ts` stays the command line:
it runs `main()` when it loads,
so nothing re-exports it and an import of the package name never dispatches a task.
`bin` names the built `dist/final/node/run.mjs`,
which keeps the `#!/usr/bin/env node` shebang.

Every `task.ts` file in this repository,
including the root one,
keeps importing `src/types.ts` and `src/load.ts` by relative path.
The CLI loads those declarations before any dependency install:
CI jobs bootstrap from a filtered `pnpm install`,
so a package-name import there would need a workspace link those jobs never create.
See `.github/actions/task-cli-setup`,
whose `install-filter` input exists because a task body importing a workspace package by name
stopped with `ERR_MODULE_NOT_FOUND` when the link was missing.

A CLI invocation shares each task's completion or failure for the same task name,
arguments,
and explicit inherited environment.
A separate CLI invocation starts fresh.
Dependencies run before body steps.
Template children run concurrently through the same invocation,
bounded to the processors this process's cgroup allows,
so shared prerequisites execute once.
Pending dependency cycles fail with their task path.
A completed task cannot start more dependencies through its old callback.
A valued option followed by another option is rejected at the boundary as missing its value.
When a Cargo host probe fails,
the runner reports the failing probe and its reason
before taking the container path.

Task function bodies receive their working directory,
environment,
arguments,
and `runChildren` callback as explicit context.
They must await their work.
They do not change the process's global working directory or environment.
Shell and Node-inline command bodies retain their existing subprocess behavior.

## Files

- `src/types.ts` defines task declarations and direct async task context.
- `src/load.ts` loads definitions and merges inherited templates.
- `src/task-invocation.ts` owns shared completion and pending dependency checks.
- `src/task-locations.ts` locates workspace and package task files.
- `src/processor-allowance.ts` reads the smallest finite `cpu.max` quota of the
  process's own cgroup and every cgroup above it,
  treats `max` as no limit,
  caps it at `availableParallelism()`,
  and keeps that answer when no cgroup v2 hierarchy is readable.
  The root `task.ts`,
  the shared prelude,
  `src/task-dispatch.ts`,
  `src/task-execution.ts` and the root `mise.toml` fanout and test-file vars call it,
  so a task in a `CPUQuota` scope starts no more children than the quota allows.
- `src/usage-declarations.ts` scans quoted flag and argument declarations.
- `src/task-arguments.ts` maps argument words into the usage environment.
- `src/task-script-prelude.ts` provides helpers for legacy Node-inline bodies.
- `src/task-process.ts` awaits commands with inherited terminal output.
- `src/task-path-environment.ts` builds the task body's package tool-bin `PATH`.
- `src/task-execution.ts` runs dependency and command steps.
- `src/task-dispatch.ts` selects package and root tasks.
- `src/run.ts` owns a CLI invocation and its terminal progress output.
- `src/mise-handover.ts` hands a task that no `task.ts` names to `mise run`.
- `src/task-run-launcher.ts` is the checkout command's launcher,
  which imports the caller checkout's `src/run.ts`.
- `src/install-task-run.ts` writes that launcher into `.cache/chromapm-bin` as chromapm's postinstall step.

## Verification

The graph regression tests execute both the source consumer configured by GitHub Actions
and the built executable in disposable repositories.
They cover shared dependency execution,
root and package dispatch,
literal shell arguments,
declared options,
and explicit function-body context.
The invocation tests import the built library artifact.
Local tasks are declared in `mise.toml`;
the matching CI tasks are in `task.ts`.

During the pnpr upgrade at merge `1f6a6f8dc8`,
scoped lint reported no warnings or errors,
type checking passed,
and the named consumer suites passed.
Removing the loader's validation calls and rebuilding made all 47 rejection cases fail;
restoring the committed source and rebuilding made the suite pass.
An initial malformed ablation edit failed to compile and was excluded from that evidence.

At 2026-12-16T16:30:45-05:00 in commit `4e9a460c300`,
the graph tests gained source and built controls for a valued flag followed by another flag,
the clang resource directory choice,
bounded template child fanout,
and host probe failure diagnostics.
Reverting the source changes and rebuilding made all ten new controls fail;
restoring them and rebuilding made the package suite pass,
and type checking and scoped lint reported no errors or warnings.

The consumer suite exceeded an agent-command limit of 128 tasks:
the cgroup peaked at 128 and recorded 16 denied process/thread creations.
The unchanged suite passed with an agent-command limit of 512,
peaked at 193,
and recorded no denials.
These are local verification limits,
not shipped task-runner settings.

The readonly-analysis bridge reported `project-not-found` for the package's `task.ts`;
that file was outside its configured TypeScript project.
Runtime validation separately loaded the root templates,
root tasks,
and every package task file.
The CLI tests supply the repository root explicitly;
they do not establish default loader-path behavior for a separately installed library artifact.

On 2026-11-09 the exports-map tests (`src/package-exports.unit.test.ts`) imported the package root,
`./ts`,
and `./ts/*`,
loaded this package's `task.ts` through the root entry,
and imported the root in a child process with no arguments.
Deleting the exports map made the test file fail with `ERR_MODULE_NOT_FOUND`;
pointing `.` at `src/run.ts` made the same import throw
`task-cli: usage: task-run <task> [-- options] [-- passthrough]`.
Restoring the map and rebuilding made all four cases pass,
and a throwaway consumer outside the repository imported every subpath by package name
and executed the installed `task-run` command.

## Ordered task execution

Scoped `eslint/no-await-in-loop` exceptions retain required ordering:
the repository search stops at the nearest workspace marker,
root fanout loads definitions in discovery order and waits within each bounded worker,
template children wait within bounded workers,
and task dependencies and body steps execute in their declared order.
Replacing these awaits with unrestricted `Promise.all` would change those contracts.
Independent filesystem checks already run concurrently.

Oxlint `1.90.0` implements this rule as a configuration-free `NoAwaitInLoop` marker
and reports any await found inside a loop body.
It has no option for ordered dependencies or bounded worker loops:
[rule declaration and implementation][await-rule].
The repository enables it as a warning in `package/config/oxlint/src/rule/correctness.ts`;
`package/config/oxlint/src/config-base.ts` makes warnings fail the lint gate.
The exceptions stay on the functions whose control flow needs sequencing.

[await-rule]: https://github.com/oxc-project/oxc/blob/9b6fff42fa6edf0bec55861b6f0764c7b9acd86b/crates/oxc_linter/src/rules/eslint/no_await_in_loop.rs#L17-L107
