# A rented machine's push whose instance listing answers 500 is reported as a step that exited 1

Unapproved and non-final:
the owner declares completion.
Written by the round for the ceiling's record beside a killed copy's journal on 2026-12-01,
and on a `c3-16-flex` machine that round made.

## Symptom

Five pushes failed this way in one round on 2026-12-01:
four inside `native:rented:*` calls,
and one run by hand.
Each call failed before its action ran,
with one line and nothing about the provider:

```text
GuestDriverError: mvm --backend ovh push <the round's machine> <worktree>/package/git-policy/cli/target/rented-machine-logs/rented-action.log.launch.sh /mnt/shared/rented-action.log.launch.sh exited 1; see guest-push-rented-action.log.log
```

and the log that line names ends with a line from a different call:

```text
pushed <worktree>/package/git-policy/cli/target/rented-machine-logs/rented-action.log.launch.sh -> /mnt/shared/rented-action.log.launch.sh in VM <the round's machine>
```

The same push run by hand answers what the machine's own command answered:

```text
mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error
```

`mvm` masks the project identifier in that line.
The push copied nothing and exited 1.

The same provider answer has a second face.
A call whose listing read met it tried to make the machine it already had:

```text
git-policy rented machine: making <the round's machine>
Error: guest '<the round's machine>' already exists; pass another --name so this run destroys only the guest it creates
```

and that call ended 1 without running its action,
naming no provider anywhere in its output.

## Root cause

`mvm push` resolves the machine before it copies anything.
The OVHcloud backend's push is `ovhPush`
(`package/mvm/cli/src/backend/ovh/exec.ts:143`),
and its first act is `resolveTarget`:

```ts
export async function ovhPush({
  guestPath,
  hostPath,
  name,
}: {
  readonly name: string;
  readonly hostPath: string;
  readonly guestPath: string;
},): Promise<string> {
  return scpPush({
    guestPath,
    hostPath,
    ...await resolveTarget({ name, },),
  },);
}
```

`resolveTarget` (`package/mvm/cli/src/backend/ovh/exec.ts:55`) asks `findMvmInstance`,
and that lists the project's instances
(`package/mvm/cli/src/backend/ovh/instances.ts:218`,
`mvmInstancesNamed`).
A 500 on that listing ends the push before the copy,
so the provider's words are the only thing the push printed,
and the line `pushed ... in VM ...` never runs
(`package/mvm/cli/src/cli.ts`,
the `push` branch).

The second face has the same source.
`machineIsListed` answered from the listing's standard output alone,
through `captureHostCommand` (`package/git-policy/cli/bin/mvm-guest-step-command.ts`),
and an empty listing was read as `not listed here`,
so a listing that failed sent the call to the recipe's `create`,
which refused a name that exists.
Its own comment said so:
the listing was "empty when it could not be read at all".
Since issue 6829 that question is `machineListing`
(`package/git-policy/cli/bin/native-rented-machine-listing.ts`),
which answers three things:
listed,
not listed,
or unreadable with the command and the last lines it wrote,
and a call that meets the third creates nothing and says so.

Two things then lost those words:

- the driver that starts the push reported only the program and its words and the status
  (`runRequiredStepCommand`),
  and pointed at the step's log;
- that log cannot be read afterwards,
  because `runStepCommand` opens it with `'w'` on every call,
  and every `native:rented:*` call pushes the same file to the same name,
  so a later call that succeeds erases the reason the earlier one failed.

Both are mended (issue 6829):
the refusal repeats the last lines the failed command wrote,
and the failed call's whole output is kept in `<log>.failed` beside the step's log,
where a call that succeeds never writes.

## Verification

Versions:
`package/mvm/cli` 0.0.2 as this worktree holds it,
`package/git-policy/cli` 0.6.1-alpha.59,
over SSH to an OVHcloud Ubuntu 24.04 machine the round made at `c3-16-flex`.

Failing five times on the morning of 2026-12-01,
the same push the driver makes,
typed by hand:

The paths below are the round's:
since `bc6ca95ab1` (2026-12-01T21:01:50-05:00),
each call names its own logs `rented-action-<action>-<token>.log`,
and a person typing this push names the word the call printed.

```sh
# package/git-policy/cli: the push the driver makes, by hand
mise exec -- mvm --backend ovh push <the round's machine> <worktree>/package/git-policy/cli/target/rented-machine-logs/rented-action.log.launch.sh /mnt/shared/rented-action.log.launch.sh
# mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error
# exit 1
```

Working minutes later,
with nothing else changed but the destination's name:

```sh
# package/git-policy/cli: the same push under another destination name
mise exec -- mvm --backend ovh push <the round's machine> <worktree>/package/git-policy/cli/target/rented-machine-logs/rented-action.log.launch.sh /mnt/shared/probe-launch.sh
# pushed <host path> -> /mnt/shared/probe-launch.sh in V...
# exit 0
```

Reading the machine,
which shows the failure is the provider's and not the machine's:

```sh
# package/git-policy/cli: the machine's own disk, and the listing that matches the round's prefix
mise exec -- mvm --backend ovh exec <the round's machine> -- df -h /mnt/shared /home/ubuntu
mise exec -- mvm --backend ovh list --prefix xm-
```

The first answered 48 GB with 38 GB free.
The second named that machine `active` with its 8 vCPUs and its 16 GiB and its region.
A minute later the same task ran its action and ended 0.

## Verified workarounds

1. Run the same `native:rented:*` call again a minute later.
   The provider's 500 is transient and the machine is untouched.
   In the round this was written from,
   every second attempt of a failed call ended 0.
   It costs one snapshot push more,
   and nothing is lost,
   because a call replaces the machine's tree whole.
   Since issue 6829 the refusal already holds the provider's line,
   so this is the second half of the answer rather than the way to learn what failed.
2. Run the push by hand with a destination name of its own,
   which prints the provider's line instead of the driver's refusal.
   It writes a file into the machine's `/mnt/shared` that nothing reads,
   and it does not run the action.
   Since issue 6829 the refusal names that line itself,
   so this is needed only when a person wants to watch the push run rather than read what it said.

## What does not work

- Reading the log the refusal names alone:
  a later call of the same task opens it with `'w'`,
  so it holds the later call's successful push.
  The refusal now repeats the last lines the failed command wrote,
  and the failed call's whole output is kept beside that log as `<log>.failed`
  (`bin/mvm-guest-step-command.ts`,
  `keepTheFailedStepsOutput`),
  which a call that succeeds never writes.
- Asking `mvm list` or `mvm exec` or `mvm destroy` whether the provider is answering:
  each of them lists the same instances,
  so a 500 there says the same thing and no more.
- Waiting on the machine:
  it answered every read of its own disk and of the listing throughout.
- Reading the guest recipe's refusal as an answer about the machine:
  `guest '<name>' already exists` is the `create` step's guard,
  and the machine it names is the one the call wanted.
  Since issue 6829 a call whose listing could not be read never reaches that step,
  so this guard is no longer part of this symptom;
  it still means what it says where a person meets it for any other reason.

## Upstream filing decision

Nothing is filed upstream.
Both programs are this repository's:
`package/mvm/cli` makes the listing and prints the provider's line,
and `package/git-policy/cli/bin` words the refusal.
The OVHcloud API's 500 is the provider's own answer,
and this record makes no claim about its cause.

The fix belongs here,
and the round of 2026-12-01 made it for both faces
(`doc/rented-machine-step-refusals-and-a-listing-that-failed.md`):
`runRequiredStepCommand` now repeats the last lines the failed command wrote
and keeps the failed call's whole output where no later call writes,
and the listing answers three things rather than two,
so a call whose listing could not be read says so,
names what the command said,
and creates nothing.
