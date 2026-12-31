# Pants 2.34.0 reads a listed file after the build step beside it deleted it, and ends the task before it starts

Status:
**Written by Claude**,
unapproved and non-final.
The source was read and the throwaway project in this page was run on 2026-12-24,
and the variants of "What renaming into place changes" on 2026-12-25.
The repository mends its committed `BUILD` files and its builds,
and guards both with tests.
Open work:
what "What stays exposed" describes.

## Symptom

In GitHub run 51706823465 on `main`,
job "heavy Linux checks",
check `logger-fuzz`,
at 2026-12-25T02:47Z,
`//package/logger/core.fuzz:test.unit` ended before a single test ran:

```text
# the job's log
InvalidFieldException: The 'source' field in target //package/logger/core/dist/final/neutral/types-C_ALv8j6.d.mts:../../../../../../workspace_sources_package_logger_core.fuzz must have 1 file, but it had 0 files.
```

The log printed `Unmatched glob` warnings for files of `package/logger/core/dist/final/neutral`
about two hundred milliseconds after the two Rolldown builds of `package/logger/core` started.

The same fault can end with a second message,
when the file goes away between Pants finding it and Pants reading it:

```text
# the throwaway project of this page, watcher off
IntrinsicError: Snapshot failed: Failed to digest inputs: ... Failed to open "<project>/pkg/dist/f0.txt": No such file or directory (os error 2)
```

The shape that triggers it:
one Pants invocation holds both a step that deletes and writes files of the checkout,
and a `files` target that matches those files.
The two can be named by one target,
or sit any number of `execution_dependencies` apart,
or in two branches of one task.

## Root cause

Pants lists a `files` target early and reads its files later.
Nothing in `execution_dependencies` orders those two against a sibling's process.

What each claim rests on:

- Observed in the CI log:
  the error and the list it names,
  the warnings soon after the builds started,
  two retries of `determine_source_files`,
  and the error printed after the builds had ended.
- Read in the source of Pants 2.34.0:
  the files are listed before any dependency is hydrated,
  they are read while the dependencies run,
  and the failed count raises.
- Inferred:
  the browser build of `package/logger/core` removed the file between those two,
  since it writes the folder the error names and empties it first.
  The CI job itself was not reproduced.

First,
a task's dependencies are turned into targets,
which expands every `files` generator into one target per matched file
([`adhoc_process_support.py`][resolve-environment]):

```python
# src/python/pants/core/util_rules/adhoc_process_support.py (release_2.34.0, lines 351-367)
    transitive = await transitive_targets(
        TransitiveTargetsRequest(execution_dependencies), **implicitly()
    )
    # ...
    sources, pkgs_per_target = await concurrently(
        determine_source_files(
            SourceFilesRequest(
                sources_fields=[tgt.get(SourcesField) for tgt in all_dependencies],
                for_sources_types=(SourcesField, FileSourceField),
                enable_codegen=True,
            )
        ),
```

The line that lists the files is `path_globs_to_paths`,
reached through [the file generator rule][generate-file-targets] and [`resolve_source_paths`][resolve-source-paths]:

```python
# src/python/pants/engine/internals/graph.py (release_2.34.0, lines 1518-1525)
async def resolve_source_paths(
    request: SourcesPathsRequest, unmatched_build_file_globs: UnmatchedBuildFileGlobs
) -> SourcesPaths:
    sources_field = request.field
    path_globs = sources_field.path_globs(unmatched_build_file_globs)
    paths = await path_globs_to_paths(path_globs)
```

Then every dependency is hydrated at once
([`source_files.py`][determine-source-files]).
With `enable_codegen=True`,
hydrating a dependency that is an `adhoc_tool` runs its process,
so the build runs while the listed files are read.
The engine runs a bounded window of these at a time
([`gen_all`][gen-all]),
so reading a long list takes long.

Each listed file is globbed again on its own and checked
([`hydrate_sources`][hydrate-sources]):

```python
# src/python/pants/engine/internals/graph.py (release_2.34.0, lines 1477-1482)
    path_globs = sources_field.path_globs(unmatched_build_file_globs)
    snapshot = await digest_to_snapshot(**implicitly({path_globs: PathGlobs}))

    input_validation_failure = None
    try:
        sources_field.validate_resolved_files(snapshot.files)
```

A `file` target's `source` field expects one file
([`expected_num_files`][one-file]),
and the line that raises is in Rust
([`source_fields.rs`][raise]):

```rust
// src/rust/engine/src/externs/target/source_fields.rs (release_2.34.0, lines 195-202)
                return Err(raise_invalid_field(
                    py,
                    format!(
                        "The {alias_repr} field in target {address} must have \
                         {expected_str}, but it had {num_str}.",
                    ),
                ));
```

### Which builds of this repository delete a file

- Until 2026-12-25T00:43:00-05:00 (commit `95c71ae4fd1`),
  `package/config/rolldown/src/index.ts` (browser output) and `index.client.ts` set `output.cleanDir` to `true`:
  Rolldown deleted every file of the folder before it wrote them,
  so any listed file of `dist/final/neutral` or `dist/client` could be missing.
  The CI failure was this one.
- All three shared configurations now rename each file into place
  (`package/config/rolldown/src/output-renamed-into-place.ts`) and then remove what the build did not make,
  so a file the build still makes is never missing,
  and a file it no longer makes,
  such as a chunk whose hashed name changed with the sources,
  is.
- No step of a committed build deletes its output before writing it any more.
  Until 2026-12-25,
  `package/file-manager/variant-electron` and `package/electron-infra/app-counter` removed their built folders
  in their first build step and two of their Rolldown configurations cleaned their folder,
  and `package/ssg/aquati.cat` started with `rm -rf dist`.
  Each of those builds now writes into a folder beside its output folder and moves the result in
  (`buildBesideAndMoveIn` of `package/config/rolldown`),
  and `package/monorepo-task/pants-build/src/no-build-empties-its-folder-before-it-writes.unit.test.ts`
  names a step that deletes first.
  `package/electron-infra/core` still removes `dist/distribution` before packaging an app into it:
  a release step that no list beside it reads.

### Does Pants retry here

Only what was invalidated while it was still running.
The engine retries a node whose result is the `invalidated` marker,
which is what prints `Filesystem changed during run: retrying`
([`graph/src/lib.rs`][retry]):

```rust
// src/rust/graph/src/lib.rs (release_2.34.0, lines 532-546)
            match entry.get_node_result(&context, entry_id).await {
                NodeResult {
                    result: Err(err), ..
                } if err == N::Error::invalidated() => {
                    // ...
                    info!(
                        "Filesystem changed during run: retrying `{}` in {:?}...",
                        node, self.invalidation_delay
                    );
                    sleep(self.invalidation_delay).await;
                    // fall through and retry
                }
```

A rule's own exception is not that marker.
It is sent to every caller and the node goes back to not started
([`graph/src/entry.rs`][rule-error]),
and `concurrently` fails on its first error
([`gen_all`][gen-all],
`future::try_join_all`).
So a retry happens only when the watcher reports the change before the error is raised.

In the CI log the engine retried `determine_source_files`,
the caller,
twice,
and the run still ended with the error of one listed file.
That retry did not save the run.
Why the last attempt still saw no file after the builds had written it again was not determined.

In the throwaway project,
with the watcher on,
Pants noticed in time,
retried `transitive_dependency_mapping` and finished the task.
With `--no-watch-filesystem` it failed in every run tried.
The watcher therefore decides the outcome by timing,
and it is no guarantee.

The mend does not end the retries.
The passing `logger-fuzz` run of the mended branch still printed the retry
and canceled and restarted both builds of `package/logger/core`.
No listed file was at stake there.
Inferred:
a build creating its `dist` folder changes a directory that Pants had listed.

### Two reads of one file with a rebuild between them

A listed file does not have to go missing.
When a rebuild replaces it with other bytes while its lists are being read,
one list can hold the old bytes and another the new ones,
and the run ends with a third message
(this checkout,
2026-12-31T13:01:52-05:00,
shortened):

```text
# pants --no-pantsd --print-stacktrace export-codegen //package/monorepo-task/core-exec:lint.types //package/monorepo-task/core-exec:test.unit //package/pi-shared/subagent-driver:lint.types
native_engine.IntrinsicError: Can only merge Directories with no duplicates, but found 2 duplicate entries in package/repository-link/check/dist/final/node:
`check.mjs`: 1.) file digest=72d57986… size=2938
`check.mjs`: 2.) file digest=9f7a53a4… size=2938
```

The trace ends in `determine_source_files`,
which merges what each list read
([`source_files.py`][merge-lists]):

```python
# src/python/pants/core/util_rules/source_files.py (release_2.34.0, lines 68-71)
    digests_to_merge = tuple(
        hydrated_sources.snapshot.digest for hydrated_sources in all_hydrated_sources
    )
    result = await digest_to_snapshot(**implicitly(MergeDigests(digests_to_merge)))
```

That error is a rule's own,
so it ends the run unless the engine cancels and repeats the rule first.

The watcher is part of the cause.
Pants reads a file as one node of its graph
([`digest_file.rs`][digest-file]) and every list that names the file shares the answer,
until the watcher reports a change and clears that node ([`context.rs`][clear-changed]).
So one run holds two versions only after such a report.
An earlier text of this section said the watcher only hides this error;
that was wrong.
Which step then lets the older answer through,
where the engine should have repeated the whole rule,
was not traced.

What was seen on 2026-12-31:

- Two ordinary runs that each named several tasks ended this way,
  on `package/repository-link/check` and on `package/env-local-json/core`.
- With one stale `check.mjs` put in place before each run,
  the command in this section passed twice and failed the third time.
  The first digest was the stale file's and the second the rebuilt file's.
- With every built file those tasks build made stale before each run,
  in turns over four rounds:
  the tasks in one command failed in two of the four;
  the same command with `--no-watch-filesystem` in none;
  one command for each task in none,
  and none of those printed a single retry.
- A throwaway project with two lists over three files that a build rewrote,
  once or hundreds of times,
  passed all 21 runs with a rewrite,
  by retrying in 15 of them.
  It does not reproduce the error.

It takes built files that differ from what the build makes now:
older sources,
or an older build tool,
which changes the hashed names a file imports.

Name one task in each command.
No task lists what its own steps write,
which the guard named under "Verified workarounds" checks,
so nothing changes a listed file while that command reads it.
The push checks already run this way.
Tradeoffs:
each further command took 1.2 to 1.8 seconds more than the same tasks together
(two tasks and a build in turns,
runs without a disturbance),
shared builds are checked again,
and it does not cover the aggregate tasks of the repository root
or two Pants commands at once in one checkout.

`--no-watch-filesystem` is no replacement:
without the watcher a file that a build removes ends the run,
as "What renaming into place changes" shows.

### A task that writes a file it lists never ends

The loop that prints the retry counts no attempts.
A task that itself changes a file or a folder among its inputs is therefore canceled near its end and started again,
each time it runs.

On 2026-12-28 a fuzz task of `package/xml-edit/core-rust.fuzz` with a planted finding did that for 25 minutes,
once in every 32 seconds,
until the job was canceled (run 52196589971):

```text
# the job's log
[INFO] Filesystem changed during run: retrying `@rule(pants.core.util_rules.adhoc_process_support.run_prepared_adhoc_process(environment:workspace))` in 500ms...
[INFO] Canceled: Running the `adhoc_tool` at package/xml-edit/core-rust.fuzz:smoke (31.6s)
[INFO] Starting: Running the `adhoc_tool` at package/xml-edit/core-rust.fuzz:smoke
```

`cargo fuzz` writes the input it found under `artifacts/`,
and the task listed `artifacts/**` among its inputs.
So a finding could end the task neither red nor green.

What a task writes is no input of it:
take it out of the task's lists,
and name its folder in `pants_ignore` of `pants.toml`,
because a `**/*` glob of a target beside it still lists it.
The cost is that no task can take a file of such a folder as an input.

## Verification

Version:
Pants 2.34.0,
tag `release_2.34.0`,
commit `a174b8e950d2ca828c353f5353a6dd75129815de`.

The throwaway project,
in an empty folder:

```toml
# pants.toml
[GLOBAL]
pants_version = "2.34.0"
backend_packages = ["pants.backend.experimental.adhoc"]
pants_ignore = [".*/"]
pants_ignore_use_gitignore = false

[anonymous-telemetry]
enabled = false

[environments-preview.names]
workspace = "//:workspace"
```

```python
# BUILD
experimental_workspace_environment(name="workspace")

system_binary(name="node", binary_name="node", fingerprint_args=["--version"])
```

```js
// pkg/build.mjs: delete the output, wait, write it again, as Rolldown's cleanDir does
import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
rmSync('dist', { recursive: true, force: true });
await new Promise((resolve) => setTimeout(resolve, 10000));
mkdirSync('dist', { recursive: true });
for (let i = 0; i < 5; i += 1) writeFileSync(`dist/f${i}.txt`, 'built');
```

```python
# pkg/BUILD
files(name="sources", sources=["build.mjs"])
files(name="build_outputs", sources=["dist/**"])
# many files, so that listing them takes long enough for the build beside them to have deleted its folder
files(name="many", sources=["many/**"])

adhoc_tool(
    name="build",
    runnable="//:node",
    args=["build.mjs"],
    execution_dependencies=[":sources"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
)

adhoc_tool(
    name="step_that_builds",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":build"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
)

adhoc_tool(
    name="step_that_lists_the_built_folder",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":build_outputs", ":many"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
)

adhoc_tool(
    name="step_that_leaves_the_built_folder_out",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":many"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
)

adhoc_tool(
    name="task_that_races",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":step_that_builds", ":step_that_lists_the_built_folder"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
)

adhoc_tool(
    name="task_mended",
    runnable="//:node",
    args=["-e", ""],
    execution_dependencies=[":step_that_builds", ":step_that_leaves_the_built_folder_out"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
)

# a process that starts after the build has ended and copies the folder into its own sandbox
adhoc_tool(
    name="build_outputs_after_build",
    runnable="//:node",
    args=["-e", "require('node:fs').cpSync('pkg/dist', '{chroot}/pkg/dist', { recursive: true })"],
    execution_dependencies=[":build"],
    workdir="/",
    environment="workspace",
    cache_scope="session",
    output_directories=["pkg/dist"],
)

# runs in a sandbox, so it sees only what its execution_dependencies give it
adhoc_tool(
    name="sandboxed_reader",
    runnable="//:node",
    args=["-e", "console.log('READ', require('node:fs').readdirSync('dist').sort().join(','))"],
    execution_dependencies=[":sources", ":build_outputs_after_build"],
    workdir=".",
    outputs_match_mode="allow_empty",
    log_output=True,
)
```

```sh
# seed.sh: the state an earlier build left, run in the project's root before each run
mkdir --parents pkg/dist pkg/many
rm --recursive --force pkg/dist/*
node -e "const fs = require('node:fs'); for (let i = 0; i < 5; i += 1) fs.writeFileSync('pkg/dist/f' + i + '.txt', 'old'); for (let i = 0; i < 4000; i += 1) fs.writeFileSync('pkg/many/m' + i + '.txt', 'x');"
```

```sh
# run.sh: each goal of the project after a fresh seed
for goal in "--no-watch-filesystem //pkg:task_that_races" "--watch-filesystem //pkg:task_that_races" "--no-watch-filesystem //pkg:task_mended" "--no-watch-filesystem //pkg:sandboxed_reader"; do
  sh seed.sh
  pants --no-pantsd --no-local-cache --local-store-dir="$PWD/.store" ${goal% *} export-codegen ${goal#* }
  echo "${goal}: exit $?"
done
```

What fails:

- `task_that_races` with the watcher off:
  `IntrinsicError: Snapshot failed`,
  naming a file of `pkg/dist`.

What works:

- `task_that_races` with the watcher on,
  after a retry.
- `task_mended`,
  which names no list of the folder its build writes.
- `sandboxed_reader`,
  which reads the files the build made and none of the old ones.

## Verified workarounds

- Leave the folders a task's build steps write out of the task's lists,
  which the committed `BUILD` files do.
  A list named `..._without_built_...` or `..._without_generated_...` keeps every other built folder.
  Where a step listed a folder that only another step of the same task built,
  it now runs that build too,
  which Pants runs once in an invocation.
  Tradeoffs:
  the built files are no longer part of the task's input digest,
  which keeps a cached answer honest only while every step that writes the folder is `cache_scope="session"`
  and the task declares what that step reads
  (the cache side of this is in
  [Pants replays a workspace success result without writing the checkout](pants-workspace-cache-replay-skips-checkout-writes.md));
  the number of list targets grows.
- For a task that runs in a sandbox and reads a built folder,
  take the folder from a step that runs after the build and copies it into `{chroot}`.
  A workspace process's outputs are collected from its sandbox and not from the checkout
  ([`workspace.rs`][workspace-outputs],
  [`local.rs`][output-root]),
  so `output_directories` alone collects nothing.
  The order holds because a task's process is started only once all its dependencies are hydrated,
  and hydrating the build runs it
  ([`resolve_execution_environment`][resolve-environment]).
  Tradeoff:
  one more process in every run,
  which took under half a second in the runs here,
  and the folder is copied once more.

The guard is `package/monorepo-task/pants-build/src/no-task-lists-a-folder-while-it-is-built.unit.test.ts`.
It reads every committed `BUILD` file and names the task,
the build step and the list.
The `BUILD` files are written by hand,
so the guard is what keeps a new task from being set up this way.

On the mended branch,
GitHub run 51725482061 passed check `logger-fuzz`,
`//package/logger/core.fuzz:test:unit` with it.
One green run shows nothing about a race that did not strike every time.
The claim that these lists can no longer end a task rests on the guard,
which shows that no task names a list holding what its steps write,
and on the throwaway project.

## What does not work

- Ordering with `execution_dependencies`:
  `_step_1` depending on `_step_0` orders the two processes,
  but `_step_1`'s lists are listed before `_step_0`'s build runs.
- Counting direct dependencies only:
  most cases of this repository sat one or more steps further down.
- Relying on the engine's retry:
  the CI run retried and still failed.
- `output_directories` on a workspace step without copying into `{chroot}`:
  the sandboxed reader saw no folder.

## What renaming into place changes

The throwaway project of this page,
with its build replaced by the one in this section,
run three times for each variant,
with and without the watcher.
Times are 2026-12-25 between 01:06 and 01:16 at -05:00.

- Delete the folder,
  wait,
  write it again (the control):
  failed in all three runs without the watcher,
  with `Snapshot failed`.
- Rename the same bytes over each file,
  again and again (a rebuild of unchanged sources):
  passed in all runs.
- Rename other bytes over each file once (a change that renames no file):
  passed in all runs.
- Rename other bytes over each file again and again:
  one of the three runs without the watcher failed with a third message,
  `IntrinsicError: ... Missing digest`,
  because a file Pants had hashed was replaced before Pants stored it.
- Rename into place and remove one old name (a hashed chunk renamed):
  failed in all three runs without the watcher,
  with `Snapshot failed`.
- Every variant passed in every run with the watcher on,
  by retrying.
  The CI run of "Symptom" shows that a retry is no guarantee.
- The task whose lists leave the folder out passed with and without the watcher.

```js
// pkg/build.mjs: how a build puts its output in place over five files of the text "built"; mode.txt names the variant
import { mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs';
const mode = readFileSync('mode.txt', 'utf8').trim();
const pause = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const place = (name, text) => { writeFileSync('.dist.building/' + name, text); renameSync('.dist.building/' + name, 'dist/' + name); };
if (mode === 'clean') {
  rmSync('dist', { recursive: true, force: true });
  await pause(8000);
  mkdirSync('dist', { recursive: true });
  for (let i = 0; i < 5; i += 1) writeFileSync('dist/f' + i + '.txt', 'built');
} else {
  mkdirSync('.dist.building', { recursive: true });
  const until = Date.now() + 8000;
  let rounds = 0;
  do {
    for (const i of mode === 'newname' ? [0, 1, 2, 3, 5] : [0, 1, 2, 3, 4]) {
      place('f' + i + '.txt', mode === 'same' || mode === 'newname' ? 'built' : 'changed'.repeat(1 + (rounds % 50)));
    }
    if (mode === 'newname') rmSync('dist/f4.txt', { force: true });
    rounds += 1;
    await pause(2);
  } while ((mode === 'same' || mode === 'changing') && Date.now() < until);
  await pause(Math.max(0, until - Date.now()));
  rmSync('.dist.building', { recursive: true, force: true });
}
```

## What stays exposed

A listed file that the build still makes is never missing,
though two lists can read different versions of it
([two reads of one file](#two-reads-of-one-file-with-a-rebuild-between-them)).
A file a rebuild no longer makes is missing,
and with the builds as they are that takes a checkout whose built files are older than its sources:
a chunk is named by a hash of its content,
so a changed chunk gets another name and the old one is removed.
A CI job starts from a fresh checkout and builds from one set of sources,
so it does not meet this.
The one build whose chunk names changed from unchanged sources was mended
([the declaration plugin's early load](rolldown-with-rolldown-plugin-dts-builds-different-javascript-from-the-same-sources.md)).

Because of that case the lists stay as they are.
The throwaway project removes the old name early in the build,
where a real build removes it at its end,
so how often a real task still reads its list that late was not measured.

Outside a task's own steps,
the same case is all that is left:

- The repository root's aggregate tasks run many packages' tasks in one invocation,
  where one package's task lists a folder that another package's task builds.
  On 2026-12-25,
  `//:test.unit` and `//:_test_step_0` had 198 lists holding 21 built folders that steps of the same task write,
  three of them with a hashed chunk name
  (`logger/core`'s two and `desktop-notification/core`'s Node output);
  `//:lint` and `//:_lint_step_0` had 221 lists and 21 folders,
  six with a hashed chunk name
  (`config/oxlint`,
  `css/cli`,
  `mvm/cli`,
  `mutation-test/cli`,
  `terminal-exec/cli` and `test-harness/core-matrix`).
  No step of any of them deletes before it writes.
  The push checks run one task in each invocation and do not meet the pairing at all.
- `package/config/oxlint:lint` lists the package's `dist` in `lint.types` beside `lint.oxlint`,
  which builds the shared Oxlint configuration only when it is missing or older than its sources.
  A type check builds nothing here,
  so the guard leaves that one pairing out.
- Two Pants processes working in one checkout,
  where one rebuilds a folder while the other reads its list.

Some writers put a file in place by writing over it,
TypeScript compiles and a few Rolldown configurations of their own among them.
A listed file is then there but may be read half written,
which the run under "What renaming into place changes" showed can end a task with `Missing digest`
when it happens again and again.

## Upstream filing decision

Do not file.
`.out-of-scope/` holds no entry for Pants.
Searches of `pantsbuild/pants` issues and pull requests on 2026-12-24
(`must have 1 file, but it had 0 files`,
`files target generated concurrently execution_dependencies deleted`,
`Filesystem changed during run InvalidFieldException`,
`file deleted between listing and hydration`,
`workspace environment build output race files target`) found no report of this.
A search on 2026-12-31 for `Can only merge Directories with no duplicates` found reports about other causes only,
judged by their titles.

1. Is it upstream's fault:
   not clearly.
   The graph declares a process that rewrites files another part of the graph reads,
   and the workspace environment asks its users to keep processes reproducible.
2. Can upstream fix it:
   yes,
   for example by reading the listed files before any codegen process starts.
3. Is the use supported:
   workspace environments are experimental.
4. Would the project welcome our filing:
   no.
   Its contribution page says issues,
   discussions and pull request descriptions ["must be composed by a human"][llm-notice].
5. Will they likely fix it:
   unknown.
6. Prototype:
   none,
   because constraints 1 and 4 do not hold.

No work in progress on these lines was searched for beyond the queries named here.
A person who files this takes the usual risk of a report being closed or their account being judged by it,
and the decision to file is theirs.

~~~text
# draft, do not file as-is: the project asks that issues are written by a person
Title: A files target can be read after a sibling codegen process deleted the file it listed

With workspace environment adhoc_tool targets, execution_dependencies that hold both a process that deletes and writes
files and a files target matching them fail with "must have 1 file, but it had 0 files": the generated targets are
listed before codegen runs and hydrated while it runs.
~~~

[resolve-environment]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/python/pants/core/util_rules/adhoc_process_support.py#L351-L372
[generate-file-targets]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/python/pants/engine/internals/graph.py#L1909-L1920
[resolve-source-paths]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/python/pants/engine/internals/graph.py#L1518-L1525
[determine-source-files]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/python/pants/core/util_rules/source_files.py#L49-L62
[digest-file]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/rust/engine/src/nodes/digest_file.rs#L13-L32
[clear-changed]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/rust/engine/src/context.rs#L829-L849
[merge-lists]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/python/pants/core/util_rules/source_files.py#L68-L71
[gen-all]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/rust/engine/src/nodes/task.rs#L149-L182
[hydrate-sources]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/python/pants/engine/internals/graph.py#L1475-L1486
[one-file]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/rust/engine/src/externs/target/source_fields.rs#L686-L689
[raise]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/rust/engine/src/externs/target/source_fields.rs#L189-L202
[retry]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/rust/graph/src/lib.rs#L529-L548
[rule-error]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/rust/graph/src/entry.rs#L759-L775
[workspace-outputs]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/rust/process_execution/src/workspace.rs#L156-L158
[output-root]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/rust/process_execution/src/local.rs#L466-L472
[llm-notice]: https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/docs/docs/contributions/index.mdx#L48
