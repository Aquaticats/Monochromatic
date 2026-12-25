# Oxlint 1.99.0 type-aware pass spins on `RuleTester.run` called directly inside a function

Status:
unapproved and non-final.
Observed on a rented Google Cloud machine on branch `test/multi-the-time-of-a-lint-rule-grows-with-the-file` with Oxlint 1.99.0 and tsrs 7.1.0.
The exact internal loop was not traced to a source line.

## Symptom

`pants --no-pantsd export-codegen //package/oxlint-plugin/test-support:lint.oxlint`
never finishes when `package/oxlint-plugin/test-support/src/run-plugin-rules-through-oxlint.ts`
contains a direct `new RuleTester().run(...)` call inside a function body.
The same lint finishes in seconds with:
- a top-level `new RuleTester().run(...)` call,
- the direct call removed,
- the file's lint config with `options.typeAware: false`.

A process sample while the lint hangs showed the Node Oxlint process at about 101% CPU
and two `tsrs --api` helper processes alive with low CPU.

## Root cause

The hanging component is Oxlint's type-aware pass,
not a JavaScript plugin rule.
Evidence:
the exact same file and plugin configuration finishes in 0 seconds when
the repository config is loaded with `options.typeAware: false` and `options.typeCheck: false`,
and hangs with the normal repository config.
A minimal file with a top-level `new RuleTester().run('probe', probeRule, { valid: [], invalid: [] })`
finishes;
the same call inside an exported function hangs.

The upstream source path that spins was not cloned or read during this run;
this section therefore names no source line.
The reproduction below is the complete evidence kept for that follow-up.

## Verification

Versions:
- Oxlint 1.99.0
- tsrs 7.1.0
- Node.js 26.15.1

Minimal working file (passes lint):

```ts
// package/oxlint-plugin/test-support/src/run-plugin-rules-through-oxlint.ts
import { RuleTester, } from 'oxlint/plugins-dev';

const probeRule = {
  create(): Record<string, never> {
    return {};
  },
};

new RuleTester().run('probe', probeRule, { valid: [], invalid: [], },);
```

Minimal hanging file (times out under `timeout 25`):

```ts
// package/oxlint-plugin/test-support/src/run-plugin-rules-through-oxlint.ts
import { RuleTester, } from 'oxlint/plugins-dev';

export function f(code: string,): number {
  void code;
  const probeRule = {
    create(): Record<string, never> {
      return {};
    },
  };
  new RuleTester().run('probe', probeRule, { valid: [], invalid: [], },);
  return 0;
}
```

Run with the repository's lint wrapper or the package lint task.

## Verified workarounds

Call the method through an extracted binding:

```ts
const tester = new RuleTester();
const run = tester.run;
run.call(
  tester,
  ruleName,
  countingRule({ rule, count, },),
  { valid: [testCase,], invalid: [], },
);
```

Tradeoff:
none in behaviour,
because `run.call(tester, ...)` is the same method
with the same receiver and arguments;
only the syntactic direct `.run(...)` call
inside the function is gone.

Other verified working forms on the same minimal file:
- `const run = RuleTester.prototype.run; run.call(new RuleTester(), ...)`
- computed access `new RuleTester()[runName](...)`
- `Reflect.apply(Reflect.get(tester, 'run'), tester, [...])`

## What does not work

- Turning off type-aware analysis for the package:
  loses the repository's type-aware lint rules.
- Moving the direct call into a different helper function:
  still hangs (`w5_module_helper` timed out).
- Calling `new RuleTester().run(...)` directly in a function body with local,
  module-level,
  or typed rules:
  all hang.

## Upstream filing decision

Nothing was filed,
by the brief's instruction to report nothing outside.
The six-constraint check cannot pass yet because the upstream source line was not read and no prototype upstream fix was written.
