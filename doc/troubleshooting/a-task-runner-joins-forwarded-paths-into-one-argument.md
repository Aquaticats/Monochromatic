# mise and this repository's task CLI join forwarded paths into one string, so a whole-tree lint dies on `spawn E2BIG`

Status:
unapproved and non-final.
Written 2026-12-06 by the round that fixed the step,
on this machine's `monochromatic-lint`,
`mise` and kernel;
no reviewer from another vendor has read it.

## Symptom

`push-checks.yml` run 47677572586 (2026-12-06T17:11:14Z),
its quick job's step "Lint the changed Markdown,
Rust and workflow files",
ended red with two lines and nothing linted:

```text
task-run [failed] "lint:monochromatic-lint"
Error: spawn E2BIG
```

The step runs `package/monorepo-task/core-exec/src/ci-push-checks-lint-changed.ts`,
which had no record to read,
so the plan gave it the range `whole-tree`.
It listed every tracked static file the check's pathspecs name,
11,914 paths and 814,151 bytes including the NUL that ends each,
and handed them to the task runner as `task-run lint:monochromatic-lint -- <paths>`.
The child that would have been the linter never started,
so the step linted nothing and reported a failure it could not name.

The same shape reaches `mise` instead of `task-run` when a person runs
`mise run lint:monochromatic-lint -- <a long list>`:
a task body written as an inline `node -e` script receives the words pasted inside that script,
which [the mise doc](./mise-inline-task-arguments-land-in-the-script.md) traces through `append_inline_args`.

## Root cause

Three things in a row.

First,
the task route builds one string out of the words it is given.
This repository's task CLI writes all of a task's forwarded words into one environment variable,
`usage_args`,
which a task body reads when mise's own parser never ran:

```ts
// package/monorepo-task/cli/src/task-arguments.ts:120-130
  if (options.length === 0) {
    /**
     Undeclared tasks receive all words both as argv and through usage_args.
     */
    const raw = [
      ...argv,
      ...rest,
    ];
    if (raw.length > 0)
      env.usage_args = shellJoin(raw,);
    return env;
  }
```

`shellJoin` is one space between shell-quoted words
(`package/monorepo-task/cli/src/task-arguments.ts:84`),
and the variable reaches the child's environment in `package/monorepo-task/cli/src/task-execution.ts:387-398`,
which merges `...usage` into the environment the child is started with.
So the 11,914 paths became one 814,151-byte environment string.

Second,
the kernel refuses one argument or environment string that long.
`MAX_ARG_STRLEN` is 32 pages:

```c
/* /usr/src/linux-cachyos/include/uapi/linux/binfmts.h:15 */
#define MAX_ARG_STRLEN (PAGE_SIZE * 32)
```

and `man 2 execve` names the answer in its `ERRORS` section:
"E2BIG The total number of bytes in the environment (envp) and argument list
(argv) is too large,
an argument or environment string is too long,
or the full path of the executable is too long."

Third,
`execve`'s refusal arrives in the parent as a failed start.
The task CLI starts the linter with `spawn`
(`package/monorepo-task/cli/src/task-process.ts:55-66`),
`once(child, 'close')` rejects on the child's `error` event,
and the rejection escapes as `Error: spawn E2BIG` with `errno: -7` and `syscall: 'spawn'`.

Two earlier readings of this defect were wrong and are named here so the next investigator does not re-derive them.

- "The step passes too many arguments,
  so the argument *vector* is too long."
  Measured false:
  11,914 separate arguments totalling 786 KB start `/bin/true` happily
  (portable probe under [Verification](#verification)).
  It is one *string* that is refused,
  not many.
- "`ARG_MAX` is the limit to compare against,
  and `getconf ARG_MAX` reads it."
  Measured false for this route:
  `getconf ARG_MAX` answers 2,097,152 on this machine,
  which 814,151 bytes fits,
  and the start is refused anyway.

## Verification

Measured 2026-12-06 on this machine,
kernel 7.3.6-3-cachyos,
`monochromatic-lint` from `~/.cache/toolchain-bin`,
node v26.14.0.

The boundary,
one process per line,
`getconf PAGESIZE` answering 4096:

```text
131071 bytes as one argv string -> status 0 | as one env string -> E2BIG
131072 bytes as one argv string -> E2BIG    | as one env string -> E2BIG
131073 bytes as one argv string -> E2BIG    | as one env string -> E2BIG
```

Portable form of the same probe:

```ts
// one argv string of N bytes, and one environment string whose name is PROBE
import { spawnSync } from 'node:child_process';
for (const length of [131_071, 131_072]) {
  const asArgv = spawnSync('/bin/true', ['x'.repeat(length)]);
  const asEnv = spawnSync('/bin/true', [], { env: { ...process.env, PROBE: 'x'.repeat(length) } });
  console.log(length, asArgv.error?.code ?? asArgv.status, asEnv.error?.code ?? asEnv.status);
}
```

The environment string is refused one byte earlier than the argument string
because the variable's own name counts in the same string.

The failing route,
with the real task CLI,
the real root task and a stand-in linter first on `PATH` so nothing is linted:

```sh
# <stand-in-folder>/monochromatic-lint, executable
#!/usr/bin/env bash
printf 'stand-in monochromatic-lint: %s path argument(s)\n' "$#"
printf 'stand-in monochromatic-lint: usage_args holds %s byte(s)\n' "${#usage_args}"
```

```sh
mapfile -t FILES < <(git ls-files -- '*.md' '*.mdx' '*.rs' \
  '.github/workflows/*.yml' '.github/workflows/*.yaml' \
  '.github/actions/**/action.yml' '.github/actions/**/action.yaml')
PATH="<stand-in-folder>:$PATH" node package/monorepo-task/cli/src/run.ts \
  lint:monochromatic-lint -- "${FILES[@]}"
```

It ends with the two lines of [Symptom](#symptom) and the stack of
`runTaskProcess` at `package/monorepo-task/cli/src/task-process.ts:65`.

The same command,
cut down to the first paths of the list,
shows which string is refused and which count is not:

```text
--- first 1900 paths:
task-run [started] "lint:monochromatic-lint"
stand-in monochromatic-lint: 1900 path argument(s)
stand-in monochromatic-lint: usage_args holds 127511 byte(s)
task-run [completed] "lint:monochromatic-lint"
--- first 2000 paths:
task-run [started] "lint:monochromatic-lint"
task-run [failed] "lint:monochromatic-lint"
Error: spawn E2BIG
```

1,900 paths travel as 1,900 arguments and as one 127,511-byte `usage_args` string,
and the start succeeds;
2,000 paths push that same string past the kernel's limit and the start fails
before the linter runs.

The fixing route,
same words,
no task runner,
which is what `ci-push-checks-lint-files.ts` now does:
every path is an argument of its own,
so no string is longer than a path.

```ts
// the same 11,914 words as separate arguments, in one process
import { spawnSync } from 'node:child_process';
const words = Array.from({ length: 11_914 }, () => 'x'.repeat(66));
console.log(spawnSync('/bin/true', words).error?.code ?? 'started'); // started
```

## Verified workarounds

The lint check now uses three arms,
and each one is a workaround for a different face of the same limit:

- **A whole-tree range passes no path at all.**
  `monochromatic-lint` walks `.` when it is given none,
  so no list is built and no string is long.
  Tradeoff:
  the walk honours the linter's own ignore sources,
  which the pathspec list did not,
  so the 67 tracked static files under `package-paused/`,
  `package-deprecated/`,
  `.out-of-scope/` and the fuzz seed folder are skipped,
  as `mise run lint` skips them,
  and untracked static files are read,
  which the list never named.
- **A commit range passes one argument per path,
  straight to the linter.**
  Tradeoff:
  the step no longer goes through the task route,
  so a future change to the root `lint:monochromatic-lint` task body
  (`task.ts:375-378`,
  today the bare program name) is not picked up by this step,
  and the linter must be on `PATH`,
  which `repo-tools-setup` in that job already arranges for `file-enforcer`.
- **A range whose whole argument list the kernel refuses is linted as the whole tree.**
  The program reads the failed start's own `code` (`E2BIG`) and,
  for that code only,
  lints the whole tree,
  which covers every file the range names.
  Tradeoff:
  the findings of that run are the whole tree's,
  not the range's,
  and the log says so.
  Any other failed start (`ENOENT`) still ends the step with status 127.

The task route keeps its own limit:
`mise run lint:monochromatic-lint -- <paths>` still pastes the words into the script,
and `task-run lint:monochromatic-lint -- <paths>` still joins them into `usage_args`,
so both still refuse a list near or past 131 KB of joined text.
The workaround at that boundary is to pass a folder,
not the files under it,
or no paths at all.

Teaching a position to carry a list of its own was rejected:
see [What does not work](#what-does-not-work).

## What does not work

- **Splitting the list into several task calls.**
  Each call repeats the task's own prerequisites:
  `mise run lint:monochromatic-lint` depends on `fetch:rust-dependencies`
  (`mise.toml`,
  the `depends` above the task),
  which runs `cargo fetch --locked` once per locked package.
  Paying that per chunk costs more than the lint.
- **Raising the limit.**
  `MAX_ARG_STRLEN` is the kernel's,
  fixed at build time and identical for every process on the runner,
  so nothing in this repository can raise it.
- **Comparing the list against `getconf ARG_MAX`.**
  Measured in section `What does not work`:
  the total limit was not the one that fired.
  The per-string limit has no `getconf` name and no procfs file,
  so a run-time read of it would have to be a probe of the kernel itself rather than a lookup.
- **Passing the pathspecs instead of the changed files.**
  The linter takes paths and path globs,
  so a commit range could pass `*.md *.rs ...`,
  which lints the whole tree for every range,
  including a one-file change.
- **Passing a list through standard input.**
  `monochromatic-lint --help` has `--stdin` and `--stdin-filename` for one source document,
  and no option that reads a list of paths.

## Upstream filing decision

Nothing is filed,
and the 6-constraint check is walked here so a future reader can see why not.

1. Is it really upstream's fault?
   No.
   mise appends forwarded words to an inline command because that is its documented behaviour for inline TOML tasks
   ([the mise doc](./mise-inline-task-arguments-land-in-the-script.md#root-cause) quotes the doc and the code),
   and this repository's task CLI mirrors that behaviour in `usage_args` on purpose.
   The kernel refusing one long string is the documented `E2BIG` of `execve`.
2. Can upstream fix it?
   Not as a defect:
   there is nothing wrong on their side to fix.
   A request to carry arguments as a file would be a feature.
3. Are they supporting this use case?
   mise supports argv for file tasks and shebang tasks,
   which is the route it documents for arguments that are not options.
4. Would the repository welcome our contribution?
   Not checked,
   because 1 already settles it.
5. Will they likely fix it?
   Not applicable.
6. Has a minimal fix been prototyped?
   Not applicable:
   the fix belongs at this repository's boundary and is landed here
   (`package/monorepo-task/core-exec/src/ci-push-checks-lint-files.ts`).

`.out-of-scope/` holds no entry for mise or for argument limits
(`ls .out-of-scope/` read 2026-12-06).

## Related

- [mise appends a task's `-- --help` arguments to its inline `node -e` script](./mise-inline-task-arguments-land-in-the-script.md):
  the append itself,
  with its permalinks.
- `doc/planning/where-ci-wastes-runs-cache-and-checkout-time-measured-2026-12-06.md`,
  the entry for run 47677572586:
  the plan that gave the step a whole-tree range.
- `package/monorepo-task/core-exec/README.md`,
  "How the lint step reaches the linter":
  the three arms as the step documents them.
