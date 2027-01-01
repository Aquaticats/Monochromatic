# What a Google Cloud run-commit keeps between runs

Status:
unapproved and non-final.
A Pi run wrote this page on 2026-12-20T05:05:00-05:00,
updated 2026-12-22T14:15:04-05:00 for the container route,
and its report cites no owner acceptance.
What is done:
the provider-neutral `run-commit` core under `package/mvm/cli/src/backend/run-commit/` owns the commit preflight,
guest script,
template lock,
teardown and exit status rules;
Beam,
Google Cloud,
the local libvirt provider and Beam's container sandbox supply ports over it,
and the virtual provider runs the shared preflight once and orders the cheapest
offer of the declared kind after this workstation while `LXO` admits it.
Google Cloud Run jobs have no `run-commit` port because a job has no standing
filesystem between executions and refuses file push and pull,
although a plain `run` or `exec` there prints the command's own output and exit
code from Cloud Logging after its execution ends.
What is checked:
the unit tests in `package/mvm/cli/src/run-commit.unit.test.ts` against the Beam and Google Cloud stand-ins,
the container-related `run-commit` controls in
`package/mvm/cli/src/backend/asks-each-place-in-turn/run-commit-container-offers.unit.test.ts`,
the probe record `doc/what-the-google-cloud-probe-measured.md`,
the live billed run of 2026-12-20 recorded in section `The live run`,
and the package's build,
`lint.types` and `lint`.
What is open:
the live `run-commit` took the default amd64 image,
no live run has checked an arm64 image or a named `provision.expensive` size,
and no full live `run-commit` has yet used Beam's container sandbox through the virtual provider.

## The template

The owner answered "A kept disk (Recommended)"
(`doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`,
section "The design's questions,
answered at about 18:40").
One Compute Engine boot disk per worktree template carries the prepared root.
Its name is `mvm-` followed by the worktree template name,
and it carries labels `mvm=true` and `mvm-template=<template name>`.

The first run creates the disk from `ubuntu-2604-lts-amd64` in `ubuntu-os-cloud`
and attaches it as the instance's boot disk.
A later run attaches the same disk with `auto-delete=no`,
so deleting the ephemeral instance leaves the kept disk.
Each run prints one plain line when its machine starts and one when it ends,
saying whether it started from what was kept or from nothing and why,
and what it kept for the next run of this name until 24 hours after the disk was made,
or that it kept nothing and why.
The template is saved after setup and before the command only on a first run,
when no worktree template exists yet,
so a first command that fails still leaves a warm setup;
later runs save the template after the command,
when it ended without an interruption or a lost connection.
A run whose setup phase fails,
or whose connection is lost,
saves no template and deletes the template disk with its machine:
the run boots the kept disk itself,
because copying it (snapshot plus new disk) measured over ten seconds
and a publish of the snapshot alone took 61 s on 2026-12-25.
The next run makes a new template when one was thrown away.
Google Cloud keeps the machine's own boot disk as the template after a clean end and labels it in place;
no snapshot is made,
and a run without a clean end deletes the disk with its machine.
What a run changes outside the checkout is still kept in the template saved
after the command;
keeping those changes out is a separate task that stays open.
A template the listing names while its disk is gone is reported in one line
and replaced by a new template disk in the run's own zone,
without asking other zones for it.
The kept disk is chosen after the leftover machine takeover,
from the disks
that stand after a gone run's machine and disks are removed,
and no extra disk listing is made for it.
A kept disk that goes away after that choice and before the instance create is reported in one line as gone,
and the run goes on with the stored dev-tools image;
only that refusal for that disk falls back,
and every other refusal still ends the run.
The guest command also gets its own empty global Git configuration file under `/root/.mvm/gitconfig`,
created by setup for each run,
instead of `/dev/null`,
so `git config --global` writes that file and leaves `/dev/null` a character device.
The kept disk's zone is tried first,
for every machine type there that meets the ask,
cheapest first and spot before standard,
then another zone that prepares from the start only when none of them can be made;
one line says why the run left the kept disk behind.
No price limit holds back a kept-zone type that fits the ask:
at the rates of 2026-12-25 a 1003 s preparation on e2-medium spot cost 0.0024 USD,
while the 0.000444 USD per hour difference from c2d-highcpu-2 needs 5.4 hours of command to match it.
On a later run the older zone's template disk is removed once the new one is saved,
so one kept disk remains.
A failed command saves the template disk when the run keeps a template;
a container-kind job that `auto` runs on a virtual machine keeps no new template
when no template stood before it;
a run that failed before its command started,
while fetching or preparing the checkout,
exits 125 and keeps no template,
and removes the unclaimed candidate disk it made;
a create failure,
an interrupted first run or a run interrupted before the
template was saved removes the unclaimed candidate disk it made.
What an interrupted or killed run leaves,
and what the next run does with it,
is in the package's `README.md`,
beside `mvm --backend gcloud remove-template`;
the controls are in `package/mvm/cli/src/backend/gcloud/a-run-commit-ended-early-leaves-no-disk.unit.test.ts`,
which run against the `gcloud` stand-in only.
A second machine attaching the same disk is refused by Compute Engine's
single-writer attachment and reported as a busy template without deleting the disk.
The local lock under `~/.local/share/mvm/run-commit-locks/` keeps two callers on
one host apart before either asks a provider.

A kept template disk expires 24 hours after it was made,
the owner's decision of 2026-12-23
("We make every such image expire in 24h - this is also to ensure the image never gets too stale.")
that stored dev-tools images also follow.
Any `mvm --backend gcloud` command that lists disks ends expired kept disks it sees,
also those of other names,
in the background of its own work;
nobody waits for that removal and a refused removal never fails the command.
A disk attached to a machine,
one without both `mvm=true` and a non-empty `mvm-template` label,
or one whose template name a live local `run-commit` holds the lock for is never touched by the background sweep;
a run holding its own template's lock still replaces its own disk older than a day.
A failed background removal appears once on standard error of the next disk-listing command,
and the next command that lists disks says once how many failed and the last reason.
From another computer a run whose kept disk was deleted just before it attaches
it meets a template whose disk is gone and prepares a new one.
When a region's disk limit is near
(less than one disk's room left under the quota `gcloud compute regions describe` reports),
a run goes on without keeping its new template disk,
removes it with its machine and says so in one line;
when a region's disk limit refuses the new boot disk,
the run removes the oldest unused kept disk in that region and keeps the new one in its place.
`mvm --backend gcloud leftovers` names kept template disks with their zone,
label
and age,
ending each line with `mvm --backend gcloud remove-template <template name>`,
and `mvm --backend gcloud destroy --all --no-enforce-one-round` reports fresh ones as kept templates
and ends expired ones.
`mvm --backend gcloud remove-template <template name>` removes a disk carrying
`mvm=true` and `mvm-template=<template name>` that no machine has attached,
says what it removed,
and exits nonzero when it removed nothing;
it refuses a name that is a machine or a disk without those labels,
and refuses a template disk a machine still attaches.
`mvm --backend gcloud destroy <name>` given a template's name says it is a
template and names that remove-template command.

## The guest command and disk weight

The probe recorded in `doc/what-the-google-cloud-probe-measured.md`,
section `3. Disk weight`,
read `io.weight` in a fresh Compute Engine Ubuntu 24.04.5
guest inside a root-started `systemd-run --scope` under `workload.slice`,
with `--expand-environment=no`.
The Google Cloud port therefore runs the guest script as

```sh
# package/mvm/cli/src/backend/gcloud/run-commit-disk-weight.ts
sudo --non-interactive -- systemd-run --scope --expand-environment=no --slice=workload.slice --property=IOWeight=10 -- sh -c '<script>'
```

with the lowest disk weight `10` that `@monochromatic-dev/container-limit-core`
defines (`package/container-limit/core/src/index.ts:35`,
rule `RXI`).
When a guest lacks `io.weight`,
the helper returns the unwrapped words and writes the one `container-limit-core` absence line to standard error;
the unit test holds both branches.

## The live run

On 2026-12-20T13:30:56Z a live `mvm --backend gcloud run-commit --vcpus 1 --memory 1 -- uname -a`
ran on a pushed commit and wrote to standard output:

```console
# node package/mvm/cli/dist/final/node/cli.mjs --backend gcloud run-commit --vcpus 1 --memory 1 -- uname -a
Linux mvm-wt-… 7.0.0-1021-gcp #23~24.04.1-Ubuntu SMP PREEMPT Wed Dec  2 17:45:10 UTC 2026 x86_64 x86_64 x86_64 GNU/Linux
```

It took `n4-highcpu-2` (2 vCPUs,
4 GiB) in `northamerica-northeast1-a` at 0.01482 USD per hour spot,
waited for the machine to register for IAP SSH,
ran the command and destroyed the machine in 138176 ms.
The listings after it showed no instance and one kept template disk `mvm-wt-…` in `northamerica-northeast1-a`
(20 GiB `hyperdisk-balanced`,
labels `mvm=true` and `mvm-template=wt-…`),
which `mvm --backend gcloud leftovers` named.
The live run also showed the refusals recorded in
`doc/troubleshooting/compute-engine-n4-machines-refuse-a-pd-balanced-boot-disk.md`,
`doc/troubleshooting/compute-engine-arm64-machine-types-need-an-arm64-image.md`
and `doc/troubleshooting/compute-engine-iap-ssh-reports-no-instance-until-registration.md`.
