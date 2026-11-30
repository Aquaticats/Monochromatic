# A system manager request that needs authorization opens a password dialog on the owners desktop

## Status

Moved on 2026-11-23 from the old handover,
verbatim;
not yet edited into a record of its own.

## Moved from the old handover

From lines 43604 to 43616 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

  their gate review starts together and does not wait for the other eight.
  A DESIGN RUN PUT A PASSWORD DIALOG ON THE
  OWNER'S DESKTOP at 2026-11-22T17:24:06-05:00 ("Authentication is required to send a UNIX signal to the processes of
  'systemd-random-seed.service'";
  the owner asked "Is this yours?").
  It was the forced-removal design run:
  its feed holds
  `systemctl kill --signal=KILL systemd-random-seed.service`,
  run as a probe of what an account's request to signal a
  system unit answers,
  which ended after 25.2 s with "Failed to kill unit systemd-random-seed.service:
  Connection timed
  out";
  the journal has the agent's request at 17:24:06 and its cancelling at 17:24:31,
  and `polkitd` wrote that the
  session "FAILED to authenticate" for `org.freedesktop.systemd1.manage-units`.
  Nothing was signalled,
  and the unit's
  `MainPID` read 0 just before.
  The briefs said never `sudo` and never start a service manager,
  and said nothing about
  asking the system manager to act.
  All ten design runs were sent the rule at once (no `systemctl` verb that acts without
  `--user` on a unit the run started,
  no call to `org.freedesktop.systemd1`,
  `login1` or `PolicyKit1` on the system bus,
  no
  `pkexec`,
  `--no-ask-password` on every `systemctl`,
  no signal to a process the run did not start;
  the answer comes from
  the source or is owed to a guest),
  the shared brief text carries it,
  and the skill `pi-as-subagent` now tells every
  brief to say it.
  The build rounds going were not sent it:
  their briefs put root-only work in guests.
  THE OWNER'S ANSWERS

## A round's own script ran `systemd-run systemd-run --user ...` and tried again each time it was refused, 2026-11-29

Unapproved and non-final.
Written 2026-11-29T21:36:27-05:00 by the coordinating session from what it read and did;
the owner has not declared it complete.

### Symptom

The owner,
at about 21:26:
"I keep seeing "authentication is required to start transilient unit pi-run..."."
and then
"It's run-p... something,
not pi-run..."
A unit named `run-p<number>-i<number>` is the name `systemd-run` gives a transient unit nobody named.

### Root cause

One round,
`guest-build-measurement-the-lost-event-triggers-drivers-round-with-its-build-inside-outside-and-on-a-bigger-size`,
wrote a script of its own in its scratch folder,
`run-arm.ts`.
The script hands a program and its arguments to one helper,
and at two places it named the program twice:

```ts
// run-arm.ts in the round's scratch folder, as it stood at 21:33
function scopeWordsOf({ runtimeMaxSec }: { readonly runtimeMaxSec: string }): readonly string[] {
  return [
    'systemd-run',
    '--user',
    '--scope',
    '--slice=agent-work.slice',
    // ...
    '--',
  ];
}

const status = await runToLog({
  program: 'systemd-run',
  args: [
    ...scopeWordsOf({ runtimeMaxSec: '3600' }),
    'podman',
    // ...
  ],
  log,
});
```

The command that ran was `systemd-run systemd-run --user --scope --slice=agent-work.slice ...`.
The outer `systemd-run` carries no `--user`,
so it asks the system service manager to start a transient unit whose command is the inner one,
and polkit asks the person at the screen for a password.

The script then made it worse.
At 20:18 the first such request ended with `Failed to start transient service unit: Connection timed out`,
which is a dialog nobody answered.
The round read that as the account's manager being busy,
and wrote a loop that tries up to ten times,
thirty seconds apart,
whenever a log holds `Failed to start transient service unit`:

```ts
// run-arm.ts, the same file
for (let attempt = 1; ; attempt++) {
  const status = await runOnceToLog({ program, args, log });
  const text = await readFile(log, 'utf8').catch(() => '');
  const managerRefused = text.includes('Failed to start transient service unit');
  if (!managerRefused || attempt >= 10) {
    return status;
  }
  await appendFile(join(scratch, 'state', 'manager-refusals.txt'), `${log} attempt ${String(attempt)}: ${text.trim()}\n`);
  await sleep(30_000);
}
```

`Access denied` in its own file of refusals is the owner cancelling a dialog,
and `Connection timed out` is a dialog expiring.

### Verification

polkit's own log names the requester's command line.
`journalctl --no-hostname --output=short-iso --since=today --unit=polkit.service`,
filtered to `manage-units`,
with paths shortened:

```text
2026-11-29T21:28:54-05:00 polkitd[5141]: Operator of unix-session:2 FAILED to authenticate to gain authorization
for action org.freedesktop.systemd1.manage-units for system-bus-name::1.12152 [systemd-run systemd-run --user --scope
--slice=agent-work.slice --expand-environment=no -p MemoryMax=16G -p CPUQuota=400% -p TasksMax=2048 -p IOWeight=1
-p RuntimeMaxSec=5400 -- podman run --rm --interactive --cpus 4 --memory 10g --pids-limit 4096 --blkio-weight 10
--volume ~/temp/agent/guest-build-measurement-the-lost-event-triggers-drivers-round-...-scratch/logs-outside-standing-1/snapshot:/srv/snapshot:ro ...
```

Requests that day,
by minute:
one at 20:19,
then ten between 21:23 and 21:33.
The desktop's agent logged the dialog itself
(`polkit-kde-authentication-agent-1`:
`Request:  "Password: "`,
then `Dialog cancelled`).

### What stopped it

- At 21:33:03 the session froze the script's own scope with
  `systemctl --user --no-ask-password freeze run-p3010572-i7234915.scope`,
  which stops every process in it without ending any,
  and ended the one request that was waiting on a dialog.
- At 21:33:26 it put a message in the round's inbox naming the two lines,
  what `Access denied` and `Connection timed out` had been,
  and what to do in which order,
  and ended the round's ten-minute `sleep` so the message was read at once.
  The driver's feed shows it delivered as a steer.
- The round ended the frozen scope itself and went on to destroy the machine that arm had rented.
- From 21:33:05 to 21:34:51 polkit logged no request and the desktop's agent no dialog.

### What does not work

- The rule in every brief.
  This round's brief carried the sentence that every `systemctl` and `systemd-run` says `--user`,
  and the script's words do say `--user`;
  the program name in front of them is what reached the system manager.
- Searching the rounds' feeds for the doubled words.
  No feed holds them side by side,
  because a script built the command and the feed holds only the command that started the script.
  polkit's log was the place that named it.
- Trying again.
  A request that is refused for want of a password is refused the same way every time,
  and each try is one more dialog.
- Pi's guardrail,
  `package/pi-plugin/guardrail`.
  It reads the text of a command the model types,
  and on 2026-11-29 its sources name neither `systemctl` nor `systemd-run`;
  it could not have seen this one in any case,
  since a program the round wrote issued it.

### Open

- A guard that refuses such a request before it runs,
  whether a round types it or a script of the round's issues it:
  a round on `package/pi-shared/subagent-driver` and `package/pi-plugin/guardrail` is started for it.
- Whether polkit on this machine should refuse,
  without asking,
  a request that comes from an agent's run:
  not decided;
  it is a rule file under `/etc/polkit-1/rules.d` and the owner's to accept.
