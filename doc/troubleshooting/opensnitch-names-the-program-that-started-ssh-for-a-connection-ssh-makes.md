# OpenSnitch 1.9.0 asks about `scp` for a connection that `ssh` makes, and a prompt nobody answers is a deny

## Status

Incomplete and unapproved,
written 2026-11-30T13:02:23-05:00 by the coordinating Claude session.
Done and checked:
the count of deny answers from the daemon's log,
the trace of which process connects,
two allow rules installed and proved with real connections.
Added 2026-11-30T13:58:21-05:00 by the same session:
the daemon's source read at the installed build's commit,
the fill of its kernel table measured,
and the pushes the commit service had refused that day counted and compared with a reject verdict.
Added after the owner's three answers of that day at about 14:02:
a precedence allow for `/usr/bin/git` to port 443,
proved,
and a restart of the daemon when its table refuses inserts.
Open:
the daemon was not seen storing the earlier image,
since it logs no verdict at its log level,
and two probes at 13:45 did not reproduce it;
the upstream filing decision is not walked to its end.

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

The log does not say whether an answer was a click or a timeout.
The GUI's settings on this machine (`~/.config/opensnitch/settings.conf`) read
`default_action=0` (deny) and `default_timeout=30`,
so a prompt nobody answers within thirty seconds is a deny for that one connection.
The daemon's own `DefaultAction` is `allow`,
which applies only while no GUI is connected.

The owner saved an allow rule for `/usr/bin/scp` by hand at 12:20 on 2026-11-30,
and wrote:
"A lot of things were blocked on opensnitch [...] You should have pre-allowlisted things in opensnitch,
even if your limits ran out midway."

## Root cause, as far as it is traced

`scp` opens no connection.
It starts `ssh` in a child process,
and that child connects.
Traced with `strace` on this machine (OpenSSH 10.6p2),
against a closed loopback port so nothing left the machine:

```text
execve("/usr/bin/scp", ["scp", "-o", "BatchMode=yes", ...
[pid <child>] execve("/usr/bin/ssh", ["/usr/bin/ssh", "-x", "-oPermitLocalCommand=no", ...
[pid <child>] connect(3, {sa_family=AF_INET, sin_port=htons(9), ...
```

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

The kernel program keeps a table of running programs with 1024 places ([the table][src-table]):

```c
// ebpf_prog/opensnitch-procs.c, lines 16 to 21
struct {
    __uint(type, BPF_MAP_TYPE_HASH);
    __type(key, u64);
    __type(value, struct data_t);
    __uint(max_entries, 1024);
} execMap SEC(".maps");
```

At the start of an `execve` it puts the caller into that table.
When the table refuses the insert it sends the event to the daemon at once,
before the new program's image is in place ([the insert][src-insert]):

```c
// ebpf_prog/opensnitch-procs.c, lines 136 to 138 and 159 to 160
    u64 pid_tgid = bpf_get_current_pid_tgid();
    // in case of failure adding the item to the map, send it directly
    if (bpf_map_update_elem(&execMap, &pid_tgid, data, BPF_ANY) != 0) {
        bpf_ringbuf_output(&events, data, sizeof(*data), 0);
    }
```

For a caller that is in the table the event leaves when the `execve` ends.
For one that is not,
nothing more is sent ([the end of the call][src-exit]):

```c
// ebpf_prog/opensnitch-procs.c, lines 46 to 49
    u64 pid_tgid = bpf_get_current_pid_tgid();
    struct data_t *proc = (struct data_t *)bpf_map_lookup_elem(&execMap, &pid_tgid);
    // don't delete the pid from execMap here, delegate it to sched_process_exit
    if (proc == NULL) { return; }
```

The daemon turns an event into a process by reading `/proc/<pid>/exe` first.
It uses the file name the event carries only when that read fails ([the path][src-path]):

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

Until an `execve` passes its point of no return,
`/proc/<pid>/exe` of a forked child is the image of the program that forked it.
So when an event leaves at the start of the `execve`
and the daemon reads it before the `execve` ends,
the child is stored under the forking program's path:
`/usr/bin/scp` for the child that becomes `ssh`.
A connection is then matched by process id against that store ([the lookup][src-lookup]),
and the rules are asked about the stored path.

So this record's title holds under two conditions,
both read from the source and not yet seen together on this machine:
the table refuses the insert,
and the daemon reads the event before the `execve` ends.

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

[src-table]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L16-L21
[src-insert]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L136-L160
[src-exit]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch-procs.c#L44-L60
[src-path]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/ebpf/events.go#L299-L314
[src-lookup]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/ebpf/find.go#L190-L205
[src-verdict]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/main.go#L548-L552

## Verification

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

## Verified workarounds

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
so a deny or reject the owner writes for one of these paths still wins;
an allow without precedence never beats a matching reject
([the record of the toolchain allowances](opensnitch-1-8-auto-reject-blocks-toolchain-updates.md)).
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
  the first ended with status 128 after 12 ms and after 13 ms,
  `errno=Software caused connection abort`.
- After it,
  at 14:03:22,
  the first connected:
  status 128 after 226 ms and after 259 ms with `fatal: Could not read from remote repository.`,
  which is the server on port 443 not speaking the `git://` protocol.
- After it,
  the second,
  to the `git://` port,
  was still refused after 36 ms and after 20 ms with the connection abort.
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
The watch unit `watch-opensnitch-program-table-fill-2026-11-30` starts five programs every five minutes and looks each up in the table;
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
  then 30 of 30 with the usual environment in turn with 30 of 30 with 1.44 MB of padding in the environment,
  which the kernel copies inside each `execve` before the new image is in place.
  The table was not refusing inserts at that time,
  so these probes could not show the effect and clear nothing.
- Answering from the session after the fact.
  A prompt lasts thirty seconds,
  and the session was out of its usage limits from about 10:25 to 12:35 that day.

## What is open

- See the daemon store the earlier image.
  That needs its debug log,
  which prints every destination and command line,
  or a guest where the table can be filled and a table that never refuses an insert tried as the fix.
  The owner answered "Start the round (Recommended)" on 2026-11-30:
  one round on a rented machine,
  with nothing changed on this workstation and nothing filed upstream.
- Whether pushes are still refused with the port 443 rule in place:
  count the commit service's `unable to access` lines after 2026-11-30T14:03:07-05:00.
- "Look into expanding the table or something",
  the owner's words:
  the table's size is a number in the kernel program's source,
  so a larger table means building that program again.
  The round named in the next item looks into it,
  and into a table that never refuses an insert.
- Why about two thirds of the table's entries outlive their process.
- Programs that only start connectors and hold no allow rule:
  `make`,
  `sudo`,
  `xargs` and the service manager (`/usr/lib/systemd/systemd`).
  When the daemon judges a connection under one of them the GUI prompts.
  The check before a hand-out reports them and fails nothing,
  and no rule was added for them:
  which of them may reach the network is the owner's decision.
- A watch writes the table's fill to disk every five minutes
  (unit `watch-opensnitch-program-table-fill-2026-11-30`,
  to `~/temp/agent/watches-that-outlive-a-claude-code-restart-2026-11-30/keep/opensnitch-program-table-fill.tsv`),
  so the next refused push can be set beside the table's state at that minute.
- Give the check a home in the repository.
  `package/wg/cli-quicker` owns the generated allow rules and already inspects the rules folder;
  a subcommand that takes program paths and prints the daemon's answer for each would replace the script this session ran from scratch.
  Issue 6787 asks for it.
- Before any hand-out of rounds,
  run that check over the programs the rounds' briefs name,
  and add what is missing first.
- A watch that outlives the session writes each new deny answer to disk
  (unit `watch-opensnitch-deny-answers-2026-11-30`,
  to `~/temp/agent/watches-that-outlive-a-claude-code-restart-2026-11-30/keep/opensnitch-deny-answers.txt`).

## Upstream filing decision

Not walked to its end.
Nothing is filed and nothing is drafted,
and filing stays the owner's decision.

Searched on 2026-11-30 at 13:45 in `evilsocket/opensnitch`,
issues and pull requests,
open and closed,
for:
`execMap`,
`execMap full`,
`wrong process path fork exec`,
`parent process path instead of child`,
`max_entries 1024 execMap`,
`sys_exit_execve event lost`,
`scp ssh process path`,
`git-remote-https /usr/bin/git`.

- Two issues name `execMap`.
  Issue 1481 is about the kernel program failing to load on Debian trixie.
  Issue 1315,
  closed 2025-04-27 and read whole with its 21 comments,
  is about a wrong user and a wrong process on 1.7.0-rc.2:
  the maintainer traces the wrong user to the connection cache and names a fix for it.
  A commenter's debug log shows one event per folder of `PATH` that an `execve` was tried in,
  and a connection matched to the path of a try that failed;
  the maintainer answers that those tries are expected.
  The same commenter writes that they did not see a full table,
  and nobody in the thread reports one.
- No pull request names `execMap`.
- The last commit to the kernel program is `41525b8303` of 2026-02-17,
  older than the installed build,
  so the installed build holds the current code.
- No comment claiming work on this was found,
  and no branch was searched.

The six constraints wait for two things:
the effect seen once,
and a prototype,
which needs a guest.
