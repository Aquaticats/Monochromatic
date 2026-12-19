# Google Cloud in place of Beam: what Compute Engine can and cannot do

Status:
unapproved and non-final.
A Pi run wrote this page on 2026-12-19,
after the owner wrote that day:
"And check if gcloud can substitute Beam."
A second Pi run repeated the study later on 2026-12-19,
re-measuring the quotas by read-only `gcloud` calls,
re-reading the Beam backend code and Google's pricing page,
and updating this page only where that re-check moved a claim.
Later that day the owner chose the direction in the options:
"Full backend,
Beam overflows to gcloud."
and then: "mvm should have a virtual provider that's local -> Beam -> gcloud."
That choice is recorded in
`doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`,
section "Google Cloud joins mvm behind the local machine and Beam".
What is done:
this page lists what the Beam backend does from its code and records,
compares each part with Compute Engine through `gcloud` 596.0.1,
records the project's read-only quota,
size,
image and network readings,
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
IAP throughput,
and real prices on an invoice are unmeasured.
No code was written by either study run,
and no issue was opened,
closed or changed.
The owner's later choice of the full-backend option is recorded in the decision file named here,
and the ranking at the end names it.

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
and cgroup I/O weight support in Ubuntu's current GCP kernel.
Against Beam's spot price of 0.0360 USD per hour for 4 vCPU and 8 GiB,
the least expensive fitting spot machine in `northamerica-northeast1` is `n4-highcpu-4` at 0.02964 USD per hour,
and the same machine in `us-central1` costs 0.091592 USD per hour.
Every other fitting 4 vCPU spot machine in both regions costs more than Beam's spot rate,
and several cost more than Beam's shared rate of 0.0880 USD per hour.
The project's global `CPUS_ALL_REGIONS` quota is 32 vCPU,
so it runs the same scale as Beam's 30-vCPU developer plan,
not the 200 vCPU regional ceiling.
A `gcloud` backend would need roughly the code of the existing cloud backends:
Hetzner has 21 production files and 5,604 lines,
Beam has 36 production files and 10,240 lines,
and OVHcloud has 43 production files and 13,514 lines.
A full `gcloud` backend should be expected to sit near Beam's or OVHcloud's size,
not Hetzner's,
because it must also carry quota handling,
IAP or address management,
disk or image templates,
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
and 0.2800 USD per hour on performance.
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
Beam machines also lack `/dev/kvm`,
a GPU,
a desktop session and any credential,
and the repository excludes Android emulator tests,
ZFS tests needing their own kernel,
graphics/display work and credential-using tests from Beam.

## What Compute Engine offers, read on 2026-12-19

The project is masked here as `bl...`.
The read-only commands were run in `bl...` with the default `gcloud` configuration
(the repeating run found no default region or zone set in `core`
for its session,
so every command named its region or zone),
and no instance,
disk,
snapshot,
custom image,
machine image or template was created or listed as present.

### Spot VMs and quota

Compute Engine Spot VMs are the latest version of preemptible VMs and use the Spot provisioning model
([spot VMs][spot],
[no runtime limit][spot-no-runtime]).
Compute Engine may preempt them at any time,
sends a preemption notice that can be 0 or 120 seconds,
then a best-effort shutdown period of up to 30 seconds,
and stops the VM to `TERMINATED` by default or deletes it when the termination action is `DELETE`
([shutdown period][spot-shutdown]).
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
The allocation quotas page adds that a project with no preemptible quota and none requested consumes standard quota,
and after preemptible quota is granted the resources can only consume preemptible quota and cannot revert
([quota preemption][quota-preempt]).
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
- regional `INSTANCES`:
  24 in both regions;
- regional `DISKS_TOTAL_GB`:
  4,096 in both regions;
- regional `SSD_TOTAL_GB`:
  500 in both regions;
- regional `SNAPSHOTS`:
  1,000 in both regions;
- global `IMAGES` and `MACHINE_IMAGES`:
  100 each;
- regional family and family-specific readings:
  `N4` 200 per region,
  `N2_CPUS` 200,
  `C3_CPUS` 24,
  `E2_CPUS` 24,
  `C2_CPUS` 8,
  `C2D_CPUS` 100,
  `N2D_CPUS` 16,
  `T2D_CPUS` 24 and `T2A_CPUS` 96.

Google explains that CPU quota is the total virtual CPUs in all VM instances in a region,
that both predefined and preemptible VMs consume it,
and that some projects also have a global `CPUs (All Regions)` quota measured as a sum across all regions
([CPU quota][quota-cpu],
[global quota][quota-global]).
E2 and N1 share a CPU quota pool,
and all other machine types have unique quota pools unless noted,
so a new machine series has its own family quota
([quota pools][quota-pools]).
The global 32-vCPU cap is the binding limit for concurrent machines:
eight 4-vCPU machines across both regions consume all 32 vCPU,
while the 200-vCPU regional reading never binds at this scale.
The project's family readings are high enough for N4 and C3 at four vCPUs per machine,
but a family not yet shown such as N4's dimensioned `CPUS_PER_VM_FAMILY` was confirmed from
`gcloud quotas info describe` as 200 vCPU per region.

A quota increase is requested in the Google Cloud console's IAM & Admin > Quotas & System Limits page,
with Edit and Submit request
([quota console][quota-console]).
The console requests are subject to review ([quota review][quota-review]),
and requesting adjustments needs the Quota Administrator role or the two quota update permissions
([quota roles][quota-roles]).
The Cloud Quotas API and `gcloud quotas` commands can also manage project quota.
No quota or IAM binding was changed in this run.

### Machine types and sizes

Compute Engine offers predefined machine families and series,
and a machine type fixes the vCPUs,
memory and other resources:
for example,
`n2-standard-4` gives 4 vCPUs and 16 GB of memory
([machine types][machine-n2]).
A VM can use a custom machine type for the N and E series in the general-purpose family,
with a 5% on-demand price premium over predefined types
([custom types][machine-custom],
[custom premium][machine-premium]).

`gcloud compute machine-types list` in both regions found these 4-vCPU types with at least 8 GiB:
`e2-standard-4` with 16 GiB,
`n2-standard-4` with 16 GiB,
`n4-highcpu-4` with 8 GiB and `n4-standard-4` with 16 GiB.
`c3-highcpu-4` with 4 vCPU and 8 GiB is in all four `us-central1` zones
and in `northamerica-northeast1-b` and `northamerica-northeast1-c`,
but it is not offered in `northamerica-northeast1-a`.
`c3-standard-4` with 16 GiB is in both regions.
So Compute Engine meets the 4-vCPU and 8-GiB floors with a predefined type in both regions,
and can match the memory more cheaply only by accepting 16 GiB,
except that custom N and E types can be made at other combinations with the premium.
The Beam backend's arbitrary vCPU and memory request therefore maps to a catalogue choice
or a custom machine type here,
not to an arbitrary pair at the same price.
The `gcloud compute instances create --help` of 596.0.1 lists no `--dry-run` flag,
so no dry-run of a create was offered or run.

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
Compute Engine's VM pricing page says Spot prices can change up to once every 30 days,
while the Spot pricing page says Spot prices are variable and can change up to once every day
([pricing notice][pricing-spot],
[Spot pricing][spot-pricing-how]);
the prices below are those the Spot pricing page showed on 2026-12-19.

With the region selected on the Spot VMs pricing page
([Spot pricing table][spot-pricing-table]),
the 4-vCPU spot prices read on 2026-12-19 were:

- `northamerica-northeast1`:
  `n4-highcpu-4` (4 vCPU,
  8 GiB) 0.02964 USD per hour;
  `n4-standard-4` (4 vCPU,
  16 GiB) 0.03512 USD per hour;
  `c3-highcpu-4` (4 vCPU,
  8 GiB) 0.04148 USD per hour;
  `c4-highcpu-4` (4 vCPU,
  8 GiB) 0.039808 USD per hour;
  `c4-standard-4` (4 vCPU,
  16 GiB) 0.046255 USD per hour;
  `e2-standard-4` (4 vCPU,
  16 GiB) 0.05756 USD per hour;
  `c4a-highcpu-4` (4 vCPU,
  8 GiB) 0.08436 USD per hour;
  `c4a-standard-4` (4 vCPU,
  16 GiB) 0.09996 USD per hour;
  `n2-standard-4` (4 vCPU,
  16 GiB) 0.106824 USD per hour.
- `us-central1`:
  `c3-highcpu-4` 0.057272 USD per hour;
  `e2-standard-4` 0.080424 USD per hour;
  `n4-highcpu-4` 0.091592 USD per hour;
  `c4-highcpu-4` 0.101816 USD per hour;
  `n4-standard-4` 0.108544 USD per hour;
  `c4a-standard-4` 0.107136 USD per hour;
  `n2-standard-4` 0.116512 USD per hour;
  `c4a-highcpu-4` 0.090368 USD per hour.

Against Beam's 0.0360 USD per hour spot rate for 4 vCPU and 8 GiB,
only `n4-highcpu-4` in `northamerica-northeast1` is cheaper at 0.02964 USD
(0.00636 USD less,
about 18% less),
and `n4-standard-4` there is 0.00088 USD less (about 2% less) with 16 GiB.
`c4-highcpu-4` there is 0.003808 USD more,
`c3-highcpu-4` there is 0.00548 USD more,
and `e2-standard-4` there is 0.02156 USD more.
In `us-central1`,
every fitting 4-vCPU machine costs more than Beam's spot rate:
the cheapest is `c3-highcpu-4` at 0.057272 USD,
0.021272 USD or about 59% more,
and `n4-highcpu-4` costs 0.091592 USD,
0.055592 USD or about 154% more.
Beam's shared rate of 0.0880 USD per hour is below every `us-central1` 4-vCPU machine
except `c3-highcpu-4` and `e2-standard-4`,
while in `northamerica-northeast1` most of the listed machines are below 0.0880 USD.
Disks,
images and external addresses are billed separately from these machine-hour figures,
and a persistent boot disk bills storage while the machine is stopped.
No on-demand price was read for a fallback comparison,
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

### Cgroup v2 I/O weight on the image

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
The kernel therefore has the options Beam's kernel lacks.
The remaining condition is whether the running image enables the `io` controller in the cgroup subtree
where the command runs;
that requires a booted VM probe and was not measured.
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
whether a persistent boot disk per worktree can replace Beam's template is therefore possible,
but it leaves a billed disk per worktree and requires a boot probe for time.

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
A `gcloud` backend therefore needs either a persistent boot disk per worktree or a custom image,
and must measure startup on a real VM before claiming Beam's timings.

### SSH and IAP without an external address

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
The project has the IAP API enabled,
but its firewall rules on 2026-12-19 were only the four default rules
(`default-allow-icmp`,
`default-allow-internal`,
`default-allow-rdp` and `default-allow-ssh`) and no rule allowed IAP's published source range;
OS Login was not set in project metadata.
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
The project's default subnets have `privateIpGoogleAccess` false,
so a `gcloud` backend that uses no external address needs Cloud NAT for GitHub and tool downloads,
or it must give each VM an ephemeral external address within the 8-address regional quota.
Either way it needs firewall and IAM setup,
and no such rule or quota was changed here.

## What an `mvm` `gcloud` backend would need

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
a new kind needs those answers plus a scan live-listing route and README/tests.

The new `src/backend/gcloud/` would need,
sized by the existing code:

- `config.ts` and a runner:
  the `gcloud` command and arguments,
  project,
  region and zone resolution,
  name validation,
  labels or name-prefix ownership,
  pinned rate table with its read date,
  TTL or idle handling,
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
  disks and quotas,
  and classify quota,
  capacity,
  zone exhaustion,
  name-taken and permission refusals so a create falls through only on capacity or shared-size refusal,
  waits on account quota,
  and never removes another caller's machine by name.
- create and quota wait:
  map vCPU and memory floors to a catalogue machine type or custom type,
  try spot first and then standard on capacity refusal,
  create with a service account disabled and scopes removed so the guest gets no project credential,
  choose external address or no address with IAP,
  set labels,
  handle SIGINT and SIGTERM,
  and remove a machine this create left on failure,
  deadline or error state.
  The current project has one Editor binding,
  so a guest must not receive a service account token.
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
  IAP or SSH through `gcloud compute ssh` with `--tunnel-through-iap`,
  command exit status and both streams,
  standard input forwarding,
  scp or compressed chunks through the tunnel,
  and the documented IAP bulk and one-hour limits.
  Unlike Beam,
  SSH can open an interactive shell,
  but it needs key management or OS Login and a firewall rule.
- clone and update:
  a source disk snapshot or machine image and a new instance,
  deleting temporary snapshots,
  refusing a clone size or keeping the source size,
  and an update that validates credentials and reports server-side images.
- sizes:
  `gcloud compute machine-types list` gives sizes but no prices;
  prices would need the Cloud Billing Catalog API or a pinned published-rate table with its read date,
  the way Beam pins its rates.
- `run-commit`:
  reuse or extract the Beam backend's commit preflight,
  checkout script,
  toolchain pins,
  work-needs inference,
  lock and result-pull logic,
  and replace the Beam template with a persistent boot disk or custom image.
  A persistent disk per worktree must be created from the Ubuntu image,
  kept with the instance when the VM is deleted,
  attached to the next fresh VM,
  and billed until removed.
  A machine image route must fit the six-per-hour creation and six-per-hour instance limits.
  The guest preparation itself can stay the same shell preparation.

The line counts measured in the package are:
Beam 36 production files and 10,240 lines,
OVHcloud 43 files and 13,514 lines,
and Hetzner 21 files and 5,604 lines,
excluding fixtures and tests.
A full `gcloud` backend needs every part above,
including the masking runner,
quota wait,
IAP transfer,
disk or image template,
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
disk template and cleanup path.
Stand-ins and unit tests like Beam's `fixture.beam-cli-stand-in.ts` and `fixture.beam-world.ts` would also be needed;
the real provider writes were not tested.

## What was read and what remains unmeasured

The repeating run re-ran the quota,
machine-type,
image,
service and firewall readings
and re-read the Spot pricing page:
the quotas were unchanged (200 regional `CPUS`,
0 `PREEMPTIBLE_CPUS`,
32 global `CPUS_ALL_REGIONS`,
8 `IN_USE_ADDRESSES` in each region),
the current `ubuntu-2404-lts-amd64` image was still the 2026-12-17 Noble image,
the enabled APIs still included Compute Engine and IAP,
the firewall still held only the four default rules,
and the project IAM policy still held one member with the Editor role
(roles only were read,
no member was recorded).
The original read-only checks were:
`gcloud version` (596.0.1,
core 2026.12.17);
`gcloud compute regions describe` for `us-central1` and `northamerica-northeast1`;
`gcloud compute project-info describe`;
`gcloud quotas info describe` for the CPU,
global and family quotas;
`gcloud compute zones list`;
`gcloud compute machine-types list` in both regions and all their zones;
`gcloud compute images list` from `ubuntu-os-cloud`;
`gcloud compute instances list`,
`disks list`,
`snapshots list`,
`images list`,
`machine-images list` and `instance-templates list`;
`gcloud compute firewall-rules list`;
`gcloud compute networks list` and `networks subnets list`;
`gcloud services list --enabled`;
`gcloud compute machine-types describe`;
and the public pricing pages.
The current public Ubuntu image listing was read from `gcloud compute images list --project=ubuntu-os-cloud`.
The kernel configuration was read from a downloaded Ubuntu Noble `linux-headers-7.0.0-1021-gcp` package.
No VM was created,
started,
stopped or deleted,
no quota or IAM was changed,
and no firewall rule was added.

Still unmeasured:
real Compute Engine instance startup and SSH readiness time;
whether `io.weight` is present in a fresh Compute Engine Ubuntu guest and whether a scope exposes it;
whether `/dev/kvm` works in a nested-virtualization VM;
actual IAP throughput for push and pull;
invoice totals for spot,
standard,
disk,
IP and network;
and whether a real create succeeds against the project quotas and spot capacity.
The pricing comparison is published spot rates excluding tax,
not a billed run.
No Compute Engine machine was created to verify any of these.

## Options

### One: add a full `gcloud` backend to `mvm`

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
using spot VMs first and standard VMs on capacity refusal,
a persistent boot disk per worktree or custom image for the template,
IAP or external addresses with Cloud NAT,
quota waiting,
and a pinned price table.

Pros:
all Beam work has a Compute Engine counterpart in the same CLI and MCP contract;
`northamerica-northeast1` `n4-highcpu-4` spot is cheaper than Beam spot for the 4-vCPU and 8-GiB size;
nested virtualization adds KVM capability Beam lacks;
Ubuntu's GCP kernel has the cgroup I/O cost options Beam lacks;
the global 32-vCPU quota is about Beam's 30-vCPU plan;
the existing Beam `run-commit` preparation can be reused.

Cons:
requires the largest code change,
near Beam or OVHcloud size;
needs firewall,
IAM and Cloud NAT or external address setup;
`us-central1` prices are above Beam spot and many machines are above Beam shared;
the one-minute billing minimum penalizes short runs;
no free template equivalent,
so a persistent disk bills while idle and a machine image is rate-limited to six per hour;
IAP is not for bulk transfer and disconnects after an hour of inactivity;
the guest service account must be excluded to keep credentials off the machine;
startup,
cgroup I/O weight and pricing need a real measurement before relying on them.

### Two: add only a `gcloud` `run-commit` path

Extract the Beam `run-commit` preflight,
checkout script and toolchain preparation,
and add a narrower Compute Engine runner that creates a machine,
mounts or attaches a worktree disk template,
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
disk or image template and cleanup code;
two providers remain;
a generic MCP or CLI caller still cannot use Compute Engine.

### Three: use Compute Engine only for the gap Beam cannot do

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

### Four: keep Beam and add no `gcloud` backend

Leave the rented runner as Beam,
and record that Compute Engine can do most of the work only after a comparable code and project setup.

Pros:
no new code,
no new IAM,
firewall,
NAT or quota change;
keeps the cheaper Beam spot rates in both checked regions except Montreal N4,
and keeps Beam's free template and quick warm boot.
The owner's 2026-12-19 choice supersedes staying on Beam alone:
"Full backend,
Beam overflows to gcloud."

Cons:
does not answer a later need for nested virtualization or an alternative provider;
the 30-vCPU account ceiling remains;
Beam's kernel still gives no disk weight;
nothing checks whether Compute Engine's real startup and I/O weight are better.

Ranking:
one > two > three > four.
One ranks first also because the owner chose it on 2026-12-19:
"Full backend,
Beam overflows to gcloud."
and the overflow form is a virtual provider that tries the local machine,
then Beam,
then Google Cloud.
One ranks above two because only the full backend substitutes every Beam operation,
including the wrapper gate's create,
exec,
push,
pull and destroy,
while two still leaves those on Beam.
Two ranks above three because it moves the repository's real heavy `run-commit` work to Compute Engine,
whereas three only adds a capability for a narrower class of jobs.
Three ranks above four because it adds nested virtualization that Beam cannot provide at all,
while four leaves that gap open;
four is last for substitution because it leaves the answer to the owner's question as only this page.
Every option's cost is stated in its cons,
not used to rank it,
because effort to build is a cost and not a different job.

## One line for each issue

- No GitHub issue number or subject is named in this brief,
  and no issue was opened,
  closed or changed.
  `doc/handover/questions-for-the-owner.md` and `package/mvm/cli/README.md`
  hold no open question about substituting Compute Engine or `gcloud` for Beam,
  because the owner answered it on 2026-12-19
  ("Full backend,
  Beam overflows to gcloud."),
  recorded in `doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`. 

[spot]: https://cloud.google.com/compute/docs/instances/spot?hl=en#:~:text=Spot%20VMs%20are%20the%20latest%20version%20of%20preemptible%20VMs
[spot-no-runtime]: https://cloud.google.com/compute/docs/instances/spot?hl=en#:~:text=Spot%20VMs%20don%27t%20have%20a%20minimum%20or%20maximum%20runtime
[spot-shutdown]: https://cloud.google.com/compute/docs/instances/spot?hl=en#:~:text=The%20shutdown%20period%20for%20Spot%20VMs%20is%20best%20effort%20and%20up%20to%2030%20seconds
[spot-quota]: https://cloud.google.com/compute/docs/instances/spot?hl=en#:~:text=In%20regions%20where%20you%20don%27t%20have%20preemptible%20quota
[spot-limits]: https://cloud.google.com/compute/docs/instances/spot?hl=en#:~:text=Spot%20VMs%20don%27t%20support%20the%20following%20machines
[quota-cpu]: https://docs.cloud.google.com/compute/quotas?hl=en#:~:text=CPU%20quota%20is%20the%20total%20number%20of%20virtual%20CPUs%20across%20all%20of%20your%20VM%20instances%20in%20a%20region
[quota-global]: https://docs.cloud.google.com/compute/quotas?hl=en#:~:text=some%20new%20accounts%20and%20projects%20also%20have%20a%20global
[quota-pools]: https://docs.cloud.google.com/compute/quotas?hl=en#:~:text=E2%20and%20N1%20machine%20types%20share%20a%20CPU%20quota%20pool
[quota-preempt]: https://docs.cloud.google.com/compute/quotas?hl=en#:~:text=If%20your%20project%20does%20not%20have%20preemptible%20quota
[quota-console]: https://cloud.google.com/docs/quotas/view-manage?hl=en#:~:text=In%20the%20Google%20Cloud%20console%2C%20go%20to%20the%20IAM%20%26%20Admin%20%3E%20Quotas%20%26%20System%20Limits%20page
[quota-review]: https://cloud.google.com/docs/quotas/view-manage?hl=en#:~:text=Cloud%20Quotas%20adjustment%20requests%20are%20subject%20to%20review
[quota-roles]: https://cloud.google.com/docs/quotas/view-manage?hl=en#:~:text=To%20get%20the%20permissions%20that%20you%20need%20to%20request%20quota%20adjustments%2C%20ask%20your%20administrator%20to%20grant%20you%20the%20following%20IAM%20roles
[machine-n2]: https://cloud.google.com/compute/docs/machine-resource?hl=en#:~:text=n2-standard-4%20machine%20type%20creates%20a%20VM%20with%204%20vCPUs%20and%2016%20GB%20of%20memory
[machine-custom]: https://cloud.google.com/compute/docs/machine-resource?hl=en#:~:text=you%20can%20create%20a%20VM%20instance%20with%20a%20custom%20machine%20type%20for%20the%20N%20and%20E%20machine%20series
[machine-premium]: https://cloud.google.com/compute/docs/machine-resource?hl=en#:~:text=The%20on-demand%20prices%20for%20custom%20machine%20types%20include%20a%205%25%20premium
[pricing-min]: https://cloud.google.com/compute/vm-instance-pricing?hl=en#:~:text=All%20vCPUs%2C%20GPUs%2C%20and%20GB%20of%20memory%20are%20charged%20a%20minimum%20of%201%20minute
[pricing-second]: https://cloud.google.com/compute/vm-instance-pricing?hl=en#:~:text=After%201%20minute%2C%20instances%20are%20charged%20in%201%20second%20increments
[pricing-exclude]: https://cloud.google.com/compute/vm-instance-pricing?hl=en#:~:text=This%20page%20does%20not%20cover%20pricing%20for%20any%20disk%20and%20images%2C%20networking
[pricing-spot]: https://cloud.google.com/compute/vm-instance-pricing?hl=en#:~:text=Spot%20prices%20can%20change%20up%20to%20once%20every%2030%20days
[spot-pricing-how]: https://cloud.google.com/spot-vms/pricing?hl=en#:~:text=Spot%20prices%20are%20variable%20and%20can%20change%20up%20to%20once%20every%20day
[spot-pricing-table]: https://cloud.google.com/spot-vms/pricing?hl=en#:~:text=Current%20Spot%20pricing%20%28USD%29
[nested]: https://cloud.google.com/compute/docs/instances/nested-virtualization/overview?hl=en#:~:text=To%20support%20nested%20virtualization%2C%20Compute%20Engine%20adds
[nested-restrict]: https://cloud.google.com/compute/docs/instances/nested-virtualization/overview?hl=en#:~:text=You%20can%27t%20use%20the%20following%20VMs
[nested-kvm]: https://cloud.google.com/compute/docs/instances/nested-virtualization/overview?hl=en#:~:text=The%20only%20hypervisor%20supported%20in%20an%20L1%20VM%20is%20Linux%20KVM
[nested-perf]: https://cloud.google.com/compute/docs/instances/nested-virtualization/overview?hl=en#:~:text=nested%20VMs%20might%20experience%20a%2010%25%20or%20greater%20decrease
[nested-flag]: https://cloud.google.com/compute/docs/instances/nested-virtualization/enabling?hl=en#:~:text=--enable-nested-virtualization
[nested-check]: https://cloud.google.com/compute/docs/instances/nested-virtualization/enabling?hl=en#:~:text=Any%20response%20other%20than%200%20confirms%20that%20nested%20virtualization%20is%20enabled
[iap-intro]: https://cloud.google.com/iap/docs/using-tcp-forwarding?hl=en#:~:text=IAP%20TCP%20forwarding%20lets%20you%20establish%20an%20encrypted%20tunnel
[iap-firewall]: https://cloud.google.com/iap/docs/using-tcp-forwarding?hl=en#:~:text=allows%20ingress%20traffic%20from%20the%20IP%20range
[iap-roles]: https://cloud.google.com/iap/docs/using-tcp-forwarding?hl=en#:~:text=IAP-secured%20Tunnel%20User%20%28roles%2Fiap.tunnelResourceAccessor%29
[iap-bulk]: https://cloud.google.com/iap/docs/using-tcp-forwarding?hl=en#:~:text=IAP%27s%20TCP%20forwarding%20feature%20isn%27t%20intended%20for%20bulk%20transfer%20of%20data
[iap-hour]: https://cloud.google.com/iap/docs/using-tcp-forwarding?hl=en#:~:text=IAP%20automatically%20disconnects%20sessions%20after%20one%20hour%20of%20inactivity
[nat-no-result]: https://cloud.google.com/nat/docs/gce-example?hl=en#:~:text=You%20should%20get%20no%20result
[nat-step6]: https://cloud.google.com/nat/docs/gce-example?hl=en#:~:text=Step%206%3A%20Create%20a%20NAT%20configuration%20using%20Cloud%20Router
[images-custom]: https://cloud.google.com/compute/docs/images?hl=en#:~:text=Create%20custom%20images%20from%20the%20boot%20disks%20of%20your%20existing%20Compute%20Engine%20instances
[images-cost]: https://cloud.google.com/compute/docs/images?hl=en#:~:text=For%20custom%20OS%20images%2C%20you%20also%20incur%20an%20image%20storage%20charge
[os-ubuntu]: https://cloud.google.com/compute/docs/images/os-details?hl=en#:~:text=ubuntu-2404-lts-amd64
[image-bake-benefit]: https://cloud.google.com/compute/docs/images/image-management-best-practices?hl=en#:~:text=Shorter%20time%20from%20boot%20to%20application%20readiness
[machine-images]: https://cloud.google.com/compute/docs/machine-images/create-machine-images?hl=en#:~:text=Use%20a%20machine%20image%20to%20store%20all%20the%20configuration%2C%20metadata%2C%20permissions%2C%20and%20data%20from%20multiple%20disks%20for%20a%20Compute%20Engine%20instance
[machine-images-limit]: https://cloud.google.com/compute/docs/machine-images/create-machine-images?hl=en#:~:text=You%20can%20create%20a%20machine%20image%20of%20a%20specific%20instance%20at%20most%206%20times%20every%2060%20minutes
[machine-images-instances-limit]: https://cloud.google.com/compute/docs/machine-images/create-instance-from-machine-image?hl=en#:~:text=You%20can%20create%20at%20most%206%20instances%20from%20a%20source%20machine%20image%20in%2060%20minutes
[gcloud-run]: https://cloud.google.com/sdk/gcloud/reference/compute/instances/create?hl=en#:~:text=When%20an%20instance%20is%20in%20RUNNING%20state%20and%20the%20system%20begins%20to%20boot
[gcloud-flags]: https://cloud.google.com/sdk/gcloud/reference/compute/instances/create?hl=en#:~:text=--no-boot-disk-auto-delete
[cgroup-weight]: https://docs.kernel.org/admin-guide/cgroup-v2.html#:~:text=A%20read-write%20flat-keyed%20file%20which%20exists%20on%20non-root%20cgroups
[cgroup-iocost]: https://docs.kernel.org/admin-guide/cgroup-v2.html#:~:text=This%20file%20configures%20the%20cost%20model%20of%20the%20IO%20cost%20model%20based
[ubuntu-gcp-headers]: http://archive.ubuntu.com/ubuntu/pool/main/l/linux-gcp-7.0/linux-headers-7.0.0-1021-gcp_7.0.0-1021.23~24.04.1_amd64.deb
