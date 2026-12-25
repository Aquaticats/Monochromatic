# Pants 2.34.0 replays a workspace adhoc_tool success result without writing or restoring the checkout files

Status:
unapproved and non-final.
The source trace and the two-checkout control were checked on 2026-12-20.
The repository applies the consumer-side workaround to its committed `BUILD` files.
Open work:
none in this repository;
the upstream filing decision is below.

## Symptom

A workspace `adhoc_tool` whose effect is writing built files into the checkout
runs in checkout A with `cache_scope="success"` and writes its files there.
The same sources in checkout B exit 0,
print the cached build output,
and write no files into checkout B.
Checkout B keeps whatever stood in its output folder:
older files,
none,
or a clone's copy.
A later unit test or type check that reads those files can therefore be red or green
against files that are not the build of its sources.

## Root cause

Pants 2.34.0 offers four `adhoc_tool` cache scopes.
`pants/backend/adhoc/target_types.py:364-401`
([source][adt-cache-scope])
documents `from_environment`,
`success`,
`success_per_pantsd_restart` and `session`,
and maps them to `ProcessCacheScope`:

```python
# src/python/pants/backend/adhoc/target_types.py (release_2.34.0, lines 364-401)
class AdhocToolCacheScopeField(StringField):
    alias = "cache_scope"
    default = "from_environment"
    # ...
        - `success`: Cache successful executions of the process.
        - `session`: Only cache the result for a single Pants session.
    valid_choices = ("from_environment", "success", "success_per_pantsd_restart", "session")
```

A workspace environment defaults to `session` at
`pants/core/environments/target_types.py:409-414`
([source][workspace-default-scope]):

```python
# src/python/pants/core/environments/target_types.py (release_2.34.0, lines 409-414)
    @property
    def default_cache_scope(self) -> ProcessCacheScope:
        if self.val and self.val.has_field(LocalWorkspaceCompatiblePlatformsField):
            return ProcessCacheScope.PER_SESSION
        else:
            return ProcessCacheScope.SUCCESSFUL
```

`ProcessCacheScope.PER_SESSION` is described at
`pants/engine/process.py:33-50`
([source][process-cache-scope])
as "neither memoized in memory nor cached to disk",
while `SUCCESSFUL` is "Cached in all locations,
but only if the process exits successfully".
Setting `cache_scope="success"` on a workspace target overrides the workspace default.

`run_in_sandbox_request` passes the target's cache scope and workspace invalidation globs
into `AdhocProcessRequest` at `pants/backend/adhoc/adhoc_tool.py:94-109` and `:121-143`
([source][adt-tool]).
The invalidation globs are hashed by `compute_workspace_invalidation_hash`
at `pants/core/util_rules/adhoc_process_support.py:758-777`
([source][adhoc-process-support]).
The hash covers each matched path's metadata
(path,
kind,
length,
executable bit,
mode,
created time,
modified time and symlink target),
and is injected as the environment variable
`__PANTS_WORKSPACE_INVALIDATION_SOURCES_HASH` at `:799-803`.
It hashes source paths only;
it does not hash the process's output files.
`prepare_adhoc_process` passes `output_directories` and `output_files` into `Process`
at `:815-827`,
but a cached process result returns its stored digest to the caller,
not to the workspace checkout.
The workspace environment also sets
`use_working_directory_as_base_for_output_captures` to false at
`pants/core/environments/target_types.py:416-420`
([source][workspace-output-base]),
so declared outputs are captured relative to the build root and still do not restore the workspace.
In our fixture a workspace target with `output_directories=["dist"]` and success scope
wrote `dist/out.txt` on its first run and wrote nothing in the second checkout on a cache hit.

The earlier reading that `workspace_invalidation_sources` could include the output folder
was wrong:
adding `dist/**` made Pants hash the output while the process wrote it,
so the first run retried many times after "Filesystem changed during run"
and the unchanged repeat still missed.

## Verification

Version under test:
Pants 2.34.0,
pinned at `pants.toml:4` and installed from release tag `release_2.34.0`
(commit `a174b8e950d2ca828c353f5353a6dd75129815de`).
`pants --version` printed `2.34.0`.

Minimal fixture with two checkouts under one scratch root,
one shared local store,
the same `src/input.txt` hardlinked so its metadata matches,
and this package target:

```python
# package/demo/BUILD (stand-in)
files(name="sources", sources=["src/input.txt"])

adhoc_tool(
    name="build",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "import {mkdirSync, readFileSync, writeFileSync} from 'node:fs'; const text = readFileSync('src/input.txt','utf8'); mkdirSync('dist', {recursive:true}); writeFileSync('dist/out.txt', `built:${text}`);"],
    execution_dependencies=[":sources"],
    workdir=".",
    environment="workspace",
    cache_scope="success",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["src/input.txt"],
)
```

Failing pattern:

```sh
# fixture checkout B, after checkout A built the same target
pants --no-pantsd --local-store-dir=<shared store> export-codegen //package/demo:build
```

The command exited 0,
printed only `Writing generated files to dist/codegen`,
and `package/demo/dist/out.txt` did not exist.
With an older `dist/out.txt` already present in checkout B,
the same run exited 0 and left the older file unchanged.

Working pattern:
change only `cache_scope` to `session`;
checkout B ran `Running the adhoc_tool at package/demo:build` and wrote `built:hello`.
The repository's guard is
`package/monorepo-task/pants-build/src/build-cache-scope.unit.test.ts`,
which failed against the old committed `cache_scope="success"` setting
and passed after the change.

The published check catalog in the repository's `BUILD` files was also reproduced:
`//package/mvm/cli:build` with a stale `dist/final/node/index.mjs` exited 0 and left the stale file
under the earlier success scope;
under session scope it replaced the file.
The interleaved measurements are in
[`doc/planning/task-slice-pants-pilot.md`](../planning/task-slice-pants-pilot.md),
section "Checkout-writing targets after the cache-scope change".

## Verified workarounds

- Give every target whose effect is writing into the checkout `cache_scope="session"`:
  the write runs in every invocation and the checkout receives the build of its sources.
  Tradeoff:
  an unchanged repeat runs the build again;
  measured paired ratios were 2.78 for `package/mvm/cli:build`,
  4.21 for `package/ssg/aquati.cat:build` and 0.98 for
  `package/parallel-work-within-a-budget/core-rust:build`,
  where Cargo's own record keeps the repeat cheap.
- Keep `cache_scope="success"` only for read-only workspace targets,
  and put their built inputs (`:build_outputs` and
  `//:workspace_sources_<package>`) in `execution_dependencies`.
  Tradeoff:
  a built file change invalidates the cached check,
  which is the wanted behavior,
  and the dependency adds a digest of the workspace files.
  A folder that the same invocation's own build step writes is the exception:
  the task's lists leave it out,
  as
  [Pants reads a listed file after the build step beside it deleted it](pants-reads-a-listed-file-after-the-build-step-beside-it-deleted-it.md)
  describes.
- A sandboxed task with declared outputs can be reused across checkouts,
  but its outputs land in the sandbox or the codegen export,
  not in the checkout where people and later tasks read them.
  A separate materializer would be needed to copy them back.

## What does not work

- `workspace_invalidation_sources=["dist/**"]`:
  the output metadata changes while the process writes it,
  so Pants retries the process and the next unchanged repeat still misses.
- `output_directories=["dist"]` with success scope:
  the cache hit returns the stored digest but writes nothing into the checkout.
- Relying on `--no-local-cache` as the shipped answer:
  it passes the burden to every caller,
  which the repository's decision on deterministic hardening rejects.
- Keeping `cache_scope="success"` and trusting that another checkout has the files:
  a fresh worktree clone carries the main checkout's older built files.

## Upstream filing decision

Searches run on 2026-12-20 against `pantsbuild/pants`
(`gh search issues 'workspace cache_scope side effect'` and adjacent terms)
found no matching report;
the installed 2.34.0 source and help describe workspace execution as placing
reproducibility on the user and do not restore workspace outputs on a cache hit.

The six constraints:

1. Is it upstream's fault:
   the behavior follows from Pants' process cache storing inputs and output digests,
   while the workspace environment's writes are outside the captured outputs.
   The target field is documented and accepted on workspace targets,
   so an explicit success scope on a workspace write target silently drops the write.
2. Can upstream fix it:
   yes,
   Pants could refuse or warn on `cache_scope="success"` for a workspace target
   whose outputs are not declared,
   or restore declared outputs on a cache hit.
3. Are they supporting this use case:
   the workspace environment is experimental and its help says users must keep processes
   reproducible from declared inputs.
4. Would the repo welcome our contribution:
   this run is forbidden to post on GitHub;
   Pants' contribution guide requires a human-composed issue or PR description.
5. Will they likely fix it:
   unknown;
   no existing report or refusal was found.
6. Prototyped minimal fix:
   not done;
   no upstream clone was edited and nothing was posted.

Decision:
do not file or post anything.
The repository applies the consumer-side session-scope rule.

[adt-cache-scope]:
https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/python/pants/backend/adhoc/target_types.py#L364-L401
[workspace-default-scope]:
https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/python/pants/core/environments/target_types.py#L409-L414
[process-cache-scope]:
https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/python/pants/engine/process.py#L33-L50
[adt-tool]:
https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/python/pants/backend/adhoc/adhoc_tool.py#L94-L143
[adhoc-process-support]:
https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/python/pants/core/util_rules/adhoc_process_support.py#L758-L827
[workspace-output-base]:
https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/python/pants/core/environments/target_types.py#L416-L420
