# OVHcloud Public Cloud backend

Select it per command with `--backend ovh` (or `export MVM_BACKEND=ovh` in bash,
zsh and fish,
or `$env:MVM_BACKEND = 'ovh'` in pwsh).
It provisions real,
billed OVHcloud Public Cloud instances,
so the five names in [Making the keys](#making-the-keys) must be available in
the environment or the repository's encrypted `.env.local.json`.

Every instance this backend makes is on the **hourly** price.
OVHcloud meters that price by the second,
so its billing guide says "Every second of use is billed,
beyond an initial 1-minute minimum",
and the meter starts when the instance reaches the `ACTIVE` status
([Information regarding Public Cloud billing options][billing]).
The meter stops only when the instance is deleted:
a machine that is merely stopped or paused still bills,
and so does a snapshot left behind,
which is billed per GB per month
([the same guide][billing]).
For that reason mvm only ever creates,
lists,
connects to,
and deletes;
it never stops,
pauses,
shelves or resumes an instance,
and it never asks for monthly billing,
which bills each commenced month even if the instance is deleted first
([the same guide][billing]).
The decision behind this backend is `doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md` in the
repository root.

## Making the keys

OVHcloud's own client names one page per API host for making keys
(`README.rst` of [python-ovh][python-ovh],
"Create script credentials"):

- Europe: <https://eu.api.ovh.com/createToken/>
- North America,
  which this backend uses by default:
  <https://ca.api.ovh.com/createToken/>
- United States: <https://api.us.ovhcloud.com/createToken/>

On that page,
give the script four rights,
one per HTTP method,
each on `/cloud/project/<your project ID>/*`:

- `GET`,
   to list and read instances,
   flavors,
   images,
   regions,
   quotas and keys
- `POST`,
   to create an instance,
   upload a key and snapshot an instance
- `PUT`,
   which none of the calls mvm makes today needs,
   but which keeps one key usable when one is added,
   and which OVHcloud's own form offers beside the others
- `DELETE`,
   to delete an instance,
   a snapshot or a key

The page answers with three keys:
the application key (`AK`),
the application secret (`AS`) and the consumer key (`CK`).

## Storing the keys

Store the five names with `pants --no-pantsd export-codegen //:secrets.edit`:

- `OVH_ENDPOINT`:
  the API host,
  either `ovh-ca` (the default when unset),
  `ovh-eu` or `ovh-us`,
  or a complete `https://` API root
- `OVH_APPLICATION_KEY`:
  the `AK`
- `OVH_APPLICATION_SECRET`:
  the `AS`
- `OVH_CONSUMER_KEY`:
  the `CK`
- `MVM_OVH_PROJECT_ID`:
  the Public Cloud project's identifier,
  the `serviceName` every API path carries

mvm reads them from the environment first and,
when that lacks them,
from `.env.local.json` through `@monochromatic-dev/env-local-json-core`,
keeping store values out of `process.env` and out of child processes.
`mvm --backend ovh list` with any of them missing names the first missing one
and exits non-zero.

## The project

Use a Public Cloud project for nothing else.
OVHcloud's schema gives an instance no label,
so the backend recognises its own machines by the `mvm-` name prefix inside the one project,
and `destroy --all --no-enforce-one-round` deletes every instance and every snapshot carrying that prefix.
A machine someone else made,
and happened to name with the same prefix,
would be swept with them;
a project used for nothing else is what keeps that from being possible.

The key itself can be limited to that project.
Each region carries its own quota of instances,
cores and memory,
and `mvm --backend ovh update` reports every region of the default list:
its smallest flavor in stock,
its active images,
and the three quota numbers as what is used of what may be used.
See [Regions and quota](#regions-and-quota).
Copy the exact name from the project's list into `--location` or `MVM_OVH_REGIONS`.
The [region lookup report](when-ovhcloud-cannot-find-a-region-from-the-create-example.md)
shows why the flavor lookup can fail with `region bhs5 not found`.

## Keypair storage

mvm keeps one ed25519 keypair for this backend under `~/.local/share/mvm/ovh/`,
and `MVM_OVH_DATA_DIR` moves it,
so two OVHcloud accounts never share a private key.
The keypair is generated with the host's `ssh-keygen`,
which on a host whose AppArmor profile confines `ssh-keygen` to `~/.ssh` cannot write there:
point `MVM_OVH_DATA_DIR` at a directory that program may write to,
or widen the profile.

`MVM_OVH_SSH_COMMAND` and `MVM_OVH_SCP_COMMAND` replace the `ssh` and `scp`
executables with a JSON array naming the program and its leading arguments,
as `MVM_VIRSH_COMMAND` does for libvirt.

## Usage

```sh
# Create an instance (defaults: the first region of the project whose quota holds
# the cheapest size that meets the default floors of 4 vCPUs and 8 GiB, and the
# newest plain Ubuntu image that size boots)
pants --no-pantsd run //package/mvm/cli:run -- --backend ovh create dev-01

# Copy the region names exactly as listed by the project, including capitalization.
# Pick a flavor and a region series (the first region with stock wins)
pants --no-pantsd run //package/mvm/cli:run -- --backend ovh create big --server-type b3-16 --location BHS5,GRA11

# Run a command (over SSH), copy files (over SCP), open a shell, then destroy
pants --no-pantsd run //package/mvm/cli:run -- --backend ovh exec dev-01 -- uname -a
pants --no-pantsd run //package/mvm/cli:run -- --backend ovh push dev-01 ./setup.sh /tmp/setup.sh
pants --no-pantsd run //package/mvm/cli:run -- --backend ovh shell dev-01
pants --no-pantsd run //package/mvm/cli:run -- --backend ovh destroy dev-01

# List or destroy every mvm-owned instance and snapshot (scoped by the mvm-
# name prefix inside the project)
pants --no-pantsd run //package/mvm/cli:run -- --backend ovh list
pants --no-pantsd run //package/mvm/cli:run -- --backend ovh destroy --all --no-enforce-one-round

# End one machine of two that carry one name, by the identifier the listing
# prints at the end of each of those two rows
pants --no-pantsd run //package/mvm/cli:run -- --backend ovh destroy --by id <identifier>

# End every machine the listing holds under a name, and say that is the reading
pants --no-pantsd run //package/mvm/cli:run -- --backend ovh destroy --by name dev-01

# Ask for at least two vCPUs and 4 GiB of memory; the cheapest size that fits wins
pants --no-pantsd run //package/mvm/cli:run -- --backend ovh create --vcpus 2 --memory 4 build-box

# The same floors on a one-shot run: the machine is created, the command runs, it is destroyed
pants --no-pantsd run //package/mvm/cli:run -- --backend ovh run --vcpus 2 --memory 4 -- uname -a

# Report each region's smallest flavor in stock and its instance quota
pants --no-pantsd run //package/mvm/cli:run -- --backend ovh update
```

`destroy` returns only once OVHcloud has stopped billing the machine,
and it answers done only when it has seen the machine gone.
An accepted delete leaves the instance in the project's listing as `DELETING` first,
and as `DELETED` afterwards,
and only then does it leave the listing;
a read of one instance by its identifier answers `DELETED`,
even after the listing has dropped it,
and answers `404` once the provider holds no machine of that identifier.
So the wait reads two sources,
the project's listing and the machine's own record,
and it calls a machine gone only when two reads an interval apart both find no machine in the listing,
and no machine in its record.
One read is not proof:
a machine the provider has accepted a delete for can be listed as `DELETING`,
then as `ACTIVE` again,
and only later leave the listing.
`destroy` reads both every three seconds and says each status once,
`destroy --all --no-enforce-one-round` sends every delete before it waits for all of them,
and the wait gives up after fifteen minutes,
with one line that says the machine still stands,
by what name,
and the command that ends it,
`mvm --backend ovh destroy <name>`,
and with a status no caller can read as done.
The [record of a destroy answered done while the machine stood](../../../../doc/troubleshooting/mvm-ovh-destroy-answered-done-while-the-machine-stood.md#why-it-happened)
gives the measured times and the ratio behind the bound,
and [the readings behind that bound](what-an-ovhcloud-destroy-waits-for.md#the-readings-each-with-the-providers-own-word)
hold each status.

A read of the listing that OVHcloud does not answer is not the destroy's answer:
the wait says it at `warn` with OVHcloud's own words,
keeps the last status it read,
and reads again after the same three seconds,
inside those fifteen minutes.
That covers 429,
503 and 504 as OVHcloud's own client repeats them,
408,
every status at which the server failed to answer,
a request that got no response,
and an answer that is not the array of instances.
A refusal such as a 401 or a 403 ends the destroy at once,
with OVHcloud's own message,
and no second read;
the [troubleshooting record](../../../../doc/troubleshooting/mvm-ovh-destroy-wait-fails-on-a-500-from-the-listing.md#what-the-command-does-now)
says why a missing right is never worth waiting on.
An error from the fifteen minutes therefore says which machine still stands,
with the status the last answering read gave it,
which machine no read of it answered for,
and how many reads failed and with what,
beside the bill and the command that ends it.
A round whose destroy ends nonzero reads the line it printed:
a machine the line names still stands,
so the round repeats `mvm --backend ovh destroy <name>` until a destroy answers done,
and a machine the line says no read answered for is read once with
`pants --no-pantsd run //package/mvm/cli:run -- --backend ovh list` before anything else is believed about it.
See the troubleshooting records:
`doc/troubleshooting/mvm-ovh-destroy-answered-done-while-the-machine-stood.md`,
for a machine that stood while a destroy answered done,
and `doc/troubleshooting/mvm-ovh-destroy-wait-fails-on-a-500-from-the-listing.md`,
for a read the provider does not answer.
On 2026-12-01 the listing itself answered `500` for an hour and a half
and every command that resolves a machine by it ended on the first read;
that record's section on the single resolving read
and the one below on such a read record the change that came of it.

`list`,
`destroy --all --no-enforce-one-round` and every lookup by name leave out an instance the listing calls `DELETED`,
because it runs nowhere and its name is free again.
An instance the listing calls `DELETING` is still billed,
so `list` shows it as `deleting` and it counts against any limit on how many machines run at once.
`exec`,
`push`,
`pull` and `shell` match it and refuse at once,
saying the machine is being deleted;
`destroy` matches it,
so repeating the command the timeout error prints finishes the delete.
`create` and `clone` refuse a name a listed machine holds,
whatever status that machine is in,
because OVHcloud does not make instance names unique and a second machine of
that name would make every later lookup on it ambiguous.
The refusal is one sentence naming the machine,
the status the listing gave it,
and the command that ends it,
`mvm --backend ovh destroy <name>`.
Only an instance the listing calls `DELETED` holds nothing,
because it runs nowhere,
so a create or a clone takes a name only such an instance has.

A name more than one machine holds is a state this build reaches.
`mvm --backend ovh destroy <name>` ends every machine the project's listing holds under that name,
so a name two machines carry ends both of them,
and `mvm --backend ovh destroy --by name <name>` says that reading outright.
`mvm --backend ovh destroy --by id <identifier>` ends one machine,
the one OVHcloud numbers that way,
and refuses an identifier of an instance whose name carries no `mvm-` prefix,
because mvm never deletes a machine it does not own.
The decision is the owner's of 2026-11-30,
recorded in `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
under the heading on rented machines that share a name.

A destroy takes one word and says how to read it.
With no `--by`,
a word that names a machine is read as a name,
and a word that names no machine and matches one machine's identifier is read as that identifier,
so `destroy dev` and `destroy <identifier>` both work as typed.
A word that is both a machine's name and another machine's identifier ends nothing:
the refusal prints the two commands that settle it,
`mvm --backend ovh destroy --by name <word>`,
and `mvm --backend ovh destroy --by id <word>`.
`--by` takes `id` or `name`,
once,
and cannot stand beside `--all`,
which has no one word to read.
Names stay free:
no name shape is refused at create,
so a machine may carry a name that looks like an identifier,
which is why the two readings are separate words rather than one guessed shape.

Every other command that finds a machine by name still refuses a name two machines hold,
and its sentence names each machine's identifier,
the status the listing gave it,
and the two commands that end one or all of them.

`mvm --backend ovh list` prints an identifier at the end of a row,
where another row of the same listing holds that name,
and on no other row,
which is where a person reads the identifier that `--by id` takes.
A listing cut down with `--prefix` holds one round's rows only,
so a row whose twin the prefix left out prints no identifier,
and the count on standard error says how many rows were left out.

## A read that fails while a command resolves its machine

Nearly every command of this backend resolves a machine by reading the project's instance listing,
and that read is the first thing it does:
`exec`,
`push`,
`pull` and `shell` look the machine up by name,
`create` asks whether the name is free,
`clone` asks that and then reads its source,
`run` reaches the same two reads through the create or the clone it makes,
`destroy` reads the word it was given against the listing,
and `list`,
`leftovers` and `destroy --all --no-enforce-one-round` read the listing to report it,
or to sweep it.

Such a read is not the destroy's wait:
nothing it follows changes on its own,
so a read OVHcloud does not answer is sent again,
by the same statuses [Usage](#usage) lists for the destroy's wait,
three reads at most and three seconds apart.
That bound is the provider's own client's:
[the troubleshooting record's section on the resolving read](../../../../doc/troubleshooting/mvm-ovh-destroy-wait-fails-on-a-500-from-the-listing.md#the-single-read-a-command-resolves-its-machine-by-repeats-too-three-reads-at-most)
names its source and constants.

Only that read is ever sent again.
It is a `GET` that changes nothing,
and no request that creates,
deletes,
snapshots or copies anything is made from a read that gave no answer,
which is why `destroy` sends no delete
and `create` sends no instance when the listing fails.
A refusal such as a 401 or a 403 is not sent again at all:
it ends the command at once with OVHcloud's own message,
as it ends the waits.

When the third read fails too,
the command ends nonzero with one line
that carries OVHcloud's own words,
says how many reads of the listing failed,
says that no machine was touched,
that nothing was created,
deleted,
started or copied,
and that the same command can be run again.
Six seconds is not long enough for the outage of 2026-12-01,
when the listing answered `500` to every caller for an hour and a half,
so a command that ends this way is run again from its start;
`doc/troubleshooting/mvm-ovh-destroy-wait-fails-on-a-500-from-the-listing.md` holds that reading.

## A read that fails while a create or a clone waits

A create reads one instance every three seconds until it reports `ACTIVE`,
for at most five minutes,
and a clone reads the image of its own snapshot the same way until that image is `active`,
for at most two minutes;
a clone's own new machine is then waited for exactly as a create's machine is.
A read either of them cannot answer is read again the same way the destroy's wait reads a failed read of the project's listing:
it is said at `warn` with OVHcloud's own words and the interval the wait uses next,
it changes nothing about the state the last answering read gave,
and it is read again inside the bound the wait already had.
The statuses that may be read again are the ones [Usage](#usage) lists for the destroy's wait,
and the reads that may not are the same refusals:
a 401 or a 403 ends a create or a clone at once,
with OVHcloud's own message,
and makes no second read.
An answer whose body is not the instance or the image this backend reads counts as a read that failed,
because it says nothing about the machine or the image.

At its five minutes a create's wait names the instance,
the status the last read that answered gave it,
every read that failed and with what,
that OVHcloud bills an instance until it is deleted,
and `mvm --backend ovh list`.
A create that cannot finish then deletes its instance,
and when that delete also fails the error says the instance keeps being billed and prints `mvm --backend ovh destroy <name>`.
At its two minutes a clone's snapshot wait says the same of its image and boots the snapshot anyway,
so OVHcloud's own answer,
not a status this backend cannot enumerate,
is what reports an image that is not usable.
A snapshot whose delete fails is named with the bill it keeps every month and with `mvm --backend ovh destroy --all --no-enforce-one-round`,
the command that sweeps it.

## Regions and quota

Every region of the project that can take an instance is in the default list:
its status is `UP` and its `services` hold an `instance` service that is `UP`.
The country decides nothing,
so a machine may stand in any region of the one project.
The list is ordered by the continent the account's API host sits on first and
then by name,
and both come from the provider's own fields,
so a region OVHcloud adds later is placed without a table of names.
`--location` or `MVM_OVH_REGIONS` replaces the list,
in the order given.

A create reads each region's quota before it makes anything,
from `GET /cloud/project/{serviceName}/quota`,
and passes a region whose quota cannot hold the size it picked,
saying which of instances,
cores or memory was short:

```text
region BHS5 has no room for d2-8 (4 vCPUs, 8 GiB): cores: 34 of 34 used
```

That line is built from the words `src/backend/ovh/room.ts` writes,
and its unit tests hold it.
It is not a capture:
no region refused a create for its quota in the round of 2026-11-29.

A region's memory figures are megabytes:
the project's `BHS5` answered `maxRam` 44000 and `usedRAM` 32000 on 2026-11-29,
which is the 44 GB and 32 GB its own control panel shows,
and a size is charged its own memory in megabytes.

The quota is OVHcloud's,
and each region holds its own.
The owner made the provider's quota the bound on how many machines run at once,
on 2026-11-29
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"The provider's quotas bound the rented machines alive at once").
`mvm --backend ovh update` prints the three numbers of every region.

Another run can take the room between that read and the create.
A create OVHcloud then refuses for its quota moves to the next region,
and a walk that makes no machine deletes the key it uploaded,
so a refused create leaves the project as it found it.
When no region can give the machine,
one refusal names every region tried and what each lacked,
and says the quota is the provider's,
with the command that shows it.

Every command after a create works wherever the machine stands.
`list` reads the project's own listing once and shows each machine's region,
the lookups by name (`exec`,
`run`,
`push`,
`pull`,
`shell`,
`destroy`,
`destroy --all --no-enforce-one-round`) find a machine by that same listing,
`update` and `sizes` answer for every region of the list,
and the managed key,
the image and the size are looked up per region wherever OVHcloud makes them so.
A clone boots the snapshot the source's own region holds,
so it stays in that region,
and copying a snapshot to another region is not something this build does;
a source region whose quota has no room for the clone refuses plainly rather
than failing at the create.

The regions of this project on 2026-11-29 were:
`BHS5` in Canada;
`DE1`,
`GRA11`,
`RBX-A`,
`SBG5`,
`UK1`,
and `WAW1` in Europe with one zone each;
and `EU-SOUTH-MIL` and `EU-WEST-PAR` in Europe with three zones each.
A three-zone region lists no `d2` size at all,
and prices its sizes by their own `*.consumption.3AZ` plan codes,
so a create with no numbers there takes `c3-8-flex` rather than `d2-8`.
It needs nothing else from the caller either:
OVHcloud picks the availability zone when a create names none,
and mvm names none.

## Differences from the Hetzner backend

- The regions are the project's own:
   by default every region whose status is `UP`
   and whose `services` hold an `instance` service that is `UP`,
   whatever its country,
   ordered by the continent the API host sits on and then by name,
   so no region name is baked into mvm
   and a project whose own region fills up falls through to another.
   `--location` or `MVM_OVH_REGIONS` replaces that list,
   in the order given,
   with the precedence `--location` and `MVM_HCLOUD_LOCATIONS` have.
   See [Regions and quota](#regions-and-quota).
- Flavors,
   not server types:
   `--server-type` takes an OVHcloud flavor name or identifier and `MVM_OVH_FLAVOR` sets it for a run,
   and a size named that way is made exactly as typed,
   in the first region of the list that has it in stock and has room:
   a region that does not have it is skipped for the next one,
   and when no region has it one refusal names every region tried
   and the sizes each has in stock,
   by name;
   without it and without a floor the smallest in-stock flavor of a kept family is used,
  by virtual CPUs and then memory,
  and a region whose sizes all belong to other families is skipped for the next one.
   `--vcpus` or `--memory` replaces that walk with the size rule,
  which keeps the same families;
  see [Choosing a machine's size](choosing-a-machines-size.md#on-the-ovh-backend).
   Every size the backend picks that way is made as its flexible twin,
   or as it is when OVHcloud lists no twin for it.
   A region with no size that fits is skipped before anything is created,
  and the next region is asked for the same floors.
- The login account is the image's own,
   never `root`:
   mvm reads the image's `user` field,
   so an Ubuntu image logs in as `ubuntu` and a Debian image as `debian`.
   A pushed path such as `/root/setup.sh` is not writable;
   push to `/tmp` or to that account's home directory.
   A create takes the account from the image it asked OVHcloud to boot,
   read from the region's catalogue before the instance exists,
   so a running instance whose own body names no image still logs in as the account of the image the create named.
   The state that carries no image is an instance booted from a bootable volume instead of an image,
   as OVHcloud's Public Cloud Compute Instances API reference states
   ([OVHcloud Public Cloud Compute Instances API reference][ovh-compute-instances-api]);
   the legacy v1 schema types `imageId` a non-null string,
   so that answer carries `''` there,
   while the newer region-scoped model types `imageId` nullable.
   A create that meets it logs the region and that it carries no `image` and an empty `imageId` at `info`,
   and `getImage` refuses an empty or absent identifier before it builds a path,
   so no request asks the project's image list as one image.
   The record is `doc/troubleshooting/mvm-ovh-a-create-reads-the-projects-images-as-one-image.md`.
- **`clone` snapshots the running source**,
   boots a new instance from the snapshot in the source's region on the smallest
  size that meets the default floors of 4 vCPUs and 8 GiB,
  or on the size `MVM_OVH_FLAVOR` names,
  then deletes the snapshot on the way out,
   including when the clone fails.
   A clone reads `--server-type` and refuses it,
   before it snapshots anything,
   because its disk is the snapshot's;
   the refusal names `MVM_OVH_FLAVOR` as a clone's own size word.
   `destroy --all --no-enforce-one-round` sweeps snapshots carrying the prefix as a backstop.
- **A create that cannot reach its instance deletes it** before reporting the failure,
   so a failed create leaves nothing billed;
   when that delete also fails,
   the error says the instance keeps being billed and prints the one command
   that removes it,
   `mvm --backend ovh destroy <name>`.
- No label and no backend record:
   the schema has no label to scope by and nothing records which backend a VM lives on,
   so pass the same `--backend ovh` to follow-up commands.
- No image cache:
   OVHcloud manages images server-side,
   so `update` reports what the project offers and builds nothing locally.
- A shorthand stands for a plain image:
   `--image ubuntu` takes the newest active Ubuntu image that carries no
  preinstalled software and is no variant of another image,
   so it never takes a GPU driver image such as "Ubuntu 26.04 - NVIDIA - v595" or a "- UEFI" variant,
   both of which OVHcloud's catalogue publishes after the plain release.
   An image that states a larger disk,
   more memory or another flavor family than the chosen flavor has is left out.
   To boot one of those images,
   pass its whole name to `--image`.

A live,
billed integration test lives at `src/backend/ovh/provision.expensive.unit.test.ts`.
It is excluded from `test:unit` (the `.expensive.` marker) and makes an instance only with `MVM_OVH_LIVE_TEST=1`
and when all five names are set in the environment or `.env.local.json`;
without them it fails,
as [every live billed test](live-tests-that-cost-money.md) does.
It creates one instance with at least two vCPUs and 4 GiB of memory,
runs one command,
pushes and pulls one file,
destroys the instance,
and fails if any mvm-owned machine is left:

```sh
pants --no-pantsd export-codegen //package/mvm/cli:test.ovh
```

[billing]: https://docs.ovhcloud.com/en/guides/public-cloud/cross-functional/analyze-billing
[ovh-compute-instances-api]: https://developers.eu.ovhcloud.com/reference/public-cloud/compute/instances/#:~:text=An%20instance%20booted%20from%20a%20volume%20has%20image%20set%20to%20null
[python-ovh]: https://github.com/ovh/python-ovh
