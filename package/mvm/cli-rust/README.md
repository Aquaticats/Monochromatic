# monochromatic-mvm

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

## Status

Unapproved and non-final.
**Written by Claude** on 2026-12-31.
This is the first part of step 2 of [`doc/planning/mvm-in-rust.md`](../../../doc/planning/mvm-in-rust.md):
the program `mvm` hands every call over to today's TypeScript program unchanged.
Reading the command line,
printing the help and printing the refusals are later parts,
left to the next person.

Checked by its own Rust tests in `package/mvm/cli-rust` on a rented machine,
and by `//package/mvm/cli:test.unit` with `MVM_PROGRAM_UNDER_TEST` naming the built program.
Open:
the fallback that takes Node from `/proc/<parent>/exe` is Linux only,
and every system other than Unix is refused.

## What it does

`mvm` replaces itself with Node running `package/mvm/cli/src/cli.ts` in the checkout that holds it.
It reads no option and prints nothing of its own,
except one message when it cannot hand over.

On Unix the hand-over is `execve`:
the process number stays the same,
so arguments pass unchanged,
including ones that are not UTF-8,
empty ones,
and very long ones,
standard input,
output and error,
the working folder,
the environment,
the exit status,
and signals such as Ctrl-C,
all pass through unchanged,
and one Ctrl-C reaches today's program once.

On a system that is not Unix,
it refuses with one message that names the reason and what to run instead.

## How it finds the two pieces

Today's program is found from the checkout that built this executable:
`mvm` walks up from its own executable path,
and takes the first folder holding `package/mvm/cli/src/cli.ts`.
It does not depend on the caller's working folder.

Node is found the way `mvm` finds it today:
the word `node` on `PATH`,
as the pnpm shim and the `#!/usr/bin/env node` line of `src/cli.ts` look it up.
When `PATH` holds no `node`,
it uses the executable of the process that started this wrapper when that executable is named `node`,
without changing `PATH` for today's program;
a Node test runner that strips `PATH` starts this way.

Each failure is one message on standard error,
with status `1` and nothing on standard output:

- no checkout program:
  the message names `package/mvm/cli/src/cli.ts`,
  the executable searched from,
  and the build command `pants --no-pantsd export-codegen //package/mvm/cli-rust:build`.
- no Node:
  the message names `node` on `PATH`,
  the `PATH` value searched,
  the parent check,
  and either putting Node on `PATH` or running `node <program>` directly.

## Use

```sh
# package/mvm/cli-rust/README.md
# from the repository root
pants --no-pantsd export-codegen //package/mvm/cli-rust:build
./package/mvm/cli-rust/target/release/mvm --help
```

Run the mvm suite through it:

```sh
# package/mvm/cli-rust/README.md
MVM_PROGRAM_UNDER_TEST="$PWD/package/mvm/cli-rust/target/release/mvm" pants --no-pantsd export-codegen //package/mvm/cli:test.unit
```

Its speed test compares `mvm --help` through the wrapper with `node package/mvm/cli/src/cli.ts --help` directly,
in turns,
and holds the wrapper to at most `1.25` times the direct program's time.
