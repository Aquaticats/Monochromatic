# A Git hook under the `git` AppArmor profile cannot read any process's command line

## Status

Recorded 2026-12-08T14:22:00-05:00.
AppArmor parser 4.1.8,
the `git` profile of the apparmor.d set in enforce mode,
and Git 2.56.1 at `/usr/bin/git`.
A process inside that profile reads `/proc/<pid>/stat` of any process of this account,
and every `/proc/<pid>/cmdline` read is denied,
the hook's own included.
The probe in section `Status` reproduces it,
and the reading this repository took instead is the first workaround.

## Symptom

A `pre-receive` hook of a throwaway bare remote writes what it can read,
and the push's client shows each refusal as a `remote:` line:

```text
remote: hooks/pre-receive: line 5: /proc/self/attr/current: Permission denied
remote: hooks/pre-receive: line 7: /proc/self/cmdline: Permission denied
remote: hooks/pre-receive: line 11: /proc/3233085/cmdline: Permission denied
remote: hooks/pre-receive: line 15: /proc/1/cmdline: Permission denied
```

The same hook's reads of `/proc/self/stat` and `/proc/<ppid>/stat` succeed in that run,
so the refusal is not a missing file,
a descriptor limit,
or a mount option of `/proc`.
It is the profile,
and it covers the hook's own command line as well as every other process's.
A tool that names a process by its words inside a Git hook therefore has no words to name.

## Root cause

1. The profile attaches when `/usr/bin/git` is executed.
   Its declaration at `/etc/apparmor.d/git:16` begins:

   ```text
   profile git /{{,usr/}bin/git,{,usr/}bin/git-*,...} flags=(...)  {
   ```

   So `git-receive-pack`,
   the shell Git runs the hook with,
   and everything that shell starts are all inside `git`.
   Read from an unconfined shell,
   a sleeping `pre-receive` answers `git (enforce)` at `/proc/<pid>/attr/current`.
2. `@{pid}` in apparmor.d is a glob over pid digits,
   not the reading process's own number.
   Its definition at `/etc/apparmor.d/tunables/kernelvars:16` begins:

   ```text
   @{pid}={[1-9],[1-9][0-9],[1-9][0-9][0-9],...}
   ```

   The comment above it names the value `@{pid}`,
   so a rule written with `@{pid}` covers every process of the account.
3. The profile grants `stat` and names no `cmdline` at all.
   `/etc/apparmor.d/local/git:28` is `owner @{PROC}/@{pid}/stat r,`,
   `/etc/apparmor.d/local/git:58` is `@{PROC}/1/stat r,`,
   and a search of `/etc/apparmor.d/git`,
   of its includes `abstractions/attached/base` and `abstractions/app/git`,
   and of `/etc/apparmor.d/local/git` finds no `cmdline`.
   AppArmor denies what a profile does not name,
   so the kernel answers `EACCES`,
   and the shell prints `Permission denied`.

## Verification

Versions:
AppArmor parser 4.1.8 (`apparmor_parser --version`),
Git 2.56.1,
profile `git` in enforce mode.
The harness is a bare remote of a throwaway fixture whose `pre-receive` is this:

```sh
#!/bin/sh
record="$1"
{
printf 'own cmdline: '
read -r own < /proc/self/cmdline 2>/dev/null && printf 'read\n' || printf 'denied\n'
printf 'own stat: '
read -r stat < /proc/self/stat && printf 'read\n' || printf 'denied\n'
printf 'parent cmdline: '
read -r up < /proc/$PPID/cmdline 2>/dev/null && printf 'read\n' || printf 'denied\n'
printf 'parent stat: '
read -r upstat < /proc/$PPID/stat && printf 'read\n' || printf 'denied\n'
printf 'pid 1 cmdline: '
read -r one < /proc/1/cmdline 2>/dev/null && printf 'read\n' || printf 'denied\n'
} >> "$record" 2>&1
exit 0
```

Reads that fail,
each with the line its shell printed:

- `/proc/self/cmdline`:
  `hooks/pre-receive: line N: /proc/self/cmdline: Permission denied`;
- `/proc/<ppid>/cmdline`:
  `hooks/pre-receive: line N: /proc/<number>/cmdline: Permission denied`;
- `/proc/1/cmdline`:
  `hooks/pre-receive: line N: /proc/1/cmdline: Permission denied`;
- `/proc/self/attr/current`:
  `hooks/pre-receive: line N: /proc/self/attr/current: Permission denied`,
  so a hook cannot even say which profile it is in.

Reads that work in the same run:

- `/proc/self/stat` and `/proc/<ppid>/stat`,
  and by the same rule every living ancestor's `stat`,
  which a chain walk needs;
- an ancestor that has ended is a file the walk cannot read,
  and the probe read living ancestors only,
  so this page claims nothing about what a vanished process's entry answers.

## Verified workarounds

### Read `/proc/<pid>/stat` and nothing else

The fields a chain needs are all in that line:
`pid`,
`comm` between the first `(` and the last `)`,
the state,
`ppid`,
`pgrp`,
the session,
and the start time.
A record of who carried a push can hold each process's number,
its parent's number,
and its name,
and its caller matches those against the numbers it wrote itself.

The tradeoff is the argument list,
which is gone.
Two processes of the same program are told apart by their numbers and their parents,
never by the words they were started with,
so a program that renames itself is named by `comm` alone,
which the kernel truncates to fifteen bytes.
A control that wants to say "this is the commit service" cannot ask the release code's own test of the service words
(`git_policy_cli::service::service_main::is_service_start`) from inside the hook,
and must ask something the `stat` fields answer.

### Widen `local/git` for this workstation

The rule that would end the refusal is one line in the profile's own local file,
and the coordinating session loads it,
never a round:

```text
# /etc/apparmor.d/local/git
owner @{PROC}/@{pid}/cmdline r,
```

Its tradeoff is the reach:
every confined Git child on this machine could then read every owned process's command line,
which is more than naming a chain needs,
and any test that rests on it depends on a grant this repository cannot check on another machine
or in the gate's container.
The round that met this refusal took the first workaround for that reason.

## What does not work

- Reading the hook's own command line:
  the profile does not exempt the reading process,
  so `/proc/self/cmdline` is denied like any other.
- Deciding by `/proc/self/attr/current` from inside the hook:
  denied,
  as above.
- `aa-exec` to enter another profile:
  not attempted,
  because a profile transition needs a privilege this account does not hold,
  and a round here never uses `sudo`.
- Assuming an `owner` rule widens it:
  `owner` matches the file's owner and the reader's uid,
  and a path the profile does not name is denied whatever qualifier the reader wishes it had.

## Upstream filing decision

Nothing is filed,
and this subsection walks the six constraints because the audit trail is the point.

1. **Is it really upstream's fault?**
   No.
   AppArmor denies what a profile does not name as its documented behaviour,
   and the profile that decides here is this workstation's `/etc/apparmor.d/local/git`,
   which the coordinating session maintains.
2. **Can upstream fix it?**
   Not applicable,
   because there is no upstream defect to fix.
3. **Are they supporting this use case?**
   The project documents that a confined program reads only what its profile names,
   which is exactly this behaviour.
4. **Would the repo welcome our contribution?**
   Not reached,
   because nothing of ours belongs in that tracker.
5. **Will they likely fix it?**
   Not reached,
   for the same reason.
6. **Have we prototyped a minimal fix?**
   The minimal fix is the one-line `local/git` rule in section `Upstream filing decision`,
   and it is the host owner's to load,
   not a patch to another project.

`.out-of-scope/` was checked,
and it holds no entry that names AppArmor or Git hooks,
so no exemption applies and none is needed.
Nothing is posted anywhere,
so no person's account is put in front of anyone.
