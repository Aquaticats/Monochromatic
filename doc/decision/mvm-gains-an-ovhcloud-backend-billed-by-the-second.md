# mvm gains an OVHcloud backend, because its instances are billed by the second

Status:
decided by the owner on 2026-11-28.
The backend is not built yet,
and nothing here is approved as complete.

## Decision

`mvm` gains a backend that makes its machines as OVHcloud Public Cloud instances,
beside the `libvirt` and `hetzner` backends
(`package/mvm/cli/src/backend/types.ts`,
`BackendKind`).
Its billed live tests are authorised,
and the region is Canada.

## The owner's words

Typed after 2026-11-28T02:10:19-05:00 and before 2026-11-28T02:14:33-05:00:

> I'm on OVHcloud and I can create API keys for it to be used as a mvm backing provider.
> What do I need to do,
> exactly?
> The reason I'm not picking Hetzner is because Hetzner charges by the hour.

Asked whether the backend is built now,
and whether billed live tests may run once the keys are stored,
the owner was shown these ways:
build now and test when the keys exist;
build now and ask before any billed call;
not yet.
The owner chose none of the listed ways and wrote,
before 2026-11-28T02:21:18-05:00:

> Build and test.
> I just did it.
> region:
> ca.

## What OVHcloud's own documents say

Its billing guide,
[Information regarding Public Cloud billing options][billing-second],
read on 2026-11-28 with the page's own date 2026-11-05:

- an instance on the hourly price is metered by the second:
  "Every second of use is billed,
  beyond an initial 1-minute minimum";
- [the meter starts][billing-active] when the instance reaches the `ACTIVE` status,
  so the time in `BUILD` is not billed;
- [the billing stops][billing-stops] only when the instance is deleted,
  and a stopped or paused instance still counts;
- on the monthly price,
  [each commenced month is billed][billing-month],
  even if the instance is deleted before the month ends.

Its guide [First Steps with the OVHcloud APIs][keys-three] says a script's access is three keys,
an application key,
an application secret and a consumer key,
and that [the rights field][keys-rights] limits them to chosen methods and paths.

Its public schema of the cloud API,
`https://eu.api.ovh.com/v1/cloud.json`,
read on 2026-11-28,
lists `POST /cloud/project/{serviceName}/instance` with the fields `flavorId`,
`imageId`,
`name`,
`region`,
`sshKeyId`,
`userData` and `monthlyBilling`,
and the calls that list and delete instances,
list flavors,
images and regions,
make and delete SSH keys,
and snapshot an instance.
The instance it describes carries no label.

Each sentence quoted here was found on its page with `agent-browser` on 2026-11-28.

## What follows from the decision

- The backend never asks for monthly billing.
- The backend deletes what it made:
  a machine that is only stopped is still billed.
- The backend reads its keys from the environment,
  as the Hetzner one reads `HCLOUD_TOKEN`
  (`package/mvm/cli/src/backend/hetzner/config.ts`),
  and the repository's encrypted `.env.local.json` holds them.
  At 2026-11-28T02:21:18-05:00 that file held these names:
  `OVH_ENDPOINT`,
  `OVH_APPLICATION_KEY`,
  `OVH_APPLICATION_SECRET`,
  `OVH_CONSUMER_KEY` and `MVM_OVH_PROJECT_ID`.
  No value was read.

## The coordinating session's picks, with the veto open
**Written by an agent.**
- The backend speaks the OVHcloud API under `/cloud/project/`,
  with the keys the owner made,
  and not the project's OpenStack endpoints,
  which need a second kind of account.
- The first four names are the ones OVHcloud's own clients read
  (`README.rst` of `github.com/ovh/python-ovh`);
  `MVM_OVH_PROJECT_ID` is this session's own name for the project.
- "region:
  ca" is read as the Canadian API endpoint and the project's Canadian regions.
  The backend takes the regions from the project's own list,
  and no region name is written here from memory.
- A sweep finds the backend's machines by `mvm`'s name prefix inside the one project,
  because the schema shows no label to scope by.
- The backend signs its requests with the runtime's own hash and sends them with `fetch`,
  and adds no dependency for it.

## The owner's answers on the billed test, 2026-11-28

Unapproved and non-final:
the backend has created no machine that answered yet.
Times are this machine's clock,
UTC-05:00.

### The first answer: run the test as built

The owner had written "Build and test."
before the test existed,
so the session listed what the test does,
step by step,
and asked.
The owner chose "Run it as built (Recommended)",
whose text was these steps:

1.  merge the branch,
    then widen AppArmor's `ssh-keygen` profile so it may write under `~/.local/share/mvm/ovh/`;
2.  `mise` gives the five key values from the encrypted secrets file to one process,
    `node src/backend/ovh/provision.expensive.unit.test.ts`;
3.  `ssh-keygen` makes one ed25519 keypair with no passphrase under `~/.local/share/mvm/ovh/`,
    which stays on this machine;
4.  reads:
    the clock,
    the project's regions,
    flavors,
    images and SSH keys;
5.  the public key is uploaded to the project under a name beginning `mvm-`,
    and stays there;
6.  one machine is created,
    of the smallest flavor in stock,
    with `monthlyBilling` false;
7.  up to 300 s for `ACTIVE`,
    then `ssh` as the image's own user with host-key checking off,
    `uname -a`,
    and one file copied in and out of `/tmp`;
8.  the machine is deleted,
    the project is listed,
    and on any failure a guard deletes every machine and snapshot whose name begins `mvm-`;
9.  the test gives up after 900 s.

Not chosen:
the same run followed by deleting the uploaded key and the keypair,
and not running it.

The run of 04:18:56 ended after 8.7 s and created nothing.
OVHcloud answered 404 to a flavor list:
the project lists regions that offer storage only beside the regions that create instances,
both Canadian and both `UP`,
and the name order put a storage-only one first.

### The second answer: diagnose, fix, run again

Asked what may follow,
the owner chose "Diagnose,
fix,
rerun (Recommended)":
read-only signed reads of the region list,
each region's record and each region's flavor list,
kept in scratch for a day with the project identifier masked;
a change to how the backend picks a region,
with a unit test;
and the same nine steps once more.

The reads showed that a region record carries the services the region offers,
and that every region listing a service named `instance` answered the flavor list
while every region without it answered 404.
The default regions now also require that service to be `UP`
(commits `0a899056f5` and `c5f7e90216`).

Before the second run the session also let `ssh` read `~/.local/share/mvm/ovh/`,
in `/etc/apparmor.d/local/ssh`:
the profile lets `ssh` read keys only in the account's `.ssh` folder,
so step 7 would have failed after a machine existed.
That widening was in neither option's text;
it was done under the owner's standing "Always widen apparmor."
and the owner was told in the next question.

The run of 04:38:34 created a machine:
OVHcloud accepted the create with `monthlyBilling` false.
The machine did not reach `ACTIVE` within the 300 s,
the backend deleted it at 04:43:45,
the project listed it as `DELETING` until 04:48:42,
and listed no instance at 04:49:59.
The flavor was `d2-2`,
the smallest in stock and no GPU machine;
the image was "Ubuntu 26.04 - NVIDIA - v595",
a GPU driver image,
because the backend took the newest image whose name starts with `ubuntu`.
The billing guide quoted under "What OVHcloud's own documents say" says the time in `BUILD` is not billed;
which status the machine stood in was not logged,
so whether it was billed is not known.

### The third answer, and "Please don't pick GPU?"

Asked again,
the owner chose "Diagnose,
fix,
third run (Recommended)":
read-only reads of the region's images and flavors,
the project's SSH key names and its instances;
a change to the image choice,
stated as "among active public images whose name starts with the asked name,
take the newest one the chosen flavor can boot,
reading the image's own minDisk,
minRam and flavorType";
a wait that prints each status and names the last one when it gives up;
and the nine steps a third time.

While that ran the owner wrote:

> Please don't pick GPU?

The reads showed that the three fields named in the option cannot tell a GPU driver image from a plain one:
every Ubuntu image in the region states a disk floor of 0,
a memory floor of 0 and no flavor type.
What does tell them apart is the image's tags:
a plain distribution image carries none,
and an image with preinstalled software carries `application` beside a tag naming the software,
`nvidia_ngc` on the GPU driver images.
A second thing would still have gone wrong:
each release has a "- UEFI" variant published a minute after it,
so the newest plain-tagged match is a variant.

So the mechanism differs from the option's text,
and the session put it to the owner again before the third run.
A flavor record carries no field that marks a GPU flavor;
the chooser takes the smallest flavor in stock,
which can be a GPU flavor only when nothing smaller is in stock,
and an explicit guard for that is open.

### The fourth question, left without a choice

The image choice was built as the reads allow
(commits `89776d85bf` and `695d72040d`,
merged as `8200df4622`):
a shorthand never stands for an image tagged `application`,
nor for one whose name extends another match's name,
an image named whole is taken as asked,
and an image the flavor cannot boot by its `minDisk`,
`minRam` or `flavorType` is left out.
Run with the built code on the records read from the project,
`ubuntu` on `d2-2` gives "Ubuntu 26.04".

Asked how the third run may go
(with the machine type pinned to `d2-2` for that one process,
as fixed with the type chosen,
or not now),
the owner chose no option and wrote:

> My impression is mvm should natively support passing how many vcpu and how many GBs of RAM
> and auto pick the most relevant size if the provider doesn't support all mix and match..

So no third run was made.
What "the most relevant size" is,
and how sizes that are special hardware stay out,
are put as separate decisions in `doc/planning/mvm-create-takes-vcpus-and-memory-and-picks-a-size.md`,
and the run waits for the owner's answers to them.

What the two runs left:
one public key in the project under a name beginning `mvm-`,
the keypair under `~/.local/share/mvm/ovh/` on this machine,
and no instance.

## What is not known

- Whether the key the owner made is limited to one project,
  which this session recommended,
  and whether that project is used for nothing else.
- The project's quota of instances,
  cores and memory in a Canadian region.
- How Hetzner bills:
  the statement is the owner's,
  and this session did not check it.
- Whether the wrapper's guest arms run on such a machine.
  Their drivers name the `libvirt` backend today,
  and moving them is separate work.

[billing-second]: https://docs.ovhcloud.com/en/guides/public-cloud/cross-functional/analyze-billing#:~:text=Every%20second%20of%20use%20is%20billed%2C%20beyond%20an%20initial%201%2Dminute%20minimum
[billing-active]: https://docs.ovhcloud.com/en/guides/public-cloud/cross-functional/analyze-billing#:~:text=the%20billing%20meter%20starts%20when%20an%20instance%20reaches%20the
[billing-stops]: https://docs.ovhcloud.com/en/guides/public-cloud/cross-functional/analyze-billing#:~:text=The%20billing%20for%20an%20instance%20stops%20when%20the%20instance%20is%20deleted
[billing-month]: https://docs.ovhcloud.com/en/guides/public-cloud/cross-functional/analyze-billing#:~:text=Each%20commenced%20month%20is%20billed%2C%20even%20if%20the%20instance%20is%20deleted%20before%20the%20end%20of%20the%20month.
[keys-three]: https://docs.ovhcloud.com/en/guides/manage-and-operate/api/first-steps#:~:text=you%20will%20be%20issued%20three%20keys
[keys-rights]: https://docs.ovhcloud.com/en/guides/manage-and-operate/api/first-steps#:~:text=field%20allows%20you%20to%20restrict%20the%20use%20of%20the%20application%20to%20certain%20APIs

## A standing yes for billed runs, 2026-11-28

Typed by the owner at about 2026-11-28T06:18-05:00:

> Why are we even starting new mvm vms when I pointed you to OVH >3h ago?

The session's account,
given to the owner:
two billed runs had failed,
the fix for the second merged at 05:02,
and the third run was never made,
because the session read the owner's sizing sentence as a hold
and put a proposal,
a gate read and a revision in front of the run,
while it kept starting local guests.
The session had also been asking before every billed run.

Asked how far the session may go without asking each time,
the owner chose "Standing yes,
rounds too (Recommended)",
whose text was:

- I and the rounds I start may create OVHcloud machines without asking each time,
  inside these bounds:
- only machines named `mvm-*` in the one project,
- in Canada,
- hourly billing and never monthly,
- each deleted by the run that made it,
- at most six alive at once,
- and I list the project's machines and delete leftovers when a round ends and before I end a turn.

A note added 2026-11-30T13:13:37-05:00:
the line "at most six alive at once" was replaced on 2026-11-29 by the owner's answer "The quotas are the bound (Recommended)"
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"The provider's quotas bound the rented machines alive at once"),
and "in Canada" by the owner's "Make mvm use any region."
No round counts the project's machines before a create.
- A round's commands then carry the keys from the encrypted file (never printed).
- First use,
  at once:
  the live test (create the smallest size,
  run one command,
  push and pull one file,
  destroy).

This replaces the step-by-step approvals this record's earlier sections describe.

The owner also chose that rule `URF` of `AGENTS.md` be replaced,
so that a resource the owner provides is used first and a design question never defers it,
and chose not to add a second rule the session proposed.
The option the owner chose for that second rule still said what happens to the sizing:
the build of `--vcpus` and `--memory` starts now from the owner's own sentence,
as a one-off,
with the session's picks (**Written by an agent**) marked for veto:
the numbers mean at least;
the smallest size that fits wins;
GPU and other special families are left out by family name.
The proposal `doc/planning/mvm-create-takes-vcpus-and-memory-and-picks-a-size.md` no longer stands in front of that build.

## The size taken among those that fit, 2026-11-28

Asked at about 2026-11-28T07:08-05:00 which size `mvm` takes on OVHcloud when several fit an ask,
the owner chose "Cheapest that fits (Recommended)",
whose text was:

- at create time mvm reads OVHcloud's public hourly prices,
  keeps the sizes whose vCPUs and memory are both at least the ask,
  and takes the lowest-priced one,
  printing the size and its price before anything is created;
- example:
  `--vcpus 2 --memory 6` ends on `d2-8` at CA$0.0596 per hour;
- it gives up the sizes with no published price (the `-flex` twins),
  which are never picked;
- still open after a yes:
  the price read itself has not been made from this machine yet;
  if it cannot be had,
  mvm falls back to smallest numbers and says so.

The option not chosen ordered the fitting sizes by vCPUs,
then memory,
then disk,
and ended the same ask on `b2-7` at CA$0.1135 per hour.
The prices are OVHcloud's price page for Canada,
Linux,
excluding tax,
read 2026-11-28 by the round that revised `doc/planning/mvm-create-takes-vcpus-and-memory-and-picks-a-size.md`.

The same question restated the session's two other picks,
each still open to the owner's veto and neither answered:
the numbers mean at least;
and no GPU size is ever taken,
built as a list of the five general families,
so that a GPU family OVHcloud adds later cannot be picked.

## All guest work runs on OVHcloud, 2026-11-28

The [compute and release decision](./ovh-kubernetes-for-jobs-and-prebuilt-component-releases.md)
clarifies which jobs need a guest and which run on Kubernetes.

Typed by the owner at about 2026-11-28T07:30-05:00:

> Set a reminder for yourself for OVH for 8am.
> By then,
> switch to OVH for all guest work no matter what.

So from 2026-11-28T08:00-05:00 no guest work runs on this machine:
no round makes a local guest or starts a command in one,
and no brief names one.

What the session did with it,
recorded 2026-11-28T07:34:42-05:00:

- a command that ends at 08:00 and a one-shot schedule at the same minute are armed;
- merge `832b3e25c2` puts the guest drivers' switch on `main` ahead of its round's end:
  a driver takes its backend from the environment variable `MVM_BACKEND`,
  and `libvirt` is only what it takes when nothing is said;
- every round that holds a local guest is told to stop using it,
  to finish what needs no guest and to name in its report each arm that has not run;
- at 08:00 the session destroys every local guest still alive and tells its round why.

What does not run on OVHcloud at the time of writing:
a guest arm.
The arm scripts reach a guest through a folder shared with the host,
which only a local guest has,
so on OVHcloud a driver makes and prepares a guest and refuses to run an arm.
The round that built the switch is making arms run there,
with the script pushed,
the arm started through `mvm exec` and its log pulled back.
Until that lands no guest arm runs anywhere.

What does run there,
on `main` at `feb999c67a`:
create,
a command,
a push and a pull,
and a destroy that returns when the project's listing has let the machine go;
the billed test passed whole at 2026-11-28T07:32:22-05:00.

### What stood at the mark

Read at 2026-11-28T08:00:05-05:00,
unapproved and non-final:

- on this machine,
  `mvm --backend libvirt list` named no guests,
  and the session libvirt held no domains;
  each round destroyed its own local guest after it was told,
  the last before 07:53;
- on OVHcloud the project listed 2 machines,
  each made by a round;
- `main` holds what a round needs there:
  merge `a2c34bc3f0` makes a plain `/mnt/shared` in a guest that mounts no share,
  so the arm scripts run as they are,
  and merge `b7f9f7ed2c` gives `create` and `run` the two size options.

What is not shown yet:
no arm of a wrapper driver has run to its own result line on OVHcloud.
The recipe's own create,
prepare and one arm of the binding have.

A defect a real run showed that morning,
issue 6664:
the one-shot `run` on a cloud backend drops `--vcpus` and `--memory`
and creates the default size without a word.
A round is fixing it.

### The first arm of a wrapper driver on OVHcloud

Recorded 2026-11-28T08:16:54-05:00,
unapproved and non-final,
from the report of the round that moved the guest drivers (merge `034df18341`).

The driver `e2e:doctor-zfs-route` ran on one OVHcloud machine of four cores and 16 GiB,
through the shared guest steps and with no arm script changed.
Its steps took,
by that round's own clock:
create 75 s,
prepare 7 min 5 s,
the crate's build in the guest 9 min 40 s,
the arm 2 min 3 s,
destroy 35 s.
Two of the driver's three guest tests passed.
The third failed on a difference that both sides of `main` carry since 2026-11-27:
the arm expects the cancel command's check to answer `unknown` while two steps' facts are unread,
and the product answers `pass`.
No control on a local guest was run for it;
the round whose task is the doctor's route facts was told and settles which side is right.

What does not run there:
the recipe's steps whose subject is a reboot or a power cut,
because `mvm` never stops or resumes an OVHcloud machine;
and the step 22 measurement driver,
whose wait reads the host's own side of the folder a local guest shares.

One collision to know of:
a round's command failed once with a missing module
while the session rebuilt `mvm` in the main checkout,
because every round's `mvm` is the main checkout's.
The session rebuilds it there only when the launcher itself changed.

### What a size's memory number comes to inside the guest

Recorded 2026-11-28T08:24:56-05:00,
unapproved and non-final,
from the billed run of the round that closed issue 6664 (merge `95f65ed945`).

An ask of two cores and 4 GiB took the size `d2-4`,
whose catalogue number for memory is 4.
The guest's own total read 3,906,272 kB,
which is 4.000 GB counted in thousands and 3.725 GiB:
281 MiB,
or 7.4 percent,
under the number `mvm` prints as GiB.
So a floor of `--memory 4` on OVHcloud ends on a guest with about 3.73 GiB today.
The record of it for a user of `mvm` is `package/mvm/cli/README.md`,
"What the memory number comes to inside the guest".

What that reading left open,
whether the size is 4 GB in thousands or 4 GiB with a reservation taken off,
a second billed run settled.
Recorded 2026-11-28T08:49:43-05:00,
unapproved and non-final:
the same ask took the same size,
and inside the guest the firmware's memory device reads `Size: 4000 MB`,
the kernel's boot line reads `Memory: 2901048K/4095460K available`,
`lsmem` reports blocks of 128M with 4G online,
and the guest's own total reads 3,906,276 kB.
So a size listed with 4 holds 4000 MiB.
That is neither 4 GiB,
which is 4096 MiB,
nor 4 GB in thousands,
which is 3815 MiB;
the guest keeps about 3.73 GiB of it after the kernel's own reservation.
One size was measured.
OVHcloud's own guide to the OpenStack client prints `4000` in the RAM column for the same size,
which agrees.

What follows for a floor typed in GiB and compared number to number,
as `mvm` does today:
it is met by a size 2.3 percent smaller than asked.
An ask of 8 GiB is 8192 MiB,
and a size listed with 8 holds 8000 MiB.
Whether a floor is strict and takes the next size up,
or means the size the provider calls by that number,
was the owner's choice,
and the owner chose the provider's label with the size's true amount printed:
`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"A typed memory number on a cloud:
the provider's label,
printed truly".

The same merge makes the one-shot `run` hand the asked numbers to its create on every backend,
refuses either number beside a clone on every path,
and corrects the help's words to the rule that is built.

## Every OVHcloud machine is a flexible instance, 2026-11-28

Recorded 2026-11-28T16:02:42-05:00.
The owner typed,
while the coordinating session was merging rounds:

> For OVH,
> "flexible instance" should always be checked.

The words name an option ticked when a machine is made.
In OVHcloud's API the same choice is the size's twin whose name ends `-flex`.

### What the project's size list answers, read 2026-11-28T16:12:28-05:00

One read of the project's size list for the region `mvm` creates in,
a read that makes nothing,
by a script kept in scratch;
only public size names and numbers were printed.

- The list holds 182 sizes,
  94 of them for Linux,
  38 of those named `-flex`.
- Every size of the families `b2`,
  `b3`,
  `c2`,
  `c3`,
  `r2` and `r3` has a twin.
  No size of `d2`,
  `i1`,
  `t1` or `t2` has one.
- Every twin states 50 GB of disk,
  where its plain size states 50 to 400 GB.
- Every twin carries its plain size's hourly plan code,
  for example `b3-16.consumption` for `b3-16-flex`.
- Every twin was in stock.

### What that corrects

"The size taken among those that fit,
2026-11-28" records that the `-flex` twins have no published price and are never picked.
That is wrong for this region.
A twin is priced through its plain size's plan code,
so it is a candidate,
at its plain size's whole hour.
`package/mvm/cli/src/backend/ovh/flavors.ts`,
`orderFlavors`,
breaks a tie on price by the smaller disk and then puts the plain size first.
So as built at `88f152d8a9` a sized ask takes the twin where the plain size's disk is larger than 50 GB,
and the plain size where both hold 50 GB.
That is read from the code and the list,
not from a run.

### What the sentence did not decide, and the owner's answers

Three things the sentence left open were put to the owner through the question tool at 2026-11-28T16:35 and answered within the minute.
Recorded 2026-11-28T16:35:15-05:00.

#### A size with no flexible twin

No `d2` size has a twin,
and under "the cheapest that fits" a `d2` size is the cheapest for every ask up to 4 vCPUs and 8 of memory.
The owner chose "Take it as it is (Recommended)":

> How:
> mvm makes the flexible twin of every size that has one;
> a size with none (every d2 size) stays a candidate and is made as it is,
> and the line a create prints says the size has no flexible option.
> Example:
> `--vcpus 2 --memory 4` makes `d2-4` at about CA$0.037 an hour,
> not flexible;
> `--vcpus 4 --memory 16` makes `b3-16-flex`.
> Gives up:
> the cheapest machines are not flexible,
> so "always" holds only where OVHcloud offers the box.

The option not chosen left every size without a twin out of the candidates.

#### A size a person names outright

The session recommended changing a named plain size to its twin.
The owner chose "Keep what was named":

> How:
> a named size is made exactly as typed;
> only the sizes mvm picks itself become flexible.
> Gives up:
> "always" has an exception anyone can type,
> and guest rounds are flexible only because their briefs name a `-flex` size.

So `MVM_OVH_FLAVOR=b3-16` and `--server-type b3-16` make a plain `b3-16`.
The sizes `mvm` picks itself are an ask with numbers,
a create without numbers,
and a clone that names no size.

#### The size guest rounds name

The owner chose "b3-8-flex (Recommended)":

> How:
> every guest round's brief names `b3-8-flex`:
> 2 vCPUs,
> 8000 MiB,
> 50 GB of disk,
> about CA$0.098 an hour;
> five fit inside the quota at once.
> A round whose arm does not fit says so and takes the next flexible size up.
> Gives up:
> half the cores,
> so each build takes longer than on four,
> and the forced-removal arms have only ever run on 100 GB of disk.

Guest rounds name `b3-8-flex` from now,
in place of `b3-16`.
What the question stated beside it:
the timing page `doc/planning/ovhcloud-d2-8-timed-against-b3-8-on-the-wrappers-guest-build.md`,
on which `b3-8` built the wrapper in every round with at least 4,654 MiB of memory unused;
and the project's memory quota of 44000 MiB,
which held two rounds of 2026-11-28 waiting more than an hour each for room,
while other rounds' machines,
two of them of 16000 MiB,
filled it.

#### Still not read

By which price a twin is ranked and printed:
whether its storage is billed for its own 50 GB or for its plan's GB is not read.
The round that builds these answers reads it.

## Two decisions of the sizes proposal, taken with the veto open, 2026-11-28

Recorded 2026-11-28T20:39:51-05:00.
Unapproved and non-final.
Neither is an answer of the owner's.
Each is the coordinating session's pick,
taken under the owner's instruction for the session,
"Please make any non-destructive options (when they are the ones I would likely have picked) yourself from now on for
this session.",
and each stands open to the owner's veto.
The proposal is `doc/planning/mvm-create-takes-vcpus-and-memory-and-picks-a-size.md`,
and the numbers are its own.

### Decision 2: when no size meets the ask, the create refuses and names the nearest sizes

How it works:
the flavour list is read,
the sizes closest to the ask are named with their numbers,
their disk and their whole hourly price and which way each is off,
and the command exits nonzero having created nothing.
What it changes for good:
nothing is created and nothing is billed.
What it gives up:
a second command,
and an unattended run fails where a smaller ask would have run.
The way not taken creates the nearest size,
which can be smaller than the ask.

### Decision 3: the size and its price are seen through the create's own line and a list command

How it works:
the create's line is what the owner already chose,
and the answer an MCP caller gets carries that line where it said only that the machine was created.
A list command,
`mvm sizes`,
takes the same numbers a create takes,
prints the sizes that fit with their whole hourly prices,
marks the one a create would take,
and touches nothing.
It reads through the same resolution a create uses,
so the two cannot disagree.
What it gives up:
a second command that nothing ties to the create that follows.
Not taken:
a preview flag on `create` and `run`,
which stays available.

### Decision 7 was open when these two were taken

What a create without the numbers gets is a spend choice,
and it is the owner's.
It was asked once the list command existed,
so that each option was shown with the machine and the price the built program prints for it:
section "A create without the numbers gets 4 vCPUs and 8 GiB" of this record.

## A create without the numbers gets 4 vCPUs and 8 GiB: "One default: 4 and 8 (Recommended)"

Recorded 2026-11-28T21:31:52-05:00.

### What the built program printed

`mvm sizes`,
merged as `bb2ee9dd5f`,
reads and makes nothing.
Run against OVHcloud's catalogue on 2026-11-28,
with no numbers it answered that a create takes `d2-2`:
1 vCPU,
2000 MiB of memory,
25 GB of disk,
0.02102 CAD per hour,
with no flexible twin listed for it.
With `--vcpus 4 --memory 8` it answered that 32 sizes fit and that a create takes `d2-8`:
4 vCPUs,
8000 MiB of memory,
50 GB of disk,
0.06392 CAD per hour,
with no flexible twin listed for it either;
the next three were `c3-8-flex` at 0.162085,
`b3-16-flex` at 0.179685 and `b2-15-flex` at 0.21912 CAD per hour.
Each hour counts the instance,
its public IPv4 address and its local storage,
excluding tax.

The same evening a round's create with no numbers took `d2-2` by mistake,
which cannot hold the wrapper's build,
and the round destroyed it.

### The answer

The owner was asked what a create gets when the caller writes no `--vcpus` and no `--memory`,
the same for `mvm run` and the MCP tools,
ranked one default everywhere,
then no default on a cloud,
then today's defaults,
and answered:

> How:
> a create with neither number is given the floors 4 vCPUs and 8 GiB on every backend,
> for create,
> run and the MCP tools,
> and the backend's own order picks among the sizes that fit
> (on OVHcloud today d2-8,
> 0.06392 CAD per hour,
> no flexible twin listed).
> Changes for good:
> a numberless cloud create costs about three times the smallest size's hour,
> also for a one-line run that needs none of it.
> Gives up:
> the cheapest possible machine by omission;
> a caller who wants it writes --vcpus 1.
> Hetzner's price for it was not read
> (no call to Hetzner is allowed).

### What the answer leaves undecided

- What the default costs on Hetzner,
  which nothing has read.
- Whether the local backend's own default,
  4 vCPUs and 8,192 MiB,
  becomes the same floors read through one place or stays its own constant;
  the two give the same guest.
- Whether a caller who writes one number of the two gets the other from the default.
