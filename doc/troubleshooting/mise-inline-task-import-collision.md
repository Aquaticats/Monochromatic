# Mise inline task interpolation can redeclare JavaScript imports

## Symptom

A mise task using Node's inline TypeScript shell fails before running its command:

```txt
SyntaxError: Identifier 'execFileSync' has already been declared
```

The emitting tool is Node while evaluating mise's assembled `run` source.
The affected task was `//package/nested-wayland-session/cli:run`.
Build and test tasks still worked because they used only the shared dispatch snippet.

## Cause

`package/nested-wayland-session/cli/mise.toml` defines `vars.cargo_dispatch` as executable JavaScript.
That snippet imports `execFileSync`.
The `run` task interpolated the snippet and then imported `execFileSync` again:

```ts
const { execFileSync } = await import('node:child_process')
// ...interpolated into the same module scope...
const { execFileSync } = await import('node:child_process')
```

Mise passes the combined text to one `node --input-type=module-typescript -e` invocation.
Both `const` declarations therefore occupy one module scope.
This is a JavaScript binding collision,
not a missing package or compositor failure.

## Fix

Import a shared binding in one place only.
The dispatch snippet deliberately owns `execFileSync`,
so inline follow-up code reuses that binding:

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

Do not work around the collision by changing `const` to `var` or by hiding the diagnostic.
A single owner keeps interpolated task code readable and prevents divergent imports.

## Verification

Recorded on 2026-12-15 with mise 2026.12.8 (linux-x64) and Node v26.15.0 on Linux x86-64,
using a disposable fixture whose `[vars]` snippet imports `execFileSync` and is interpolated into two inline `node --input-type=module-typescript -e` tasks.

Failing catalog:
the `bad` task interpolates the snippet and imports `execFileSync` again;
`mise run bad` exits 1 with `SyntaxError: Identifier 'execFileSync' has already been declared`
before its command runs.

Working catalog:
the `good` task interpolates the snippet and reuses `execFileSync`;
`mise run good` exits 0 and prints `dispatch binding ready: function` and `reused binding: function`.

The affected repository task `//package/nested-wayland-session/cli:run` removed its second import in commit `36bc9cd4ba` on 2026-08-16;
its current task interpolates `vars.cargo_dispatch`,
parses its usage arguments,
builds the release,
and runs the compositor with the shared binding.
The compositor task itself was not launched in this verification.

## Upstream filing decision

Nothing is filed.

1.  Is it upstream's fault?
    No.
    Mise renders Tera templates in task fields such as `run` when the task runs
    ([Tera templates](https://mise.jdx.dev/templates.html),
    "Where templates are rendered"),
    and documents `vars` as values available when mise renders a task
    ([Task configuration](https://mise.jdx.dev/tasks/task-configuration.html),
    `vars`).
    The combined text reaching one Node invocation is the documented template behavior;
    the duplicate `const` is a JavaScript binding collision in this repository's task source.
2.  Can upstream fix it?
    No upstream change is needed.
3.  Are they supporting this use case?
    Yes;
    interpolating a var into a task's `run` is documented.
4.  Would the repository welcome our contribution?
    Not applicable because no upstream defect is established.
5.  Will they likely fix it?
    Not applicable because no upstream change is requested.
6.  Have we prototyped a minimal compatible fix?
    Yes,
    at the consumer boundary:
    commit `36bc9cd4ba` removed the duplicate import and the task reuses the snippet's binding.

No upstream issue,
comment,
or patch is proposed.
