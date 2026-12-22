# Current work on the Git wrapper Rust port

## Scope at 2026-12-21T21:00:57-05:00

[Issue 6360][issue] is active.
The [owner's decision][scope] records the November choices and the expanded December scope.
Pi compared the [original deletion list][plan] with the current paths.
Codex verified the original answer and counted tracked files independently at `510c6a18617`
using `git ls-files` and the newline count of each TypeScript source.

- The November list still names 145 current files with 36,239 lines.
- A further 655 files have 229,119 lines.
- The total is 800 files with 265,358 lines.
  The `bin` folder has 607 files and `e2e` has 193.
  The unit tests account for 177 of those files.
- Outside the count are the 12 TypeScript files of `cli.fuzz`
  and the shared mutation package's 129 TypeScript files.
  The shared package still has independent users.

The original file names are useful when comparing behavior.
They no longer describe a safe deletion order.
The new files include both dependencies and consumers of the initial list.
Check references and tests at each removal.
The initial work creates the accepted sidecars and exercises the TypeScript on fixed inputs.
A runner or a test stays in service until both versions have passed the same controls.
The current reference includes the resolved caller settings and the interrupted-add control of issue 7159.
Keep the capture commit separate from the port and the removal commit.

## Choosing replay inputs at 2026-12-21T21:00:57-05:00

The [accepted plan][plan] requires the owner to choose the size of the fixed seed set.
The recorded run for seed 1 on 2026-10-14 had 36 passing and 2 skipped scenarios.
No duration or success rate is inferred for the current suite.
[The parser](../../package/git-policy/cli/e2e/seeded-random-fixture.ts) accepts unsigned 32-bit decimal values.
The [chosen inputs][scope] retain seed 1 and exercise the lower and upper accepted values.
This checks boundary inputs as well as the historical example with three full suite runs per comparison arm.
A larger set including additional interior seeds exercises more scheduling choices at the cost of more complete runs.
The approved set is `0`, `1` and `4294967295`.
No scenario will be deleted on the strength of an unverified comparison.

[issue]: https://github.com/Aquaticats/Monochromatic/issues/6360
[scope]: ../decision/git-wrapper-typescript-port-and-current-scope.md
[plan]: git-policy-cli-typescript-to-rust.md
