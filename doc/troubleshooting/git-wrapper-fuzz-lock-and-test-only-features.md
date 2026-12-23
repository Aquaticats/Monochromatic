# Git wrapper 0.6.1-alpha.103 rejected a valid fuzz lock after a test helper was added

## Symptom

The local Git wrapper check stopped before the container build on 2026-12-14.
Codex reproduced the refusal at `d642541d6d` with Cargo `1.102.0-nightly` (`17f7fa48a`)
and `cargo-shadow` `0.1.5-alpha.51`.

```text
cli.fuzz: its Cargo.lock no longer agrees with cli/Cargo.lock
  monochromatic-disposable-test-folders: cli locks 0.1.0-alpha.1, which it does not lock
```

The suggested `pants --no-pantsd export-codegen //package/git-policy/cli.fuzz:lock.members` reported a valid lock.
It produced no diff.

## Root cause

At `d642541d6d`,
`package/git-policy/cli/bin/native-sidecar-lock-check.ts:362-369` asked for the same view of both packages.

```ts
  const outcome = await runCommand({
    command: 'cargo',
    args: [
      'metadata',
      '--locked',
      '--offline',
      '--format-version',
      '1',
```

The comparison at lines 433–436 of that file required all 342 entries of the wrapper's own resolution.

```ts
        ? staleDependencies({
          subject: subject.packages,
          sidecar: sidecar.packages,
        })
```

The wrapper's direct edge to the disposable folder helper was marked `dev`.
Its metadata also showed ordinary edges to the helper through
`monochromatic-parallel-work-within-a-budget` and `monochromatic-starting-and-watching-programs`.
Those packages had `test-only-switches` enabled in the wrapper's resolution.
The fuzz package linked the wrapper without those switches.
Both manifests and both locks were valid.

## Verification

Run from the repository root with the locked crates cached.
The first command repeats the original comparison.
The other two check the current implementation and a set of small offline crates.

```sh
node --input-type=module <<'JS'
import { execFileSync } from 'node:child_process'

function packages(directory) {
  const bytes = execFileSync('cargo', ['metadata', '--locked', '--offline', '--format-version', '1'], {
    cwd: 'package/git-policy/' + directory,
    maxBuffer: 16 * 1024 * 1024,
  })
  return new Set(JSON.parse(bytes).packages.map(p => p.name + '@' + p.version))
}

const wrapper = packages('cli')
const fuzz = packages('cli.fuzz')
console.log(wrapper.size, fuzz.size, [...wrapper.difference(fuzz)])
JS
pants --no-pantsd export-codegen //package/git-policy/cli:lint.sidecar-locks
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- sidecar_locks
```

At `b2a39b7730` the original comparison printed `342 346 [ 'monochromatic-disposable-test-folders@0.1.0-alpha.1' ]`.
The current check and the test passed.
Codex also saw the test fail on `0d1808b532` before applying the fix.

A sidecar can omit the wrapper's test helpers.
It can also lock a second version of a package alongside the required one.

The check still reports missing normal and build dependencies,
a missing subject package and a conflicting version.
A refusal from Cargo keeps Cargo's own explanation.

## Verified fix

Use `d98335d21b` with the formatting in `3abc91e60e`.
In `package/git-policy/cli/bin/native-sidecar-lock-check.ts:472-475`,
only the wrapper asks for the dependency view.

```ts
  const subject = await readResolution({
    directory: resolve(packageDirectory),
    asDependency: true,
  });
```

The arguments in that file at lines 404–421 select the normal and build dependencies across targets.

```ts
      ...(asDependency
        ? [
          'tree',
          '--edges',
          'normal,build',
          '--target',
          'all',
          '--prefix',
          'none',
          '--format',
          '{p}',
          '--color',
          'never',
        ]
        : [
          'metadata',
          '--format-version',
          '1',
        ]),
```

All 326 required name and version pairs were present in the fuzz resolution.
The check still starts two offline Cargo commands for one sidecar.
It relies on the first two fields of Cargo's flat package labels.
A change to those fields requires checking the reader again.
The wrapper's own tests remain responsible for its test dependencies.

## What does not work

Updating a valid sidecar lock leaves the same inputs.
Dropping just the direct `dev` edges still reached all 342 entries through features enabled on other packages.
Adding the helper to the fuzz manifest would make a test utility a dependency without a use for it.

## Upstream filing decision

Codex checked this on 2026-12-14.
The failing assertion belongs to the repository.

1.  The checker compared the wrong inputs.
2.  The correction is in the local TypeScript caller.
3.  Cargo already supplied the two views the caller needed.
4.  No outside contribution is proposed.
5.  No maintainer action is needed.
6.  The local implementation passed the regression and the actual sidecar check.

There is no upstream bug claim or draft.
No external issue search,
filing or clean-runner filing rehearsal was needed.
