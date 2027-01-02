# Keeping one machine for a task in `mvm run-commit`

Status:
unapproved and non-final.
**Written by Claude**,
2027-01-01T16:20:06-05:00.
Per revision the owner gave no acceptance,
rejection or edits:
the brief of this run names the settled requirements and the one open question.
What is done:
this page answers the open question by a trial at Google Cloud,
chooses what ends a kept machine and what stands behind that,
and plans the build.
What is checked:
four on-demand machines of this run at Google Cloud,
one local keeper-probe under this computer's user manager,
the installed `gcloud` 596.0.2 help,
Google's Compute Engine discovery document,
Amazon's EC2 guide and the Amazon code in `package/mvm/cli/src/backend/aws/`,
and the `mvm` source of `main` and of the four branches named here.
What is open:
no machine for Amazon was made,
no right,
account or setting at Google or Amazon was changed,
no code of the plan is written,
and the idle number and the cap this page proposes are not yet the owner's.

## Where it is built since 2027-01-01

**Written by Claude** on 2027-01-01 at 22:28 -05:00.
Pieces 2 and 4 are on `main`.
The record with its claim file (piece 1) and the keeper (piece 6) are not built:
`mvm` gets one server for each account
([the decision](../decision/mvm-has-one-server-for-each-account-like-bazel.md)),
and that server knows by itself who holds a machine and since when it is idle.
The option starts working when the server does `create`,
`exec` and `destroy`
([the steps](mvm-client-and-server.md)).

Until then a task holds one machine with `run-commit --no-spot` and a `sleep`,
and works in it with `mvm exec`,
which starts in the run's checkout since the same evening.
The words and what was measured stand in
[the rules every Pi brief carries](../../package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md),
"Running heavy work on Beam".

## What is settled

The owner decided on 2027-01-01:

> The ideal:
> Whenever we want some persistent machines to do everything
> (this wording is vague but you get what you mean now but agents wouldn't get what this means if you keep this exact wording),
> no spot.
> Otherwise,
> auto.

So a machine that stays for one task is rented without spot,
and every other `run-commit` is as today.
The rest of what is settled comes from this run's brief,
as the project's own requirement:

- The command is `mvm run-commit --name <name> --keep-machine -- '<command>'`.
  The first call makes the machine and a later call with the same name takes it again.
  The option means no spot,
  and with `--rental spot` it is refused.
- It goes back only when what was asked for is the same:
  processors,
  memory,
  image,
  user and what the command needs.
  Otherwise this call makes a new machine and one line says why.
- Two calls at once:
  the second waits for nothing and gets a machine of its own.
- The checkout is brought to the new commit,
  files nobody tracks outside the build folders go,
  and no process of the last command is left.
- `exec` and `destroy --by run-name <name>` work with it.
  A killed or interrupted call ends its machine as today;
  a command that merely fails does not.
- It ends after idle minutes it counts itself.
  Measured pauses between two runs of one agent:
  half under 2.5 minutes,
  three quarters under 5.6,
  nine tenths under 12.9.
- What decides a landing gets a fresh machine.

## The trial at Google Cloud, 2027-01-01

Each way was tried once with a 2-vCPU,
4-GiB on-demand machine
(`mvm --backend gcloud create ends-<n> --rental on-demand --vcpus 2 --memory 4`),
whose boot disk was 50 GiB `pd-balanced` and `auto-delete=yes`
(as `mvm create` makes it),
with `--delete-after 12m`,
`40m`,
`15m` and `40m` for the four machines.

### The guest switches itself off

`mvm --backend gcloud exec ends-1 -- 'sudo poweroff'` ran at 20:58:27Z on 2027-01-01
and answered at 20:58:32Z;
`gcloud compute instances describe` then answered:

- at 20:58:41Z the instance was still `RUNNING`;
- at 20:59:15Z it was `TERMINATED`,
  with `lastStopTimestamp` 20:59:06.554-08:00 (20:59:06Z);
- the boot disk was still `READY`,
  50 GB,
  attached to the instance;
- `scheduling.maxRunDuration` was still 720 s,
  and `terminationTimestamp` was absent.

The machine's cap was 12 minutes from its start at 20:57:11Z.
At 21:09:01Z the instance was still listed as `terminated`;
at 21:09:36Z both the instance and the disk answered 404.
So the max-run-duration end still fired while the machine stood `TERMINATED`
and Google deleted the instance and its auto-delete boot disk with it.
A second machine,
running on a 15-minute cap set at its first start at 21:01:11Z,
showed `stopping` at 21:16:12Z and was gone with its disk by 21:16:30Z.

While stopped,
the machine bills no vCPU or memory
and its disk bills until the cap:
50 GiB at 0.11 USD per GiB-month (read 2026-12-19,
[the probe record](../../package/mvm/cli/doc/what-the-google-cloud-probe-measured.md)) is 5.50 USD a month,
0.753 cents an hour,
18.1 cents a day.
Between 20:59:06Z and 21:09:11Z that disk cost about 0.13 cents.

This is where Google differs from Amazon:
EC2's `InstanceInitiatedShutdownBehavior=terminate` makes a guest `poweroff` terminate the instance
([Amazon's guide](https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/Using_ChangingInstanceInitiatedShutdownBehavior.html)),
and `mvm` already sets it in its launch template
(`package/mvm/cli/src/backend/aws/machine-end.ts`,
`awsUserData`).
Google's `--instance-termination-action` applies only to preemption and `--max-run-duration` or `--termination-time`
(`gcloud compute instances create --help`,
596.0.2),
so a guest that switches itself off only stops.

### The guest tells Google to delete it

`mvm --backend gcloud exec ends-2 -- id -u` answered `1000`.
Inside the guest,
`http://metadata.google.internal/computeMetadata/v1/instance/service-accounts/` answered empty
and `.../service-accounts/default/token` answered
`{"error":"invalid_request","error_description":"Service account not enabled on this instance"}`.
That is what `mvm` makes:
`package/mvm/cli/src/backend/gcloud/run-commit-machine-args.ts:146-147` passes `--no-service-account --no-scopes`.

For the guest to delete its own instance it would need an attached service account,
the Compute Engine API scope,
and an IAM role carrying `compute.instances.delete` on that instance,
so a credential and a project right inside a machine that runs the caller's job.
That right does not exist today and this run changed no right at Google.
This way is not chosen:
it buys nothing the provider's own end below does not already give.

### A short `--max-run-duration` pushed out while somebody works

- `gcloud compute instances update <instance> --zone=<zone> --max-run-duration=30m` refused
  `ERROR: (gcloud.compute.instances.update) unrecognized arguments: --max-run-duration=30m`.
- `instances.setScheduling` over HTTPS on the running instance answered HTTP 400,
  `Max run duration cannot be changed while the instance is running.` Google's method reference says the same:
  the method may be called only on an instance in state `TERMINATED`
  ([instances.setScheduling](https://docs.cloud.google.com/compute/docs/reference/rest/beta/instances/setScheduling)).
- `instances.update` with `updateMask=scheduling.maxRunDuration` on the running machine
  answered HTTP 400 for other fields of the body this run sent,
  so it settled nothing;
  the discovery document lists no instance method whose schema carries `maxRunDuration`
  except `insert` and `setScheduling`.
- With the machine stopped,
  `gcloud compute instances stop` answered at 21:09:04Z,
  `setScheduling` with `{"maxRunDuration":{"seconds":"180","nanos":0}}` answered HTTP 200,
  and `gcloud compute instances start` answered with `lastStart` 21:09:25Z.
  The instance then showed `maxRunDuration` 180 s,
  was `STOPPING` at 21:12:24Z (178 s after that start) and stopped answering by 21:12:35Z;
  its disk answered 404 at 21:12:35Z and the instance at 21:12:46Z.
  A second machine,
  stopped and given 2700 s while stopped,
  started at 21:06:02Z
  and showed `maxRunDuration` 2700 s.

So the cap cannot be pushed out of a machine that is running.
It can be changed only while the machine is stopped,
and the clock runs from the next start;
stopping and starting cost 40 to 80 s for the stop and about 20 s for the start in this trial.

### A small process on this computer that waits

- A plain background `sleep` started in a terminal's shell died when the terminal closed
  (`kill -0` failed one second after the pseudo-terminal was closed).
- A `setsid` child started inside this run's own `systemd-run --user --scope`
  was still alive while the scope ran and gone once the scope ended
  (the scope was `failed` at its `RuntimeMaxSec`,
  and `ps` then showed no such process).
- A transient `systemd-run --user --unit=<name>` service started from that same terminal
  answered `systemctl --user is-active` as `active` after the terminal had closed
  and after the shell that started it had exited;
  it is owned by the user manager and not by any session;
  so a session restarting neither stops it nor starts it again.
- `systemctl --user kill --signal=SIGKILL <that unit>` made it `inactive`,
  and no process of it remained.

So a transient `--user` service survives the agent's terminal and session ending,
which is why the script on this computer already uses one,
and it dies only with the user manager,
that is,
with the computer switching off.
When the computer is off nobody on it can call Google.

## What ends it, and what stands behind that

What ends it first is a local keeper:
a transient `systemd-run --user --unit=mvm-keep-<name> --collect` service
that the call which keeps a machine starts,
and which counts idle minutes from the end of the last command
and ends the machine and its disk then.
It survives an agent session restart and a closed terminal (measured above),
and it is what ends a machine after the idle minutes in the common case.

What stands behind that is Google's own end at the machine's create:
`--provisioning-model=STANDARD`,
`--instance-termination-action=DELETE` and `--max-run-duration=<cap>`,
with the boot disk made `auto-delete=yes`.
That end needs no process on this computer,
no credential in the guest and no right any account lacks,
and it deletes the instance and the disk together (measured:
21:12:24Z to 21:12:46Z and 21:16:12Z to 21:16:30Z).
It is the answer to the open question:
when this computer is off or the `mvm` that made the machine is gone,
Google's cap deletes the machine because its clock runs in Google's zone,
not here.

A guest that powers itself off is not the end:
it stops the machine and leaves its disk billing until the cap (measured).
The plan therefore never has the guest power off a kept machine.

### The idle number

The idle number is 15 minutes.
Nine tenths of one agent's pauses between two runs are under 12.9 minutes,
so 15 minutes keeps the machine for more than nine tenths of the pauses.
One idle stretch of 15 minutes costs 15 / 60 of the hourly on-demand price:
1.24 cents on the cheapest fitting 2-vCPU,
4-GiB machine,
`c2d-highcpu-2` in `asia-south1` at 0.049476 USD per hour
(`mvm --backend gcloud sizes --vcpus 2 --memory 4 --rental on-demand`,
price list read 2026-12-31),
1.38 cents on the `e2-medium` this trial ran at 0.0553173 USD per hour,
and 5.58 cents on an 8-vCPU,
24-GiB machine,
`n2d-standard-8` in `asia-south1` at 0.223064 USD per hour (same command with `--vcpus 8 --memory 24`).
The setup this saves was measured at 114 s against 2 s on a kept machine
(the warm-machine script this computer already runs,
quoted in the brief).

### The cap, and the most a forgotten machine costs

The cap is 8 hours and is never renewed:
a single streamed Google Cloud command is cut off by `mvm` itself after one hour
(`package/mvm/cli/src/backend/gcloud/ssh.ts:49`;
used at `package/mvm/cli/src/backend/gcloud/stream-gcloud-command-directly.ts:159`),
and a call that finds less than one hour of cap left rents a new machine and says so,
so the cap never falls on a running command.
(The draft renewed the cap by stopping the machine,
`setScheduling` and a start,
which works as measured;
left out by Claude on 2027-01-01,
because a build from nothing once in eight hours costs less than that code.)

The most a forgotten machine can cost is cap times hourly price,
with no disk left:

- 8 h at 0.049476 USD per hour:
  39.6 cents for a 2-vCPU,
  4-GiB machine;
- 8 h at 0.0553173 USD per hour:
  44.3 cents for the `e2-medium` the trial ran;
- 8 h at 0.223064 USD per hour:
  1.78 USD for an 8-vCPU,
  24-GiB machine.

## What the plan builds

Its ground lands first;
read them before writing code:

- `fix/mvm-cli-exec-reaches-the-machine-run-commit-made`:
  `exec <name>` reaches a `run-commit` machine by its printed name and command context.
- `feat/mvm-cli-run-commit-says-what-the-machine-gets`:
  the line naming what a machine carries and `--needs`,
  and `runCommitNeedsOf`,
  which the equality check reads.
- `fix/mvm-cli-a-second-run-of-one-name-starts-from-the-disk-of-the-first`:
  the kept boot disk as the worktree template and the start and end lines it prints.
- `feat/mvm-cli-no-spot-rents-a-machine-the-provider-keeps`:
  `--rental spot|on-demand` and `--no-spot`,
  which `--keep-machine` sits beside.

### Files that change

Under `package/mvm/cli/src/backend/run-commit/`:

- `what-a-run-commit-call-is-given.ts` and `run-commit-plan.ts`:
  carry `keepMachine?: boolean` and its resolved ask
  (processors,
  memory,
  image,
  user,
  the sorted need names).
- `port.ts`:
  `RunCommitCreateRequest` carries `keepMachine?: { readonly cap: string }`,
  and the port gains `takeKeptMachine`,
  `previousAskOf` and `endKeptMachine` beside `createMachine` and `destroyMachine`.
- `keep-machine-ask.ts` (new):
  the ask shape and the first field that differs,
  in plain words.
- `keep-machine-record.ts` (new):
  the kept fields of the provider record and its claim.
- `keep-machine-keeper.ts` (new):
  start the transient unit once,
  and its watch loop.
- `run-commit-kept-lines.ts` (new):
  the start and end lines.
- `run-commit-core.ts`:
  a `--keep-machine` run asks the record first,
  takes or creates,
  and skips the run-owned sweep for a machine the record says is kept.
- `run-commit-on-chosen-port.ts`:
  a failed command keeps the machine (no teardown);
  a signal or a lost connection destroys it as today;
  the end line replaces the destroyed line.
- `commit-checkout.ts`:
  a `runCommitRefreshScriptOf` built from the same checkout lines as `runCommitScriptOf`,
  without the preparation lines,
  for a kept machine whose ask matched.
- `run-commit-phase-scripts.ts`:
  the command line runs in its own session and its process group is ended after it
  (`TERM`,
  then `KILL` after a second),
  so no process of the last command is left.
- `run-commit-name-words.ts`:
  the kept machine's name is the `--name` name itself,
  so `exec <name>` and `destroy --by run-name <name>` find it.

Outside that folder:

- `backend/provider-record-types.ts` and `backend/provider-record-construction.ts`:
  a `kept` field on `ProviderRecord` and its reading;
- `backend/keep-machine-claims.ts` (new):
  the claim file;
- `backend/gcloud/run-commit-machine-args.ts`:
  the kept machine's create and the stop and start words;
- `backend/gcloud/run-commit-port.ts`:
  find,
  take,
  renew and end a kept machine;
- `index-parsers-run-commit.ts`:
  `--keep-machine`,
  its refusal beside `--rental spot`,
  and its refusal on backends that keep no machine;
- `cli.ts`:
  the hidden `keep-machine --watch <name>` word the keeper unit runs;
- `package/mvm/cli/README.md` and `package/mvm/cli/doc/running-a-command-on-a-pushed-commit.md`:
  the lines and the landing rule.

### Where the record lies and how the next call takes it

The record is the provider record that already stands for the name:
one JSON file `<name>.json` in `provider-records` under the account's `mvm` data folder
(`providerRecordsDir`,
`package/mvm/cli/src/backend/provider-record-types.ts`),
written atomically,
and it gains a `kept` object holding:

- the ask:
  `vcpus`,
  `memoryGiB`,
  `image`,
  `commandUser` (`root` or `ubuntu`),
  sorted `needs`;
- what the create answered:
  `machineType`,
  `zone`,
  `rental` (`on-demand`),
  `maxRunDuration` and the instant its clock started;
- `lastUsedAt`,
  written when a command ends.

Taking the machine is one file made with `O_EXCL` and no lock that waits:
`keep-claims/<name>.claim` is created with the existing exclusive open
(`open(path, 'wx')`,
`package/mvm/cli/src/backend/provider-record-io.ts:52`),
holding the same owner identity a record holds
(`pid`,
`processStart`,
`processNamespace`,
`computer`,
from `records.identity()`).
A call that finds the claim already there reads its owner once:
a live owner answers at once and this call makes a machine of its own,
saying in one line that the kept machine is busy;
a dead owner's claim is removed and the claim is tried once more.
No path waits on another call.
The claim is removed when the call ends,
whether it kept the machine or not,
and the keeper skips a record whose claim has a live owner.

### The keeper

The call that first keeps a machine starts
`systemd-run --user --quiet --collect --unit=mvm-keep-<name> --expand-environment=no`
with `RuntimeMaxSec` a little above the cap,
a `MemoryMax` of 256M,
a `TasksMax` of 64,
a `CPUQuota` of 10% and `IOWeight=1`,
running `mvm --backend gcloud keep-machine --watch <name>` (the script of the mvm command,
found as `scriptOfTheMvmCommand` does).
The watch loop wakes every 30 s and:

- exits when the record is gone;
- does nothing when the record's claim has a live owner;
- when `now - lastUsedAt` is 15 minutes or more,
  ends the machine with the backend's own destroy (which removes the record) and exits.

A later call finds the unit active and leaves it;
a record with no active unit gets one started again at that call.
`destroy --by run-name <name>` removes the machine and the record,
and the keeper then exits on its next wake.

### Bringing the checkout and ending the last command

A kept machine runs the same checkout lines as every `run-commit`
(`package/mvm/cli/src/backend/run-commit/commit-checkout.ts`):
the anonymous remote URL as `origin`,
a fetch when `HEAD` is not the commit,
`git checkout --quiet --force --detach`,
`git reset --hard --quiet`,
`git clean --force -d --quiet`,
and `removeIgnoredFilesNoToolChecksLineOf`,
which removes every ignored file outside `node_modules`,
`target`,
`.pants.d`,
`.gradle`,
`.kotlin` and Gradle `build/` folders
(`package/mvm/cli/src/backend/run-commit/remove-ignored-files-no-tool-checks.ts:21`).
The preparation lines are left out because the ask already matched.
The command runs in its own session so its whole process group has one id,
and after it ends the group is signalled `TERM` and then `KILL` if anything remains,
with one line saying what was ended.

### What the lines say

On the standard error of the call:

- taken:
  `mvm: taking the machine kept for <name> (<machine type> in <zone>, on-demand, last used <time>); it ends 15 idle minutes after its last command, and at <cap end> at the latest`.
- new,
  none kept:
  `mvm: no machine is kept for <name>, so this call rents one (kept for 15 idle minutes and at most until <cap end>)`.
- new,
  the ask differs:
  `mvm: the machine kept for <name> asked for 4 vCPUs and this call asks for 2, so this call rents a new one`
  (one line,
  the first differing field,
  the same words for memory,
  image,
  user and needs).
- new,
  the kept machine is gone at the provider:
  `mvm: the machine kept for <name> is gone at the provider, so this call rents a new one`.
- busy:
  `mvm: another call is using the machine kept for <name>, so this call rents one of its own`.
- kept at the end,
  whether the command passed or failed:
  `mvm: kept <full name> for the next run of <name>; it ends after 15 idle minutes without a run, and at <cap end> at the latest`.

### Which tests

Beside the code,
in the module-test harness of this package:

- `run-commit-kept-machine-ask.unit.test.ts`:
  an equal ask matches all five fields;
  each field changed alone gives its own line,
  naming the field and both values.
- `run-commit-kept-machine-claim.unit.test.ts`:
  the first call takes the claim file made with `O_EXCL`;
  a second call with a live claim creates a machine of its own with no wait;
  a claim whose owner is dead is removed and the machine taken;
  releasing the claim frees the name at once.
- `run-commit-kept-machine-gcloud.unit.test.ts`:
  the create words of a kept machine carry `STANDARD`,
  `DELETE`,
  the cap and `auto-delete=yes` on the boot disk;
  a matching ask starts the standing machine instead of creating one;
  a failed command leaves the record and destroys nothing;
  a signal destroys it and removes the record.
- `run-commit-kept-machine-keeper.unit.test.ts`:
  the keeper ends a machine 15 minutes after `lastUsedAt` (injected clock),
  leaves one whose claim owner lives,
  exits when the record is gone,
  and is started once per name;
  a record without an active unit gets one started at the next call.
- `run-commit-kept-machine-cap.unit.test.ts`:
  a call with less than an hour of cap left rents a new machine and says why;
  the old one is ended by the keeper.
- `run-commit-kept-machine-checkout.unit.test.ts`:
  the refresh script holds the checkout lines and no preparation line;
  the command script starts the line in its own session and ends its group after it.

### Pieces of an hour each, each leaving `main` working

1. The record and the claim:
   the `kept` field of the provider record,
   `backend/keep-machine-claims.ts` and its tests.
   Nothing calls them yet.
2. The ask and its line:
   `keep-machine-ask.ts` and its tests.
3. The Google Cloud create,
   stop and start words:
   `gcloud/run-commit-machine-args.ts` and `gcloud/run-commit-port.ts`,
   with their tests.
   No caller yet.
4. The refresh script and the command's process group:
   `commit-checkout.ts` and `run-commit-phase-scripts.ts`,
   with their tests.
5. `--keep-machine` on Google Cloud:
   the parser and its refusals,
   the plan and core taking or creating,
   the start and end lines,
   skipping teardown after a failed command and keeping it on a signal,
   with the gcloud and claim tests.
   The option starts working here.
6. The keeper:
   `keep-machine-keeper.ts` and the hidden watch word,
   with their tests.
7. The docs and the help text,
   including the landing sentence below.

## What an agent gives up, and the words the help uses

A green run on a kept machine can owe something to an earlier one:
the folders whose tools check them (`node_modules`,
`target`,
`.pants.d`,
`.gradle`,
`.kotlin`,
Gradle `build/` folders) and anything an earlier command changed on a disk that is not rebuilt.
So a run whose result decides whether something lands gets a fresh machine.

The help of `--keep-machine` says:

> One machine for one task,
> rented on-demand and kept between calls of this name.
> A matching ask takes it again;
> a different ask rents a new one and says why.
> A call that arrives while another holds it rents its own and waits for nothing.
> A failed command keeps it,
> while a signal or a lost connection ends it.
> It ends 15 idle minutes after its last command,
> and Google deletes it and its disk no later than its 8-hour cap.
> A run that decides whether something lands takes a fresh machine:
> leave `--keep-machine` off for the check that decides a merge or a release.

## What was not checked

- No Amazon machine was made for this page:
  Amazon's two ends are read from `package/mvm/cli/src/backend/aws/machine-end.ts` and `aws-role-policies.ts`
  and from Amazon's guide.
  Its guest's `poweroff` terminates because the launch template sets it,
  and Amazon's scheduler terminates a machine that hangs;
  a kept machine on Amazon would set the same two ends with the same cap,
  and the plan leaves it out until a trial of its own.
- `instances.update` with `updateMask=scheduling.maxRunDuration` was not given a body that Google accepts,
  so only `setScheduling`'s answer decides that a running cap cannot be changed.
- Renewal by stop,
  `setScheduling` and start was measured on a machine that had just been stopped by hand,
  not on a machine taken by a second call.
- The keeper unit was probed by hand under this computer's user manager,
  not started by `mvm`.
- The price of a 50 GiB `pd-balanced` disk comes from the record read on 2026-12-19,
  because `mvm`'s price list holds machine types only.
- No code of the plan was written,
  so no test of the plan ran.
