# The virtual provider

`mvm --backend auto` tries this machine's `libvirt` first while the
`LXO` probe admits it and its cost is zero by the hour,
then orders every fitting Beam and Google Cloud offer in every region each provider can reach by what it is worth
([What a container may cost](running-a-job-in-a-container.md#what-a-container-may-cost)),
with prices from each provider's own price list
(Beam's `pricing.md` and Google Cloud's Cloud Billing Catalog Compute Engine SKUs),
spot before standard where spot is cheaper.
It makes the first offer that answers,
moves to the next one on a capacity or quota refusal,
fires the all-full notification only after every offer refuses,
and records which provider made each machine in `~/.local/share/mvm/provider-records/<name>.json`
(moved by `MVM_PROVIDER_RECORDS_DIR`).
Every follow-up call still names `auto` and reads that record to reach `exec`,
`push`,
`pull`,
`shell`,
`list` and `destroy`;
a machine with no record is adopted from exactly one provider's listing,
while two matches on different providers refuse and ask for `destroy`.
The record's `version`,
`name`,
`provider`,
`state` (`creating`,
`ready` or `refused`),
`attempt`,
`createdAt`,
`pid`,
`processStart`,
`owner`,
`zone`,
`project`,
`providerName` and `note` fields are written through a temporary file and an atomic rename,
with an exclusive claim on a new record.
A `creating` record whose owner is alive refuses a second create or follow-up;
a dead owner's record is reconciled against the recorded provider's listing,
adopting a machine the crashed create made or refusing that the create was interrupted and left none.
A lost or corrupt record is not fatal to cleanup because the provider listings
are the authority for which machines exist.
A machine a `run` or `run-commit` makes for itself carries `owner: "run"`,
written before the provider is asked for the machine and removed only after the provider confirmed its end.
A later `mvm` command for that provider starts a worker of its own that ends each such machine whose owner
process has ended and removes its record,
one worker for a provider at a time;
the command does not wait for it,
and asks the provider nothing while every owner lives.
What was ended,
or could not be,
the next command after that says once on standard error;
a record whose owner still runs,
a record of a machine a person created,
and a machine with no record are never ended,
and a refusal keeps the record for the next command.

## A created machine that ends with a process

`mvm create <name> --end-with-process <pid>` makes the machine end with a process running on this computer,
such as the process of a test suite that made it.
The machine's record names that process's number,
its start time and this computer,
as a `run-commit` record does,
and the record stands before the first request to the provider goes out,
so a create killed in the middle leaves a machine the sweep can find.
A create that failed leaves its record too,
and the next create of that name for the same process goes on from it.
While that process runs,
later commands keep the machine.
Once it is gone,
the next `mvm` command on that provider ends the machine and its disk and leaves
one line on standard error for the command after that,
the same line a `run-commit` sweep leaves:
`ended mvm-<name> on the <provider> backend, which a run that ended left behind`.
A process number reused by another process has another start time and counts
as the named process having ended.
It works with every rented backend,
and with `auto` whichever provider the machine lands on,
including the local places and host computers,
since their record sweep exists too.
On a local backend without that sweep,
such as `windows-sandbox`,
the option is refused before anything is made and names the reason.
A process number that does not exist,
or is not a whole positive number,
is refused before anything is made,
and so is the option beside `--from`.
The option may stand beside `--delete-after`:
whichever comes first ends the machine,
Google Cloud or Amazon's own deadline or the sweep after the process.
`mvm destroy` still ends the machine and removes its record at once.
A machine whose owner cannot be proved gone is left to its provider's own end:
the sweep treats a read of the owner's `/proc/<pid>/stat` that failed for any
reason other than `ENOENT` or `ESRCH` as alive,
an owner in another process namespace as alive,
and a namespace link this process cannot read as alive for a record that carries one,
and a record without a namespace as alive when this process is not in the computer's first PID namespace;
the provider then ends the machine by its own rule,
such as Google Cloud's run duration,
Beam's idle pause and lifetime,
or the lifetime of a Beam container.
The option belongs to the command line only:
the MCP `create_vm` tool has no rule for whose process a tool argument's number names,
so adding it there would need one,
and the tool keeps its present arguments.

Before local is tried,
the request must be one a local guest can run
(Linux,
usable `/dev/kvm`,
`virsh` and `qemu-img` found),
and the `LXO` probe reads `/proc/stat` twice 250 ms apart,
`/proc/meminfo` memory and swap,
`statfs` on the data and worktree filesystems,
optional `nvidia-smi` GPU memory and utilization,
and how busy the disks below those two filesystems are:
the share of the time a disk had work to do,
which `iostat -x` calls `%util`,
from two reads of `/proc/diskstats` `DISK_BUSY_SAMPLE_INTERVAL_MS` apart,
taken while the other readings are.
Which disks lie below a filesystem is told without a privileged command:
the members of a ZFS pool from the udev database,
a mapped device from `/sys/class/block/<name>/slaves`,
the devices of a btrfs filesystem from `/sys/fs/btrfs`,
and a partition counts as its whole disk.
A filesystem whose disks cannot be told (tmpfs,
overlay,
a network or FUSE mount) reads as unknown.
A drive that serves many requests at once reads 100% busy long before it is at its limit.

A job is passed over for this machine at either of two lines:

- what is in use is at or above `LXO_THRESHOLD_PERCENT`,
  any measured resource;
- what is in use plus what the job asks for would pass `LXO_JOB_THRESHOLD_PERCENT`,
  for processors and memory,
  with the numbers the local guest or container would be given.
  A job names no disk busy share and no GPU beforehand,
  a guest's disk is a thin image and a container is given no disk size,
  so those are left to the first line.

The refusal is one sentence naming the resource,
what is in use,
what the job asks where that decided it,
and the line.
The readings are logged with their source;
missing files and an absent `nvidia-smi` count as not available and unreadable ones as unknown,
and neither alone sends work away.

A machine passed over for its load alone still takes the job when no other place can:
a `create` or `run-commit` asks every cloud offer without waiting for any,
and then runs here however full this machine is.
A cloud refusal that would otherwise stop a `create` (a malformed configuration,
for one) does not stop such a job:
the price walk ends there and the job runs here.
Every refusal for a reason other than room is still told to the person in one line.
A name that is taken stops the job as always.
A local-only request (ReactOS,
a Windows image,
`--screen on`,
`--network none`,
a local custom template) has no other place,
so it runs here at once.

For `create`,
Beam offers are called with `quotaWaitSeconds: 0` under the virtual provider,
so a capacity refusal,
an account vCPU quota refusal,
an outage,
a timeout or an unreadable answer moves to the next priced offer,
as does a shared-size refusal;
a name-taken or malformed-config refusal stops the chain,
but a malformed config does not stop a job this workstation was passed over for only for its load.
Every offer is asked with a quota wait of zero,
so nobody waits at one company while another has room.
A quota refusal leaves out the other offers that draw on the same quota:
the provider's,
or those of one machine family,
region and provisioning model at Google Cloud.
When no offer is left,
the caller's `--quota-wait-seconds` is spent once,
at the first Google Cloud offer a quota refused,
unless this workstation still stands last to take the job.
For `run-commit` every offer is asked with a quota wait of zero,
and what a quota refusal does is described under [A full provider](#a-full-provider-and-run-commit).
For `run-commit` a container job is asked for in this order:
this workstation's Podman while the `LXO` lines admit the job
(or last,
when only its load passed it over),
then the cheapest offer first:
a virtual machine,
which keeps no new template of such a job,
or Beam's container sandbox on the spot tier,
which streams the command's output live from Beam's default Ubuntu image and is removed on success,
failure or signal;
Google Cloud Run jobs are passed over with their no-standing-filesystem reason.
A virtual-machine job declares `--needs-vm` and runs only on virtual-machine offers.
When no offer can run the job,
the refusal names every offer tried or passed over.
Every answer names the chosen offer's price,
region and price-list read date,
and a stale or unreadable price list is named as a fallback.
When this workstation and every Beam and Google Cloud offer refuse for capacity or full quota,
for a `create` or a `run-commit`,
the provider posts one desktop notification
and writes the refusal line into the record,
including that AWS joins the lineup when the three are all full
(`doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`,
"AWS joins the lineup when local,
Beam and Google Cloud are all full").
The notification goes through
[`@monochromatic-dev/desktop-notification-core`](../../../desktop-notification/core/README.md)
on the channel `monochromatic-mvm-no-room-left`,
which System Settings lists as "No room for a machine";
it pops up until the person switches its pop-up off there.
The record also says whether the owner was told,
and why not.
A notification that cannot be shown is logged and changes nothing else about the command.
Posting needs that package's native library,
which `pants --no-pantsd export-codegen //package/desktop-notification/core:build` compiles with Cargo,
and which this package's `build` and `watch:build` tasks build too.
Where the library is missing,
`mvm` does its work all the same and says why nothing was shown.
An image one of the three cannot make,
such as CachyOS on a Beam virtual machine,
never sends it,
because that place was not asked and so was not full;
the refusal itself names every place and its reason.
`list` prints the provider after each machine's state,
a listing or create removes a provider record whose machine no provider lists any more,
`destroyAll` sweeps every provider and keeps going past one provider's failure,
and `destroy` removes the record once no listing it could read names the machine.
A listing it could not read fails the destroy,
unless the record names the provider the machine stood on,
the machine was ended there,
and that provider lists it no more:
then the unread listing of another provider is a warning.
The round's tests use stand-ins for all three providers and a disposable record folder;
no test creates a real machine.

## A full provider and run-commit

A `run-commit` asks the offers in price order,
each with a quota wait of zero,
so no provider is waited for while another has room.

- A Beam account quota refusal leaves every other Beam tier out,
  and a Google Cloud project quota refusal leaves every other Google Cloud offer out.
- A Google Cloud quota of one machine family in one region leaves out the other offers of that family,
  region and provisioning model;
  the next cheapest offer is asked,
  at Google Cloud or elsewhere.
- When no offer made a machine and at least one was refused for a quota,
  the cloud offers are asked again,
  after `MVM_GCLOUD_QUOTA_RETRY_MS` or `MVM_BEAM_QUOTA_RETRY_MS` (the shorter;
  one second by default),
  until one has room.
  This workstation is not asked again.
- `--quota-wait-seconds` bounds that whole wait,
  and `--quota-wait-seconds 0` ends the run after one pass.
  Without it the run waits until it receives `SIGINT` or `SIGTERM`.
- The wait prints its lines in the same shared words,
  the first full and the rest short,
  at the start,
  at once when the reason or place changes and otherwise every three minutes,
  naming the processors each cloud provider's running mvm machines hold
  and how many carry the caller's prefix,
  and saying which provider is not known when its listing cannot be read
  while naming what the others hold.
  Every pass asks the cloud offers again in price order,
  Google Cloud included whenever its offer still stands among them,
  so a run waiting at another place does come back to Google Cloud while it waits.
- The refusal names every provider asked,
  with its refusal,
  and every one passed over,
  with the reason.
- `SIGINT` or `SIGTERM` while a machine is being made ends that machine and the run,
  and no other place is asked,
  this workstation included.
- The first pass on which this workstation,
  Beam and Google Cloud are all full sends the owner's notification,
  once for the run.
- When every offer it asked refused for lack of machines or did not answer its create,
  or no offer was left to ask and the listing of at least one provider could not be read,
  the run ends with status 120 and started no command;
  a refusal about something other than room or an outage,
  or a job no provider has an offer for although every listing was read,
  keeps status 1,
  and a command whose own status is 120 is returned as it is.

`create` does not ask again in this way:
it walks its offers once,
spends an allowed wait at one of them,
and refuses when none made a machine.

`run-commit --again-when-taken-away` also runs again when a machine is taken away after its command started.
It starts the command from the beginning on the next offer,
where the provider whose spot machine was just taken away comes last
(the spot-machine log moves its spot offers behind the other spot offers).
At one named provider,
`--backend gcloud`,
`--backend aws`
or `--backend beam`,
it starts again on that provider in another zone or region than the lost machine when the provider offers one,
putting the lost place last,
and asks for the machine again where the provider names no place.
After a second machine is taken away the next machine is not spot,
and the run ends with status 121 when that one is lost too.
With `--rental spot` only spot machines are asked for,
and the run ends when a provider takes a second machine of it.
A machine that shut itself down,
or that somebody ended,
is no loss of this kind:
the command is not run again.
Each new start prints one line naming the machine taken away,
its zone when known,
how long it ran and where the command runs now,
with the new machine's zone when known;
the output printed before stays,
and pulled files come only from the run that ended.
A command whose own exit status is 121 is not run again when the port tells a
lost connection apart from an exit status;
a port that answers only a status cannot tell them apart,
so its 121 counts as gone.
`SIGINT` or `SIGTERM` between two machines ends the run with no machine of an earlier start left standing.
The option is refused on `--backend libvirt`,
`--backend utm`
and `--backend hyper-v`,
in one sentence,
because their machines run on computers of your own that nobody takes away.

## Named images under the virtual provider

A named image is asked only of places that can make it,
in the order of [The virtual provider](#the-virtual-provider):
this workstation first,
then the cloud offers by hourly price.
Each backend says which images it cannot make,
and the virtual provider leaves it out before asking it for anything:
no create is sent to it,
and its offers are not listed.
Today:

- `--image cachyos-plain`:
   made by `libvirt`,
   `podman`,
   `beam-container` and `gcloud`;
   `beam` and `gcloud-run` are left out.
- **`--image cachyos`** (with the dev tools):
   made by `libvirt`,
   `podman` and `gcloud`;
   `beam`,
   `beam-container` and `gcloud-run` are left out.
- Any other image:
   only `beam-container` is left out,
   which takes no image reference.

`--image` does not choose the kind of machine:
a job that declares no need runs in a container,
and `--needs-vm` puts it on a virtual machine.
The reason for each cloud place left out is printed,
and is part of the answer of a create that succeeds there and of a create that fails;
the reason for a place on this workstation is printed,
and is part of the refusal when the create fails.
When no place of the job's kind can make the image,
the create is refused at once with every place and its reason,
before a price is read or a record written.
