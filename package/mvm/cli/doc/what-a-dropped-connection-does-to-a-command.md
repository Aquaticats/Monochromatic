# What a dropped connection does to a command

A command streamed by `mvm run-commit` on a machine reached over a connection
that can drop belongs to the guest,
not to the connection.
On Google Cloud the command starts detached in the guest under `src/backend/gcloud/run-commit-guest-runner.ts`,
with its standard output,
standard error and exit status kept in files of a run folder inside the guest.
The caller reads those files through framed records on standard output and
commits a chunk's byte offset only after the chunk reached its own standard output or standard error,
so a connection that drops loses neither a byte nor prints one twice.

## What each backend does

Read from the source on the branch on 2026-12-25:

- gcloud:
  `streamGcloudCommand` used one `gcloud compute ssh --command=...` call and took its exit status,
  so a dropped connection ended the command with SSH's own 255 and the work was lost.
  It now runs the detached guest runner and reconnects from committed offsets;
  a machine the listing no longer names,
  or names stopped or terminated,
  ends the run with exit status 121 and a sentence saying the machine is gone.
  Before a reconnect the listing is asked again with pauses for a bounded time
  when it got no answer (its own deadline ended it,
  a signal ended it,
  or its JSON stopped in the middle):
  a late listing on this computer says nothing about the machine,
  so the connection keeps trying instead of ending the run.
  When every try stayed without an answer,
  the line says this computer got no answer from gcloud,
  not that the machine is gone.
  Its streamed connection now passes `ServerAliveInterval=15` and `ServerAliveCountMax=3`:
  to `ssh` itself where the account's runtime folder admits a socket,
  and as `--ssh-flag` to `gcloud compute ssh` otherwise.
- beam:
  `streamBeamCommand` runs `beam vm exec`,
  which carries the guest command on Beam's own API session,
  not an SSH connection from this computer;
  mvm's source has no separate keep-alive or reconnect there,
  and Beam's own CLI reports the guest command's exit status.
  Left as it was.
- **AWS** (branch `feat/mvm-cli-aws-makes-reaches-and-ends-a-machine`,
  file `ssh-through-session.ts`):
  `ssh` runs over `aws ssm start-session` with `ServerAliveInterval=30` and `ServerAliveCountMax=20`.
  A silent command held there from 04:35 to 05:45,
  4,200 seconds,
  on this computer,
  so this computer and its firewall end no silent connection as such.
  Its `ssh` still carries one command per connection and does not reconnect;
  when `ssh` exits 255,
  `streamAwsCommand` asks Amazon whether the machine still runs,
  with three bounded tries inside a 120-second wait.
  When Amazon gives no answer,
  the run says the connection broke and Amazon could not be asked,
  and ends with status 123.
  A machine that no longer runs gives the gone sentence and status 121,
  with its reason from the instance's `StateReason.Code` and its spot request's `Status.Code`:
  Amazon taking back a spot machine,
  a shutdown from inside,
  a shutdown through the API,
  or no reason known when Amazon gives none.
  A machine that still runs is asked over one short second connection for the command status file:
  a whole status there,
  including the command's own 255,
  ends the run with that status,
  pulling its results and keeping its template rule as for any other status;
  a failed second connection or no readable status gives the broken-connection sentence and status 123.
  The lost statuses are lost-command statuses,
  so no result is pulled and no template is kept.
  [One such run](../../../../doc/troubleshooting/amazon-spot-machine-taken-back-during-a-run-commit.md)
  is recorded.
- **hetzner** and **ovh**:
  `exec` runs one `ssh` command per call with only `ConnectTimeout=10` in `sshBaseOpts` and `ovhSshBaseOpts`;
  neither has a reconnect or a detached guest command,
  so a dropped connection ends the command there too.
  Neither backend has a `run-commit` port.
- libvirt:
  `run-commit` runs the command through the QEMU guest agent
  (`src/backend/libvirt/run-commit-command-stream.ts`),
  not a dropable network connection from this computer,
  and answers the command's captured output and status.
  Left as it was.
- **podman**,
  **beam-container**,
  **gcloud-run**:
  container routes run through their host's own exec,
  not a dropable SSH connection from this computer.

## Why a session broke off after about twenty minutes

The `gcloud compute ssh` call passed `-F /dev/null`,
the managed key,
`UserKnownHostsFile`,
`StrictHostKeyChecking=accept-new`,
`IdentitiesOnly=yes`
and `ConnectTimeout=10`,
and no `ServerAliveInterval` or `ServerAliveCountMax` (`src/backend/gcloud/ssh-arguments.ts` before this change).
The kept connection used for `exec`,
`push` and `pull` already passed `ServerAliveInterval=5` and `ServerAliveCountMax=3`
(`kept-ssh-connection-opener.ts`),
but the streamed `run-commit` command went through `gcloud compute ssh` and had neither.
A silent connection with no keep-alive looks idle to a relay or firewall on the way;
Google's IAP tunnel is such a relay.
This computer's firewall is not the cause:
a silent Amazon Session Manager session with keep-alives held for 4,200 seconds on the same computer.
The keep-alive added to the streamed connection
(`streamSshKeepAliveOptions` in `run-commit-detached-stream.ts`) is measured
against that 4,200-second hold and against the 19 to 21 minute breaks:
a message every 15 seconds keeps the session non-idle,
and three unanswered messages end a dead connection within 45 seconds instead of hanging forever.
The same two options sit in `gcloudOpenSshOptionTokens`
(`src/backend/gcloud/ssh-arguments.ts`),
so every OpenSSH call of this backend carries them.

## The statuses of a lost or killed run

`RUN_COMMIT_MACHINE_GONE_EXIT_STATUS` is `121`:
the listing no longer names the machine.
`RUN_COMMIT_NO_RECORD_EXIT_STATUS` is `122`:
no connection carried a record for the bounded retry window,
so the guest runner never answered and the command probably did not start.
`RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS` is `123`:
the guest runner had answered and the command had started,
then no connection carried a record for the bounded retry window,
so the command may still be running in the guest.
`DETACHED_COMMAND_KILLED_EXIT_STATUS` is `137`:
the shell around the command died,
or a machine restart left its process number or already-read bytes behind without a running lock;
the reader never starts such a command again.

`0` is success,
`1` is mvm's own failure,
`3` is a machine that may still stand,
`75` is a busy checkout,
`125` is a command that never started,
and `130` or `143` are interrupted runs.
A command can itself choose 121,
122,
123,
125 or 137,
because a Unix process has only 256 statuses;
the sentence on standard error names the machine and what happened,
so the readings are told apart by the words.

The bounded retry window is two minutes (`STREAM_GIVE_UP_MS`,
matching the measured SSH readiness bound of 120 seconds in `run-commit-ssh-ready.ts`),
overridable for tests through `MVM_GCLOUD_STREAM_GIVE_UP_MS`.
The pause between connection attempts starts at 250 ms and doubles up to 5 s.
One listing call that gets no answer is asked again with pauses inside a
bounded wait of two minutes (`a-gcloud-call-that-got-no-answer.ts`),
overridable for tests through `MVM_GCLOUD_ANSWER_WAIT_MS` and `MVM_GCLOUD_ANSWER_PAUSE_MS`,
and one listing command's own deadline is `LIST_TIMEOUT_MS`,
overridable through `MVM_GCLOUD_LIST_TIMEOUT_MS`.
The caller sees one line when the connection breaks off and one when it stands again,
and the final give-up line carries SSH's last lines.
The guest runner sends `MVM1 READY` first,
even while the command prints nothing,
so an answered connection is distinct from one that never came up;
the reader's pause grows from 0.1 s to 1 s while no byte arrives and falls back at the first byte.

## What the tests hold

`src/backend/gcloud/run-commit-connection-drop.unit.test.ts` uses the built
`streamDetachedGcloudCommand` through the stand-in `gcloud`,
the stand-in `ssh` and the stand-in guest (hand-written stand-ins,
so no claim about the real programs rests on them).
It covers a break in the middle of a line and of a UTF-8 character,
two breaks with one break-off and one stood-again line,
a gone machine,
a connection that never carries a record and one lost after records,
the shell around the command dying,
a process number or gone run folder after a restart,
a 50 MB output,
a silent command,
and command statuses 0,
1 and 255.
