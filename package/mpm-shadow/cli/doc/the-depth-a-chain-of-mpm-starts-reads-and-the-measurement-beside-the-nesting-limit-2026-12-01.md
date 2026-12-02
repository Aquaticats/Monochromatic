# The depth a chain of `mpm` starts reads, and the measurement beside the nesting limit

Written by the round for issue 6870,
which found that `MAX_NESTING` in `src/nesting.rs` had neither a measurement nor an owner decision beside it.
This page is the measurement.
It stands beside the figure in that file's documentation above the declaration,
and the rule it answers is the repository's own,
that a shipped limit cites a workload measurement
or an owner decision beside its value (`AGENTS.md`,
rule `LQM`).
**Unapproved and non-final**:
the owner declares completion.
What is open is named in the last section.

## The figure, and the quantity it counts

`MAX_NESTING` is `4` and lives at `package/mpm-shadow/cli/src/nesting.rs`.
It is compared with the value of the variable `MPM_SHADOW_NESTING` that a start of the shadow reads
(`nesting_depth`,
`must_refuse`),
and the shadow hands the program it starts that value plus one
(`src/shim.rs`,
`start_and_wait(&program, &arguments, depth + 1)`).
So a chain of `mpm` starts is bounded at four starts of the shadow,
and the fifth start is refused with status `126`.

Two things are counted below and they are not the same number:

- the value a start of the shadow **read**,
  which is what the refusal compares with the figure;
- the value a program the shadow started **inherited**,
  which is one more,
  and which is what a further start of the shadow would read.

## How the depth was read

Every arm below ran one command with this branch's built `mpm-shadow` first on `PATH` under the name `mpm`,
and a stand-in for the real `mpm` after it.
The stand-in writes the value of `MPM_SHADOW_NESTING` it inherited and then runs the real `mpm` by its own path,
so each command really ran.
The arm ran under a trace of `execve`:

```sh
# the shape every arm had, and the one variable the trace is read for
strace -f -v -s 65535 -e abbrev=none -e trace=execve -o <trace> <the command>
```

The trace was turned into the readings below by a filter that prints,
for each start,
the program,
the name it was invoked as,
and the value of that one variable.
Nothing else of any environment was printed,
and the trace file was deleted as soon as it was read.

A start is a start of a shadow when the file the process ran carries `.monochromatic_shadow_identity`,
the section every shadow of this family carries,
whose text names its crate and version.
The program a shadow starts is told apart from the shadow by that section and not by its name,
and the family's other three shadows are not counted as reads of the depth:
`MPM_SHADOW_NESTING` is read by `monochromatic-mpm-shadow` alone
(`package/mpm-shadow/cli/src/nesting.rs`,
`NESTING_ENV`;
`rg NESTING_ENV package/cargo-shadow/cli/src package/pnpm-shadow/cli/src package/search-shadow/cli/src` finds nothing).

A start whose first word is one of the toolchain verbs or their aliases
(`install`,
`i`,
`update`,
`up`,
`upgrade`,
`outdated`,
`list`,
`ls`,
`verify-archive`,
`bin`) never reaches the depth check at all:
`main.rs` runs the shadow's own command for such a word,
and only every other command line goes through `run_shim`,
which reads the count.
Those starts are marked "reads none" below,
because counting them as a read of zero would report a check the program does not make.

The depth each arm was measured at was read on 2026-12-01 between 22:41:34-05:00 and 22:45:12-05:00,
on the workstation this round ran on,
with other sessions loading it.

## A person's commands that go to the real `mpm`

Each of these ran in a home folder of the round's own,
with `CARGO_HOME`,
`TMPDIR`,
`XDG_RUNTIME_DIR` and the three XDG folders under it as well,
so the shadow's post-run cleanup read an empty cargo registry and deleted nothing.

`mpm --version`,
exit status 0.
One start of the shadow,
invoked as `mpm`,
first word `--version`.
It read no count at all (`MPM_SHADOW_NESTING` absent,
which the arms below count as zero),
and it started the real `mpm` with `1`.

`mpm --tree`,
exit status 0.
The same reading as `mpm --version`.

`mpm which sh`,
exit status 0.
One start of the shadow read no count,
and the real `mpm` inherited `1`.
`cargo-shadow` and `pnpm-shadow` were started by the real `mpm` and inherited `1`;
neither reads the variable.
The real `mpm` printed one line on standard error that a manager timed out at 120 s (`cpan`),
which is the manager's own wait and not this count.

`mpm which mpm`,
exit status 0.
The same reading as `mpm which sh`.
This is the one command that names `mpm` itself,
and the real `mpm` reported the first `mpm` it found on `PATH` without starting it.

`mpm managers`,
exit status 0.
The same reading as `mpm which sh`.

`mpm --quiet installed`,
exit status 0.
Two starts of the shadow,
and one of them read no count:
one was invoked as `mpm` with first word `--quiet` and read no count,
and the other was a launcher invoked as `cargo` with first word `--version`,
which ran the toolchain commands and never read the count.
The real `mpm` inherited `1`,
and a `pnpm-shadow` the real `mpm` started inherited `1`.
This is the widest of these commands,
and it starts every manager's own listing.

`mpm --dry-run install slopo`,
exit status 0.
One start of the shadow read no count,
the real `mpm` inherited `1`,
and `cargo-shadow` and `pnpm-shadow` inherited `1`.
The `--dry-run` form is the read-only one:
the real `mpm` printed what it would run and ran none of it.

## The shadow's own verbs

These run the shadow's toolchain commands,
so the depth check never runs.
They ran in a copy of `toolchain.plan.jsonc` and `toolchain.lock.json` under the round's own folder,
so a verb that wrote a lock wrote the copy and not the worktree.

`mpm bin`,
exit status 0.
One start of the shadow,
first word `bin`,
no count read,
and no program started.

`mpm list`,
exit status 0,
run in the worktree with the workstation's own home folder.
One start of the shadow,
first word `list`,
no count read,
and no program started.
It listed 67 tools,
because it reads the plan and lock and does not start `mpm`.

`mpm install --lockfile-only --frozen-lockfile`,
exit status 0.
One start of the shadow,
first word `install`,
no count read,
no program started.
It printed `toolchain lock is current: 67 tools, digest verified` and wrote nothing.

## The repository's tasks

These ran in the worktree with the workstation's own home folder,
because `mise run` reads this repository's sops store through the age key under it;
the record of that limit is in
[the bounds on a wait for a program](the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md),
the section "The nesting this repository's tasks make,
one shadow start".
No task of this repository runs `mpm`.
The six `toolchain:*` tasks run `mpm-shadow` through `package/monorepo-task/core-exec/src/mpm-shadow.ts`,
which runs the binary by its path under the name `mpm-shadow`,
and the toolchain's install routes run `pnpm`,
`uv`,
`cargo`,
`rustup` and `git`
(`src/toolchain/install_managers.rs`,
`install_mpm_pnpm` and `install_mpm_uvx`),
never `mpm`.

`mise run toolchain:list`,
exit status 0.
Three starts of `mpm-shadow`,
all by path,
none of them under the name `mpm`:
two were the bootstrap asking `mpm-shadow --version`,
and one ran `list`.
None read the count,
and no program inherited it.

`mise run toolchain:lock:check`,
exit status 0.
Three starts of `mpm-shadow` by path,
none under the name `mpm`:
two asking `--version` and one running `install --lockfile-only --frozen-lockfile`.
None read the count.

`mise run //package/or-throw/core:test:unit`,
exit status 0.
No shadow start at all,
so nothing read the count.

`mise run //package/pnpm-shadow/cli:lint`,
exit status 0.
No start of `mpm` and no start of the `mpm` shadow.

## The controls: this reading can show a deeper chain

These arms began with the count already in the environment,
so they measure the same instrument against a chain that really is at a depth.

- `MPM_SHADOW_NESTING=1 mpm --version`:
  the start read `1`,
  and the real `mpm` inherited `2`.
- `MPM_SHADOW_NESTING=2 mpm --version`:
  the start read `2`,
  and the real `mpm` inherited `3`.
- `MPM_SHADOW_NESTING=3 mpm --version`:
  the start read `3`,
  and the real `mpm` inherited `4`.
- `MPM_SHADOW_NESTING=4 mpm --version`:
  the start read `4`,
  started nothing,
  and exited with status `126` printing the nesting refusal.

So the reading above of no count at all is a reading the same instrument makes on a chain of one start,
and the same instrument shows a chain of five starts refused at the fifth.

## What the measurement shows

- The deepest count an honest chain of `mpm` starts was measured to **read** is **none at all**,
  which is zero.
  Every command a person types and every task of this repository was measured at no count read,
  or at no start of the shadow at all.
- The deepest count an honest chain was measured to **hand** the program the shadow starts is **1**.
- The figure is `4`.
  It is four times the count a start hands the program it starts,
  and four above the deepest count a start read.
  Nothing measured here reads a count at all,
  so no honest chain measured here comes near the refusal.
- What a chain needs to read a count above zero is a program the shadow started that runs `mpm` again.
  None was found on this account:
  the real `mpm` runs its managers' own listings and its own subcommands and starts no `mpm`
  (measured in `mpm which sh`,
  `mpm which mpm`,
  `mpm managers` and `mpm --quiet installed`),
  and this repository's tasks run `mpm-shadow` by path.
  The chain the count ends is the ring a program makes,
  which is measured in
  [search-shadow copies start each other without end](../../../../doc/troubleshooting/search-shadow-copies-start-each-other-without-end.md)
  and is not an honest chain.

## What could not be run, and what that leaves unmeasured

- `mpm i -g <tool>` and `mpm install <tool>`,
  the two command lines that install a tool.
  A form of them that installs nothing on this workstation was not available for the tools this account uses,
  and this round installs nothing.
  What is left unmeasured is whether a tool's own install script runs `mpm`:
  that would be a second start of the shadow,
  reading `1`.
  Every route this crate installs a tool by was read instead
  (`src/toolchain/install_managers.rs`:
  `pnpm add --global`,
  `uv tool install`),
  and neither runs `mpm`.
- A start a launcher makes appears in some traces as `execve("/proc/self/fd/N", ...)`,
  whose file cannot be read after the process ends.
  Those lines are named in the arms above and none of them is a start of `mpm`:
  each one's invoked name is the launcher's own path,
  such as `.cache/toolchain-bin/cargo`.
  A chain that reaches `mpm` through such a launcher hop would still be counted at the `mpm` start it leads to,
  which the trace holds by its own path.
- `mpm --bar-plugin-path` and the bar plugin it names run `mpm` again from the plugin,
  which would be a second start reading `1`.
  That plugin is for a macOS bar host this machine does not run,
  so it was not run,
  and the start was not measured.

## Taking the figures again

The arms are a script,
and it is not committed with this page:
it wrote to a folder of the round's own,
and what a reader needs is above.

To take them again:

```sh
# a home folder, a cargo home, a tmp folder and a state folder of the run's own
# <fixture>/shadow-bin/mpm, a link to the built mpm-shadow of the branch under the name mpm
# <fixture>/real-bin/mpm, a stand-in that writes ${MPM_SHADOW_NESTING-absent} and then execs the real mpm
env --unset=DBUS_SESSION_BUS_ADDRESS --unset=MONOCHROMATIC_SHADOW_STARTED_BY \
  --unset=MPM_SHADOW_NESTING \
  HOME=<fixture>/home CARGO_HOME=<fixture>/cargo TMPDIR=<fixture>/tmp \
  XDG_RUNTIME_DIR=<fixture>/xdg XDG_CONFIG_HOME=<fixture>/xdg XDG_CACHE_HOME=<fixture>/xdg \
  XDG_DATA_HOME=<fixture>/xdg XDG_STATE_HOME=<fixture>/xdg CHAIN_LOG=<fixture>/log \
  PATH=<fixture>/shadow-bin:<fixture>/real-bin:$PATH \
  strace -f -v -s 65535 -e abbrev=none -e trace=execve -o <trace> mpm --version
```

The control that shows the reading can move is the same command,
with `MPM_SHADOW_NESTING=3` set instead of unset:
it must read `3` and start the real `mpm` with `4`.

## What is open

- The measurement says nothing about a chain a program the shadow started makes by running `mpm` again,
  beyond the two cases above that were not run.
  The figure itself was not moved by this round:
  it stands at `4` with this measurement beside it,
  and whether four is the figure the owner wants is the owner's to say.
- The window between two starts of the shadow on this account is unmeasured:
  nothing here says how long a chain lasts,
  only how deep it goes.
