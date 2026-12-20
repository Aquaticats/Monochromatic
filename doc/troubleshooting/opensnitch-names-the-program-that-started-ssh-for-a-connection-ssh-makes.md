# OpenSnitch 1.9.0 asks about `scp` for a connection that `ssh` makes, and a prompt nobody answers is a deny

Note 2026-12-16T23:25:58-05:00:
`doc/troubleshooting/opensnitch-program-table-probe/scripts/reproduce-on-a-clean-machine.sh` left the tree on 2026-11-30 in `d96640bf11`.

## Status

The earlier two-change version of this record's patch was installed on the workstation since 2026-11-30T15:36:12-05:00:
section "Installed on the workstation:
2026-11-30T15:36:12-05:00".
The mended patch of this record replaced it on the workstation at 2026-12-19T16:58:51-05:00:
section "The mended patch installed on the workstation:
2026-12-19T16:58:51-05:00".

Incomplete and unapproved;
non-final.
The owner declares work complete.
Written 2026-11-30T13:02:23-05:00 by the coordinating Claude session.
Rewritten 2026-11-30T15:07:07-05:00 (the commit's own time) by one Pi round on a rented OVHcloud machine,
which is the round the owner asked for
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"The reject rule on Git,
a round on OpenSnitch,
and restarts of its daemon").
Rewritten again 2026-11-30T16:13:10-05:00 (the clock's) by a second Pi round,
which ran on a machine of its own every readiness item the first round's words left unrun:
the release `v1.8.0` built and measured stock and patched,
the draft's steps run as written and then corrected and run again,
the upstream's workflows read,
and the searches,
the prior art and the trust search taken again on the day
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"The checks owed before any upstream report").
That round also gave the probe a home beside this record.
Nothing was filed in either round,
and filing is still the owner's decision.
Brought up to what the public repository is and what its runs showed
by a third Pi round on 2026-11-30T20:41:45-05:00 (the clock's),
and given the counts of runs 12 to 17 at 2026-11-30T20:58:08-05:00.
That round read the runs of the workflow saved by the coordinating session,
and runs 12 to 17,
which ended later and were read from GitHub itself,
and it changed the places that spoke of the repository as a plan:
the readiness check's item 7,
the draft's "To Reproduce",
and what the draft's readiness rested on.
That round filed nothing,
touched the public repository nowhere,
and left filing where the record puts it,
with the poster.
Its draft and this record were then put through a gate read by a reader of the coordinating session's own vendor,
which is a second pass and not an independent review,
on 2026-12-01,
and this record's draft and the passages that read's list names were corrected
by a fourth Pi round on 2026-12-01T07:29:29-05:00 (the clock's),
which adds no measurement of the fault:
it redid the counts of the public runs,
read the issue form,
the two threads that read found,
and the line ranges of every source link,
and changed the draft's sections,
its links,
its steps and its claims to what those show.
What that round did not settle is named in the section of this record on what stands
for the draft.
A fifth Pi round brought it up to the thirteen runs of 2026-12-01,
the eighteenth to the thirtieth,
on 2026-12-01T17:19:53-05:00 (the clock's).
It changed the places that spoke of the lines the fault was shown on,
of the public repository,
and of a start of the daemon that was read as making no rule that queues:
the fault is now shown on `v1.7.2` and on `master` at `a1353848` and not on `v1.8.0` alone,
and the jobs that stopped in the workflow's setup step are shown
to have stopped on the setup's own check misreading rules that were there.
That round filed nothing,
touched the public repository nowhere,
and changed no file of the folder that is the reproduction.
A sixth Pi round carried the mended patch into this record on 2026-12-19:
the patch file,
the section on the patch this record keeps,
the measurements of the folders of 2026-12-01,
and the draft's "Expected behavior" and "Additional context".
Its staging copy of the public reproduction repository was gone,
so it changed no file of the reproduction folder;
the public repository then still held the patch as it stood;
it carries the mended patches since commit `6cacdc920e6e92b7a29708117e7ef614cc2d436f`.
That round built and installed no kernel program on the workstation,
and filed nothing upstream.
A seventh Pi round on 2026-12-19 prepared the public reproduction repository to carry the mended patches:
its clone's commit `6cacdc920e6e92b7a29708117e7ef614cc2d436f` replaces both patch files,
updates the README to say which patch each line carries and why,
and the coordinating session pushed it on 2026-12-19T21:53Z;
its first run with the mended patches is run 50544995474.
It copied the two mended patches and that README into the staging folder,
re-walked the readiness check below on 2026-12-19,
and put the daemon's requirement check into the draft's "Post error logs" section.
It built and installed no kernel program on the workstation,
changed no firewall rule,
and filed nothing upstream.
An eighth Pi round on 2026-12-19 corrected the record and draft against the second gate read:
it moved the draft's source claims to commit-pinned selection links,
recorded which workflow runs used the earlier two-change patch and which used the mended patches,
changed the draft's expected behavior,
what the change gives up and the matrix count,
and re-ran readiness items 2,
5 and 6 with the branch and fork check written down.
It prepared the public reproduction's README fix as commit `ea06b7894c2a3ad3f2482644507b7b8d697ce240`
in a clone with its push URL disabled,
copied the README back so the staging folder matches it file for file,
and left that commit unpushed for the coordinating session.
It built and installed no kernel program here,
changed no firewall rule,
and filed nothing upstream.
A ninth Pi round on 2026-12-19T18:06:26-05:00 prepared the filing the owner asked for:
it forked `evilsocket/opensnitch` into `Aquaticat/opensnitch`,
branched `fix/ebpf-exec-table-key-and-exit` from upstream `master` at `a1353848`,
applied the record's patch,
built it against Linux 6.0 and kernel 7.3.9 headers,
and committed it as `Aquaticat` with commit `53505518a66c08b0527774286e9411380c216cf2`;
it pushed the branch to the fork only,
re-ran the duplicate,
work-in-progress and trust searches on 2026-12-19,
and wrote the filing texts beside this record.
It opened no issue and no pull request,
and changed no firewall rule.

The first session measured the prompts,
traced which process connects,
installed two allow rules and proved them with real connections,
read the daemon's source at the installed build's commit,
measured the fill of its table of programs,
and compared the refused pushes with a reject verdict.
This round built the same commit on a machine of its own,
showed a forked child judged as the program that forked it,
found which programs leave an entry behind and why,
tried three candidate changes and one patch,
and wrote the steps an install on the workstation would take.

The earlier two-change patch was installed on the workstation on 2026-11-30,
and the mended patch replaced it there on 2026-12-19;
nothing was filed upstream by the earlier rounds.
The owner answered "File issue and pull request" on 2026-12-19,
and the ninth round prepared both texts beside this record
in the fork branch named in "Filing prepared on 2026-12-19";
nothing was opened on the upstream tracker.

Files beside this record:

- [the masked log lines](opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes-masked-log-lines.txt),
  the daemon's own debug lines quoted here,
  with every address replaced by `<address>`.
- [the patch](opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.patch),
  three changes to `ebpf_prog/opensnitch-procs.c` for `master` at `a1353848`:
  the table type,
  the process-id key,
  and removing and reporting an exit only at a program's last thread;
  the same mended change for `v1.8.0` and `v1.7.2` is in the mended folder's `patches/on-v1.8.0.patch`,
  built across upstream's build matrix and measured on rented machines.
- [the issue to file](opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.filing-issue.md),
  the upstream bug form's sections in order,
  with both mended runs and the AI-assistance disclosure.
- [the pull request to file](opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.filing-pull-request.md),
  the change,
  its measurements and limits,
  and the AI-assistance disclosure.
- [the probe](opensnitch-program-table-probe/README.md),
  the five programs,
  the arm runner,
  the table counter and the leak measurement that produced every count here,
  kept in the repository so a reader can make them again.
- [the reproduction](opensnitch-forked-child-judged-as-its-parent-reproduction/README.md),
  the workflow,
  the scripts,
  the two programs and the two mended patches for the three lines that a reader can run,
  and which is file for file what the public repository of that name holds
  at its prepared commit `ea06b7894c2a3ad3f2482644507b7b8d697ce240`,
  public since 2026-11-30T19:43:36-05:00.
- [the runs of it from a fresh machine image](opensnitch-forked-child-judged-as-its-parent-reproduction-runs-2026-11-30/README.md),
  the whole output of both arms,
  of the checks a reading of the workflow claimed,
  and of the earlier iterations that found a mend.

## Symptom

On 2026-11-30,
agent rounds that copy files to rented machines met failing copies for more than three hours,
and the owner met a prompt on the desktop for each one.
`mvm` runs `scp` for `push` and `pull` on its OVHcloud backend
(`package/mvm/cli/src/backend/ovh/config.ts`,
"The ovh backend needs an OpenSSH client (`ssh`,
`scp` and `ssh-keygen`)").

The firewall daemon's log (`/var/log/opensnitchd.log`,
times in UTC there) holds one line for each prompt that was answered with a deny:

```text
Added new rule: deny if process.path is '/usr/bin/scp'
```

Counts by program,
from that log and its two rotated files,
for the answers that fell on agent work:

- `/usr/bin/scp`:
  31,
  from 09:00 to 12:20 local time on 2026-11-30
  (7 in the hour from 09:00,
  1 from 10:00,
  14 from 11:00,
  9 from 12:00).
- `/usr/bin/virtqemud`:
  13,
  from 09:50 to 10:13 on 2026-11-30,
  while one round started guests on this machine.
- `/root/.rustup/toolchains/<toolchain>/bin/cargo`:
  16,
  from 08:02 to 08:10 on 2026-11-29.
- `/usr/bin/fish`:
  16,
  from 16:35 to 16:45 on 2026-11-27.

Read again on 2026-11-30 at 14:41 by this round:
the current log holds 60 `Added new rule` lines,
which is the count the first session also measured,
and the daemon's configuration file on the workstation reads `FlushConnsOnStart` false,
`Firewall` `nftables`,
`ProcMonitorMethod` `ebpf`,
`LogLevel` 2,
`EventsWorkers` 8 and `QueueEventsSize` 0,
the last four of which match the shipped `daemon/data/default-config.json`.

The log does not say whether an answer was a click or a timeout.
The GUI's settings on this machine (`~/.config/opensnitch/settings.conf`) read
`default_action=0` (deny) and `default_timeout=30`,
so a prompt nobody answers within thirty seconds is a deny for that one connection.
The daemon's own `DefaultAction` is `allow`,
which applies only while no GUI is connected.

The owner saved an allow rule for `/usr/bin/scp` by hand at 12:20 on 2026-11-30,
and wrote:
"A lot of things were blocked on opensnitch [...] You should have pre-allowed things in opensnitch,
even if your limits ran out midway."

## Root cause

Three things have to be true at once for a connection to be judged as a program
that is not the one making it.
This round saw all three,
and saw the first one carry a program's entry past its own end.

### Which process connects, and what the daemon names

`/usr/bin/ssh` holds an allow rule (`allow-ssh`),
and `/usr/bin/scp` held none.
The daemon still asked about `/usr/bin/scp`.
The process that connects was `scp` until its `execve`,
so the daemon named that process by the program it had been a moment before.

### What the daemon's source shows

Read at the installed build's commit,
`a1353848ba1b660320e90cefea782c3fba272c00`,
which was also the head of the upstream's main branch on 2026-11-30.
A path that stores the image a process had before its `execve` is this one.
Whether it is the only one is not settled:
the kernel program also sends the event of an `execve` that failed
(the `return` after `ctx->ret != 0` in `__handle_exit_execve` is commented out),
and the daemon reads `/proc/<pid>/exe` whenever one of its eight workers gets to an event,
with a queue of size 0 (`QueueEventsSize` is 0 here),
so the events of one process are not handled in order.
For the two chains seen on this machine a failed try is ruled out:
`strace --follow-forks --trace=execve` of `git ls-remote https://github.com/git/git.git HEAD` showed four processes and five `execve` calls,
none failing
(the launcher twice,
`/usr/bin/git`,
`/usr/lib/git-core/git`,
`/usr/lib/git-core/git-remote-https`),
and `scp` calls `execve("/usr/bin/ssh")` once.
`/usr/lib/git-core/git` is a symbolic link to `/usr/bin/git`,
so the helper is forked by a process whose image is `/usr/bin/git`.

### The table the kernel program keeps, and the four places it is read

The kernel program keeps a table of running programs
([the table][src-table],
read at `a1353848ba1b660320e90cefea782c3fba272c00`,
which the installed package was built from):

```c
// ebpf_prog/opensnitch-procs.c, lines 16 to 21
struct {
    __uint(type, BPF_MAP_TYPE_HASH);
    __type(key, u64);
    __type(value, struct data_t);
    __uint(max_entries, 1024);
} execMap SEC(".maps");
```

The table's own numbers,
read on the rented machine from the running daemon with `bpftool map show name execMap`:

```text
hash  name execMap  flags 0x0
	key 8B  value 9264B  max_entries 1024  memlock 9579616B
```

A `struct data_t` carries the whole path and twenty arguments
(`ebpf_prog/common.h`,
lines 70 to 83:
`char filename[MAX_PATH_LEN]` with `MAX_PATH_LEN` 4096,
`char args[MAX_ARGS][MAX_ARG_SIZE]` with 20 by 256,
and `char comm[TASK_COMM_LEN]`),
so one place costs 9264 bytes and the table 9.1 MiB before it holds anything.

At the start of an `execve` the program puts the caller into the table.
When the table refuses the insert it sends the event to the daemon at once,
before the new program's image is in place
([the insert][src-insert]):

```c
// ebpf_prog/opensnitch-procs.c, lines 136 to 138 and 159 to 160
    u64 pid_tgid = bpf_get_current_pid_tgid();
    // in case of failure adding the item to the map, send it directly
    if (bpf_map_update_elem(&execMap, &pid_tgid, data, BPF_ANY) != 0) {
        bpf_ringbuf_output(&events, data, sizeof(*data), 0);
    }
```

For a caller that is in the table the event leaves when the `execve` ends,
and the entry is deleted only at the process's end
([the end of the call][src-exit],
[the delete][src-delete]):

```c
// ebpf_prog/opensnitch-procs.c, lines 46 to 49
    u64 pid_tgid = bpf_get_current_pid_tgid();
    struct data_t *proc = (struct data_t *)bpf_map_lookup_elem(&execMap, &pid_tgid);
    // don't delete the pid from execMap here, delegate it to sched_process_exit
    if (proc == NULL) { return; }
```

```c
// ebpf_prog/opensnitch-procs.c, lines 66 to 87
    u64 pid_tgid = bpf_get_current_pid_tgid();
    struct data_t *proc = (struct data_t *)bpf_map_lookup_elem(&execMap, &pid_tgid);
    ...
    bpf_map_delete_elem(&execMap, &pid_tgid);
```

The key is one `u64`,
and `bpf_get_current_pid_tgid()` fills it with the
thread group's id in the high half and the running thread's id in the low half.
For a program whose thread is its leader the two halves are equal.

### What the daemon does with an event

The daemon turns an event into a process by reading `/proc/<pid>/exe` first,
and uses the file name the event carries only when that read fails
([the path][src-path]):

```go
// daemon/procmon/ebpf/events.go, lines 299 to 308
	path := byteArrayToString(event.Filename[:])

	// the path of the binary may also be a symlink, so we need to get where it points to.
	exePath, err := proc.ReadExeLink()

	if err == nil && exePath != "" {
		proc.SetPath(exePath)
	} else {
		if path != "" {
			proc.SetPath(path)
```

Until an `execve` passes the point where the calling task's memory map is replaced,
`/proc/<pid>/exe` of a forked child is the image of the program that forked it.
The kernel sets the new image on the *new* memory map before that map becomes the calling task's,
in `begin_new_exec` just before `exec_mmap`
(`fs/exec.c` at `torvalds/linux` `v6.16`,
whose comment reads "Must be called _before_ exec_mmap() as bprm->mm is not visible until then";
the running kernel's own headers do not carry `fs/exec.c`,
so that file was not read at `7.0.0-28`),
and what makes the claim here is the measurement in section `What the daemon does with an event` rather than that reading:
from the exec event to `exec_mmap` the child reads as its parent.

The events are handed to eight workers through a channel of size `QueueEventsSize`,
which is 0 in the shipped configuration
([the queue][src-queue],
[the default][src-default-config]):

```go
// daemon/procmon/ebpf/events.go, lines 157 and 193 to 199
	perfChan := make(chan []byte, ebpfCfg.QueueEventsSize)
	...
				select {
				case perfChan <- record.RawSample:
				default:
					log.Debug("[eBPF] events queue full (%d/%d), ringbuf record lost. ...", len(perfChan), cap(perfChan))
					drainPerfChan()
				}
```

So an event is delivered only when a worker is already waiting for one,
events can be dropped,
and two events of one process are not handled in the order the kernel emitted them.

A connection is matched to a process by process id against that store,
and the rules are asked about the stored path ([the lookup][src-lookup]).

### The fault, seen on the rented machine

The probe is three small programs and two rules.
`parent` forks one child;
the child execs `child`,
which connects once to a listening port on the loopback address and prints what happened;
and two rules stand in the daemon's rules path:
`10-reject-parent` rejects every connection judged as `/root/osprobe/bin/parent`,
`20-allow-child` allows every connection judged as `/root/osprobe/bin/child`.
The daemon runs with `-debug` and no UI,
so its `DefaultAction` `allow` applies to anything the rules do not match.

With the table holding 1024 entries,
20 of the arm's 20 tries were judged as the program that forked the child,
and the reject rule ended the connection at once:
a reject ends the socket where a deny only drops the packet ([the verdict][src-verdict]),
which is why the child read `ECONNABORTED` rather than waiting on a prompt.

```text
# the exec event of the child's execve, from the masked extract of this record
[2026-11-30 19:48:58]  DBG  [eBPF exec event] type: 1, ppid: 110822, pid: 110823, uid: 0, /root/osprobe/bin/parent -> [/root/osprobe/bin/child 18080]
# the verdict for its connection
[2026-11-30 19:48:58]  DBG  ✘ /root/osprobe/bin/parent -> 57266:<address> => <address>:18080, mark: 0 (10-reject-parent)
```

The daemon's own verdict and the child's own words agree on every try of every arm:
a connection judged as the parent ends with `connect failed: errno 103 (Software caused connection abort)`,
and one judged as the child with `connect ok`.

With the same table empty,
the same probe was judged rightly every time:

```text
# the exec event of the child's execve, from the masked extract of this record
[2026-11-30 19:48:43]  DBG  [eBPF exec event] type: 1, ppid: 109634, pid: 109635, uid: 0, /root/osprobe/bin/child -> [/root/osprobe/bin/child 18080]
# the verdict for its connection
[2026-11-30 19:48:43]  DBG  ✔ /root/osprobe/bin/child -> 38876:<address> => <address>:18080, mark: 0 (20-allow-child)
```

One condition of the earlier reading is corrected by this.
The table refusing the insert is not enough:
the daemon must also read the event before the `execve` ends,
and on a machine with little else running it does not,
because the child is back on its processor before the daemon's worker gets to the read.
With an `execve` the kernel spends microseconds on,
the fault did not appear in 20 of 20 tries,
with the table full and with four spinning programs sharing the two processors.
Widening the `execve` is what made it appear,
and the counts are in "Verification".

### What was measured of the table on 2026-11-30

- At 13:44 the table held 1021 to 1025 entries in three reads,
  against its size of 1024,
  and 366 of them belonged to a process that was alive.
  Why the others stay is not traced.
- At 13:48,
  with 22 GiB of memory available and 21 rounds running,
  it held 1019 entries,
  and each of 40 programs started one after another got a place:
  no insert was refused then.
  The lookup that read "present" for those 40 read "absent" for a process id that cannot exist.
- The daemon logs no verdict at its log level (`LogLevel` 2),
  so it was not seen storing the earlier image.
  Its debug level prints every destination and command line,
  and was not switched on.

What became of those three readings in this round:
the first stands in shape but not in number (see "What the earlier reading got right,
and what it got wrong"),
the second is why a bare `execve` shows nothing,
and the third is answered:
with `-debug` the daemon showed the child stored as the program that forked it,
and the entries that outlive their programs are the entries of programs that called `execve` from a thread.
This machine's own keys were not read,
which needs root there.

### The reject rule on `/usr/bin/git`

This machine has a reject rule on a program that only starts a connector:
`reject-git` on `/usr/bin/git`,
kept at the owner's choice.
`git` forks,
and the child becomes `git-remote-https`,
which holds an allow rule (`allow-git-https-transport`).

A reject and a deny differ in the daemon ([the verdict][src-verdict]):

```go
// daemon/main.go, lines 548 to 552
	} else {
		if r.Action == rule.Reject {
			netlink.KillSocket(con.Protocol, con.SrcIP, con.SrcPort, con.DstIP, con.DstPort)
		}
		packet.SetVerdict(netfilter.NF_DROP)
```

A reject ends the socket at once.
A deny only drops the packet,
so the connect waits,
and a prompt holds it for up to thirty seconds.

What the reject looks like here,
measured with a call that real `git` makes itself:

```sh
# doc/troubleshooting/opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.md
git ls-remote git://git.kernel.org/pub/scm/git/git.git HEAD
```

It ended with status 128 after 39 ms and after 14 ms,
with `errno=Software caused connection abort` for each address.

What the commit service's journal holds for 2026-11-30:

- 27 pushes ended on
  `fatal: unable to access 'https://github.com/...': Failed to connect to github.com:443 after N ms: Could not connect to server`,
  from 09:22:28 to 13:15:09,
  with N from 5 to 61 and a median of 9.
  That is too fast for a prompt or a deny,
  so each was a reject verdict or an error the network returned at once.
- For 11 of the 27,
  another repository's push ended `outcome=done` within ten seconds either side,
  so the network carried pushes in those seconds.
  For the other 16 no other push fell in that window.
- Pushes that ended done against pushes refused,
  by hour from 09:00:
  75 against 8,
  86 against 9,
  43 against 5,
  74 against 4,
  97 against 1.
  After the last refusal 83 pushes ended done by 13:54 and none was refused.
  The journal also holds 26 lines of a push that landed on a later try.
- Six reject rules are enabled.
  `reject-git` is the only one that names a program `git` runs.
- NetworkManager logged one event in those hours,
  a renewed lease,
  and no link change.
  The tunnel has its own daemon,
  whose log was not read.
- The refusals went with processor contention and not with memory stall:
  for the 19 refusals with a pressure sample within 45 seconds,
  the kernel's ten-second figure for tasks waiting for a processor had a median of 22.4,
  against 13.3 across all 427 samples,
  while its figure for all tasks stalled on memory had a median of 1.1 against 1.5.
  The count of rounds running had a median of 62 at those refusals against 56.
  A child taken off its processor in the middle of an `execve` gives the daemon time to read the earlier image,
  which fits the first condition and proves nothing by itself.

So the 27 refusals fit `reject-git` answering for a connection `git-remote-https` made,
and for 11 of them an outage is ruled out.
The daemon's own account of those verdicts does not exist.

On 2026-12-18T15:04:13-05:00 the same `Failed to connect to github.com:443 after N ms: Could not connect to server` message came with an `allow` verdict:
OpenSnitch at debug level judged all three `git-remote-http` connections to `github.com:443` between 15:04:06 and 15:04:13 `allow` under `allow-git-https-transport`,
and two of those calls still failed
(see [github.com refuses some HTTPS connections from this machine](github-com-refuses-some-https-connections-from-this-machine.md)).
So such a refusal is no proof of the fault this record is about;
where the daemon's debug verdict exists,
read it.

### Why the table fills: an entry outlives the program that made it when the `execve` came from a thread

The exit tracepoint looks the entry up by `bpf_get_current_pid_tgid()`,
which for the *leader* of a process is `(group, group)`.
An `execve` called from a thread that is not the leader stores `(group, thread)`,
and nothing ever looks that key up again:
the leader's own exit uses `(group, group)`,
and the thread that exec'd became the leader with the group's id.
So each such program leaves exactly one entry in the table for the rest of the daemon's life.

Measured on the rented machine,
one class of program at a time,
each program waited for,
nothing else running,
with the counts printed by a dump of the table
(`table entries=... thread_level_keys=... keys_of_no_live_process=...`):

- 100 runs of `/bin/true` (fork,
  exec,
  exit):
  `entries=3` before and `entries=3` after.
- 100 runs of `threadexec`,
  which calls `execve` from a `pthread`:
  `entries=3` before,
  `entries=103` after,
  `thread_level_keys` 0 before and 100 after,
  `keys_of_no_live_process` 1 before and 101 after.
- 100 runs of `spawnexec`,
  which starts `/bin/true` through `posix_spawn`:
  `entries=103` before and after.
- 20 runs of `python3 -c 'import subprocess; subprocess.run(["/bin/true"])'`:
  `entries=103` before and after.
- 100 runs of `env PATH=/nope1:/nope2:/nope3:/usr/bin /bin/sh -c '/bin/true'`,
  which makes two failing `execve` calls per run:
  `entries=103` before and after.

The five entries five `threadexec` runs left,
in the dump's own words
(from the masked extract of this record):

```text
tgid=150451  tid=150452  thread gone  ret=0    comm=threadexec       /bin/true
tgid=150449  tid=150450  thread gone  ret=0    comm=threadexec       /bin/true
tgid=150445  tid=150446  thread gone  ret=0    comm=threadexec       /bin/true
tgid=150453  tid=150454  thread gone  ret=0    comm=threadexec       /bin/true
tgid=150447  tid=150448  thread gone  ret=0    comm=threadexec       /bin/true
```

Read with the source:
the low half differs from the high half by one,
which is the thread the process created;
`thread gone` is the dump's check of `/proc/<group>`;
and the command name and the file name are the program the thread became.

What that means for the workstation's own table is stated as far as it was measured:
the class above is the only one found that leaves an entry behind,
the daemon never removed an entry for a program that ended in any other class,
and which programs on the workstation exec from a thread was not read,
because reading that table needs root and this round may not ask for it.

The daemon's own store of processes is not what fills the table.
It keeps a process for 20 seconds after it was last seen
(`daemon/procmon/cache_events.go`,
`pidTTL = 20`),
removes a dead one 2 seconds after an exit event
(`exitDelay` 2s),
and removes one whose exit event never came once it is both older than the
`pidTTL` and no longer alive (`DeleteOldItems`):
so a missed exit event costs it about 30 seconds,
not a place in the table.

### A second path to the same wrong answer, which needs no full table

An `execve` that fails is still sent to the daemon.
`__handle_exit_execve` holds the comment `//return;` where the return used to be
(`ebpf_prog/opensnitch-procs.c`,
line 52),
and the daemon does not look at the event's `ret_code` before it stores a process.
The event of a failure carries the *old* image of the calling process,
because no `exec_mmap` happened,
so a shell's search through `PATH` for a program stores the shell under the
child's process id once per directory tried,
and then the successful `execve` stores the program it became.
Which of those the daemon keeps is decided by the order the workers happen to handle them in,
and the successful one can be dropped.

That was seen without a full table:

- `room-failed200-spin0`,
  20 tries,
  each child making 200 failing `execve` calls
  before the real one:
  of the 252 events those children's `execve` calls produced,
  56 were stored as `/root/osprobe/bin/parent`,
  and 1 of the 21 connections was judged as the parent and rejected.
- `room-failed1000-spin4`,
  1000 failing calls per try,
  four spinning programs:
  1 of the 21 connections was judged as the parent.
- `room-failed1000-spin0`,
  1000 failing calls per try,
  nothing else running:
  0 of the 21.
- `full-failed200-spin0`,
  the same 200 failing calls with the table full:
  51 of 264 events stored as the parent,
  and 0 of the 21 connections judged wrongly.

Ordinary programs show the same shape:
on the rented machine the daemon logged three exec events for the process id that became `bpftool`,
two of them stored as `/usr/bin/python3.14`,
the image that process had before its `execve`.

The maintainer has stated this behaviour as a choice,
on [opensnitch#1315][issue-1315],
in answer to a debug log that showed one event per `PATH` directory:

> In your case what you're seeing is normal.
> execve() is trying to discover the executable path following the paths defined in the $PATH variable.
> Not long ago ,
> I decided to not send failed execve() events ,
> to avoid these extra load and messages.
> ... Unfortunately it turns out that bash scripts may exit with error (but scripted commands work ok),
> so we were losing track of which was the script that opened a connection,
> which is really useful when investigating problems.

So the events are wanted,
and what is not wanted is that a stored event overwrite a newer one for the same process,
or that the newer one be dropped.

### What the earlier reading got right, and what it got wrong

Right,
and confirmed here:

- The table has 1024 places and one place costs about 9 KiB.
- A refused insert sends the event at the start of the `execve`.
- The daemon reads `/proc/<pid>/exe` and falls back to the event's file name.
- A stored path outlives the process that made it,
  and the session could not say why.
- Rules are walked in name order,
  and a reject ends the walk.
- `Internal.FlushConnsOnStart` is false on the workstation,
  so a restart of the daemon does not end connections that are already open.

Wrong,
or not readable as written:

- "the table held 1021 to 1025 entries in three reads,
  against its size of 1024".
  A table of 1024 places cannot hold 1025 entries:
  this round's dumps read 1024 at the full table and never more,
  and a count in section `What the earlier reading got right, and what it got wrong` the size says the earlier count was made from something other
  than the entries.
  The part of that reading that stands is the shape,
  most entries belonging to programs that had ended,
  and that shape is now explained.
- "Why the others stay is not traced" is traced:
  they are the entries of programs that called `execve` from a thread.
- The title's two conditions are not enough.
  The source holds a third path to the same wrong answer that needs no full table:
  the events of failed `execve` calls,
  counted in "A second path to the same wrong answer,
  which needs no full table".
  The race also needs the child to be off its processor,
  which on an idle machine it is not.

Not testable here,
and left as the earlier session measured it:

- The 27 refused pushes of 2026-11-30 and the rule that answered them.
  This round could not make a push be refused on demand.
- The table's fill and the alive count on the workstation,
  which need root there.


## Verification

### The machine, its kernel and the build

- One OVHcloud machine,
  named for this round and deleted by it,
  of the size `b3-8-flex`:
  2 virtual CPUs,
  7746 MiB of memory,
  50 GB of disk.
- Its image is Ubuntu 26.04 and its kernel `7.0.0-28-generic`
  (`uname -a`:
  `#28-Ubuntu SMP PREEMPT_DYNAMIC Sun Jun 21 01:01:36 UTC 2026 x86_64`).
- `clang` and `llc` 21.1.8,
  whose `llc` reports `Optimized build.`,
  so the data-layout assert that stops LLVM 23 is compiled out and the upstream two-step build (host-target IR,
  then `llc -march=bpf`) works unpatched.
  What differed from the workstation:
  the workstation runs kernel 7.3 and LLVM 23.1.5,
  and needed LLVM 22 plus `-DCC_USING_FENTRY` for the same source
  ([the module record](opensnitch-ebpf-module-clang-23-needs-llvm-22.md)).
  On this image the Makefile's own kernel-6.19 branch supplied `-Wno-microsoft-anon-tag -fms-extensions`,
  and `-DCC_USING_FENTRY` was not needed.
- `golang-go` 1.26,
  `protoc` 3.21.12 with `protoc-gen-go` v1.26.0 and `protoc-gen-go-grpc` v1.1.0,
  `libnetfilter-queue-dev` and `pkg-config` for the daemon's `netfilter` package,
  and `bpftool` 7.7.0 with libbpf 1.7.
- The daemon and the three kernel programs were built from `a1353848ba1b660320e90cefea782c3fba272c00`,
  the commit the installed AUR package was built from,
  and `opensnitchd -version` prints `1.9.0`.
- One thing that went wrong and is worth knowing:
  `ebpf_prog/Makefile` takes `KERNEL_VER` from `find /lib/modules/* | sort | tail -1`,
  and an unattended upgrade on this image had installed kernel `7.0.0-44`
  while `7.0.0-28` was running.
  The first objects were therefore built against `7.0.0-44` headers,
  whose `task_struct` and `sk_buff` are not the running kernel's.
  Every arm this record counts as evidence was run again with `KERNEL_VER`,
  `KERNEL_DIR` and `KERNEL_HEADERS` set from `uname -r`,
  and the arms are the `p-` ones named in "The arms and their counts".
- The daemon's own configuration for these runs is the stock file with one change,
  `Internal.FlushConnsOnStart` false,
  so that starting a daemon for an arm did not flush the connection of my own SSH session.
  That this matters was measured:
  the first attempt without it ended that session.

### The machine the second round built on

- One OVHcloud machine,
  named for the round and destroyed by it,
  of the size `b3-8-flex`:
  2 virtual CPUs,
  7746 MiB of memory,
  50 GB of disk.
  It was made and destroyed through `mise exec -- mvm --backend ovh`,
  its create line at 2026-11-30T20:41:52Z,
  and gone from the project's listing at 2026-11-30T21:04:09Z.
- The same image and the same kernel the first round measured on:
  Ubuntu 26.04 and `7.0.0-28-generic`
  (`#28-Ubuntu SMP PREEMPT_DYNAMIC Sun Jun 21 01:01:36 UTC 2026`).
  So the first round's kernel is the kernel every count in section `The machine the second round built on` was taken on.
- `go` 1.26.8,
  Ubuntu `clang` 21.1.8,
  `bpftool` 7.7.0,
  and the image's `protobuf-compiler`,
  `gcc`,
  `jq` and `python3`.
- The probe ran from its home in the repository,
  unpacked at `/root/osprobe`,
  so the scripts named in section `The machine the second round built on` are the files that live beside this record.

### The release `v1.8.0`, and how its kernel program differs from the commit's

`v1.8.0` is the newest release.
`gh release list --repo evilsocket/opensnitch --limit 40`,
read on 2026-11-30 at 15:37:37 -05:00,
names it `Latest`,
dated 2025-12-15.
The release before it is `v1.7.2` of 2025-08-12,
and the one before that `v1.7.1` of 2025-07-02.

The remote has no 1.7 or 1.8 branch.
`git branch --remotes` in a clone made on 2026-11-30 names `master`,
`gh-pages`,
`legacy`,
`multiple-nfqueues`,
`passive-tls-query`,
`python-poc`,
`send-recv-bytes`,
`wiki`,
and the legacy lines `1.4.0`,
`1.5.0` and `1.6.0`.
So a release line here is a tag,
not a branch that receives fixes,
and `master` is past `v1.8.0` by 224 commits
(`git rev-list --count v1.8.0..a1353848`,
which is the `r224` in the installed package's version).

Built and measured:
`b404c4c6316760fa7bc415509d3f8d747f7dc9cc` (the tag's own commit),
daemon `opensnitchd -version` `1.8.0`,
kernel program `opensnitch-procs.o` SHA-256 `29ecdb0961e479c04a3fe88780c0f57a75627efafc67491a2d8276b6d1d4db2a`,
and its patched build `6661e64e8b26daaf0ac2e4225fd9cc496a12f28bda80e2093027dfaca42de570`.
Also built and measured again on the same machine,
for a same-machine pair:
the commit `a1353848`'s stock object `650be167115139dca3707fe0cd2d128e818711b1ed455d9bf08cf0b74a41279b` and the
patch's object `0f7d7c4a4f905b18ab86d8334712477a51b2a04c271e101ce79e5c79ff278ab1`.

Built since,
on 2026-12-01:
`v1.7.2`,
built on four rented machines of its own and in three runs of the public workflow,
and it shows the fault with the kernel program it ships and not with the patch.
The four machines are those of the section "The two other lines,
`v1.7.2` and `master` at `a1353848`,
run on 2026-12-01".
Not built:
`v1.7.1` and the `1.6.0` line,
whose newest tag is `v1.6.8`.
Nothing in the finding is architecture-specific and those two lines carry the same table and the same key,
but no arm was run on either of them,
so this record claims the fault on `v1.7.2`,
on `v1.8.0` and on `a1353848`,
and on no other line.

`ebpf_prog/opensnitch-procs.c` at `v1.8.0` against `a1353848` is 23 changed lines,
15 added and 8 removed.
Every changed line sits in one of the three blocks that decide how the table is written,
and each names `__arm__`,
`__i386__` or `__aarch64__`:
at `a1353848` the kernel program sends an exec event to userspace and returns before the table insert
on all three of arm,
i386 and aarch64,
and at `v1.8.0` only aarch64 does,
while `x86_64`,
arm and i386 insert.
The four decisive lines are the same in both versions,
and so is the table:

- the declaration:
  `__uint(type, BPF_MAP_TYPE_HASH);` and `__uint(max_entries, 1024);` at lines 17 and 20 in both;
- the key at the exit tracepoint,
  line 69 in both;
- the key at the `execve` insert,
  line 136 at the commit and 139 at the release;
- the key at the `execveat` insert,
  line 200 at the commit and 206 at the release.

None of `__arm__`,
`__i386__` or `__aarch64__` is defined on `x86_64`,
so on this record's machine both files compile the same code,
and the arms below agree with that reading.
What the release's difference does change is its `ebpf_prog/Makefile`,
which the next subsection records.

### The release's kernel programs do not build on a 7.0 kernel

The release's `ebpf_prog/Makefile` predates the kernel 6.19 header change and does
not pass `-Wno-microsoft-anon-tag -fms-extensions`.
With this image's `clang` 21.1.8 and the `7.0.0-28` headers,
`make all` stops on `opensnitch-dns.c`:

```text
/usr/src/linux-headers-7.0.0-28-generic//include/linux/ns_common.h:62:26: error: no member named '__ns_ref_active' in 'struct ns_common'
   62 |         return atomic_read(&ns->__ns_ref_active);
      |                             ~~  ^
4 warnings and 4 errors generated.
make: *** [Makefile:67: opensnitch-dns.bc] Error 1
```

The commit's Makefile differs from the release's in those flags,
in its `KERNEL_VER` discovery,
and in the two-step build rules,
and its own three programs build from the same kinds of source at the same kernel.
So the release's three sources were built with the commit's Makefile copied in:

```sh
# doc/troubleshooting/opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.md
cp /root/os-stock/ebpf_prog/Makefile /root/os-v180/ebpf_prog/Makefile
```

What that leaves unproven is nothing about the fault and one thing about the release:
its own build system does not carry a 7.0 kernel's flags,
so a person on such a kernel who builds the release as it ships meets that error first.
Whether the release built on the 6.0 kernel its own workflow pins was not tried.

### The release's arms, and the commit's arms again

The same four arms,
the same 20 tries and the same control as section `The leak, measured again on this machine`,
run on the second round's machine.
`allowed` counts the child's `connect ok` lines,
which is the reading that does not depend on how the daemon words its log.

- Commit `a1353848`,
  stock object,
  table `hash max_entries=1024`:
  `room-spin0` held 2 entries and allowed 21 of 21;
  `full-spin0` held 1024 entries and reset 19 of the 20 tries;
  `stale-spin0` held 1024 entries and reset 19;
  `full-spin4` held 1024 entries and reset 20.
  Every arm's control was allowed.
- Release `v1.8.0`,
  stock object:
  `room-spin0` 2 entries and 21 of 21 allowed;
  `full-spin0` 1024 entries and 20 of 20 tries reset;
  `stale-spin0` 1024 entries and 19 reset;
  `full-spin4` 1024 entries and 20 reset.
- Release `v1.8.0`,
  the patch,
  table `lru_hash max_entries=1024`:
  `room-spin0` 2 entries and 0 reset;
  `full-spin0` 846 entries and 0 reset;
  `stale-spin0` 2 entries and 0 reset;
  `full-spin4` 846 entries and 0 reset.
  Every try of every arm was allowed.
- Commit `a1353848`,
  the patch,
  same shape:
  2,
  846,
  2 and 846 entries,
  and 0 reset in all four arms.

So the release shows the fault with its own kernel program and stops showing it with the patch,
which is the same answer the commit gave on the first round's machine and on this one.
Six arms were meant to show the fault,
three on each kernel program,
and all six did:
each reset at least 19 of its 20 tries,
and no arm reset a control try.

### The leak, measured again on this machine

`leak.sh`,
one class at a time,
each program waited for,
on the commit's stock object (`table entries=... thread_level_keys=... keys_of_no_live_process=...`):

- 100 runs of `/bin/true`:
  2 before and 2 after.
- 100 runs of `threadexec /bin/true`:
  2 before and 104 after,
  `thread_level_keys` 0 to 100,
  `keys_of_no_live_process` 1 to 103.
- 100 runs of `spawnexec /bin/true`:
  102 before and 102 after.
- 20 runs of `python3 -c 'import subprocess; ...'`:
  102 before and 102 after.
- 100 shell runs whose `execve` fails twice first:
  102 before and 102 after.

The counts are the first round's counts,
which the same script produced on a second machine:
100 programs that exec from a thread add 102 entries,
and the other four classes add none.

### Where the probe lives now

The probe was kept in a session's scratch folder,
which expires a day after its last change.
It now lives at `doc/troubleshooting/opensnitch-program-table-probe/`,
with the five programs in `sources/`,
the runners in `scripts/`,
and a `README.md` that says what each needs and how a run goes.
The arms and the leak above were run from that copy,
unpacked on the machine at `/root/osprobe`,
so the counts and the scripts that made them are the same files.

The reproduction the readiness check asks for lives beside it,
at `doc/troubleshooting/opensnitch-forked-child-judged-as-its-parent-reproduction/`,
and that folder matches,
file for file,
the public repository's clone commit `ea06b7894c2a3ad3f2482644507b7b8d697ce240`,
prepared on 2026-12-19 on top of the pushed head `6cacdc920e6e92b7a29708117e7ef614cc2d436f`:
[its tree](https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction)
is the workflow at `.github/workflows/reproduce-the-fault.yml`,
the scripts a run needs,
the two probe programs it compiles,
the two mended patches,
one for the two release tags and one for `master`,
a `README.md` written for a reader who has not seen this repository,
and its licence texts.
The repository has been public since 2026-11-30T19:43:36-05:00
and is no fork of anything;
earlier changes to it were made in that folder first and then copied there,
while the mended patches and README of 2026-12-19 were prepared in its clone and copied back into that folder,
and the runs of its workflow are counted in "Readiness check",
item 7.
Its public head is `ea06b7894c2a3ad3f2482644507b7b8d697ce240`,
whose only change from `6cacdc920e6e92b7a29708117e7ef614cc2d436f` is the README:
run 50544995474 ran `6cacdc9`,
and run 50549518546 ran `ea06b78`.
One file in it named a path of this repository:
its `README.md` linked this repository's record,
under an account name that is not the poster's,
as the gate read of 2026-12-01 found.
That link was taken out of the folder at 2026-12-01T07:55:46-05:00 (the commit's own time),
as the same read asked,
and the README now says the analysis is kept elsewhere.
So no file in it names a path of this repository,
and none refers to another file of it by a path that leaves the folder.

The two folders hold one copy of each file both need.
`parent.c`,
`child.c` and `listener.py`,
`kernel-program.sh` and `build-kernel-programs.sh`,
are kept with the reproduction,
and the probe's `install-probe.sh` copies them from there.
The probe's other runners stay in the probe's folder,
with its arms,
its leak measurement and its analysis,
because a reproduction repository needs none of them.

### The probe

- `parent <child-path> <env-bytes> <failed-tries> <port>` forks one child.
  The child makes `<failed-tries>` `execve` calls of a path that does not exist,
  then execs `<child-path>` with an environment of about `<env-bytes>` bytes.
  For the wide arms it is given 5800000 bytes through `RLIMIT_STACK` unlimited
  and strings of 120000 bytes,
  which is under the kernel's `MAX_ARG_STRLEN` of 131072 and under the 6 MiB a quarter of an unlimited stack allows.
- The same program makes the child's own file cold before the `execve`
  with `posix_fadvise(fd, 0, 0, POSIX_FADV_DONTNEED)`,
  so the kernel's read of its header comes from the disk.
- `child <port>` connects once to `127.0.0.1:<port>` and prints `connect ok` or `connect failed: errno N (text)`,
  and exits 0 or 1.
- `threadexec <program>` calls `execve` from a `pthread`,
  which is the shape that leaves an entry behind.
- `spawnexec <program>` starts a program through `posix_spawn`.
- `spin` burns one processor and makes no system call;
  four of them on two processors is the contention this round names,
  and every arm that needs contention starts the same four.
- A listener in Python accepts and closes each connection,
  so an allowed connect does not wait on a peer.
- The daemon runs with `-debug`,
  `-config-file` at the probe's own copy,
  `-rules-path` at the probe's two rule files and `-log-file` at the arm's log.
  Its workers and queue are the shipped ones (8 and 0).
- Every arm keeps a positive control:
  one try before anything is filled,
  so an arm's "judged as the parent" count means something only if that control was allowed.
  Every arm's control was allowed.
- Each arm starts its own daemon,
  so each starts with an empty table.

### The arms and their counts

Each arm runs 20 tries,
and the control try makes 21 connections.
"Wrong" counts the connections the daemon judged with `10-reject-parent` and ended with a reset.
The paths are the probe's own;
`stock` is the kernel program as upstream wrote it.

- `p-stock-wide-room-spin0`:
  table held 2 entries;
  0 of 21 wrong.
- `p-stock-wide-full-spin0`:
  table held 1024 entries;
  20 of 21 wrong,
  the one allowed being the control.
- `p-stock-stale-full-spin0`:
  the table filled by 1100 programs that exec from a thread and end;
  held 1024 entries;
  20 of 21 wrong.
- `p-stock-wide-room-spin4`:
  0 of 21 wrong,
  under the four-way contention.
- `stock-wide-full-spin4`:
  19 of 21 wrong,
  under the same contention.
- `room-env0-spin0` and `full-env0-spin0`:
  a bare `execve` (no environment to copy,
  warm page cache);
  0 of 21 wrong with the table empty and 0 of 21 with it full.
- `full-env0-spin4`:
  0 of 21 wrong,
  the table full and four spinning programs.
- `room-env2m-spin0` and `room-env2m-spin4`:
  a 2 MB environment,
  table empty;
  0 of 21 wrong.
- `full-env2m-spin0`:
  12 of 21 wrong.
- `full-env2m-spin4`:
  9 of 21 wrong.
- `p-lru-wide-full-spin0`:
  `BPF_MAP_TYPE_LRU_HASH`,
  table filled with 1100 sleeping programs;
  held 846 entries when the tries began;
  0 of 21 wrong.
- `lru-wide-full-spin4`:
  the same change under contention;
  846 entries;
  0 of 21 wrong.
- `p-tgid-wide-full-spin0`:
  the key is the process id alone,
  table filled with 1100 sleeping programs;
  held 1024 entries;
  20 of 21 wrong.
- `p-tgid-stale-full-spin0`:
  the same key,
  the table filled by 1100 programs that exec from a thread and end;
  held 2 entries;
  0 of 21 wrong.
- `p-big-stale-full-spin0`:
  16384 places,
  the table filled by 16800 programs that exec from a thread and end;
  held 16384 entries;
  20 of 21 wrong.
- `c-combined-room-spin0`:
  the patch this record keeps,
  table empty;
  0 of 21 wrong.
- `c-combined-full-spin0`:
  the patch,
  table filled with 1100 sleeping programs;
  held 846 entries;
  0 of 21 wrong.
- `c-combined-stale-spin0`:
  the patch,
  the table filled by 1100 programs that exec from a thread;
  held 2 entries;
  0 of 21 wrong.
- `room-failed200-spin0`,
  `room-failed1000-spin0`,
  `room-failed1000-spin4` and `full-failed200-spin0`:
  the failed-`execve` path,
  counted in "A second path to the same wrong answer".

Each arm's per-try reading of the daemon's log agrees with the child's own errno on every connection:
the mask over the whole set is that a connection judged as the parent ended with errno 103,
and one judged as the child with `connect ok`,
and there is not one counterexample in the arms above.

### What the earlier session checked on the workstation

Read on 2026-11-30 at about 12:40 local time.

How many deny answers the daemon recorded,
by program
(the log colours its lines,
so the escape codes come off first):

```sh
# doc/troubleshooting/opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.md
sudo --non-interactive sed --regexp-extended 's#\x1b\[[0-9;]*m##g' /var/log/opensnitchd.log \
  | grep --only-matching --extended-regexp "Added new rule: (deny|reject) if process.path is '[^']*'" \
  | sort | uniq --count
```

Which process connects when `scp` runs:

```sh
# doc/troubleshooting/opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.md
strace --follow-forks --trace=execve,connect --signal=none scp -o BatchMode=yes -o ConnectTimeout=3 \
  -P 9 <a file> nobody@127.0.0.1:/tmp/never
```

Programs an agent round uses,
each checked against the enabled rules the way `daemon/rule/loader.go` walks them
(names in bytewise order;
a matching deny,
reject or precedence rule ends the walk;
otherwise the last match wins),
before the new rules:

- With a rule that allows:
  `ssh`,
  `scp` (the owner's rule of 12:20),
  `curl`,
  `gh`,
  `git-lfs`,
  `git-remote-http`,
  `node`,
  `cargo`,
  `rustc`,
  `rustup`,
  `uv`,
  `mise`,
  `podman`,
  `passt`,
  `sops`,
  and every tool below the toolchain's install roots.
- With no rule,
  so a prompt:
  `rsync`,
  `sftp`,
  `ssh-keyscan`,
  `virtqemud`,
  `wget`,
  `cargo` inside a container image,
  and programs that start others without connecting (`env`,
  `tar`,
  `jq`).
- Rejected by the owner's rule:
  `/usr/bin/git`.

After the new rules,
`rsync`,
`sftp` and `scp` each ran against a public SSH host with no key offered,
and each got the far end's answer in under a second:

```text
rsync through ssh to a public host: exit 255 in 0.7 s; answer: Permission denied (publickey)
sftp to a public host: exit 255 in 0.6 s; answer: Permission denied (publickey)
scp to a public host: exit 255 in 0.6 s; answer: Permission denied (publickey)
```

The count of deny answers in the log was 60 before those three and 60 thirty-five seconds after them.
The rule for `cargo` inside a container was checked only against its pattern;
no container was run.

### The table's own limits, measured

`bpftool map show name execMap`,
with a daemon holding each object:

- the stock object and the key change:
  `hash`,
  `key 8B`,
  `value 9264B`,
  `max_entries 1024`,
  `memlock 9579616B`.
- `BPF_MAP_TYPE_LRU_HASH`:
  `lru_hash`,
  the same key and value,
  `max_entries 1024`,
  `memlock 9560960B`.
- 16384 places:
  `hash`,
  `memlock 152980576B`,
  which is 146 MiB.

### The two other lines, `v1.7.2` and `master` at `a1353848`, run on 2026-12-01

Unapproved and non-final.
The counts in section `The two other lines, v1.7.2 and master at a1353848, run on 2026-12-01` are four rented machines and this round's own scripts.
Runs of the public workflow on both lines were made later on 2026-12-01,
runs 18 to 30,
and they are counted in "Readiness check",
item 1,
and in item 7 among the runs of all three lines.
This section closes what the gate read of 2026-12-01 asks under "What must change",
item 17,
and the counts here are the ones that read asks for.

The lines,
their copies of the file,
and the patch that applies to each:

- `v1.7.2` is tagged at commit `8c3fa40cf476d1a68df04d49bb98509437a47b4f`,
  and `v1.8.0` at `b404c4c6316760fa7bc415509d3f8d747f7dc9cc`.
  The two tags carry `ebpf_prog/opensnitch-procs.c` byte for byte,
  and both copies' SHA-256 is `566e1553d5d3f253f4d4c9d77bfccbf16e03f35525fc6b063bd22acf8c00c7f7`.
  `patches/on-v1.8.0.patch` applies to either
  (`git apply --check`,
  status 0 on the machine and in a copy read here).
- `master` is at `a1353848ba1b660320e90cefea782c3fba272c00`,
  whose copy of the file has the SHA-256 `cf21d9e68df84dbbcf7058e5ce863c8ea98f4d81e1f763ec91a9455c7613916f`.
  The release's patch no longer applies there:
  `git apply --check` stops with `error: patch failed: ebpf_prog/opensnitch-procs.c:136`,
  because two of its five hunks sit on lines `master` has moved.
  The patch that applies is the one kept beside this record,
  copied into the reproduction as `patches/on-a1353848ba1b660320e90cefea782c3fba272c00.patch`,
  and it too passes `git apply --check` there.

The machines:

- one OVHcloud machine per arm,
  of the size `b3-8-flex`:
  2 virtual CPUs,
  8000 MiB of memory,
  50 GB of disk,
- each created fresh from the Ubuntu 26.04 image and destroyed by the round,
- the kernel `7.0.0-28-generic`
  (`#28-Ubuntu SMP PREEMPT_DYNAMIC Sun Jun 21 01:01:36 UTC 2026 x86_64`),
  the same image and kernel the arms of 2026-11-30 ran on,
- the tools the public workflow installs,
  then `scripts/build.sh` and `scripts/assert.sh` from the reproduction,
  in the workflow's order.

The arms and their counts,
each read from the step's own line `with the table full, N of 10 tries judged the child as something else`:

- `v1.7.2`,
  stock:
  the control try was allowed,
  the table read `1024 entries (hash max_entries=1024)`,
  and 10 of 10 tries were judged as something else.
  Each of the ten printed the daemon's exec event
  `/tmp/probe/parent -> [/tmp/probe/child 18080]` and the verdict `(10-reject-parent)`,
  and the child's own line `connect failed: errno 103 (Software caused connection abort)`.
  The try made after the filling programs ended was judged as the child.
  The asserting step ended with status 1.
- `v1.7.2`,
  patched with `patches/on-v1.8.0.patch`:
  the table read `lru_hash max_entries=1024`,
  0 of 10 tries were judged as something else,
  and the asserting step ended with status 0.
- `master` at `a1353848`,
  stock:
  `1024 entries (hash max_entries=1024)`,
  10 of 10 misjudged tries,
  and status 1.
- `master` at `a1353848`,
  patched with the record's own patch:
  `lru_hash max_entries=1024`,
  0 of 10 misjudged tries,
  and status 0.

So each line shows the fault with the kernel program it ships and stops showing it with the patch that applies to it,
on every try these arms made:
20 of 20 tries on the two `stock` arms and 0 of 20 on the two `patched` arms.
That is one arm per line on one machine,
and the fault is a race,
so read it as these machines showing it on every try they made,
not as a rate another machine will meet.

Two things the machines needed that the workflow's own steps do not,
and both are in the reproduction's `scripts/build.sh` or its README:

- the daemon of `v1.7.2` keeps its own configuration files under `daemon/`,
  where `v1.8.0` and `master` keep them under `daemon/data/`,
  so `scripts/build.sh` finds `default-config.json` in the first of those places
  that holds it and stops when neither does.
  Without that,
  the `v1.7.2` arms stopped with `install: No such file or directory`.
- the daemon of `v1.7.2` queues its rules in the `mangle` and `filter` tables its
  own system firewall configuration names,
  where `v1.8.0` and `master` make a table of their own named `opensnitch`,
  so `scripts/build.sh` waits for a rule that queues in a table the line's own configuration names,
  rather than for a table called `opensnitch`.
  Without that,
  the `v1.7.2` arms stopped with `the daemon made no firewall table`.

Two things the rented machines needed that are not the lines':

- apt over the version-4 route.
  `sudo apt-get update`,
  the workflow's own command,
  ran six minutes on the first machine with no byte in `/var/lib/apt/lists/partial`,
  and `ss --tcp --processes` showed both of apt's `http` children connected over the version-6 route;
  the same command with `-o Acquire::ForceIPv4=true` finished in seconds.
  No hosted runner was measured for this.
- a second start of the daemon of `master`,
  which is `opensnitchd -version` 1.9.0.
  A start of an arm was read as putting its table in place and no rule that queues a connection for a verdict,
  and the arm's bounded wait found none,
  while a start made right after it put both in place within a second.
  `scripts/build.sh` now waits 15 s for such a rule and starts the daemon once more when there is none,
  which is a setup repair and not something an arm measures.
  It was seen on this line twice on one machine and never on `v1.7.2` or `v1.8.0`.
  That reading was taken with the piped form of the question,
  which the reproduction's README shows to misread a rule that is there:
  a table's listing piped into a search that stops at its first match,
  in a script that runs under `pipefail`,
  where a lister ended by a broken pipe answers for the pipeline.
  So it does not show that the daemon of `master` made no such rule,
  and what it shows is that the piped form said so twice on this line.
  The second start stays,
  and it now waits for the daemon it stopped to end,
  because a daemon keeps its queue for up to five seconds after it has been asked to stop.
  The workflow's setup step asked the same question on 2026-12-01,
  and four of its jobs stopped there:
  the twentieth's `patched` job,
  the twenty-first's and the twenty-second's `stock` jobs,
  and the twenty-third's `stock` job.
  The twenty-third's step printed the ruleset 16 ms and 12 ms after saying that no rule queued,
  and that ruleset held the table `inet opensnitch` with all three of its queue rules,
  so its stop was a misread.
  For the three jobs of the twentieth to the twenty-second run it is the reading that fits,
  because their step printed no ruleset.
  A stop of that kind says nothing about the daemon or about the fault,
  and why the forty starts on rented machines never met the misread is not measured.

What this does not show:

- any arm of these four on a hosted runner:
  the counts in section `The two other lines, v1.7.2 and master at a1353848, run on 2026-12-01` are four rented machines.
  The public workflow takes a line name and ran both lines on 2026-12-01,
  and those runs are counted in "Readiness check",
  item 1;
- any arm on another architecture.
  Every count in section `The two other lines, v1.7.2 and master at a1353848, run on 2026-12-01` is x86_64,
  and since `41525b83` `master` sends the exec event and skips the insert on arm,
  i386 and aarch64,
  so the full-table path this record reproduces is `master`'s x86_64 one;
- the `1.6.0` line,
  whose newest tag is `v1.6.8`,
  whose copy of the file differs
  (`6b6982e81322e621...`,
  read by the gate read of 2026-12-01),
  and which was neither run nor built.

## Verified workarounds

Three ways to keep this machine's rounds working were chosen or measured by the session before this round.
They stay as they were;
this round installed none of them and changed nothing on the workstation.

### Two allow rules for the file-transfer programs

Two allow rules,
written into `/etc/opensnitchd/rules` at 2026-11-30T12:58:09-05:00,
root-owned with mode `0600`,
each created under its final name and written in place so the daemon sees a write.
The daemon logged `Ruleset changed due to allow-ssh-file-transfer.json, reloading`
and the same for the second,
and no line about a pattern that failed to compile.

- `allow-ssh-file-transfer` matches `^/usr/bin/(?:scp|sftp|rsync)$`.
  The saved copy is [the file transfer rule](opensnitch-ssh-file-transfer-rule.json),
  SHA-256 `8fc723e290a9fff4ea6a1632ef1c9d779457a551ded5d75599f83183521acdce`.
- `allow-cargo-inside-a-container` matches `^/root/\.rustup/toolchains/[^/]+/bin/cargo$`.
  The saved copy is [the container cargo rule](opensnitch-cargo-inside-a-container-rule.json),
  SHA-256 `49be552075c31ae2cb829203dbb60fcb672e006a387984020365eda397e25e90`.
  This host's root has no rustup home,
  so the path exists only inside container images.

What they give up:
each allows every destination for its programs,
and neither checks who built the program.
Neither is a precedence rule,
so a deny or reject the owner writes for one of these paths still wins.
To take one back,
delete its file from `/etc/opensnitchd/rules`;
the daemon unloads a rule when its file is removed.

### A precedence allow for `/usr/bin/git` to port 443

Installed 2026-11-30T14:03:07-05:00 at the owner's choice
("Let port 443 through (Recommended)",
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`):
`000-allow-git-on-port-443-for-its-https-helper`,
an allow rule with precedence for `process.path` `/usr/bin/git` and `dest.port` 443 together.
Its name sorts before `reject-git`,
and a matching precedence rule ends the daemon's walk (`daemon/rule/loader.go`,
`FindFirstMatch`),
so a connection judged as `/usr/bin/git` to port 443 is allowed and every other one still meets `reject-git`.
The saved copy is [the port 443 rule](opensnitch-git-on-port-443-rule.json),
SHA-256 `cb1d6d8391903b22ee423b12ba8f31751e73d5d0ace80a10bf97d898278fe4bf`.
The daemon logged `Ruleset changed due to 000-allow-git-on-port-443-for-its-https-helper.json, reloading`
and no line about a rule that failed to compile.

Proved with calls that real `git` makes itself,
which `git` does for a `git://` address:

```sh
# doc/troubleshooting/opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.md
git ls-remote git://github.com:443/git/git.git HEAD
git ls-remote git://git.kernel.org/pub/scm/git/git.git HEAD
```

- Before the rule,
  at 14:02:57,
  the first ended with status 128 after 12 ms and
  after 13 ms,
  `errno=Software caused connection abort`.
- After it,
  at 14:03:22,
  the first connected:
  status 128 after 226 ms and after 259 ms with `fatal: Could not read from remote repository.`,
  which is the server on port 443 not speaking the `git://` protocol.
- After it,
  the second,
  to the `git://` port,
  was still refused after 36 ms and
  after 20 ms with the connection abort.
- `git ls-remote https://github.com/git/git.git HEAD` answered 10 of 10 times after it.

What it gives up:
real `git` can open a connection of its own to port 443 on any host,
which it does only for a `git://host:443/` address someone types.
What it does not show:
a push that would have been refused going through,
since the refusals could not be made on demand.
No push was refused between 14:03:07 and 14:07:22 while 6 went through,
which says nothing for the rule:
the last refusal was at 13:15:09,
and 83 pushes went through after it before the rule existed.
The measure is a later refusal set beside the table's state at that minute,
and a restart of the daemon removes the state the rule answers for.
To take it back,
delete its file from `/etc/opensnitchd/rules`.

### A restart of the daemon when its table refuses inserts

The owner's answer of 2026-11-30 to whether the daemon is restarted when the table is full:
"Restart when full,
and look into expanding the table or something."
A restart empties the table.
The watch unit `watch-opensnitch-program-table-fill-2026-11-30` starts five programs every five minutes,
and looks each up in the table;
when three or more got no place on two reads in a row it runs
`sudo --non-interactive systemctl --no-ask-password restart opensnitchd.service`,
at most once in thirty minutes,
and writes one line per restart to
`~/temp/agent/watches-that-outlive-a-claude-code-restart-2026-11-30/keep/opensnitch-daemon-restarts.txt`.
The thirty minutes are the session's pick,
so that a table that fills at once cannot keep the firewall cycling.
What it gives up:
the firewall intercepts nothing for the seconds of each restart,
and nothing lasting is mended.
A restart does not end connections that are open:
the daemon flushes them only where `Internal.FlushConnsOnStart` is true
(`daemon/ui/config_utils.go` line 267 is the one caller of `netlink.FlushConnections`),
and this machine's configuration holds `false`,
with `nftables` as the firewall backend.
`doc/troubleshooting/opensnitch-1-7-2-system-firewall-quirks.md` records the same from use:
"SSH sessions stayed connected across the restarts with it."
Its tradeoff holds too:
a connection open before the daemon starts is never queued for a verdict.
The five programs are looked up only after each has become `sleep`,
since a lookup before a program's `execve` would read as a refused insert.
The unit ends a day after its start;
a session that wants the restarts kept starts it again from its script in that folder.
No restart had been made when this was written.

### The candidate change, and what each of its three parts mends and leaves

The decision names one change to try,
a table type that never refuses an insert,
and the owner's words name another,
a larger table.
The source leads to a third,
the key.
Each was applied to a clone of the upstream source made for this round,
built,
installed on the rented machine and run against the same probe.

#### A table that never refuses an insert: `BPF_MAP_TYPE_LRU_HASH`

The change is one word,
`BPF_MAP_TYPE_HASH` becoming `BPF_MAP_TYPE_LRU_HASH` in the table's declaration.
The daemon reads the type from the object it loads,
so no Go code changes.

Mends:
the insert can no longer fail,
so the event of an `execve` can no longer leave
before the new image is in place.
Measured:
`p-lru-wide-full-spin0` 0 of 21 wrong with the table as full as it can be (846 entries),
and `lru-wide-full-spin4` 0 of 21 under the four-way contention.
That is the fault's first condition removed for every cause.

Leaves:
the entries still outlive their programs,
so the table still churns;
a live program's entry is evicted,
and eviction is by least recent use,
so it can be a program that has run for days.
What that costs is small but real:
the daemon's store of processes keeps a live process after its eviction,
the evicted program's exit event never arrives,
and the daemon then keeps that process id until it is both 20 seconds old and no longer alive,
about 30 seconds after the program ends.
A connection from a program whose entry was evicted is attributed by reading
`/proc/<pid>/exe` at the connection's moment,
which is the right path for a program that has not exec'd again.
It does not touch the failed-`execve` path,
which needs no full table.

#### A larger table: 16384 places

The change is one number,
`max_entries` 1024 becoming 16384.

Mends:
the table stops refusing inserts until 16384 entries exist.
Measured with the table filled by 16800 programs that exec from a thread and end (`p-big-stale-full-spin0`):
the table held 16384 entries and 20 of 21 connections were judged as the parent,
which is the same fault at the next ceiling.

Leaves:
the fault,
once the table fills again,
and the cause,
which still fills it.
Its cost is measured:
`memlock 152980576B`,
146 MiB of kernel memory the daemon reserves at start whether or not 16384 programs run.
A table that has to hold 16384 live programs at once would need a value far smaller than 9264 bytes to be reasonable,
and that is a redesign of `data_t`.

#### The key is the process's id alone

The change is a helper that returns `bpf_get_current_pid_tgid() >> 32`
and its four uses,
in the insert of `execve` and `execveat`,
in the read of the `execve` result,
and in the exit tracepoint.
The daemon already treats the process id as the thread group's id
(`data->pid = bpf_get_current_pid_tgid() >> 32`),
so the table and the daemon agree afterwards.

Mends:
the cause.
A program that execs from a thread no longer leaves an entry behind.
Measured:
with 1100 such programs run and ended,
the table held 2 entries,
and 0 of 21 connections were judged wrongly (`p-tgid-stale-full-spin0`);
with the stock object the same 1100 programs fill the table
(`p-stock-stale-full-spin0`:
1024 entries,
20 of 21 wrong).

Leaves:
a table that is full of live programs.
Measured:
`p-tgid-wide-full-spin0`,
the table filled with 1100 sleeping programs,
held 1024 entries and 20 of 21 connections were judged as the parent.
So the change removes the leak and not the ceiling,
and the fault needs both the leak and the ceiling to be gone,
or the ceiling to stop refusing.
It also does not touch the failed-`execve` path.

#### The patch as it stood, and the defect found in it

The patch beside this record first held two of the three candidate parts:
the table type and the key.
Two comments said why each was there.
The diff was 69 lines and added 20,
comments included.
Measured on the rented machine,
object built against the running kernel's headers:

- `c-combined-room-spin0`:
  table empty,
  0 of 21 wrong.
- `c-combined-full-spin0`:
  1100 sleeping programs,
  846 entries,
  0 of 21 wrong.
- `c-combined-stale-spin0`:
  1100 programs that exec from a thread,
  2 entries,
  0 of 21 wrong.

The thread-exit measurement of 2026-12-01
([folder](opensnitch-forked-child-judged-as-its-parent-what-a-threads-exit-does-under-the-patch-2026-12-01/README.md))
then found a defect in the key change:
`sched_process_exit` fires for every task that ends,
and under the process-id key the exit of any thread found the process's entry and deleted it while the program lived.
The leader shape showed the same at the leader's end,
under both the stock file and the patch as it stood,
while the mended patch kept the entry.
In the exec-thread shape the old leader's exit during a thread's `execve` deleted the entry before the result handler looked it up,
so the exec event never reached the daemon and the connection failed with `errno 103`.

#### The patch this record keeps

The patch beside this record is now the mended patch:
the table type,
the process-id key through `exec_key()`,
and one condition in `tracepoint__sched_sched_process_exit` after the `execMap` lookup and its `NULL` check,
before the heapstore lookup,
exit event and delete.
The exit handler sends the event and deletes the entry only when the exiting task is its thread group's last.
`ends_thread_group` has two forms chosen at compile time by `LINUX_VERSION_CODE`:
from `6.16.0` it reads the `group_dead` field the tracepoint carries,
and before `6.16` it reads `current`'s `signal->live` through two `bpf_probe_read` calls,
which is zero only for the group's last task because `do_exit()` decrements it before the tracepoint fires.

The mended folder
([README](opensnitch-forked-child-judged-as-its-parent-the-patch-mended-to-remove-an-entry-at-a-programs-last-thread-2026-12-01/README.md))
holds two whole patches for the two upstream files:
its `patches/on-master-a1353848.patch` is this record's patch file,
and its `patches/on-v1.8.0.patch` applies to `v1.8.0` and to `v1.7.2`.

Measured on rented machines on 2026-12-01,
one try per shape and arm,
on `master` at `a1353848` and on `v1.8.0`:

- `thread`:
  a second thread ends while the process lives.
  The stock file and the mended patch keep the entry until the process ends;
  the patch as it stood deleted it at the thread's end and logged an exit event for the live process.
- `leader`:
  the leader ends first with `pthread_exit` while another thread runs on.
  The stock file and the patch as it stood drop the entry at the leader's end;
  the mended patch keeps it until the process ends.
- `single`:
  the process itself ends.
  Every arm removes the entry at the process's own end,
  so the mended patch is not a table that never deletes.
- `exec-thread`:
  a thread that is not the leader calls `execve`.
  The mended patch keeps the entry until the result handler looks it up,
  the daemon receives the exec event naming the program the thread became,
  and the connection is allowed (`connect-1 ok`);
  under the patch as it stood the event was lost and the connection failed with `errno 103`.

The public reproduction's own `build.sh` and `assert.sh` at `v1.8.0`,
run unchanged with the release's stock file and with the mended file:
the stock arm misjudged the child on 10 of 10 tries with the table at 1024 entries,
and the mended arm misjudged it on 0 of 10 with the table at 848 entries.
The mended file also built in 63 of the 72 cells of upstream's build matrix:
three refs,
three variants and eight processor cells,
with no cell failing for the mended file and not for the stock file;
the nine `i386` cells built against a 32-bit tree,
not against a tree configured with the 64-bit default,
and every building cell also compiled the tracepoint form with a stand-in `6.16.0` version header.
The nine `loongarch64` cells did not build,
in the kernel tree's own header,
for stock and mended alike.
The whole readings are in
[the mended folder](opensnitch-forked-child-judged-as-its-parent-the-patch-mended-to-remove-an-entry-at-a-programs-last-thread-2026-12-01/README.md)
and
[the matrix folder](opensnitch-forked-child-judged-as-its-parent-the-patch-built-across-upstreams-matrix-2026-12-01/README.md).

What it gives up is what each part gives up,
as listed:
entries are evicted by least recent use,
so a live program's entry can be evicted;
an evicted program's exit event never arrives,
and the daemon keeps its process id until it is both 20 seconds old and no longer alive,
about 30 seconds after the program ends;
a program whose entry was evicted is attributed by reading `/proc/<pid>/exe` at its connection,
which is right only for a program that has not exec'd again;
and the failed-`execve` path is unchanged.
The last-thread condition adds a compile-time version test,
one event struct declared in the file,
and two forms a reader has to keep in step;
only the tracepoint form was loaded,
because every machine of the measurement ran a kernel from `6.16` on,
while the task-side form was compiled on `6.0` cells and never run.
The larger table is deliberately not in the patch:
it costs 146 MiB,
it mends nothing the other parts do not,
and the source's own value size makes it the wrong lever.

## What installing it on the workstation would take

Nothing of this was done on the workstation.
The change is in the kernel programs and not in the daemon,
so an install replaces no daemon binary and no rules file:
`pacman --query --list opensnitch-git` shows the daemon at `/usr/bin/opensnitchd`,
its unit at `/usr/lib/systemd/system/opensnitchd.service`,
the configuration under `/etc/opensnitchd`,
and `pacman --query --list opensnitch-ebpf-module-git` shows the three objects at `/usr/lib/opensnitchd/ebpf/`.
Both packages are at `1.8.0.r224.a1353848-1`.

The steps,
in the order the module record's own build takes them:

1. Put the patch into the recipe the machine builds.
   The AUR recipe for `opensnitch-ebpf-module-git` builds upstream's `ebpf_prog`;
   the patch applies to `ebpf_prog/opensnitch-procs.c` at `a1353848`,
   so it goes beside the recipe's own `0001-Build-with-Archlinux.patch`,
   listed in the recipe's `source` and `sha256sums` arrays,
   or it is applied in the recipe's `prepare()`.
   What it replaces:
   the recipe's source of the kernel programs,
   not the installed objects.
2. Make sure the recipe's make dependencies are there:
   `clang22`,
   `llvm22`,
   `libelf`,
   `bc`,
   `rsync`,
   `linux-cachyos-headers`.
   The module record measured that `makepkg` without them ends on a missing tool,
   and that `bc` had been removed as an orphan after the first build.
3. Build against the running kernel's headers with LLVM 22 first in `PATH`,
   which is what the local recipe commit does today,
   and with `--cleanbuild`,
   because the recipe's folder holds the last build's objects otherwise:

   ```sh
   # in the AUR recipe's folder
   PATH="/usr/lib/llvm22/bin:${PATH}" makepkg --cleanbuild --force --nocolor --noconfirm
   ```

   What it replaces:
   the three objects in the built package
   (`opensnitch.o`,
   `opensnitch-procs.o`,
   `opensnitch-dns.o`).
4. Install the package and restart the daemon:

   ```sh
   # the package file's name is the recipe's own
   sudo pacman --upgrade --noconfirm opensnitch-ebpf-module-git-1.8.0.r224.a1353848-1-x86_64.pkg.tar.zst
   sudo systemctl restart opensnitchd.service
   ```

   What it replaces:
   `/usr/lib/opensnitchd/ebpf/opensnitch-procs.o` and its two neighbours.
   The restart ends no connection that is already open,
   because `Internal.FlushConnsOnStart` is false in this machine's file.
5. Check that the table the daemon made is the changed one:
   `sudo bpftool map show name execMap` prints `lru_hash` and `max_entries 1024` for the mended patch,
   as it did for the earlier two-change patch;
   the last-thread condition is in the loaded exit handler and not in that map's type.

How it is undone:
the previous package file is kept,
and `sudo pacman --upgrade` of it followed by `sudo systemctl restart opensnitchd.service` puts the stock object back.
The module record keeps the same rollback for the previous rebuild
(`~/aur/packages-kept-for-rollback/`).
A kernel upgrade leaves the module stale until it is rebuilt,
which the module record says no installed helper does.

What an install does not mend:
the failed-`execve` path,
which this patch does not touch,
and the prompts for programs that only start connectors (`make`,
`sudo`,
`xargs`,
the service manager),
which are the owner's rules to write.

## The mended patch installed on the workstation: 2026-12-19T16:58:51-05:00

Done by the coordinating session,
after the owner chose "Install the mended patch (Recommended)"
(`doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`,
section "Six answers on the open work outside the hold").

- The recipe in `~/aur/opensnitch-ebpf-module-git` is release 3,
  kept beside the recipe as it stood in `PKGBUILD.before-the-mended-patch-of-2026-12-19`.
  Its `0002` is this record's patch file,
  copied as `0002-The-table-of-programs-evicts-is-keyed-by-process-and-ends-an-entry-at-the-last-thread.patch`
  and checked by its SHA-256 in the recipe.
- The running kernel was 7.3.8,
  whose header folder the upgrade to 7.3.9 had already removed,
  so the build read the 7.3.9 headers the next boot runs.
  The recipe's `build()` takes them from `OPENSNITCH_KERNEL_BUILD_DIR` when that is set,
  and otherwise from the running kernel's folder as before.
- The build's control held:
  `opensnitch.o` and `opensnitch-dns.o`,
  which the patch does not touch,
  came out byte for byte as the installed ones,
  and only `opensnitch-procs.o` changed.
- `sudo pacman --upgrade` installed `opensnitch-ebpf-module-git 1.8.0.r224.a1353848-3`,
  and the daemon restarted at 16:58:51 and was active eight seconds later.
  `bpftool map show name execMap` printed `lru_hash`,
  `max_entries 1024` before and after,
  as expected,
  since the mended condition is in the loaded exit handler and not in the map's type.
  The daemon's log held ten lines from the restart on,
  none naming an error or a kernel program,
  and an HTTPS listing of a GitHub repository answered after the restart.
- The way back is the release 2 package file in the same folder,
  installed with `sudo pacman --upgrade` and followed by a restart of the daemon.

The public reproduction carries the mended patch since commit `6cacdc920e6e92b7a29708117e7ef614cc2d436f`,
pushed on 2026-12-19T21:53Z,
and its first run with it,
[run 50544995474](https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/50544995474),
ended as designed:
the stock `v1.8.0` job judged the child as something else on 10 of 10 full-table tries at 1024 entries
and failed on the step "Assert that the child is judged as itself",
and the patched `v1.8.0` job judged it on 0 of 10 and passed it at 793 entries.
Its second run with the mended patch,
[run 50549518546](https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/50549518546),
at commit `ea06b7894c2a3ad3f2482644507b7b8d697ce240`,
ended the same way:
the stock job failed on the asserting step at 10 of 10 full-table tries at 1024 entries,
and the patched job passed at 0 of 10 with 618 entries in its `lru_hash` table.

## Installed on the workstation: 2026-11-30T15:36:12-05:00

Unapproved and non-final.
This section records the earlier two-change patch installed on 2026-11-30.
On 2026-12-19 it was replaced by the mended patch,
as the section before this one says;
the earlier patch's SHA-256 was `ccc229a0e0dffaa0d992ce8ef4ed209bb3ab0ce4db9901cbac2adf8c14905efb`.
Done by the coordinating session,
after the owner chose "Build here,
show,
install (Recommended)"
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "The firewall's patched kernel program goes onto the workstation").

### What was built

The recipe in `~/aur/opensnitch-ebpf-module-git` was changed in place,
with the recipe as it stood kept beside it as `PKGBUILD.before-the-program-table-patch-of-2026-11-30`:

- `pkgrel` is 2,
  so the patched build and the build without the patch are two package files side by side.
- The source is pinned to `a1353848ba1b660320e90cefea782c3fba272c00`,
  the commit the installed daemon was built from,
  so a rebuild cannot move the kernel programs to a newer source than the daemon's.
- The patch of this record at that time,
  the earlier two-change patch,
  is the recipe's `0002`,
  applied in `prepare()` and checked by its SHA-256,
  `ccc229a0e0dffaa0d992ce8ef4ed209bb3ab0ce4db9901cbac2adf8c14905efb`.

The first `makepkg` failed before it built anything.
The session's `PATH` begins with this repository's Git wrapper,
and the wrapper refused the forced checkout that `makepkg` makes in its own fresh clone
(`linked-worktree-only/linked-worktree-required`;
issue 6790).
The second run had the system's own `PATH` and built
`opensnitch-ebpf-module-git 1.8.0.r224.a1353848-2` against the headers of kernel `7.3.6-3-cachyos`
with `clang` and `llc` 22.1.8.

The control for the build is the two kernel programs the patch does not touch:
both came out byte for byte as the installed ones.

```text
sha256 of the objects under /usr/lib/opensnitchd/ebpf, installed before and built now
opensnitch-dns.o    78b14c1390c6c502b7d12988baa7298ff6154fc1830919a154c0d3ef0e12b582  before and built
opensnitch.o        6e0f5da21973dd25a87e7a8c9d460bba0e9606e9c07b2178838160406a31ec9e  before and built
opensnitch-procs.o  a1d289a0077d57731a32da223855e460f567d167e0862e8399f2815fa5735c45  before
opensnitch-procs.o  7172af4708ad02dee55c418a1781f5edaffd7cccf1bdec0ea1a28b31efea3038  built
```

### What was installed and what it showed

- The package was installed with `sudo pacman --upgrade` and the daemon restarted at 2026-11-30T15:36:12-05:00.
- Before:
  `hash  name execMap`,
  `max_entries 1024`,
  `memlock 9859456B`.
  After:
  `lru_hash  name execMap`,
  `max_entries 1024`,
  `memlock 9560960B`,
  the figure the rented machine gave for the same table type.
- Five programs were started one after another and each looked up under its process id once it had become its own program:
  five of five were found.
  The control was process 1,
  which started before the daemon did:
  not found,
  so the lookup can show a miss.
- The daemon's log,
  from the restart to 44 seconds after it,
  holds ten lines:
  the signal that ended the old daemon,
  two warnings of the old daemon's queue closing by timeout,
  the start of the log,
  and the UI connecting.
  No line names a kernel program or an error after the start.
- A Git listing over https answered,
  and the daemon added no deny rule in that time.

### What changed beside the package

The watch that restarted the daemon when new programs found no place in the table is stopped.
It looked a program up under its thread and process id together,
and the patched table is keyed by the process id alone,
so the watch would have read every program as without a place and restarted the daemon for nothing.
A table that drops its least recently used entry refuses no insert,
which was what the watch existed to catch.

`systemctl` printed,
at the restart,
that `opensnitchd.service`'s unit file changed on disk and asked for a reload.
The package installed here holds no unit file,
and no reload was run.

### The way back

The build without the patch is the release 1 package file in the same recipe folder.
Installing it with `sudo pacman --upgrade` and restarting the daemon puts the earlier table back;
the watch would then be started again from its script.

### What this does not show

- The fault was not provoked on the workstation,
  with or without the patch:
  that needs a reject rule on a probe's parent,
  and the firewall's own rules were left as they are.
  The counts of the fault and of the patch are the rented machine's.
- A live program whose entry the table dropped was not observed.
- The installed build holds the earlier two-change patch,
  which deletes a live process's entry when any of its threads exits;
  the mended patch's last-thread condition is not in it.
- The patch lasts until the package is rebuilt from another recipe.
  An update of the upstream source,
  or a rebuild after a kernel update made from the unchanged AUR recipe,
  puts the unpatched program back.
  A rebuild from this recipe folder keeps it.

## What does not work

- Allowing only the program that connects.
  `ssh` was allowed the whole time and `scp` was still asked about.
- An allow rule for `virtqemud`.
  None was written:
  the prompts came from a round that started guests on this machine,
  which rounds here do not do,
  and the round was told to stop.
- Reproducing the earlier image on demand,
  on 2026-11-30 from 13:45 to 13:47 with 22 GiB of memory available.
  `git ls-remote https://github.com/git/git.git HEAD` answered 60 of 60 times,
  then 30 of 30 with 1.44 MB of padding in the environment.
  The table was not refusing inserts at that time,
  so those probes could not show the effect and clear nothing.
  With the table full but a bare `execve` this round measured the same nothing:
  0 of 21 tries,
  even with four processors spinning.
  Widening the `execve` is what made the fault appear.
- Answering from the session after the fact.
  A prompt lasts thirty seconds,
  and the session was out of its usage limits from about 10:25 to 12:35 that day.
- Counting the table with a `jq` expression that adds the key's bytes.
  `jq`'s `+` joins the hex strings bpftool prints,
  so the count command wrote one endless line,
  269 MB of it per count and 13.7 GB of key table once,
  and filled the rented machine's disk to 21 percent.
  The count is now taken in Python from the same JSON.
- Reading the table's keys on the workstation.
  That needs root,
  which a round here does not take,
  so which of the workstation's programs exec from a thread was not read.
- Building the kernel programs with the Makefile's own `KERNEL_VER` on an image
  whose newest installed kernel is not the running one.
  It silently builds against another kernel's headers,
  which is the same class of mistake the module record is about.

## What is open

- Whether the workstation's own stale entries are the entries of programs that exec from a thread,
  which needs one look at its table's keys as root.
- The task-side form of `ends_thread_group` on a kernel before `6.16` was compiled in the matrix's `6.0` cells and never loaded;
  no kernel before `6.16` was booted.
- A test in the repository for the key's two halves.
  The probe and its `table-count.py` now live at `doc/troubleshooting/opensnitch-program-table-probe/`,
  so the counter has a home;
  what is still open is a test of the daemon's or the kernel program's own,
  which is what issue 6787 asks the tool for.
- The failed-`execve` path.
  The first round measured it and did not change it.
  The smallest change for it is one line in the daemon that ignores an event
  whose `ret_code` is not 0,
  and that is a change to a stated design
  ([opensnitch#1315][issue-1315]),
  so it is the owner's to put and upstream's to accept.
- The daemon's event queue.
  With `QueueEventsSize` 0 an event is dropped when no worker is waiting,
  and a size of a few thousand would make the successful `execve`'s event much harder to drop.
  Nothing was measured for it.
- Whether pushes are still refused with the port 443 rule in place:
  count the commit service's `unable to access` lines after 2026-11-30T14:03:07-05:00.
- A watch writes the table's fill to disk every five minutes
  (unit `watch-opensnitch-program-table-fill-2026-11-30`),
  so the next refused push can be set beside the table's state at that minute.
- Give the check a home in the tool,
  and not only beside this record.
  `package/wg/cli-quicker` owns the generated allow rules and already inspects the rules folder;
  issue 6787 asks for a subcommand that takes program paths and prints the daemon's answer for each.
  The probe the second round kept beside this record is the measurement such a subcommand would be tested against,
  not the subcommand itself.
- Before any hand-out of rounds,
  run that check over the programs the rounds' briefs name,
  and add what is missing first.
- A watch that outlives the session writes each new deny answer to disk
  (unit `watch-opensnitch-deny-answers-2026-11-30`).

## Upstream filing decision

Nothing was filed,
commented or opened as a pull request,
by the earlier rounds of this record.
On 2026-12-19 the owner answered "File issue and pull request",
and the ninth round prepared the issue and pull request texts beside this record
and a branch in the fork `Aquaticat/opensnitch`,
without opening either on the upstream tracker;
section `Filing prepared on 2026-12-19` records what was prepared and checked.

This section walks each item the troubleshooting skill asks for,
and the readiness list says which items ran and which did not.
The paragraph on the risk to the poster stands,
and filing is the owner's decision,
which the owner made on 2026-12-19.

### `.out-of-scope/` and the duplicate search

`.out-of-scope/` was read on 2026-11-30:
eleven entries (`bun-install.md`,
`cargo-workspace.md`,
`claude-code-upstream-bugs.md`,
`codex-harness.md`,
`jsr.md`,
`lightningcss.md`,
`low-impact-typescript-formatting.md`,
`module-es-monolith.md`,
`pi-gpt55-long-context.md`,
`terminal-title-fork-parity-tests.md`,
`typescript-project-references.md`),
and `grep -ril opensnitch` over them returns nothing.
No exemption covers OpenSnitch,
eBPF or nftables.

Searched on 2026-11-30 between 14:41 and 14:55 (-05:00) against `evilsocket/opensnitch`,
with `gh search issues` and `gh search prs`,
open and closed,
`--limit 20` to 30:

- issues,
  open:
  `execMap` 1 (#1481),
  `execMap full` 0,
  `max_entries 1024` 0,
  `wrong process path fork exec` 0,
  `parent process path instead of child` 0,
  `sched_process_exit execMap` 0,
  `scp ssh process path` 0,
  `git-remote-https` 2,
  neither about this.
- issues,
  closed:
  `execMap` 1 (#1315),
  `execve` 7,
  of which #1315 and #736 are near-misses,
  `process path` 20,
  of which #1369 is the nearest,
  `full table` 0 and `table full` 0.
- pull requests,
  open and closed:
  `execMap`,
  `opensnitch-procs`,
  `ebpf_prog` and `map` each returned nothing that names the table.

Read in full:

- [opensnitch#1315][issue-1315] (closed 2025-04-27) is the same ground.
  The reporter saw a wrong user and a wrong process on 1.7.0-rc.2.
  A maintainer reproduced it,
  traced the wrong user to the connection cache and shipped a fix.
  A commenter's debug log shows one event per `PATH` directory tried;
  the maintainer answered that those are expected and explained why they are wanted
  (quoted in "A second path to the same wrong answer").
  Nobody in the thread reports a table that was read as full;
  one commenter suspected a full map and saw maps close to it,
  which map is not stated,
  and nobody names the table's key.
- [opensnitch#1369](https://github.com/evilsocket/opensnitch/issues/1369)
  (closed 2025-06-13) is about `/bin/xbrlapi` versus `/usr/bin/xbrlapi`,
  which is a path-resolution complaint,
  and was closed as a duplicate of #1315.
- [opensnitch#1481](https://github.com/evilsocket/opensnitch/issues/1481) is the
  kernel program failing to load on Debian trixie,
  and names `execMap` only in a log line.

The thread that would decide the shape of any report:
[opensnitch#1526][issue-1526],
`[Bug Report] Incorrect process detected`,
open,
opened 2026-02-08,
labelled `bug`,
no assignee,
12 comments,
the last on 2026-10-31 and the newest maintainer comment on 2026-03-02.
A second pass of 2026-12-01 turned it up with a query the earlier searches did not use,
and what it holds,
and why it is a near match whose direction is not shown,
is under "The threads a second pass found,
and this round read".
The owner chose a new issue with a pull request beside it on 2026-12-19;
the duplicate search is above,
and the new issue names #1526 as a related open thread.

What no thread holds:
the table's key being the thread group's id and the thread's id together,
the exit tracepoint looking up a key that was never stored,
and a program's entry outliving it.

The same queries were run again on 2026-11-30 from 15:38:25 to 15:40:10 -05:00,
twelve strings on issues and on pull requests,
each in both states,
with `--limit 30`,
and each answer saved as JSON in this round's own logs:

- `execMap`:
  issues 1 open (#1481) and 1 closed (#1315);
  pull requests 0 and 0.
- `execMap full` and `max_entries 1024`:
  issues 0 and 0 each;
  pull requests 0 and 0 for the first,
  and 0 open and 1 closed for the second (#1024,
  read above,
  unrelated).
- `wrong process path fork exec` and `parent process path instead of child`:
  0 everywhere.
- `sched_process_exit execMap`,
  `scp ssh process path`:
  0 everywhere.
- `git-remote-https`:
  issues 2 open and 2 closed,
  none about the table;
  pull requests 0 open and 1 closed (#383,
  packaging).
- `execve`:
  issues 2 open and 7 closed;
  pull requests 0 open and 1 closed (#188,
  a probed function rename).
- `process path`:
  issues 8 open and 30 closed,
  the limit reached on the closed side;
  pull requests 1 open (#1606,
  a rule-data fix) and 0 closed.
- `full table` and `table full`:
  0 everywhere.
- `opensnitch-procs`:
  pull requests 0 open and 2 closed (#1422,
  #1498).
- `ebpf_prog`:
  pull requests 0 open and 6 closed (#397,
  #582,
  #1185,
  #1187,
  #1339,
  #1422).
- `map`:
  pull requests 2 open (#1711,
  #1699) and 5 closed (#306,
  #342,
  #1396,
  #1567,
  #1604).

No answer names the table's key or its exit tracepoint.

### Work in progress, on the day

Re-read on 2026-11-30 at 15:39:25 -05:00,
with the day's own queries:

- `gh pr list --repo evilsocket/opensnitch --state open --limit 100` with its files answered 46 open pull requests,
  and none of them touches a file under `ebpf_prog/`:
  `jq '.[] | select([.files[].path] | any(startswith("ebpf_prog")))'` names none.
- Open pull requests whose titles name this ground:
  #1707 (`procmon: build the exec-time process once`),
  #1714 (`ui: add a per-process instanceId to ClientConfig`),
  #1699 (`loggers: don't send the process environment in json events by default`),
  #1672 (`nftables: fixed QueueBypass for system rules`) and
  #1513 (`Match by full command by default for high-risk executables`).
  #1707 is the nearest,
  and it is about the cost of building a process on every exec event in `proc` mode;
  its body says the `ebpf` exec path and the events cache are untouched.
- The last commit touching `ebpf_prog/opensnitch-procs.c` is still `41525b83` of
  2026-02-17 (`notify new execs on !x86_64 archs`),
  and `master`'s head is `a1353848` of 2026-07-27,
  so the installed build holds the current code.
- No assignee and no claim of work on the table's key was found in any thread read.

#### Re-read on 2026-12-19

The searches of 2026-11-30 and 2026-12-01 were run again on 2026-12-19,
with `gh search issues` and `gh search prs`,
`--limit 100`,
open and closed for each string,
the seventeen issue strings of the two passes plus `LRU`,
`pid_tgid`,
`thread group`,
`group_dead` and `exit tracepoint`.
No answer names the table's key or its exit tracepoint.
The counts equal those recorded in section `Work in progress, on the day`,
except:
`process path` closed answers 34 (the earlier 30 was its `--limit` cap),
open pull requests answer 47 rather than 46,
and `LRU` issues closed answers 3 (#680,
#46 and #297),
all old and unrelated.
The other answers:
`execMap` issues open 1 (#1481) and closed 1 (#1315);
`git-remote-https` issues 2 and 2 (#1142,
#832,
#1140,
#552) and pull requests 0 and 1 (#383);
`execve` issues 2 and 7 and pull requests 0 and 1 (#188);
`process path` issues open 8 and pull requests open 1 (#1606);
`QueueEventsSize` issues 2 and 2 (#1526,
#1453,
#1529,
#1462);
`incorrect process` 1 and 0 (#1526);
`child process` 1 and 5 (#406,
#434,
#1066,
#1315,
#323,
#343);
`thread` issues 9 and 41;
`opensnitch-procs` pull requests 0 and 2 (#1422,
#1498);
`ebpf_prog` pull requests 0 and 6;
`map` pull requests 2 and 5 (#1711,
#1699,
#1604,
#1396,
#1567,
#306,
#342);
`max_entries 1024` pull requests 0 and 1 (#1024);
every other issue and pull-request query answers 0 in both states.

Issues and pull requests created or updated since 2026-12-01T13:00Z were read:
#1716 (updated 2026-12-09,
eBPF logs only),
#1722 (netlink KillSocket),
#1723 (user.name rules),
#1724 (pull request,
UI files only),
#1725 (Arch tutorial) and #1726 (UI domain-list crashes);
none mentions `execMap`,
incorrect or wrong process,
or fork in its body or comments.
#1526 is unchanged:
12 comments,
last updated 2026-10-31,
no assignee.

The work-in-progress check on 2026-12-19:
47 open pull requests stood at 2026-12-19T22:24Z,
and reading every one's files names none of `ebpf_prog/opensnitch-procs.c`,
`ebpf_prog/common.h`,
`daemon/procmon/ebpf/events.go`,
`daemon/procmon/ebpf/find.go`
or `daemon/procmon/cache_events.go`;
#1345 touches `daemon/procmon/ebpf/utils.go` and `daemon/procmon/cache_events_test.go` only among those folders,
and #1724 is UI only.
`master`'s head is still `a1353848` of 2026-07-26,
the last commit touching `ebpf_prog/opensnitch-procs.c` is still `41525b83` of 2026-02-17,
and none of the eleven upstream branches has a newer commit on that file.
No upstream branch or fork names this symptom:
the three forks pushed since 2026-11-30 are `pierretokns/opensnitch` (2026-11-30),
`Manoj7ar/opensnitch` (2026-12-11) and `franzos/opensnitch` (2026-12-16);
all three carry the same `ebpf_prog/opensnitch-procs.c` blob `bcdb56f` as upstream,
the first two are identical to `a1353848`,
and `franzos` is three commits ahead for Guix store path aliasing,
touching `daemon/procmon/ebpf/find.go` and `daemon/procmon/cache_events.go` among others
and nothing of the table key or exit tracepoint.

The trust search on 2026-12-19 again finds no `CONTRIBUTING`,
`VOUCHED` or `VOUCHED.td` file,
`.github` holds `FUNDING.yml`,
`ISSUE_TEMPLATE` and `workflows`,
and `gh search code --repo evilsocket/opensnitch vouch` answers nothing;
no AI-assistance policy was found.

#### Re-read before filing on 2026-12-19

After the owner's answer and before writing the filing texts,
the same four searches were run again on 2026-12-19
against `evilsocket/opensnitch` at `a1353848`,
with `gh search issues` and `gh search prs`,
open and closed,
`--limit 100`:
`execMap`,
`execMap full`,
`max_entries 1024`,
`wrong process path fork exec`,
`parent process path instead of child`,
`sched_process_exit execMap`,
`scp ssh process path`,
`git-remote-https`,
`execve`,
`process path`,
`full table`,
`table full`,
`opensnitch-procs`,
`ebpf_prog`,
`map`,
`QueueEventsSize`,
`incorrect process`,
`child process`,
`thread`,
`LRU`,
`pid_tgid`,
`thread group`,
`group_dead`,
`exit tracepoint` and
`forked child`.
The counts match the re-read earlier on 2026-12-19:
`execMap` issues open 1 (#1481) and closed 1 (#1315);
`git-remote-https` issues 2 and 2 and pull requests 0 and 1 (#383);
`execve` issues 2 and 7 and pull requests 0 and 1 (#188);
`process path` issues 8 and 34 and pull requests open 1 (#1606);
`child process` issues 1 and 5 and pull requests open 1 (#1708);
`thread` issues 9 and 41 and pull requests 3 (#1707,
#1708 and #1019) and 6;
`opensnitch-procs` pull requests 0 and 2 (#1422 and #1498);
`ebpf_prog` pull requests 0 and 6;
`map` pull requests 2 (#1711 and #1699) and 5;
`max_entries 1024` pull requests 0 and 1 (#1024);
`LRU` issues closed 3 (#680,
#46 and #297) and pull requests 0 and 0;
`QueueEventsSize` issues 2 and 2;
`incorrect process` issues 1 and 0;
`full table`,
`table full`,
`pid_tgid`,
`thread group`,
`group_dead`,
`exit tracepoint` and
`forked child` answer 0 in both states on issues and pull requests;
no answer names the table's key or its exit tracepoint.
No issue or pull request was created or updated since 2026-12-19T00:00Z;
the newest updated pull request is #1724 of 2026-12-11.
The work-in-progress check found 47 open pull requests,
and the files of every one name none of
`ebpf_prog/opensnitch-procs.c`,
`ebpf_prog/common.h`,
`daemon/procmon/ebpf/events.go`,
`daemon/procmon/ebpf/find.go`
or `daemon/procmon/cache_events.go`.
`master` is still `a1353848` of 2026-07-26,
the last commit touching `ebpf_prog/opensnitch-procs.c` is still `41525b83` of 2026-02-17,
no upstream branch differs on that file,
and the only new fork is `Aquaticat/opensnitch`,
created for this filing;
the earlier forks `Manoj7ar/opensnitch` and `franzos/opensnitch` carry no change of this kind.
The trust check again finds no `CONTRIBUTING`,
`VOUCHED`,
pull-request template or trust workflow in the repository,
and `gh search code --repo evilsocket/opensnitch vouch` answers nothing.

### Prior art read in full, on the day

The pull requests the earlier searches returned were read in full,
body and comments,
on 2026-11-30 between 15:39 and 15:45 -05:00:
#397,
#342,
#1185,
#1187,
#1339,
#582,
#1567,
#1604,
#306,
#383 and #1024,
which are merged or closed,
and #1422,
#1396 and #1498,
which are closed.
What each adds to this record:

- [opensnitch#1422][pr-1422] (closed 2026-08-20) rebuilt `ebpf_prog` for CO-RE and touched `opensnitch-procs.c`.
  The maintainer's answer is the closest thing on the tracker to a stated policy
  for this file:
  > Unless the PR adds new interesting functionality or solves an issue,
  > I'm usually reluctant to change things just because.

  He then tested it across eleven kernels and architectures and reported failures on i386 and aarch64;
  the pull request was closed on 2026-08-20.
  So a change here is weighed by what it fixes,
  which is what this record's draft claims and measures,
  and it is expected to keep every architecture building.
- [opensnitch#1396][pr-1396] (closed 2026-08-05) added a `process.parent.command` operand,
  which is the same ground as a child judged as its parent.
  Its author closed it himself,
  after writing
  > I'm tired of AI slop and the sense of your action really escapes me.

  and
  > Closing as it only seems to attract low quality contributions.

  That is a contributor's judgement of one reply,
  not a maintainer's policy and not a maintainer's decision on the code,
  and it is the only sign of friction about AI assistance found anywhere in the tracker.
- [opensnitch#1498][pr-1498] (closed 2026-01-04) was generated with Claude Code and says so in its body.
  The maintainer closed it with one line,
  > This is the actual expected behaviour.

  which is a decision about the change and says nothing against the assistance.
- #1604 (merged 2026-07-08) carries a section it calls "Commentary from Fable 5" and was merged after review,
  so a contribution with AI commentary in its body has been merged here.
- #397,
  #342,
  #582,
  #306 and #383 are the eBPF monitor and the process cache growing up:
  the table,
  the cache of processes and the DNS hook arrived through them.
  None of them touches the table's key or its exit tracepoint.
- #1185,
  #1187 and #1339 changed `ebpf_prog`'s Makefile and its BPF headers only.
- #1567,
  #1604 and #1498 are rule loading,
  a data race and the UI.
- #383 loosened the GUI's `grpcio-tools` requirement and is the packaging.
- #1024 is a beginner's pull request that committed a vendor folder and was closed.

What no thread holds,
still:
the table's key being the thread group's id and the thread's id together,
the exit tracepoint looking up a key that was never stored,
and a program's entry outliving it.

#### The threads a second pass found, and this round read

Read on 2026-12-01 by this round from the tracker itself,
after a second pass of the same day named them:

- [opensnitch#1526][issue-1526],
  `[Bug Report] Incorrect process detected`,
  opened 2026-02-08,
  open,
  labelled `bug`,
  no assignee,
  12 comments,
  the last on 2026-10-31.
  It holds reports of several different mismatches.
  The maintainer's three comments ask for a debug log at `LogLevel` -1,
  on 2026-02-08,
  2026-02-10 and 2026-03-02,
  and one commenter (2026-08-04) gives a different cause on `v1.8.0`:
  a process left out of its own tree,
  with a fix on `master` in `42600fc163`.
  Another (2026-10-31) reports a connection shown as `/snap/snapd/28254/usr/lib/snapd/snapd`
  whose command line is `systemd-executor --deserialize ...`,
  for Thunderbird's mail fetch,
  intermittent:
  a path and a command line that are not the same program,
  which is the shape this record's fault produces,
  and its direction is not shown there,
  because the program that connected is neither the path's nor the command line's.
  So #1526 is a near match that the duplicate rule cannot decide from what is written in it,
  and the choice between a comment there and a new issue of its own is not made by this record.
- [opensnitch#736][issue-736],
  closed 2022-12-19,
  read here for the maintainer's stated reason,
  in comment 1241210645:
  fork is not intercepted,
  so a child whose exec event was not received is read from `/proc/<pid>` at its connection.
  That is a different mechanism from this record's,
  where the exec event is received and then stored under the parent's image,
  and the draft cites the comment and says so in one sentence.
- The comment 2825052460 on [opensnitch#1315][issue-1315]
  says the commenter did not observe a full map by hand and saw some close to it,
  which map is not stated,
  so no sentence here may say that nobody reported a table near full.

The queries a second pass of 2026-12-01 ran over this tracker,
and this round ran again from 2026-12-01T07:42:06-05:00,
with `gh search issues --repo evilsocket/opensnitch --limit 100`,
one query at a time in each state:

- `QueueEventsSize`:
  open 2 (#1526 and #1453) and closed 2 (#1529 and #1462).
- `incorrect process`:
  open 1 (#1526) and closed 0.
- `child process`:
  open 1 (#406) and closed 5 (#434,
  #1066,
  #1315,
  #323 and #343).
- `forked child`:
  open 0 and closed 0.
- `thread`:
  open 9 (#1717,
  #1676,
  #1654,
  #1568,
  #1706,
  #485,
  #66,
  #1142 and #774) and closed 41,
  the limit reached on the closed side.

The first of them is how #1526 turned up;
none of them names the table's key or its exit tracepoint,
and the threads they return that were read are the ones above.
What the earlier searches of 2026-11-30 left out is the whole of these five strings.

The work-in-progress check of 2026-12-01 was run again here.
Forty-six open pull requests stood at 2026-12-01T07:58:35-05:00,
and the files of every one of them were read
(`gh api repos/evilsocket/opensnitch/pulls/<n>/files`):
none touches `ebpf_prog/opensnitch-procs.c`,
`ebpf_prog/common.h`,
`daemon/procmon/ebpf/events.go`,
`daemon/procmon/ebpf/find.go`
or `daemon/procmon/cache_events.go`.
No assignee is set on #1526,
#406,
#1643,
#1706 or #1722,
so no thread read claims the work either.

[issue-1526]: https://github.com/evilsocket/opensnitch/issues/1526
[issue-736]: https://github.com/evilsocket/opensnitch/issues/736

[pr-1422]: https://github.com/evilsocket/opensnitch/pull/1422
[pr-1396]: https://github.com/evilsocket/opensnitch/pull/1396
[pr-1498]: https://github.com/evilsocket/opensnitch/pull/1498

### What automation does to a new issue, and to a pull request

The three workflow files were read on 2026-11-30,
whole:
`.github/workflows/build_ebpf_modules.yml`,
`go.yml` and `generic_validations.yml`.

A new issue sets off nothing.
None of the three has an `issues:` trigger,
and `.github` holds no bot configuration at all:
the folder is `FUNDING.yml`,
`ISSUE_TEMPLATE` and `workflows`,
with no `CODEOWNERS`,
no `dependabot.yml` and no triage,
labeler,
stale or trust-list workflow.
The `bug` label comes from the issue form's own front matter,
and the form asks for the version,
the distribution,
the window manager and `uname -a`,
with the reproduction steps in a numbered list.
So nothing closes,
labels or holds an issue by itself,
and the only thing a poster must do is fill the form.

A pull request sets off these:

- `build_ebpf_modules.yml` when a path it touches is `ebpf_prog/*`.
  Three jobs run on `ubuntu-22.04`,
  one per matrix row `v1.7.2`,
  `v1.8.0` and `master`,
  with kernel `6.0`.
  Each row checks out `ref: ${{ matrix.tag }}`,
  so a pull request that changes `ebpf_prog/opensnitch-procs.c` starts three builds of the tags and the branch,
  and not one of them builds the pull request's own commit.
  That is read from the workflow file;
  no pull request was opened to watch it.
- `go.yml` when a path it touches is `daemon/**`:
  Go 1.23.0,
  the daemon built and,
  with `PRIVILEGED_TESTS=1 NETLINK_TESTS=1`,
  `go test ./...`.
  A change to `ebpf_prog/` alone does not start it.
- `generic_validations.yml` when a path it touches is `ui/resources/*`:
  `desktop-file-validate` and `appstreamcli validate`.

So the patch this record keeps would start the eBPF build only,
and that build would compile the tags rather than the patch.
A pull request carrying it would need a run of the reproduction of its own,
which is what the public repository's workflow is for:
it starts on a push and on a manual dispatch,
so a person can run it on a branch of theirs and link the run.

### Trust and blocklist search

On 2026-11-30,
against `a1353848`:
the root tree holds no `CONTRIBUTING`,
`VOUCHED` or similar file;
`.github` holds `FUNDING.yml`,
`ISSUE_TEMPLATE` and `workflows`;
`gh search code --repo evilsocket/opensnitch vouch` answered nothing;
the issue templates are `bug_report.md`,
`feature-request.md` and `config.yml`;
no AI-assistance policy was found.
`gh api repos/evilsocket/opensnitch` on the same day names the repository not archived,
with issues open and `master` its default branch.
The nearest thing to a rule about who may post is #1396,
recorded in section `Trust and blocklist search`,
and it is a contributor's opinion and not a policy.
Absence of a policy is not a welcome.
Check the live repository again on the day of any posting.
Re-checked on 2026-12-19 before the filing texts were written,
against `a1353848`:
the root tree holds no `CONTRIBUTING`,
`VOUCHED` or similar file;
`.github` holds `FUNDING.yml`,
`ISSUE_TEMPLATE` and `workflows`,
with no pull-request template,
nothing at `CONTRIBUTING.md`,
`CODE_OF_CONDUCT.md`,
`CODEOWNERS` or `dependabot.yml`,
no changeset rule and no disclosure footer;
the three issue templates are unchanged;
`gh search code --repo evilsocket/opensnitch vouch` answered nothing;
and no AI-assistance policy was found.

### The six constraints

1.  Is it really upstream's fault?
    Yes for the key.
    The kernel program keys the table with two different ids for the same process,
    and the exit tracepoint reads only one of them;
    the result is an entry that no command removes.
    The failed-`execve` events are a stated choice,
    so for that path the fault is in how a stored event can overwrite a newer one,
    not in the events existing.
    The event queue's size is a shipped default,
    not a bug in itself.
2.  Can upstream fix it?
    Yes:
    a key helper and its four uses,
    a table type that is one word,
    and one exit condition with a tracepoint form and a task form.
    None is architectural.
3.  Are they supporting this use case?
    Yes.
    The kernel program exists to name a connection's program,
    the daemon stores what it finds under the process id,
    and the rules are asked about that path.
    A table that fills with programs that have ended defeats the program's own purpose.
4.  Would the repo welcome our contribution?
    No rule against it was found,
    and no policy for or against AI assistance.
    There is no contributing file,
    no pull-request template and no trust list.
5.  Will they likely fix it?
    Unknown,
    which does not fail the constraint.
    The maintainer's own comment shows they weighed these events for cost before,
    and a table that fills is a cost of the same kind.
    The last commit on the file is nine months before the installed build.
6.  Is there a prototype?
    Yes.
    The patch beside this record was built at `a1353848` on a machine of its own,
    installed as the daemon's kernel program,
    and run against the same probe that showed the fault:
    0 of 21 wrong in three shapes against 20 of 21 with the stock object,
    and 2 entries left by 1100 threaded programs against 1024.
    Its mended form was built in 63 of the 72 cells of upstream's build matrix,
    across three refs,
    three variants and eight processor cells;
    the nine `loongarch64` cells did not build,
    and the nine `i386` cells built against a 32-bit tree;
    it was measured in four shapes on `master` and `v1.8.0`,
    where it kept a live process's entry and delivered the exec event of a thread's `execve`.

### The draft's steps, run as written, and the seven corrections

Run on 2026-11-30 from 20:58Z on the second round's machine,
made clean for it:
the two programs and the two rules at the draft's own paths under `/tmp/probe`,
one daemon started for it,
and nothing else of the probe running.
Every numbered step was done as the draft words it,
and each command the draft does not carry was invented to get past it.
The transcript is `draft-as-written.out` in this round's own logs.

What the run showed:

- Step 1's build worked with the commands this round supplies,
  and the daemon came up with `-debug` and the rules read from `/tmp/probe/rules`.
- Step 2's own command,
  `bpftool map dump name execMap | jq length`,
  printed `1024` and exited 0.
  On this image `bpftool` 7.7.0 prints JSON by default,
  so the draft's command stays as written,
  and `bpftool --json map dump name execMap | jq 'length'` printed the same number.
- Step 3 gave what the draft predicts:
  `parent: forked child pid 49763`,
  `connect failed: errno 103 (Software caused connection abort)`,
  and the daemon's own lines held `[eBPF exec event] ... /tmp/probe/parent -> [/tmp/probe/child 18080]` for that child's process id.
- Step 5 gave the other half:
  `connect ok`,
  and the daemon stored `/tmp/probe/child` and answered with `20-allow-child`.

The seven gaps,
and what the draft says now:

1.  Step 1 carried no build command for the daemon and none for the kernel programs.
    Now:
    `cd proto && make ../daemon/ui/protocol/ui.pb.go`,
    `cd daemon && go build -o opensnitchd .`,
    and the `ebpf_prog` build with `KERNEL_VER`,
    `KERNEL_DIR` and `KERNEL_HEADERS` taken from `uname -r`,
    then the three objects installed under `/usr/lib/opensnitchd/ebpf/`.
2.  Step 1 carried no rule files,
    only their names and the programs they name.
    Now:
    the two files are given in full.
3.  Step 1 carried no daemon command.
    Now:
    `opensnitchd -debug -rules-path /tmp/probe/rules`,
    with the daemon's own configuration file and `Internal.FlushConnsOnStart` false so that starting it ends no open
    connection,
    and with no UI connected so that the daemon's own `DefaultAction` allow decides whatever no rule matches.
4.  Step 2 carried no command that starts the 1100 programs,
    and no wait.
    Now:
    `for _ in $(seq 1 1100); do /usr/bin/sleep 3600 & done`,
    then a wait,
    and then the count.
5.  Step 3 carried no source for the program that forks and none for the child.
    Now:
    the draft carries both,
    which is the only way the widened `execve` and the cold file can be reproduced by someone else.
6.  Step 3 carried no listener,
    and a connect with no listener is `ECONNREFUSED` whatever the daemon judges.
    Now:
    the draft carries the listener.
7.  Step 5 said "Empty the table" and carried no command that does it.
    Now:
    it says that ending the 1100 programs is what empties it,
    gives `pkill --full 'sleep 3600'`,
    and says the table then holds the few entries the run's own commands left.

The corrected steps are one script,
`doc/troubleshooting/opensnitch-program-table-probe/scripts/reproduce-on-a-clean-machine.sh`,
and were run again from it on the same machine.
It has since moved,
on 2026-11-30,
to `doc/troubleshooting/opensnitch-forked-child-judged-as-its-parent-reproduction/scripts/reproduce-on-a-clean-machine.sh`,
where it runs `build.sh` and then `assert.sh`:

- against the commit's stock kernel program,
  at 21:01:26Z:
  `connect failed: errno 103`,
  `[eBPF exec event] ... /tmp/probe/parent -> [/tmp/probe/child 18080]`,
  `✘ /tmp/probe/parent -> 35958:127.0.0.1 => 127.0.0.1:18080, mark: 0 (10-reject-parent)`,
  and the script exited 1.
- against the release's patched kernel program,
  at 21:01:43Z,
  with the table at 846 entries:
  `connect ok`,
  `[eBPF exec event] ... /tmp/probe/child -> [/tmp/probe/child 18080]`,
  `✔ /tmp/probe/child -> 47120:127.0.0.1 => 127.0.0.1:18080, mark: 0 (20-allow-child)`,
  and the script exited 0.

So the draft reproduces the fault on a clean machine with the stock kernel program,
and shows it absent with the patch,
which is what a maintainer would have to see.

### Readiness check

The items are the troubleshooting skill's own
(`.agents/skills/troubleshooting-doc/SKILL.md`,
"Readiness check before anyone files"),
re-walked on 2026-11-30 by the second round.
Each says what was run,
against what,
and what was observed;
an item that did not run says so.

1.  Reproduction on the latest release and on every other maintained line.
    Run on 2026-11-30 on `v1.8.0`,
    and run again on 2026-12-01 on `v1.7.2` and on `master` at `a1353848`,
    on rented machines and in runs of the public workflow.
    The release list was read,
    not recalled (`gh release list --repo evilsocket/opensnitch --limit 40` at 15:37:37 -05:00):
    `v1.8.0` is `Latest`.
    No 1.7 or 1.8 maintenance branch exists on the remote,
    so a release line here is a tag.
    `v1.8.0` was built and its four arms were run on it,
    stock and patched,
    and it shows the fault with its own kernel program and none with the patch ("The release's arms,
    and the commit's arms again").
    The four rented machines of "The two other lines,
    `v1.7.2` and `master` at `a1353848`,
    run on 2026-12-01" showed it on all 20 tries of their two `stock` arms
    and on none of the 20 of their two `patched` arms.

    The thirteen runs of the public workflow on 2026-12-01 are its runs on all three lines,
    each with ten tries in every job that reached the asserting step:

    - `v1.7.2`,
      runs 18,
      24 and 30:
      the `stock` job judged the child as something else on 2 of 10,
      3 of 10 and 0 of 10 tries,
      and the `patched` job on none of 30;
    - `master` at `a1353848`,
      runs 19,
      25 and 29:
      0 of 10,
      4 of 10 and 2 of 10 on the `stock` side,
      and none of 30 on the `patched` side;
      the twenty-fifth and the twenty-ninth are the first runs that reproduce the fault on `master`;
    - `v1.8.0`,
      runs 20 to 23 and 26 to 28:
      the `stock` job showed the fault on 5 of 10 tries in the twenty-sixth,
      4 in the twenty-eighth,
      and none in the twentieth and the twenty-seventh,
      and made no try in the twenty-first,
      the twenty-second and the twenty-third,
      whose `stock` jobs stopped in the setup step;
      the `patched` job made ten tries in six of those seven runs and none in the twentieth's,
      and judged the child as itself on every one of the 60.

    Counted over those thirteen runs,
    the `stock` job reached the asserting step in ten runs and showed the fault in six of them,
    on 20 of 100 tries:
    on `v1.7.2` in two of three runs and on 5 of 30 tries,
    on `master` in two of three and on 6 of 30,
    and on `v1.8.0` in two of four and on 9 of 40.
    The `patched` job reached that step in twelve runs and showed the fault on none of 120 tries.
    What each run showed,
    run by run,
    is in item 7.

    So the fault is shown on `v1.7.2`,
    on `v1.8.0` and on `master` at `a1353848`,
    each with the kernel program it ships,
    and no `patched` job of this workflow has shown it on any try.
    Not shown,
    and so not claimed:

    - `v1.7.1`,
      which was not built;
    - the `1.6.0` line,
      whose newest tag is `v1.6.8` and whose copy of the file differs,
      which was neither built nor run;
    - a rate another machine will meet:
      one `stock` arm per line on a rented machine showed the fault on every try it made,
      and a hosted `stock` job with ten tries showed the fault in six of ten runs,
      each of which reached the asserting step,
      which is a race and not a rate;
    - why the piped form of the setup step's question never misread on the forty starts of rented machines,
      which is not measured (item 7).
2.  Prior art read in the code the bug touches.
    Run on 2026-11-30.
    The searches were taken again at 15:39 -05:00 (`gh search issues` and `gh search prs`,
    open and closed,
    twelve query strings,
    each saved as JSON in this round's own logs),
    and every merged or closed pull request they returned was read in full,
    plus #1422,
    #1396 and #1498 by name ("Prior art read in full,
    on the day").
    The maintainer's stated reason on #1422 is quoted there.
    Read again on 2026-12-01,
    and found incomplete:
    #1526 and #736 were never read whole here,
    and #736's maintainer reason is not in the draft.
    Both were read whole on 2026-12-01 ("The threads a second pass found,
    and this round read"):
    #1526 is a near match whose direction is not shown,
    and #736's reason is that fork is not intercepted,
    which is a different mechanism from this record's.
    One sentence of the section named in section `Readiness check` was too strong and is corrected there:
    a commenter on #1315 did suspect a full map.
    So the draft now cites #1315,
    #736 and #1526 with permalinks,
    and argues for narrowing a behaviour rather than for an oversight.
3.  Fit the target's intake.
    Run on 2026-11-30.
    `bug_report.md`,
    `feature-request.md` and `config.yml` were read whole.
    Wrong in two places,
    corrected on 2026-12-01:
    the draft's sections did not follow the form's own order and level,
    and the fields it called answerable only by the poster are answerable from the runs.
    The form is `bug_report.md`,
    its title is `[Bug Report] <title>`,
    and its sections in order are `### Describe the bug:` with the five-line information list,
    `### To Reproduce:`,
    `### Post error logs:`,
    `### Expected behavior (optional):`,
    `### Screenshots:`,
    and `### Additional context:`.
    The draft now carries them in that order and at that level,
    with the version,
    the distribution,
    the window manager and the kernel line filled from the runs,
    and its `Labels: bug` line is gone because the form's own front matter applies the label.
    The form's own first instruction,
    to read the FAQ and the two known-problems pages and to run `opensnitchd -check-requirements`,
    is not recorded as done:
    the three wiki pages were searched for the symptom's words and return nothing about it,
    and `opensnitchd -check-requirements` was not run,
    because it needs the built daemon on a clean machine,
    which is owed to a measuring round.
    On 2026-12-19 its output from the clean rented machine is in the draft's "Post error logs" section,
    and the re-walk dated 2026-12-19 below records it.
    The "I am working on a fix" box does not exist in this form.
4.  What automation does to a new filing.
    Run on 2026-11-30.
    The three workflow files were read whole ("What automation does to a new issue,
    and to a pull request").
    A new issue sets off nothing:
    no workflow has an `issues:` trigger and there is no bot configuration.
    A pull request touching `ebpf_prog/*` starts three builds that check out the tags and `master` and not the pull
    request's own commit.
5.  The duplicate search,
    the work-in-progress check and the trust search,
    again on the day.
    Run on 2026-11-30,
    and run again on 2026-12-01.
    Every query and what it returned is in this round's logs,
    `keep/search-prior-art-2026-11-30/`,
    with the counts in "`.out-of-scope/` and the duplicate search" and "Work in progress,
    on the day".
    The 2026-12-01 run's queries and their counts are in "The threads a second pass found,
    and this round read",
    with the ones that turned up #1526 among them,
    and its pull request check read the files of all forty-six open pull requests.
    The cited code was confirmed to still exist on the default branch:
    `master`'s head is `a1353848` and the four decisive lines are where the record says they are.
    This is not a posting day's re-check;
    a poster checks again on the day they post.
6.  The draft's reproduction run exactly as written.
    Run on 2026-11-30,
    on a machine made clean for it.
    Run once literally,
    with each step as the draft words it,
    and it showed the fault at its third step and the child's own path at its fifth ("The draft's steps,
    run as written,
    and the seven corrections").
    Seven gaps were found,
    the draft was corrected,
    and the corrected steps were run again from a script that carries them,
    stock and patched:
    the stock kernel program reproduces the fault and the patched one does not.
7.  A reproduction repository with a CI workflow.
    Run on 2026-11-30,
    and its runs counted again on 2026-12-01.
    The repository is [Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction][repo-public],
    public since 2026-11-30T19:43:36-05:00
    (the repository's own `createdAt` is 2026-12-01T00:43:37Z),
    in the account that would post the report,
    and no fork of anything.
    It went public before any run of it had reproduced the fault,
    by the owner's own choice:
    at 2026-11-30T17:31:06-05:00 the owner chose "Public now",
    where the session had ranked a private repository first,
    on the ground that the probe's files are already public in this repository
    (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
    "A reproduction repository for the OpenSnitch report").
    Its tree is,
    file for file,
    `doc/troubleshooting/opensnitch-forked-child-judged-as-its-parent-reproduction/`:
    the workflow at `.github/workflows/reproduce-the-fault.yml`,
    the scripts a run needs,
    the two probe programs,
    the two patches,
    one for the two release tags and one for `master`,
    a `README.md` for a reader who has not seen this repository,
    and its licence texts.
    It holds nothing else,
    no file in it names a path of this repository,
    and every change was made in that folder first and then copied there.

    A push runs the release `v1.8.0`;
    the other two lines are run by starting the workflow by hand and naming the line in its `line` box,
    `v1.7.2` or `master-a1353848`,
    and a name that is none of the three ends the run before either arm checks anything out.
    The workflow pins the line it was given,
    checks the SHA-256 of `ebpf_prog/opensnitch-procs.c`,
    and runs two jobs on the runner of the label `ubuntu-26.04`,
    which each run's setup log names as `Image: ubuntu-26.04`,
    version 20261122.9.1,
    on `Ubuntu 26.04.1 LTS`,
    with four processors,
    which run 3's own output records as `processors online: 4`,
    and the kernel `7.0.0-1020-azure`:
    `stock`,
    the kernel program the line ships,
    which is meant to fail,
    and `patched`,
    the same source with that line's patch,
    which is meant to pass.
    Every step before the asserting one is the setup,
    and each must pass in both jobs:
    two checkouts,
    the checksum,
    the tools installed,
    and one build step that builds the daemon and the kernel programs,
    puts them and the daemon's configuration in place,
    writes the two rules,
    and starts one listener and one daemon.
    The last step is "Assert that the child is judged as itself".
    For every try it prints the table's count and type,
    the child's own words,
    and the daemon's own exec event and verdict,
    so a run that is red only there is the fault reproduced,
    and a run that is red before it is a machine that could not build the thing.

    Eleven runs had ended by 2026-11-30T20:26-05:00,
    and six more,
    runs 12 to 17,
    ended between 2026-11-30T20:32:26-05:00 and 2026-11-30T20:56:07-05:00,
    and are counted here as they stand.
    The logs of runs 1 to 11 were read by the third round from a copy the coordinating session had saved,
    which is kept in no record here,
    and runs 12 to 17 were read from GitHub itself with `gh run view --log`.
    GitHub deletes a run's log after the ninety days its retention setting names,
    so every run link loses its log about 2027-03-01,
    and the lines the counts rest on belong in the public repository's own files before then.
    Each line quoted here carries no address.

    - Run 1 (`46547603013`) is red in both jobs on the setup step,
      and counts nothing.
      That commit's check looked for a line of the daemon's log and found none,
      ending with `the daemon did not load the kernel program that holds the table; see /tmp/probe/osprobe-daemon.log`.
      The check has since been replaced by a question to the kernel,
      which a later run's build step answers:
      `the kernel holds the table: hash max_entries=1024`.
    - Run 2 (`46548278051`) is green in both jobs and counts nothing:
      its `stock` job made the try that needs a full table with this count:
      `the table holds 275 entries (hash max_entries=1024)`,
      and that commit's asserting step did not check for it.
    - Run 3 (`46548969395`) counts nothing either.
      Its `stock` job started 1100 sleeping programs at once,
      all 1100 of them were running,
      the table held 235 of its 1024 entries,
      and the daemon had logged an exec event for 207 of them;
      the asserting step refused to count that as a try,
      with `the table is not full, so this run cannot show the fault either way, and counts nothing.`
      Its `patched` job passed.
      Since then the asserting step starts the programs in batches until the table is full.
    - Runs 4 to 10,
      whose ids are `46549537232`,
      `46550331418`,
      `46551447089`,
      `46551647335`,
      `46551655403`,
      `46551662808` and `46551671025`,
      ran identical scripts with a full table and one try each,
      and the `stock` job's try of every one of them was made with
      `the table holds 1024 entries (hash max_entries=1024)`.
      Three of the seven showed the fault:
      run 5,
      run 6,
      and run 7.
      In each of the three the `stock` job failed on the asserting step with every step before it green,
      and the try with the table full printed the fault itself:
      `connect failed: errno 103 (Software caused connection abort)` from the child,
      and the daemon's own exec event,
      which stored the child's `execve` under the parent's image with the child's arguments:
      `[eBPF exec event] type: 1, ppid: <pid>, pid: <pid>, uid: 0, /tmp/probe/parent -> [/tmp/probe/child 18080]`.
      Its verdict on that image follows:
      `✘ /tmp/probe/parent -> <port>:<address> => <address>:18080, mark: 0 (10-reject-parent)`.
      The try after the sleeping programs had ended was judged as the child's,
      and its log holds the child's exec stored as the child's own image:
      `[eBPF exec event] type: 1, ppid: <pid>, pid: <pid>, uid: 0, /tmp/probe/child -> [/tmp/probe/child 18080]`.
      A try the daemon judges rightly prints the parent's own exec event
      (`[eBPF exec event] ... /tmp/probe/parent -> [/tmp/probe/parent /tmp/probe/child 5800000 0 18080]`)
      or the child's own
      (`[eBPF exec event] ... /tmp/probe/child -> [/tmp/probe/child 18080]`),
      or sometimes no exec event at all,
      and only a misjudged try prints the parent's image with the child's arguments.
      Counted over the 160 tries of the saved logs this round read,
      all 17 the daemon judged as something else printed that event,
      and none of the other 143 did.
      In the other four,
      run 4,
      run 8,
      run 9 and run 10,
      the `stock` job judged the child as itself with the table full,
      and no exec event with the parent's image and the child's arguments was printed.
      The `patched` job of all seven passed both tries,
      over a `lru_hash` table that read 899,
      901 or 904 of its 1024 entries.
    - Run 11 (`46552786754`) and run 12 (`46553510759`) are the first two runs whose asserting step
      makes the try with a full table ten times,
      which the repository's seventh commit added.
      Run 11's `stock` job judged the child as something else on the fifth,
      the sixth and the seventh of the ten,
      which are three tries in a row,
      each with an exec event that names the parent's image with the child's arguments,
      and it failed on the asserting step with every step before it green.
      Run 12's `stock` job judged the child as itself on all ten,
      and on the try after them.
      Its fill step counted the table as full,
      which it does only on a read of all 1024 places,
      and each of the ten tries then printed one of two counts:
      `the table holds 1023 entries (hash max_entries=1024)`
      or `the table holds 1022 entries (hash max_entries=1024)`.
      The `patched` job of both runs judged the child as itself on all ten,
      over a `lru_hash` table of 903 or 904 entries in run 11 and of 899 or 900 in run 12.
    - The repository's ninth commit changed the asserting step again:
      it waited until the daemon's log had stood still for three seconds,
      bounded at two minutes,
      because the tries used to begin in the second the table became full,
      while the daemon still had the exec events of thousands of sleeping programs to work through.
      Runs 13 (`46555460852`),
      14 (`46555485841`),
      15 (`46555493385`) and 16 (`46555500640`) are the four runs of that commit,
      one from its own push and three dispatched beside it.
      Their `stock` jobs judged the child as something else on 0,
      6,
      4 and 1 of the ten tries,
      and their `patched` jobs on none of forty.
      Against the two runs of ten before them,
      three and none,
      that is no clear change.
      Every one of their eight jobs hit the two-minute bound with the log at 0 quiet seconds,
      in run 16's `stock` job in these words:
      `=== before the tries the step waited 120 seconds for the daemon; its log then stood still for 0 seconds at 5547 lines`.
      So in not one of those eight jobs did the daemon's log stand still for three seconds,
      and what the four runs measure is a delay of two minutes and not a quiet daemon.
      The tenth commit takes the wait out again,
      and run 17 (`46556623316`) is its run:
      its `stock` job judged the child as something else on the first of the ten tries
      and failed on the asserting step with every step before it green,
      and its `patched` job judged the child as itself on all ten,
      over a `lru_hash` table of 897 entries.

    What the hosted runner shows is counted run by run.
    Every run that made tries,
    and how many of its tries the daemon judged as something else:
    runs 4,
    8,
    9 and 10 none of one;
    runs 5,
    6 and 7 one of one;
    run 11 three of ten;
    run 12 none of ten;
    run 13 none of ten;
    run 14 six of ten;
    run 15 four of ten;
    run 16 one of ten;
    and run 17 one of ten.
    Counted over the seven runs of ten tries,
    the `stock` job showed the fault in five of the seven runs and on 15 of 70 tries,
    and the `patched` job on none of 70.
    The tries of one run are not independent:
    run 11's three misjudged tries are three in a row,
    and the runs after it range from none to six of ten.
    The number a run misjudges therefore differs from run to run,
    and why is not measured:
    the race's condition is understood,
    because the daemon must read the event before the `execve` ends,
    and on a machine with little else running it does not
    (20 of 20 tries showed nothing until the `execve` was widened,
    in "The fault,
    seen on the rented machine").
    Which try the race falls on is not predicted by anything this record measured.
    A green `stock` job is therefore no refutation of the fault,
    and a green run of ten says no more than its own ten tries.
    What run 12's `stock` job leaves open is read from the source and not measured:
    a table with 1022 or 1023 of its 1024 places taken has room for the child's insert,
    so the insert is not refused and the event leaves when the `execve` ends,
    which is the shape in which the arms on rented machines saw nothing wrong.

    Thirteen more runs were made on 2026-12-01,
    the eighteenth to the thirtieth,
    after the workflow began to take the line it tests,
    each with ten tries in every job that reached the asserting step,
    and each tested the line named beside its run in the folder's kept log lines.

    - Runs 18 to 22 were started by hand:
      run 18 (`46697224773`) on `v1.7.2`,
      run 19 (`46697230101`) on `master` at `a1353848`,
      and runs 20 (`46697234886`),
      21 (`46698849326`) and 22 (`46698855859`) on `v1.8.0`.
      Run 18's `stock` job judged the child as something else on 2 of the ten tries,
      all ten made with 1024 of the 1024 places taken,
      and failed on the asserting step with status 1,
      while its `patched` job judged the child as itself on all ten.
      Both of run 19's jobs judged the child as itself on all ten,
      and a `stock` job without a misjudged try refutes nothing.
      In runs 20,
      21 and 22 one job stopped in the setup step with status 2,
      the `patched` job of 20 and the `stock` job of 21 and of 22,
      on the line `the daemon made no firewall rule that queues a connection for a verdict;`,
      printed after the daemon had been started a second time;
      the other job of each reached the asserting step and judged the child as itself on all ten.
    - Runs 23 to 25 ran a setup step that prints the whole ruleset when it finds no rule that queues,
      and runs 26 to 30 the step that takes a table's listing whole,
      asking the piped form twenty times beside it.
      Run 23 (`46747373015`) tested `v1.8.0`,
      run 24 (`46747451058`) `v1.7.2`,
      and run 25 (`46747476993`) `master`.
      Run 23's `stock` job stopped in the setup step with status 2,
      after that step had printed the ruleset 16 ms and 12 ms after saying that no rule queued,
      and that ruleset held the table `inet opensnitch` with all three of its queue rules;
      its `patched` job judged the child as itself on all ten.
      Run 24's `stock` job judged the child as something else on 3 of ten and failed with status 1,
      and run 25's on 4 of ten and failed with status 1,
      which is the first run that reproduces the fault on `master`;
      both `patched` jobs judged the child as itself on all ten,
      and run 25's printed its ruleset 17 ms after its first start and went on after its second.
      Runs 26 to 30 all saw a rule that queues at their step's second try,
      between 0.28 s and 0.47 s after the daemon was started,
      and no job of them stopped in the setup.
      Run 26 on `v1.8.0` (`46750842731`) judged the child as something else on 5 of ten tries,
      run 27 on `v1.8.0` (`46750920738`) on none,
      run 28 on `v1.8.0` (`46750942200`) on 4,
      run 29 on `master` (`46750976419`) on 2,
      which is the second run that reproduces it on `master`,
      and run 30 on `v1.7.2` (`46751011080`) on none;
      the `patched` job of all five judged the child as itself on all ten.
    - The piped form of the question was asked twenty times in each job of runs 26 to 30.
      In the eight jobs on `v1.8.0` and `master` it said that no rule queued on 88 of the 160 askings,
      between 5 and 20 of the 20 in a job,
      and every one of the 88 came with the lister ended by the signal (status 141)
      and the search having found the rule (status 0).
      In the two jobs on `v1.7.2` it was asked of that line's tables `inet filter` and `inet mangle`,
      and said that a rule queued on all 80 askings.
      So the four jobs that stopped in the setup step on this question stopped on a misread:
      the twentieth's `patched` job,
      the twenty-first's and the twenty-second's `stock` jobs,
      and the twenty-third's `stock` job.
      The twenty-third run's own printed ruleset shows the rules were there,
      and for the three jobs of runs 20 to 22 it is the reading that fits and not one their logs show,
      because their step printed no ruleset.
      A stop in the setup step said nothing about the daemon or about the fault,
      and why the forty starts on rented machines never met the misread is not measured:
      how often the piped form loses depends on when the search ends against the lister's writes,
      and that was timed on neither kind of machine.
    - Counted over the thirteen runs from the eighteenth to the thirtieth,
      the `stock` job reached the asserting step in ten runs and showed the fault in six of them,
      on 20 of 100 tries:
      on `v1.7.2` in two of three runs and on 5 of 30 tries,
      on `master` in two of three and on 6 of 30,
      and on `v1.8.0` in two of four and on 9 of 40.
      The `patched` job reached that step in twelve runs and showed the fault on none of 120 tries.
      The twenty-fifth and the twenty-ninth are the runs that made `master` a line the fault is shown on,
      where the nineteenth judged the child as itself on all ten of its tries.

    Run on 2026-11-30 on two machines before any GitHub run,
    each created fresh from the OVHcloud image `Ubuntu 26.04`,
    kernel `7.0.0-28-generic`,
    of the size `b3-8-flex`,
    with the account and the passwordless `sudo` a runner gives its job,
    and each step in a session of its own as a workflow step is:
    the `stock` arm failed on the asserting step with status 1,
    and the `patched` arm passed with status 0.
    The `stock` arm's asserting step printed `the table holds 1024 entries (hash max_entries=1024)`,
    the child's own `connect failed: errno 103 (Software caused connection abort)`,
    the daemon's `[eBPF exec event] ... /tmp/probe/parent -> [/tmp/probe/child 18080]`,
    and its verdict `(10-reject-parent)`;
    the `patched` arm's printed `the table holds 851 entries (lru_hash max_entries=1024)`,
    `connect ok`,
    the exec event naming `/tmp/probe/child`,
    and the verdict `(20-allow-child)`.
    Every setup step passed in both arms.
    The whole output of each arm is kept in this repository at
    `doc/troubleshooting/opensnitch-forked-child-judged-as-its-parent-reproduction-runs-2026-11-30/`,
    with what each run's log shows.

    What mending the workflow turned on,
    each point found by reading it and confirmed by a run:
    the daemon's protocol messages (`ui.pb.go`) are generated by a step of their own,
    the release's own `default-config.json` is installed under `/etc/opensnitchd`
    instead of being read from a path nothing wrote,
    the folder `/usr/lib/opensnitchd/ebpf/` is created before the objects go in,
    `bpftool`,
    `nftables` and `linux-headers-$(uname -r)` are installed by those names,
    `/usr/sbin` is on the `PATH` a step runs with,
    and the daemon and the listener are started with `nohup` and checked in the setup step,
    so a machine that cannot show an allowed connection fails the setup and not the assertion.

    What the public repository still does not show:

    - no run on `v1.7.1` or on the `1.6.0` line,
      whose newest tag is `v1.6.8`,
      so its runs say nothing about either,
      and item 1's gap is the same one;
    - why some tries miss.
      The race is measured and its condition is understood,
      but which try it falls on is not predicted,
      so a run of ten can be green on that runner,
      as run 12's `stock` job and run 13's were,
      and as the `stock` jobs of runs 19,
      27 and 30 were,
      and a green run is not evidence against the fault;
    - whether a step that really waits for a quiet daemon changes how often the fault shows.
      In all eight jobs of runs 13 to 16 the wait hit its two-minute bound with the log at 0 quiet seconds,
      so those four runs measure a delay and not a quiet daemon,
      and the wait was taken out again in the tenth commit.
      What a wait that does get a quiet log shows is not measured here.
    - why the setup step's piped question never misread on the forty starts of rented machines.
      How often it loses depends on when the search ends against the lister's writes,
      and that was timed on neither kind of machine;
    - for the three jobs of the twentieth to the twenty-second run that stopped in the setup step,
      anything beyond the reading that fits:
      their step printed no ruleset,
      so their own logs cannot show the rules were there.
8.  Verdict.
    The owner answered "File issue and pull request" on 2026-12-19,
    and any post carries a person's name to strangers,
    with the risk set out in "Risk to the poster".
    What the public runs remove of the reasons the draft was not ready to file,
    and what still stands,
    is written in "Draft issue".

#### Re-walked on 2026-12-19

The same eight items,
marked with what holds on 2026-12-19.

1.  Reproduction on the latest release and on every other maintained line.
    2026-12-19:
    `gh release list --repo evilsocket/opensnitch --limit 20` still names `v1.8.0` as `Latest`,
    and `gh api repos/evilsocket/opensnitch/commits/master` still answers `a1353848ba1b660320e90cefea782c3fba272c00`.
    The measurements and public runs of 2026-11-30 and 2026-12-01 show the fault on `v1.8.0`,
    `v1.7.2` and `master` at `a1353848`;
    the mended patch was built in the matrix for all three refs
    and measured in four shapes at `v1.8.0` and `master`.
    Not run or not claimed:
    `v1.7.1` and the 1.6.0 line,
    whose newest tag is `v1.6.8`,
    and a rate another machine will meet.
2.  Prior art read in the code the bug touches.
    2026-12-19:
    the prior-art readings and the threads of 2026-11-30 and 2026-12-01 stand as recorded,
    and the searches of 2026-12-19 are in "Re-read on 2026-12-19":
    all seventeen issue strings and the pull-request queries,
    plus `LRU`,
    `pid_tgid`,
    `thread group`,
    `group_dead` and `exit tracepoint`,
    return nothing new about this fault.
3.  Fit the target's intake.
    2026-12-19:
    the form's fields and order stand as read on 2026-12-01;
    the form's `opensnitchd -check-requirements` output,
    run on the clean rented machine and kept in the mended folder's
    `outputs/the-machine/check-requirements-plain.txt`,
    is now in the draft's "Post error logs" section.
    The draft keeps the form's own `###` body headings under its one `#` title line,
    although `markdown_headings.rs` would flag the jump from 1 to 3;
    the owner's ruling of 2026-12-19 keeps them because the template is the target's intake.
4.  What automation does to a new filing.
    2026-12-19:
    stands as read on 2026-11-30 from the three workflow files;
    no new workflow was read,
    and the filing texts were written later that day.
5.  The duplicate search,
    the work-in-progress check and the trust search,
    again on the day.
    2026-12-19:
    re-run on 2026-12-19,
    with every query and answer in "Re-read on 2026-12-19":
    no issue or pull request names this symptom,
    the open pull-request files name none of the five files,
    no upstream branch or fork carries a matching change,
    and the trust search again finds no policy or trust list.
    The cited code still exists on the default branch at `a1353848`,
    and the filing texts were written from these results;
    a poster re-runs these on the day they post.
6.  The draft's reproduction run exactly as written.
    2026-12-19:
    the draft's shortest route,
    its public workflow,
    ran as written on a fresh hosted runner
    in run 50544995474 at commit `6cacdc9`:
    its `stock` job failed on the asserting step with 10 of 10 full-table tries misjudged at 1024 entries,
    and its `patched` job passed with 0 of 10 at 793 entries;
    each job made eleven tries (the control try in `build.sh`,
    ten full-table and `empty-table-again` in `assert.sh`).
    The hand steps of the draft were last run as written on 2026-11-30,
    and this round built and installed no kernel program here.
7.  A reproduction repository with a CI workflow.
    2026-12-19:
    the public repository at `6cacdc920e6e92b7a29708117e7ef614cc2d436f`
    (pushed 2026-12-19T21:53Z) replaces both patch files with the mended patches
    and updates the README to say which patch each line carries;
    its changed files,
    commit message and author line were read and hold none of the forbidden content.
    Run 50544995474,
    on `v1.8.0` at commit `6cacdc9`,
    is the first mended run:
    the stock job failed on the asserting step at 10 of 10 full-table tries at 1024 entries,
    and the patched job passed at 0 of 10 at 793 entries.
    Run 50549518546,
    on `v1.8.0` at commit `ea06b78`,
    whose only change from `6cacdc9` is the README,
    is the second mended run:
    the stock job failed on the asserting step at 10 of 10 full-table tries at 1024 entries,
    and the patched job passed at 0 of 10 at 618 entries.
    The staging folder matches `ea06b78` file for file.
8.  Verdict.
    2026-12-19:
    the owner answered "File issue and pull request",
    and the filing texts and fork branch were prepared without opening either;
    the risk in "Risk to the poster" stands beside the filing.
    The draft is ready to file.

#### Filing prepared on 2026-12-19

The owner answered "File issue and pull request" on 2026-12-19
(`doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`,
section "The IVPN and OpenSnitch reports are filed"),
and a ninth Pi round on 2026-12-19 prepared the filing without opening it.

- Fork:
  `Aquaticat/opensnitch`,
  created on 2026-12-19.
- Branch:
  `fix/ebpf-exec-table-key-and-exit`,
  from upstream `master` at `a1353848ba1b660320e90cefea782c3fba272c00`.
- Commit:
  `53505518a66c08b0527774286e9411380c216cf2`,
  author and committer `Aquaticat <66041952+Aquaticat@users.noreply.github.com>`,
  the record's patch applied to `ebpf_prog/opensnitch-procs.c`,
  70 insertions and 5 deletions.
- Push:
  the branch to the fork only;
  the upstream remote's push URL is disabled.
- Issue and pull request:
  texts written beside this record,
  [the filing issue](opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.filing-issue.md) and
  [the filing pull request](opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.filing-pull-request.md);
  neither was opened.

Builds run on 2026-12-19:
- Upstream's `utils/packaging/build_modules.sh 6.0` failed in an Ubuntu 26.04 container
  on its GitHub download with `ERROR 429: Too Many Requests`;
  the Linux 6.0 source came from kernel.org and the container prepared its headers.
  Its `make` then failed because `KERNEL_VER` was unset and `/lib/modules` was empty in the container;
  the patched file then built in the throwaway folder with LLVM 22 and those headers,
  compiling the pre-6.16 `signal->live` form,
  exit 0.
- The patched file built in the throwaway folder with the local kernel 7.3.9 headers,
  LLVM 22 and `-DCC_USING_FENTRY`,
  exit 0,
  compiling the `group_dead` tracepoint form;
  the stock file built in the same configuration,
  exit 0.
- No kernel program was loaded and no firewall rule changed.
- All 36 links in the two filing texts were opened in `agent-browser` on 2026-12-19:
  every upstream and Linux selection landed on the lines quoted and matched the file at its commit,
  every public selection landed on its text,
  and the issue comments and run pages loaded.

The duplicate,
work-in-progress and trust searches were run again before writing the texts
and are recorded under "Re-read before filing on 2026-12-19".

### Risk to the poster

Filing is the poster's decision.
Some repositories run trust or blocklist systems that close or lock reports from unvouched accounts,
and a denouncement can follow a person to other projects,
where interviewers,
employers and colleagues may see it.
An agent-written report that a maintainer judges low-effort is the case those systems exist for,
and a reproduction does not remove that risk.
No such system was found in this repository on 2026-11-30,
and the one sign of friction about AI assistance found on the tracker is a
contributor's closing of his own pull request (#1396).
The maintainer's own answers on #1422 and #1498 read as judgements of the change,
not of the assistance.
That is not a welcome either.
The owner made the decision to file on 2026-12-19,
and anyone who posts does it from the account with the risk above,
after reading "Readiness check" item 7.

### Filed, 2026-12-19T18:23:30-05:00

The coordinating session read both final bodies and the fork commit
(`ebpf_prog/opensnitch-procs.c` alone,
70 insertions and 5 deletions on `master` at `a1353848`,
the account's noreply address as author and committer)
and opened them from the `Aquaticat` account:

- Issue [evilsocket/opensnitch#1727](https://github.com/evilsocket/opensnitch/issues/1727),
  titled "[Bug Report] eBPF exec table full:
  the daemon names a forked child as the program that forked it".
- Pull request [evilsocket/opensnitch#1728](https://github.com/evilsocket/opensnitch/pull/1728)
  from branch `fix/ebpf-exec-table-key-and-exit` of `Aquaticat/opensnitch`,
  opened as a draft that names the issue by number and ends with "Fixes #1727",
  and marked ready for review at 18:29 after five minutes in which only Copilot answered,
  saying it could not review for lack of quota.

Each body was posted with one line per paragraph and list item,
joined from the files beside this record,
whose first heading became the title.
A maintainer's reply is the owner's to answer.

### Draft issue

The form's own fields are answered in the draft from the runs and the machines that made them:
OpenSnitch `v1.8.0`,
`v1.7.2` and `master` at `a1353848` on the hosted runner,
and `a1353848` on the rented machine,
Ubuntu 26.04,
no window manager,
because there is no graphical session,
and each machine's own kernel line,
with the hosted runner's host name left out.
So no field of the finding is left for the poster to answer.
This draft reports the finding,
which a poster can state without an incident of their own.
The owner answered "File issue and pull request" on 2026-12-19;
the final issue text is [the filing issue](opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.filing-issue.md),
which adds runs 31 and 32 and the AI-assistance disclosure to the draft under "The draft of the new issue",
and the pull request text is [the filing pull request](opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.filing-pull-request.md).
The fenced draft under "The draft of the new issue" is kept as the text the last gate read checked,
with its semantic line breaks and its run 31 count.

What the public runs remove:

- The gap that left readiness item 7 open,
  which was that the reproduction was a folder in this repository
  and no run of it had been made on a runner anyone else can reach.
  The repository is public since 2026-11-30T19:43:36-05:00,
  and fourteen of its first thirty runs are red on the `stock` job's asserting step with the fault,
  each with every step before it green and its `patched` job passing
  (runs 5,
  6,
  7,
  11,
  14,
  15,
  16,
  17,
  18,
  24,
  25,
  26,
  28 and 29);
  run 3 is red on that step as well and counts nothing,
  its step stopping with exit code 2.
  Runs 31 and 32,
  the two with the mended patches,
  are red on their stock asserting step at 10 of 10 tries
  and green on their patched jobs at 0 of 10.
  So a maintainer can see the fault and the mend without building anything
  ("Readiness check",
  item 7).
- The same gap in the draft's own "To Reproduce":
  the draft now names a workflow whose two jobs a maintainer can run,
  and not only a script in a folder outside the report's reach.
- The gap that every run of it was on one line:
  runs 18,
  24 and 30 are on `v1.7.2`,
  and runs 19,
  25 and 29 on `master` at `a1353848`,
  and the fault is shown on both,
  on 5 of 30 tries on `v1.7.2` and on 6 of 30 on `master`,
  so the draft names three lines and no longer says the workflow builds one.
- The reading that a start of the daemon was seen to make no rule that queues.
  The question it was asked with is the one the reproduction's README shows to misread,
  and the four hosted jobs that stopped on it stopped on a misread of rules that were there,
  of which the twenty-third run's printed ruleset is the proof and the three others are the reading that fits.
  So no such stop is evidence about the daemon,
  and the draft's own rule that a red `stock` job is the fault only with every step before it green
  is what a reader is given.

What stands:

- One reader outside this round has read the draft:
  the gate read of 2026-12-01,
  a second pass by a reader of the coordinating session's own vendor,
  which says of itself that it is not an independent review.
  So no independent review exists,
  and the public runs are a reproduction and not a reader:
  they show the fault and say nothing about the draft's own text.
- The fault is a race,
  and a green run of the reproduction is a miss:
  the hosted runner's `stock` job showed it on three of seven single tries,
  and then on 15 of the 70 tries of seven runs of ten,
  and then on 20 of the 100 tries of the ten runs of 2026-12-01 that reached the asserting step,
  while run 12's ten tries and run 13's ten showed none,
  and neither did those of runs 19,
  27 and 30.
  That is why "To Reproduce" now states the counts per run,
  and a maintainer who reads only a green run has read a miss.
- Runs of it cover `v1.8.0`,
  `v1.7.2` and `master` at `a1353848`,
  while the background counts in this draft were taken on `a1353848` built by hand,
  and no run covers `v1.7.1` or the `1.6.0` line.
- Run 12 made its ten tries with 1022 or 1023 of the table's 1024 places taken,
  which is not a full table,
  so its green `stock` job can be read as a table that never refused an insert
  and not as the race falling one way;
  run 13 made five of its ten tries below 1024 as well,
  at 1023,
  and showed none of them.
- The repository went public before any run of it had reproduced the fault,
  at the owner's choice,
  where the readiness list makes a reproduction public once two runs have failed on the asserting step.
  Whether every file it published had been read before that switch is not recorded here.
- The output of `opensnitchd -check-requirements` is now in the draft's "Post error logs" section,
  from the clean rented machine's run kept in the mended folder's `outputs/the-machine/check-requirements-plain.txt`.
- The posted text discloses AI assistance:
  the owner's answer of 2026-12-19 asks for the disclosure,
  and both filing files name the AI rounds,
  the second AI gate read and what the owner authorized.
- The filing stands alone as a new issue and names #1526 as a related open thread;
  the owner chose an issue and a pull request,
  and the duplicate search is in "Upstream filing decision".
- The owner chose an issue and a pull request together on 2026-12-19;
  the pull request text is [the filing pull request](opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.filing-pull-request.md),
  and the issue names the patch in its Additional context.
- Filing is the owner's decision;
  the owner answered "File issue and pull request" on 2026-12-19,
  and the ninth round prepared the fork branch and both filing texts without opening them;
  any post carries a person's name to strangers,
  with the risk set out in "Risk to the poster".

#### The text as it would be posted

The fenced text in section `The text as it would be posted` is kept as it would be posted,
and its first line is the issue's title,
which is a field of its own and not part of the body.
Its semantic line breaks are the record's:
one clause to a line,
so that a reader of this file can see where each sentence begins.
The text as posted has one paragraph on a line and one list item on a line,
because GitHub turns each newline into a line break:
the blank lines between paragraphs stay,
every newline inside a paragraph or a list item is removed,
and every fenced block is left as it is.
The two headings the form itself writes keep their colons,
`### Describe the bug:` and `### To Reproduce:`,
because they are the form's own words.
Nothing else in the fence is left as a placeholder for another round:
what the draft does not yet carry is named in section `What stands`.

#### The draft of the new issue

The draft follows the form's sections and its level,
and each of the form's fields is answered from the runs in section `The draft of the new issue`.
Its title line is `# [Bug Report] ...`,
which is the issue's title field and not part of the body,
and its body keeps the `###` headings of upstream's `bug_report.md`.
That jump from one `#` to `###` is what `markdown_headings.rs` flags;
the owner ruled on 2026-12-19 to keep the template's headings because the template is the target's intake,
and no lint run is claimed for the draft.
The owner answered "File issue and pull request" on 2026-12-19,
and the final text to post is [the filing issue](opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.filing-issue.md).

~~~md
# [Bug Report] eBPF exec table full: the daemon names a forked child as the program that forked it

### Describe the bug:

Include the following information:
- OpenSnitch version: `v1.8.0`, `v1.7.2` and `master` at `a1353848`, whose daemon prints `1.9.0` at `a1353848`; the fault is shown on all three lines, on 5 of 30 tries on `v1.7.2`, 9 of 40 on `v1.8.0` and 6 of 30 on `master`, and no `patched` job has shown it on any try
- OS: Ubuntu
- OS version: 26.04, hosted runner image `ubuntu-26.04` version 20261122.9.1
- Window Manager: none (no graphical session)
- Kernel version: `Linux <host name> 7.0.0-1020-azure #21-Ubuntu SMP PREEMPT Tue Oct 27 22:34:38 UTC 2026 x86_64 GNU/Linux` on the hosted runner,
  and `7.0.0-28-generic #28-Ubuntu SMP PREEMPT_DYNAMIC Sun Jun 21 01:01:36 UTC 2026 x86_64` on the rented machine

`ebpf_prog/opensnitch-procs.c` declares its table of running programs (`execMap`)
with key type `u64`
([the table, lines 16 to 21](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L16-L21))
and stores under it the value of `bpf_get_current_pid_tgid()`
in the `execve` insert
([`tracepoint__syscalls_sys_enter_execve`, lines 136 to 138](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L136-L138))
and in the `execveat` insert
([lines 200 to 201](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L200-L201));
that call is the thread group's id in the high half and the running thread's id in the low half.
The exit tracepoint looks the entry up with the same call
([the exit tracepoint and its only delete, lines 66 to 87](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L66-L87), line 69)
and deletes it only there.
When a program calls `execve` from a thread that is not its leader,
Linux makes that thread the group leader with the group's id
([`de_thread()`, lines 950 to 1004](https://github.com/torvalds/linux/blob/v6.16/fs/exec.c#L950-L1004)),
so the entry was stored under `(group, old thread id)`,
and the exit tracepoint looks for `(group, group)` and finds nothing.
Nothing else ever deletes the key,
so every such program leaves one entry in the table for the rest of the daemon's life.

With 1024 places
([the table, lines 16 to 21](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L16-L21))
and a value of 9264 bytes each
(`struct data_t` holds a 4096-byte path and twenty 256-byte arguments:
`MAX_PATH_LEN` 4096 at [line 8](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/common.h#L8),
`MAX_ARGS` 20 at [line 15](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/common.h#L15)
and `MAX_ARG_SIZE` 256 at [line 16](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/common.h#L16),
in [lines 70 to 83](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/common.h#L70-L83)),
the table fills.
A full table makes `bpf_map_update_elem` fail at `sys_enter_execve`,
and the program then sends the event at once,
before Linux's `exec_mmap` has replaced the calling task's image
([`exec_mmap()`, lines 845 to 905](https://github.com/torvalds/linux/blob/v6.16/fs/exec.c#L845-L905),
and its call at [line 1156](https://github.com/torvalds/linux/blob/v6.16/fs/exec.c#L1156)),
([the insert and the refused-insert send, lines 136 to 160](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L136-L160),
and the same in `execveat`,
[lines 200 to 204](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L200-L204)).
`daemon/procmon/ebpf/events.go` turns the event into a process by reading `/proc/<pid>/exe` first
([lines 299 to 308](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/ebpf/events.go#L299-L308)),
which at that moment is still the image of the program that forked the child,
so the child is stored under its parent's path;
connections are matched through the process cache
([`findConnProcess`, lines 190 to 205](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/ebpf/find.go#L190-L205)),
and the rules are asked about that stored path
([the verdict, `daemon/main.go`, lines 541 to 554](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/main.go#L541-L554)).

The test widens the child's `execve` on purpose:
the parent gives the child a 5.8 MB environment,
and drops the child's file from the page cache first,
so that the daemon can read `/proc/<pid>/exe` before the `execve` ends.
With an ordinary `execve` and the table full,
0 of 21 tries showed the fault on a rented 2-processor machine,
with and without four spinning programs;
with a 2 MB environment 12 and 9 of 21 did.

Measured on a rented 2-processor Ubuntu 26.04 machine (kernel `7.0.0-28-generic`),
OpenSnitch at `a1353848`, kernel programs built from the same commit:

- 100 programs that call `execve` from a `pthread`, each waited for,
  left 100 entries in a table that held 3 before them;
  the entries' keys are `(tgid, tid)` with the two differing by one, and every process is gone.
- 100 plain `fork`+`exec`+`exit` runs, 100 `posix_spawn` runs,
  20 `python3 subprocess` runs and 100 shell runs whose `execve` fails twice first
  left no entry each.

With the table full,
a program that forks a child which execs a program with an allow rule and connects
was judged as the forking program in 20 of 20 tries,
and the reject rule on the forking program ended the connection with `ECONNABORTED`.
With the table holding only the run's own entries, 2 of its 1024 places,
the same pair was judged rightly in 20 of 20.

Separately, and not part of the reproduction:
a child that made 200 failing `execve` calls before the real one
was judged as its parent on 1 try of 21,
with the table not full,
on one machine.
I mention it only because it ends the same way;
failed events are intended
([opensnitch#1315, comment 2828723890](https://github.com/evilsocket/opensnitch/issues/1315#issuecomment-2828723890)),
and the event of a failing call is sent
([`__handle_exit_execve`, lines 44 to 60](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L44-L60)).

x86_64 only.
Since commit [`41525b83`](https://github.com/evilsocket/opensnitch/commit/41525b8303a4ca43bb316fc60e1bff25ee3faa75) (2026-02-17)
`master` sends the exec event and skips the insert on arm, i386 and aarch64
([the guard, lines 117 to 120](https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L117-L120));
`v1.8.0` inserts on x86_64, arm and i386
([its guard, lines 120 to 164](https://github.com/evilsocket/opensnitch/blob/b404c4c6316760fa7bc415509d3f8d747f7dc9cc/ebpf_prog/opensnitch-procs.c#L120-L164)).
Every count here is x86_64.

### To Reproduce:

The shortest route is the public repository `Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction`.
Its workflow, `.github/workflows/reproduce-the-fault.yml`,
starts two jobs, `stock` and `patched`, on a hosted `ubuntu-26.04` runner,
and the two run the same steps and differ in one argument:
`stock` builds `ebpf_prog/opensnitch-procs.c` as the line under test ships it,
and `patched` builds that file with the patch that applies to that line.
A push runs `v1.8.0`;
`v1.7.2` and `master-a1353848` are run by starting the workflow by hand
and naming the line in its `line` box, which offers those three names and nothing else.
Both jobs check out the line, check the file's SHA-256, install the tools,
build the daemon and the kernel programs, write the two rules,
and start one listener and one daemon;
the step after those is the assertion,
so a red `stock` job with every step before it green is the fault,
and the `patched` job is the same run with the fix.
A job that stops in the setup step counts nothing and is not part of the fault.
The workflow's runs on all three lines are counted below,
and the hand steps below build `a1353848`,
the commit the installed daemon that showed this was built from.

The setup ([`scripts/build.sh`](https://raw.githubusercontent.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/6cacdc920e6e92b7a29708117e7ef614cc2d436f/scripts/build.sh#:~:text=try-control-with-an-empty-table))
makes one control try with the table empty;
the asserting step ([`scripts/assert.sh`](https://raw.githubusercontent.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/6cacdc920e6e92b7a29708117e7ef614cc2d436f/scripts/assert.sh#:~:text=empty-table-again))
makes ten tries with the table full
and one `empty-table-again` try after the sleeping programs have ended,
eleven tries in all when the setup passes,
because the fault is a race:
on that runner the `stock` job showed it on three of seven single tries,
and then on 15 of the 70 tries of seven runs of ten,
while two of those seven runs showed none.
Runs 12 and 13 showed none;
15 of their 20 tries were made with 1022 or 1023 of the 1024 places taken.
The 15 tries that showed the fault were all made at 1024 of 1024,
55 such tries in runs 11, 13, 14, 15, 16 and 17.
A green `stock` job is therefore not a refutation;
read its ten tries and the table count each one prints.
Runs 1 to 30 have been made, on all three lines, with the earlier two-change patch in the `patched` job.
Runs 5, 6, 7, 11, 14, 15, 16 and 17 failed on the asserting step on `v1.8.0`,
runs 4, 8, 9, 10, 12 and 13 passed it on `v1.8.0`,
run 3 failed there with exit code 2,
its table having held 235 of its 1024 places, and it counts nothing,
and runs 1 and 2 counted no try.
The thirteen runs of 2026-12-01 tested all three lines:
runs 18, 24 and 30 `v1.7.2`,
runs 19, 25 and 29 `master` at `a1353848`,
and runs 20 to 23 and 26 to 28 `v1.8.0`.
On `v1.7.2` their `stock` jobs judged the child as something else on 2 of ten tries in run 18,
on 3 in run 24 and on none in run 30;
on `master` on 4 in run 25 and on 2 in run 29 and on none in run 19;
and on `v1.8.0` on 5 in run 26, on 4 in run 28 and on none in runs 20 and 27,
which is 5 of 30 tries on `v1.7.2`, 6 of 30 on `master` and 9 of 40 on `v1.8.0`,
20 of the 100 tries of the ten runs of those thirteen that reached the asserting step.
In the twentieth run's `patched` job and in the `stock` jobs of runs 21, 22 and 23,
one job stopped in the setup step with exit code 2,
on the step's own check for a rule that queues, which read rules that were there as absent;
a stop there counts nothing and is not part of the fault.
No `patched` job among those has ever judged the child as something else:
the twelve that reached the asserting step on 2026-12-01 made 120 tries and misjudged none.
Run 31 ([50544995474](https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/actions/runs/50544995474)) is the first run with the mended patches, on `v1.8.0`:
its `stock` job failed on the asserting step with 10 of 10 full-table tries judged as something else at 1024 entries,
and its `patched` job passed it with 0 of 10 at 793 entries.
These counts of runs 1 to 30 were read from the runs on 2026-12-01,
and run 31's from its log on 2026-12-19.

The whole of this reproduction, sources included, is one script:
`reproduce-on-a-clean-machine.sh` in the public repository's `scripts/` folder.
It is run as root on a machine that nothing else of the probe has touched.

1. Build and install, from `a1353848`:

   ```sh
   cd proto && make ../daemon/ui/protocol/ui.pb.go
   cd ../daemon && go build -o opensnitchd . && install -m755 opensnitchd /usr/local/bin/
   cd ../ebpf_prog && make all "KERNEL_VER=$(uname -r)" \
     "KERNEL_DIR=/lib/modules/$(uname -r)/build" \
     "KERNEL_HEADERS=/usr/src/linux-headers-$(uname -r)/"
   install -m644 opensnitch.o opensnitch-procs.o opensnitch-dns.o /usr/lib/opensnitchd/ebpf/
   ```

   Write the two rules, `10-reject-parent` with `action` `reject` on
   `process.path` `/tmp/probe/parent`, and `20-allow-child` with `action` `allow`
   on `/tmp/probe/child`, into `/tmp/probe/rules`.
   Write the daemon's own `default-config.json` there with
   `Internal.FlushConnsOnStart` false, so that starting the daemon ends no
   connection that is already open.
   Then run it with no UI connected, so that its own `DefaultAction` allow
   decides whatever no rule matches:

   ```sh
   opensnitchd -debug -config-file /tmp/probe/config.json -rules-path /tmp/probe/rules
   ```

   Build the two probe programs, whose sources are
   [parent.c](https://raw.githubusercontent.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/6cacdc920e6e92b7a29708117e7ef614cc2d436f/sources/parent.c#:~:text=posix_fadvise)
   and
   [child.c](https://raw.githubusercontent.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/6cacdc920e6e92b7a29708117e7ef614cc2d436f/sources/child.c#:~:text=connect%20ok)
   in the public repository,
   at the paths the rules name:

   ```sh
   gcc -O1 -o /tmp/probe/parent parent.c
   gcc -O1 -o /tmp/probe/child child.c
   ```

   and start the listener the child connects to,
   [listener.py](https://raw.githubusercontent.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/6cacdc920e6e92b7a29708117e7ef614cc2d436f/scripts/listener.py#:~:text=s.accept%28%29)
   in the public repository:

   ```sh
   python3 listener.py 18080
   ```

2. Fill the table, in `bash`: start `/usr/bin/sleep 3600` in batches of 25 until
   `bpftool --json map dump name execMap | jq length` reads 1024,
   asking after every batch:

   ```sh
   while [ "$(bpftool --json map dump name execMap | jq length)" -lt 1024 ] && [ "$SECONDS" -lt 240 ]; do
       for _ in $(seq 1 25); do /usr/bin/sleep 3600 & done
       sleep 0.25
   done
   bpftool --json map dump name execMap | jq length
   ```

   which reads 1024.
   On a 4-processor hosted runner, 1100 started at once left 235 of 1024: run 3.
   If four minutes end before the table is full, the machine cannot show the fault,
   and the tries count nothing.
3. Run the program that forks, whose child execs `/tmp/probe/child` with a
   5.8 MB environment,
   and which drops the child's file from the page cache before the fork:

   ```sh
   /tmp/probe/parent /tmp/probe/child 5800000 0 18080
   ```

   The child connects to the loopback listener.
4. With the widened `execve`,
   on rented 2-processor machines every unpatched full-table arm reset the child's connection
   on 19 or 20 of 20 tries;
   on the hosted runner on 15 of 70 tries over seven runs of ten,
   and then on 20 of the 100 tries of the ten runs of 2026-12-01 that reached the asserting step.
   The child's own line reads `connect failed: errno 103 (Software caused connection abort)`,
   and the daemon's log holds
   `[eBPF exec event] ... /tmp/probe/parent -> [/tmp/probe/child <port>]` for the child's pid,
   followed by a verdict naming the reject rule.
5. End the 1100 programs, which is what empties the table, and run the same
   program again:

   ```sh
   pkill --full 'sleep 3600'
   sleep 4
   /tmp/probe/parent /tmp/probe/child 5800000 0 18080
   ```

   The log holds the child's path and the allow rule's verdict, and the
   connection is made.

### Post error logs:

The daemon's own two lines for one failing try, from run 17 of the workflow:

```text
[eBPF exec event] type: 1, ppid: <pid>, pid: <pid>, uid: 0, /tmp/probe/parent -> [/tmp/probe/child 18080]
✘ /tmp/probe/parent -> <port>:<address> => <address>:18080, mark: 0 (10-reject-parent)
```

The verdict for the try after the sleeping programs had ended names the child and the allow rule:
`✔ /tmp/probe/child -> <port>:<address> => <address>:18080, mark: 0 (20-allow-child)`.

The form's first instruction asks for `opensnitchd -check-requirements`.
Run as root on the clean rented machine with the daemon built from `a1353848` and kernel `7.0.0-28-generic`,
its output, with the colour codes off, is:

```text
	Checking system requirements for kernel version 7.0.0-28-generic
------------------------------------------------------------------------------

	Checking => CONFIG_KPROBES=y
	Checking => CONFIG_KPROBES_ON_FTRACE=y
	Checking => CONFIG_HAVE_KPROBES=y
	Checking => CONFIG_HAVE_KPROBES_ON_FTRACE=y
	Checking => CONFIG_KPROBE_EVENTS=y

	* kprobes	 ✔

	Checking => CONFIG_UPROBES=y
	Checking => CONFIG_UPROBE_EVENTS=y

	* uprobes	 ✔

	Checking => CONFIG_FTRACE=y

	* ftrace	 ✔

	Checking => CONFIG_HAVE_SYSCALL_TRACEPOINTS=y
	Checking => CONFIG_FTRACE_SYSCALLS=y
	Checking => CONFIG_TRACING=[my]
	Checking => CONFIG_EVENT_TRACING=[my]

	* syscalls	 ✔

	Checking => CONFIG_NETFILTER_NETLINK_QUEUE=[my]
	Checking => CONFIG_NFT_QUEUE=[my]
	Checking => CONFIG_NETFILTER_XT_TARGET_NFQUEUE=[my]

	* nfqueue	 ✔

	Checking => CONFIG_NETFILTER_NETLINK=[my]
	Checking => CONFIG_NETFILTER_NETLINK_QUEUE=[my]
	Checking => CONFIG_NETFILTER_NETLINK_ACCT=[my]
	Checking => CONFIG_PROC_EVENTS=[my]

	* netlink	 ✔

	Checking => CONFIG_INET_DIAG=[my]
	Checking => CONFIG_INET_TCP_DIAG=[my]
	Checking => CONFIG_INET_UDP_DIAG=[my]
	Checking => CONFIG_INET_DIAG_DESTROY=[my]

	* net diagnostics	 ✔

	* tracefs mount	 ✔
```

### Expected behavior (optional):

When the table is full,
a new program should evict an entry rather than have its insert refused,
so the exec event is sent after the new image is in place.
The failed-insert branch is unchanged: the mended change uses `BPF_MAP_TYPE_LRU_HASH`
keyed by the process id alone, which stops refusals and makes the insert and exit tracepoint agree;
it does not mend the failed-`execve` path.
An entry should leave, and its exit event be sent, only when its program's last thread ends,
whatever thread called `execve`.

### Screenshots:

None: the fault is read from the daemon's own log lines above.

### Additional context:

The reproduction is [Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction](https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction),
and the patch the `patched` job applies to the release's file is
[patches/on-v1.8.0.patch](https://raw.githubusercontent.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction/6cacdc920e6e92b7a29708117e7ef614cc2d436f/patches/on-v1.8.0.patch#:~:text=ends_thread_group).
Runs 1 to 30 of its workflow, on `v1.7.2`, `v1.8.0` and `master` at `a1353848`,
used the earlier two-change patch;
run 31, on `v1.8.0`, is the first with the mended patches:
its `stock` job misjudged the child on 10 of 10 full-table tries at 1024 entries and failed on the asserting step,
and its `patched` job misjudged it on 0 of 10 and passed;
what each of the earlier runs shows is under "To Reproduce".
On 2026-12-19 commit `6cacdc920e6e92b7a29708117e7ef614cc2d436f` of the public repository
replaced both patch files with the mended patches and updated the README to say which patch each line carries;
the file links to the public repository in this draft are pinned to that commit, which run 31 ran.
The mended patch is the file `patches/on-v1.8.0.patch` there,
and the README says which patch each line carries.

Fork is not intercepted, so a child before its `exec` is read from `/proc`
([opensnitch#736, comment 1241210645](https://github.com/evilsocket/opensnitch/issues/736#issuecomment-1241210645));
this report is about the exec event being received and then stored under the parent's image.
A related thread is open:
[opensnitch#1526, Incorrect process detected](https://github.com/evilsocket/opensnitch/issues/1526),
which holds reports of several different mismatches between a path and a command line,
and whether it is this fault is not shown there.

The mended change I tested keys the table with the process id alone,
so that the insert and the exit tracepoint agree,
lets the table evict rather than refuse a new program,
and sends the exit event and deletes the entry only when the exiting task is its thread group's last:

```c
struct {
    __uint(type, BPF_MAP_TYPE_LRU_HASH);
    ...
} execMap SEC(".maps");

static __always_inline u64 exec_key(void)
{
    return bpf_get_current_pid_tgid() >> 32;
}

#if LINUX_VERSION_CODE >= KERNEL_VERSION(6, 16, 0)
struct trace_sched_process_exit {
    struct trace_ev_common ext;
    char comm[TASK_COMM_LEN];
    int pid;
    int prio;
    bool group_dead;
};

static __always_inline bool ends_thread_group(struct pt_regs *ctx)
{
    return ((struct trace_sched_process_exit *)ctx)->group_dead;
}
#else
static __always_inline bool ends_thread_group(struct pt_regs *ctx)
{
    struct task_struct *task = (struct task_struct *)bpf_get_current_task();
    struct signal_struct *signal = NULL;
    int live = 0;

    (void)ctx;
    bpf_probe_read(&signal, sizeof(signal), &task->signal);
    if (signal == NULL) { return false; }
    bpf_probe_read(&live, sizeof(live), &signal->live);
    return live == 0;
}
#endif
```

with `exec_key()` used in `__handle_exit_execve`,
in `tracepoint__sched_sched_process_exit`,
in `tracepoint__syscalls_sys_enter_execve`
and in `tracepoint__syscalls_sys_enter_execveat`,
and `if (!ends_thread_group(ctx)) { return 0; }` in the exit handler after the `execMap` lookup and its `NULL` check,
before the heapstore lookup, exit event and delete.
`sched_process_exit` fires for every task that ends
([`do_exit()`, lines 917 to 941](https://github.com/torvalds/linux/blob/v6.16/kernel/exit.c#L917-L941)),
which is why the old key change could delete a live process's entry at a thread's exit;
the mended condition answers that with the tracepoint's `group_dead` from `6.16` on
([`sched_process_exit` in v6.16, lines 335 to 359](https://github.com/torvalds/linux/blob/v6.16/include/trace/events/sched.h#L335-L359),
absent in [v6.15, lines 331 to 333](https://github.com/torvalds/linux/blob/v6.15/include/trace/events/sched.h#L331-L333))
and with `signal->live` being zero before it,
which `do_exit()` decrements before the tracepoint fires
([lines 917 to 941](https://github.com/torvalds/linux/blob/v6.16/kernel/exit.c#L917-L941)).

Measured on rented machines on 2026-12-01, one try per shape and arm, on `master` at `a1353848` and on `v1.8.0`:

- a thread that is not the leader ending while its process lives: the mended patch kept the entry until the process ended;
  the earlier patch deleted it at the thread's end and logged an exit event for the live process;
- the leader ending first with `pthread_exit` while another thread runs on: the mended patch kept the entry until the process ended,
  where the stock file and the earlier patch dropped it at the leader's end;
- a single-threaded process ending: every arm removed the entry at the process's end;
- a thread that is not the leader calling `execve`:
  under the mended patch the daemon received the exec event naming the program the thread became and the connection was allowed;
  under the earlier patch the event was lost and the connection failed with `errno 103`.

The public reproduction's own steps at `v1.8.0` misjudged the child on 10 of 10 tries with the stock file
and on 0 of 10 with the mended file.
The mended file built in 63 of the 72 cells of upstream's build matrix over three refs, three variants and eight processor cells:
the nine `loongarch64` cells did not build (exit 2, in the kernel tree's own header, for stock and mended alike),
and the nine `i386` cells built against a 32-bit tree (exit 0, two warnings), not against a tree configured with the 64-bit default.
No cell failed for the mended file and not for stock,
and every building cell also compiled the tracepoint form.
Only the tracepoint form was loaded, because every machine of the measurement ran a kernel from `6.16` on;
the task-side form was compiled and never run.
What the mended change gives up:
entries are evicted by least recent use,
so a live program's entry can be evicted;
an evicted program's exit event never arrives,
and the daemon keeps its process id until it is both 20 seconds old and no longer alive, about 30 seconds after the program ends;
a program whose entry was evicted is attributed by reading `/proc/<pid>/exe` at its connection,
which is right only for a program that has not exec'd again;
and the condition adds a compile-time version test, one struct declaration and two forms to keep in step.
It does not mend the failed-`execve` path.
The change is measured on x86_64 only.
~~~

## References

The links into `evilsocket/opensnitch` are pinned to the commit the installed package was built from.
They were read in a clone at that commit on 2026-11-30.
The pages of `ebpf_prog/opensnitch-procs.c`,
`daemon/procmon/ebpf/events.go`,
`daemon/data/default-config.json` and issue 1315 were loaded in `agent-browser` on 2026-11-30,
and the text this record quotes from each was found in the rendered page.
The four line ranges on the two files are pinned to the lines read in the clone
and were not each opened on its own.

Every line range this record and its draft use was then opened again on 2026-12-01,
one link at a time in `agent-browser`,
and each landed on the lines its fragment names:
the page marked exactly that range,
and the text it printed for those lines is the file's own text,
line for line,
checked against the file fetched at the commit.
The ranges are these:
`L16-L21`,
`L44-L60`,
`L66-L87`,
`L136-L160`,
`L200-L204` of `ebpf_prog/opensnitch-procs.c`;
`L70-L83` of `ebpf_prog/common.h`;
`L157`,
`L194-L199`,
`L299-L308` of `daemon/procmon/ebpf/events.go`;
`L35-L38` of `daemon/data/default-config.json`;
and `L269-L275` of `daemon/procmon/cache_events.go`.
Every source link in the draft was opened again on 2026-12-19 in `agent-browser`,
and each landed on its text:
the upstream ranges were checked line for line against the files fetched at their commits,
and the public repository's links were pinned to commit `6cacdc920e6e92b7a29708117e7ef614cc2d436f`,
which run 50544995474 ran.
The added ranges are:
`L136-L138`,
`L200-L201`,
`L69` and `L117-L120` of `ebpf_prog/opensnitch-procs.c` at `a1353848`;
`L8`,
`L15` and `L16` of `ebpf_prog/common.h`;
`L190-L205` of `daemon/procmon/ebpf/find.go`;
`L541-L554` of `daemon/main.go`;
`L120-L164` of `ebpf_prog/opensnitch-procs.c` at `v1.8.0`;
commit `41525b83` of `evilsocket/opensnitch`;
`L950-L1004`,
`L845-L905` and `L1156` of Linux `v6.16` `fs/exec.c`;
`L917-L941` of Linux `v6.16` `kernel/exit.c`;
`L335-L359` of Linux `v6.16` `include/trace/events/sched.h`;
and `L331-L333` of Linux `v6.15` `include/trace/events/sched.h`.
The public repository's selection links are
`ends_thread_group` in `patches/on-v1.8.0.patch`,
`posix_fadvise` in `sources/parent.c`,
`connect ok` in `sources/child.c`,
`try-control-with-an-empty-table` in `scripts/build.sh`,
`empty-table-again` in `scripts/assert.sh`,
and `s.accept()` in `scripts/listener.py`,
each at commit `6cacdc920e6e92b7a29708117e7ef614cc2d436f`,
and the page showed each quoted text after its fragment.

[src-table]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L16-L21
[src-insert]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L136-L160
[src-exit]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L44-L60
[src-delete]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L66-L87
[src-path]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/ebpf/events.go#L299-L314
[src-queue]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/ebpf/events.go#L157-L199
[src-default-config]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/data/default-config.json#L35-L38
[src-lookup]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/ebpf/find.go#L190-L205
[src-verdict]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/main.go#L548-L552
[issue-1315]: https://github.com/evilsocket/opensnitch/issues/1315
[repo-public]: https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction
