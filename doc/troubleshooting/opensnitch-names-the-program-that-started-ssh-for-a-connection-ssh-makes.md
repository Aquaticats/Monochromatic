# OpenSnitch 1.9.0 asks about `scp` for a connection that `ssh` makes, and a prompt nobody answers is a deny

## Status

Incomplete and unapproved,
written 2026-11-30T13:02:23-05:00 by the coordinating Claude session.
Done and checked:
the count of deny answers from the daemon's log,
the trace of which process connects,
two allow rules installed and proved with real connections.
Open:
the daemon's code path was not read,
so the root cause is traced only from outside;
the upstream filing decision is not walked.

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

Why the daemon holds the earlier name is not read from its source.
That is the open part of this record:
the installed build is `opensnitch-git 1.8.0.r224.a1353848` (it reports version 1.9.0),
with `ProcMonitorMethod` set to `ebpf`,
and the place to read is how the daemon learns of an `execve` and when.
The earlier names in the list fit the same shape and are no proof of it:
`fish`,
`bash` and `systemd-run` start other programs and connect to nothing themselves.

A consequence that follows from the shape,
not measured:
a reject or deny rule on a program that only starts a connector can answer for the connector.
This machine has such a rule,
`reject-git` on `/usr/bin/git`,
kept at the owner's choice;
`git` starts `git-remote-https` and `ssh` for its connections.
Whether pushes or fetches were rejected through it is not known.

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

## What does not work

- Allowing only the program that connects.
  `ssh` was allowed the whole time and `scp` was still asked about.
- An allow rule for `virtqemud`.
  None was written:
  the prompts came from a round that started guests on this machine,
  which rounds here do not do,
  and the round was told to stop.
- Answering from the session after the fact.
  A prompt lasts thirty seconds,
  and the session was out of its usage limits from about 10:25 to 12:35 that day.

## What is open

- Read the daemon's source for how a process is named at the moment of a connection,
  and say whether the earlier name is a race or a design.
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

Not walked.
The source trace comes first,
since whether this is the daemon's fault,
and whether a fix fits its design,
cannot be said from outside.
Nothing is filed and nothing is drafted.
