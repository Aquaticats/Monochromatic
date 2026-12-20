# Google Cloud in place of Beam: what Compute Engine can and cannot do

Status:
unapproved and non-final.
A Pi run wrote this page on 2026-12-19,
after the owner wrote that day:
"And check if gcloud can substitute Beam."
What is done:
this page lists what the Beam backend does from its code and records,
compares each part with Compute Engine through `gcloud` 596.0.1,
records the project's read-only quota,
size,
image,
network and IAM readings,
and sizes the code a `gcloud` backend in `mvm` would need.
What is checked:
read-only `gcloud` commands on 2026-12-19,
Google Cloud documentation read that day with links to the quoted passages,
the Ubuntu Noble `linux-headers-7.0.0-1021-gcp` package configuration,
and the repository's Beam code and records.
What is open:
no Compute Engine VM was created,
so startup time,
the guest's `/dev/kvm`,
the exact Ubuntu image's cgroup `io.weight` file,
its btrfs,
header and BTF files,
IAP throughput,
and real prices on an invoice are unmeasured.
No code was written by this run,
and no issue was opened,
closed or changed.

The owner answered after the first two runs of this brief:
"Full backend,
Beam overflows to gcloud.",
and then:
"mvm should have a virtual provider that's local -> Beam -> gcloud."
The record is
[the owner answers](../decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md),
section "Google Cloud joins mvm behind the local machine and Beam".
At about 18:40 the owner also answered the design's questions:
IAP and Cloud NAT for network,
the user's `gcloud` login for identity with no Google credential on machines,
global regions with automatic fallback,
and a kept template disk,
with a run trying its disk's zone first and preparing from the start in another zone when one refuses,
while whether to keep a snapshot as well is open.
The design that followed is [the design page][design].

## The short answer

Yes,
Compute Engine through `gcloud` can do most of what Beam does for this repository,
but it is not a drop-in substitute without a new `mvm` backend and some new project setup.
Compute Engine offers spot VMs,
predefined and custom machine sizes,
per-second billing after a one-minute minimum,
public Ubuntu images,
custom images and machine images,
SSH through IAP to VMs with no external address,
nested virtualization on supported machine series,
and an Ubuntu GCP kernel built with the cgroup I/O cost controller Beam's kernel lacks.
It has no automatic idle pause and auto-resume like Beam's `--ttl` and `--idle-action pause`,
and its stop and suspend operations have their own limits.

Against Beam's published spot price of 0.0360 USD per hour for 4 vCPU and 8 GiB:
the least expensive available fitting spot machine in `northamerica-northeast1` is
`n4-highcpu-4` at 0.02964 USD per hour,
0.00636 USD or about 18% less,
and `n4-standard-4` there gives 16 GiB for 0.03512 USD,
also below Beam's 8 GiB spot price and about 25% below Beam's 0.0468 USD for 4 vCPU and 16 GiB.
In `us-central1` the least expensive available fitting 4-vCPU spot machine for 8 GiB is
`c3d-highcpu-4` at 0.037768 USD per hour,
0.001768 USD or about 5% more,
then `n4a-highcpu-4` at 0.040072 USD,
about 11% more;
`c3d-standard-4` gives 16 GiB at 0.045776 USD,
0.001024 USD or about 2% below Beam's 4 vCPU and 16 GiB spot price.
The Spot pricing page lists lower `c3d` prices for `northamerica-northeast1`,
but `gcloud compute machine-types list` found no `c3d` type in that region's zones.
Many other fitting 4-vCPU shapes cost more than Beam's spot rate,
while several cost less than Beam's shared rates of 0.0880 USD for 4 vCPU and 8 GiB
and 0.1320 USD for 4 vCPU and 16 GiB.

The project's global `CPUS_ALL_REGIONS` quota is 32 vCPU,
about Beam's 30-vCPU Developer plan,
not the 200 vCPU regional ceiling.
Family quotas of 24 vCPU cap C3D,
C4 and C4A at six four-vCPU machines per region where they are offered.
A `gcloud` backend would need roughly the code of the existing cloud backends:
Hetzner has 21 production files and 5,604 lines,
Beam has 36 production files and 10,240 lines,
and OVHcloud has 43 production files and 13,514 lines.
A full `gcloud` backend should be expected to sit near Beam's or OVHcloud's size,
not Hetzner's,
because it must also carry quota handling,
IAP and network setup,
image or snapshot templates,
pricing,
and `run-commit`.

## What Beam does for this repository

The Beam backend lives under `package/mvm/cli/src/backend/beam/`.
It drives the `beam` command rather than Beam's HTTP API,
so the account credential stays in Beam's own configuration and `mvm` never reads it.
`mvm --backend beam` implements create,
list,
destroy,
destroy-all,
leftovers,
exec,
push,
pull,
shell,
run,
clone,
sizes,
update and `run-commit`.
Interactive `shell` is refused because every machine is made with `--no-ssh`;
files move through `beam vm exec` with gzip ranges for push and base64 chunks for pull.
`clone` uses `beam vm fork`,
and `update` only confirms the listing because Beam manages images server-side.

### Sizes, tiers, prices and lifecycle

Beam has no fixed server types.
A create asks for the caller's vCPU and memory floors,
defaulting each to 4 vCPU or 8 GiB when written alone or omitted,
and refuses `--server-type` and `--location`
because Beam has no catalogue names and places machines itself.
The wrapper gate asks Beam for four vCPUs and sixteen gibibytes
(`package/git-policy/cli/bin/native-rented-gate-machine-size.ts`),
while a plain `run-commit` uses the default floors.
It tries the spot tier first,
then shared,
then performance.
A capacity refusal on spot or shared moves to the next tier;
a shared-tier refusal saying the tier supports at most some vCPU and memory moves to performance;
any other refusal asks for no dearer tier.
The shared ceiling is learned from Beam's refusal,
not written into `mvm`.
Beam's published rates were read on 2026-12-15 and are written in `package/mvm/cli/src/backend/beam/config.ts`:
spot is 0.0063 USD per vCPU-hour plus 0.00135 USD per GiB-hour,
shared is 0.011 plus 0.0055,
and performance is 0.05 plus 0.01,
excluding tax.
For 4 vCPU and 8 GiB that gives 0.0360 USD per hour on spot,
0.0880 USD per hour on shared,
and 0.2800 USD per hour on performance;
for 4 vCPU and 16 GiB it gives 0.0468 USD,
0.1320 USD and 0.3600 USD.
A create line prints the tier and the published-rate hour with the day the rates were read.
Beam's account processor limit counts the account's running vCPUs across every tier,
sandbox and serverless app,
and was 30 on the Developer plan;
paused and stopped machines do not count,
and an `error`-state machine is not running.
A quota refusal waits and retries the same tier every second until the caller's
`--quota-wait-seconds` deadline or a signal.
Every machine is made with `--ttl` (900 seconds by default),
`--idle-action pause` and `--auto-resume`;
a paused machine keeps its disk,
memory and process but pays no compute while paused,
and wakes on the next exec,
push or pull.

### Templates and `run-commit`

`run-commit` refuses a worktree with uncommitted or untracked changes,
asks the configured remote whether it holds `HEAD`,
refuses an unpushed commit with the push command,
and strips credentials from the remote URL before the guest fetches it anonymously.
It then creates a fresh ephemeral machine under the worktree's template name.
The template is Beam's immutable saved VM root;
it carries the pinned toolchain,
the checkout and the ignored build folders,
while no machine stays alive between runs.
A run lists templates,
boots from the worktree's template when present,
creates a fresh machine,
updates the template from that machine's root before destroying it,
and destroys the machine on success,
failure or a signal.
A template update failure is logged and leaves the command's status and output alone.

The guest script holds `flock` on the checkout and the host holds a lock per template,
so two callers do not write one checkout at once.
It resets tracked files to the pushed commit and deletes untracked non-ignored files,
keeping ignored files such as dependencies and build folders.
The preparation reads `chromapm.lock.json` and installs the locked Node,
pnpm,
Pants,
`monochromatic-lint`,
Rust and its named components,
`cargo-nextest`,
JDK and Android SDK packages,
plus the pinned static podman 6.2.1 and rustup-init 1.29.3 downloads with SHA-256 checks.
It installs `gcc`,
`libc6-dev` and `make` through apt when the command or a named Rust package needs a C compiler,
runs `pnpm install --frozen-lockfile` when the workspace lock digest changes,
and exports `ANDROID_HOME`,
`ANDROID_SDK_ROOT` and `JAVA_HOME` for Android work.
The guest checks out the exact commit with a shallow anonymous fetch before running the command,
streams the command's output,
and returns its exit code.
`--pull PATH` copies named guest files back before the machine is destroyed.

The measured template costs on 4 vCPU and 8 GiB spot machines were:
first TypeScript run 159.7 seconds,
with 102.3 seconds of checkout and preparation and 28.5 seconds of template save;
second TypeScript run 54.6 seconds,
with 6.9 seconds of boot from template plus checkout and 11.8 seconds of template save;
first Rust run 171.6 seconds,
with 137.2 seconds of preparation;
second Rust run 87.1 seconds including 51.5 seconds of preflight,
with 4.9 seconds of boot from template and checkout,
13.4 seconds of template save and 10.2 seconds of destroy.
The same records give machine create at about 1.5 to 4.5 seconds
and boot from template plus checkout at about 4.9 to 6.9 seconds.
Those figures are from the repository's Beam pilot record,
`doc/planning/any-work-of-this-repository-runs-on-beam.md`.

### Cleanup and known limits

A create that fails,
is refused,
is interrupted,
ends at its deadline,
answers unreadably or reports an `error` state removes the machine of the requested name
when the listing holds one,
except a refusal saying the name already exists.
A destroy confirms the machine gone with two listing reads an interval apart within two minutes.
A one-shot run whose destroy cannot confirm the machine gone prints a sentence on standard error,
ends with status 3 when its command succeeded,
and names the list and destroy commands.
A `run-commit` teardown is shared by its guard,
signal handler and answer.

The Beam machines' kernel is 6.18.64 and lacks `CONFIG_BLK_CGROUP_IOCOST`,
`CONFIG_IOSCHED_BFQ`,
`CONFIG_BLK_CGROUP_IOPRIO` and any `io.weight` cgroup file;
`workload.slice` enables only the memory controller,
so `run-commit` sends no disk weight.
The container-limit helper detects the missing file and omits the disk weight with one stderr line.
The same kernel lacks `CONFIG_BTRFS_FS` and has no btrfs modules,
so the wrapper's btrfs controls cannot run there
(`doc/troubleshooting/beam-kernel-without-btrfs-modules.md`).
It has no Ubuntu headers package or BTF for its running release,
so the real ZFS guest recipe cannot prepare there
(`doc/troubleshooting/real-zfs-guest-recipe-cannot-prepare-on-beams-kernel-without-headers-or-btf.md`).
Beam machines also lack `/dev/kvm`,
a GPU,
a desktop session and any credential,
and the repository excludes Android emulator tests,
ZFS tests needing their own kernel,
graphics or display work,
and credential-using tests from Beam.

## What Compute Engine offers, read on 2026-12-19

The project is masked here as `bl...`.
The read-only commands were run in `bl...` with the default `gcloud` configuration
(its configured region is `us-east1` and zone `us-east1-b`).
At 18:32 on 2026-12-19 the listings held no instance,
disk,
snapshot,
custom image,
machine image or instance template;
another session may change the project.
No instance,
disk,
snapshot,
custom image,
machine image or template was created by this run,
and no quota,
IAM binding or firewall rule was changed.

### Spot VMs, preemption and quota

Compute Engine Spot VMs are the latest version of preemptible VMs and use the Spot provisioning model
([spot VMs][spot],
[no runtime limit][spot-no-runtime]).
Compute Engine may preempt them at any time,
sends a preemption notice that is 0 seconds by default or 120 seconds when requested,
then a best-effort shutdown period of up to 30 seconds,
and stops the VM to `TERMINATED` by default or deletes it when the termination action is `DELETE`
([preemption notice][spot-notice],
[shutdown period][spot-shutdown],
[termination action][spot-termination]).
Spot VMs do not support the A5X,
A4X Max,
A4X machine series or bare-metal instances ([spot limits][spot-limits]).
For this repository's 4-vCPU work,
the relevant families support Spot.

The project reads `PREEMPTIBLE_CPUS` as 0 in both `us-central1` and `northamerica-northeast1`.
Google's documentation says that without requested preemptible quota,
Spot VMs consume the standard quota for the resources,
and in regions without preemptible quota a project can use standard quota to launch Spot VMs
([Spot quota][spot-quota]).
Once preemptible quota is requested in a region,
Spot VMs there must consume that quota and cannot revert to standard quota
([preemptible quota rule][spot-quota-once]).
So the measured `PREEMPTIBLE_CPUS` of 0 does not block Spot VMs here;
they count against the standard regional and family quotas and the global CPU quota.

The measured quotas on 2026-12-19 are:

- regional `CPUS`:
  200 in both `us-central1` and `northamerica-northeast1`,
  usage 0;
- regional `PREEMPTIBLE_CPUS`:
  0 in both regions;
- global `CPUS_ALL_REGIONS`:
  32,
  usage 0;
- regional `IN_USE_ADDRESSES`:
  8 in both regions,
  usage 0;
  the global quota list also shows `IN_USE_ADDRESSES` 8;
- regional `INSTANCES`:
  24 in both regions;
- regional `DISKS_TOTAL_GB`:
  4,096 in both regions;
- regional `SSD_TOTAL_GB`:
  500 in both regions;
- regional and global `SNAPSHOTS`:
  1,000;
- global `IMAGES` and `MACHINE_IMAGES`:
  100 each;
- global `INSTANCE_TEMPLATES`:
  100,
  and regional `INSTANCE_TEMPLATES`:
  300;
- regional CPU family quotas:
  `C2_CPUS` 8,
  `C2D_CPUS` 100,
  `C3_CPUS` 24,
  `E2_CPUS` 24,
  `N2_CPUS` 200,
  `N2D_CPUS` 16,
  `T2A_CPUS` 96,
  `T2D_CPUS` 24 in both regions;
- `gcloud quotas info describe` for `CPUS-PER-VM-FAMILY-per-project-region` reported:
  `C4` 24 and `C4A` 24 in both regions,
  `C3D` 24,
  `N4` 200,
  `N4A` 200,
  `N4D` 48 in `us-central1`,
  and `N4` 200 in `northamerica-northeast1`;
  it listed no entry for a family the region does not offer.

Google explains that CPU quota is the total virtual CPUs in all VM instances in a region,
that both predefined and preemptible VMs consume it,
and that some projects also have a global `CPUs (All Regions)` quota measured as a sum across all regions
([CPU quota][quota-cpu],
[global quota][quota-global]).
E2 and N1 share a CPU quota pool,
M4 and M4N share one,
and all other machine types have unique quota pools unless noted
([quota pools][quota-pools]).
The global 32-vCPU cap is the binding limit for concurrent machines across regions:
eight 4-vCPU machines consume all 32 vCPU,
while the 200-vCPU regional reading never binds at this scale.
The 24-vCPU family quotas for C3D,
C4 and C4A allow at most six of those four-vCPU machines in a region.

A quota increase is requested in the Google Cloud console's IAM & Admin > Quotas & System Limits page,
with Edit and Submit request
([quota console][quota-console]).
The console requests are subject to review ([quota review][quota-review]).
Requesting adjustments needs the Quota Administrator role (`roles/servicemanagement.quotaAdmin`)
or the permissions `serviceusage.quotas.update` and `cloudquotas.quotas.update` for the console,
and `cloudquotas.quotas.update` through the Cloud Quotas API or `gcloud quotas`
([quota roles][quota-roles],
[quota permissions][quota-permissions]).
The `gcloud quotas preferences` group creates and updates quota preferences.
No quota or IAM binding was changed in this run.

### Machine types and sizes

Compute Engine offers predefined machine families and series,
and a machine type fixes the vCPUs,
memory and other resources:
for example,
`n2-standard-4` gives 4 vCPUs and 16 GB of memory
([machine types][machine-n2]).
A VM can use a custom machine type for the N and E machine series in the general-purpose family,
whose on-demand prices carry a 5% premium over predefined types
([custom types][machine-custom],
[custom premium][machine-premium]).

`gcloud compute machine-types list` across the zones of both regions found many 4-vCPU shapes with 8 GiB or more.
The available shapes with 8 to 16 GiB are listed with their Spot prices in the next section;
32 GiB shapes also exist,
and the cheapest of those is `n4-highmem-4` at 0.046080 USD in Montreal in the reading below.
`c3d-highcpu-4` and `c3d-standard-4` are offered in all four `us-central1` zones,
but the lists contained no `c3d` type in any of `northamerica-northeast1`'s three zones,
and `gcloud compute machine-types describe c3d-highcpu-4 --zone=northamerica-northeast1-a`
answered that the resource was not found.
So Compute Engine meets the repository's two floors with predefined types in both regions,
while an arbitrary pair such as 4 vCPU and 12 GiB needs a custom N or E type
or a larger predefined shape.
The `gcloud compute instances create --help` of 596.0.1,
including its beta and alpha variants,
lists no `--dry-run` flag,
so no dry run of a create was offered or run.

### Per-second billing and prices

Compute Engine's VM pricing page says all vCPUs,
GPUs and GB of memory are charged a minimum of one minute,
for example 30 seconds is billed as one minute,
and after one minute instances are charged in one-second increments
([one-minute minimum][pricing-min],
[one-second increments][pricing-second]).
That page does not cover pricing for disks and images,
networking,
sole tenancy,
Confidential VM service or GPUs
([pricing exclusions][pricing-exclude]).
Beam's published rates are per hour and its code comments say Beam bills by the millisecond,
so a short run pays the full second or millisecond on Beam but at least a minute on Compute Engine.
The VM pricing page says Spot prices can change up to once every 30 days,
while the Spot pricing page says Spot prices are variable and can change up to once every day
([pricing notice][pricing-spot],
[Spot pricing][spot-pricing-how]);
the prices below are those the Spot pricing page showed on 2026-12-19.

With the region selected on the Spot VMs pricing page
([Spot pricing table][spot-pricing-table]),
the available 4-vCPU shapes with 8 to 16 GiB had these Spot prices on 2026-12-19.
Each line is machine type,
listed memory,
and USD per hour.
The 15 GiB shapes meet an 8 GiB floor but not a 16 GiB floor.
Local-SSD variants exist at other prices and are not listed.
`northamerica-northeast1`:

- `n4-highcpu-4` with 8 GiB at 0.029640 USD per hour
- `n4-standard-4` with 16 GiB at 0.035120 USD per hour
- `c4-highcpu-4` with 8 GiB at 0.039808 USD per hour
- `c3-highcpu-4` with 8 GiB at 0.041480 USD per hour
- `c4-standard-4` with 15 GiB at 0.046255 USD per hour
- `c2-standard-4` with 16 GiB at 0.047656 USD per hour
- `c3-standard-4` with 16 GiB at 0.049160 USD per hour
- `e2-standard-4` with 16 GiB at 0.057560 USD per hour
- `c2d-highcpu-4` with 8 GiB at 0.059792 USD per hour
- `c2d-standard-4` with 16 GiB at 0.072424 USD per hour
- `t2d-standard-4` with 16 GiB at 0.081248 USD per hour
- `c4a-highcpu-4` with 8 GiB at 0.084360 USD per hour
- `c4a-standard-4` with 16 GiB at 0.099960 USD per hour
- `n2-standard-4` with 16 GiB at 0.106824 USD per hour
- `n2d-standard-4` with 16 GiB at 0.110776 USD per hour
- `n1-standard-4` with 15 GiB at 0.112485 USD per hour

The pricing page also lists `c3d-highcpu-4` at 0.016328 USD and
`c3d-standard-4` at 0.019776 USD in `northamerica-northeast1`,
but `gcloud compute machine-types` found neither in the region's zones.

`us-central1`:

- `c3d-highcpu-4` with 8 GiB at 0.037768 USD per hour
- `n4a-highcpu-4` with 8 GiB at 0.040072 USD per hour
- `c3d-standard-4` with 16 GiB at 0.045776 USD per hour
- `n4a-standard-4` with 16 GiB at 0.047504 USD per hour
- `c3-highcpu-4` with 8 GiB at 0.057272 USD per hour
- `c3-standard-4` with 16 GiB at 0.067864 USD per hour
- `c2d-highcpu-4` with 8 GiB at 0.068160 USD per hour
- `c4d-standard-4` with 15 GiB at 0.078580 USD per hour
- `e2-standard-4` with 16 GiB at 0.080424 USD per hour
- `n4d-highcpu-4` with 8 GiB at 0.081216 USD per hour
- `c2d-standard-4` with 16 GiB at 0.082560 USD per hour
- `t2a-standard-4` with 16 GiB at 0.086928 USD per hour
- `n2d-standard-4` with 16 GiB at 0.089216 USD per hour
- `c4a-highcpu-4` with 8 GiB at 0.090368 USD per hour
- `n4-highcpu-4` with 8 GiB at 0.091592 USD per hour
- `n4d-standard-4` with 16 GiB at 0.096272 USD per hour
- `c2-standard-4` with 16 GiB at 0.096384 USD per hour
- `n1-standard-4` with 15 GiB at 0.096935 USD per hour
- `t2d-standard-4` with 16 GiB at 0.101392 USD per hour
- `c4-highcpu-4` with 8 GiB at 0.101816 USD per hour
- `c4n-highcpu-4` with 8 GiB at 0.103432 USD per hour
- `c4a-standard-4` with 16 GiB at 0.107136 USD per hour
- `n4-standard-4` with 16 GiB at 0.108544 USD per hour
- `n2-standard-4` with 16 GiB at 0.116512 USD per hour
- `c4-standard-4` with 15 GiB at 0.118315 USD per hour
- `c4n-standard-4` with 15 GiB at 0.120190 USD per hour

Against Beam's 0.0360 USD per hour spot rate for 4 vCPU and 8 GiB,
`n4-highcpu-4` in `northamerica-northeast1` is cheaper by 0.00636 USD (about 18%)
and `n4-standard-4` there is cheaper by 0.00088 USD (about 2%) with 16 GiB.
`c4-highcpu-4` there is 0.003808 USD more (about 11%),
`c3-highcpu-4` there is 0.00548 USD more (about 15%),
and `e2-standard-4` there is 0.02156 USD more (about 60%).
In `us-central1`,
no available 8 GiB shape costs less than Beam's 0.0360 USD spot rate:
the cheapest is `c3d-highcpu-4` at 0.037768 USD,
0.001768 USD or about 5% more,
and `n4-highcpu-4` costs 0.091592 USD,
0.055592 USD or about 154% more.
Against Beam's 0.0468 USD spot rate for 4 vCPU and 16 GiB,
`n4-standard-4` in Montreal is 0.01168 USD or about 25% less,
and `c3d-standard-4` in Iowa is 0.001024 USD or about 2% less;
every other available 16 GiB shape is more expensive.
Beam's shared rate of 0.0880 USD per hour for 4 vCPU and 8 GiB is above these Montreal 8 GiB shapes:
`n4-highcpu-4`,
`n4-standard-4`,
`c4-highcpu-4`,
`c3-highcpu-4`,
`c4-standard-4`,
`c2-standard-4`,
`c3-standard-4`,
`e2-standard-4`,
`c2d-highcpu-4`,
`c2d-standard-4`,
`t2d-standard-4`.
It is also above these Iowa 8 GiB shapes:
`c3d-highcpu-4`,
`n4a-highcpu-4`,
`c3d-standard-4`,
`n4a-standard-4`,
`c3-highcpu-4`,
`c3-standard-4`,
`c2d-highcpu-4`,
`c4d-standard-4`,
`e2-standard-4`,
`n4d-highcpu-4`.
Beam's shared rate of 0.1320 USD for 4 vCPU and 16 GiB is above every 16 GiB shape listed.
Disks,
snapshots,
images and external addresses are billed separately from these machine-hour figures,
and a persistent boot disk or snapshot bills storage while the machine is stopped or absent.
No on-demand price was read for the standard fallback comparison,
and these are published prices excluding tax,
not invoice totals.

### Nested virtualization

Compute Engine can expose Intel VT-x or AMD-V to an L1 VM so that VM can run Linux KVM guests.
The L1 hypervisor must be Linux KVM and Hyper-V is not supported;
nested VMs may lose 10% or more performance on CPU-bound work and more on I/O-bound work
([nested virtualization][nested],
[L1 KVM only][nested-kvm],
[nested performance][nested-perf]).
Nested virtualization cannot be used on E2 VMs,
memory-optimized VMs except M4 and M4N,
ARM VMs,
or AMD-powered VMs except N4D
([nested restrictions][nested-restrict]).
It is enabled on a create with `--enable-nested-virtualization`
([nested enable flag][nested-flag]).
Google's check is that a nonzero count of `vmx` or `svm` in `/proc/cpuinfo`
confirms nested virtualization is enabled in the guest
([nested check][nested-check]).
This is something Compute Engine can do that Beam cannot:
the Beam pilot found no `/dev/kvm` and no virtualization flag in its machines,
so Android emulators could not start there.
Whether `/dev/kvm` is present inside a Compute Engine guest depends on the guest kernel and modules,
and was not probed here because no VM was created.

### Cgroup v2 I/O weight and other kernel features

Beam's kernel lacks the cost-model I/O controller and exposes no `io.weight` file.
Compute Engine's Ubuntu 24.04 image is listed as the `ubuntu-2404-lts-amd64` family
([Ubuntu image][os-ubuntu]).
The public image group's current image on 2026-12-19 was `ubuntu-2404-noble-amd64-v20261217`,
created 2026-12-17,
10 GB,
with x86_64 architecture.
To inspect the kernel configuration without booting,
this run downloaded Ubuntu's Noble updates `linux-headers-7.0.0-1021-gcp` package
([headers package][ubuntu-gcp-headers]),
whose `.config` has `CONFIG_BLK_CGROUP=y`,
`CONFIG_BLK_CGROUP_IOCOST=y`,
`CONFIG_BLK_CGROUP_IOPRIO=y`,
`CONFIG_IOSCHED_BFQ=m` and `CONFIG_BFQ_GROUP_IOSCHED=y`.
The kernel's cgroup v2 documentation says `io.weight` exists on non-root cgroups,
and that the I/O cost controller enabled by `CONFIG_BLK_CGROUP_IOCOST` implements it
([io.weight][cgroup-weight],
[I/O cost controller][cgroup-iocost]).
The same configuration has `CONFIG_BTRFS_FS=m`,
`CONFIG_DEBUG_INFO_BTF=y`,
`CONFIG_KVM=m`,
`CONFIG_KVM_INTEL=m` and `CONFIG_KVM_AMD=m`.
So unlike Beam's kernel,
this Ubuntu GCP kernel is built with iocost,
btrfs,
BTF and KVM modules.
The remaining conditions are whether the running image includes those modules and headers,
whether `io.weight` is present in the cgroup subtree where the command runs,
and whether `/dev/kvm` appears with nested virtualization;
each requires a booted VM probe and was not measured.
A `gcloud` backend could carry disk weight by running the guest command under a scope or cgroup with
`io.weight` set once that probe confirms the file is present.

### Images, templates and startup time

Compute Engine boots a public or custom OS image;
custom images can be created from boot disks,
and a custom image incurs an image storage charge
([custom images][images-custom],
[image storage][images-cost]).
Baking a custom image is documented to shorten time from boot to application readiness
([baking benefit][image-bake-benefit]).
A machine image stores configuration,
metadata,
permissions and data from multiple disks of an instance,
and its creation is limited to six times per source instance every 60 minutes
([machine image][machine-images],
[machine image limit][machine-images-limit]).
Creating instances from one machine image is limited to six instances in 60 minutes
([machine image instance limit][machine-images-instances-limit]).
`gcloud compute instances create` supports a source machine image,
a source snapshot and attaching an existing disk,
and `--no-boot-disk-auto-delete` keeps a boot disk when an instance is deleted
([create flags][gcloud-flags]);
whether a persistent boot disk or snapshot per worktree can replace Beam's template is therefore possible,
but it leaves a billed disk or snapshot per worktree and requires a boot probe for time.
The owner's later answer chose a kept template disk:
a run tries its disk's zone first,
and a run that lands in another zone prepares there from the start;
whether to keep a snapshot as well is open.

The create reference states that instance creation is considered finished when the instance enters `RUNNING`
and the system begins to boot,
and a user usually cannot log in until boot finishes
([create completion][gcloud-run]).
No numeric Linux boot time is published there,
and this run created no VM to measure one.
Beam's measured template path saves a root in about 12 to 29 seconds
and boots a fresh machine from it in about 4 to 7 seconds,
while a machine image has a six-per-hour creation limit,
and a fresh public image has no prepared toolchain or checkout.
A `gcloud` backend therefore needs either a persistent boot disk or snapshot per worktree,
or a custom image,
and must measure startup on a real VM before claiming Beam's timings.

### Pause, stop and idle behavior

Beam creates every machine with a fifteen-minute default idle limit,
pauses it with its memory and process intact,
and resumes it on the next command.
Compute Engine has no automatic idle pause or resume.
A stopped instance keeps its disk but loses memory;
a suspended instance keeps its memory in persistent storage,
can be suspended only where the guest OS supports it and where its image is configured,
can remain suspended for at most 60 days before Compute Engine moves it to `TERMINATED`,
and cannot be suspended on certain instance types,
including bare metal instances,
Confidential VMs,
instances with GPUs or TPUs,
instances above 208 GB of memory and instances with CSEK-protected disks
([suspend limitations][suspend],
[suspend duration][suspend-duration]);
in-guest `systemctl suspend` is not supported.
The create command takes `--max-run-duration` and `--termination-time` with a termination action
([create flags][gcloud-max-run]),
and a Spot VM defaults to `STOP` on preemption unless its termination action is `DELETE`
([termination action][spot-termination]).
So a `gcloud` backend must manage idle machines itself,
delete the machine on preemption if it wants no stopped disk to bill,
and use a fixed lifetime or its own idle check rather than Beam's pause and auto-resume.

### SSH, IAP and networking without an external address

IAP TCP forwarding lets a project reach VM instances that do not have external IP addresses,
using an encrypted tunnel for SSH,
RDP or other TCP traffic
([IAP intro][iap-intro]).
To use it,
a firewall rule must allow ingress from IAP's published source range to the needed ports,
for example TCP port 22 for SSH
([IAP firewall][iap-firewall]),
and the user needs the IAP-secured Tunnel User role and Compute Instance Admin role
([IAP roles][iap-roles]).
The project has the IAP API enabled.
At 18:32 the firewall rules were the four default rules
(`default-allow-icmp`,
`default-allow-internal`,
`default-allow-rdp` and `default-allow-ssh`);
`default-allow-ssh` admits TCP port 22 from all IPv4 sources,
which includes IAP's published range but also the internet,
and no dedicated rule limits port 22 to IAP's range.
OS Login was not set in project metadata.
`gcloud compute ssh` and `gcloud compute scp` both offer `--tunnel-through-iap` in 596.0.1's help.
IAP's documented limitations say it is not intended for bulk data transfer and may rate-limit abusers,
and it disconnects sessions after one hour of inactivity
([IAP bulk limit][iap-bulk],
[IAP session limit][iap-hour]).
That matters for `mvm push` and `mvm pull` and for long builds,
although Beam's own transfer is compressed chunks over exec and is not unlimited either.

A VM with no external IP address also has no public internet path by default:
the public NAT walkthrough starts from a VM with no external address,
shows that `curl example.com` returns no result,
then adds a Cloud Router and a Cloud NAT gateway to let it reach the internet
([no external IP result][nat-no-result],
[Cloud NAT step][nat-step6]).
At 18:32 the project's two default subnets had `privateIpGoogleAccess` false,
and no Cloud NAT configuration was read.
A `gcloud` backend that uses no external address needs Cloud NAT for GitHub and tool downloads,
or it must give each VM an ephemeral external address within the 8-address regional quota.
Either way it needs firewall and IAM setup,
and no such rule or quota was changed here.

The Beam backend keeps Beam's credential in Beam's own configuration and never reads it.
A `gcloud` backend can likewise keep the user's `gcloud` login in `gcloud`'s configuration.
The project policy held owner and editor bindings,
and its members are not quoted here,
so a guest must not receive a project service account token.
The `--no-service-account` flag creates an instance without an attached service account.
It requires `--no-scopes`
([no service account][gcloud-service-account],
[no scopes][gcloud-no-scopes]).
The owner's later answer chose the user's `gcloud` login for identity and no Google credential on the machines.

## What an `mvm` `gcloud` backend would need, sized by the existing code

There is no `gcloud` backend in `package/mvm/cli` today:
the registry drives `beam`,
`hetzner`,
`libvirt` and `ovh`.
Adding one would touch the `BackendKind` union in `package/mvm/cli/src/backend/types.ts`,
the lazy registry in `package/mvm/cli/src/backend/registry.ts`,
backend refusals and credential handling,
the package README and docs,
the MCP tool descriptions in `package/mcp/mvm/src/`,
and the guest driver's backend kinds and size logic in
`package/git-policy/cli/bin/mvm-guest-backend.ts` and nearby rented-gate files.
The guest driver currently treats `beam` specially for the 4-vCPU gate size,
expects each backend's hostname,
root words,
shared folder and push destination,
and its `GuestBackendKind` is only `beam`,
`libvirt` and `ovh`;
a new kind needs those answers plus a scan live-listing route and README and tests.
The owner also chose a virtual provider named `local-beam-gcloud`
that tries the local machine,
then Beam,
then Google Cloud,
records which provider a machine went to,
and routes follow-up calls through that record;
[the design page][design] holds that design,
so delivery also includes that router and its record.

The new `src/backend/gcloud/` would need,
sized by the existing code:

- `config.ts` and a runner:
  the `gcloud` command and arguments,
  project,
  global region and zone resolution with fallback,
  name validation,
  labels or name-prefix ownership,
  pinned rate table with its read date for Spot and standard fallback,
  idle or fixed lifetime handling,
  timeout constants,
  and a masking runner that keeps project IDs,
  account names,
  addresses,
  UUIDs and provider links out of mvm output,
  like `beam/runner.ts` and `beam/config.ts`.
- records and failure parsing:
  parse `gcloud ... --format=json` for instances,
  machine types,
  images,
  disks,
  snapshots and quotas,
  and classify quota,
  capacity,
  zone exhaustion,
  name-taken and permission refusals so a create falls through only on capacity refusal,
  waits on project and family quota,
  and never removes another caller's machine by name.
- create and quota wait:
  map vCPU and memory floors to a catalogue machine type or custom N or E type,
  try Spot first with `--provisioning-model=SPOT` and standard on capacity refusal,
  set the termination action and boot-disk deletion,
  create with `--no-service-account --no-scopes` so the guest gets no project credential,
  choose no address with IAP or an external address,
  set labels,
  handle SIGINT and SIGTERM,
  remove a machine this create left on failure,
  deadline or error state,
  and manage idle or fixed lifetime because Compute Engine has no idle pause and auto-resume.
- list,
  destroy and machine folders:
  list across zones and regions under the `mvm-` prefix,
  destroy by name,
  wait for two reads an interval apart,
  name the list and destroy commands when a destroy cannot confirm,
  and use the shared cloud machine-folder helpers.
  Compute Engine names are per zone,
  so the backend must search every zone in its region list and refuse ambiguous names.
- exec,
  push,
  pull and shell:
  IAP or SSH through `gcloud compute ssh` and `gcloud compute scp` with `--tunnel-through-iap`,
  command exit status and both streams,
  standard input forwarding,
  compressed chunks through the tunnel,
  and the documented IAP bulk and one-hour limits.
  Unlike Beam,
  SSH can open an interactive shell,
  but it needs key management or OS Login and a firewall rule.
- clone and update:
  a source disk snapshot,
  disk or machine image and a new instance,
  deleting temporary snapshots,
  refusing a clone size or keeping the source size,
  and an update that validates credentials and reports server-side images.
- sizes:
  `gcloud compute machine-types list` gives sizes but no prices;
  prices would need the Cloud Billing Catalog API or a pinned published-rate table with its read date,
  the way Beam pins its rates,
  and the family quota each type consumes.
- `run-commit`:
  reuse or extract the Beam backend's commit preflight,
  checkout script,
  toolchain pins,
  work-needs inference,
  lock and result-pull logic,
  and replace the Beam template with the owner's kept template:
  a persistent disk per worktree in one zone,
  with a run trying that zone first and preparing from the start in another zone when it refuses,
  and cleanup of temporary snapshots and disks.
  Whether to keep a snapshot as well is open.
  A machine image route must fit the six-per-hour creation and six-per-hour instance limits.
  The guest preparation itself can stay the same shell preparation,
  and the machine is destroyed at the end of every run.
- network and project setup:
  a firewall rule limited to IAP's source range for the needed ports,
  the IAP-secured Tunnel User role,
  a Cloud Router and Cloud NAT for outbound traffic with no external address,
  and a decision on whether to raise `CPUS_ALL_REGIONS` or work under its 32 vCPU.

The line counts measured in the package are:
Beam 36 production files and 10,240 lines,
OVHcloud 43 files and 13,514 lines,
and Hetzner 21 files and 5,604 lines,
excluding fixtures and tests.
A full `gcloud` backend needs every part above,
including the masking runner,
quota wait,
IAP transfer,
snapshot or disk template,
price source and `run-commit`,
so it is closer in size to Beam or OVHcloud than to Hetzner.
A `run-commit`-only path could reuse the Beam commit and toolchain modules if they were extracted,
leaving out `create`,
`list`,
`destroy`,
`exec`,
`push`,
`pull`,
`clone`,
`shell` and `sizes` for general callers,
and would still need a create,
destroy,
IAP exec,
snapshot or disk template and cleanup path.
Stand-ins and unit tests like Beam's `fixture.beam-cli-stand-in.ts` and `fixture.beam-world.ts` would also be needed;
the real provider writes were not tested.

## What was read and what remains unmeasured

The read-only checks were:
`gcloud version` (596.0.1,
core 2026.12.17);
`gcloud auth list` (one active account);
`gcloud compute regions describe` for `us-central1` and `northamerica-northeast1`;
`gcloud compute project-info describe`;
`gcloud quotas info list` and `gcloud quotas info describe` for the global and family quotas;
`gcloud compute zones list`;
`gcloud compute machine-types list` in both regions and all their zones;
`gcloud compute machine-types describe`;
`gcloud compute images list` from `ubuntu-os-cloud`;
`gcloud compute instances list`,
`disks list`,
`snapshots list`,
`images list`,
`machine-images list`,
`instance-templates list`;
`gcloud compute firewall-rules list`;
`gcloud compute networks list` and `networks subnets list`;
`gcloud compute services list --enabled`;
`gcloud projects get-iam-policy` (roles only);
and the `gcloud compute instances create`,
`ssh` and `scp` help,
including the beta and alpha create help for a dry-run flag.
The current public Ubuntu image listing came from `gcloud compute images list --project=ubuntu-os-cloud`.
The kernel configuration was read from a downloaded Ubuntu Noble `linux-headers-7.0.0-1021-gcp` package.
No VM was created,
started,
stopped or deleted,
no quota or IAM was changed,
and no firewall rule or NAT was added.

Still unmeasured:
real Compute Engine instance startup and SSH readiness time;
whether `io.weight` is present in a fresh Compute Engine Ubuntu guest and whether a scope exposes it;
whether `/dev/kvm` works in a nested-virtualization VM;
whether the running image carries the btrfs,
headers and BTF files its package configuration suggests;
actual IAP throughput for push and pull;
invoice totals for Spot,
standard,
disk,
snapshot,
image,
IP and network;
whether a real create succeeds against the project quotas and Spot capacity;
and on-demand prices for the standard fallback.
The pricing comparison is published Spot rates excluding tax,
not a billed run.
No Compute Engine machine was created to verify any of these.

## Options

### Add a full `gcloud` backend to `mvm`

Implement Compute Engine as a fifth backend with create,
list,
destroy,
exec,
push,
pull,
shell,
clone,
sizes,
update,
run and `run-commit`,
using Spot VMs first and standard VMs on capacity refusal,
a kept template disk per worktree whose zone is tried first,
IAP and Cloud NAT with no external address,
quota waiting,
and a pinned price table.

Pros:
all Beam work has a Compute Engine counterpart in the same CLI and MCP contract;
`northamerica-northeast1` `n4-highcpu-4` Spot is cheaper than Beam Spot for 4 vCPU and 8 GiB,
and `n4-standard-4` there is cheaper than Beam Spot for 4 vCPU and 16 GiB;
`us-central1` `c3d-highcpu-4` is within about 5% of Beam Spot for 8 GiB
and `c3d-standard-4` is about 2% below Beam Spot for 16 GiB;
nested virtualization and the Ubuntu GCP kernel add KVM,
btrfs and iocost capability Beam lacks;
the global 32-vCPU quota is about Beam's 30-vCPU plan;
the existing Beam `run-commit` preparation can be reused.

Cons:
requires the largest code change,
near Beam or OVHcloud size,
plus the virtual provider the owner chose;
needs firewall,
IAM and Cloud NAT setup;
`us-central1` Spot prices are above Beam Spot for 8 GiB,
and many shapes are above Beam shared;
the one-minute billing minimum penalizes short runs;
no idle auto-pause or auto-resume,
so idle machines need the backend's own lifetime or stop logic;
a disk or snapshot bills while a template is kept;
IAP is not for bulk transfer and disconnects after an hour of inactivity;
the guest service account must be excluded to keep credentials off the machine;
startup,
cgroup I/O weight and pricing need a real measurement before relying on them.

### Add only a `gcloud` `run-commit` path

Extract the Beam `run-commit` preflight,
checkout script and toolchain preparation,
and add a narrower Compute Engine runner that creates a machine,
attaches or makes a disk from a worktree's kept template disk,
executes one command and returns named files,
without exposing a full general backend.

Pros:
the smallest useful path for the heavy build and test work this repository sends to Beam;
keeps the existing lock,
checkout and toolchain preparation;
can prove startup,
pricing,
cgroup I/O weight and IAP transfer on a few real runs before a full backend is built.

Cons:
does not replace wrapper gate use of `mvm create`,
`exec`,
`push`,
`pull`,
`list` and `destroy`,
so Beam stays in use for those steps;
still needs create,
destroy,
IAP exec,
snapshot or disk template and cleanup code;
two providers remain;
a generic MCP or CLI caller still cannot use Compute Engine.

### Use Compute Engine only for the gap Beam cannot do

Add only the smallest machine path needed for nested-virtualization or Android-emulator work,
leaving general `run-commit` and wrapper work on Beam.

Pros:
covers a capability Beam cannot provide;
uses the machine series where nested virtualization is allowed;
does not require replacing the Beam template or price path for general work.

Cons:
does not substitute Beam for general builds or tests;
still needs create,
exec,
destroy,
address,
firewall,
IAM and quota handling;
adds a provider and quota to maintain for a narrow class of jobs;
the Android SDK and emulator image work still has to be measured.

### Keep Beam and add no `gcloud` backend

Leave the rented runner as Beam,
and record that Compute Engine can do most of the work only after a comparable code and project setup.

Pros:
no new code,
no new IAM,
firewall,
NAT or quota change;
keeps the cheaper Beam Spot rates in both checked regions except Montreal N4,
and keeps Beam's free template and quick warm boot;
the owner's 2026-12-18 choice to stay on the 30-vCPU plan and use smaller machines stands.

Cons:
does not answer a later need for nested virtualization or an alternative provider;
the 30-vCPU account ceiling remains;
Beam's kernel still gives no disk weight,
btrfs or BTF;
nothing checks whether Compute Engine's real startup and I/O weight are better.

Ranking:
full backend > run-commit path > gap-only > keep Beam.
The full backend ranks above the run-commit path because only it substitutes every Beam operation,
including the wrapper gate's create,
exec,
push,
pull and destroy,
while the run-commit path still leaves those on Beam.
The run-commit path ranks above the gap-only path because it moves heavy build and test work to Compute Engine,
whereas the gap-only path adds a capability for a narrower class of jobs.
The gap-only path ranks above keeping Beam because it adds nested virtualization that Beam cannot provide at all,
while keeping Beam leaves that gap open and leaves the answer to the owner's question as only this page.
Every option's cost is stated in its cons,
not used to rank it,
because effort to build is a cost and not a different job.
The owner chose the full backend after the first two runs of this brief.

## One line for each issue

- No issue number or subject is named in this brief,
  and `doc/decision`,
  `doc/handover/questions-for-the-owner.md` and `package/mvm/cli/README.md`
  hold no issue about substituting Compute Engine or `gcloud` for Beam;
  no issue was opened,
  closed or changed.

[design]: mvm-google-cloud-backend-and-the-local-beam-google-provider.md
[spot]: https://docs.cloud.google.com/compute/docs/instances/spot?hl=en#:~:text=Spot%20VMs%20are%20the%20latest%20version%20of%20preemptible%20VMs
[spot-no-runtime]: https://docs.cloud.google.com/compute/docs/instances/spot?hl=en#:~:text=Spot%20VMs%20don%27t%20have%20a%20minimum%20or%20maximum%20runtime
[spot-notice]: https://docs.cloud.google.com/compute/docs/instances/spot?hl=en#:~:text=The%20preemption%20notice%20duration%20is%20the%20duration
[spot-shutdown]: https://docs.cloud.google.com/compute/docs/instances/spot?hl=en#:~:text=The%20shutdown%20period%20for%20Spot%20VMs%20is%20best%20effort%20and%20up%20to%2030%20seconds
[spot-termination]: https://docs.cloud.google.com/compute/docs/instances/spot?hl=en#:~:text=If%20the%20termination%20action%20is%20set%20to%20STOP%20or%20not%20specified
[spot-quota]: https://docs.cloud.google.com/compute/docs/instances/spot?hl=en#:~:text=In%20regions%20where%20you%20don%27t%20have%20preemptible%20quota
[spot-quota-once]: https://docs.cloud.google.com/compute/docs/instances/spot?hl=en#:~:text=Once%20you%20request%20preemptible%20quota%20in%20a%20region
[spot-limits]: https://docs.cloud.google.com/compute/docs/instances/spot?hl=en#:~:text=Spot%20VMs%20don%27t%20support%20the%20following%20machines
[quota-cpu]: https://docs.cloud.google.com/compute/quotas?hl=en#:~:text=CPU%20quota%20is%20the%20total%20number%20of%20virtual%20CPUs%20across%20all%20of%20your%20VM%20instances%20in%20a%20region
[quota-global]: https://docs.cloud.google.com/compute/quotas?hl=en#:~:text=some%20new%20accounts%20and%20projects%20also%20have%20a%20global
[quota-pools]: https://docs.cloud.google.com/compute/quotas?hl=en#:~:text=E2%20and%20N1%20machine%20types%20share%20a%20CPU%20quota%20pool
[quota-console]: https://docs.cloud.google.com/docs/quotas/view-manage?hl=en#:~:text=In%20the%20Google%20Cloud%20console%2C%20go%20to%20the%20IAM%20%26%20Admin%20%3E%20Quotas%20%26%20System%20Limits%20page
[quota-review]: https://docs.cloud.google.com/docs/quotas/view-manage?hl=en#requesting_higher_quota
[quota-roles]: https://docs.cloud.google.com/docs/quotas/view-manage?hl=en#:~:text=To%20get%20the%20permissions%20that%20you%20need%20to%20request%20quota%20adjustments%2C%20ask%20your%20administrator%20to%20grant%20you%20the%20following%20IAM%20roles
[quota-permissions]: https://docs.cloud.google.com/docs/quotas/view-manage?hl=en#:~:text=Request%20quota%20adjustments%20in%20the%20Google%20Cloud%20console
[machine-n2]: https://docs.cloud.google.com/compute/docs/machine-resource?hl=en#:~:text=n2-standard-4%20machine%20type%20creates%20a%20VM%20with%204%20vCPUs%20and%2016%20GB%20of%20memory
[machine-custom]: https://docs.cloud.google.com/compute/docs/machine-resource?hl=en#:~:text=you%20can%20create%20a%20VM%20instance%20with%20a%20custom%20machine%20type%20for%20the%20N%20and%20E%20machine%20series
[machine-premium]: https://docs.cloud.google.com/compute/docs/machine-resource?hl=en#custom-types
[pricing-min]: https://cloud.google.com/products/compute/pricing?hl=en#:~:text=All%20vCPUs%2C%20GPUs%2C%20and%20GB%20of%20memory%20are%20charged%20a%20minimum%20of%201%20minute
[pricing-second]: https://cloud.google.com/products/compute/pricing?hl=en#:~:text=After%201%20minute%2C%20instances%20are%20charged%20in%201%20second%20increments
[pricing-exclude]: https://cloud.google.com/products/compute/pricing?hl=en#:~:text=This%20page%20does%20not%20cover%20pricing%20for%20any%20disk%20and%20images%2C%20networking
[pricing-spot]: https://cloud.google.com/products/compute/pricing?hl=en#:~:text=Spot%20prices%20can%20change%20up%20to%20once%20every%2030%20days
[spot-pricing-how]: https://cloud.google.com/spot-vms/pricing?hl=en#:~:text=Spot%20prices%20are%20variable%20and%20can%20change%20up%20to%20once%20every%20day
[spot-pricing-table]: https://cloud.google.com/spot-vms/pricing?hl=en#:~:text=Current%20Spot%20pricing%20%28USD%29
[nested]: https://docs.cloud.google.com/compute/docs/instances/nested-virtualization/overview?hl=en#:~:text=To%20support%20nested%20virtualization%2C%20Compute%20Engine%20adds
[nested-restrict]: https://docs.cloud.google.com/compute/docs/instances/nested-virtualization/overview?hl=en#:~:text=You%20can%27t%20use%20the%20following%20VMs
[nested-kvm]: https://docs.cloud.google.com/compute/docs/instances/nested-virtualization/overview?hl=en#:~:text=The%20only%20hypervisor%20supported%20in%20an%20L1%20VM%20is%20Linux%20KVM
[nested-perf]: https://docs.cloud.google.com/compute/docs/instances/nested-virtualization/overview?hl=en#:~:text=nested%20VMs%20might%20experience%20a%2010%25%20or%20greater%20decrease
[nested-flag]: https://docs.cloud.google.com/compute/docs/instances/nested-virtualization/enabling?hl=en#enable_nested_virtualization_directly_on_a_new_vm
[nested-check]: https://docs.cloud.google.com/compute/docs/instances/nested-virtualization/enabling?hl=en#confirm_that_nested_virtualization_is_enabled_on_the_vm
[iap-intro]: https://docs.cloud.google.com/iap/docs/using-tcp-forwarding?hl=en#:~:text=IAP%20TCP%20forwarding%20lets%20you%20establish%20an%20encrypted%20tunnel
[iap-firewall]: https://docs.cloud.google.com/iap/docs/using-tcp-forwarding?hl=en#:~:text=allows%20ingress%20traffic%20from%20the%20IP%20range
[iap-roles]: https://docs.cloud.google.com/iap/docs/using-tcp-forwarding?hl=en#grant-permission
[iap-bulk]: https://docs.cloud.google.com/iap/docs/using-tcp-forwarding?hl=en#known_limitations
[iap-hour]: https://docs.cloud.google.com/iap/docs/using-tcp-forwarding?hl=en#known_limitations
[nat-no-result]: https://docs.cloud.google.com/nat/docs/gce-example?hl=en#:~:text=You%20should%20get%20no%20result
[nat-step6]: https://docs.cloud.google.com/nat/docs/gce-example?hl=en#:~:text=Step%206%3A%20Create%20a%20NAT%20configuration%20using%20Cloud%20Router
[images-custom]: https://docs.cloud.google.com/compute/docs/images?hl=en#:~:text=Create%20custom%20images%20from%20the%20boot%20disks%20of%20your%20existing%20Compute%20Engine%20instances
[images-cost]: https://docs.cloud.google.com/compute/docs/images?hl=en#:~:text=For%20custom%20OS%20images%2C%20you%20also%20incur%20an%20image%20storage%20charge
[os-ubuntu]: https://docs.cloud.google.com/compute/docs/images/os-details?hl=en#ga_ubuntu_lts_versions
[image-bake-benefit]: https://docs.cloud.google.com/compute/docs/images/image-management-best-practices?hl=en#creating_customized_images
[machine-images]: https://docs.cloud.google.com/compute/docs/machine-images/create-machine-images?hl=en#:~:text=Use%20a%20machine%20image%20to%20store%20all%20the%20configuration%2C%20metadata%2C%20permissions%2C%20and%20data%20from%20multiple%20disks%20for%20a%20Compute%20Engine%20instance
[machine-images-limit]: https://docs.cloud.google.com/compute/docs/machine-images/create-machine-images?hl=en#:~:text=You%20can%20create%20a%20machine%20image%20of%20a%20specific%20instance%20at%20most%206%20times%20every%2060%20minutes
[machine-images-instances-limit]: https://docs.cloud.google.com/compute/docs/machine-images/create-instance-from-machine-image?hl=en#:~:text=You%20can%20create%20at%20most%206%20instances%20from%20a%20source%20machine%20image%20in%2060%20minutes
[gcloud-run]: https://docs.cloud.google.com/sdk/gcloud/reference/compute/instances/create?hl=en#:~:text=When%20an%20instance%20is%20in%20RUNNING%20state%20and%20the%20system%20begins%20to%20boot
[gcloud-flags]: https://docs.cloud.google.com/sdk/gcloud/reference/compute/instances/create?hl=en#:~:text=--no-boot-disk-auto-delete
[gcloud-max-run]: https://docs.cloud.google.com/sdk/gcloud/reference/compute/instances/create?hl=en#--max-run-duration
[gcloud-service-account]: https://docs.cloud.google.com/sdk/gcloud/reference/compute/instances/create?hl=en#--no-service-account
[gcloud-no-scopes]: https://docs.cloud.google.com/sdk/gcloud/reference/compute/instances/create?hl=en#--no-scopes
[suspend]: https://docs.cloud.google.com/compute/docs/instances/suspend-resume-instance?hl=en#:~:text=When%20you%20suspend%20a%20compute%20instance%2C%20the%20following%20limitations%20apply
[suspend-duration]: https://docs.cloud.google.com/compute/docs/instances/suspend-resume-instance?hl=en#:~:text=You%20can%20suspend%20an%20instance%20for%20only%20up%20to%2060%20days
[cgroup-weight]: https://docs.kernel.org/admin-guide/cgroup-v2.html#io-interface-files
[cgroup-iocost]: https://docs.kernel.org/admin-guide/cgroup-v2.html#:~:text=This%20file%20configures%20the%20cost%20model%20of%20the%20IO%20cost%20model%20based
[ubuntu-gcp-headers]: http://archive.ubuntu.com/ubuntu/pool/main/l/linux-gcp-7.0/linux-headers-7.0.0-1021-gcp_7.0.0-1021.23~24.04.1_amd64.deb
