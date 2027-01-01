# The two TypeScript checks that went red on `main`, and what let nobody see it

Recorded 2026-11-30T19:35:35-05:00 by the round that mended both,
run 0 of which a model provider's server error ended and which resumed.
Unapproved and non-final;
the owner declares completion.

## What was red

A whole gate ran on `main` at `16d3943026` from 2026-11-30T18:07:39-05:00 to 18:30:05,
and the three TypeScript checks of this package ran beside it,
started by `native:gate:main-tip`:
`test:unit` failed on one test,
`lint:types` passed,
and `lint:oxlint` ended `Found 43 warnings and 14 errors`.

Both failures are one thing each,
and each was mended in the code of this branch:

- the digest the planted controls' harness carries was not the digest of its three sources;
- the lint findings were in fourteen files of this package and one of the linter's.

## The digest, and the commit that made it stale

`bin/native-planted-controls-harness.ts` carries `plantedHarnessId`,
and `bin/native-planted-controls-harness.unit.test.ts` holds it to the digest of three files:
`bin/native-planted-controls.ts`,
`bin/native-planted-controls-outcome.ts` and `bin/native-verification-process.ts`.

`9a81713144` (2026-11-29T19:35:19-05:00,
"end the fuzz base image's pull and ID read at measured deadlines")
changed `bin/native-verification-process.ts` and left the literal alone.
`git log c982193263..HEAD --` those three files names that one commit and no other,
so the literal the test read was the digest of the sources before it.
The test printed both:

```text
line 1: actual f4e251255abff559e003786ddf5152a80a2c32909368b8dc59f94d2eba2776f6
line 1: expected ec3fb53c011a3bee2966b46252f7788edeaf9940549bb35123bfe3f56e4f2120
```

The literal is `ec3fb53c...` now.
The change it missed was not wrong:
`runStartedCommand` throws `CommandStoppedAtItsDeadlineError`,
a subclass of `NativeVerificationError`,
so every caller that keeps its fallback with `instanceof NativeVerificationError` still does,
and `bin/native-fuzz-base-image.ts` tells the two apart with the subclass itself.
So the source stands and only the literal moved.

## The lint findings, and the commits that made them

Fourteen errors,
by the commit whose line each stands on (`git blame 16d3943026`):

- `b12487a0be` (2026-11-28T21:39:28-05:00):
  seven,
  five `no-regex` and two `no-nullish-union`,
  in `bin/native-test-base.unit.test.ts` and `bin/native-fuzz-base-image.ts`;
- `fad66c22ea` (2026-11-28T21:54:12-05:00):
  two `no-regex` in `bin/mvm-guest-backend.unit.test.ts`;
- `e3b06c8cb3` (2026-11-28T22:01:25-05:00):
  three,
  two `no-nullish-union` and one `no-dynamic-delete`,
  in the same file;
- `20ea0be20b` (2026-11-30T10:54:16-05:00):
  two `no-promise-finally`,
  one in each of the two guest-driver unit files.

Sixty-one more were of one rule,
`typescript/explicit-function-return-type`,
in fourteen files,
and none of them was visible to the tool the checks ran with.
Measured in this round,
both tools over the same tree and the same `oxlint.config.ts`:

```text
node_modules/.bin/oxlint (1.95.0), the catalog's floor:   Found 43 warnings and 75 errors.
oxlint 1.94.0 from the pnpm store, the same run:          Found 43 warnings and 14 errors.
```

The gate's checks run in the gate's own worktree,
whose `node_modules` was installed on 2026-11-27 and holds `oxlint` 1.94.0,
while `pnpm-workspace.yaml` asks for `>=1.95.0`
since `e1e04c611a` (2026-11-29T00:49:07-05:00,
the daily dependency update).
One file,
`e2e/step-19-guest-arms/steps.ts`,
carries the difference on its own:
1.94.0 reports none of its seventeen step functions,
1.95.0 reports all seventeen.

So two commits decide what a person saw,
and they are different commits:

- the fourteen findings' lines were written between 2026-11-28T21:39 and 2026-11-30T10:54;
- the sixty-one appeared when the catalog's floor became a release of oxlint that implements the rule,
  at `e1e04c611a`,
  and no tree installed from that lock would hide them.

The warnings were red too,
and that is not a matter of taste:
`package/config/oxlint/src/config-base.ts` denies warnings (`denyWarnings: true`),
so `lint:oxlint` fails on a warning exactly as it fails on an error.
All forty-three were mended,
in the rule's own shape,
in this branch.

## What should have run on each commit, and did not

The only check that holds these two things is this package's `test:unit` and its `lint:oxlint`.
On `main`,
nothing else runs either:

- the `advisory-core` workflow runs a fast subset of packages
  (logger,
  p-map,
  toml-edit,
  container-limit,
  forbidden-strings and the linter),
  and names no task of this package;
- `git-policy-cli-fuzz.yml` runs the fuzz sidecar's `lint:types`,
  which compiles against this package and runs neither.

Both tasks run beside a gate because `c6062c4ca3` (2026-11-30T08:14:04-05:00) made
`native:gate:main-tip` start them there,
as their own capped unit,
and made `native:gate:verdict` read them.
Before that commit,
a gate on `main` ran the Rust container suite alone.

That is what hid both:

- the gate on `main` at `059db1f982` ran from 2026-11-30T04:23:34 to 04:43:17 and ended green
  (`13073 tests run: 13073 passed (6 slow), 58 skipped`,
  `gate-exit-status=0`).
  `git merge-base --is-ancestor 9a81713144 059db1f982` answers yes,
  so that green gate spans the commit that made the digest stale,
  and its folder holds no `<gate unit>-ts-checks` directory and its log names no check;
- the first gate that started them is the one at `16d3943026`,
  which is where the fourteen errors,
  the forty-three warnings and the digest were seen at all.

So neither check ran on either of those commits.
It was not skipped because anything was thought safe:
nothing ran them on `main` until the morning of 2026-11-30,
and the two releases published from the commits in between
(`0.6.1-alpha.58` from `059db1f982`,
at 09:53:47Z) were released with both red.

## What this branch changed

One commit per area,
each named with what the rule asked for:

- `75ed26180e`:
  the digest literal;
- `19b83a52cb`:
  the promise's `finally` in the two guest-driver unit files becomes a `using` disposal,
  `bin/a-wait-a-case-stops-waiting-for.ts`,
  because both `finally` forms are refused and neither may be excused;
- `6c86ad009b`:
  the base-image naming rules answer a `unique symbol` instead of `undefined | string`,
  and scan an image ID instead of compiling two `RegExp`s;
  `bin/native-test-base.unit.test.ts` reads the sidecars through the same scan,
  and the linter's `bin/base-image.ts` reads the new answers;
- `ebdfcaa0a5`:
  the guest-backend control reads a task line by index,
  keeps `NodeJS.ProcessEnv` as the environment's own type and copies no property away;
- `060414476e`,
  `a9f7c49881`:
  the declarations that answer `Promise<void>`,
  a snapshot type and the read types say so;
- `2537bf71c8`:
  the last ten warnings.

No rule,
option,
exclusion or suppression is touched,
and `package/config/oxlint/src/config-base.ts` is as `main` has it.

## What this record rests on

The counts and the two tool versions are from runs of this round,
each in its own capped `systemd-run --user --scope` of `agent-work.slice`,
kept as logs beside this record's round and quoted here.
The commits are `git blame` and `git log` answers,
quoted by hash.
The gate's own numbers are the handover's and its log,
not this round's run:
`doc/handover/cli-git-rust-implementation.md`.

## What this record does not claim

It does not say which machine the gate's `node_modules` came from,
nor that every worktree of this repository holds 1.94.0:
it says what the gate's own worktree held when it ran its checks.

It does not measure whether a rerun of the checks in a worktree installed from the current lock
would have caught the sixty-one earlier,
because no check ran them at all before `c6062c4ca3`.
