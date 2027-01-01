# monochromatic-mvm

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

## Status

Unapproved and non-final.
**Written by Claude** on 2026-12-31.
This is part of step 2 of [`doc/planning/mvm-in-rust.md`](../../../doc/planning/mvm-in-rust.md):
the program defines every command of `mvm` with `clap`
and answers `mvm --help` and `mvm <command> --help` from those declarations without starting Node.
Its help takes `clap`'s layout with today's words,
as the owner chose on 2026-12-31.
A wrong call clap can refuse is refused with clap's own message on standard error,
with exit status 1 and nothing on standard output,
without starting Node.
A missing,
retired or unknown backend word keeps today's sentence.
`scan-a-branch` is answered here when a listing file is handed with `--live-listing`:
its own strict parser,
its Git reads and its findings and counts print today's words and exit with today's statuses,
without starting Node.
Without a listing file the command still hands the call over,
because only today's TypeScript asks the providers which machines exist now.
`spot-providers` is answered here from the spot-machine log:
its folder and `MVM_SPOT_MACHINE_LOG_DIR` override,
its JSON line shape,
torn and unknown lines skipped,
both log files read in today's order,
and today's verdict,
counts and naughty window printed.
`MVM_TEST_CLOCK_MS` fixes the moment a test judges the log at.
TypeScript stays the log's only writer.
`--backend gcloud sizes` is answered here from the kept zone list,
machine types and dated price list:
the same files today's program reads,
with today's lines and status,
including a call with no named zones or with a region in `--location` or `MVM_GCLOUD_ZONES` while the kept zone list is fresh,
and the whole call is handed over when any file is missing,
unreadable,
of another shape,
from the future or older than today's program accepts.
No request to Google is written here.
`--backend beam sizes` is answered here from the kept Beam dated price list in the same folder,
with today's lines and status,
and the whole call is handed over when that file is missing,
unreadable or older than a day;
a disk size,
named server type or location is refused in today's words without Node.
No request to Beam is written here.
`--backend beam list` and its `ls` alias are answered here from one `beam vm list` call with the same words,
environment and sixty-second deadline today's program uses:
the same rows,
prefix filter and count,
error words,
masking of identifiers and addresses,
and exit status are printed without Node,
and the call is handed over before Beam starts when the provider-record folder exists,
the call is verbose,
named a host alias,
or the configured Beam command variable is malformed.
`--backend podman list` and its `ls` alias are answered here from one `podman ps` call with the same words,
environment and sixty-second deadline today's program uses:
the same rows,
prefix filter and count,
failed-command words and exit status are printed without Node,
and the call is handed over before Podman starts when the provider-record folder exists,
the call is verbose,
named a host alias,
or the configured Podman command variable is malformed.
One sentence differs from the TypeScript program:
an answer that is not JSON prints `mvm: podman ps printed no JSON: <excerpt>` instead of Node's `JSON.parse` message.
The reading of a kept zone list,
a kept machine-types list and a dated price list stand in their own modules for other backends to use.
Every other call is handed over to today's TypeScript program unchanged.

Checked by its own Rust tests in `package/mvm/cli-rust` on a rented machine,
including a test that compares every command name,
option,
value name,
allowed value,
default and sentence with today's parser,
and by `//package/mvm/cli:test.unit` with `MVM_PROGRAM_UNDER_TEST` naming the built program.
Open:
the fallback that takes Node from `/proc/<parent>/exe` is Linux only,
and every system other than Unix is refused.

## What it does

`mvm --help` and `mvm <command> --help` print clap's help pages from the declarations in `src/`,
without looking for Node or the checkout's script.
A wrong call is refused by clap with its own message naming the option,
the value,
its choices or range,
the usage and a suggestion,
except a missing,
retired or unknown backend word,
which keeps today's sentence.
The hidden worker words and a `scan-a-branch` call with no `--live-listing` file are handed over.
`spot-providers` reads the log without a backend and without Node.
`--backend gcloud sizes` reads the kept zone list,
machine types and dated price list without Node when all three are young.
`--backend beam sizes` reads the kept Beam dated price list without Node when it is young.
`--backend beam list` runs one `beam vm list` call with today's words and deadline without Node.
`--backend podman list` runs one `podman ps` call with today's words and deadline without Node.
Every other call replaces itself with Node running `package/mvm/cli/src/cli.ts` in the checkout that holds it,
including a call whose words after `--` belong to the machine's command.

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

Its speed tests compare a call it hands over (`mvm scan-a-branch --bogus`,
which the branch scan's own parser refuses),
`mvm spot-providers`,
`mvm --backend gcloud sizes`,
`mvm --backend beam sizes`,
`mvm --backend beam list`
and `mvm --backend podman list` with the same calls to `node package/mvm/cli/src/cli.ts` directly,
in turns,
and hold the program to at most `1.25` times the direct program's time.
