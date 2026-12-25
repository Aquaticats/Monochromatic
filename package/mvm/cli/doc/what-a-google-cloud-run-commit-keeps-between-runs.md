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
`package/mvm/cli/src/backend/local-beam-gcloud/run-commit-container-offers.unit.test.ts`,
the probe record `doc/what-the-google-cloud-probe-measured.md`,
the live billed run of 2026-12-20 recorded in section `The live run`,
and the package's build,
`lint.types` and `lint`.
What is open:
the live `run-commit` took the default amd64 image,
no live run has checked an arm64 image or a named `provision.expensive` size,
and no full live `run-commit` has yet used Beam's container sandbox through the
virtual provider.

## The template

The owner answered "A kept disk (Recommended)"
(`doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`,
section "The design's questions,
answered at about 18:40").
One Compute Engine boot disk per worktree template carries the prepared root.
Its name is `mvm-` followed by the worktree template name,
and it carries labels `mvm=true` and `mvm-template=<template name>`.

The first run creates the disk from `ubuntu-2404-lts-amd64` in `ubuntu-os-cloud`
and attaches it as the instance's boot disk.
A later run attaches the same disk with `auto-delete=no`,
so deleting the ephemeral instance leaves the kept disk.
The template holds only what setup made,
not what the typed command wrote:
after setup succeeds and before the command starts,
the run snapshots the boot
disk (`gcloud compute snapshots create`),
and when the command ends without an interruption or a lost connection the run
deleting the old disk and creates the template disk from that snapshot
(`gcloud compute disks create --source-snapshot=`),
then deletes the snapshot.
A run whose setup phase fails,
or whose connection is lost during setup or the
command,
publishes no template disk.
A template the listing names while its disk is gone is reported in one line
and replaced by a new template disk in the run's own zone,
without asking other zones for it.
What the typed command builds is therefore no longer part of the template:
the measurements recorded here are the live run's 138176 ms for `uname -a`
and the provider's prices,
not a comparison of a second run with and without command build output;
`doc/what-a-baked-dev-tools-template-on-beam-is.md` measures that a template
saves the time the tools take to install,
not a command's build time.
If build output is what makes a later run quick,
keeping it needs its own
cache outside the template (for example a separate persistent disk or a path
restored by setup before the command starts),
which no round here measured yet.
The guest command also gets its own empty global Git configuration file under
`/root/.mvm/gitconfig`,
created by setup for each run,
instead of `/dev/null`,
so `git config --global` writes that file and leaves
`/dev/null` a character device.
The kept disk's zone is tried first;
a capacity refusal tries the standard provisioning model in that zone,
then another zone that prepares from the start.
On a later run the older zone's template disk is removed once the new one is saved,
so one kept disk remains.
A failed command saves the template disk;
a run that failed before its command started,
while fetching or preparing the
checkout,
exits 125 and keeps no template,
and removes the unclaimed candidate disk it made;
a create failure,
an interrupted first run or a run interrupted before the
template was saved removes the unclaimed candidate disk it made.
What an interrupted or killed run leaves,
and what the next run does with it,
is in the package's `README.md`,
beside `mvm --backend gcloud remove-template`;
the controls are in
`package/mvm/cli/src/backend/gcloud/a-run-commit-ended-early-leaves-no-disk.unit.test.ts`,
which run against the `gcloud` stand-in only.
A second machine attaching the same disk is refused by Compute Engine's
single-writer attachment and reported as a busy template without deleting the disk.
The local lock under `~/.local/share/mvm/run-commit-locks/` keeps two callers on
one host apart before either asks a provider.

`mvm --backend gcloud leftovers` names kept template disks with their zone and label,
ending each line with `mvm --backend gcloud remove-template <template name>`,
and `mvm --backend gcloud destroy --all` reports them as kept templates rather than deleting a warm cache.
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
sudo --non-interactive -- systemd-run --scope --expand-environment=no \
  --slice=workload.slice --property=IOWeight=10 -- sh -c <script>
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
