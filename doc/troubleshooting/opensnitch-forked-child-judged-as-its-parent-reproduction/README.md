# A forked child judged as the program that forked it

Unapproved and non-final.
The owner of the repository this came from declares completion.

This folder is a reproduction of one fault in OpenSnitch,
and of the patch that mends it.
It is also,
file for file,
what the public repository `opensnitch-forked-child-judged-as-its-parent-reproduction` holds:
the workflow under `.github/workflows/`,
the scripts under `scripts/`,
the two C sources under `sources/`,
the patch under `patches/`,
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

## Which release, and which file

The release under test is `v1.8.0`,
tagged at commit `b404c4c6316760fa7bc415509d3f8d747f7dc9cc`.
The file is `ebpf_prog/opensnitch-procs.c`,
whose copy in that release has the SHA-256 `566e1553d5d3f253f4d4c9d77bfccbf16e03f35525fc6b063bd22acf8c00c7f7`,
which the workflow checks before it builds anything.
The only change this folder makes to that file is the patch listed below.
The file's own header,
at that tag,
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
The patch changes that file and is offered under that file's own licence,
the GPL version 3.

## What a run shows, and how to read it

One workflow,
two jobs,
each on a runner fresh from its image:

- `stock` builds the release's own kernel program,
  and is meant to fail;
- `patched` builds the same source with `patches/on-v1.8.0.patch`,
  and is meant to pass.

Both jobs run the same steps.
Every step before the asserting one is the setup,
and each must pass in both jobs:

1.  check out this repository;
2.  check out OpenSnitch at `v1.8.0`;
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

## What the patch changes

Two changes to `ebpf_prog/opensnitch-procs.c`,
67 diff lines in 5 hunks,
20 of them added and 5 removed:

- the table becomes `BPF_MAP_TYPE_LRU_HASH`,
  so an insert is never refused,
  and a full table evicts its least recently used entry instead;
- the key becomes the process id alone,
  through a helper `exec_key()` that returns `bpf_get_current_pid_tgid() >> 32`,
  used at the four places that read or write the table.
  So the insert and the exit tracepoint agree,
  and a program that execs from a thread no longer leaves an entry behind.

It is a prototype.
It has been built and measured on rented machines of their own,
and it has not been reviewed upstream or filed anywhere.
What it gives up is written beside the analysis it came from:
an entry can be evicted while its program is alive,
and a program that execs from a thread is attributed by reading `/proc` when it connects.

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
It needs a shallow clone of OpenSnitch at `v1.8.0` in place of `/path/to/opensnitch-v1.8.0`:

```sh
git clone --depth 1 --branch v1.8.0 https://github.com/evilsocket/opensnitch
```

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

`patches/on-v1.8.0.patch` changes an upstream file
which is under the GNU General Public License version 3,
and the patch is offered under that file's own licence,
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

What was run on GitHub,
and what was not:

- seventeen runs of this workflow on the `ubuntu-26.04` runner,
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
- no run on any release other than `v1.8.0`.

The runs of this workflow that reproduce the fault,
each with the `stock` job failing on the asserting step with status 1 and the `patched` job passing:
[the fifth][run-5],
[the sixth][run-6],
[the seventh][run-7],
[the eleventh][run-11],
[the fourteenth][run-14],
[the fifteenth][run-15],
[the sixteenth][run-16],
and [the seventeenth][run-17].
[The third][run-3] is red on that step as well and reproduces nothing:
its step stopped with status 2 before it made a try.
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
patches/on-v1.8.0.patch                     the two changes, for v1.8.0
run-log-lines-the-counts-rest-on.txt        the log lines every count here rests on
LICENSES/LGPL-3.0-or-later.txt              this folder's code
LICENSES/CC-BY-SA-4.0.txt                   this text
LICENSES/GPL-3.0.txt                        the upstream file the patch changes
```
