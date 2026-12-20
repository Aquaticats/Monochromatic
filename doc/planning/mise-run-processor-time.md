# Mise run processor time

Status:
measurement record and recommendation from the Pi writer session at
2026-12-16T20:17:09-05:00.
The branch commit for the configuration spelling is titled
`refactor(mise): discover monorepo roots with a depth walk`.
Author:
Pi writer session,
on the user's request.
Checks:
the commands,
alternating measurements,
and task runs listed here.
Owner acceptance:
none cited.

## Recommendation

Keep the root `mise.toml` change that removes `[monorepo].config_roots` and
walks three directory levels with `task.monorepo_respect_gitignore = false` and
an explicit exclude list.
It cuts `mise tasks --all --hidden --json` from 2.49 to 2.71 seconds of
processor time to 0.65 to 0.71 seconds (median 3.79 times less),
and `mise run //package/container-limit/core:lint:types` from 7.07 to 9.26 seconds
to 2.07 to 2.49 seconds (median 3.27 times less),
while keeping all 3,319 task
definitions identical.
Memory does not improve:
the task-list run holds 150.1 to 151.7 MiB before and
151.6 to 154.7 MiB after,
and the task run holds 210.8 to 244.3 MiB before and
209.0 to 253.1 MiB after.
The build and keep cost is one settings edit.
What a user notices is the deprecation warning mise prints on every invocation.
The objection is that automatic discovery is deprecated,
the repository now
depends on a bug workaround for excludes,
and a future mise release may remove
the fallback.
If the owner rejects that deprecation,
the next move should be a small upstream
mise fix or option 2 below,
never option 3 for this goal.

Do not start option 2 or option 3 for the current `mise run` cost goal.
Neither changes the local `mise run` cost because `mise run` stays the local
runner by decision in [`doc/decision/mise-free-ci.md`](../decision/mise-free-ci.md).
Option 2 is the better future replacement than option 3 if the owner later
opens mise removal.

## Environment and method

All measurements ran on the same machine as found,
with four processors and
load averages between 50 and 62 during the comparison runs.
No synthetic load was added.
Each comparison ran four runs per arm,
alternating the arms,
and reported the
minimum and maximum of wall time,
user plus system processor time,
and maximum resident memory.
The measurement ran a command under `timeit.py`,
which reports `wait4` values
for the command and its children.
The baseline `mise.toml` is the parent of the spelling commit.
Where a prototype was used,
it lived in the session's scratch directory and
was never committed.

The repository has 254 `package/*/*/mise.toml` configuration files.
`mise tasks --all --hidden --json` returns 3,319 task names:
73 root tasks and 3,246 package tasks.
The JSON output is about 6.4 MB.
Worktree runs also see the enclosing main checkout's config files as ancestors,
which is normal for a worktree inside the main checkout.

## Where the processor time goes

`mise exec -- true` costs about 1.1 to 1.2 seconds of wall time and 98 to 167
milliseconds of processor time,
so process startup is not the dominant cost.
The dominant cost is repeated full monorepo task loading.

The baseline `mise run //package/container-limit/core:lint:types` loads the
whole 3,319-task map three to five times per invocation.
With `MISE_TIMINGS=2`,
each repeated `load_all_tasks 3319` step took roughly
0.5 to 0.7 seconds of processor time.
The same full load passes appear in `mise tasks --all --hidden --json`.

Two independent mise 2026.12.8 behaviors cause that work.

The first is a quadratic expansion in project-template collection.
For each monorepo subdirectory,
`with_project_templates` calls `collect_task_definitions(&ordered, None)` only to collect task templates.
`collect_task_definitions` also calls `workspace_task_defaults`,
which calls `expand_config_root_dirs` and `desymlink_path` for every entry in
`[monorepo].config_roots`,
even though this repository declares no
`[monorepo].task_defaults` and the result is discarded.
With 254 config roots this repeats the canonicalization of all 254 roots for
every one of the 254 subdirectories.
`strace -c` on `mise tasks --all --hidden --json` showed about 1.28 million
`readlink` calls,
almost all failing,
and `perf` put about 37 percent of samples
in `readlink`,
`statx`,
and `realpath`.
An eight-package fixture with one root task produced 4,549 `readlink` calls
across nine processes,
and the `strace` evidence is in the session's kept
records.

The second is an empty monorepo path hint from root task names.
Every root task is named `//:<name>`,
and `extract_monorepo_path` returns the
empty string before the colon.
`should_load_subdir` treats the empty path hint as a prefix of every
subdirectory,
so once a loaded task map contains any root task,
dependency resolution reloads every subdirectory.
A fixture with eight packages and one package task loaded one task without a
root task,
and loaded all nine tasks four times after adding one root task.
Removing root tasks would break their names,
so this needs a mise fix.

`mise run --skip-deps` and `mise run --skip-tools` do not remove the full loads
in the fixture.
`MISE_CEILING_PATHS` setting a worktree boundary was also tried once to exclude
the enclosing main checkout's duplicate configs.
It changed task-list processor time from 2,687 milliseconds to 2,635
milliseconds in a single probe,
within noise,
so it was not adopted.

## Option 1: cheaper mise spelling

The landed `mise.toml` change removes `[monorepo].config_roots`,
keeps `task.monorepo_depth = 3`,
sets `task.monorepo_respect_gitignore = false`,
and lists the default ignored names plus `doc`,
`package-paused`,
and `package-deprecated`.
The gitignore walker in mise 2026.12.8 checks `task.monorepo_exclude_dirs` only
after descending,
so the WalkDir branch is needed to exclude those trees.
With default gitignore behavior the same setting discovered 3,981 tasks
instead of 3,319,
which includes archived,
paused,
and documentation configs.

### Measurements

`mise tasks --all --hidden --json`,
baseline explicit `config_roots` against
depth walk:

- Wall time:
  708.9 to 1,120.8 ms before,
  292.4 to 363.4 ms after.
- Processor time:
  2,494.0 to 2,713.2 ms before,
  653.2 to 709.9 ms after.
- Maximum resident memory:
  150.1 to 151.7 MiB before,
  151.6 to 154.7 MiB after.
- Exit status:
  zero on every run.

`mise run //package/container-limit/core:lint:types`,
the same pairing:

- Wall time:
  2,534.7 to 3,990.0 ms before,
  1,089.9 to 1,439.7 ms after.
- Processor time:
  7,071.6 to 9,257.3 ms before,
  2,074.9 to 2,488.2 ms after.
- Maximum resident memory:
  210.8 to 244.3 MiB before,
  209.0 to 253.1 MiB after.
- Exit status:
  zero on every run.

### Behavior checks

`mise tasks --all --hidden --json` names and definitions match exactly:
3,319 names in both,
with zero differences outside the `history` field,
which is run history state written by the task runner,
not task definition data.

A disposable fixture exercised a task with a dependency,
a task with a `usage`
argument,
a task with its own `env` table,
and a package task through
`//p/pkg1:base`.
Standard output and exit status were identical under both spellings.
The dependency parent ran its package dependency first;
the argument reached
the task as `usage_word`;
the environment variable printed its declared value.

Three repository tasks ran under the new spelling:

- `//package/git-executable/core:lint:oxlint` has a `build:js:node` dependency,
  ran the build,
  then reported zero warnings and zero errors with exit zero.
- `lint:skills -- .agents/skills` accepted its argument and reported
  `11 SKILL.md files checked, 0 problems, 0 warnings` with exit zero.
- `//package/advisor/pi-plugin:verify:host` declares its own
  `PI_ADVISOR_VERIFY_HOST=1` environment and reported all nine host scenarios
  verified with exit zero.

### What a user notices and objections

Task output,
names,
dependencies,
arguments,
and environment declarations do
not change.
Every mise process prints one deprecation warning to standard error for
automatic monorepo discovery,
including mise processes started by nested task
commands in the same run.
Mise's documentation says `mise install --monorepo` and `mise ls --monorepo`
have no automatic fallback;
a search of this repository found no uses of those
commands.
Future config discovery also becomes a depth-three walk with excludes instead
of the `package/*/*` glob,
so a future top-level directory holding a mise
config could be discovered unless its name is excluded.
The misspelling also relies on the WalkDir branch because of the gitignore
walker exclude bug.
Finally,
the empty-hint root-task defect still causes three full loads per run,
so the remaining processor time is about 2.3 seconds per task run under load,
against about 0.8 seconds for `task-run` including its child compiler process.

## Option 2: task-run reading mise.toml directly

A throwaway prototype read `mise.toml` files directly with the already-cataloged
`toml-eslint-parser` package,
resolved root `[vars]` templates,
inherited root `[task_templates]`,
mapped simple `usage` arguments,
inherited task `env`,
and executed `run` strings with the task's config-root working directory and
`PATH`.
It ran all four fixture cases and the real
`//package/container-limit/core:lint:types` task with exit zero and the same
printed `TSFILE:` line as mise and the current `task-run`.

### Measurements

On `//package/container-limit/core:lint:types`,
alternating four runs each:

- Current `task-run`:
  797.7 to 872.3 ms processor time,
  529.1 to 890.7 ms
  wall time,
  111.0 to 115.0 MiB memory.
- Option 2 prototype:
  706.4 to 811.7 ms processor time,
  554.0 to 798.1 ms
  wall time,
  114.6 to 116.7 MiB memory.
- Mise with the depth-walk spelling:
  2,147.1 to 2,986.0 ms processor time,
  1,318.9 to 12,036.7 ms wall time,
  208.7 to 250.4 MiB memory.

The option 2 ranges overlap the current `task-run` ranges;
it gives no clear
memory or speed win on a single task and does not change local mise cost.
A missing-task lookup,
which measures loader overhead without the child
compiler,
took 130.8 ms for the option 2 prototype against 102.7 ms for the
current `task-run`.

Parsing all 255 mise files in a node process took 252.1 to 343.9 ms of
processor time with direct `toml-eslint-parser`,
against 569.0 to 676.3 ms
through the repository's `toml-edit-core` wrapper.
The prototype needed to parse only the root file and target package for a
single task,
but full-list loading pays the all-files parse cost.

### Build and keep cost, and objections

This repository's mise task tree contains 1,360 package `run` bodies,
1,985 `extends` entries,
230 `depends`,
144 `usage` declarations,
93 `dir` fields,
six task `env` tables,
five aliases,
five `run_windows` fields,
28 distinct Tera substitutions with no `{% %}` blocks,
and 123 `mise run` words inside task
bodies.
A real implementation needs a parser dependency,
template and template-variable
semantics,
usage mapping,
task environment and working directory,
dependency and fanout dispatch,
`mise run` rewrite rules so CI never calls mise,
and tests proving the same bodies and failure diagnostics as mise.
That is a substantial new parser and compatibility layer in `task-run`,
with ongoing maintenance as mise features are used,
though it keeps one task list.
What a user notices depends on faithfulness;
CI would gain full task coverage
without a second list and would unblock the 143 trusted packages described in
[`doc/decision/mise-free-ci.md`](../decision/mise-free-ci.md) without writing
more `task.ts` mirrors.
It does not reduce the local `mise run` cost now.

## Option 3: complete task.ts plus a keeper

Current coverage is partial:

- Package tasks:
  849 of 3,246 names are present in package `task.ts` files
  (26 percent);
  89 packages declare tasks and have no `task.ts` file,
  and 153 packages have partial task files;
  12 are complete.
- Root tasks:
  16 of 73 are in the root `task.ts`;
  17 of 20 root templates are
  present.
- 2,454 task names are missing in total (2,397 package names and 57 root names).
- One package `task.ts` key,
  `watch:lint:types` in `package/fs-path/core`,
  has no matching task in its `mise.toml`.

The existing 160 `task.ts` files hold 560,746 bytes and 6,517 lines.
The mise files hold 1,126,949 bytes of task and template definitions across
23,535 lines.

### Measurements

Alternating four runs each:

- Loading the current 159 package `task.ts` files in a node process took 197.2
  to 278.4 ms processor time and 67.5 to 69.6 MiB memory.
- Loading a simulated complete tree of 254 package `task.ts` files took 347.4
  to 431.8 ms processor time and 75.3 to 77.6 MiB memory.
- A prototype keeper that parsed all mise files and imported all current
  package `task.ts` files took 406.1 to 455.8 ms processor time and 78.4 to
  83.0 MiB memory;
  it reported 3,319 expected package names,
  850 imported names,
  2,470 missing because it did not load root `task.ts`,
  and the one extra
  `watch:lint:types` name.

### Build and keep cost, and objections

Completing the mirrors means writing 2,454 task definitions,
including custom bodies and arguments,
and then keeping both lists equal on every future task
change.
The keeper becomes another check every change and CI run must pass,
and it must
compare more than names to catch body,
dependency,
argument,
and environment drift.
The current `task-run` would not get faster for a single task,
and local `mise run` would not change.
The mirror layer was already recorded as a stopgap in
[`doc/decision/mise-free-ci.md`](../decision/mise-free-ci.md),
while the replacement proposal in
[`doc/planning/task-slice-pants-migration.md`](task-slice-pants-migration.md)
is on hold (issue 1658).

## Ranking

Ranking for the stated goal of reducing `mise run` processor time now:
option 1 > option 2 > option 3.

Option 1 beats option 2 because only option 1 reduces local `mise run`
processor time,
by a median of 3.27 to 3.79 times,
with one small settings
change;
option 2 leaves local mise cost unchanged and needs a new compat layer.
Option 2 beats option 3 because if mise removal is later opened,
option 2 keeps
one task source and needs a bounded parser layer,
while option 3 requires
completing 2,454 mirrors and maintaining a two-list keeper on a stopgap layer
that the recorded decision already sees as temporary.

## Upstream mise fixes to prefer later

The ideal fix belongs in mise,
not in this repository:
skip expanding `config_roots` in `workspace_task_defaults` when `[monorepo].task_defaults` is
empty,
and ignore empty path hints from root task names in
`should_load_subdir`.
Either alone removes one of the two repeated-load causes while keeping explicit
`[monorepo].config_roots` and avoiding the deprecation warning.
When mise removes automatic discovery,
the depth-walk spelling must be replaced
with explicit roots or an upstream fix.

## Verification

- `mise tasks --all --hidden --json` exact definition comparison excluding
  `history`:
  3,319 names,
  zero differences.
- Alternating runs recorded in the session's kept `measure-tasks.jsonl`,
  `measure-run.jsonl`,
  `measure-runners.jsonl`,
  and `measure-loaders.jsonl`.
- Fixture task demonstrations passed for dependency,
  argument,
  environment,
  and package path cases.
- Repository task demonstrations passed for
  `//package/git-executable/core:lint:oxlint`,
  `lint:skills -- .agents/skills`,
  and `//package/advisor/pi-plugin:verify:host`.
- No rule was changed and no task runner was replaced on this branch.
