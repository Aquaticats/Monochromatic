# monochromatic-mvm

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

## Status

Unapproved and non-final.
**Written by Claude** on 2026-12-31.
The `gcloud exec` kept-connection answer was written by Claude on 2027-01-01;
no owner acceptance is quoted.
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

### `scan-a-branch`

`scan-a-branch` is answered here when a listing file is handed with `--live-listing`:
its own strict parser,
its Git reads and its findings and counts print today's words and exit with today's statuses,
without starting Node.
Without a listing file the command still hands the call over,
because only today's TypeScript asks the providers which machines exist now.

### Server

With `MVM_SERVER=1` in the built program,
every listing a provider folder answers,
its `list` and `ls` calls with or without `--prefix`,
is answered by one server for the account,
which the first call starts and the second finds without a new provider connection,
and which answers inside the client where no server can run.
A listing that hands the call over stays handed over by the client.
The server says it is `ready` and runs nothing before the client sends its word to go;
a client that leaves after `ready` leaves the server running nothing,
and once the client has sent that word,
it waits for the server's answer as long as the server lives and never answers the command itself;
a server that ends after that leaves one sentence naming `mvm list` and a nonzero status.
See [Google Cloud](doc/gcloud.md).
Nothing of it is switched on for a person who types `mvm` today.

### `mvm shutdown`

`mvm shutdown` ends the running `mvm` server of the account.
It asks the server to end through the shared first message of the server-life library,
which the server hears even when every place is taken,
and says so in one line:
`mvm: the server ends: it takes no new command and waits for any command it is running to finish`.
A server with a command under way finishes that command,
takes no new one and then ends.
When no server runs the command prints `mvm: no server is running for this account` and exits zero.
No backend or host is chosen,
so `--backend` and `--host` have no meaning for it and are refused in words.

Only the Rust program has this command,
because only it starts the account's server;
the TypeScript program loses nothing without it.

### `spot-providers`

`spot-providers` is answered here from the spot-machine log:
its folder and `MVM_SPOT_MACHINE_LOG_DIR` override,
its JSON line shape,
torn and unknown lines skipped,
both log files read in today's order,
and today's verdict,
counts and naughty window printed.
`MVM_TEST_CLOCK_MS` fixes the moment a test judges the log at.
TypeScript stays the log's only writer.

### Commands each provider answers

Each provider names its own commands and the hand-over of every other call,
in `src/<provider>/answer_the_commands_it_names.rs`;
the pages below say what each answers:

- [Beam](doc/beam.md)
- [Podman](doc/podman.md)
- [libvirt](doc/libvirt.md)
- [Google Cloud](doc/gcloud.md)
- [Hyper-V](doc/hyper-v.md)
- [Windows Sandbox](doc/windows-sandbox.md)
- [UTM](doc/utm.md)
- [Amazon](doc/aws.md)
- [auto](doc/auto.md)

### Every other call

Every other call is handed over to today's TypeScript program unchanged.
The reading of the provider records stands in its own module for other commands to use,
and the listing's record checks stand in one module both listings call.
The reading of a kept zone list,
a kept machine-types list and a dated price list stand in their own modules for other backends to use.
The files a `run-commit` command names with `--pull` have their Rust piece in
`src/bringing_back_what_a_command_left/files_a_command_left.rs` (host naming,
the folder check before the run,
the whole-or-nothing write and the failure lines with their status),
but nothing calls it yet and `run-commit` is still handed over.

Checked by its own Rust tests in `package/mvm/cli-rust` on a rented machine,
including a test that compares every command name,
option,
value name,
allowed value,
default and sentence with today's parser,
except `shutdown`,
which only this program has,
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
The commands this program answers itself stand under "Status",
with each provider's commands on its own page under `doc/`,
and each provider names its own commands in its folder.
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

Today's program is found,
in order:
from the checkout the caller stands in,
from the main checkout whose `.cache/mvm-bin` link started this program
(the link in the first argument,
else the `PATH` entry whose link resolves to this executable),
from the checkout holding this executable,
and from the checkout this executable was built in,
baked in at compile time.
Each walk takes the nearest folder holding `package/mvm/cli-rust/Cargo.toml`
as that checkout's root,
and the TypeScript program beside it.
An installed program outside every checkout therefore still hands over;
see the [install runbook](../../../doc/runbook/install-the-rust-mvm-from-main.md).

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

Install a built program from `main` in front of `mvm` in a checkout,
and take it back:

```sh
# package/mvm/cli-rust/README.md
pants --no-pantsd run //package/mvm/cli-rust:install -- --program package/mvm/cli-rust/target/release/mvm --commit <hash>
pants --no-pantsd run //package/mvm/cli-rust:install -- --back
```

The program that runs is `~/.local/share/mvm/program/current/mvm`,
the same path for every build,
so a firewall that allows programs by path asks about it once;
a copy of the last two builds stays at `~/.local/share/mvm/program/<hash>/mvm`,
and the checkout's `.cache/mvm-bin/mvm` links to `current/mvm`.
`--back` removes only that link;
the TypeScript shim runs again.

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
`mvm --backend beam list`,
`mvm --backend beam leftovers`,
`mvm --backend beam destroy` over the Beam stand-in,
`mvm --backend beam remove-template` over the Beam stand-in,
`mvm --backend beam exec` over the Beam stand-in,
and `mvm --backend podman list`,
`mvm --backend libvirt list`,
`mvm --backend libvirt destroy`,
`mvm --backend libvirt exec`,
`mvm --backend hyper-v list`,
`mvm --backend hyper-v exec`,
`mvm --backend utm list`,
`mvm --backend utm destroy`,
`mvm --backend utm exec`
and `mvm --backend aws list`
and `mvm --backend aws destroy`
and `mvm --backend auto exec` with the same calls to `node package/mvm/cli/src/cli.ts` directly,
in turns,
and hold the program to at most `1.25` times the direct program's time.
