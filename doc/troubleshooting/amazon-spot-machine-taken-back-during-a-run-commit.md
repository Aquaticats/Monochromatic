# Amazon EC2 Spot takes back a spot machine during `mvm --backend aws run-commit`, ending the run with status 255

Recorded 2026-12-28 from the AWS records and the mvm run records of that day.
A test run of the Git wrapper met it at about 04:14 local time
(09:14 UTC) on machine `final-whole-e9e8148a5` in `eu-west-3`.

## Symptom

A long `mvm --backend aws run-commit` run ended with status 255 after about
twenty minutes.
Machine `final-whole-e9e8148a5` was destroyed by mvm immediately after the run
failed,
as it should be.
The same commit ran to its end at Google Cloud.
The script that called mvm saw only this at the end of the Amazon attempt:

```text
# package/mvm/cli/README.md
aws ended with 255
[info] [2026-12-28T09:14:27.931Z] [mvm] terminating mvm-final-whole-e9e8148a5 in eu-west-3
[info] [2026-12-28T09:15:09.746Z] [mvm] VM final-whole-e9e8148a5 destroyed: Amazon says terminated
gcloud ended with 0
```

Status 255 is OpenSSH's own failure status.
Before the fixes that "Verification" names,
the AWS port passed that status straight through as
the command's exit code,
printed no sentence about the lost connection or the
machine,
and the shared core treated it as the command's own status.

## Root cause

Amazon ended the spot machine at 09:14:23 UTC because the spot capacity it ran
on was taken back.
The run did not run out of memory,
disk or time,
and no keep-alive cut a silent
session.

The machine was rented at spot.
Its run record and CloudTrail agree on the timeline:

- mvm made the machine at 08:54:02 UTC (`CreateFleet`,
  `RunInstances`).
- Amazon recorded `BidEvictedEvent` for the instance at 09:14:23 UTC.
- The spot request now reads `State: closed` and
  `Status.Code: instance-terminated-no-capacity`,
  with `Status.Message` saying no Spot capacity matched the request.
- CloudTrail shows mvm's `TerminateInstances` at 09:14:28 UTC,
  and its answer reports `previousState` as `shutting-down`:
  Amazon had already begun ending the machine before mvm's teardown.
- mvm logged `terminating mvm-final-whole-e9e8148a5` at 09:14:27.931 UTC,
  about four seconds after Amazon's eviction event.
- The SSH connection ended with status 255 at that moment.

The checks were read with these against the account's records,
with account identifiers and addresses left out here:

```sh
# doc/troubleshooting/amazon-spot-machine-taken-back-during-a-run-commit.md
aws ec2 describe-spot-instance-requests --region eu-west-3 \
  --query 'SpotInstanceRequests[].[InstanceId,State,Status,CreateTime,LaunchSpecification.InstanceType]' \
  --output json
aws cloudtrail lookup-events --region eu-west-3 \
  --start-time '2026-12-28T08:50:00Z' --end-time '2026-12-28T09:16:00Z' \
  --query 'Events[?EventName==`BidEvictedEvent`].[EventTime,EventName]' --output json
aws cloudtrail lookup-events --region eu-west-3 \
  --start-time '2026-12-28T08:50:00Z' --end-time '2026-12-28T09:16:00Z' \
  --query 'Events[?EventName==`TerminateInstances`].[EventTime,EventName]' --output json
```

The silence and keep-alive hypothesis is ruled out by two facts.
A silent Amazon Session Manager session with `ServerAliveInterval=30` and
`ServerAliveCountMax=20` held for 4,200 seconds on this computer
(`package/mvm/cli/doc/what-a-dropped-connection-does-to-a-command.md`),
and CloudTrail shows Amazon's eviction event at the break,
not an idle timeout.
An out-of-memory kill inside the guest would leave the machine running and
would not produce an Amazon spot eviction record.
No guest memory or disk reading survives because the machine was destroyed.

Before this change,
AWS `run-commit` streamed one command over one `ssh` call
(`package/mvm/cli/src/backend/aws/run-commit-stream.ts`) and returned
`ended.status` unchanged.
A status 255 therefore became the run's status with no machine lookup.
Google Cloud already handles this class of loss:
its detached stream reconnects and,
when the machine is stopped or terminated,
writes a sentence and ends with status 121
(`package/mvm/cli/src/backend/gcloud/run-commit-detached-stream.ts`).

## Verification

mvm at commit `0d7df52a47c` before the fix,
with `aws-cli/2.37.9` and `session-manager-plugin` 1.2.936.0,
against Amazon EC2 in `eu-west-3` on 2026-12-28.

What fails before the fix:

- A stand-in `run-commit` case where the guest connection exits 255 while the
  machine state becomes `shutting-down` ended with status 255 and said nothing
  about the machine.
  The test was committed first as `b616b8a8c71` and failed with
  `AssertionError: expected 255 to equal 121`.
- The real run of 2026-12-28 ended with status 255 at 09:14:27 UTC,
  four seconds after `BidEvictedEvent` at 09:14:23 UTC.

What works after the fixes (`3015155ffd0` and `66d7308a5bd`):

- `package/mvm/cli/src/backend/aws/run-commit-stream.ts` asks Amazon for the
  machine when `ssh` ends with 255,
  in three bounded tries inside a 120-second wait.
  When Amazon gives no answer,
  the run says the connection broke and Amazon could not be asked,
  and returns 123.
  When no machine is still running or pending,
  it reads `StateReason.Code` and the spot request's `Status.Code`,
  says Amazon took the spot machine back only when Amazon says so,
  names other reasons in plain words,
  says no reason is known when Amazon gives none,
  and returns status 121.
- When the machine still runs,
  one short second connection reads the command phase's status file:
  a command that ended with 255 ends the run with 255,
  pulling its results and keeping its template rule as for any other status;
  a failed second connection or no status there returns status 123.
- Both lost statuses are in the core's lost-command set,
  so mvm keeps no template and
  pulls no result file from a run whose command the machine lost.
- On 2026-12-28 at 11:26 UTC,
  a real `run-commit --location us-east-1 --name aws-255-own --no-run-report`
  whose command printed `aws-255-own line` and exited 255
  printed the line,
  ended with status 255 and destroyed its machine at 11:28:29 UTC.
- The 22 cases of
  `package/mvm/cli/src/backend/aws/run-commit.unit.test.ts` pass,
  including the spot-taken-back,
  own-timer,
  unanswered-Amazon and command-own-255 cases.

## Verified workarounds

- Run the work again on another provider when `mvm --backend aws run-commit`
  ends with status 121 and a sentence says Amazon took back the spot machine.
  Tradeoff:
  the lost command's work must run from the start,
  and the machine
  and its command are gone.
  Google Cloud already ends a gone-machine run the same way with status 121,
  and its detached command outlives a mere broken connection.
- Let a command that itself exits 255 end the run with 255.
  Tradeoff:
  mvm needs one short second connection to read the guest's status file;
  when that connection or the file fails,
  the run ends with 123 as a broken connection.
- Keep the connection keep-alive settings `ServerAliveInterval=30` and
  `ServerAliveCountMax=20`.
  Tradeoff:
  they keep a silent session open and notice a dead connection,
  but they cannot prevent Amazon from reclaiming a spot machine.
  They were kept unchanged.

## What does not work

- Passing SSH's exit status 255 through as the command's own status.
  It cannot tell a command that exited 255 from a connection that broke,
  and the caller loses the reason the machine stopped.
- Waiting for `ssh` keep-alives to prevent the break.
  The break coincided with Amazon's spot eviction at 09:14:23 UTC,
  and a silent session with the same keep-alives held for 4,200 seconds.
- Assuming memory or disk exhaustion in the guest.
  Amazon's spot request record and `BidEvictedEvent` name capacity reclaim as
  the end of this machine.
  The destroyed machine left no guest memory or disk reading to check.

## Upstream filing decision

Amazon reclaiming a Spot instance when capacity is no longer available is
documented behavior of EC2 Spot,
not a defect in an upstream tool or service,
so no upstream issue is filed.
