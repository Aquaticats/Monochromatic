# Choosing a machine's size

`mvm create` and `mvm run` take `--vcpus <count>` and `--memory <GiB>`.
Each is optional and each works alone.
The two numbers are floors,
never exact demands:

> the machine has at least that many virtual CPUs and at least that much memory.

`mvm create`,
`mvm run-commit` and `mvm sizes` also take `--disk-gib <GiB>`.
It is a floor on the machine's disk in gibibytes,
optional and refused for a value that is not a whole number of at least one.
Without it a disk keeps the backend's default size.
Google Cloud sets `--boot-disk-size` for a create and `--size` for a run-commit disk,
Amazon sets the launch template's `VolumeSize`,
and the local virtual machines set the libvirt guest disk,
the Hyper-V child disk and the UTM Linux copy disk.
Beam,
Beam container,
Google Cloud Run,
Hetzner,
OVHcloud and Podman refuse `--disk-gib` in one sentence naming the provider,
and `auto` passes such a provider over with that sentence as it does for another need.
A size below what the image needs is refused before anything is rented,
naming the size the image needs and the size asked.
A kept disk or template smaller than the ask is not used,
and a larger one is made with one line saying so.
The MCP tools take the same floor as `disk_gib`.

A create that writes neither number is given the floors 4 vCPUs and 8 GiB,
on every backend,
for the MCP tools,
and for `mvm run` and `mvm run-commit` when the job has no usable run record,
and that backend's own order picks among the sizes that fit.
A rented run on `beam`,
`gcloud`,
`hetzner`,
`ovh`,
`aws` or `auto` (when the job needs a virtual machine)
that writes neither number reads the job's own run records instead:
it takes the size whose whole run,
setup included,
cost least so far,
using medians for a size with several successful measured records priced in the same currency,
taking the faster size at nearly equal cost,
and printing one plain line on standard error saying which size was taken and why
(see [what a run record holds](what-a-run-record-holds-and-how-a-backend-reads-it.md)).
That choice tries half a cheap size whose highest processor use was at most half its processors,
and double one whose average use reached nearly all of them,
never below 2 vCPUs or above what the provider's own list offers,
skipping a neighbour already tried at no better cost;
its memory is never below the job's highest measured peak with room to spare,
and is twice that of a machine on which a run lost a process to the memory killer,
also when that run failed.
A caller naming either number always wins,
both numbers and each alone,
and containers and local machines (`podman`,
`libvirt`,
`beam-container`,
`gcloud-run`) keep their defaults because nothing is rented there.
A ReactOS guest is the one exception:
it is given 3 GiB,
because its devices reach no memory above 4 GiB
(see [ReactOS guests](the-images-and-how-they-are-baked.md#reactos-guests)).
The owner decided that on 2026-11-28
(`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
"A create without the numbers gets 4 vCPUs and 8 GiB"):
without it a cloud create could take a machine that cannot hold this repository's own build.
Three things follow,
and each is a line of that decision:
the line a create prints and the answer an MCP caller gets say the floors were the default's,
`mvm sizes` with no numbers prints the size those floors select and says where they came from,
and the cheapest machine by omission is given up,
so a caller who wants it writes `--vcpus 1`.

What it looks like on OVHcloud,
from `mvm --backend ovh sizes` with no numbers on 2026-11-29,
cut to the first region and the first two rows of the nine it printed:

```text
- region BHS5: 11 sizes fit the default's floors of at least 4 vCPUs and at least 8 GiB of memory (the caller wrote no number), ordered cheapest first by the whole hour OVHcloud bills; the first 4:
* d2-8 (4 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk), and OVHcloud lists no flexible twin for it, so it is taken as it is, 0.06392 CAD per hour counting the instance, its public IPv4 address and its local storage, excluding tax  <- the one a create would take
  c3-8-flex (4 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk), the flexible twin of c3-8, 0.162085 CAD per hour counting the instance, its public IPv4 address and its local storage, excluding tax
- region DE1: 5 sizes fit the default's floors of at least 4 vCPUs and at least 8 GiB of memory (the caller wrote no number), ordered cheapest first by the whole hour OVHcloud bills; the first 4:
  d2-8 (4 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk), and OVHcloud lists no flexible twin for it, so it is taken as it is, 0.06392 CAD per hour counting the instance, its public IPv4 address and its local storage, excluding tax
```

The listing answers for every region of the list,
in the order a create tries them.
It marks the size a create would take in the first region whose quota holds one,
and a region that can give nothing prints what it lacked instead;
see [Regions and quota](the-ovhcloud-backend.md#regions-and-quota) for what that is.

Writing the same floors out,
`mvm --backend ovh sizes --vcpus 4 --memory 8`,
prints the same rows for the same regions with the same mark on `d2-8`,
and only the header differs:

```text
- region BHS5: 11 sizes fit at least 4 vCPUs and at least 8 GiB of memory, ordered cheapest first by the whole hour OVHcloud bills; the first 4:
```

A create that writes neither number prints the machine as
`the default's floors of at least 4 vCPUs and at least 8 GiB of memory (the caller wrote no number) fit d2-8 (4 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk), and OVHcloud lists no flexible twin for it, so it is taken as it is, 0.06392 CAD per hour counting the instance, its public IPv4 address and its local storage, excluding tax`.
That line is what this branch's create tests expect for the stand-in catalogue they hold,
not a capture of a real create;
a create is a billed write,
and this round read and made nothing.

A request that names `--vcpus` and no `--memory` gets 2 GiB of memory for each named vCPU on a rented machine:
Beam,
beam-container,
Google Cloud,
Amazon,
Hetzner,
OVHcloud and `auto` all read that ratio from one place,
`src/backend/memory-for-a-rented-machine.ts`,
so 8 vCPUs ask for 16 GiB and 16 vCPUs ask for 32 GiB.
The ratio comes from measured runs:
the whole suite of the Git wrapper ran well with 16 GiB at 8 processors and 32 GiB at 16,
and small jobs of mvm's own tests peaked at 1.6 GiB on 4 processors,
with more records of real runs,
one for each job,
kept by mvm's run record store.
A caller's `--memory` always wins:
`--vcpus 16 --memory 4` asks for 16 vCPUs and 4 GiB.
`--memory` alone sets the memory floor and leaves the vCPU floor to the backend,
as before.
A create with neither number still gets 4 vCPUs and 8 GiB on every backend,
and a `run` or `run-commit` with neither number gets the recorded size when the job has one and 4 vCPUs and 8 GiB otherwise.
A run or run-commit that names one number keeps that number and today's rule for the other,
so the record choice is not applied.
Local places keep their own rules:
`libvirt` gives a guest the memory its family's default is (8 GiB for Linux and Windows,
3 GiB for ReactOS) whatever `--vcpus` says,
and `podman` gives a container the default 8 GiB whatever `--vcpus` says,
filling the processor default when only `--memory` is written.
The default numbers and the floors in effect live in `src/backend/size-request.ts`,
which every backend and every command that makes a machine without numbers reads.

A size named outright with `--server-type` (or `MVM_OVH_FLAVOR`,
or `MVM_HCLOUD_SERVER_TYPE`) cannot be combined with either number:
the two can disagree,
and the create refuses naming both and how to choose one.
A clone keeps the source machine's size,
so a floor beside a clone is refused rather than quietly ignored:
that covers `mvm create --from`,
`mvm run --from`,
and the MCP server's `create_vm` and `run_in_vm` carrying `from`.
A size named outright beside a clone is refused the same way,
because a clone boots its source machine's own disk,
and cannot be made at another size:
on OVHcloud the refusal names `MVM_OVH_FLAVOR`,
the word that names a clone's size,
and on Hetzner `MVM_HCLOUD_SERVER_TYPE`,
so a person naming a size for a clone is told which word to use,
instead of being handed a machine of the source's size.
The libvirt backend ignores `--server-type` on every command,
a clone included,
and its own help says so.

A refusal names only the ways the calling command has.
`mvm create` and `mvm sizes` parse `--server-type`;
`mvm run` does not,
so a run's refusal names `MVM_OVH_FLAVOR` alone,
and `MVM_HCLOUD_SERVER_TYPE` on Hetzner.
Naming an option the calling command rejects costs an unknown-option error,
and a second try.
That is what a run's refusal did,
before the caller began telling the create path which option it parses.
The MCP tools do the same with their own names:
`create_vm` offers `server_type`,
and `run_in_vm` offers no size word at all.

Which size a backend takes among the ones that meet both floors is that backend's own rule,
and each backend's subsection says what it takes:
the libvirt backend gives exactly the numbers,
the Hetzner backend takes the smallest server type that fits,
the OVHcloud backend takes the cheapest size that fits,
or the smallest numbers when no hourly price can be read,
and the Google Cloud backend takes the cheapest fitting type and model by the spot or standard rate read from its price list at the choice,
or the smallest by vCPUs and then memory when no row was priced.
The virtual provider orders every fitting Beam and Google Cloud offer by hourly price from each provider's price list,
after this workstation while its room admits the job,
and tries this workstation last when only its load sent the job away.

## Seeing what a create would take, without creating it

`mvm sizes` prints what a create with the same arguments would do,
and makes nothing:

```sh
mvm --backend libvirt sizes
mvm --backend libvirt sizes --vcpus 2 --memory 8
mvm --backend ovh sizes --vcpus 4 --memory 8
```

It takes `--vcpus`,
`--memory`,
`--disk-gib`,
`--server-type`,
`--location` and `--image`,
which are the options that decide a create's size,
and it reads through the create's own resolution in one place,
so the size it marks is the size a create takes for those arguments.
It writes no state and makes no machine,
and it reads the same sources a create reads:
the public hourly price catalogue and the project's own flavor list on OVHcloud,
the server type list and the account's pricing header on Hetzner,
and nothing at all on libvirt.

What each backend prints:

- OVHcloud:
  the region a create would use,
  how many sizes are in stock and fit both floors,
  then the cheapest four of them by the whole hour OVHcloud bills
  (the instance row,
  its public IPv4 address,
  and its own GB of local storage,
  excluding tax),
  each saying what it holds and whether it is a flexible twin,
  with the one a create would take marked by a leading `*` and the words `<- the one a create would take`.
  With no numbers it prints the sizes the default floors of 4 vCPUs and 8 GiB select,
  cheapest first,
  and its header says the floors are the default's and not the caller's.
- Hetzner:
  the locations the prices were read in,
  how many server types are offered there with shared cores and fit both floors,
  then the cheapest four by Hetzner's own hourly gross price,
  with the one a create would take marked the same way.
  A create takes the smallest type that fits,
  not the cheapest,
  so the marked row is not always the first one;
  in `0.0151 EUR per hour gross` the figure is Hetzner's `price_hourly.gross`,
  which its documentation calls "Price with VAT added",
  and it excludes the public IPv4 address every server also gets,
  which is billed as its own product.
  The currency is read from the account's pricing header;
  when that read fails the figures are printed without one.
  With no numbers the rows are the types the default floors of 4 vCPUs and 8 GiB select,
  and the header says the floors are the default's and not the caller's.
- Google Cloud:
  the selected zones,
  how many offered machine types fit both floors,
  and the cheapest four by the spot rate read from Google Cloud's own price list at the choice,
  each naming its region,
  its vCPUs and memory,
  and its accepted boot disk type,
  with the one a create would take marked the same way;
  a type with no price row names the price-list read date or the named fallback.
- auto:
  every priced Beam and Google Cloud offer of the kind a create asks for,
  in the order a create asks them,
  and a header line saying which place comes when,
  read from the same order a create follows
  (`src/backend/asks-each-place-in-turn/creation-order.ts`):
  this workstation first while its room allows it,
  last when only its load sent the job away,
  or not asked when its route cannot run the job;
  each offer naming its price,
  region and price-list read date,
  with any stale or unreadable price-list fallback named.
- libvirt:
  the one guest a create would allocate,
  its virtual CPUs,
  its memory in mebibytes and gibibytes,
  its disk (the size `--disk-gib` asks for,
  or the image's own default),
  and that this machine bills nothing.

The Google Cloud and Amazon listings price the machine,
not its disk:
Amazon says its price excludes the disk and public address,
and Google Cloud names the boot disk type without its price.
The disk a create adds costs separately:
Google Cloud's disk price list read on 2026-12-25 charges 0.08 USD per GiB-month
for Hyperdisk Balanced space,
plus 0.005 USD per provisioned IOPS-month above 3,000
and 0.04 USD per MBps-month above 140
(`doc/where-the-checkout-on-a-rented-machine-spends-its-time.md`).
A 100 GiB disk therefore costs 8.00 USD a month in capacity,
plus any performance above those free allowances.
Amazon's snapshot storage was 0.05 USD per GB-month in us-east-1 on 2026-12-25
(`doc/the-aws-backend.md`),
and its gp3 volume price is not in this package's records.
The local backends bill nothing.

Four rows is this build's own choice,
recorded at `LISTED_SIZES` in `src/backend/sizes-listing.ts`:
the project's worked example of the listing prints "the four cheapest of the sizes that fit"
(`doc/planning/mvm-create-takes-vcpus-and-memory-and-picks-a-size.md`,
Decision 3),
a longer listing puts the marked row among rows a person cannot compare,
and the header above them says how many sizes fit in all,
so the cut hides nothing.

When the price read fails on OVHcloud the listing says so,
orders the sizes by their numbers instead,
and prints no price,
which is what a create does with the same failed read.
When nothing fits,
the command exits nonzero and prints the same refusal a create would,
which names the sizes nearest the ask with their numbers,
their disk,
their whole hourly price and which way each is off.

## What the memory number comes to inside the guest

`--memory 4` asks for at least four gibibytes.
The libvirt backend defines a domain with `4096` MiB for it.
The Hetzner and OVHcloud catalogues publish one number per size instead,
and the two backends compare the ask against that number:
a size listed with 4 meets `--memory 4`.

On OVHcloud the listed number counts thousands of mebibytes,
not gibibytes:
a size listed with 4 holds 4000 MiB,
which is 3.91 GiB,
and neither 4 GiB nor 4 GB counted in thousands.
The billed runs and the guest's own memory lines behind that,
OVHcloud's published `4000`,
and the note that one size was measured are in [the OVHcloud backend decision][ovh-memory-measurement].

The line a create prints says both numbers.
The figure OVHcloud lists stays,
because it is the number the ask is compared with,
and what the size holds is printed beside it:

```text
size at least 2 vCPUs and at least 4 GiB of memory fits d2-4 (2 vCPUs, 4000 MiB (3.91 GiB) of memory, which OVHcloud lists as 4 GiB, 50 GB of disk), 0.03732 CAD per hour counting the instance, its public IPv4 address and its local storage, excluding tax
```

The guest's own total is below the 4000 MiB the size holds,
because the guest kernel keeps part of it,
and mvm cannot see that part:
`d2-4` reported 3815 MiB,
about 185 MiB below the 4000 MiB it holds,
which leaves the guest 281 MiB short of the 4 GiB that was asked for and printed.
So the three numbers say this:
`--memory 4` takes a size OVHcloud lists with 4,
whose machine holds 4000 MiB,
whose guest reports about 3815 MiB.
A person budgeting memory for a command reads the `MiB (GiB)` figure in the line,
and someone who needs a full 8 GiB of guest memory asks for 9.

Hetzner's own API reference states a server type's memory in GB
("Memory a Server of this type will have in GB.",
`https://docs.hetzner.cloud/#server-types`,
read on 2026-11-28),
not as a number of mebibytes,
so the Hetzner line keeps quoting the catalogue's number and unit as published
and the `MiB (GiB)` wording this section states is OVHcloud's alone.

## On the libvirt backend

A libvirt guest gets exactly the numbers asked:

```sh
# package/mvm/cli/doc/choosing-a-machines-size.md -- two vCPUs and 4 GiB of memory
mvm --backend libvirt create --vcpus 2 --memory 4 dev-01
```

That defines a domain with two vCPUs and `4096` MiB.
Without the options a guest keeps the [VM defaults](libvirt-machines.md#vm-defaults),
four vCPUs and 8 GiB.

The guest lives in the cgroup of `mvm-libvirt-session.service`,
whose `MemoryMax` is three quarters of the machine's total memory
([Session daemon](host-tools-and-the-session-daemon.md#session-daemon)).
A guest that asks for more than that cap is not refused:
the domain is accepted and the guest starts.
The cap limits how much the whole unit may touch,
not how much one domain may declare,
and a guest seldom touches every page it was given.
What the cap does is bind every guest together:
once they touch more than those three quarters,
the kernel's out-of-memory killer ends a process inside a guest instead of letting the host's own work be swapped out.
mvm refuses only what it can prove wrong,
and what a guest will touch later is not something it can prove.

`mvm list` shows the numbers a guest was given,
read from the metadata mvm wrote beside its disk.
A guest made before mvm recorded them shows no size at all rather than a default it never had.

One round reads its own machines only,
with `mvm list --prefix <yours>`.
That listing counts the machines of other rounds,
and names none of them:

```sh
# package/mvm/cli/doc/choosing-a-machines-size.md
mvm --backend ovh list --prefix yd-
```

That count is the whole of what the line says about another round,
so a log of a round's own listing may be committed where a whole one may not.

When a backend reports an incomplete inventory,
`mvm list` prints the readable rows,
explains what is missing on standard error and exits with status 1.
With `--prefix`,
the count of other machines covers only the readable rows.
The error omits names belonging to other rounds even with `--verbose`.
A missing name is inconclusive.
Retry before using the listing to decide that a name is free or a machine is gone.
The virtual provider keeps its records when another provider could not be read.

## On the hetzner backend

The same rule runs over server types,
from the fields Hetzner's own server type object carries:

- a type is a candidate only when it is not deprecated,
  is offered in at least one of the requested locations,
  and is sold with **shared** virtual CPUs;
  a plan sold with `dedicated` cores is a different product and is never picked without being named
  (Hetzner:
  "Every dedicated resources instance has its own dedicated CPU resources",
  [server types][hetzner-server-types]);
- of those,
  only types whose `cores` and `memory` are both at least what was asked;
- the smallest candidate wins:
  cores,
  then memory,
  then disk,
  then the name.

```sh
# package/mvm/cli/doc/choosing-a-machines-size.md -- at least two vCPUs and 4 GB of memory, fsn1 then nbg1
mvm --backend hetzner create --vcpus 2 --memory 4 build-box
```

Before it creates anything the command prints the type it picked with its numbers,
in the shape `cx23 (2 cores, 4 GB of memory, 40 GB of disk)`.
Which type that is,
and what its numbers are,
comes from the catalogue at call time:
Hetzner publishes a table per plan,
and [deprecated plans][hetzner-deprecated-plans] carries the table's shape
(`CX22` is 2 vCPUs,
4 GB of RAM and 40 GB of SSD).
A create never picks a deprecated plan,
so the type it prints is not one from that table.

## On the ovh backend

Every machine mvm picks for itself is OVHcloud's **flexible instance**.
The owner typed "For OVH,
'flexible instance' should always be checked" on 2026-11-28,
and answered the three things that sentence left open the same day
(`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
"Every OVHcloud machine is a flexible instance"):

- a size with no flexible twin,
  which is every `d2` size,
  stays a candidate and is made as it is,
  and the line a create prints says the size has no flexible option;
- a size a person names outright is made exactly as typed,
  with the suffix or without it,
  so `--server-type b3-16` and `MVM_OVH_FLAVOR=b3-16` make a plain `b3-16`;
- the sizes mvm picks itself are an ask with numbers,
  a create without numbers,
  and a clone that names no size.

A flexible twin is OVHcloud's own variation of a size:
"Flexible instance (available for eligible models only):
single 50 GB disk,
allows resizing to higher or lower models" ([create a Public Cloud instance][ovh-getting-started],
step 4.9).
It gives up the disk a classic model of the same size carries:
`b3-16` states 100 GB and `b3-16-flex` states 50.
It also cannot be turned back into a classic instance
("If you are editing a flex instance,
you cannot revert to a classic instance
via the OVHcloud Console.",
[resize an instance][ovh-flex]),
and switching to one is not offered in that console at all,
only through the OpenStack CLI.
mvm never resizes a machine,
it destroys and remakes one,
so the resizing a twin allows is unused;
what mvm uses is the 50 GB disk and the owner's sentence.

A create that names no number is given the default floors of 4 vCPUs and 8 GiB,
and takes the cheapest in-stock size that meets them among the families
OVHcloud sells as general-purpose Linux machines,
made as its flexible twin.
Those are the same families every other walk here keeps,
so a GPU,
storage-shaped,
bare-metal or other-OS family is never taken on this path either.
A clone takes no numbers of its own,
so a clone that picks a size is given the same floors,
in the source's region,
and takes the smallest size that meets them there:
the clone keeps the order it always had and reads no hourly price.
A region with no such family in stock is refused rather than given a size of another family:
the refusal says how many in-stock sizes the family rule left out,
names the largest of them,
and says that `--server-type` or `MVM_OVH_FLAVOR` names a size outright.
A clone's refusal names `MVM_OVH_FLAVOR` alone,
because a clone takes no size word of its own,
and `create --from` refuses a `--server-type`,
before it reads the source:
that option cannot be honoured by a clone,
whose disk is the source's own.

When a floor is asked for,
among the flavors the region has in stock,
the backend keeps only families OVHcloud sells as general-purpose Linux machines,
keeps those whose vCPUs and memory are both at least what was asked,
reads what an hour of each costs,
and takes the cheapest.
The price comes from OVHcloud's public order catalogue,
`GET /v1/order/catalog/public/cloud`,
whose answer prices each flavor's hourly plan code
(`c3-4.consumption`) in the currency its own `locale` names.
A flavor record carries no price,
so this is one extra read,
made once per create.
The catalogue read is the one for the subsidiary the API host belongs to:
`ovh-ca` reads the `CA` answer,
`ovh-eu` the `FR` one,
and `ovh-us` the `US` one.
The host says where the account is served,
never where a machine runs.
The figures below are the `CA` answer's own,
recorded as read on 2026-11-28.

A size the catalogue publishes no hourly price for is never picked,
so a flavor whose `planCodes.hourly` the answer does not price is not a candidate even when it would fit.
No plan code in that answer carries `flex` at all,
because a twin carries its plain size's hourly plan code;
none of the 2679 `CA` addons of 2026-11-28 carries one,
and neither does any of the 2683 `FR` or 626 `US` addons of that day:
the project's own `BHS5` flavor list of 2026-11-28 answers `b3-16.consumption` for `b3-16-flex`,
beside 50 GB of disk where `b3-16` states
100.
So a twin is priced through that code,
and its hour counts its own 50 GB rather than the plain size's amount.

A size whose twin OVHcloud lists and has none of in stock is refused rather than made without its twin:
the walk leaves that pair out and the refusal names the twin,
so a machine mvm picks is never the plain size of a family that has a twin.
A create that names no number and lands on such a size refuses and names the twin too.

The line a create prints names the twin and says which size it was flexed from
(`, the flexible twin of b3-16`),
or says that the size has no flexible twin and is taken as it is.
A size a person named gets no such clause,
because nothing about it was changed.

### What the printed price counts

The figure is the **whole hour** OVHcloud bills,
not the instance row alone.
OVHcloud sells an hour of a machine in three lines,
and the same answer prices all three:

- the instance row,
  the flavor's own hourly plan code,
  `d2-8.consumption`;
- the public IPv4 address every machine mvm makes reaches the network on,
  `publicip.ip.hour.consumption`,
  CA$0.00432 per hour in the `CA` answer of 2026-11-28;
- local storage,
  which only the Gen 3 families (`b3`,
  `c3`,
  `r3`) bill apart from the instance.
  An instance plan names the addon that bills its own storage
  (`instance.local-storage-gen3-gb.hour.consumption` at CA$0.0002333 per GB-hour,
  or the zero-priced line the earlier ranges name),
  and the GB it carries is in its own technical blob.

So the `CA` answer of 2026-11-28 gives `b3-16` CA$0.19135 an hour
(its row CA$0.1637,
the address CA$0.00432,
and its 100 GB at CA$0.0002333) and `d2-8` CA$0.06392
(CA$0.0596,
the address,
and its 50 GB on the zero-priced line),
and those are the price page's own figures for those sizes.

The GB of that third line is the machine's own,
never its plan's.
`b3-16-flex` carries `b3-16.consumption` and 50 GB,
so its hour is the same row and address with 50 GB of storage,
CA$0.179685,
and that is the figure a create prints for it.
OVHcloud bills the local disk the instance carries,
so a twin's 50 GB is the whole local line its name states:
"choose a flex instance that only includes 50 GB of local disk" ([the end of all-inclusive pricing][ovh-pricing],
read on 2026-11-28).
The project's usage read for a run is in
[What a flexible instance's storage costs](#what-a-flexible-instances-storage-costs).
The seven sizes this was checked against that day,
`d2-2`,
`d2-8`,
`b2-7`,
`b3-16`,
`c3-4`,
`c3-8` and `r3-16`,
sum to the page's own whole-hour figure to the last digit.

The figure leaves out the tax,
which every price here excludes,
and the lines a machine mvm makes does not carry:
traffic (the answer's own `bandwidth_instance_in` and `bandwidth_instance_out` lines are priced 0 in the `CA` answer,
and mvm adds none of them),
the Windows licence line only `win-*` flavors list,
snapshots and volumes a create does not make,
the 12-month savings plans the page also sells,
and a local zone's address,
which has its own variant of the address line,
priced as the base line in the `CA` and `FR` answers that day,
and differently in the `US` one.

A size whose storage line the answer does not price,
or whose body states no storage amount,
is left out entirely rather than priced as if that line were free.
So a size that is cheaper by its row alone can lose to one whose whole hour is cheaper,
and the same sum decides what is printed and what is compared.

When the price read cannot be had,
the order falls back to the numbers alone:
vCPUs,
then memory,
then disk,
then the twin's name.
That covers a refused call and an answer carrying no price for the address line,
which every machine carries.
The command says which order it used:

```text
size at least 2 vCPUs fits d2-4 (2 vCPUs, 4000 MiB (3.91 GiB) of memory, which OVHcloud lists as 4 GiB, 50 GB of disk), 0.03732 CAD per hour counting the instance, its public IPv4 address and its local storage, excluding tax
```

That line is printed before anything is created.

The American subsidiary's answer states its instance rows with no interval unit at all,
which this read does not take for an hour
(measured 2026-11-28:
192 metered instance entries there,
none of them stating an hour),
so no size reads as priced on that host and a sized create there refuses naming the catalogue.
The `CA` and `FR` answers state their instance rows by the hour and work.

```sh
# package/mvm/cli/doc/choosing-a-machines-size.md -- at least two vCPUs and 4 GiB of memory in BHS5
mvm --backend ovh create --vcpus 2 --memory 4 build-box
```

Before it creates anything the command prints the size it picked,
its numbers and its whole hourly price,
which is the line quoted in the section above.
That is what a live `BHS5` catalogue gives for those floors:
`d2-4` and `c3-4` both have 2 vCPUs and 4 GiB,
and `d2-4` costs less.

Families kept,
by the catalogue's own names:

- `b2` and `b3`,
  general purpose;
- `c2` and `c3`,
  compute optimized;
- `r2` and `r3`,
  memory optimized;
- `d2`,
  discovery,
  the entry-level shared-resource family.

Families left out:

- GPU and accelerator families,
  which OVHcloud's worker-node guide names as `GPU (T2-*, L4-*, L40S-*)`,
  and the `t1` family the catalogue files under `ovh.raid-nvme.t1`.
  The region also carries one image whose `flavorType` restricts it to `g1,g2,g3,t1,t2,i1,a100,l4,rtx5000,l40s`;
- the storage-shaped `i1` family,
  which OVHcloud calls **Storage Optimized**
  and sells for NVMe input and output rather than for memory;
- bare metal sizes,
  named `bm-*` and called **Metal Instances**;
- anything whose flavor targets another operating system,
  which a `win-*` name and a `windows` `osType` mark;
- any family this build does not know.
  A family added to the catalogue after this code was written is therefore refused rather than booted unseen,
  which is what keeps a GPU machine out even when it is the only in-stock size
  that would fit.

The rule is a keep list and not a drop list on purpose:
a name nobody has seen yet cannot be picked by accident.
It governs what mvm picks,
never what a person names:
`--server-type` or `MVM_OVH_FLAVOR` takes the flavor it names,
GPU or any other family,
as before.

A size equal to its `-flex` twin in vCPUs,
memory and disk keeps the plain one first in a listing that carries both,
so a list of sizes reads in one fixed order.
The walk makes one machine per plain size and never both,
so that step never decides which machine a create takes.
What it takes is the twin,
because the owner asked for it on 2026-11-28,
and a twin's own docs say it cannot be turned back into a classic instance
([resize an instance][ovh-flex]).
mvm never resizes a machine,
it destroys and remakes one,
so the resizing a twin allows is unused;
its 50 GB disk,
which is what it gives up against a classic size,
is the whole reason a twin's printed hour is a different figure.

`mvm list` shows the vCPUs and memory of each instance,
read from its own region's flavor list.
One flavor list is read per region in play,
never one per instance.

### What a flexible instance's storage costs

OVHcloud bills a machine's local disk as a line of its own,
by the GB and by the hour,
and the GB it bills is the disk the instance carries:
a flex instance "only includes 50 GB of local disk" ([the end of all-inclusive pricing][ovh-pricing],
read on 2026-11-28),
where a classic model of the same size may carry 100,
200 or 400.
So `b3-16` is billed 100 GB of storage an hour and `b3-16-flex` 50,
on the same row and the same address,
which is what makes the twin's CA$0.179685 against the plain size's CA$0.19135.

The project's own usage read agrees about the machines it had counted.
`GET /cloud/project/<project>/usage/current`,
a read that creates nothing,
groups the local disk by the plan each machine runs,
one line per plan and region,
and each machine's own quantity on it is its flavor's GB multiplied by the hours it ran:
`b3-8.local-disk-gb` in `BHS5` held one line per `b3-8` machine,
50 GiBh for one hour of its 50 GB disk,
100 for two hours and 150 for three,
and `d2-2.local-disk-gb` held 25 GiBh for an hour of a 25 GB disk.
A machine mvm made shows the same.
The round's own `b3-8`,
made at 22:32 on 2026-11-28 and deleted two minutes later,
was counted in the hour's tally at 23:00 that day with 50 GiBh on `b3-8.local-disk-gb`,
which is its flavor's 50 GB for the hour,
and one minute of instance time,
which is the minimum OVHcloud bills.
So the storage a machine is billed for is the disk its own flavor states,
and for a flexible twin that is its 50 GB.
The round's twin was counted the same way.
`b3-16-flex`,
made at 23:04 the same day and deleted two minutes later,
was tallied in the next hour's read on `b3-16.local-disk-gb`
(the reference names the plan a twin carries,
not the twin) with 50 GiBh and CA$0.011665,
where the `b3-16` machines beside it on that line carry 100,
and its instance time was the one-minute minimum.

[hetzner-deprecated-plans]: https://docs.hetzner.com/cloud/servers/deprecated-plans/
[hetzner-server-types]: https://docs.hetzner.com/cloud/servers/overview#:~:text=Every%20dedicated%20resources%20instance%20has%20its%20own%20dedicated%20CPU%20resources
[ovh-flex]: https://docs.ovhcloud.com/en/guides/public-cloud/compute/resize-instance-manager#:~:text=Flex%20instances%20allow%20resizing%20to%20higher%20or%20lower%20models
[ovh-getting-started]: https://docs.ovhcloud.com/en/guides/public-cloud/compute/getting-started#:~:text=single%2050%20GB%20disk%2C%20allows%20resizing%20to%20higher%20or%20lower%20models
[ovh-memory-measurement]: ../../../../doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md#what-a-sizes-memory-number-comes-to-inside-the-guest
[ovh-pricing]: https://us.ovhcloud.com/resources/blog/public-cloud-the-end-of-all-inclusive-pricing/#:~:text=choose%20a%20flex%20instance%20that%20only%20includes%2050%20GB%20of%20local%20disk
