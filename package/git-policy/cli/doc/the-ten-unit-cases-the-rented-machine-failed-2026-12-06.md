# The ten unit cases the rented machine failed after `0.6.1-alpha.63`, and the module type a fixture writes

Unapproved and non-final:
the round that mended this wrote this page,
and the owner declares completion.
Every figure is copied from a log that round kept,
and every command it ran is named where the figure is used.

## What failed, and where

The gate after the release of `0.6.1-alpha.63` ran on a rented machine at `7288227f92`,
and its check `test:unit` ended 1
while `lint:types` and `lint:oxlint` ended 0.

The run named one failing test file,
`e2e/a-check-that-reaches-a-stand-in-mvm-writes-under-no-watched-home.unit.test.ts`,
and every case the summary showed failing lived in a child of that control:
that file starts each of the six checks of this package that reach a stand-in `mvm`
with a home of its own under `package/git-policy/cli/target/…`,
and each child's own failure was written into the gate's log.

The ten cases were three cases of `e2e/guest-drivers-ask-whether-their-guest-is-listed.unit.test.ts`
for each of the three guest drivers,
and one case of `bin/native-rented-machine-log-names.unit.test.ts`.

Their assertions failed on messages that began with a stand-in program's own crash:

```text
ReferenceError: require is not defined in ES module scope, you can use import instead
at …/target/a-check-that-reaches-a-stand-in-mvm-writes-under-no-watched-home/…/started-with/…/home/temp/agent/git-policy-mvm-stand-in-…/path/mvm:3:12
at #evaluateSync (node:internal/modules/esm/module_job:702:24)
…
Node.js v26.14.0
```

## The cause

`bin/stand-in-mvm-for-tests.ts`,
with `bin/stand-in-mvm-that-runs-in-a-folder-for-tests.ts` beside it,
wrote its stand-in programs as CommonJS text with `require` in them,
and gave the folder no module type of its own.

Node reads a file whose name carries no extension by the module type of the nearest `package.json` above it,
and where these programs land decides which one that is.
A check's own run writes them under the account's `~/temp/agent`
(`scratchParent` in both stand-in modules),
and no `package.json` stands above that folder,
so they read as CommonJS and those files passed on the machine in the same run.
The two controls that hand a check a home of its own,
`e2e/a-check-that-reaches-a-stand-in-mvm-writes-under-no-watched-home.unit.test.ts` and
`e2e/a-check-gives-its-children-a-home.unit.test.ts`,
put it under `package/git-policy/cli/target/…`,
where `package/git-policy/cli/package.json:5` says `"type": "module"`:
there the program was read as an ES module,
and its third line,
`const fs = require('node:fs')`,
threw.
The ten cases are in the children of those two controls.

So the defect is a fixture that takes the module type of the package it lands in,
and the mend is a fixture that states its own.

Three measurements name it.

The first is on the rented machine itself,
on 2026-12-06,
with the machine's own Node 26.14.0,
which the preparation installs from this repository's own pinned tarball
(`/home/ubuntu/git-policy-cli-rented/node/bin/node`),
an extensionless CommonJS program,
and a `package.json` naming the module type beside it:

- under `{"type":"module"}` the program printed the `ReferenceError` above,
  at `mvm:2:12`;
- with `{"type":"commonjs"}` written beside it,
  the same program printed its own line and ended 0.

The second is on this workstation,
on the same day,
with the same Node 26.14.0,
on a program under `package/git-policy/cli/target/…`:

- with no `NODE_OPTIONS`,
  a program under `package/git-policy/cli/target/…` printed the `ReferenceError`;
- with `NODE_OPTIONS=--permission-audit`,
  which every session of this workstation carries
  (`doc/research/node-permission-default-with-npm.md`),
  the same program ran as CommonJS and printed its line;
- `NODE_OPTIONS=--no-warnings` and `NODE_OPTIONS=--trace-warnings` both kept the `ReferenceError`,
  so it is the permission audit,
  and not any `NODE_OPTIONS`,
  that does it.

The third is on the same workstation and the same Node,
and it separates the two folders:

- the program under the account's `~/temp/agent`,
  with no `package.json` above it,
  printed `ran-as-cjs` and ended 0 both with `NODE_OPTIONS` unset and with `--permission-audit`;
- the same program under a folder whose `package.json` says `{"type":"module"}` printed
  `file:///…/path/mvm:2` and its `require` line and ended 1 with `NODE_OPTIONS` unset,
  and printed `ran-as-cjs` and ended 0 with `NODE_OPTIONS=--permission-audit`.

That is why these cases passed here and failed there:
this workstation's own variable decides the module type of a program written with none,
and the rented machine has no such variable,
so only the folders this package's own type reaches failed there.

## The mend

`bin/stand-in-node-program-files-for-tests.ts` is the one place that writes a stand-in Node program.

It writes the folder's own `package.json`,
naming the CommonJS module type,
then each program,
with the running Node on its first line and the owner's own mode.

Every fixture that wrote such a program by hand writes it through that call now:

- `bin/stand-in-mvm-for-tests.ts`:
  the stand-in `mvm` and `node`;
- `bin/stand-in-mvm-that-runs-in-a-folder-for-tests.ts`:
  the stand-in `mvm` and `hostname`;
- `bin/stand-in-gate-programs-for-tests.ts`:
  the stand-in `systemd-run` and `systemctl`;
- `bin/stand-in-scope-programs-for-tests.ts`,
  `bin/stand-in-install-programs-for-tests.ts`,
  `bin/stand-in-wrapper-for-release-smoke-tests.ts`,
  and `bin/stand-in-git-that-records-its-environment-for-tests.ts`:
  the stand-ins those fixtures start;
- `bin/native-rented-gate.unit.test.ts` and `e2e/a-check-gives-its-children-a-home.unit.test.ts`:
  the stand-in `node` each writes for the ZFS recipe's own `create` step.

`bin/stand-in-node-program-files.unit.test.ts` holds the rule with two arms,
both started with `NODE_OPTIONS` taken out of the child's environment,
so the workstation's own answer cannot hide the question:
a program written by that call runs as CommonJS inside this package's `"type": "module"` scope,
and the same program written with no `package.json` beside it is refused with the module error.

## What this page does not hold

The guest drivers,
the stand-in `mvm` and the machine store are the subjects of
`e2e/README.md`'s sections on the home a check gives its children;
this page records the module type and nothing about them.

A fixture program written into the account's own `~/temp/agent`,
which is in no package,
reads the same way with or without the folder's `package.json`.
Seven files still write one that way,
and none of them is started by a check that is handed a home inside this package,
so none of them has met this defect:
`bin/native-lock-check.unit.test.ts`,
`bin/native-gate-container.unit.test.ts`,
`bin/native-gate-clippy-toolchain.unit.test.ts`,
`bin/native-fuzz-base-image-deadline.unit.test.ts`,
`bin/native-ts-checks.unit.test.ts`,
`bin/native-layered-build.unit.test.ts`,
`bin/native-planted-controls-sync.unit.test.ts`,
and `e2e/hook-program-fixture.ts`.

This round did not change them:
a fixture written there tomorrow,
that moves under a check's home,
would meet this defect again,
which is what the module's own doc says beside the rule.

Every one of them is written by the one writer now,
and the five cases the gate after `0.6.1-alpha.64` failed for another cause are
`doc/the-stand-in-programs-the-tests-write-2026-12-07.md`.
