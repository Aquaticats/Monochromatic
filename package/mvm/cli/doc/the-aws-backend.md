# The AWS backend

A machine is made,
reached,
given files,
listed and destroyed,
`sizes` prints which machines a request may get and what each costs an hour,
and `run-commit` runs one command line on a fresh machine.
`auto` asks Amazon alongside Beam and Google Cloud,
ordered by price.
`run`,
clones,
a shell and images other than Ubuntu 26.04 are not built,
and each is refused with a sentence saying so.
The tests answer every call with a stand-in `aws`
(`src/backend/aws/fixture.aws-cli-stand-in.ts`) and stand-ins for `ssh` and `scp`;
the direct HTTPS reads' and changes' tests answer from a local server in place of Amazon
(`src/backend/aws/fixture.aws-direct-server.ts`).

## A machine

```sh
# package/mvm/cli/doc/the-aws-backend.md
mvm --backend aws create dev --location us-east-1 --vcpus 4
mvm --backend aws exec dev -- 'uname -a'
mvm --backend aws push dev ./input /home/ubuntu/input
mvm --backend aws pull dev /home/ubuntu/output ./output
mvm --backend aws list
mvm --backend aws destroy dev
```

A name holds lowercase letters,
digits and hyphens,
at most 51 characters.

`create` takes the offers `sizes` lists,
cheapest first,
and asks Amazon with one `CreateFleet` request of the type `instant` at a time:
one region,
spot or on demand,
with up to ten types that cost no more than the cheapest offer elsewhere.
A request Amazon cannot fill moves on to the next;
a limit of the account takes that size off that market of that region.
Without `--location` every enabled region is searched.

A machine is reached as SSH inside a
[Session Manager](https://docs.aws.amazon.com/systems-manager/latest/userguide/session-manager-working-with-sessions-start.html)
connection,
which the machine opens from its side,
so no port of it is open inward.
It has a public address for its own way out.
This needs Amazon's
[Session Manager plugin](https://docs.aws.amazon.com/systems-manager/latest/userguide/session-manager-working-with-install-plugin.html)
(on Arch Linux the AUR package `aws-session-manager-plugin`),
and `create` refuses before renting anything when it is missing.
The key pair `mvm` makes for these machines stays on the computer that made them,
so a machine is reached from that computer only.

Measured against Amazon on 2026-12-25 in `us-east-1`,
on a computer with many builds at work,
one machine of each:
a `create` answered after 48 s,
an `exec` that does nothing much after 8 to 19 s,
a `destroy` after 39 s.
Each call starts `aws` anew,
which is most of it.

Whether a command that says nothing for longer than Session Manager lets a session idle is cut
was being measured with a command silent for 70 minutes when this was written;
`ssh` sends a sign of life every 30 s.

A firewall on this computer that asks before a program connects holds the plugin:
the session opens,
nothing comes through,
and `ssh` says that the banner exchange timed out.
`mvm` says so in one line.

## A run-commit job

`mvm --backend aws run-commit` runs one command line on a fresh Ubuntu 26.04 Amazon machine.
It checks out the pushed commit of the current worktree,
installs the dev tools the run needs,
runs the command line as root,
streams the command's own output as it arrives,
brings back any `--pull` file,
ends with the command's exit code and destroys the machine.
It keeps no worktree template,
disk,
schedule or checkout between runs:
every run rents a fresh machine and ends it.
An `ssh` connection that breaks with status 255 does not become the command's own status:
mvm asks Amazon,
within a bound and a few tries,
whether the machine still runs.
When Amazon gives no answer,
the run says the connection broke and Amazon could not be asked,
and ends with status 123.
When the machine no longer runs,
the run ends with status 121 and a sentence naming it,
with the reason from Amazon's `StateReason.Code` and spot request `Status.Code`:
it says Amazon took the spot machine back only when Amazon says so,
names other reasons in plain words such as a shutdown from inside the machine,
and says no reason is known when Amazon gives none.
When the machine still runs,
a short second connection reads the command's own status file:
a command that ended with 255 ends the run with 255,
its results pulled and its template rule as for any other status,
while a connection that fails again or leaves no status ends with status 123 and says the connection broke off.
Both lost statuses keep no template.
[When Amazon took back a spot machine during a run](../../../../doc/troubleshooting/amazon-spot-machine-taken-back-during-a-run-commit.md)
records one such failure.
In a region with a stored dev-tools image under 24 hours old,
the create or run boots the newest image of this checkout's recipe digest when one stands,
else the newest fresh image of any recipe;
the image carries `mvm=true`,
`mvm-image-made-at`,
`mvm-image-base` and `mvm-image-digest`,
is named `mvm-devtools-<UTC time>-<digest12>`,
and the run prints the image and its age.
Booting an image of another recipe starts one bake beside the create or run and says why.
A bake that finds the newest fresh stored image already carries its own recipe digest,
logs one line saying no bake is needed and ends at once,
making no machine.
A create or run with no `chromapm.lock.json` boots the newest fresh image and starts no bake.
Only an image whose `mvm-image-base` is `ubuntu-resolute-26.04-amd64` is booted,
so a stored image baked from another Ubuntu release is left out.
The digest compared adds the virtualization tools.
In a region without one,
the run boots Ubuntu 26.04,
installs as before,
says so in one line,
and starts a detached bake on a small spot machine of its own:
after the repository's recipe and the clearing of machine traces,
it makes an AMI and its snapshot with the same tags.
A later run in that region boots the image and skips what its manifest names.
Expired images and their snapshots are removed when a run meets them;
`mvm --backend aws leftovers` names every stored image with its age and `mvm --backend aws remove-image <name>`,
and `remove-image` removes the AMI and its snapshot.
Amazon's Price List Query API gave US$0.05 per GB-month for `EBS:SnapshotUsage` in `us-east-1` on 2026-12-25,
so a 50 GiB snapshot kept for its one day costs roughly US$0.08.
The standing resources in [What stands in the account](#what-stands-in-the-account) remain.
`--location` names the regions searched,
separated by commas;
without it every enabled region is searched.
The machine is chosen from the offers `sizes` lists,
cheapest first,
spot or on demand by price.
A run needs the AWS CLI sign-in and the Session Manager plugin that `create` needs:
see [Signing in](#signing-in).
It spends real money at the rented machine's spot or on-demand hourly price,
and the report gives the cost over setup and command time.

## When a machine ends by itself

EC2 has no setting that deletes a machine after a time,
so `mvm` sets the end twice:
a timer inside the machine shuts it down,
which its launch template makes a termination,
and a one-time schedule at
[Amazon's scheduler](https://docs.aws.amazon.com/scheduler/latest/UserGuide/schedule-types.html)
terminates it even when its system hangs.
Every machine has such an end:
`--delete-after` names it (`30m`,
`1d2h3m4s`),
and without it the machine is ended after 24 hours,
the end a Google Cloud machine made for one command gets.

## What stands in the account

Made at first use,
found again later,
and free while nothing runs:
the role `mvm-machine` with its instance profile,
the role `mvm-scheduler`,
each under the boundary policy `mvm-role-boundary`,
which is made by hand;
in each region used the group of network rules `mvm-no-inbound`;
and Amazon's default network where a region has none.
`mvm --backend aws leftovers` names them,
together with what a create that did not finish left.
`mvm` removes none of the standing things:
the AWS console does.

## Signing in

It calls the AWS CLI version 2 (`aws`),
which keeps the sign-in;
`MVM_AWS_COMMAND` names another command,
as a JSON array.
With `MVM_AWS_COMMAND` set,
every read and write goes through that command,
as before:
how a read and a change go is decided in one place
(`src/backend/aws/read-aws.ts` and `src/backend/aws/write-aws.ts`),
and a named command is the only thing that can answer them.
Without it,
every read the backend makes of the account,
the regions,
the instance types,
the quotas,
the spot and on-demand prices,
the machines,
the security groups,
the default networks,
the images,
the launch templates,
the schedules,
and the reads of the inventory below,
goes over HTTPS to Amazon's API,
signed with Signature Version 4:

- the keys are the JSON of one `aws configure export-credentials --profile <name>` call per hour,
  kept in mvm's memory only until five minutes before their `Expiration`;
  no key,
  secret,
  token or account number is written to disk or printed;
- the answers are the CLI's own JSON shapes,
  every page followed,
  and the kept offers file keeps the form it had;
- a read the direct path does not know goes to `aws` without a word;
- arguments it does not understand,
  keys it cannot obtain,
  or an answer it cannot read fall back to `aws` with one line on standard error saying why;
- a refusal of Amazon's (no right,
  an ended sign-in,
  a throttling that outlasted its attempts) is the answer itself:
  it is thrown as before and never asked again through `aws`.

The machine's changes also go over HTTPS:
launch template create and delete,
the default network and security group,
`CreateFleet`,
terminate,
the stored image's create and delete,
the scheduler's create and delete,
and the wait for a machine to end asks its state over HTTPS instead of `aws ec2 wait instance-terminated`.
A change that carries a client token keeps one token across every attempt:
`CreateLaunchTemplate`,
`CreateFleet`,
and scheduler schedule create and delete.
A change without one repeats only when its target makes a repeat harmless
(terminate by id,
deregister an image,
delete a snapshot,
delete a launch template,
a security group's unique name),
and otherwise looks in Amazon what stands after an uncertain answer.
A timeout,
cut connection or unreadable answer is never sent to `aws`:
only a request that provably never left falls back.

The account's roles and identity calls go over HTTPS too:
`sts get-caller-identity`,
`iam get-instance-profile`,
`iam get-role-policy`,
`iam get-role`,
`iam create-role`,
`iam put-role-policy`,
`iam create-instance-profile`
and `iam add-role-to-instance-profile`,
signed for the global endpoints `iam.amazonaws.com` and `sts.amazonaws.com` in `us-east-1`.
Putting the same role policy again is harmless because Amazon documents
`PutRolePolicy` as adding or updating an inline policy.
`CreateRole`,
`CreateInstanceProfile` and `AddRoleToInstanceProfile` answer `EntityAlreadyExists` when repeated,
so after an uncertain answer mvm asks what stands (`GetRole` or
`GetInstanceProfile`) instead of sending the change again.
The background bake worker makes its calls the same direct way.
Only `aws configure export-credentials` for the keys
and `aws ssm start-session` for SSH and SCP stay on the `aws` program:
the first keeps the sign-in in the CLI's own files,
and replacing the second is not part of this task.
The direct reads go at most 24 at once,
derived from the trial of 2026-12-26 that read all 23 enabled regions at once in one process at 259,412 KiB peak,
well under the about 650 MiB six `aws` programs take;
the program's own bound of six at once stays
(`src/backend/aws/runner.ts`).
It signs in with the profile `mvm`,
an IAM Identity Center profile that may rent machines and do nothing else;
`MVM_AWS_PROFILE` names another.
The CLI's default profile is never used unasked,
because a person's own sign-in may hold every right of the account:

```sh
# package/mvm/cli/doc/the-aws-backend.md
aws configure sso --profile mvm
aws sso login --profile mvm
mvm --backend aws sizes --vcpus 4 --memory 8
```

When nobody is signed in,
or the sign-in has ended,
one line says which of these to type.
Account numbers,
ARNs and access key ids are masked in everything that is printed or logged.
What the permission set of that profile may do is in
[`src/backend/aws/permissions`](../src/backend/aws/permissions/README.md).

## What `sizes` reads

It searches every region enabled for the account,
or those `--location` names,
separated by commas.

Asked at every listing:

- the enabled regions,
  which also tells whether a sign-in still stands.

Kept in one file per profile under `~/.local/share/mvm/aws`,
readable and writable by its owner alone (mode `0600`),
named by the digest of `MVM_AWS_PROFILE` so no account number,
ARN,
sign-in address or profile name reaches its name or content,
and read anew after its age or after a refusal contradicts it
(a copy that cannot be read anew stays in use unless the sign-in ended):

- every instance type there is,
  for a day,
  from one question to `us-east-1` with `--include-unsupported-in-region`;
- the on-demand price of Linux on shared hardware in each region,
  for a day,
  from the Price List Query API;
- the spot price history of each region,
  for five minutes,
  since Amazon's Spot pricing page says its prices are updated every five minutes;
- the account's vCPU limit for the Standard families in each region,
  spot and on-demand,
  for a quarter hour,
  each by its quota code from Service Quotas
  (the default of a quota when the applied value is not available);
  `mvm` holds no number of its own and asks for no raise,
  and where both are zero it asks nothing more there.

A refusal of Amazon's drops the kept answer it contradicts:
a type gone drops the instance types,
a limit of the account drops that region's quotas,
and a spot price above what was asked drops that region's spot prices.

A region offers a type when it names a price for it.
Where a region's price list cannot be read,
only the types with a spot price are listed there on demand,
and a line says so.
Every price line says the day it was read and how old it is.

## How long a listing takes

On a default account,
which has 17 regions enabled,
a first listing of a day and a later one while the kept answers stand each start `aws` once,
for the keys (`aws configure export-credentials`);
every read itself goes over HTTPS,
at most 24 signed requests at once.
A listing whose regions,
instance types,
quotas,
spot prices and price list are all kept still asks the regions over HTTPS,
which also tells whether a sign-in still stands,
and asks `export-credentials` once an hour.

A whole `run-commit` starts `aws` once for the keys and once per SSH or SCP connection (`aws ssm start-session`).
Measured against Amazon on 2026-12-27,
taking turns old,
new,
old,
new:
the older code started 7 `aws` programs
(1 `export-credentials`,
1 `iam get-instance-profile`,
1 `iam get-role-policy`,
4 `ssm start-session`),
and the current code started 5
(1 `export-credentials`,
4 `ssm start-session`).

The fallback to `aws` (a read the direct path does not know,
or keys or an answer it cannot read) starts it with the same bound as before:
at most six programs at once,
because each takes about 110 MiB of memory.

Measured against Amazon on 2026-12-25,
one run each,
from one computer with a load average between 65 and 95,
before the reads went over HTTPS:
41 s for a first listing of a day
and 57 s for a later one
before the answers were kept.
The time there was mostly `aws` starting,
three starts one after another,
so it followed how busy the computer was;
no idle computer was measured.

Measured against Amazon on 2026-12-26,
five turns each with cold kept files,
run from source with `node`,
median wall time,
programs started and peak control-group memory:
`list` went from 8.7 s,
24 programs and 544 MiB to 2.9 s,
one program and 105 MiB;
`sizes` went from 49.9 s,
94 programs and 660 MiB to 35.8 s,
one program and 332 MiB.
Most of the direct `sizes` time is the on-demand price list:
207 pages of 100 products (nine per region,
152.8 MB of answers),
asked one page after another per region.

Amazon answers `ThrottlingException` when the price lists of all regions are asked at once
and the CLI gives up after its three attempts,
so `mvm` sets `AWS_MAX_ATTEMPTS` to 10 for its calls,
unless the environment names a number.

A call is ended after 30 minutes,
as a last resort,
and `MVM_AWS_CALL_DEADLINE_MS` gives another limit.
A region whose call passes it is left out and named.
The wait for a machine to end uses the call limit,
and `MVM_AWS_WAIT_DEADLINE_MS` gives the wait another limit.

## What is listed

An offer is one instance type in one region,
rented one way.
Offers are ordered cheapest first by the hour,
spot and on-demand alike,
and four are printed,
the one a create would take marked.
A request asks for floors,
as everywhere;
`--server-type` or `MVM_AWS_INSTANCE_TYPE` names a type instead.

Left out:

- burstable types and flex types (`m7i-flex` and its like),
  whose speed [may fall under steady work](https://docs.aws.amazon.com/ec2/latest/instancetypes/instance-types.html);
  a type named outright is taken all the same;
- types whose processor the image does not fit
  (an image whose name holds `arm64` takes Arm types,
  every other image x86),
  and types too old to boot an HVM image;
- every family with a limit of its own
  (graphics,
  F,
  HPC,
  Inf,
  P,
  Trn,
  X and high memory),
  and Mac.

A request above a limit is refused with the limits Amazon reported
and the largest size that fits them.
What already runs in the account is not subtracted from a limit.
A price excludes tax,
the disk and the public address.
