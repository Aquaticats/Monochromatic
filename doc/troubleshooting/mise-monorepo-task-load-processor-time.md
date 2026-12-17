# Mise 2026.12.8 and 2026.12.10 make monorepo task runs quadratic by expanding every config root per project

Note 2026-12-16T23:25:58-05:00:
`package/rolldown-plugin/import-attributes/mise.toml` left the tree on 2026-12-16 in `b6fbdb1583`.

Status note (unapproved and non-final),
2026-12-16T21:43:37-05:00:
A Pi writer session investigated this on the user's request.
The worktree at `3dc48f7309d` has 253 `package/*/*/mise.toml` files and 3,312 task definitions,
not the 254 and 3,319 quoted from the earlier planning branch.
Owner acceptance:
none cited.
The upstream prototype is in a disposable clone of `jdx/mise` and is not installed or pushed.

## Symptom

On this repository's monorepo configuration,
mise takes seconds of processor time on every task run and task-list call,
without printing an error or a warning about task loading.
With mise `2026.12.8` installed at `/usr/bin/mise`,
`mise run //package/container-limit/core:lint:types` took 7.70 to 10.07 seconds of processor time
over four runs,
and `mise tasks --all --hidden --json` took 2.37 to 2.99 seconds.
The newest release,
mise `2026.12.10` from its official Linux binary,
took 7.40 to 9.30 seconds
and 2.45 to 2.87 seconds on the same repository and commands.
A build from the default branch at commit `98625e9` took 9.60 to 11.23 seconds on the task run.

`MISE_TIMINGS=2` on the installed `2026.12.8` shows one task run doing four full task loads
of all 3,312 definitions:

```text
[TIME] 1 mise::config::load_all_tasks 3312 1.01s 2.26s
[TIME] 1 mise::config::load_all_tasks 3312 1.59s 3.86s
[TIME] 1 mise::config::load_all_tasks 3312 1.59s 5.48s
[TIME] 1 mise::config::load_all_tasks 3312 2.49s 7.98s
```

The slower load is a symptom of the work inside each load,
which grows with the square of the
number of `[monorepo].config_roots` entries.
The repeated loads are a second,
independent defect driven by the names of root tasks.

## Root cause

### The first cause expands every config root for every project

In mise `v2026.12.8` (tag commit `9e8c0717278007d8cb2a727d0b4813961c9d94f0`),
`src/config/mod.rs` collects templates and workspace task defaults together
([`collect_task_definitions`, lines 6214 to 6234][v12-8-collect]):

```rust
//! jdx/mise v2026.12.8, src/config/mod.rs:6214-6234
fn collect_task_definitions(
    config_files: &ConfigMap,
    workspace_graph: Option<&crate::task::workspace::WorkspaceProjectGraph>,
) -> TaskDefinitions {
    let mut definitions = TaskDefinitions::default();

    // Iterate in reverse order (global -> local) so child directories override parent configs
    for cf in config_files.values().rev() {
        for (name, template) in cf.task_templates() {
            definitions.templates.insert(
                name,
                SourcedTaskTemplate {
                    template,
                    source: cf.get_path().to_path_buf(),
                },
            );
        }
    }

    definitions.workspace_defaults = workspace_task_defaults(config_files, workspace_graph);
    definitions
}
```

`workspace_task_defaults` always expands and canonicalizes every `config_roots` entry
before it checks whether there are any `[monorepo].task_defaults` to attach
([`workspace_task_defaults`, lines 6238 to 6274][v12-8-defaults]):

```rust
//! jdx/mise v2026.12.8, src/config/mod.rs:6242-6273
    let config = find_monorepo_config(config_files)?;
    let root = config.root;
    let monorepo = config.monorepo;
    let tasks = config.task_defaults;
    let mut project_roots = expand_config_root_dirs(
        &root,
        monorepo.config_roots.as_deref().unwrap_or_default(),
        None,
    )
    .unwrap_or_default()
    .into_iter()
    .map(|project_root| file::desymlink_path(&project_root))
    .collect::<BTreeSet<_>>();
    // ...
    (!tasks.is_empty()).then_some(WorkspaceTaskDefaults {
        project_roots,
        tasks,
    })
```

The project-template pass calls `collect_task_definitions` for each project and takes only
`.templates`,
discarding `.workspace_defaults` ([`with_project_templates`, lines 7636 to 7666][v12-8-templates]):

```rust
//! jdx/mise v2026.12.8, src/config/mod.rs:7652-7664
    let mut definitions = base.clone();
    definitions
        .templates
        .extend(collect_task_definitions(&ordered, None).templates);
    // Global override files outrank all project config, so they keep the final say.
    let overrides = loaded_configs
        .iter()
        .filter(|(path, _)| is_override_config(path))
        .map(|(path, cf)| (path.clone(), cf.clone()))
        .collect::<ConfigMap>();
    definitions
        .templates
        .extend(collect_task_definitions(&overrides, None).templates);
```

`expand_config_root_dirs` globs the pattern and canonicalizes each matching directory,
then `collect_task_definitions` desymlinks each result.
This repository's root `mise.toml` declares `config_roots = ["package/*/*"]` and has no
`[monorepo].task_defaults`,
so every one of the 253 project loads repeats the expansion of all
253 roots and then throws the result away.
That is the quadratic term.
`with_project_templates` also calls the same function for the override configs,
and `resolve_template_for_late_task` only needs templates yet calls it too
([`resolve_template_for_late_task`, lines 557 to 577][def-late-template]).

The newest release,
`v2026.12.10` (tag commit `f14c5773159f1c1e4ad552b967f870cc0b3c5c6e`),
still has the same code in `src/config/mod.rs`,
at [`collect_task_definitions`, lines 6388 to 6409][v12-10-collect],
[`workspace_task_defaults`, lines 6412 to 6448][v12-10-defaults],
and [`with_project_templates`, lines 7811 to 7841][v12-10-templates].
The default branch at commit `98625e966ffb0bb57fa24cf581ce4d7a2f359c88`,
after pull request 16981 split `config/mod.rs` into modules,
has the same calls in
[`src/config/tasks/definitions.rs`, lines 42 to 63][def-collect] and
[`66 to 102`][def-defaults],
and in [`src/config/tasks/mod.rs`, lines 693 to 723][def-templates]:

```rust
//! jdx/mise main 98625e9, src/config/tasks/definitions.rs:42-63
pub(super) fn collect_task_definitions(
    config_files: &ConfigMap,
    workspace_graph: Option<&crate::task::workspace::WorkspaceProjectGraph>,
) -> TaskDefinitions {
    let mut definitions = TaskDefinitions::default();

    // Iterate in reverse order (global -> local) so child directories override parent configs
    for cf in config_files.values().rev() {
        for (name, template) in cf.task_templates() {
            definitions.templates.insert(
                name,
                SourcedTaskTemplate {
                    template,
                    source: cf.get_path().to_path_buf(),
                },
            );
        }
    }

    definitions.workspace_defaults = workspace_task_defaults(config_files, workspace_graph);
    definitions
}
```

### The second cause turns a root task's empty path hint into a request for every project

Root task names use the monorepo prefix with no path,
such as `//:root-task`.
[`extract_monorepo_path`][def-extract] returns `Some("")` for that name:

```rust
//! jdx/mise main 98625e9, src/task/mod.rs:4513-4518
pub fn extract_monorepo_path(name: &str) -> Option<String> {
    name.strip_prefix("//").and_then(|stripped| {
        // Find the FIRST colon after "//" prefix to handle task names with colons like "do:item-1"
        stripped.find(':').map(|idx| stripped[..idx].to_string())
    })
}
```

The `TaskLoadContext` pattern parser already treats `//:task` as no hint
([`extract_path_hint`, lines 156 to 161][def-path-hint]),
but both dependency-resolution paths call `extract_monorepo_path` directly
without dropping an empty result.
One is [`Task::resolve_depends`, lines 2283 to 2295][def-task-resolve]:

```rust
//! jdx/mise main 98625e9, src/task/mod.rs:2283-2295
        let path_hints: Vec<String> = once(&self.name)
            .chain(tasks_to_run.iter().map(|t| &t.name))
            .filter_map(|name| extract_monorepo_path(name))
            .chain(
                self.depends
                    .iter()
                    .chain(self.wait_for.iter())
                    .chain(self.depends_post.iter())
                    .map(|td| resolve_task_pattern(&td.task, Some(self)))
                    .filter_map(|resolved| extract_monorepo_path(&resolved)),
            )
            .unique()
            .collect();
```

The other is [`resolve_depends` in `src/task/task_list.rs`, lines 766 to 777][def-list-resolve]:

```rust
//! jdx/mise main 98625e9, src/task/task_list.rs:766-777
        let new_hints: Vec<String> = tasks_to_process
            .iter()
            .filter_map(|t| extract_monorepo_path(&t.name))
            .chain(tasks_to_process.iter().flat_map(|t| {
                t.depends
                    .iter()
                    .chain(t.wait_for.iter())
                    .chain(t.depends_post.iter())
                    .map(|td| resolve_task_pattern(&td.task, Some(t)))
                    .filter_map(|resolved| extract_monorepo_path(&resolved))
            }))
            .collect();
```

`should_load_subdir` then tests each hint against every subdirectory
([`should_load_subdir`, lines 165 to 198][def-should-load]):

```rust
//! jdx/mise main 98625e9, src/task/task_load_context.rs:181-195
        // Check if subdir matches or is a parent/child of any hint
        for hint in &self.path_hints {
            let hint_path = Path::new(hint);

            // Check if subdir matches or is a parent/child of this hint
            // e.g., hint "foo/bar" should match:
            // - "foo/bar" (exact match)
            // - "foo/bar/baz" (child - subdir starts with hint)
            // - "foo" (parent - hint starts with subdir, might contain the target)
            if subdir_path == hint_path
                || subdir_path.starts_with(hint_path)
                || hint_path.starts_with(subdir_path)
            {
                return true;
            }
        }
```

`Path::new("")` is a prefix of every path,
so `subdir_path.starts_with(hint_path)` is true for
every project as soon as one loaded task map contains any root task.
All 71 root tasks in this repository have such names,
so every dependency lookup loads every
project again.
This is the second and independent cause behind the four full loads shown in the symptom.
A fixture with one root task and seven tasks in total loads all seven tasks four times under
`2026.12.8`,
and three more times after the initial four-task load with only the first fix,
against one four-task load after both fixes (see Verification).

The planning page's statement that a root task name gives an empty hint was right,
but the empty hint does not come from `TaskLoadContext::extract_path_hint`,
which already returns `None`;
it comes from `resolve_depends` calling `extract_monorepo_path`.

## Verification

### Versions, repository, and method

Tested on 2026-12-16 and 2026-12-17:

- Installed `mise`:
  `mise --version` says `2026.12.8 linux-x64 (2026-12-15)`,
  matching tag `v2026.12.8` at commit `9e8c0717278007d8cb2a727d0b4813961c9d94f0`.
- Newest release:
  the official `mise-v2026.12.10-linux-x64.tar.gz` asset,
  whose binary says `2026.12.10 linux-x64 (2026-12-16)`,
  matching tag `v2026.12.10` at commit `f14c5773159f1c1e4ad552b967f870cc0b3c5c6e`.
- Default branch clone:
  `https://github.com/jdx/mise.git` at commit
  `98625e966ffb0bb57fa24cf581ce4d7a2f359c88`,
  built with `cargo build --release --locked --bin mise`.
- Repository under test:
  this worktree at commit `3dc48f7309d`,
  with 253 package configuration
  files and 3,312 task definitions (71 root tasks and 3,241 package tasks).
  The planning branch record's 254 files and 3,319 tasks came from an older tree;
  `package/rolldown-plugin/import-attributes/mise.toml` is absent from `main` now.

Processor time is the `wait4` user plus system time of the command and its descendants.
Each arm ran four times,
interleaved with the other arms,
under `systemd-run --user --scope --slice=agent-work.slice` with a `CPUQuota` of 300 percent,
`MemoryMax=8G`,
`TasksMax=4096`,
and `IOWeight=1`.
The host was busy as found and had four processors.
No synthetic load was added,
and wall time is reported only as context because host scheduling
swung it widely.

### Measurements

`mise run //package/container-limit/core:lint:types`,
four runs per arm,
all exit status 0.
The range is minimum to maximum,
and the median is in parentheses.

- Installed `2026.12.8`:
  processor time 7.70 to 10.07 seconds (median 8.99),
  wall 15.96 to 23.12 seconds,
  maximum resident memory 204.7 to 249.3 MiB.
- Official `2026.12.10`:
  processor time 7.40 to 9.30 seconds (median 8.77),
  wall 11.96 to 58.50 seconds,
  memory 166.8 to 175.2 MiB.
- Default branch baseline,
  built at `98625e9`:
  processor time 9.60 to 11.23 seconds
  (median 11.00),
  wall 7.53 to 22.47 seconds,
  memory 230.4 to 233.8 MiB.
- First fix alone:
  processor time 2.55 to 3.19 seconds (median 2.81),
  wall 1.49 to 13.12 seconds,
  memory 223.7 to 231.7 MiB.
- First and second fixes (the mended prototype):
  processor time 0.81 to 1.34 seconds
  (median 1.09),
  wall 0.62 to 11.65 seconds,
  memory 113.1 to 115.9 MiB.

Paired processor-time ratios to the installed `2026.12.8` in the same round:

- Official `2026.12.10`:
  0.923 to 0.979 (median 0.966).
- Default branch baseline:
  1.083 to 1.247 (median 1.243).
- First fix alone:
  0.288 to 0.353 (median 0.318).
- Mended prototype:
  0.090 to 0.148 (median 0.124).

`mise tasks --all --hidden --json`,
the same four runs per arm,
all exit status 0:

- Installed `2026.12.8`:
  processor time 2.37 to 2.99 seconds (median 2.62),
  wall 0.89 to 8.19 seconds,
  memory 143.3 to 147.2 MiB.
- Official `2026.12.10`:
  processor time 2.45 to 2.87 seconds (median 2.71),
  wall 0.88 to 3.92 seconds,
  memory 101.8 to 103.2 MiB.
- Default branch baseline:
  processor time 2.33 to 2.87 seconds (median 2.79),
  wall 0.88 to 2.29 seconds,
  memory 127.1 to 129.0 MiB.
- First fix alone:
  processor time 0.72 to 0.95 seconds (median 0.80),
  wall 0.34 to 2.13 seconds,
  memory 128.9 to 131.9 MiB.
- Mended prototype:
  processor time 0.76 to 0.99 seconds (median 0.78),
  wall 0.46 to 3.38 seconds,
  memory 130.5 to 135.7 MiB.

Paired processor-time ratios to installed `2026.12.8` in the same round:
`2026.12.10` 0.957 to 1.055,
default baseline 0.944 to 1.075,
first fix 0.303 to 0.316,
mended 0.294 to 0.330.
The list call pays the quadratic expansion once,
so its fix is the first cause's threefold drop;
the task run pays it after each repeated load,
and the second fix removes the repeated loads.

The residual cost after only the first fix was measured before applying the second fix,
in a four-run alternating pair of its own:
task run 2.149 to 2.431 seconds processor time for the first-fix binary against 7.181 to 9.649 seconds
for installed `2026.12.8`;
task list 0.616 to 0.898 seconds against 2.254 to 2.572 seconds.
`MISE_TIMINGS=2` on the first-fix binary still showed four full `load_all_tasks 3312` steps
(248,
132,
121,
and 186 milliseconds) in one task run.
The mended binary shows only the 76 tasks of the current scope and root
(`load_all_tasks 76`,
50.9 milliseconds) and no full `3312` load.
The second fix's source change is as small as the first and it removes the remaining repeated loads,
so it is included in the prototype.

### Task definitions unchanged

Comparing `mise tasks --all --hidden --json` after removing each task's `history` field
with an object-deep comparison:

- Default branch baseline against mended prototype:
  3,312 names in both,
  0 missing,
  0 extra,
  0 changed.
- Official `2026.12.10` against mended prototype:
  3,312 names in both,
  0 missing,
  0 extra,
  0 changed.
- Installed `2026.12.8` against default branch baseline or mended prototype:
  the same 3,312 names;
  every task differs only by the `retry` field,
  which is `null` in `2026.12.10` and absent in `2026.12.8`.

### Fixture with task defaults and project templates

The fixture used one root `mise.toml` with `[monorepo].task_defaults.build`,
`[monorepo].task_defaults.check`,
a root `[task_templates.root-template]`,
and a root task `//:root-task`;
one package `a` with its own `[task_templates.project-template]` and a task extending it;
one package `b` with empty `build` and `check` tasks that take the root defaults and a `test`
task extending the root template;
and one package `c` overriding the build description.
The fixture files were:

```toml
# mise.toml
monorepo_root = true

[monorepo]
config_roots = ["packages/*"]

[monorepo.task_defaults.build]
description = "workspace default build description"
env = { FROM_ROOT_DEFAULT = "root-default-value" }
run = "echo root-default-build"

[monorepo.task_defaults.check]
description = "workspace default check description"
run = "echo root-default-check"

[task_templates.root-template]
description = "root template description"
run = "echo root-template-body"

[tasks.root-task]
run = "echo root-task-body"
```

```toml
# packages/a/mise.toml
[task_templates.project-template]
description = "project template from package a"
run = "echo project-template-body"

[tasks.lint]
extends = "project-template"

[tasks.build]
run = "echo package-a-build"
```

```toml
# packages/b/mise.toml
[tasks.build]

[tasks.check]

[tasks.test]
extends = "root-template"
```

```toml
# packages/c/mise.toml
[tasks.build]
description = "package c overrides build description"
run = "echo package-c-build"
```

The fixture exposes seven definitions:
`//:root-task`,
`//packages/a:build`,
`//packages/a:lint`,
`//packages/b:build`,
`//packages/b:check`,
`//packages/b:test`,
and `//packages/c:build`.
Both the default baseline and the mended prototype returned those same seven definitions:
`//packages/a:lint` kept its project template body,
`//packages/a:build` kept its own run while taking the root default description and environment,
`//packages/b:build` and `//packages/b:check` took the root task defaults,
`//packages/b:test` took the root template,
and `//packages/c:build` kept its overriding description.
`mise run //packages/b:build` printed `root-default-build`,
and `mise run //packages/a:lint` printed `project-template-body`,
with exit status 0.

`MISE_TIMINGS=2` on `mise run //packages/b:build` in this fixture showed the second defect directly:
installed `2026.12.8` ran `load_all_tasks 7` four times after the initial four-task load,
with the first fix alone it ran three times after that initial load,
and with both fixes only the initial `load_all_tasks 4` ran.

### Upstream tests run

The upstream clone is the disposable prototype of default branch commit `98625e9`;
its push URL was set to `DISABLED` before the first commit,
and its local fix commit is `11d3a1f`;
nothing was pushed.
Its Rust toolchain was the installed `rustc 1.102.0-nightly`.
The checks run against the prototype were:

- `cargo fmt --check`:
  exit status 0.
- `cargo test --release --locked --lib -- config::tasks::`:
  63 passed,
  0 failed.
- `cargo test --release --locked --lib -- config::tracked_configs::`:
  1 passed,
  0 failed.
- `cargo test --release --locked --lib -- task::task_load_context::`:
  10 passed,
  0 failed,
  including the new `test_should_load_subdir_ignores_empty_hint`.
- `cargo test --release --locked --lib -- task::task_list::tests::`:
  2 passed,
  0 failed.
- `cargo test --release --locked --lib -- task::tests::test_resolve_depends`:
  1 passed,
  0 failed.
- The new `config::tasks::tests::test_with_project_templates_keeps_project_templates`:
  passed.
- E2E tests run through `./e2e/run_all_tests` with `MISE_E2E_BIN` pointing at the mended
  prototype:
  `tasks/test_task_monorepo_project_template`,
  `tasks/test_task_monorepo_config_roots`,
  `tasks/test_task_monorepo_dependencies`,
  `tasks/test_task_monorepo_dependency_chain`,
  `tasks/test_task_monorepo_tasks_deps_command`,
  `tasks/test_task_monorepo_global_tasks`,
  `tasks/test_task_node_workspace_scripts`,
  `tasks/test_task_node_workspace_script_templates`,
  `tasks/test_task_monorepo_aliases`,
  and `tasks/test_task_monorepo_nested_config`:
  10 passed,
  0 failed.

Both new unit tests were shown red before being kept green (`GFP`):
with the template extension temporarily removed from `with_project_templates`,
`test_with_project_templates_keeps_project_templates` failed with
`with_project_templates dropped the project's template`;
with the empty-hint skip temporarily removed from `should_load_subdir`,
`test_should_load_subdir_ignores_empty_hint` failed with
`assertion failed: !empty_only.should_load_subdir("foo/bar", "/root")`.
Both were restored after the red run;
the diff is committed in the prototype clone as `11d3a1f`,
and nothing was pushed.
The test-tree fixtures also use a unit-test config filename
override:
the upstream unit-test harness sets `MISE_OVERRIDE_CONFIG_FILENAMES` to
`.test.mise.toml`,
so the new unit test names its project config `.test.mise.toml`.

## Verified workarounds

### Local configuration workaround from the planning branch

This repository must not change a setting in this run,
so this workaround was only read on the
branch `refactor/starting-a-task-costs-less-processor-time` and not applied here.
Commit `88dd8bce29b` on that branch removes `[monorepo].config_roots` and uses the depth walk:

```toml
# mise.toml on refactor/starting-a-task-costs-less-processor-time
[settings]
task.monorepo_depth = 3
task.monorepo_respect_gitignore = false
task.monorepo_exclude_dirs = [
  "node_modules",
  "target",
  "dist",
  "build",
  "doc",
  "package-paused",
  "package-deprecated",
]
```

The branch's `doc/planning/mise-run-processor-time.md` records the four-run alternating
measurements:
`mise tasks --all --hidden --json` processor time 2.494 to 2.713 seconds before
and 0.653 to 0.710 seconds after,
and `mise run //package/container-limit/core:lint:types` 7.072 to 9.257 seconds before and
2.075 to 2.488 seconds after,
with identical 3,319 definitions on that tree.

Tradeoffs:
mise prints a deprecation warning for automatic monorepo discovery on every invocation;
automatic discovery is deprecated and may be removed in a future release;
discovery becomes a
depth-three filesystem walk,
so a future top-level config directory is discovered unless its name
is excluded;
the walk uses the WalkDir branch because mise `2026.12.8` checks
`task.monorepo_exclude_dirs` after descending in its gitignore branch;
and the second cause still
performs the repeated loads,
leaving about 2 seconds of processor time per task run.

Note added 2026-12-16T23:02:53-05:00:
`main` uses this workaround since 2026-12-16.
Measured there,
`mise run //package/container-limit/core:lint:types` took 1.86 to 2.32 seconds of processor time,
median 1.95 of five runs.
So the change for `mise` would about halve what a start costs here today;
the larger ratios of this page are against the setting `mise` recommends.

### Upstream prototype patch

The minimal upstream fix is recorded in the companion file
[`mise-monorepo-task-load-processor-time.patch`](mise-monorepo-task-load-processor-time.patch),
generated against default branch commit `98625e9`.
It extracts `collect_task_templates` and uses it where only templates are wanted
(`with_project_templates` and `resolve_template_for_late_task`),
returns `None` from `workspace_task_defaults` before expanding roots when `[monorepo].task_defaults`
is empty,
and ignores empty path hints in both dependency-resolution paths and in `should_load_subdir`,
with a unit test for the empty hint.
No task definition,
template,
default,
or hint behavior changes for a real project path;
the mended prototype passes the checks in Verification and keeps all definitions and fixture fields.
Tradeoff:
it is a source patch for mise,
not a released binary,
and the same functions must be
patched in `src/config/mod.rs` for a `2026.12.8` or `2026.12.10` release line.
The second fix alone would be as small as the first but would not remove the quadratic expansion;
the first fix alone leaves the repeated full loads.

## What does not work

- `mise run --skip-deps` and `mise run --skip-tools` do not remove the full task loads;
  the planning branch record checked both in the fixture.
- Setting `MISE_CEILING_PATHS` to the worktree boundary changed task-list processor time from
  2,687 to 2,635 milliseconds in a single probe on the planning branch,
  within noise.
- Making `extract_monorepo_path` return `None` for root tasks would break the alias map,
  which uses `Some("")` to build `//:alias` entries
  ([`build_task_ref_map`, lines 4536 to 4544][def-alias-map]).
  The empty hint is a path-hint defect at the `resolve_depends` callers,
  not a defect in
  `extract_monorepo_path`.
- Only skipping the root expansion when `[monorepo].task_defaults` is empty fixes this
  repository's measured cost but leaves the quadratic cost in a monorepo that uses
  `[monorepo].task_defaults`,
  because `with_project_templates` still calls
  `collect_task_definitions` for every project.
  The fixture uses both `task_defaults` and project templates,
  so the prototype splits the
  template collection instead.
- `TaskLoadContext::extract_path_hint` already drops `//:task`;
  its parser is not the place
  where the empty hint enters.

## Upstream filing decision

Date of the audit:
2026-12-17 (UTC),
against `jdx/mise` default branch commit
`98625e966ffb0bb57fa24cf581ce4d7a2f359c88`,
release `v2026.12.10` at
`f14c5773159f1c1e4ad552b967f870cc0b3c5c6e`,
and tag `v2026.12.8` at
`9e8c0717278007d8cb2a727d0b4813961c9d94f0`.
The `.out-of-scope/` inventory in this repository has no Mise exemption matching this behavior.

1. **Is it really upstream's fault?**
   Yes.
   This is behavior,
   not wording:
   the source expands every config root for every project and
   lets an empty path hint match every subdirectory,
   reproduced in both releases and on the
   default branch.
   It is not a consumer configuration error.
2. **Can upstream fix it?**
   Yes.
   The prototype is a small,
   localized change in the task-definition and path-hint code;
   no architectural or algebraic limitation blocks it.
   The config split in pull request 16981
   moved the same code into modules without changing the fix.
3. **Are they supporting this use case?**
   Yes.
   The docs [support `config_roots`][docs-monorepo] and
   [root task defaults][docs-workspace-defaults] and
   [project task templates][docs-templates];
   this repository uses `config_roots` and
   `[task_templates]` in normal use,
   and the fixture uses both `task_defaults` and project
   templates.
4. **Would the repo welcome our contribution?**
   The issue path is allowed;
   the pull request path
   is not.
   [`CONTRIBUTING.md`][contrib] and [`docs/contributing.md`][docs-contrib] say mise does
   not accept pull requests from external contributors,
   ask for bugs in Issues,
   and close reports
   found only by reading source or agent search.
   AI assistance is explicitly allowed when the
   report is reviewed and ends with their disclosure line.
   This report comes from an observed cost in a real repository's normal `mise run` use,
   not only from reading source,
   but it is agent-written,
   so the draft frames the user-visible
   problem,
   includes the reproduction,
   and carries the required disclosure.
   A local search of `CONTRIBUTING.md`,
   `docs/contributing.md`,
   `.github/ISSUE_TEMPLATE/`,
   `.github/workflows/`,
   and the tree found no Vouch or other trust/blocklist file;
   external trust systems are not surveyed here.
   The poster should check the live repository again on
   the day of posting.
5. **Will they likely fix it?**
   No signal either way.
   Searches found no issue or pull request reporting this behavior.
   Recent history in the path is pull request 16981,
   an internal config split by the maintainer,
   and pull request 15568,
   which fixed project-template resolution from sibling projects and
   intentionally calls `with_project_templates` for each project;
   that prior art explains the
   code but does not state that the quadratic cost is intended.
   No maintainer declined a comparable request,
   and silence is not a fail.
6. **Have we prototyped a minimal fix compatible with their architecture?**
   Yes.
   The patch is in the companion file,
   was built and measured against the default branch by its
   author,
   and passes the checks of "Verification".
   The prototype is in a disposable clone;
   nothing was pushed.

Duplicate and work-in-progress searches run on 2026-12-17:

- `gh search issues --repo jdx/mise --state open` and `--state closed` for
  `config_roots`,
  `workspace_task_defaults`,
  `monorepo slow task load`,
  `config_roots readlink`,
  `mise tasks slow`,
  `monorepo tasks performance`,
  `quadratic monorepo`,
  and `task templates monorepo`:
  no matching issue.
- `gh search prs --repo jdx/mise --state open` and `--state closed` for
  `config_roots`,
  `workspace_task_defaults`,
  `with_project_templates`,
  `monorepo slow`,
  and `monorepo task load`:
  no matching pull request;
  results included unrelated merged
  `16937`,
  `15568`,
  and `16981`.
- `gh pr list --repo jdx/mise --state all --search` for `with_project_templates` and
  `workspace_task_defaults`:
  one unrelated merged `15156` for the latter.
- Recent commits returned by `gh api` for `src/config/mod.rs`,
  `src/config/tasks/definitions.rs`,
  and `src/task/task_load_context.rs`:
  pull request `16981` split moved the code on 2026-12-17;
  older commits in `task_load_context.rs` are unrelated.
- Branches on `jdx/mise` whose names matched `monorepo|config.root|task.*default|template|perf`:
  only `perf/vfox-metadata-cache`,
  unrelated.
No duplicate,
  claimed fix,
  or active work on this path was found.

### Readiness check

Recorded with the date and commit named under "Upstream filing decision".

1. Reproduce on the latest release and other maintained lines:
   tested `v2026.12.8` installed,
   official `v2026.12.10`,
   and a build of default branch `98625e9`.
   Older maintained lines (for example `2026.11.16`) were not tested,
   and are not claimed.
2. Prior art read:
   pull requests 15568 and 16981,
   their descriptions,
   the source and docs in the
   path,
   and the issue and pull request tracker searches listed under "Upstream filing decision".
3. Target intake:
   `.github/ISSUE_TEMPLATE/bug.yml` requires
   `What were you trying to do when you hit this?`,
   `What you ran`,
   `What happened`,
   and `Version`;
   blank issues are disabled in `.github/ISSUE_TEMPLATE/config.yml`.
   The draft under "Draft issue (do not file as-is)" uses those fields in that order for a new issue.
   No pull request is proposed because the contribution policy declines external pull requests.
4. Automation checked:
   `.github/workflows/pr-closer.yml` closes pull requests on a schedule;
   no workflow found auto-closes issues or runs a trust/blocklist gate on issues;
   `.github/ISSUE_TEMPLATE/config.yml` sends questions and ideas to Discussions.
5. Duplicate,
   work-in-progress,
   and trust-system searches were re-run on 2026-12-17 and are
   recorded under "Upstream filing decision";
   the cited code still exists on the default branch at `98625e9`.
6. The draft's reproduction was run as written with the fixture of "Fixture with task defaults and project templates";
   both binaries produced
   the same seven definitions and task outputs,
   and the patch kept them under the check script.
7. A clean-runner reproduction repository with a workflow that fails on the asserting step was
   not created:
   this run's brief forbids posting or publishing anything on GitHub,
   and no account
   permission for a public reproduction repository was given.
   This is the one readiness item that cannot be closed inside this run.
8. Verdict:
   the six filing constraints hold on the evidence of this page,
   but the draft is not ready to post as-is because readiness item 7 is not run.
   The owner of the GitHub account decides whether and what to file.

Risk to the poster:
mise's contribution policy says reports found by reading source or by an
agent search will be closed,
and mise does not accept external pull requests.
Filing an agent-written issue puts that person's account in front of maintainers who have said they close
such reports;
a reproduction,
source trace,
prototype and honest AI-assistance disclosure lower
the risk but do not remove it.
Filing is the account owner's decision.

### Draft issue (do not file as-is)

Do not post this as-is.
It is kept for the account owner's decision;
readiness item 7 is not run,
and posting is outside this run's authority.

~~~md
Title: Monorepo task loading is quadratic with config_roots, and root task names reload every project

### What were you trying to do when you hit this?

Run a single task in a large monorepo that uses `[monorepo].config_roots`:

```sh
mise run //package/container-limit/core:lint:types
```

The repository has 253 project configs under `package/*/*` and 3,312 task definitions.
The task itself is a TypeScript one that runs quickly, but every mise invocation spends seconds
loading tasks before it starts.

### What you ran

On mise 2026.12.8 and 2026.12.10:

```sh
mise run //package/container-limit/core:lint:types
mise tasks --all --hidden --json
```

The root `mise.toml` has:

```toml
monorepo_root = true

[monorepo]
config_roots = ["package/*/*"]
```

Each package config extends root templates such as `extends = "lint:types"`;
the root config has `[task_templates]` and no `[monorepo].task_defaults`.
`MISE_TIMINGS=2 mise run //package/container-limit/core:lint:types` shows four
`load_all_tasks 3312` steps in one invocation.

I also reproduced this fixture with both `[monorepo].task_defaults` and a
project-local `[task_templates]` entry:

```toml
# mise.toml
monorepo_root = true

[monorepo]
config_roots = ["packages/*"]

[monorepo.task_defaults.build]
description = "workspace default build description"
env = { FROM_ROOT_DEFAULT = "root-default-value" }
run = "echo root-default-build"

[monorepo.task_defaults.check]
description = "workspace default check description"
run = "echo root-default-check"

[task_templates.root-template]
description = "root template description"
run = "echo root-template-body"

[tasks.root-task]
run = "echo root-task-body"
```

```toml
# packages/a/mise.toml
[task_templates.project-template]
description = "project template from package a"
run = "echo project-template-body"

[tasks.lint]
extends = "project-template"

[tasks.build]
run = "echo package-a-build"
```

```toml
# packages/b/mise.toml
[tasks.build]

[tasks.check]

[tasks.test]
extends = "root-template"
```

```toml
# packages/c/mise.toml
[tasks.build]
description = "package c overrides build description"
run = "echo package-c-build"
```

`mise tasks --all --hidden --json` lists the same seven tasks on both versions, but the
timings show the cost.

### What happened

`mise run //package/container-limit/core:lint:types` took 7.70 to 10.07 seconds of processor
time on 2026.12.8 and 7.40 to 9.30 seconds on 2026.12.10 over four interleaved runs each.
`mise tasks --all --hidden --json` took 2.37 to 2.99 seconds and 2.45 to 2.87 seconds.
The fixture with one root task and seven tasks loads all seven tasks four times in one task run
under version 2026.12.8.

Root cause from source inspection:

- `collect_task_definitions` in `src/config/mod.rs` calls `workspace_task_defaults`, which expands
  and desymlinks every `[monorepo].config_roots` entry before checking
  `!config.task_defaults.is_empty()`.
  `with_project_templates` calls `collect_task_definitions` for every project and keeps only
  `.templates`, discarding `.workspace_defaults`, so the expansion repeats for every project and
  grows with the square of the number of config roots.
  See `src/config/mod.rs:6214-6234`, `6238-6274`, and `7636-7666` at tag `v2026.12.8`
  (`9e8c0717278007d8cb2a727d0b4813961c9d94f0`).
- `extract_monorepo_path` returns `Some("")` for a root task name like `//:root-task`;
  `resolve_depends` in `src/task/mod.rs:2283-2295` and `src/task/task_list.rs:766-777`
  passes it to `TaskLoadContext::path_hints`, and `should_load_subdir` in
  `src/task/task_load_context.rs:181-195` tests `subdir_path.starts_with(Path::new(""))`,
  which is true for every project.
  Root task names therefore make dependency resolution load every project again.

Suggested fix, prototyped against default branch `98625e966ffb0bb57fa24cf581ce4d7a2f359c88`:
extract a template-only collector and use it in `with_project_templates` and
`resolve_template_for_late_task`, return early in `workspace_task_defaults` when
`config.task_defaults` is empty, and ignore empty path hints in `resolve_depends` and
`should_load_subdir` (with a unit test for the empty hint).
The prototype keeps all 3,312 definitions and the fixture's task defaults and templates,
cuts the task run's processor time from 7.70-10.07 seconds to 0.81-1.34 seconds, and leaves
the task list at 0.76-0.99 seconds, all measured in four interleaved runs each.
The patch also adds no behavior change for non-empty path hints.

### Version

`mise --version`:

```text
2026.12.8 linux-x64 (2026-12-15)
2026.12.10 linux-x64 (2026-12-16)
```

*AI-assisted — Tool: Pi coding agent; model: rate-limit-fallback/writer; version: unavailable.*
~~~

[v12-8-collect]: https://github.com/jdx/mise/blob/9e8c0717278007d8cb2a727d0b4813961c9d94f0/src/config/mod.rs#L6214-L6234
[v12-8-defaults]: https://github.com/jdx/mise/blob/9e8c0717278007d8cb2a727d0b4813961c9d94f0/src/config/mod.rs#L6238-L6274
[v12-8-templates]: https://github.com/jdx/mise/blob/9e8c0717278007d8cb2a727d0b4813961c9d94f0/src/config/mod.rs#L7636-L7666
[v12-10-collect]: https://github.com/jdx/mise/blob/f14c5773159f1c1e4ad552b967f870cc0b3c5c6e/src/config/mod.rs#L6388-L6409
[v12-10-defaults]: https://github.com/jdx/mise/blob/f14c5773159f1c1e4ad552b967f870cc0b3c5c6e/src/config/mod.rs#L6412-L6448
[v12-10-templates]: https://github.com/jdx/mise/blob/f14c5773159f1c1e4ad552b967f870cc0b3c5c6e/src/config/mod.rs#L7811-L7841
[def-collect]: https://github.com/jdx/mise/blob/98625e966ffb0bb57fa24cf581ce4d7a2f359c88/src/config/tasks/definitions.rs#L42-L63
[def-defaults]: https://github.com/jdx/mise/blob/98625e966ffb0bb57fa24cf581ce4d7a2f359c88/src/config/tasks/definitions.rs#L66-L102
[def-late-template]: https://github.com/jdx/mise/blob/98625e966ffb0bb57fa24cf581ce4d7a2f359c88/src/config/tasks/definitions.rs#L557-L577
[def-templates]: https://github.com/jdx/mise/blob/98625e966ffb0bb57fa24cf581ce4d7a2f359c88/src/config/tasks/mod.rs#L693-L723
[def-extract]: https://github.com/jdx/mise/blob/98625e966ffb0bb57fa24cf581ce4d7a2f359c88/src/task/mod.rs#L4513-L4518
[def-path-hint]: https://github.com/jdx/mise/blob/98625e966ffb0bb57fa24cf581ce4d7a2f359c88/src/task/task_load_context.rs#L156-L161
[def-task-resolve]: https://github.com/jdx/mise/blob/98625e966ffb0bb57fa24cf581ce4d7a2f359c88/src/task/mod.rs#L2283-L2295
[def-list-resolve]: https://github.com/jdx/mise/blob/98625e966ffb0bb57fa24cf581ce4d7a2f359c88/src/task/task_list.rs#L766-L777
[def-should-load]: https://github.com/jdx/mise/blob/98625e966ffb0bb57fa24cf581ce4d7a2f359c88/src/task/task_load_context.rs#L165-L198
[def-alias-map]: https://github.com/jdx/mise/blob/98625e966ffb0bb57fa24cf581ce4d7a2f359c88/src/task/mod.rs#L4536-L4544
[docs-monorepo]: https://github.com/jdx/mise/blob/98625e966ffb0bb57fa24cf581ce4d7a2f359c88/docs/tasks/monorepo.md#L48-L81
[docs-workspace-defaults]: https://github.com/jdx/mise/blob/98625e966ffb0bb57fa24cf581ce4d7a2f359c88/docs/tasks/workspace-graph.md#L527-L566
[docs-templates]: https://github.com/jdx/mise/blob/98625e966ffb0bb57fa24cf581ce4d7a2f359c88/docs/tasks/templates.md#L276-L282
[contrib]: https://github.com/jdx/mise/blob/98625e966ffb0bb57fa24cf581ce4d7a2f359c88/CONTRIBUTING.md#L1-L8
[docs-contrib]: https://github.com/jdx/mise/blob/98625e966ffb0bb57fa24cf581ce4d7a2f359c88/docs/contributing.md#L6-L26
