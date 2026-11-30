# The one file this package's lint run gives no semantic evidence

## Rule and configuration

`package/config/oxlint/src/rule/restriction.ts` enables
`prefer-readonly-parameter-type/prefer-readonly-parameter-types` as an error,
and the option `reportUnusedDisableDirectives: 'warn'` in
`package/config/oxlint/src/config-base.ts` sits beside `denyWarnings: true`.
The rule decides a parameter's readonly-ness through TypeScript's type system,
so it needs a semantic bridge to a project that holds the file.

## The file, and what the run says about it

`mise run //package/pi-shared/subagent-driver:lint:oxlint` prints one warn line
before it prints its totals:

```text
[warn] [preference] semantic evidence unavailable for <checkout>/package/pi-shared/subagent-driver/task.ts: project-not-found: SemanticBridgeError: TypeScript found no configured project for <checkout>/package/pi-shared/subagent-driver/task.ts.
    at openSemanticFileUnclassified (file://<checkout>/package/oxlint-plugin/prefer-readonly-parameter-type/src/prefer-readonly-parameter-types/typescript-sync-adapter.ts:357:11)
```

The line is the bridge's own log, never an Oxlint finding,
so `denyWarnings` does not see it and the task exits 0 with it present
(measured 2026-11-30, `Found 0 warnings and 0 errors.` at exit 0).

## What the rule would have asked

Nothing, on this file as it stands: `task.ts` declares no function and no parameter,
and the rule only reports a parameter whose proven replacement is deeply readonly.
The evidence gap costs this package no finding today.

It would cost one the moment a function with a mutable parameter were added to
`task.ts`: the bridge refuses the file, the rule skips it, and a parameter that
`readonly` fits would go unreported on a green run.

## Why the project lookup fails

The package's `tsconfig.json` and the root one it extends include
`${configDir}/src/**/*.ts` and `${configDir}/*.config.ts`,
and `task.ts` matches neither, so no configured project holds it.
The same file name sits at the root of every package that carries a `task.ts`,
and issue 6268's own report shows the same line for
`package/pi-plugin/neuralwatt/task.ts`.
So the gap is the repository's task-file shape meeting a rule that refuses an
unconfigured file, not something this package does differently.

## Records beside this one

- Issue 6268 is open and is not this finding: its report is the bridge dying
  mid-run (`api-unavailable`) and every later file of the package losing its
  evidence. The line recorded here is `project-not-found` for one file, which
  this package's run reproduces on every run rather than after a crash.
- `doc/troubleshooting/oxlint-js-plugin-type-information.md` holds the bridge's
  architecture and `doc/troubleshooting/prefer-readonly-parameter-type-thread-nondeterminism.md`
  holds a different failure mode of the same rule.
