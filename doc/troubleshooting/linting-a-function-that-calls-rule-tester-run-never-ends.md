# Linting a function that calls `RuleTester.run` never ends

Status:
unapproved and non-final.
Observed on 2026-12-25 on a rented Google Cloud machine with Oxlint 1.99.0,
tsrs 7.1.0 and this repository's lint configuration.
Which code spins is not proven yet.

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

Not proven.
What the measurements show:

- With the repository's configuration the file never finishes;
  with `typeAware` and `typeCheck` off in that same configuration it finishes at once.
- With a minimal configuration of Oxlint alone,
  type-aware and all,
  the file finishes in one second.
  So Oxlint's own type-aware pass is not what spins.
- The busy process is Node,
  where the JavaScript plugins run,
  and two `tsrs --api` processes stand beside it.
  This repository's rule `prefer-readonly-parameter-type` starts those,
  to follow what a called function changes.

So the likely cause is that rule,
following the call of `run` into the library behind it.
A call through a variable or `Reflect.apply`,
which the rule does not follow,
finishes.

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
  it finishes,
  and loses the repository's type-aware lint rules.
- Moving the direct call into a different helper function:
  still hangs (`w5_module_helper` timed out).
- Calling `new RuleTester().run(...)` directly in a function body with local,
  module-level,
  or typed rules:
  all hang.

## Upstream filing decision

Nothing is filed:
the minimal configuration shows no fault of Oxlint.
