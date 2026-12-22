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

## Import order at 2026-12-21T21:51:36-05:00

Codex parsed the [inventory](git-wrapper-port-typescript-imports-2026-12-21.json) at `a7c5042df55`.
Each entry of `files` has its checkout path,
line count and an array of zero-based indexes into `files` for the imports in scope.
`consumerFirst` is an array of groups in which each consumer precedes its dependencies outside its own group.
Keep each cycle together unless a change has broken that cycle.

The input was `git ls-files` for TypeScript,
including `.mts` and `.cts`,
in the wrapper, fuzz and shared mutation packages.
`parseSync` from `rolldown/utils` found the static imports,
re-exports and literal dynamic imports.
The shared engine's `./ts` and `./ts/*` exports resolve to `src/index.ts` and `src/*`.
All 941 files parsed with no unresolved relative imports or computed dynamic imports.
The 3,367 edges include 45 through the shared engine's package name.
Of 276 files with no incoming edge in this set,
54 are outside the test file names.

Codex computed strongly connected components using walks over the graph and its reverse.
Checking every edge against the resulting order gave 914 groups with six cycles.
The largest cycle spans 16 source placement files.
The search excludes commands in `BUILD` files,
shell text,
generated paths and other packages' entry points.
Check those and rerun the source comparison before removing an implementation.

## Rust checks and controls at 2026-12-21T21:51:16-05:00

Codex added the standalone workspaces and checked their locks and library bindings.
The initial Cargo checks for the benchmark and concurrent suite each took 115.6 seconds in parallel.
These are cold observations,
not a speed comparison.
The wrapper's lock check and file enforcement passed after the workspace pins were registered.
Pi supplied the reference inputs and the seeded and latency implementations in `fc6ef8e18fd` and `f87292823fb`.
The seeded control detected changed hash arithmetic and a lost step position.
The latency controls detected a changed pair key, a bound error and a changed verdict order.
These checks cover pure calculations.
The full scenario and benchmark runners are separate work.

The original release comparison passed the live declarations through `//:test`.
Codex ran the original again on disposable inputs,
then forced `disagreements` to return an empty list.
The second binary and stale list checks failed.
Forcing the Rust comparison to return no findings after `cdc03e69d7e` failed both fixture suites.
The active `test.unit` dependency in `3af15d15c18` runs the Rust check against the live declarations too.
The explicit result handling in `13a3becd6c4` passed Clippy and all four nextest checks with zero skips.
These results record implementation work and cite no new owner acceptance.

[issue]: https://github.com/Aquaticats/Monochromatic/issues/6360
[scope]: ../decision/git-wrapper-typescript-port-and-current-scope.md
[plan]: git-policy-cli-typescript-to-rust.md
