# Mise usage arguments are not Node eval process arguments

This file records three separate incidents of mise task invocation.
Each incident has its own sections;
no upstream defect is asserted for any of them
(see "Upstream filing decision" at the end).

## Incident 1: Additional task names can be forwarded as ordinary arguments

### Symptom

This is a separate invocation mistake,
observed with mise 2026.10.0 on 2026-10-08.
The following command returned success but ran only the section-source matrix:

```sh
# Private consumer-contract directory: contract/integration/native-batch
mise --no-env --no-hooks run test:section-source-association test:builder test:render-owner --jobs 1
```

Process `proc_a236` logged the actual child command:

```text
# Relevant suffix of the child command printed by mise.
section-source-controls.test.mjs test:builder test:render-owner --jobs 1
```

The script did not consume those additional arguments.
Neither `test:builder` nor `test:render-owner` ran in that process.

### Cause

The current `mise run --help` states:

```text
# mise 2026.10.0: run --help
Usage: mise run [FLAGS] [TASK] [ARGS]…
Put mise flags before the task name; following arguments are passed to that task.
```

### Fix

Use separate invocations for the already-defined tasks,
or a task whose `run` array sequences the required commands.
The corrected invocation passed `proc_4b3c` and logged both task names:

```sh
# Private consumer-contract directory: contract/integration/native-batch
mise --no-env --no-hooks run test:builder && mise --no-env --no-hooks run test:render-owner
```

### Verification

Task exit success proves only the tasks actually invoked.
Check task labels and child commands before attributing verification to trailing names.
No upstream defect or filing is indicated:
this behavior matches the command's documented argument grammar.

## Incident 2: Undeclared path arguments can become inline JavaScript

### Symptom

On 2026-10-12,
`proc_3f44` attempted to restrict the inherited auto-mode formatter by appending source paths.
Its printed Node input ended with this shape:

```text
# Relevant suffix of the inline task input.
runWorkspaceNode('package/monorepo-task/core-exec', 'oxlint-wrapper', ['--fix']) package/pi-plugin/auto-mode/src/policy-data.ts
```

Node `26.11.1` reported `ERR_INVALID_TYPESCRIPT_SYNTAX` with `Expected ';', '}' or <eof>`.
The error occurred while parsing the inline task,
before the formatter ran.
This is an unsupported invocation of that task,
not an Oxlint finding in the named source file.

The no-argument invocation reached the configuration build in `proc_0d52`,
but terminated with `SIGTERM` without an Oxlint report or source changes.
The shared restricted slice then showed `oom_kill 1`;
the available kernel-journal query returned no matching entries,
so that counter does not identify the killed process.
This is separate from the invalid argument syntax.
At that checkpoint the 2-GiB limit remained unchanged.
A later relative journal query identified the actual `tsc` victim;
the user then authorized the verified 4-GiB correction described in
[Pi worker memory budget](pi-worker-memory-budget.md).

### Cause

The task did not declare or consume those path arguments,
so mise appended them to the inline task input.

### Fix

The auto-mode package's formatter and linter now declare variadic usage arguments
and decode `usage_args` through the existing `vars.parse_usage_args` helper.
They retain `vars.dispatch_workspace_node`,
`ensureOxlintConfig`,
and the original Oxlint wrapper.
No arguments still selects the package;
explicit paths select only those files without changing its rule configuration.
This task change still requires a successful real invocation.
Do not attribute package-wide coverage to a selected-file check.

### Verification

Note 2026-12-15T18:54:01-05:00:
`mise run toolchain:install` is today `mise run chromapm:install` (renamed 2026-12-14 in `f6f0e0ef8b`).
This record keeps the name of its time.

The same failure occurred on 2026-11-17:
`mise run toolchain:install -- --help` failed with the same Node diagnostic.
Mise appended `--help` to the inline source after `runMpmShadow(['install'])`.
Setting `usage_args` directly in the parent environment still launched an unscoped `mpm-shadow install`,
as shown by the child process arguments.
The build used a separate scratch `toolchain:install` task whose command explicitly named the locked tools.
The scoped task finished with `2 installed, 64 unchanged, 0 failed`.

The maintainer requested removal of the tools added by these runs.
The cleanup removed the new toolchain store and checkout launchers,
the pnpm and uv tools added by the runs,
and the Rust components and Android targets added to the existing nightly.
Both the removed managed pnpm and the CachyOS `pacman` package reported version `12.21.0`.
The [distro package manager decision](../decision/chromapm-adoption.md#distro-package-manager-preference-2026-11-17t163103-0500)
records the intended preference and the open handling of version mismatches and unavailable packages.

## Incident 3: Variadic usage arguments never reach the inline Node runner

### Symptom

A mise task declares variadic usage arguments,
but its inline Node runner receives no arguments.
The nested compositor then emits:

```txt
Error: parsing command-line arguments
Caused by:
    no client command given
```

The affected invocation supplied compositor and child arguments after `--`,
but `//package/nested-wayland-session/cli:run` launched its release executable with an empty array.

### Cause

Mise's usage parser stores declared task arguments in `usage_args`.
For a task shell such as:

```toml
shell = "node --input-type=module-typescript -e"
```

those values are not ordinary trailing entries in Node's `process.argv`.
Reading `process.argv.slice(1)` therefore produced an empty list in the observed task.

The root `mise.toml` already provides `vars.parse_usage_args` because `usage_args` is shell-encoded.
Splitting that string on spaces would corrupt quoted paths and arguments.

### Fix

Interpolate the shared parser,
end the body with the marker comment,
and read both of its sources:

```toml
run = """
{{vars.cargo_dispatch}}
{{vars.parse_usage_args}}
runCargo(['build', '--release'])
const args = parseUsageArgs(usageArgWords())
execFileSync('./target/release/monochromatic-nested-wayland-session', args, { stdio: 'inherit' })
{{vars.forwarded_arguments_marker}}
"""
```

`usageArgWords()` returns mise's `usage_args` value when its usage parser ran,
and otherwise the words mise appended to the end of the script,
which land in the marker comment.
Reading `parseUsageArgs(process.env.usage_args ?? '')` alone is retired:
mise skips its own parser for `-h`/`--help` after `--`,
so that shape sees nothing and the task runs with no arguments at all.
`root-task-shared-shapes.unit.test.ts` rejects it.
The words come back exactly as mise wrote them:
a trailing space,
a tab,
U+00A0,
U+FEFF,
U+3000,
U+2003,
a vertical tab or a form feed.
A word holding a line feed,
a carriage return,
U+2028 or U+2029 is refused and named,
the last word included.
Text after the marker that is not mise's paste is refused as the body's own code.
The marker,
its recovery and the words it refuses together with the words it keeps are recorded in
[mise inline task arguments](mise-inline-task-arguments-land-in-the-script.md).

A task body that read no shared parser pasted forwarded words into its TypeScript;
the follow-up round on [issue 6328](https://github.com/Aquaticats/Monochromatic/issues/6328)
ended every inline node-eval body with the marker and gave the 63 tasks that declare a `usage` spec a recovery,
recorded in [mise inline task arguments](mise-inline-task-arguments-land-in-the-script.md)
under "Follow-up round on issue 6328".
A task body that declares no `usage` and reads no words now refuses forwarded words before its body runs,
names the task and the words,
says that it takes none and fails,
recorded there under "Refusal for a task that takes no words".

This preserves spaces,
quotes,
backslashes,
and empty arguments according to the repository's shared task encoding.

### Verification

Invoke the actual task with arguments that must reach the executable:

```sh
mise run //package/nested-wayland-session/cli:run -- \
  --socket /tmp/nested.sock \
  --color-scheme dark \
  -- app
```

The compositor must parse the socket,
start its private appearance portal,
and launch `app` rather than reporting that no client command was given.
Run it once with `-- --help` as well:
the words must reach the executable rather than the task body.

## Related

- [mise inline task arguments](mise-inline-task-arguments-land-in-the-script.md) explains why
  mise appends post-`--` words to the inline script and records the marker shape this doc's Fix section uses.
- [Issue 6328](https://github.com/Aquaticats/Monochromatic/issues/6328) tracked the package
  tasks that read no shared parser,
  which now end at the marker and recover their words.

## Upstream filing decision

Nothing is filed for any of the three incidents.
The first matches `mise run`'s documented argument grammar,
the second was an unsupported invocation of a task that declared no arguments
and the auto-mode tasks now declare `usage_args`,
and the third is a repository task and runner contract recorded here,
not a mise defect.
[Issue 6328](https://github.com/Aquaticats/Monochromatic/issues/6328) tracked
the package tasks that needed the shared parser,
now mended.
No `.out-of-scope/` exemption or upstream tracker search was needed
because no upstream defect is asserted.
