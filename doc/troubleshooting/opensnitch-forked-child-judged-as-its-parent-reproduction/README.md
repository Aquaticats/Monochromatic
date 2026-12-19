# A forked child judged as the program that forked it

Unapproved and non-final.
The owner declares completion.

This folder is a reproduction of one fault in OpenSnitch,
and of the patch that mends it.
It is also,
file for file,
what the public repository `opensnitch-forked-child-judged-as-its-parent-reproduction` holds:
the workflow under `.github/workflows/`,
the scripts under `scripts/`,
the two C sources under `sources/`,
the patches under `patches/`,
this text with the file of log lines beside it,
and the licence texts under `LICENSES/`.

## What the fault is

OpenSnitch's daemon asks its kernel program which program made a connection.
That program keeps a table of running programs,
keyed by `bpf_get_current_pid_tgid()`,
which is the thread group's id in the high half
and the running thread's id in the low half.
A program that calls `execve` from a thread that is not its leader is stored under `(group, thread)`,
and the tracepoint that deletes an entry when a process ends looks for `(group, group)`.
So that entry is never deleted,
and the table fills with the entries of programs that have ended.
When the table is full,
the kernel program sends the exec event at once,
before the kernel has replaced the child's memory image with the program it became.
The daemon then reads `/proc/<pid>/exe` and finds the image the child still had:
the program that forked it.
So a child's connection is judged as its parent,
and a rule written for the parent answers for the child.

## Which lines, and which file

The file under test is upstream's `ebpf_prog/opensnitch-procs.c`,
and this folder tests it on the three lines upstream's own build workflow builds:
the two newest release tags and the newest commit on `master`.
Each line has a copy of the file,
its own SHA-256,
and a patch that applies to it.
`v1.8.0`,
the newest release,
is tagged at commit `b404c4c6316760fa7bc415509d3f8d747f7dc9cc`,
and `v1.7.2`,
the release before it,
is tagged at commit `8c3fa40cf476d1a68df04d49bb98509437a47b4f`.
The two tags carry one copy of the file,
byte for byte,
so both have the SHA-256 `566e1553d5d3f253f4d4c9d77bfccbf16e03f35525fc6b063bd22acf8c00c7f7`,
and `patches/on-v1.8.0.patch` applies to either:
one patch serves both,
and a run of either line checks the file against that one checksum before it builds anything.
No separate `v1.7.2` patch exists or is needed:
its file is byte-identical to `v1.8.0`'s,
so both lines carry the same mended patch file.
`master`'s copy,
at the newest commit on its default branch,
`a1353848ba1b660320e90cefea782c3fba272c00`,
differs from the release's:
its SHA-256 is `cf21d9e68df84dbbcf7058e5ce863c8ea98f4d81e1f763ec91a9455c7613916f`,
and the patch that applies there is `patches/on-a1353848ba1b660320e90cefea782c3fba272c00.patch`,
the patch the analysis of this fault keeps beside its prototype.
The release's patch does not apply there,
because `master`'s copy differs in the architecture guards of the two `execve` handlers
and has moved lines some of the hunks sit on,
so `git apply --check` stops on them.

Both patch files are the mended patch the analysis reached on 2026-12-01.
The earlier two-change patch (the table type and the process-id key alone)
was withdrawn after a measurement showed that a non-leader thread's exit removed a live process's entry,
and that an `execve` from a thread could lose its event to the old leader's exit;
the mended patch removes and reports an entry only when the exiting task is its thread group's last.

A push of this repository tests `v1.8.0`.
The other two lines are tested by starting the workflow by hand;
"Starting a run for another line" says how,
and what each line's runs showed.

The only change this folder makes to that file is the patch of the line under test,
and the two patches make the same three changes.
The file's own header,
at `v1.8.0`,
is its first four lines:

```c
// ebpf_prog/opensnitch-procs.c, at v1.8.0, lines 1 to 4
#define KBUILD_MODNAME "opensnitch-procs"

#include "common.h"
#include <net/sock.h>
```

It carries no licence header of its own,
so the file is offered under the licence the upstream repository carries,
which is the GNU General Public License version 3.
The text of `LICENSE` at that tag,
copied here as `LICENSES/GPL-3.0.txt`,
begins with the lines `GNU GENERAL PUBLIC LICENSE` and `Version 3, 29 June 2007`,
and its preamble opens with "The GNU General Public License is a free,
copyleft license for software and other kinds of works."
The patches change that file and are offered under that file's own licence,
the GPL version 3.

## What a run shows, and how to read it

One workflow,
two jobs,
each on a runner fresh from its image,
and both of them for the line the run names:

- `stock` builds the line's own kernel program,
  and is meant to fail;
- `patched` builds the same source with that line's own patch,
  and is meant to pass.

Both jobs run the same steps.
Every step before the asserting one is the setup,
and each must pass in both jobs:

1.  check out this repository;
2.  check out OpenSnitch at the line under test;
3.  check the SHA-256 of the file under test;
4.  install the tools;
5.  build the daemon and the kernel programs,
    put them and the daemon's configuration in place,
    write the two rules,
    and start one listener and one daemon.

The step after those is "Assert that the child is judged as itself".
That is the step the `stock` job fails on,
and the only step it should fail on.
For each try it prints the table's count and type,
the child's own words,
and the daemon's own two lines.
The table's count and type read `the table holds 1024 entries (hash max_entries=1024)`.
The child's own words are `connect ok`
or `connect failed: errno 103 (Software caused connection abort)`.
The daemon's exec event for that try names the path it stored:
`[eBPF exec event] ... /tmp/probe/parent -> [/tmp/probe/child 18080]`.
Its verdict for that try names the rule:
`(10-reject-parent)` or `(20-allow-child)`.

In the `stock` job,
the try with the table full is judged as `/tmp/probe/parent`.
The reject rule on that program ends the socket,
and the step ends with status 1 and this line:
`the fault is here: with the table full, the daemon judged the child as the`.
In the `patched` job,
every try is judged as `/tmp/probe/child`,
the allow rule lets the connection through,
and the step ends with status 0 and this line:
`no fault: the child was judged as itself with the table full and with it empty`.

A run whose setup step is red is not a reproduction of anything.
It says the machine could not build the daemon or the kernel programs,
and that is what to read first,
before the asserting step.

## Starting a run for another line

A push of this repository runs `v1.8.0`.
`v1.7.2` and `master` are run by starting the workflow by hand:
on this repository's page on GitHub,
"Actions",
the workflow "Reproduce the program-table fault",
"Run workflow",
and in the box named `line` one of the three names:

- `v1.8.0`,
  which is also what a push runs;
- `v1.7.2`;
- `master-a1353848`.

That box offers those three names and nothing else.
What it holds is read in one place,
the job called "the line,
its checksum and its patch".
That job compares it with those three names,
and hands the two jobs that follow the checkout,
the SHA-256 and the patch the name stands for.
So no text typed when a run is started reaches a command or a checkout:
the name is matched against three words written in the workflow,
and a name that is none of them ends the run in that job,
before either arm checks anything out.
The workflow's own comments say the same beside its input.

One run tests one line.
So `v1.7.2` and `master` each take two runs to say what a push says in one,
with a `stock` job and a `patched` job of the same run.
A `stock` job that judged the child as itself shows nothing either way,
because the fault is a race and a run without a misjudged try refutes nothing;
how many tries each job makes is in "The tries the asserting step makes".
A run's two jobs take their arms at the same time on two runners of their own,
so each job's count stands on its own table and its own machine.

## The tries the asserting step makes

The setup step makes one try,
and the asserting step makes the try with a full table ten times and one try after it:

- `control-with-an-empty-table`,
  in the setup step,
  before anything fills the table.
  This one says the machine can show an allowed connection at all.
  A run whose control was refused stops with status 2 and counts nothing,
  because a setup that cannot let a connection through cannot show a fault.
- `full-table-1` to `full-table-10`,
  after `/usr/bin/sleep 3600` programs were started in batches of 25 until the table was full.
  The try is made ten times over the same full table because the fault is a race:
  on the hosted runner three of seven single tries showed it,
  and of seven runs of ten tries five showed it,
  on 15 of 70 tries.
  A green `stock` job is therefore no refutation.
  Both jobs make the same ten tries,
  and the step prints how many of them were judged as something else.
  How many that takes is asked of the machine after every batch:
  a rented machine filled the table with 1100 started at once,
  and on a hosted runner with four processors the same 1100 programs left it at 235 of its 1024 entries,
  and gave the patched table an entry for 207 of them.
  For the release's own table,
  full is as many entries as it has room for.
  The patched table evicts instead of refusing,
  so for it full is the daemon having logged an exec event for as many of the sleeping programs as the table has room for.
  A run that reaches six times the table's room in programs,
  or four minutes,
  without a full table stops with status 2 and counts nothing:
  a try made with room left in the table shows nothing either way.
  It then prints what the machine did with the programs.
- `empty-table-again`,
  the same try after those programs have ended.

Each try runs the program built from `sources/parent.c`,
which forks one child and has it exec the program built from `sources/child.c` with a 5.8 MB environment,
after dropping the child's file from the page cache.
That is what makes the `execve` wide enough for the daemon to read the old image.

## What the patches change

Three changes to `ebpf_prog/opensnitch-procs.c`,
6 hunks in each of the two patches,
and 70 lines added and 5 removed in each:

- the table becomes `BPF_MAP_TYPE_LRU_HASH`,
  so an insert is never refused,
  and a full table evicts its least recently used entry instead;
- the key becomes the process id alone,
  through a helper `exec_key()` that returns `bpf_get_current_pid_tgid() >> 32`,
  used at the four places that read or write the table.
  So the insert and the exit tracepoint agree,
  and a program that execs from a thread no longer leaves an entry behind;
- the exit handler checks `ends_thread_group(ctx)` before it looks up,
  reports or deletes an entry,
  so an entry leaves and an exit event is sent only when the exiting task is its thread group's last.
  Above `6.16.0` the check reads the `group_dead` field the tracepoint carries in a struct declared in the file;
  before `6.16` it reads `current`'s `signal->live` through two `bpf_probe_read` calls.
  The file includes `<linux/version.h>` for that compile-time choice.

The two patches make the same three changes to two copies of the file,
and they are not the same text:
`patches/on-v1.8.0.patch` has the `index` line and the hunks that apply to the release's copy,
whose lines two of the four call sites sit on are the release's,
and `patches/on-a1353848ba1b660320e90cefea782c3fba272c00.patch` is the one the
analysis of this fault keeps beside its prototype,
with its own `index` line and the hunks that apply at `master`.
Each patch is offered for the commits whose copy of the file it was applied to
and measured on,
and "Which lines,
and which file" gives those.

The release's patch was applied to `v1.8.0` and `v1.7.2` in the record's build matrix,
and the master patch to `master` at `a1353848`;
the matrix built the stock,
the earlier patch and the mended patch side by side in 72 cells
(three refs,
eight processor cells),
and no cell failed for the mended file and not for the stock file.
`loongarch64` failed in the kernel tree's own header for all three variants;
the `i386` cells built against a 32-bit tree.
The tracepoint form was compiled in every building cell with a stand-in `6.16.0` version header,
while the task-side form is what the `6.0` cells compiled.
Every machine that loaded the patch ran a kernel from `6.16` on,
so only the tracepoint form was loaded,
and the task-side form was compiled and never run.
On rented machines at `v1.8.0` and at `master`,
four shapes (thread exit,
leader exit,
single process,
`execve` from a thread) kept a live process's entry
and sent the event of a thread's `execve`;
the public reproduction's own steps at `v1.8.0` misjudged the child on 10 of 10 tries with the stock file
and on 0 of 10 with the mended file (table 848 entries).
It is a prototype.
It has been built and measured on rented machines of their own,
and it has not been reviewed upstream or filed anywhere.
What it gives up is written beside the analysis it came from:
an entry can be evicted while its program is alive;
a program whose entry was evicted is attributed by reading `/proc` when it connects;
and the condition adds a compile-time version test,
one struct declaration and two forms a reader has to keep in step.

## Running it by hand on a machine of your own

The workflow is the way to run it.
The same steps run by hand,
on any Ubuntu machine whose root you may change,
in this order:

```sh
# scripts/build.sh, then scripts/assert.sh
sudo bash scripts/build.sh "$PWD/upstream" stock
sudo bash scripts/assert.sh
```

`scripts/reproduce-on-a-clean-machine.sh` is those two in one command,
for a person who wants one arm:

```sh
# one arm, end to end, on a machine fresh from its image
sudo bash scripts/reproduce-on-a-clean-machine.sh /path/to/opensnitch-v1.8.0 stock
sudo bash scripts/reproduce-on-a-clean-machine.sh /path/to/opensnitch-v1.8.0 \
  patched "$PWD/patches/on-v1.8.0.patch"
```

It exits 0 when the child was judged as itself on every try,
1 when the fault appeared on any try,
and 2 when the arm could not be built or started.
It needs a shallow clone of OpenSnitch at the line under test,
in place of `/path/to/opensnitch-v1.8.0`,
and each line is run with the patch that applies to it:

```sh
# v1.8.0, and the same file serves v1.7.2
git clone --depth 1 --branch v1.8.0 https://github.com/evilsocket/opensnitch
git clone --depth 1 --branch v1.7.2 https://github.com/evilsocket/opensnitch

# master at the commit this folder's master patch applies to
git clone https://github.com/evilsocket/opensnitch
git -C opensnitch checkout a1353848ba1b660320e90cefea782c3fba272c00
```

```sh
# v1.7.2's patched arm takes the release's patch; master's takes its own
sudo bash scripts/reproduce-on-a-clean-machine.sh /path/to/opensnitch-v1.7.2 \
  patched "$PWD/patches/on-v1.8.0.patch"
sudo bash scripts/reproduce-on-a-clean-machine.sh /path/to/opensnitch-a1353848 \
  patched "$PWD/patches/on-a1353848ba1b660320e90cefea782c3fba272c00.patch"
```

A stock arm needs no patch:
`sudo bash scripts/reproduce-on-a-clean-machine.sh /path/to/opensnitch-v1.7.2 stock`.
The checksum the workflow checks is the one in "Which lines,
and which file";
`scripts/kernel-program.sh` prints the SHA-256 of the file it built,
so a run says which line it measured.

## What it does to the machine it runs on

It needs root,
and it changes four places on the machine:

- `/tmp/probe` holds the two probe programs,
  the two rules,
  the daemon's configuration for the arm,
  the daemon's log and the listener's own output;
- `/usr/lib/opensnitchd/ebpf/` receives the three kernel programs it builds,
  which is where the daemon loads them from;
- `/usr/local/bin/opensnitchd` receives the daemon it builds;
- `/etc/opensnitchd/` receives the release's own `default-config.json`
  and `network_aliases.json`,
  which the setup copies there if they are absent.

It starts one daemon with `-debug` and no user interface,
so the daemon's own `DefaultAction` of `allow` decides whatever the two rules do not match.
It starts one Python listener on `127.0.0.1:18080`.
The daemon loads kernel programs and writes a firewall table of its own,
named `opensnitch` (`nft list table inet opensnitch`).
The sleeping programs that fill the table,
up to six times its room,
run for the length of one try.
Run it on a machine of its own,
never on one whose firewall you rely on.

Afterwards,
`reproduce-on-a-clean-machine.sh` stops the daemon and the listener it started.
The installed files stay until the machine is destroyed or they are removed.
The two rules reach no other program:
they name two paths under `/tmp/probe` and nothing else.

## Licences

This folder's own files are offered under two licences:

- the code,
  which is `scripts/` and `sources/`,
  under the GNU Lesser General Public License version 3 or later,
  the text of `LICENSES/LGPL-3.0-or-later.txt`;
- this text and the log lines in `run-log-lines-the-counts-rest-on.txt`,
  under the Creative Commons Attribution-ShareAlike 4.0 International licence,
  the text of `LICENSES/CC-BY-SA-4.0.txt`.

Both patches under `patches/` change an upstream file
which is under the GNU General Public License version 3,
and each is offered under that file's own licence,
the text of `LICENSES/GPL-3.0.txt`.
The workflow is offered under the same two licences as the rest of the folder's own files.

## Where the analysis stands

The fault,
its cause and the patch are recorded,
with every count and the machine each was taken on,
in an analysis of the fault kept elsewhere.
This folder is the check that anyone can repeat,
and every log line its counts rest on is collected,
run by run,
in `run-log-lines-the-counts-rest-on.txt`.

The runs counted below,
and the log lines in that file,
were made with the earlier two-change patch this folder carried before 2026-12-19;
the mended patches now in `patches/` were measured separately,
on rented machines of their own,
as "What the patches change" says.
The first push of the mended patches ran `v1.8.0` in run 50544995474 on 2026-12-19:
its `stock` job misjudged the child on 10 of 10 full-table tries with the table at 1024 entries and failed on the asserting step,
and its `patched` job misjudged it on 0 of 10 and passed.

What was run,
and on what:

- the release `v1.8.0` was built and measured on 2026-11-30,
  on one rented OVHcloud machine running Ubuntu 26.04 with the kernel `7.0.0-28-generic`,
  stock and patched.
  The fault appeared with the release's own kernel program and not with the patch.
- the steps this folder's workflow runs were run on 2026-11-30,
  on two rented OVHcloud machines,
  each created fresh from the Ubuntu 26.04 image,
  once for `stock` and once for `patched`.
  The `stock` arm failed on the asserting step and the `patched` arm passed,
  and both arms' whole output is kept with that analysis.
- the two other lines were run on 2026-12-01,
  on four rented OVHcloud machines of the size `b3-8-flex`
  (2 virtual CPUs,
  8000 MiB of memory,
  50 GB of disk),
  one machine for each arm,
  each created fresh from the Ubuntu 26.04 image with the kernel `7.0.0-28-generic`,
  through the same scripts this workflow calls and in the same order:
  the check out,
  the SHA-256,
  the patch's own `git apply --check`,
  the tools,
  `scripts/build.sh`,
  then `scripts/assert.sh`.
  Every arm's table held 1024 entries at its full-table tries.

  - `v1.7.2`,
    stock:
    `the table after 1025 sleeping programs were started: 1024 entries (hash max_entries=1024)`,
    the control try before them allowed,
    and `with the table full, 10 of 10 tries judged the child as something else`.
    Every one of the ten printed a daemon line naming the parent's image with the
    child's arguments (`/tmp/probe/parent -> [/tmp/probe/child 18080]`) and the verdict `(10-reject-parent)`.
    The try after the sleeping programs ended was judged as the child.
    The asserting step ended with status 1.
  - `v1.7.2`,
    patched with `patches/on-v1.8.0.patch`:
    the patch's `git apply --check` passed,
    the table read `lru_hash max_entries=1024`,
    and `with the table full, 0 of 10 tries judged the child as something else`;
    the asserting step ended with status 0.
  - `master` at `a1353848ba1b660320e90cefea782c3fba272c00`,
    stock:
    `1024 entries (hash max_entries=1024)`,
    and `with the table full, 10 of 10 tries judged the child as something else`,
    each with the same two daemon lines as the release's arm;
    the asserting step ended with status 1.
  - `master` at the same commit,
    patched with `patches/on-a1353848ba1b660320e90cefea782c3fba272c00.patch`:
    the patch's `git apply --check` passed,
    the table read `lru_hash max_entries=1024`,
    and `with the table full, 0 of 10 tries judged the child as something else`;
    the asserting step ended with status 0.

  So on these machines the fault appeared on 20 of the 20 tries the two `stock`
  arms made and on none of the 20 the two `patched` arms made,
  and each line showed it with its own kernel program and stopped showing it with its own patch.
  That is one `stock` arm and one `patched` arm per line,
  each on a machine of its own,
  and the fault is a race:
  read it as these machines showing the fault on every try they made,
  not as a rate another machine will meet.

What the machines needed that the workflow does not:

- the tools were installed with `apt-get -o Acquire::ForceIPv4=true`.
  The workflow's own `sudo apt-get update` stalled on the first machine:
  six minutes with no byte in `/var/lib/apt/lists/partial`,
  and `ss` showed apt's two `http` children connected over the version-6 route.
  The same command with `Acquire::ForceIPv4=true` finished in seconds,
  so the version-6 route of these machines is what was amiss and not the step's words;
  a hosted runner was not measured here.
- for the daemon of `master` (`opensnitchd -version` 1.9.0),
  a start of an arm was seen to put its table in place and no rule that queues a connection for a verdict,
  and the arm's bounded wait found none.
  `scripts/build.sh` now waits 15 s for such a rule and starts the daemon once more when there is none,
  and with that second start the arm ran.
  It was seen on this line twice on one machine and never on `v1.7.2` or `v1.8.0`;
  the cause was not read out of the daemon's source,
  and a hosted runner may not meet it at all.
  That reading was taken with the piped form of the question,
  which this text's passage on what was run on GitHub shows to misread a rule that is there,
  so it does not show that the daemon had made no such rule.
  The second start stays,
  and no hosted job has needed it since the step takes a table's listing whole.
  That second start now waits for the daemon it stopped to end.
  What that wait is for is measured in this text's passage on what was run on GitHub:
  a daemon keeps its queue for up to five seconds after it has been asked to stop.

What was run on GitHub,
and what was not:

- seventeen runs of this workflow on `v1.8.0`,
  on the `ubuntu-26.04` runner,
  which has four processors and whose kernel printed `7.0.0-1020-azure`.
  The first three count nothing.
  [The first][run-1] went red in both jobs on the setup step:
  its check looked for a line of the daemon's log and did not find it,
  and that check has since been replaced by a question to the kernel.
  [The second][run-2] passed every step in both jobs,
  and shows nothing either way:
  when its `stock` job made the try that needs a full table,
  the table held 275 of its 1024 entries,
  and the asserting step of that commit did not check for that.
  [The third][run-3] is red on the asserting step as well,
  and its `stock` job counted nothing:
  all 1100 sleeping programs were running,
  and the table held 235 of its 1024 entries,
  so the step stopped as a failed setup.
  It ended with status 2,
  where a run that shows the fault ends on that step with status 1,
  and that is how a reader tells the two apart;
  its `patched` job passed.
  The step has since started the programs in batches until the table is full.
- the next seven ran the same scripts,
  with a full table and one try each,
  and three of the seven are reproductions:
  [the fifth][run-5],
  [the sixth][run-6],
  and [the seventh][run-7].
  In each of the three the `stock` job failed first on the asserting step,
  with every step before it green.
  On the try with the table full the daemon logged an exec event that names the parent's image with the child's arguments,
  judged the connection as the parent's,
  and the reject rule ended it;
  the same try after the sleeping programs had ended was judged as the child's.
  The `patched` job of every one of the seven passed both tries.
  In the other four,
  [the fourth][run-4],
  [the eighth][run-8],
  [the ninth][run-9],
  and [the tenth][run-10],
  the `stock` job judged the child as itself with the table full,
  and the asserting step printed no exec event of the daemon's with the parent's image and the child's arguments.
  So on that runner the fault shows on some tries and not on others,
  which is what a race does,
  and the asserting step now makes the try with a full table ten times in each job.
- [the eleventh][run-11] is the first with those ten tries.
  Its `stock` job judged the child as something else on three of the ten,
  each with an exec event that names the parent's image with the child's arguments,
  and failed on the asserting step with every step before it green.
  Its `patched` job judged the child as itself on all ten.
- [the twelfth][run-12] made the same ten tries and showed no fault in either job.
  So a run of ten tries can miss too,
  and the tries of one run are not independent:
  the eleventh run's three misjudged tries were the fifth,
  the sixth and the seventh.
  Its ten tries were not all made with a full table:
  the count the step printed before each try read 1022 of the 1024 places four times,
  and 1023 the other six,
  so each of those tries began with a place free in the table.
- four more runs made the same ten tries after a wait of two minutes,
  which the step held for one commit to see whether a daemon still busy with the sleeping programs explains the misses.
  Their `stock` jobs misjudged none ([the thirteenth][run-13]),
  six ([the fourteenth][run-14]),
  four ([the fifteenth][run-15]),
  and one ([the sixteenth][run-16]) of the ten tries,
  and their `patched` jobs none of forty.
  Against the two runs before them,
  three and none of ten,
  that is no clear change,
  so the wait was taken out again.
  Five of the thirteenth run's ten tries were made with 1023 of the 1024 places taken,
  and five with 1024.
- [the seventeenth][run-17] is the first run of the step without that wait.
  Its `stock` job judged the child as something else on one of the ten,
  and failed on the asserting step with every step before it green,
  and its `patched` job judged the child as itself on all ten.
  All ten of its tries were made with 1024 of the 1024 places taken.
- counted over the seven runs of ten tries,
  the `stock` job showed the fault in five runs and on 15 of 70 tries,
  and the `patched` job on none of 70.
  Fifteen of those 70 tries were made with a place free in the table,
  the twelfth run's ten and five of the thirteenth run's,
  and every one of the 15 misjudged tries was among the 55 made with all 1024 places taken.
- five more runs were started by hand on 2026-12-01,
  after the workflow began to take the line it tests,
  each with ten tries in every job that reached the asserting step:
  [the eighteenth][run-18] on `v1.7.2`,
  [the nineteenth][run-19] on `master` at `a1353848`,
  and [the twentieth][run-20],
  [the twenty-first][run-21] and [the twenty-second][run-22] on `v1.8.0`.
  The eighteenth is a reproduction on `v1.7.2`:
  its `stock` job judged the child as something else on two of the ten tries,
  all ten made with 1024 of the 1024 places taken,
  and failed on the asserting step with status 1;
  its `patched` job judged the child as itself on all ten.
  The nineteenth shows nothing either way on `master`:
  both of its jobs judged the child as itself on all ten tries,
  and a `stock` job without a misjudged try refutes nothing.
  The three on `v1.8.0` did not all reach the asserting step.
  In each of them one job stopped in the setup step with status 2,
  the `patched` job of the twentieth and the `stock` job of the other two,
  on the line "the daemon made no firewall rule that queues a connection for a verdict",
  printed after the daemon had been started a second time.
  The other job of each run reached the asserting step and judged the child as itself on all ten tries:
  the `stock` job of the twentieth,
  and the `patched` job of the twenty-first and of the twenty-second.
  So three of the six `v1.8.0` jobs run since the setup step began to wait for such a rule stopped there,
  and what the step printed did not say what the machine held.
  None of the jobs of the second to the seventeenth run was in that state:
  every one of them that made a try printed the daemon's own verdict for it,
  and neither `v1.7.2` nor `master` stopped there in the one run each has.
  Two things were measured on rented machines on 2026-12-01.
  A start of this line's daemon on a machine that has nothing of it has the rule
  that queues in place within a quarter of a second:
  that was watched on ten starts.
  Forty starts were made in all:
  twenty of this step's two earlier forms,
  ten of the daemon started the way this step starts it,
  and ten of this step as it now stands,
  and none of the forty ended without the rule.
  So on these machines the wait does not miss a start that queues,
  and the state is not one a plain start reaches here.
  A daemon asked to stop holds its queue while it deletes its rules,
  and the ten stops measured ended between none and six seconds after the signal.
  The start the step made two seconds after stopping one therefore began while the first daemon was still there.
  That second daemon died with `Error creating queue #0: Error binding to queue: operation not permitted`,
  after it had added its three queue rules,
  and those rules stayed in the kernel with no daemon behind them for the 24 s they were watched.
  A rule that queues with no daemon behind it answers nothing,
  which is the one thing this step exists to prevent.
  So the step now waits for the daemon it stopped to end and for its table to go,
  before it starts another,
  and it reads a rule that queues as ready only while the daemon that made it is still running.
  Before it stops it also prints the whole ruleset as `nft` prints it,
  the tables the machine holds,
  and the daemon's own lines about its firewall.
  Those lines were not in the file the step printed:
  the release's own `default-config.json` sets `Server.LogFile` to `/var/log/opensnitchd.log`,
  and the daemon moves to that file while it reads the configuration,
  so `-log-file` held the first five lines of a start and nothing about the firewall.
  No rented machine met the state in the forty starts above.
  The cause was found on hosted runners on 2026-12-01,
  and it is in this step and not in the daemon.
  The step asked by piping a table's listing into a search that stops at its first match,
  in a script that runs under `pipefail`:
  a lister that has not written its last line when the search ends is ended by a broken pipe,
  the pipeline then answers for the lister,
  and a rule that is there reads as absent.
  [The twenty-third][run-23] run was the first hosted one whose step printed the ruleset.
  Its `stock` job stopped in the setup on `v1.8.0` after both starts,
  and the ruleset it printed 16 ms and 12 ms after saying that no rule queued held the table `inet opensnitch` with all three of its queue rules.
  The `patched` job of [the twenty-fifth][run-25],
  on `master`,
  printed the same 17 ms after its first start and went on after its second.
  The step was then changed to take the listing whole,
  to say at which try and how long after the daemon's start it saw a rule,
  and to ask the piped form twenty times beside it,
  printing what the lister and the search each answered.
  The five runs of that step,
  [the twenty-sixth][run-26] to [the thirtieth][run-30],
  say which it was.
  In all ten of their jobs the step saw a rule that queues at its second try,
  between 0.28 s and 0.47 s after the daemon was started,
  and no job stopped in the setup.
  In the eight jobs on `v1.8.0` and `master` the piped form,
  asked of the table `inet opensnitch`,
  said that no rule queued on 88 of 160 askings,
  between 5 and 20 of the 20 in a job,
  and every one of the 88 came with the lister ended by the signal (status 141) and the search having found the rule (status 0).
  In the two jobs on `v1.7.2` it was asked of that line's tables `inet filter` and `inet mangle`,
  and said that a rule queued on all 80 askings.
  So the `stock` job of the twenty-third run stopped on a misread of rules that its own ruleset shows were there.
  The three jobs of the twentieth to the twenty-second run stopped at the same question asked the same way;
  their rulesets were not printed,
  so for those three it is the reading that fits and not one their logs show.
  A stop in the setup said nothing about the daemon or about the fault.
  Why the forty starts on rented machines never met it is not measured:
  how often the piped form loses depends on when the search ends against the lister's writes,
  and that was timed on neither kind of machine.
  The step keeps asking the piped form beside the other,
  so every run shows how often that form would have misread.
  The folder's other scripts were read for the same shape on 2026-12-01.
  No other pipeline of theirs that a verdict or a wait rests on ends in a reader that can stop before its writer:
  a try's verdict is the probe's own exit status and a search of the file its output went to,
  and every count of the daemon's lines is taken by a search that reads its whole input.
  One print in a failure path of `scripts/build.sh` cut a search's output to its first sixty lines in that shape.
  When the search wrote more than a pipe holds,
  that print added the words for no such line under sixty lines that were there:
  a stand-in that writes 30000 matching lines shows it,
  and shows that the print as it now stands,
  which takes the lines whole first,
  does not.
  The workflow prints the first line of the compiler's version through a cut of the same shape,
  in a step whose shell does not run under `pipefail`,
  where it changes no status.
- eight more runs were made on 2026-12-01 on the step in its last two forms,
  each with ten tries in every job that reached the asserting step.
  On the step that prints the ruleset:
  [the twenty-third][run-23] on `v1.8.0`,
  [the twenty-fourth][run-24] on `v1.7.2`
  and [the twenty-fifth][run-25] on `master` at `a1353848`.
  On the step that takes the listing whole:
  [the twenty-sixth][run-26],
  [the twenty-seventh][run-27] and [the twenty-eighth][run-28] on `v1.8.0`,
  [the twenty-ninth][run-29] on `master`
  and [the thirtieth][run-30] on `v1.7.2`.
  The `stock` job judged the child as something else on three of ten tries in the twenty-fourth,
  four in the twenty-fifth,
  five in the twenty-sixth,
  four in the twenty-eighth
  and two in the twenty-ninth,
  and failed on the asserting step each time.
  It judged the child as itself on all ten in the twenty-seventh and in the thirtieth,
  and made no try in the twenty-third.
  The `patched` job of all eight judged the child as itself on all ten.
  The twenty-fifth and the twenty-ninth are the first runs that reproduce the fault on `master`.
- counted over the thirteen runs from the eighteenth to the thirtieth,
  the `stock` job reached the asserting step in ten runs and showed the fault in six of them,
  on 20 of 100 tries:
  on `v1.7.2` in two of three runs and on 5 of 30 tries,
  on `master` in two of three and on 6 of 30,
  and on `v1.8.0` in two of four and on 9 of 40.
  The `patched` job reached that step in twelve runs and showed the fault on none of 120 tries.

The runs of this workflow that reproduce the fault,
each with the `stock` job failing on the asserting step with status 1 and the `patched` job passing:
[the fifth][run-5],
[the sixth][run-6],
[the seventh][run-7],
[the eleventh][run-11],
[the fourteenth][run-14],
[the fifteenth][run-15],
[the sixteenth][run-16],
[the seventeenth][run-17],
[the twenty-sixth][run-26] and [the twenty-eighth][run-28];
on `v1.7.2`,
[the eighteenth][run-18] and [the twenty-fourth][run-24];
and on `master` at `a1353848`,
[the twenty-fifth][run-25] and [the twenty-ninth][run-29].
[The third][run-3] is red on that step as well and reproduces nothing:
its step stopped with status 2 before it made a try.
[The twenty-third][run-23] is red in its setup step and reproduces nothing:
its `stock` job made no try.
The seventeenth ran the asserting step as it now stands.

[run-1]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46547603013
[run-2]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46548278051
[run-3]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46548969395
[run-4]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46549537232
[run-5]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46550331418
[run-6]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46551447089
[run-7]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46551647335
[run-8]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46551655403
[run-9]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46551662808
[run-10]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46551671025
[run-11]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46552786754
[run-12]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46553510759
[run-13]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46555460852
[run-14]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46555485841
[run-15]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46555493385
[run-16]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46555500640
[run-17]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46556623316
[run-18]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46697224773
[run-19]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46697230101
[run-20]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46697234886
[run-21]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46698849326
[run-22]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46698855859
[run-23]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46747373015
[run-24]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46747451058
[run-25]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46747476993
[run-26]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46750842731
[run-27]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46750920738
[run-28]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46750942200
[run-29]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46750976419
[run-30]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/46751011080

## Disclosure

> The scripts,
> the patch and this text were written by an AI coding agent working for this repository's owner;
> the workflow runs linked above are the check anyone can repeat.

## The rest of the folder

```text
.github/workflows/reproduce-the-fault.yml   the two jobs
scripts/build.sh                            setup: build, install, start
scripts/assert.sh                           the asserting step
scripts/reproduce-on-a-clean-machine.sh     both, one command for a person
scripts/kernel-program.sh                   one version of the kernel programs
scripts/build-kernel-programs.sh            builds them against the running kernel
scripts/listener.py                         the listener the child connects to
sources/parent.c                            forks the child, widens its execve
sources/child.c                             connects once, prints the outcome
patches/on-v1.8.0.patch                     the three changes (mended), for v1.7.2 and v1.8.0
patches/on-a1353848ba1b660320e90cefea782c3fba272c00.patch
                                            the three changes (mended), for master at that commit
run-log-lines-the-counts-rest-on.txt        the log lines every count here rests on
LICENSES/LGPL-3.0-or-later.txt              this folder's code
LICENSES/CC-BY-SA-4.0.txt                   this text
LICENSES/GPL-3.0.txt                        the upstream file the patch changes
```
