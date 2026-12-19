# Whether Google Cloud can do what Beam does for us

Status:
unapproved and non-final.
A Pi run wrote this page on 2026-12-19T18:23:01-05:00,
with no owner acceptance cited.
What is done:
this page lists what Beam does for this repository from the code in
`package/mvm/cli`,
reads Google's current Compute Engine documentation for
each item,
and measures this account with read-only `gcloud` commands.
No Google Cloud machine was made,
started or deleted,
no quota or IAM setting was changed,
and no `gcloud` backend was written.
What is checked:
the Beam backend under `package/mvm/cli/src/backend/beam/`,
the package `README.md` and its `doc/` records,
`doc/planning/any-work-of-this-repository-runs-on-beam.md`,
and the account just named,
with `gcloud` 596.0.1 on 2026-12-19.
What is open:
the owner's decision on the options at the end,
a quota request for `CPUS_ALL_REGIONS`,
and every claim this page marks unproven because proving it needs a real
Google Cloud machine.

The owner asked on 2026-12-19,
"And check if gcloud can substitute Beam."

## The answer in short

Google Cloud Compute Engine through `gcloud` can do the work Beam does for
`run-commit`,
`create`,
`exec`,
`push`,
`pull`,
`list`,
`destroy` and `clone`,
with three qualifications that decide the cost.
First,
Spot VMs in this account draw on the standard CPU quota while
`PREEMPTIBLE_CPUS` is 0,
so the binding limit today is the global `CPUS_ALL_REGIONS` quota of 32,
not the regional quota of 200.
Second,
Google charges more per hour than Beam at the sizes this repository
asks for,
and bills the boot disk while the machine stands stopped.
Third,
whether a Google Cloud Ubuntu image carries a cgroup v2 disk weight
is unproven here,
because proving it needs a machine this run was forbidden to make.
Nested virtualization,
which Beam lacks (`/dev/kvm` absent),
is available on Google Cloud on the machine families that allow it,
and this project's organization policy does not forbid it.

## What Beam does for us, from the code

`package/mvm/cli/src/backend/beam/` is the whole surface.
The records that name Beam under `doc/` say the same in prose;
the code is what a substitute must match.

- Create with spot first,
  then the shared tier,
  then performance.
  `beamCreate` in `create.ts` tries `spot`,
  `shared`,
  `performance` in that order (`beamTiersToTry` in `size.ts`).
  A capacity refusal on spot or shared moves to the next tier.
  A refusal of the machine's size on shared moves to performance.
  Any other refusal is reported and asks for no dearer tier.
- Wait out the account processor quota.
  Beam counts an account's running vCPUs across every tier,
  sandbox and serverless app.
  On `concurrency_limit_reached`,
  `create.ts` retries the same request on
  the same tier every second until Beam accepts it or the caller's
  `--quota-wait-seconds` deadline passes (`quota-wait.ts`).
- Ask for arbitrary size,
  with floors.
  A machine is made at the vCPUs and memory asked for,
  with floors of four vCPUs and eight GiB when neither is written
  (`beamAllocation` in `size.ts`,
  floors in `../size-request.ts`).
  `--server-type` is refused because Beam has no named sizes,
  and `--location` is refused because Beam places machines itself.
- Bill by the millisecond at published per-resource rates.
  `config.ts` holds the rates read on 2026-12-15:
  spot at 0.0063 USD per vCPU-hour and 0.00135 USD per GiB-hour,
  shared at 0.011 and 0.0055,
  performance at 0.05 and 0.01.
  A four-vCPU,
  eight-GiB machine is therefore 0.0360 USD per hour on spot,
  0.0880 on shared and 0.2800 on performance,
  excluding tax.
- Pause idle machines with their memory.
  Every create carries `--ttl` (900 seconds by default,
  or `MVM_BEAM_TTL_SECONDS`),
  `--idle-action pause` and `--auto-resume`
  (`beamNewArgs` in `create-failure.ts`).
  A paused machine keeps its files,
  processes and build folder,
  costs no compute,
  and wakes on the next `exec`,
  `push` or `pull`;
  `package/mvm/cli/doc/what-a-paused-beam-machine-keeps-and-costs.md`
  measures the wake and the lease.
- Run commits on fresh machines from a warm template.
  `beamRunCommit` in `run-commit.ts` refuses a dirty worktree and a commit
  the remote does not hold,
  makes an ephemeral machine,
  streams the guest
  command with its own exit code,
  brings back `--pull` files,
  saves the machine's root as the worktree's Beam template,
  and destroys the machine
  on success,
  failure or signal.
  `run-commit-template.ts` lists,
  removes and creates those templates.
  Measurements in `doc/planning/any-work-of-this-repository-runs-on-beam.md`
  put a first run at about 160 to 170 seconds of preparation and a warm run
  at about 40 to 55 seconds of overhead.
- Prepare the pinned toolchain in the guest.
  `toolchain-pins.ts` reads Node,
  pnpm,
  Rust,
  nextest,
  Pants,
  the repository linter,
  the static podman release,
  JDK and the Android SDK from
  `chromapm.lock.json` and the two releases this package pins itself.
  `run-commit-toolchain.ts` downloads,
  digest-checks and links them under
  `/root`,
  installs a C compiler when the work needs one,
  and runs a frozen
  workspace install when the lock changed.
  `run-commit-android-toolchain.ts` does the same for the Android SDK.
  None of this is Beam-specific:
  it is guest script that any Ubuntu machine can run.
- Check out exactly one pushed commit,
  anonymously.
  `commit-checkout.ts` builds a guest script that fetches the commit with a
  shallow anonymous fetch,
  resets tracked files,
  deletes untracked non-ignored files,
  keeps ignored files,
  and holds `flock` on the checkout
  so a second caller is refused.
- Move files through `beam vm exec`,
  with no SSH.
  Every machine is made with `--no-ssh`,
  so `mvm shell` is refused and there
  is no SSH service to reach (`exec.ts`).
  Pushes compress gzip ranges in parallel `beam vm exec` calls and pulls
  read gzip-compressed base64 chunks (`beam-push.ts`,
  `beam-pull.ts`),
  because Beam's message limit sits near sixteen mebibytes
  (`package/mvm/cli/doc/what-makes-moving-files-to-and-from-a-beam-machine-faster.md`).
- Clean up every machine a failed create may have left.
  `create-failure.ts` and `machine-presence.ts` remove the machine of the
  requested name on every refusal,
  unreadable answer,
  `error` state and
  signal,
  except a name-taken refusal whose machine belongs to another
  caller,
  and `destroy-and-list.ts` confirms the machine gone with two
  listing reads before calling a destroy done.
- Clone by fork,
  keeping size.
  `clone.ts` asks Beam to fork the source machine.
- Carry no disk weight.
  `run-commit` sends its guest script with no disk weight because Beam's
  kernel 6.18.64 has no `io.weight` file and no iocost or BFQ scheduler;
  `package/mvm/cli/doc/what-disk-weight-a-beam-machines-work-carries.md`
  records the probe,
  and `package/container-limit/core` omits the weight
  with one stderr line when the file is absent (switch
  `CONTAINER_LIMIT_DISK_WEIGHT`).
- Lack what Beam cannot give.
  No `/dev/kvm` and no virtualization flag,
  so no Android emulator and no
  nested guest;
  no `/dev/dri`,
  so no GPU or desktop session;
  no btrfs in the
  running kernel,
  worked around by building and loading modules
  (`doc/planning/any-work-of-this-repository-runs-on-beam.md`,
  "What cannot run there today").

## What this Google account measures today

Read-only `gcloud` 596.0.1 on 2026-12-19,
project masked to its first two
letters,
`bl`,
as the brief requires.
The full probe output is in the run's scratch `keep/` folder names in the
report,
and no project id,
account name or address appears in this page.

- Signed in with one account,
  a project set,
  the Compute Engine API enabled
  and billing on,
  as the coordinating session measured at 17:40 that day.
- Regional quota `CPUS` is 200 in `us-central1` and in
  `northamerica-northeast1`,
  with usage 0 in both.
- `PREEMPTIBLE_CPUS` reads 0 in both regions.
- `IN_USE_ADDRESSES` is 8 per region.
- The global quota `CPUS_ALL_REGIONS` is 32,
  usage 0.
  This is the binding quota:
  eight four-vCPU machines across all regions,
  whatever the regional
  quotas say.
- `DISKS_TOTAL_GB` is 4096 and `SSD_TOTAL_GB` is 500 per region,
  usage 0.
- `e2-medium`,
  `e2-standard-4`,
  `n2-standard-4`,
  `c3-standard-4` and `c4-standard-4` are all listed in `us-central1-a` with the vCPU and memory
  Google publishes for them.
- The Ubuntu 24.04 amd64 image family is present and `READY`
  (`ubuntu-2404-noble-amd64-v20261217` was the latest listed on the day).
- Zones `us-central1-a` and `northamerica-northeast1-a`,
  `-b` and `-c`
  report `UP`.
- The organization policy constraint
  `constraints/compute.disableNestedVirtualization` answers with an empty
  `booleanPolicy` under `--effective`,
  which Google's documentation reads as nested virtualization allowed
  (next section).
- `gcloud compute instances create --dry-run` is not offered by
  `gcloud` 596.0.1 (`unrecognized arguments: --dry-run`),
  so no create was validated against the account;
  the flags below come from `gcloud compute instances create --help`
  on this machine.

## Spot first, with fallback to a tier that cannot be interrupted

Beam's shape is spot,
then a non-interruptible tier.
Compute Engine's shape is the provisioning model:
`--provisioning-model=SPOT` for Spot VMs,
the default standard model for
the rest,
set per instance in `gcloud compute instances create --help`
on this machine (`--provisioning-model`,
`--instance-termination-action`,
`--maintenance-policy`).

Google's Spot documentation says a Spot VM is surplus capacity that
Compute Engine may stop or delete at any time to reclaim it,
with a preemption notice as an ACPI G2 signal and up to thirty seconds to
shut down:
<https://cloud.google.com/compute/docs/instances/spot#:~:text=Compute%20Engine%20sends%20a%20preemption%20notice%20to%20the%20VM%20in%20the%20form%20of%20an%20ACPI%20G2%20soft%20off%20signal>.

The same page answers the quota question this account raises.
In a region where no preemptible quota has been granted,
Spot VMs start against the standard quota;
once preemptible quota is granted for a region,
Spot VMs in that region count against it instead:
<https://cloud.google.com/compute/docs/instances/spot#:~:text=In%20regions%20where%20you%20do%20not%20have%20preemptible%20quota%2C%20you%20can%20use%20standard%20quota%20to%20start%20Spot%20VMs>.

So with `PREEMPTIBLE_CPUS` at 0 here,
a Spot create today spends the
standard regional `CPUS` quota and the global `CPUS_ALL_REGIONS` quota.
It does not need a preemptible quota request first,
and it gets no separate headroom from one.
Requesting preemptible quota later would move Spot usage off the standard
quota in that region,
which is a quota-accounting choice,
not a prerequisite.

Fallback is the caller's to write.
Beam's backend tries the next tier on a capacity refusal;
a `gcloud` backend would try Spot in a zone,
then standard in that zone,
then the next zone or region,
because a refused Spot create for lack of
capacity and a refused create for lack of quota are different answers and
only the first should fall back.
That distinction is the `gcloud` backend's first real design point,
and `create-failure.ts` is the shape to copy.

Preemption also differs from Beam's in one way that matters to
`run-commit`:
Beam may preempt a spot machine with thirty seconds' notice as well,
but a Beam machine that is paused is not running and cannot be preempted.
A Google Spot VM that is stopped is `TERMINATED` and not billed for
compute,
and Google says a Spot VM preempted in its first minute is not
charged for at all,
but a running Spot VM can be taken mid-command.
`run-commit` would lose its work on that machine and must report it,
where today a paused Beam machine simply waits.

## Sizes: named types and custom types, against arbitrary sizes

Beam asks for any vCPU and memory pair.
Compute Engine offers predefined machine types,
and custom types for the
families that allow them.
`gcloud compute machine-types list` on this account gave,
for `us-central1-a`,
`e2-standard-4` at four vCPUs and sixteen GiB,
`n2-standard-4` at four and sixteen,
and `c3-standard-4` at four and
sixteen,
among others.

For the repository's usual four vCPUs and eight GiB,
the predefined `e2-standard-4` gives double the memory asked for.
A custom E2 type asks for exactly four vCPUs and eight GiB
on the families that allow custom types,
at E2's per-resource rates below.
Custom types carry a price premium on some families and are not available
on every family,
so the size mapping belongs in the backend's `sizes`
answer,
exactly where Beam writes its tier rows today.

A `gcloud` backend's `sizes` command would list,
per region and zone,
the predefined type that fits the floors,
the custom type that matches
them where the family allows one,
the provisioning model each would be
created with,
and the hour price at read rates.
That is more text than Beam's three tier rows,
because Google has families and zones where Beam has tiers.

## Price per hour against Beam, and per-second billing

Compute Engine bills vCPU and memory in seconds after the first minute:
Google's pricing page says every vCPU,
GPU and GB of memory is billed for
at least one minute,
and by one-second increments after that
<https://cloud.google.com/compute/pricing#:~:text=All%20vCPU%2C%20GPU%2C%20and%20GB%20of%20memory%20resources%20are%20billed%20for%20a%20minimum%20of%201%20minute>.

That matches Beam's millisecond billing closely enough for ephemeral
machines:
a run-commit machine that stands ten minutes pays for ten minutes either
way,
and the one-minute floor only matters for a machine destroyed inside
a minute.

Prices,
USD per hour excluding tax,
Linux,
read 2026-12-19 from Google's
pricing pages
<https://cloud.google.com/compute/pricing>:

- `e2-standard-4` (four vCPUs,
  sixteen GiB) on demand in `us-central1`:
  0.13402284.
- The same type on demand in `northamerica-northeast1`:
  0.1475.
- E2 custom resources in `us-central1`,
  from which a four-vCPU,
  eight-GiB custom type's on-demand price is computed:
  vCPU 0.02290217 per hour,
  memory 0.003069707 per GiB-hour,
  giving 0.1162 per hour for the pair.
- Spot prices are dynamic and published separately
  <https://cloud.google.com/compute/vm-instance-pricing>:
  the spot figure read for `e2-standard-4` on 2026-12-19 was about
  0.0804 in `us-central1` and about 0.0523 in `northamerica-northeast1`,
  and a backend must read the current spot price rather than write these
  numbers down as rates.

Against Beam for a four-vCPU machine:

- Beam spot,
  eight GiB:
  0.0360 per hour.
  Google Spot,
  sixteen GiB predefined:
  about 0.0804 in `us-central1`,
  about 0.0523 in `northamerica-northeast1`.
- Beam shared,
  eight GiB:
  0.0880 per hour.
  Google on demand,
  sixteen GiB predefined:
  0.1340 in `us-central1`,
  0.1475 in `northamerica-northeast1`;
  on demand custom at eight GiB:
  0.1162 in `us-central1`.
- Beam performance,
  eight GiB:
  0.2800 per hour,
  dearer than Google on
  demand at every size above.

So Google is not cheaper than Beam for the work as sized today:
its cheapest comparable hour is roughly one and a half to two times Beam's
spot hour,
and its non-interruptible hour is above Beam's shared hour and
below Beam's performance hour.
Two further charges have no Beam counterpart today.
The boot disk is billed by size and type while the instance exists,
stopped or running,
under Persistent Disk pricing on the same pricing
page,
where Beam's price page read on 2026-12-16 says storage is not yet
billed.
And a machine with an external address pays for that address;
the IAP route below avoids it.

## Nested virtualization, which Beam cannot give

Beam's machines have no `/dev/kvm`.
Compute Engine exposes Intel VT-x to a guest when nested virtualization is
enabled on it:
Google's overview says Compute Engine adds the VT-x instructions so a
hypervisor inside the VM can run further VMs
<https://cloud.google.com/compute/docs/instances/nested-virtualization/overview#:~:text=To%20support%20nested%20virtualization%2C%20Compute%20Engine%20adds%20Intel%20Virtualization%20Technology%20(VT-x)%20instructions%20to%20a%20VM>.

The limits are stated on the same page:
Linux KVM only as the L1 hypervisor,
and E2 VMs,
AMD and Arm VMs,
and H4D VMs cannot be L1 hosts
<https://cloud.google.com/compute/docs/instances/nested-virtualization/overview#:~:text=The%20following%20VMs%20are%20not%20available%3A>.

Enabling it is one creation flag,
`--enable-nested-virtualization`,
with a minimum CPU platform of Intel Haswell or later,
per Google's enabling page
<https://cloud.google.com/compute/docs/instances/nested-virtualization/enabling#:~:text=gcloud%20compute%20instances%20create%20VM_NAME%20%5C%0A%20%20--enable-nested-virtualization>.

This account's organization policy permits it today:
`gcloud resource-manager org-policies describe
constraints/compute.disableNestedVirtualization --effective` answered with
an empty `booleanPolicy`,
and Google's constraint page reads a missing
`booleanPolicy` as nested virtualization allowed
<https://cloud.google.com/compute/docs/instances/nested-virtualization/managing-constraint#:~:text=If%20the%20output%20of%20the%20Google%20Cloud%20CLI%20does%20not%20display%20a%20value%20for%20booleanPolicy%2C%20then%20nested%20virtualization%20is%20allowed>.

What it buys this repository:
an Android emulator on a rented machine (`/dev/kvm` present,
`vmx` in `/proc/cpuinfo`),
and an L2 guest with its own kernel for the ZFS cases that
today need a local libvirt guest.
What it costs:
the E2 family is excluded as an L1 host,
so nested work
runs on N2,
C3 or another allowed Intel family at those families' prices
(`n2-standard-4` on demand in `us-central1` was 0.194236 per hour on the
pricing page above),
and Google warns nested workloads can lose ten
percent or more of performance on CPU-bound and I/O-bound work,
on the overview page linked above.
Whether Spot provisioning combines with `--enable-nested-virtualization`
on an allowed family is a create-time question this run did not test,
because creating a machine was forbidden;
a backend must probe it before promising nested work on Spot.

## Disk weight on the image: possible in principle, unproven here

Beam's kernel cannot give a run a disk weight.
The question for Google is whether the Ubuntu image's kernel exposes
`io.weight`,
because that is a property of the guest kernel and systemd,
not of the hypervisor.
The Linux kernel documentation says `io.weight` is the cgroup v2 file
provided by the iocost controller (`CONFIG_BLK_CGROUP_IOCOST`),
and by BFQ
for a device using it:
<https://docs.kernel.org/admin-guide/cgroup-v2.html#:~:text=io.weight%0AA%20read-write%20flat-keyed%20file%20which%20exists%20on%20non-root%20cgroups>.

Google's Ubuntu 24.04 image uses the `linux-image-gcp` kernel,
reflecting Ubuntu's rolling HWE kernel,
per Google's operating system details
<https://cloud.google.com/compute/docs/images/os-details#:~:text=Uses%20the%20linux-image-gcp%20kernel%2C%20rather%20than%20the%20generic%20Ubuntu%20kernel>.

This page found no Google statement of that kernel's
`CONFIG_BLK_CGROUP_IOCOST` setting,
and no run here booted a machine to
read `/proc/config.gz` or a cgroup directory.
So the honest claim is narrow:
on a Google machine a backend can probe for `io.weight` exactly as
`package/mvm/cli/doc/what-disk-weight-a-beam-machines-work-carries.md`
probed Beam,
and give the guest command the lowest systemd weight
(`IOWeight=1` or `10` as the repository's scopes use) only when the probe
reads the value back from the command's own cgroup.
Until that probe runs on a real machine,
disk weight on Google is
unproven,
not available.
The fallback is today's behaviour:
`package/container-limit/core` already detects the missing file and omits
the weight with one stderr line.
A `gcloud` backend must not claim a weight it cannot read back;
rule `EC4` forbids a feature that cannot do what it is for.

## Images, templates and startup time

Beam's warm shape is a template:
a saved VM root that a fresh machine boots from in seconds,
replaced at the
end of each `run-commit`.
Compute Engine's equivalents are custom images and snapshots of a boot
disk.
Google's data-protection page says an image is made from a copy of a disk,
especially a boot disk,
to create other instances,
is optimized for
creating many instances quickly,
and that disk creation from an image is
faster than from a snapshot because Compute Engine caches the image in the
destination zones:
<https://cloud.google.com/compute/docs/disks/data-protection#:~:text=Use%20images%20instead%20of%20snapshots%20to%20create%20disks%20quickly%20and%20frequently%20in%20several%20regions>.

And custom images can be created from the boot disks of existing
instances,
then used to create instances preconfigured with the needed
software,
per Google's image page
<https://cloud.google.com/compute/docs/images#:~:text=Create%20custom%20images%20from%20the%20boot%20disks%20of%20your%20existing%20Compute%20Engine%20instances>.

So a `gcloud` `run-commit` template is a named custom image per worktree,
made from the run machine's boot disk at the end of the run and used as the
next run's boot image,
with the old image deleted after the new one exists.
That replaces Beam's template create,
remove and boot-from-template with
image create,
image delete and `--image`.
Two differences cost money or time.
The image itself is stored and billed while kept,
where Beam's template
storage is not billed today.
And a boot disk made from an image in a zone still has to be created and
booted before any command runs;
Google publishes no boot-time figure this page can cite,
and this run
created no machine to measure one,
so startup time on Google is unmeasured
here against Beam's measured few seconds from template and roughly
44 seconds for a first checkout on a fresh machine.

An alternative template shape keeps one persistent disk per worktree and
attaches it to each ephemeral machine,
detaching it at destroy.
That avoids image storage charges and copies,
but a zonal disk attaches in
one zone only,
so the worktree's runs are pinned to that zone,
and a disk
left attached to a machine a run failed to destroy is a machine that
cannot start its next run.
Beam's template has neither problem.
The image shape is the closer substitute.

## Access without an external address

Beam needs no SSH at all:
files and commands move through `beam vm exec`,
and `mvm shell` is refused.
A `gcloud` backend has two routes,
and both need care.

The route that keeps `--no-address` is Identity-Aware Proxy TCP forwarding.
Google's overview says IAP lets a user connect to a VM instance without a
public IP address,
checks authentication and authorization first,
and uses the internal IP instead:
<https://cloud.google.com/iap/docs/tcp-forwarding-overview#:~:text=Using%20IAP%20TCP%20forwarding%20does%20not%20require%20you%20to%20allocate%20a%20public%20IP%20address%20for%20the%20resource>.

`gcloud compute ssh --tunnel-through-iap` on this machine wraps SSH in
that tunnel,
and `--no-address` at create gives the instance no external
address to spend from the `IN_USE_ADDRESSES` quota of eight per region.
IAP requires the caller to hold the tunnel-user role on the instance,
which is an IAM grant a backend's setup must name,
and this run changed no
IAM to test it.

The other route is the one the Hetzner and OVH backends already take:
`gcloud compute ssh` and `gcloud compute scp` against an instance with an
external address,
keys generated per machine by the backend.
That spends one in-use address per machine against a quota of eight per
region,
plus the address charge,
and exposes SSH to the internet behind
key authentication.
It reuses the existing SSH code paths in
`package/mvm/cli/src/backend/ovh/ssh.ts` with least new machinery.

Either way,
`exec` is no longer free of a shell protocol:
Beam's exec returns the guest command's exit code and both streams from
one JSON answer,
while SSH exec must carry the exit code itself,
as the OVH backend's `ssh.ts` already does.
`run-commit`'s streaming exec,
which today inherits both guest streams to
the caller's terminal,
maps to an interactive SSH session with those
streams attached,
and its one-hour bound and signal handling transfer.
The `shell` command,
refused on Beam,
would work on Google by either route.

## Quotas, and raising the one that binds

Today this account holds,
read by `gcloud compute regions describe` and
`gcloud compute project-info describe` on 2026-12-19:

- `CPUS` 200 per region in `us-central1` and `northamerica-northeast1`.
- `PREEMPTIBLE_CPUS` 0 in both regions,
  which per the Spot section means
  Spot draws on standard quota here.
- `IN_USE_ADDRESSES` 8 per region,
  binding only if machines take external
  addresses.
- `CPUS_ALL_REGIONS` 32 globally,
  the binding CPU limit across regions.
- `DISKS_TOTAL_GB` 4096 and `SSD_TOTAL_GB` 500 per region.

Google's quotas page gives the commands used here to read regional and
project quotas
<https://cloud.google.com/compute/docs/quotas-limits#:~:text=gcloud%20compute%20regions%20describe%20REGION>.

Raising `CPUS_ALL_REGIONS` is a quota adjustment request,
not a setting.
The current route is a quota preference through the Cloud Quotas API or
`gcloud beta quotas preferences create`,
with service `compute.googleapis.com` and quota id `CPUS-ALL-REGIONS-per-project`,
which this account's `gcloud quotas info list` confirms by that exact id.
Google's Cloud Quotas overview says quota adjustment requests are subject
to Google approval,
and that the granted value on the preference is the
value to verify afterwards:
<https://docs.cloud.google.com/docs/quotas/api-overview#:~:text=Quota%20adjustment%20requests%20are%20subject%20to%20Google%20Cloud%20approval>.

The request needs the quota-admin permissions on the project and a
justification;
small increases are often granted quickly and larger ones
go to review,
so it is request-first work,
not a backend feature.
A backend must treat the quota refusal it gets back (a `ZONE_RESOURCE_POOL_EXHAUSTED`
or quota-exceeded error naming the global CPU quota) as a wait-or-fail
answer in the shape of Beam's `quota-wait.ts`,
never as a capacity signal to fall back from,
because falling back to
another region spends the same global quota.

Whether to also request `PREEMPTIBLE_CPUS` depends on what the standard
quota is for.
While `CPUS_ALL_REGIONS` is 32,
preemptible quota would only decide which
bucket Spot draws from,
not how many vCPUs exist.
Request the global raise first.

## What a `gcloud` backend would need, without writing it

Sized by the existing backends in this package,
counted 2026-12-19:
the Beam backend is about ten thousand lines of production TypeScript
including the `run-commit` guest-script builders it shares with no other
backend,
the OVH backend about thirteen and a half thousand,
and the Hetzner backend about five and a half thousand,
tests excluded (`wc -l` over each `src/backend/<kind>/*.ts`,
test and fixture files
removed).
A `gcloud` backend that reaches parity with Beam lands in the OVH range,
because SSH exec,
key handling and wait-out-deletion logic are most of it.

What it needs,
piece by piece,
reusing what exists:

- Command runner and masking,
  after `beam/runner.ts`:
  `gcloud` with JSON output (`--format=json`),
  a deadline per call,
  and masking of project id,
  account,
  addresses and instance self-links
  in every line it prints,
  as Beam masks provider identifiers today.
  The command is named by an environment variable in JSON-array form,
  after `MVM_BEAM_COMMAND`,
  so tests point it at a stand-in.
- Config:
  region and zone order (the two measured regions first),
  image family (`ubuntu-2404-lts-amd64` in `ubuntu-os-cloud`),
  disk type and size,
  provisioning models in fallback order,
  and the published rates it prints,
  with the day they were read,
  after `BEAM_TIER_RATES_USD` in `beam/config.ts`.
- Create with fallback:
  Spot in a zone,
  standard in that zone,
  then the next zone and region,
  reading `gcloud`'s refusal to tell capacity,
  quota and size apart,
  after `beam/create.ts` and
  `beam/create-failure.ts`.
  Every failed create removes the instance and boot disk it may have made,
  except a name-taken refusal,
  and a destroy confirms absence by listing,
  after `beam/machine-presence.ts` and `beam/destroy-and-list.ts`.
- Sizes:
  the mapping from vCPU and memory floors to predefined and custom
  types per family and zone,
  refusing `--server-type` the way Beam refuses
  it or accepting a Google type name as the override word,
  after `beam/size.ts` and the OVH flavour code.
- Exec,
  push and pull over SSH through IAP or an external address,
  reusing `backend/ovh/ssh.ts` shapes:
  captured stdout,
  stderr and exit code for `exec`;
  streaming attached streams for `run-commit`;
  `scp`-based transfer replacing Beam's gzip-range push and chunked pull,
  with the same correctness bar (bytes in,
  bytes out,
  digest checked in
  tests).
- List,
  destroy,
  destroy-all and leftovers from `instances list` filtered
  by the `mvm-` name prefix and labels,
  after `beam/destroy-and-list.ts`.
- Clone:
  snapshot the source boot disk,
  create the destination instance
  from the snapshot or a made image,
  after `beam/clone.ts`.
- Run-commit:
  reuse `commit-source.ts`,
  `commit-checkout.ts`,
  `toolchain-pins.ts`,
  `run-commit-toolchain.ts` and `run-commit-work-needs.ts` unchanged,
  since they build guest script and
  read pins.
  Replace Beam's template operations with custom-image make,
  use and delete,
  replace the local lock's machine naming with the zonal disk or
  image naming,
  keep the guest `flock`,
  and keep the one-teardown rule
  on success,
  failure and signal.
- Quota wait:
  on a global-CPU quota refusal,
  wait and retry the same
  request to the caller's deadline,
  after `beam/quota-wait.ts`,
  printing the one waiting line and the one accepted line.
- Nested virtualization where the work needs it:
  a create option that
  sets `--enable-nested-virtualization` and a minimum CPU platform on an
  allowed Intel family,
  refused with Google's words on E2,
  after the family rules above.
  The Android and own-kernel guest cases then run through the same
  `run-commit` guest script with `/dev/kvm` present.
- Disk weight by probe:
  before sending a weight,
  the guest script checks
  for `io.weight` in its cgroup and writes the weight only when the file
  exists,
  reading it back to prove it,
  after the probe recorded in
  `package/mvm/cli/doc/what-disk-weight-a-beam-machines-work-carries.md`.
- Registry and command wiring:
  one `BackendKind` member,
  one registry entry after `backend/registry.ts`,
  and the refusal words updated where
  they list the backends by name (`README.md`'s no-backend error).
- Tests and stand-in:
  a fake `gcloud` executable in the shape of
  `beam/fixture.beam-cli-stand-in.ts` covering create fallback,
  quota refusal,
  name-taken,
  unreadable answer,
  destroy confirmation,
  exec/push/pull round trips and image-template replacement,
  plus the built-artifact verification the other backends keep.

What it does not need:
no Beam template code,
no Beam exec JSON parsing,
and no new toolchain
preparation,
because the guest script is provider-neutral already.

## What Google cannot give this repository

- A pause that keeps memory and processes and costs no compute,
  in the pages read here.
  Compute Engine stops and starts instances,
  and a stopped instance's disk
  persists while its memory does not.
  The standing-machine uses of Beam's pause (a prepared machine waiting
  for its next command) become stop-and-start with a cold guest,
  or stay running and billed.
  `run-commit` does not need pause,
  because its template already replaces
  it;
  an interactive standing machine feels the difference.
- Beam's spot price.
  At the sizes above Google's hour costs more,
  and its disk and address
  charges are extra.
- A guarantee that Spot exists.
  Spot is surplus capacity;
  a region and zone can have none when asked,
  which is why the fallback order exists and why the standard tier behind
  it is the price of the owner's spot-first rule.
- Measured startup time,
  disk weight,
  nested-on-Spot,
  and IAP tunnel grants,
  until a real machine is made under a brief that allows it.
  Each is named above as unproven rather than asserted.

## Options

### Option A: keep Beam only

Pros:
no new backend,
no quota request,
the measured prices and startup times
stand,
and every record in `package/mvm/cli/doc/` stays true as written.
Cons:
Beam's concurrent-vCPU account limit and its kernel's missing `io.weight`
and `/dev/kvm` stay,
the Android emulator and own-kernel guest cases stay local,
and one provider's refusal is still a halt for offloaded work.

### Option B: add a `gcloud` backend beside Beam

Pros:
`run-commit` and the rented-machine lifecycle gain a second provider with
nested virtualization available,
a disk-weight probe worth running,
IAP access with no external address,
and a global quota that can be raised by
request instead of a fixed plan ceiling.
Beam stays the default while the backend proves itself.
Cons:
the most new code of the three outside replacing,
two providers' prices,
quotas and failure words to keep current,
and Google's hour costs more than Beam's at today's sizes.

### Option C: replace Beam entirely with Google Cloud

Pros:
one rented-machine provider to operate,
with named machine types,
per-second billing,
custom images as templates,
and nested virtualization.
Cons:
every machine costs more per hour than Beam's spot today and the boot disk
bills while stopped,
the global quota must be raised before the work fits,
startup time and disk weight are unproven until a real machine runs,
and the fallback from a provider-wide refusal has nowhere to go.

Ranking:
B > A > C,
because B adds the capacity,
nested virtualization and the
disk-weight question's answer while keeping Beam's measured path as the
default,
whereas A keeps that path and forgoes those gains;
A > C,
because A loses nothing that works today,
whereas C trades Beam's
measured prices,
templates and startup for a backend that has not yet made
one real machine.

## One line for each issue

- Google Cloud in place of Beam:
  Compute Engine through `gcloud` can substitute for Beam's `run-commit`,
  create,
  exec,
  file transfer and cleanup after `CPUS_ALL_REGIONS` is
  raised by request (Spot draws standard quota while `PREEMPTIBLE_CPUS`
  is 0),
  at a higher hourly price than Beam spot with disk billed while
  stopped,
  nested virtualization available on non-E2 Intel families,
  and disk weight still to be probed on a real machine.
