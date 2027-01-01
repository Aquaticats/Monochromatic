# mvm in Rust

**Written by Claude** on 2026-12-31.
The owner decided that `mvm` is rewritten and what it keeps;
the way there is proposed here and was not yet read by the owner.

## What this page is for

It says how `mvm` moves from TypeScript to Rust,
in which order,
and what proves each step.
A veto on any part of it is welcome at any time.

## What the owner decided

- `mvm` is rewritten in Rust,
  because Bun has not proven its stability yet
  ([decision](../decision/mvm-tests-start-their-helpers-under-bun-until-mvm-is-written-in-rust.md)).
- The rewrite starts once nothing about `mvm` has to be wrong at a glance.
  Little use and slowness do not count against that until the start,
  and count again from then on
  (the same page).
- Every place `mvm` runs at today stays
  ([decision](../decision/mvm-in-rust-keeps-every-place-mvm-runs-today.md)).

## What there is today

Counted on `main` on 2026-12-31,
without blank lines and comments:

- the program:
  1,044 files with 130,276 code lines
- its tests and stand-ins:
  372 files with 144,773 code lines

The parts by code lines of the program:

- shared code and commands:
  31,596
- Google Cloud:
  23,194
- Amazon:
  13,762
- Hyper-V:
  11,561
- the Mac:
  7,758
- `auto`:
  6,197
- OVHcloud:
  6,127
- Beam:
  5,784
- `run-commit`:
  4,993
- reaching a host over SSH:
  4,327
- Hetzner:
  2,944
- run reports:
  2,539
- Windows Sandbox:
  1,722
- Beam containers:
  1,604
- Podman:
  1,557
- price lists:
  1,234
- libvirt:
  1,198
- Google Cloud Run:
  1,073

81 of the 283 test files judge `mvm` as a program,
the way a person does,
with small programs standing in for `ssh`,
Google and the others.
Those files do not care what language `mvm` is written in.
They were counted on 2026-12-31 by a run of the whole suite with a program that does nothing in the place of `mvm`:
they are the files that turned red,
and one more whose check was too weak and is sharper now.
The other files call functions of the TypeScript,
or start `mvm` to check how Node starts it.

## How it goes: one program that takes over part by part

A Rust program becomes `mvm`.
It carries out what has been carried over
and hands every other command,
unchanged,
to the TypeScript program.
When nothing is left to hand over,
the TypeScript is deleted.

A person types the same commands all the time and gets the same answers.
Each part meets real jobs as soon as it is ready.

Three ways were compared.

### Part by part behind one command

For it:
faults show up a few at a time,
in a part that was just changed,
and the rest keeps working.
Against it:
for a while two languages read the same records,
holds and notes on disk,
so those formats stay as they are until the end.

### The TypeScript calls Rust functions

For it:
small steps too.
Against it:
Node starts first until the very last day,
so the start gets no faster,
and a loader has to be built that is thrown away afterwards.

### The whole program first, then one switch

For it:
no time with two languages.
Against it:
the first real job comes at the end,
with every fault at once,
and each repair of the TypeScript in the meantime has to be made twice.

### Which one, and why

Ranking:
part by part > TypeScript calls Rust > one switch.
The first beats the second,
because it gives the quicker start with the first part and builds nothing to throw away.
The second beats the last,
because it meets real jobs early.

## The order

1.  The test files that start `mvm` can start any program named to them.
    Shown by:
    all of them green with today's program named that way,
    and red with one that does nothing.
    The variable `MVM_PROGRAM_UNDER_TEST` names the program (`package/mvm/cli/src/fixture.cli-harness.ts`).
2.  The Rust program reads every command line,
    prints the help and every refusal,
    and hands all work over.
    Shown by:
    the same test files green with it in front.
    On 2026-12-31 at 15:46 (-05:00) the owner was asked whether the new Rust help keeps today's layout byte for byte or takes `clap`'s layout with today's words,
    and chose "New layout,
    same words (Recommended)" over "Keep the old layout exactly":
    each command is described once,
    and the help follows from that description.
    **Written by Claude** on 2026-12-31 from that answer.
3.  What several places share:
    sizes and prices,
    records of runs and machines,
    holds,
    the reading of this computer's load,
    SSH connections.
    Amazon's `sizes` is not part of this step:
    it asks Amazon for the enabled regions at every call,
    because that also says whether the sign-in still stands
    (`package/mvm/cli/src/backend/aws/reads.ts`,
    `readRegions`),
    so it comes with Amazon itself.
4.  Beam,
    because most runs go there.
5.  Google Cloud,
    because the next most go there and it is the largest part.
6.  `auto`,
    with Podman,
    libvirt and Beam's containers.
7.  The Windows computer and the Mac.
8.  Amazon,
    OVHcloud,
    Hetzner and Google Cloud Run.
9.  The server in `package/mcp/mvm`,
    which gives agents `mvm` as tools,
    starts the Rust program instead of importing the TypeScript.
10. The TypeScript,
    its stand-ins that nothing uses any more and the need for Bun go.

## What proves a part

- The test files that start `mvm` are green with the Rust program,
  and their number has not dropped.
- For test files that only call functions,
  the behavior they check is listed,
  and each has a Rust test or a test that starts the program.
- Each new Rust test is shown red without the code it checks.
- A real job ran at that place through the Rust program and left nothing behind.
- It is timed in turns with the TypeScript and is not slower.
  On 2026-12-31 `mvm --help` took 0.27 to 1.8 seconds on a busy computer,
  of which starting Node alone was 0.03 to 0.18.

## Refusals are clap's own

Status:
unapproved and non-final.
**Written by Claude** on 2026-12-31.

A wrong call that clap's declaration can see is refused by clap's own message on standard error,
with exit status 1 and nothing on standard output,
before Node starts.
Clap already names the option or word,
the value,
its allowed values or number range,
the usage and a suggestion,
all from the same declaration that prints the help pages.
An earlier branch that copied today's TypeScript parser sentences took about 920 lines
that imitated Optique's wording and needed keeping in step with every option;
it was dropped because that wording was the wrong requirement.

What stays ours is short:
a missing,
retired or unknown backend word keeps today's sentence,
because clap cannot know backend names;
`scan-a-branch` keeps its own parser;
the hidden worker words are handed over;
and a call today's program accepts is never refused.
The declaration gained clap's number ranges for `--vcpus`,
`--memory` and `--quota-wait-seconds`,
an argument group requiring exactly one of a name and `--all` for `destroy` and `rm`,
and one reading of `--verbose`,
`--backend` and `--host` before `--` for help and refusals alike.

## What it is built from

Every outside library the program needs stands in `rust-catalog.toml` already:
`clap` for the command line,
`tokio`,
`hyper` with `rustls` for web requests,
`hmac` and `sha2` for signing Amazon requests,
`tungstenite` for the tunnel to Google's machines,
`quick-xml`,
`rusqlite`,
`serde_json`,
`tar` and `flate2`.
What could be useful on its own becomes a package of its own.

`mvm` goes on starting the same outside programs,
such as `ssh`,
`beam`,
`podman` and `virsh`.

## How a change reaches its users

A change to `mvm` works as soon as it is on `main` today,
because every checkout runs the source beside it.
A built program can keep that:
it does not need a release for each change,
as the owner pointed out on 2026-12-31.

The repository has this already.
The `install` task of `package/browser-selector/desktop-app` builds the program from the checkout
and puts it in place,
and it carried a repair from `main` to the owner's computer on 2026-12-31 without a release.

Which way `mvm` takes is settled with the second step of the order,
when there is a program to build and its build time can be measured:

- a task builds and installs it from the checkout,
  as the Browser Selector does
- the command builds itself when the source beside it changed,
  so each checkout still runs its own source
- GitHub builds each change on `main`,
  and the command fetches the build that fits the source beside it

Releases stay for people who have no checkout.

### Answer on 2026-12-31, unapproved and non-final

**Written by Claude** on 2026-12-31 from the first part of step 2,
the crate `package/mvm/cli-rust` with its binary `mvm` and its speed test.

Measured on a rented Beam machine with 8 vCPUs and 16 GiB of memory,
in a fresh run-commit template of that crate:

- a build from nothing compiled all dev dependencies and the crate in 1.31 s,
  and its Pants test task took 1.7 s in total;
- a build after a one-line change in `src/main.rs` compiled the crate in 0.48 s
  (its Pants test task took 8.7 s,
  of which 8.1 s was the tests);
- the hand-over added no measurable time:
  `mvm --help` against `node package/mvm/cli/src/cli.ts --help` over 20 pairs
  had median pair ratio 1.003,
  range 0.866 to 1.619,
  and the near-fastest ratio was 1.000 with control spread 1.027.

The same build times on this computer were not measured:
this round's brief forbids compiling Rust on this computer,
only on a rented machine.

Ranking:
**the command builds itself when the source beside it changed >
a task builds and installs it from the checkout >
GitHub builds each change and the command fetches it**.

The command building itself comes first because the measured incremental build is half a second,
so every checkout can keep running the source beside it without a release or a network fetch,
which is the property `mvm` has today.
A task that builds and installs from the checkout comes second:
it is predictable and already used by the Browser Selector,
but someone must run it after every change,
and one installed copy cannot make each worktree run its own source.
GitHub building each change and the command fetching that build comes last:
it adds a fetch that must match the source's digest,
fails offline,
and covers only commits on `main`,
while the build itself is already short.

Open:
the build from nothing was measured with this crate's small dependency set,
not with the dependencies `mvm` will gain later,
and this computer's build time stays unknown until Rust may be compiled there.

## Small things to do right on the way

Seen on 2026-12-31 while the commands of the README were tried:

- The first `mvm --backend auto sizes` of a day took 49 seconds,
  because it fetches price lists that are more than a day old before it answers.
  Later ones took 9.1 and 4.2 seconds,
  and each place alone 0.4 to 7.9.
  An old list can answer at once and be renewed beside it.
- `run-commit` prints a line `Running as unit: …` of `systemd-run` for each step,
  and the line that names the machine that took the job twice.

## Not known yet

- How long it takes.
  No rate is measured;
  the first parts will give one.
