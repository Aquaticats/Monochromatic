# The stand-in programs this package's tests write, and the five cases that needed a checkout

Unapproved and non-final:
the round that wrote this page ran the measurements,
and the owner declares completion.
Every figure is copied from a log the round kept,
and the command that produced each one is named beside it.

## What the gate after `0.6.1-alpha.64` met

The gate after the release of `0.6.1-alpha.64` passed its suite,
which printed `14038 tests run: 14038 passed`,
Clippy,
the four PID namespace controls,
`lint:types` and `lint:oxlint`,
and ended 1 on its own check `test:unit`
(`doc/the-gate-after-the-release-of-0.6.1-alpha.64-2026-12-06.md`).
Five cases failed there and pass on this workstation,
each an assertion on what a whole rented gate call printed:

- `bin/native-rented-gate-verdict.unit.test.ts`:
  lines 92 and 125;
- `bin/a-whole-gate-whose-test-unit-check-exits-1-ends-non-zero.unit.test.ts`:
  line 59;
- `bin/a-checks-call-whose-script-passed-a-mark-that-did-not.unit.test.ts`:
  line 54;
- `e2e/a-check-that-reaches-a-stand-in-mvm-writes-under-no-watched-home.unit.test.ts`:
  line 976,
  which is the case that starts each of those files as a child and reads that it ended 0.

Each of the inner three files reads `call.stdout`,
and each failed on an empty string:
the call ended 1 and printed nothing.

## What it was not

It was not the module type that failed the ten cases of the gate after `0.6.1-alpha.63`
(`doc/the-ten-unit-cases-the-rented-machine-failed-2026-12-06.md`).
This workstation's sessions carry `NODE_OPTIONS=--permission-audit`,
which makes Node read an extensionless CommonJS program as CommonJS,
and the five cases pass here with that variable taken out as well:

```sh
# package/git-policy/cli: the case with the workstation's own Node options taken out
env --unset=NODE_OPTIONS node bin/a-whole-gate-whose-test-unit-check-exits-1-ends-non-zero.unit.test.ts
```

That run passed,
one case of one,
so no stand-in program's module type is what these five cases met.
The five files also landed after the gate that preceded this one
(`1d5440dcb3` and `59a8dae64e`,
on 2026-12-06 at 21:44 and 19:38),
so no earlier gate ever ran them on a machine.

## The five cases that needed a checkout

Each of the five drives `main` of `bin/native-rented-gate.ts` against the package's stand-in `mvm`
(`bin/stand-in-mvm-gate-call-for-tests.ts`).
Before it pushes anything,
that call reads the worktree's tracked paths with the real Git
(`trackedNamesOf`,
`bin/native-rented-gate-snapshot.ts`),
because a gate gates a commit and only tracked files are pushed.

A rented machine's tree is no checkout:
the gate's script unpacks it from the worktree's tracked files
(`gateScriptOf`,
`bin/native-rented-gate-script.ts`),
so the folder holds every tracked file and no `.git`.
The package expects that:
`bin/native-ts-checks.ts` prints the commit its checkout points at,
or says the commit could not be read and why,
rather than failing.
So on a machine `git -C <tree> ls-files --cached` answers `fatal: not a git repository` with status 128,
`runGateCommandOrThrow` throws `NativeGateError`,
and the call ends 1 before it prints anything.

That was measured here,
on 2026-12-07,
by giving the call a Git that answers as a machine's tree does:

```sh
# package/git-policy/cli: the same case against a Git that finds no repository
env --unset=NODE_OPTIONS GIT_DIR=/nonexistent-not-a-repository \
  node bin/a-whole-gate-whose-test-unit-check-exits-1-ends-non-zero.unit.test.ts
```

It failed on line 59 with `expected '' to include 'check test:unit: exit 1, so this gate…'`,
which is the assertion and the empty string the gate's own log showed.
The same command passes with the mend below.

## The mend, and what it costs

A case's fixture now writes a stand-in `git` beside the stand-in `mvm`
(`bin/stand-in-mvm-gate-call-for-tests.ts`),
through `writeStandInNodePrograms`.
It answers `ls-files --cached` with one path both trees hold,
and refuses every other question by name.
The archive it makes reaches no machine in these cases,
because the stand-in `mvm`'s `push` copies nothing,
so the list needs only to name a file the tree holds.

What that gives up:
those five cases no longer ask the real Git for the tracked paths,
so the step that makes the archive is read by no control of the whole call.
`bin/native-rented-gate-snapshot.unit.test.ts` is the control that holds it instead:
one case reads a fixture checkout's index with the real Git,
and one reads the refusal a folder that is no checkout gets,
which is the state a machine's tree is in.

## Every stand-in program this package's tests wrote by hand

The fixtures that wrote one wrote its shebang,
its mode and its text themselves,
and left the module type to the folder each program landed in.
All of them are written by `writeStandInNodePrograms` now:

- `bin/native-lock-check.unit.test.ts`:
  the stand-in `cargo`;
- `bin/native-ts-checks.unit.test.ts`:
  the stand-in `mise` and the stand-in `git`;
- `bin/native-gate-clippy-toolchain.unit.test.ts`:
  the stand-in `rustup`;
- `bin/native-fuzz-base-image-deadline.unit.test.ts`,
  `bin/native-gate-container.unit.test.ts`:
  the stand-in `podman`s;
- `bin/native-layered-build.unit.test.ts`:
  the stand-in `cargo`;
- `bin/native-planted-controls-sync.unit.test.ts`:
  the stand-in `sync` that holds,
  and the one that records its words;
- `bin/native-perf-service.unit.test.ts`:
  the two stand-in services and the stand-in wrapper `git`;
- `bin/mvm-guest-command-line.unit.test.ts`:
  the stand-in `hostname`;
- `bin/mvm-guest-detached-script.unit.test.ts`:
  the stand-in `mvm`;
- `e2e/hook-program-fixture.ts`:
  the hook and the two editors.

Four stand-ins stay hand-written,
and each is no Node program `PATH` looks up:

- `bin/native-planted-controls-sync.unit.test.ts`
  and `bin/native-build-fresh.unit.test.ts` write `#!/bin/sh` programs,
  which the one writer,
  whose shebang is the running Node,
  cannot hold;
- `bin/mvm-guest-detached-script.unit.test.ts` writes a file with no execute bit,
  which is the program the kernel refuses to start,
  and its mode is the case's subject;
- `e2e/wrapper-selection.unit.test.ts` writes a script `git` that no `PATH` lookup runs,
  to prove the wrapper's selection refuses it.

## What this page does not hold

The guest drivers and the machine store are `e2e/README.md`'s subject.
Whether these five cases pass on a rented machine is the round's report,
and its evidence is that run's own log.
