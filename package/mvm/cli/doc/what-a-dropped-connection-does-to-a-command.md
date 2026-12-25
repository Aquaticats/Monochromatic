# What a dropped connection does to a command

A command streamed by `mvm run-commit` on a machine reached over a connection
that can drop belongs to the guest,
not to the connection.
On Google Cloud the command starts detached in the guest under
`src/backend/gcloud/run-commit-guest-runner.ts`,
with its standard output,
standard error and exit status kept in files of a
run folder inside the guest.
The caller reads those files through framed records on standard output and
commits a chunk's byte offset only after the chunk reached its own standard
output or standard error,
so a connection that drops loses neither a byte nor prints one twice.

## What each backend does

Read from the source on the branch on 2026-12-25:

- **gcloud**:
  `streamGcloudCommand` used one `gcloud compute ssh --command=...` call and
  took its exit status,
  so a dropped connection ended the command with SSH's
  own 255 and the work was lost.
  It now runs the detached guest runner and reconnects from committed offsets;
  a machine the listing no longer names ends the run with exit status 121 and
  a sentence saying the machine is gone.
  Its streamed connection now passes `ServerAliveInterval=15` and
  `ServerAliveCountMax=3`:
  to `ssh` itself where the account's runtime folder
  admits a socket,
  and as `--ssh-flag` to `gcloud compute ssh` otherwise.
- **beam**:
  `streamBeamCommand` runs `beam vm exec`,
  which carries the guest command on
  Beam's own API session,
  not an SSH connection from this computer;
  mvm's
  source has no separate keep-alive or reconnect there,
  and Beam's own CLI
  reports the guest command's exit status.
  Left as it was.
- **AWS** (branch `feat/mvm-cli-aws-makes-reaches-and-ends-a-machine`,
  file
  `ssh-through-session.ts`):
  `ssh` runs over `aws ssm start-session` with `ServerAliveInterval=30` and
  `ServerAliveCountMax=20`.
  A silent command held there from 04:35 to 05:45,
  4,200 seconds,
  on this
  computer,
  so this computer and its firewall end no silent connection as such.
  Its `ssh` still carries one command per connection;
  it was left as it is.
- **hetzner** and **ovh**:
  `exec` runs one `ssh` command per call with only `ConnectTimeout=10` in
  `sshBaseOpts` and `ovhSshBaseOpts`;
  neither has a reconnect or a detached
  guest command,
  so a dropped connection ends the command there too.
  Neither backend has a `run-commit` port.
- **libvirt**:
  `run-commit` runs the command through the QEMU guest agent
  (`src/backend/libvirt/run-commit-command-stream.ts`),
  not a dropable network
  connection from this computer,
  and answers the command's captured output and
  status.
  Left as it was.
- **podman**,
  **beam-container**,
  **gcloud-run**:
  container routes run through their host's own exec,
  not a dropable SSH
  connection from this computer.

## Why a session broke off after about twenty minutes

The `gcloud compute ssh` call passed `-F /dev/null`,
the managed key,
`UserKnownHostsFile`,
`StrictHostKeyChecking=accept-new`,
`IdentitiesOnly=yes`
and `ConnectTimeout=10`,
and no `ServerAliveInterval` or
`ServerAliveCountMax` (`src/backend/gcloud/ssh-arguments.ts` before this
change).
The kept connection used for `exec`,
`push` and `pull` already passed
`ServerAliveInterval=5` and `ServerAliveCountMax=3`
(`kept-ssh-connection-opener.ts`),
but the streamed `run-commit` command went
through `gcloud compute ssh` and had neither.
A silent connection with no keep-alive looks idle to a relay or firewall on
the way;
Google's IAP tunnel is such a relay.
This computer's firewall is not the cause:
a silent Amazon Session Manager
session with keep-alives held for 4,200 seconds on the same computer.
The keep-alive added to the streamed connection
(`streamSshKeepAliveOptions` in `run-commit-detached-stream.ts`) is measured
against that 4,200-second hold and against the 19 to 21 minute breaks:
a message every 15 seconds keeps the session non-idle,
and three unanswered
messages end a dead connection within 45 seconds instead of hanging forever.
The same two options sit in `gcloudOpenSshOptionTokens`
(`src/backend/gcloud/ssh-arguments.ts`),
so every OpenSSH call of this backend
carries them.

## The status for a gone machine

`RUN_COMMIT_MACHINE_GONE_EXIT_STATUS` is `121`:
`0` is success,
`1` is mvm's own failure,
`3` is a machine that may still
stand,
`75` is a busy checkout,
`125` is a command that never started,
and
`130` or `143` are interrupted runs.
A command can itself choose 121,
as it can choose 125,
because a Unix process
has only 256 statuses;
the sentence on standard error names the machine and
says it is gone,
so the two readings are told apart by the words.

## What the tests hold

`src/backend/gcloud/run-commit-connection-drop.unit.test.ts` uses the built
`streamDetachedGcloudCommand` through the stand-in `gcloud`,
the stand-in
`ssh` and the stand-in guest (hand-written stand-ins,
so no claim about the
real programs rests on them).
It covers a break in the middle of a line and of a UTF-8 character,
two
breaks,
a gone machine,
a 50 MB output,
a silent command,
and command statuses
0,
1 and 255.
