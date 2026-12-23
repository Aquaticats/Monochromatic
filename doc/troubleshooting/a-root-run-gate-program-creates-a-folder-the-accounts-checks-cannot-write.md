# A root-run gate program made a `node_modules/.monochromatic` folder the account's checks could not write

Unapproved and non-final:
the owner declares completion.
Written on 2026-12-10 by the round for issue 6898,
over the post-split rented gate run of that day and the `gr-check-1` machine this round made and destroyed,
with `package/git-policy/cli` at `0.6.1-alpha.67` and the toolchain `chromapm.lock.json` pins.

## Symptom

A rented gate's three TypeScript checks each wrote this line while the gate ran beside them:

```text
logger file sink: Project directory ".../package/git-policy/cli/node_modules/.monochromatic":
EACCES: permission denied
```

The gate's own steps were unaffected:
its suite and Clippy answered.
What was lost was the checks' own log record under that folder,
which `@monochromatic-dev/logger-core`'s file sink writes.

Measured on the rented machine `gt-gate-1` on 2026-12-10 (issue 6898):

```text
$ ls -ld node_modules node_modules/.monochromatic
drwxr-xr-x 12 ubuntu ubuntu 4096 node_modules
drwxr-xr-x  3 root   root   4096 node_modules/.monochromatic
```

## Root cause

`package/git-policy/cli.container-tests/src/remote_prepare_gate_scripts.rs` starts the gate's own program as root,
because the container engine that program drives is rootful
(`doc/troubleshooting/a-fresh-gate-machines-account-cannot-read-what-root-prepared-for-it.md` walks why).
That program,
`package/git-policy/cli.container-tests/src/remote_verdict_program.rs`,
made its scratch folder inside the tree it had been pushed into,
under the account's own `node_modules`:

```ts
const SCRATCH_ROOT = 'node_modules/.monochromatic/git-policy-rented-gate';
```

That constant is gone:
the program makes its scratch folder with `scratch_folder_of`,
whose default base is `GATE_SCRATCH_ROOT`,
a folder under `RENTED_MACHINE_ROOT` that the account's checks never read.

Its first act was `mkdir(scratch, { recursive: true })`,
so the parent `.monochromatic` folder came into being owned by `root`,
at mode `0755`.

The package's three TypeScript checks run as the machine's account
(`runuser --user ubuntu --`,
in the same script) and were started a moment before.
The logger sink makes its project directory under `node_modules/.monochromatic` and appends to it,
so a folder only root may write refused every one of the three.
The account could not repair it either:
`node_modules` is the account's,
but the `.monochromatic` folder inside it is root's,
and changing another account's folder is refused.

The tree is unpacked afresh for each call,
so nothing persisted and nothing warned:
the same collision happened on every call whose program ran a gate.

## Verification

The reading that proves the fix,
without a rented machine:

```bash
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- remote_verification_program
```

Its cases hold three things:

- `GATE_SCRATCH_ROOT` stands under `RENTED_MACHINE_ROOT` and names no `node_modules` segment;
- the module's own source spells no `node_modules` path behind any quote,
  so a later edit cannot put the scratch folder back inside a tree;
- `scratch_folder_of(Some(base))` makes one fresh folder per call under the base it is given,
  and none inside a `node_modules` folder.

The rented-machine reading is this round's `gr-check-1` checks run:
`node_modules/.monochromatic` stood `ubuntu:ubuntu` and the checks' log held zero `EACCES` lines.
The round's report records that log beside this doc's commit.

## What does not work

- **Making the folder first as the account.**
  The gate's script does unpack the tree as the account,
  but the program runs as root and would still have to be trusted to keep every path it writes the account's.
- **`chown` after the program ends.**
  The checks write into the folder while the gate runs,
  so a repair at the end is too late for the record the run needed.
- **Putting the scratch under `/tmp`.**
  Forbidden here (`AGENTS.md` rule `ATH`),
  and the machine root is the machine's own folder for work of this kind.

## Upstream filing decision

Nothing to file.
`remote_verdict_program.rs`,
the gate's script and the logger sink are this repository's own code,
and no third-party tool behaved unexpectedly.
This doc is the durable record.
