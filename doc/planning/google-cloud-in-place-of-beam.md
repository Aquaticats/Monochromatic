# Google Cloud in place of Beam

Status:
unapproved and non-final.
A Pi run wrote this page on 2026-12-19,
in a trial comparing two models on the same brief,
with no owner acceptance cited.
What is done:
this page lists what Beam does for this repository from the code,
checks each item against Google Cloud documentation read on 2026-12-19,
measures the signed-in `gcloud` project read-only,
and prices the default size on both providers.
What is checked:
the Beam backend source in `package/mvm/cli/src/backend/beam/`,
the package README and its `doc/` records,
`gcloud` 596.0.1 read-only commands named in "What was measured",
Google's current pages linked at each claim,
and the Cloud Billing Catalog prices read through the public pricing API on 2026-12-19.
What is open:
that page's ranking is a recommendation,
not an adoption;
whether a Spot VM in this project draws standard quota (the documentation says it does when no preemptible quota is granted,
and this run created nothing,
so no invocation proved it);
whether the Ubuntu 24.04 image Google publishes carries a kernel with `io.weight` support;
and how long a machine takes from create request to a ready shell,
which no page this run read states and no machine this run made measured.

The owner asked on 2026-12-19 whether `gcloud` can substitute Beam.
A decision of 2026-12-16 stands and this page does not move it:
"Everything should be able to run on Beam,
that's the entire point"
([`doc/decision/ovh-kubernetes-for-jobs-and-prebuilt-component-releases.md`](../decision/ovh-kubernetes-for-jobs-and-prebuilt-component-releases.md)).
No record in `doc/decision/`,
`doc/handover/questions-for-the-owner.md`,
or `package/mvm/cli/README.md` names Google Cloud as an accepted replacement.
A search for Google Cloud,
`gcloud`,
and Compute Engine across `doc/` found only an unrelated Depot record,
a sizing note,
and a troubleshooting record for `gcloud init`.
This page therefore answers substitution as a question,
and leaves the standing decision where it is.

## Answer

Google Cloud Compute Engine can do almost every job Beam does here,
through the `gcloud` command,
with three qualifications that decide the ranking at the end.

- The project's global CPU quota is 32 vCPUs today,
  so at the default size of 4 vCPUs the project holds eight machines at once,
  across both measured regions combined,
  until Google raises that quota.
- For the same 4 vCPUs and 8 GiB,
  a spot machine on Google Cloud costs about one and a half to three times Beam's spot price,
  before disk,
  and an uninterrupted machine costs about one and a third to twice Beam's shared price.
- A prepared template exists,
  as a machine image,
  but Google limits creating instances from one machine image to six in sixty minutes,
  and a machine image cannot be changed,
  so the per-worktree warm template `run-commit` relies on needs a different update shape.

In exchange,
Google Cloud gives three things Beam does not:
nested virtualization on the machine families named in "Nested virtualization",
a guest kernel of our choosing,
which is the only route to a real disk weight,
and an interactive shell over SSH,
which Beam's backend refuses because its machines carry no SSH service.

## What Beam does for us

Every item in this list is from [`package/mvm/cli/README.md`](../../package/mvm/cli/README.md),
its `doc/` records,
and `package/mvm/cli/src/backend/beam/`,
read on this run.

- Machines are made at the vCPUs and memory asked for,
  with no fixed server types:
  `--server-type` is refused because Beam has none to name,
  and `--location` is refused because Beam places machines itself.
- A create asks for spot first,
  then shared,
  then performance:
  a capacity refusal moves to the next tier,
  Beam's refusal of the size on shared moves to performance,
  and any other refusal asks for no dearer tier.
- Beam bills by the millisecond at published per-tier rates read on 2026-12-15,
  held in `package/mvm/cli/src/backend/beam/config.ts`:
  spot at 0.0063 USD per vCPU-hour and 0.00135 USD per GiB-hour,
  shared at 0.011 and 0.0055,
  performance at 0.05 and 0.01.
- Beam's account processor limit counts running vCPUs across every tier,
  sandbox,
  and serverless app,
  and paused machines do not count:
  a refusal of that limit waits and retries the same request on the same tier,
  which `mvm create`,
  `mvm run`,
  and `mvm run-commit` bound with `--quota-wait-seconds`.
- A machine with neither number written gets the floors of 4 vCPUs and 8 GiB,
  from `package/mvm/cli/src/backend/size-request.ts`,
  the same floors on every backend.
- Every machine carries an idle limit,
  fifteen minutes by default,
  after which Beam pauses it with its memory,
  processes,
  and files intact,
  at no compute charge,
  and wakes it for the next `mvm exec`,
  `mvm push`,
  or `mvm pull`.
- The default image is Beam's pinned Ubuntu 24.04,
  and every create carries `--no-ssh` and `--no-desktop`.
- No SSH client is needed,
  and no SSH service exists on the machine:
  `mvm exec` runs through `beam vm exec --json`,
  which returns the guest command's exit code and both streams separately,
  and `mvm --backend beam shell` is refused.
- Files move through `mvm push` and `mvm pull` over that exec channel:
  a large push sends compressed gzip ranges in parallel calls,
  and a pull reads gzip-compressed chunks.
- `run-commit` runs one command line in a checkout of a pushed commit on a fresh machine,
  refuses a dirty worktree and a commit the remote does not hold,
  streams output,
  returns the guest exit code,
  brings named files back with `--pull`,
  and destroys the machine on success,
  failure,
  or signal.
- Between runs,
  a per-worktree Beam template holds the pinned toolchain,
  the checkout,
  and its ignored build folders,
  so later runs boot from it and replace it with the run's root before destroying the machine.
- The toolchain preparation installs releases pinned in `chromapm.lock.json` and checked against their recorded digests:
  Node,
  pnpm,
  Pants,
  the static podman release,
  the repository linter,
  the JDK and Android SDK where the command needs them,
  the Rust toolchain,
  and `cargo-nextest`.
- Cleanup is a verified removal:
  a destroy returns only after two listing reads find the machine gone,
  and a failed,
  refused,
  interrupted,
  or error-state create removes the machine it made,
  except a refusal that the name already exists.
- The guest script carries no disk weight,
  because Beam's kernel 6.18.64 exposes no `io.weight` file and no iocost or BFQ scheduler:
  [`package/mvm/cli/doc/what-disk-weight-a-beam-machines-work-carries.md`](../../package/mvm/cli/doc/what-disk-weight-a-beam-machines-work-carries.md)
  records that probe.
- An Android emulator cannot start on Beam,
  because Beam machines offer no KVM.
- The backend reads only a machine's name,
  state,
  vCPUs,
  memory,
  and tier from Beam's JSON,
  and masks addresses,
  identifiers,
  UUIDs,
  and links in provider words it repeats,
  so no credential,
  address,
  or account name reaches `mvm` output.

## What was measured

All measurements in this section are read-only `gcloud` invocations on 2026-12-19,
in the project the coordinating session measured at 17:40 that day,
named here by its two-letter prefix `bl` only.
No machine,
disk,
image,
firewall rule,
quota,
or IAM change was made.
The `gcloud` version is 596.0.1,
matching the coordinating session's reading.
The Compute Engine API is enabled in the project,
a project is set,
and the account is signed in,
as that session measured.

Regional quotas,
from `gcloud compute regions describe`,
identical in `us-central1` and `northamerica-northeast1`:

- `CPUS` limit 200,
  usage 0.
- `PREEMPTIBLE_CPUS` limit 0,
  usage 0.
- `IN_USE_ADDRESSES` limit 8,
  usage 0.
- `INSTANCES` limit 24,
  usage 0.

Family CPU pools in the same two regions differ,
which matters in "Quotas":
`N2_CPUS` 200,
`E2_CPUS` 24,
`C2D_CPUS` 100,
`C3_CPUS` 24,
`N2D_CPUS` 16,
`T2D_CPUS` 24,
with usage 0 on each.

The global quota,
from `gcloud compute project-info describe`,
is `CPUS_ALL_REGIONS` limit 32,
usage 0.
No quota metric with `SPOT` in its name appears in the regional or global listings.
The Ubuntu 24.04 LTS amd64 image family exists in the `ubuntu-os-cloud` project,
and its newest member on 2026-12-19 carries a creation timestamp of 2026-12-17.
The machine types `n2-standard-4`,
`e2-standard-4`,
`c3-standard-4`,
and `n2-standard-2` describe successfully in zones of both regions,
and the custom types `n2-custom-4-8192`,
`e2-custom-4-8192`,
and `n2-custom-8-16384` describe successfully in `us-central1-a` and `northamerica-northeast1-a`.

One read-only probe did not run:
`gcloud compute instances create` in version 596.0.1 offers no `--dry-run` flag,
so a create request cannot be validated without making the instance,
which this brief forbids.
This run therefore proves no machine type,
quota pool,
or startup time by invocation;
each such claim in this page rests on Google's documentation,
named as such at the claim.

## Spot capacity and the fallback to a machine that cannot be interrupted

Google's equivalent of Beam's spot tier is a Spot VM,
a VM on the spot provisioning model,
bought from excess capacity at up to ninety-one percent off the standard price,
which Compute Engine may preempt at any time
([passage](https://docs.cloud.google.com/compute/docs/instances/spot#:~:text=Spot%20VMs%20are%20excess%20Compute%20Engine%20capacity)).

Preemption gives the guest a best-effort thirty seconds to shut down,
after an optional dedicated notice of one hundred twenty seconds,
and then stops the VM by default or deletes it when the instance's termination action says DELETE
([passage](https://docs.cloud.google.com/compute/docs/instances/spot#:~:text=The%20shutdown%20period%20for%20Spot%20VMs%20is%20best%20effort%20and%20up%20to%2030%20seconds)).
Beam's spot machines may likewise be preempted with thirty seconds' notice,
so the interruption shape matches,
and a `DELETE` termination action matches `run-commit`'s destroy-at-end rule.

A Spot VM preempted within its first minute is not billed for the VM,
which matches nothing Beam states and is a small gain
([passage](https://docs.cloud.google.com/compute/docs/instances/spot#:~:text=If%20Compute%20Engine%20preempts%20Spot%20VMs%20less%20than%20one%20minute%20after%20they%20are%20created)).

The fallback differs from Beam's in mechanism.
Beam tries the next tier with a new create request for the same size.
Google Cloud has one uninterrupted model,
the standard provisioning model,
and a Spot VM cannot live-migrate into one while running,
so a fallback is a fresh standard instance,
sized and imaged again by the caller,
not a tier change on a standing machine
([passage](https://docs.cloud.google.com/compute/docs/instances/spot#:~:text=Spot%20VMs%20can%27t%20live%20migrate%20to%20become%20standard%20VMs)).
Spot VMs are excluded from the Compute Engine SLA,
as Beam's spot tier offers no stated service level either
([passage](https://docs.cloud.google.com/compute/docs/instances/spot#:~:text=Spot%20VMs%20are%20not%20covered%20by%20any%20Service%20Level%20Agreement)).

Google also offers a third model,
flexible start,
whose instance runs at least ten minutes and at most seven days
and cannot be stopped or recreated while it runs.
That shape does not fit an ephemeral `run-commit` machine,
which must be stoppable and deletable on demand,
so this page does not count it as a Beam substitute.

## Quotas, and what a Spot VM draws when `PREEMPTIBLE_CPUS` is 0

This is the question the measured `PREEMPTIBLE_CPUS` limit of 0 raises,
and Google's documentation answers it in two places that agree.

[Google's Spot VM page](https://docs.cloud.google.com/compute/docs/instances/spot#:~:text=In%20regions%20where%20you%20don%27t%20have%20preemptible%20quota%2C%20you%20can%20use%20standard%20quota%20to%20launch%20Spot%20VMs)
says that in a region without preemptible quota,
a Spot VM launches on standard quota.
[Google's provisioning models page](https://docs.cloud.google.com/compute/docs/instances/provisioning-models#:~:text=If%20your%20project%20lacks%20preemptible%20quota%2C%20it%20consumes%20standard%20quota)
says the same in its model comparison.

A limit of 0 is no preemptible quota granted,
so on the documentation a Spot VM in `us-central1` or `northamerica-northeast1` in project `bl`
draws the standard quotas:
the machine family's CPU pool for the region,
and the global `CPUS_ALL_REGIONS` pool.
This run did not prove that by creating a machine,
and no `--dry-run` exists to prove it without one,
so the claim rests on the producer's documentation alone,
which is the strongest evidence available under the brief's read-only rule.

Two consequences follow from the same passages.

- Requesting preemptible quota is a one-way switch:
  once Google grants it in a region,
  every Spot VM there counts against the preemptible quota,
  and standard VMs keep counting against standard quota
  ([passage](https://docs.cloud.google.com/compute/docs/instances/spot#:~:text=all%20Spot%20VMs%20in%20that%20region%20count%20against%20that%20quota)).
  A backend must never request that quota as a side effect,
  and a person who requests it later changes which pool Spot draws from,
  so the backend should read the regional quotas at create time rather than assume today's answer.
- The binding limit today is the global one.
  Google documents `CPUS (All Regions)` as the sum of vCPUs in all regions,
  and works the same example this project measures:
  forty-eight vCPUs free in one region with thirty-two global leaves thirty-two launchable
  ([passage](https://cloud.google.com/compute/resource-usage#:~:text=CPUs%20(All%20Regions)%20quota%20that%20applies%20to%20all%20regions%20and%20is%20measured%20as%20the%20sum%20of%20your%20vCPUs%20in%20all%20regions)).
  At 4 vCPUs a machine,
  project `bl` runs eight default machines at once,
  in either region or split across both,
  until the global quota rises.
  The regional `CPUS` limit of 200 never binds first.
  Family pools bind before the regional pool for most families:
  an E2 machine draws on `E2_CPUS` at 24 per region,
  a C3 machine on `C3_CPUS` at 24,
  while N2 draws on `N2_CPUS` at 200.
  The `INSTANCES` limit of 24 per region caps machine count,
  running or stopped,
  independently of CPUs
  ([passage](https://cloud.google.com/compute/resource-usage#:~:text=limits%20the%20number%20of%20instances%20that%20can%20exist%20in%20a%20region)).

Raising `CPUS_ALL_REGIONS` is a quota adjustment request.
Google's quota documentation gives the path:
a Quota Administrator role on the project,
the Quotas & System Limits page,
select the quota,
Edit,
enter the new value with a description,
and submit,
and the request is subject to review,
answered by email
([passage](https://docs.cloud.google.com/docs/quotas/view-manage#:~:text=Cloud%20Quotas%20adjustment%20requests%20are%20subject%20to%20review)).
Where the console cannot take the request,
Google directs the asker to Cloud Customer Care
([passage](https://docs.cloud.google.com/docs/quotas/view-manage#:~:text=If%20you%20find%20that%20you%20can%27t%20request%20an%20adjustment%20from%20the%20console%2C%20request%20the%20increase%20from%20Cloud%20Customer%20Care)).
This run changed no quota,
as the brief requires,
so the time an increase takes,
and whether project `bl` would be granted one,
are unverified here.
The backend's quota-wait behaviour would also differ from Beam's:
Google refuses a create that exceeds a quota with an API error naming the exhausted quota,
rather than a tier refusal,
so waiting means retrying the create,
or trying another zone,
region,
or family,
until the caller's deadline,
which is implementable in the same shape as Beam's `--quota-wait-seconds` wait.

## Sizes and machine types

Beam makes a machine at exactly the vCPUs and memory asked for.
Google Cloud predefined types fix the pair:
`n2-standard-4` is 4 vCPUs and 16 GiB,
`e2-standard-4` is 4 vCPUs and 16 GiB,
`n2-standard-2` is 2 vCPUs and 8 GiB,
so no predefined type is the default 4 vCPUs and 8 GiB.
Custom machine types close that gap:
a caller sets the vCPU count and the memory,
as `n2-custom-4-8192` names 4 vCPUs and 8192 MB,
which this run's read-only describe accepted in both regions
([passage](https://docs.cloud.google.com/compute/docs/instances/creating-instance-with-custom-machine-type#:~:text=you%20can%20create%20a%20VM%20instance%20with%20a%20custom%20number%20of%20vCPUs%20and%20amount%20of%20memory)).

Custom types carry limits a backend must refuse against,
instead of passing numbers through:

- Custom types exist only on the N4,
  N4D,
  N4A,
  N2,
  N2D,
  E2,
  and N1 series,
  plus G2 with a GPU.
- N2 allows multiples of 2 vCPUs up to 32,
  memory from 0.5 to 8 GiB per vCPU,
  in 256 MB steps.
- E2 allows multiples of 2 vCPUs up to 32,
  memory from 0.5 to 8 GiB per vCPU,
  and no extended memory beyond that maximum.
- A 1 vCPU custom machine on N2 or E2 cannot be asked for,
  where Beam takes `--cpu 1` today,
  so a `gcloud` backend maps a 1 vCPU request to a predefined shared-core type or to the 2 vCPU minimum,
  and says which it did.
- Custom types cost five percent over the corresponding predefined on-demand prices
  ([passage](https://docs.cloud.google.com/compute/docs/instances/creating-instance-with-custom-machine-type#:~:text=The%20on-demand%20prices%20for%20custom%20machine%20types%20include%20a%205%25%20premium)).

Run-commit sizes beyond the default also fit custom types:
an 8 vCPU,
16 GiB request is `n2-custom-8-16384` or `e2-custom-8-16384`,
both describable in the measured zones.
The backend therefore keeps Beam's arbitrary sizing within Google's grid,
and refuses or rounds the sizes the grid rejects,
naming the grid rule in the refusal.

Place differs too.
Beam places a machine itself and refuses `--location`.
Google Cloud places a machine only where the caller puts it:
a zone inside a region,
with quota,
family pools,
and spot availability all varying by zone.
A `gcloud` backend must therefore choose,
or be told,
a region and zone,
and `--location` becomes a real option it honours,
where the Beam backend refuses the same word.

## Billing and prices

Billing granularity differs by a factor that matters for short runs.
Beam bills by the millisecond.
Google Cloud charges a one-minute minimum for vCPU and memory,
then per second
([passage](https://cloud.google.com/compute/vm-instance-pricing#:~:text=vCPUs%2C%20GPUs%2C%20and%20gigabytes%20of%20memory%20have%20a%20minimum%20charge%20of%201%20minute),
[passage](https://cloud.google.com/compute/vm-instance-pricing#:~:text=After%20the%20first%20minute%2C%20instances%20are%20billed%20in%201%20second%20increments)).
For `run-commit`,
whose machine overhead on Beam already runs to tens of seconds,
a one-minute floor is invisible next to the run itself;
for a two-second `mvm run` probe it is the whole charge either way.

Prices in this section are USD per hour,
excluding tax,
read on 2026-12-19 from Google's Cloud Billing Catalog pricing API,
which composes each machine type from a per-vCPU-hour SKU and a per-GiB-hour SKU.
Spot prices change,
at most once in thirty days by Google's pricing page
([passage](https://cloud.google.com/spot-vms/pricing#:~:text=The%20current%20Spot%20pricing)),
so these figures are a dated reading,
exactly as Beam's rates in `config.ts` carry their read date.
On-demand SKUs for `us-central1` are catalogued as running in the Americas,
and their composed `n2-standard-4` total of 0.1942 matches Google's `us-central1` pricing-page row for that type.

For the default size,
4 vCPUs and 8 GiB exactly,
as a custom type:

- Beam spot:
  **0.0360**.
- Beam shared:
  **0.0880**.
- Beam performance:
  **0.2800**.
- Google E2 custom,
  spot,
  `us-central1`:
  **0.0697**.
- Google E2 custom,
  spot,
  `northamerica-northeast1`:
  **0.0498**.
- Google N2 custom,
  spot,
  `us-central1`:
  **0.1010**.
- Google N2 custom,
  spot,
  `northamerica-northeast1`:
  **0.0926**.
- Google E2 custom,
  standard,
  `us-central1`:
  **0.1162**.
- Google E2 custom,
  standard,
  `northamerica-northeast1`:
  **0.1279**.
- Google N2 custom,
  standard,
  `us-central1`:
  **0.1684**.
- Google N2 custom,
  standard,
  `northamerica-northeast1`:
  **0.1853**.

For the nearest predefined type,
4 vCPUs and 16 GiB,
double Beam's memory:

- Google `e2-standard-4`,
  spot:
  0.0804 in `us-central1`,
  0.0576 in `northamerica-northeast1`.
- Google `n2-standard-4`,
  spot:
  0.1165 in `us-central1`,
  0.1068 in `northamerica-northeast1`.
- Google `n2-standard-4`,
  standard:
  0.1942 in `us-central1`,
  0.2138 in `northamerica-northeast1`.

Read against Beam's spot price for the exact size,
the cheapest Google shape costs about 1.4 times Beam spot in `northamerica-northeast1` (E2 custom)
and about 1.9 times in `us-central1`,
while the N2 custom shape that also supports nested virtualization costs about 2.6 to 2.8 times.
Read against Beam's tiers,
Google's standard E2 custom at 0.1162 sits between Beam shared (0.0880) and Beam performance (0.2800),
and Google's standard N2 custom at 0.1684 does the same.

Three charges are excluded from every figure in this section,
and a backend's printed hour must name them the way the OVH backend names its whole hour:

- The boot disk.
  Google bills persistent disks by size and type per time unit,
  separately from the machine,
  where Beam's published rates state CPU and memory only and state no disk line either.
  A backend that boots from a machine image still creates a boot disk per machine.
- An external IP address,
  when the machine has one.
  The access design in "Exec,
  files,
  and shells" avoids one,
  which also avoids the `IN_USE_ADDRESSES` limit of 8 per region.
- Network egress.
  Toolchain and checkout fetches inside the guest are inbound deliveries to the guest,
  not egress charged to the VM,
  so a `run-commit` machine's own traffic stays mostly off the egress meter.

## Images, templates, and startup time

Beam's template is a saved VM root:
a run boots a fresh machine from it,
updates it with built state,
replaces it,
and destroys the machine,
with a measured template creation of 14.7 seconds in `package/mvm/cli/src/backend/beam/run-commit-template.ts`.

Google's equivalent is a machine image:
an unchangeable capture of an instance,
its disks,
and its properties,
from which new instances are created whole
([passage](https://docs.cloud.google.com/compute/docs/machine-images/create-instance-from-machine-image#:~:text=A%20machine%20image%20is%20unchangeable)).
Creation from a machine image overrides the machine type and most properties,
so one template serves every size a run asks for.

Two limits shape what a backend can do with that:

- Google allows at most six instances created from one machine image in sixty minutes,
  and fails the seventh with a rate error;
  the documented remedy is more machine images from the source instance,
  or short-lived images made from the new instances
  ([passage](https://docs.cloud.google.com/compute/docs/machine-images/create-instance-from-machine-image#:~:text=You%20can%20create%20at%20most%206%20instances%20from%20a%20source%20machine%20image%20in%2060%20minutes)).
  Parallel `run-commit` callers against one worktree template,
  which Beam's local lock serialises,
  would hit Google's limit instead,
  so a backend needs a pool of image copies per template or a different boot source.
- A custom image,
  made from a disk or a snapshot,
  carries only disks,
  and an instance is sized and networked separately at create time.
  That fits `run-commit`'s shape better:
  the template is a prepared boot disk,
  each run creates an instance from it at the asked size,
  and refreshing the template is a new snapshot and image,
  with the old image deleted after the run that replaces it.
  Google documents creating instances from custom images by name or family
  ([passage](https://docs.cloud.google.com/compute/docs/instances/copy-vm-between-projects#:~:text=Use%20the%20--image%20IMAGE_NAME%20flag%20to%20specify%20a%20custom%20image)).

Public images cover the default-image job:
the Ubuntu 24.04 LTS amd64 family measured in this run,
pinned by the backend to a dated image name or tracked by family,
where Beam pins its own Ubuntu.
A backend that tracks the family eats Google's image updates silently,
which is the opposite of the pinned-toolchain discipline `run-commit` keeps,
so pinning a dated image and advancing it deliberately is the shape that matches this repository.

Startup time is the one comparison this page cannot settle from documents.
No page read states a guaranteed or typical create-to-shell time,
and this run created nothing.
Beam's measured overheads are on record:
a first template run of about 160 to 170 seconds,
and later runs of about 40 to 55 seconds of machine,
template,
and teardown time.
A Google machine pays a create operation,
a boot-disk clone from the image,
a boot,
and guest-agent and SSH readiness before the first command runs,
in that order,
and each step's time here is unmeasured.
Any adoption decision that prices startup must measure one real machine,
which the brief for this run forbids and a later,
authorised run can do.

## Exec, files, and shells

Beam needs no SSH anywhere:
`beam vm exec` carries commands,
and gzip ranges carry files.
Google Cloud has no exec API of that shape on Compute Engine.
The channel is SSH,
reached two ways.

Two other guest paths exist and neither meets the exec contract `mvm` needs,
exit code and both streams returned separately,
stdin carried,
and files movable:

- The serial port,
  through `gcloud compute connect-to-serial-port`,
  reaches an interactive login console when the instance enables serial-port access,
  which needs a guest login and gives no exit code,
  no stdin channel,
  and no file transfer.
- A startup script in instance metadata runs once at boot,
  before any exec channel exists for a caller to command,
  so it can prepare a machine but cannot run the caller's command line,
  stream its output,
  or return its status.

SSH is therefore the only channel a backend can build the contract on.

- With an external IP address,
  plain SSH to the machine,
  consuming one of the eight `IN_USE_ADDRESSES` per region
  and the external-IP charge.
- Without one,
  SSH tunnelled through Identity-Aware Proxy,
  which Google documents for exactly this case:
  a VM that needs no external IP address,
  an encrypted tunnel carrying SSH on port 22,
  allowed by a firewall rule from IAP's published range,
  with IAM roles governing who may tunnel
  ([passage](https://docs.cloud.google.com/iap/docs/using-tcp-forwarding#:~:text=Your%20VM%20instance%20doesn%27t%20require%20an%20external%20IP%20address%20for%20IAP%20TCP%20forwarding),
  [passage](https://docs.cloud.google.com/iap/docs/using-tcp-forwarding#:~:text=allows%20ingress%20traffic%20from%20the%20IP%20range35.235.240.0/20)).

The IAP route has a stated limit a file-transfer design must respect:
IAP TCP forwarding is not intended for bulk transfer and reserves the right to rate-limit,
and sessions disconnect after an hour of inactivity
([passage](https://docs.cloud.google.com/iap/docs/using-tcp-forwarding#:~:text=IAP%27s%20TCP%20forwarding%20feature%20isn%27t%20intended%20for%20bulk%20transfer%20of%20data)).
`run-commit`'s checkout arrives by anonymous fetch inside the guest,
which needs outbound internet from a machine with no external IP:
that needs Cloud NAT or Private Google Access per subnet,
a network design the backend or the project must supply once,
not per run.
File pushes and pulls through the tunnel carry the bulk warning,
so a backend either accepts IAP's limit for small files and uses the guest-side fetch for large ones,
or pays for external addresses on machines that move files.
The hetzner and OVH backends already prove the SSH exec and `scp` shape in this codebase;
a `gcloud` backend reuses that shape and adds the tunnel,
rather than inventing a new channel.

Two gains come with SSH.
`mvm shell` works,
where Beam refuses it.
And the exit-code and streams contract survives:
an SSH command's exit status is the guest command's,
read the same way the other SSH backends read it.

One cost comes with SSH that Beam avoids by construction.
Access needs keys in the guest:
OS Login roles,
or SSH keys published to instance or project metadata,
or a service account the caller acts as.
Each is an IAM and metadata design a backend must make once and document,
where `beam vm exec` needs only Beam's own configuration file,
which mvm never reads.
A backend also loses Beam's AppArmor avoidance for free:
`gcloud compute ssh` generates a key under the caller's home directory,
which is a local file the workstation's profiles govern,
and that behaviour needs a probe on this workstation before adoption,
exactly as the Beam `--no-ssh` choice did.

## Nested virtualization

Beam machines offer no KVM,
so no nested guest,
and no Android emulator,
runs there.
Compute Engine supports nested virtualization by adding VT-x or AMD-V to a VM,
enabled at create time with `--enable-nested-virtualization`
([passage](https://docs.cloud.google.com/compute/docs/instances/nested-virtualization/enabling#:~:text=gcloud%20compute%20instances%20create%20VM_NAME%20--enable-nested-virtualization),
[passage](https://docs.cloud.google.com/compute/docs/instances/nested-virtualization/overview#:~:text=Compute%20Engine%20adds%20Intel%20Virtualization%20Technology%20(VT-x)%20or%20AMD%20Virtualization%20(AMD-V)%20instructions%20to%20VMs)).

Restrictions decide which cheap shapes qualify:

- E2 machines cannot use nested virtualization at all.
- ARM machines cannot.
- AMD machines cannot,
  except the N4D series.
- Memory-optimised machines cannot,
  except M4 and M4N
  ([passage](https://docs.cloud.google.com/compute/docs/instances/nested-virtualization/overview#:~:text=You%20can%27t%20use%20the%20following%20VMs)).
- The only supported hypervisor inside is Linux KVM,
  with no VT-d or vIOMMU passthrough to nested guests,
  and Google warns nested workloads may lose ten percent or more of CPU performance
  ([passage](https://docs.cloud.google.com/compute/docs/instances/nested-virtualization/overview#:~:text=nested%20VMs%20might%20experience%20a%2010%25%20or%20greater%20decrease%20in%20performance)).

The cheapest qualifying shapes are therefore the N2 family,
Intel x86,
and C3 and C4,
whose spot custom prices in this page's reading sit at the N2 level or higher,
not the E2 level.
A `gcloud` backend that enables nested virtualization for emulator or KVM work must pick from those families,
which is also the family with the deepest measured quota,
`N2_CPUS` at 200 per region,
still capped globally by the 32 vCPUs of `CPUS_ALL_REGIONS`.

Spot and nested virtualization combine:
nothing in Google's nested-virtualization restrictions excludes the spot provisioning model,
and a spot machine that loses its host loses the nested guest with it,
which is the same loss `run-commit` already accepts on Beam spot.

## Disk weight

Beam's kernel cannot give a run a disk weight,
and this repository wants one:
the container limit work asks for the lowest I/O weight on run-commit work,
and records that Beam's kernel 6.18.64 has no `io.weight`,
no iocost,
and no BFQ,
so `run-commit` sends its guest script weightless today.

On Compute Engine,
the kernel is the guest image's kernel,
chosen by the caller.
Google Cloud imposes no fixed kernel the way Beam's pinned image does,
so the mechanism Beam lacks is available in principle:
an image whose kernel is built with iocost or BFQ,
with the `io` controller enabled down to the cgroup that runs the command,
exposes `io.weight`,
and a systemd scope property or the cgroup file then carries a real weight,
read back by a probe in the guest,
which is the test
[`package/mvm/cli/doc/what-disk-weight-a-beam-machines-work-carries.md`](../../package/mvm/cli/doc/what-disk-weight-a-beam-machines-work-carries.md)
names for the day a kernel qualifies.

This run did not create a machine,
so it did not probe Google's published Ubuntu 24.04 kernel for those options,
and this page claims no result for that image.
The claim is narrower,
and it is the one the brief asks for:
the blocker on Beam is a kernel the caller cannot choose,
and on Google Cloud the kernel is the caller's to choose,
by public image or by a custom image built for the purpose.
Whether the shipped Ubuntu image already qualifies is a one-command probe on a first real machine,
and the backend must run that probe and fall back to no weight when it fails,
never record a weight nothing enforces,
which is the lesson the Beam probe already taught this repository.

## Pausing an idle machine

Beam pauses an idle machine with its memory and processes,
charges no compute while paused,
and wakes it on the next exec.

Google Cloud suspends an instance the same way:
guest memory and application state are preserved to storage,
CPU charges stop,
and the instance resumes with its state intact,
while memory storage,
attached disks,
and static addresses keep billing
([passage](https://docs.cloud.google.com/compute/docs/instances/suspend-stop-reset-instances-overview#:~:text=you%20no%20longer%20pay%20for%20the%20core%20and%20memory%20costs%20of%20running%20the%20instance%20but%20still%20pay%20for%20storage)).
A suspended instance holds that state for at most sixty days before Google terminates it
([passage](https://docs.cloud.google.com/compute/docs/instances/suspend-stop-reset-instances-overview#:~:text=the%20instance%20remains%20in%20the%20SUSPENDED%20state%20for%20up%20to%2060%20days)).

The differences a backend must handle:

- Beam pauses by itself after the idle limit and wakes by itself on exec.
  Google Cloud never suspends by itself:
  the backend would run its own idle timer and call suspend,
  and call resume before the next exec,
  which is new code with the same shape as the TTL it replaces.
- A Spot VM can be suspended,
  but preemption during the suspend abandons it
  ([passage](https://docs.cloud.google.com/compute/docs/instances/suspend-resume-instance#:~:text=You%20can%20suspend%20Spot%20VMs%20or%20preemptible%20instances)).
- Ephemeral external addresses are released on suspend and stop
  ([passage](https://docs.cloud.google.com/compute/docs/instances/suspend-stop-reset-instances-overview#:~:text=Ephemeral%20external%20IP%20addresses%20are%20released)).
- Suspended state is billed at a storage rate for the preserved memory,
  where Beam's paused machine states no compute charge and its records state no storage line.

For `run-commit`,
which destroys its machine at the end of every run,
suspension matters only for `create` machines left idle by a killed caller,
which is exactly the case Beam's fifteen-minute TTL covers.

## Cleanup and lifecycle

The lifecycle maps closely,
with Google's operations in place of Beam's words:

- Create is an instance insert with a provisioning model,
  machine type,
  boot disk from an image,
  network interface,
  and scheduling options.
- List and describe are instance reads,
  filtered by the labels the backend stamps on every machine it makes.
- Destroy is an instance delete,
  after which the boot disk marked auto-delete goes with the instance,
  and a stopped Spot VM's auto-delete disks are deleted with it
  ([passage](https://docs.cloud.google.com/compute/docs/instances/spot#:~:text=persistent%20disks%20that%20are%20marked%20for%20auto-delete%20are%20deleted%20when%20you%20delete%20Spot%20VMs)).
- A destroy that must mean "gone" waits on Google's operation and a confirming read,
  the same two-reads shape Beam's destroy uses.
- Clone is a create from a machine image or a boot disk made from a snapshot,
  where Beam clones a machine's disk server-side.
- Preemption with a `DELETE` termination action removes the instance by itself,
  with its auto-delete disks,
  which covers one cleanup route for free and refuses to cover the others:
  a backend whose caller dies mid-run still needs its own sweep by label,
  as every backend here needs one.

`run-commit`'s checkout and toolchain work is provider-independent:
the anonymous fetch of a pushed commit,
the reset that keeps ignored folders,
and the pinned installs from `chromapm.lock.json` run identically in a Google guest,
and the guest script's only provider-specific limits are the disk weight,
which Google's guest kernel can carry as described in "Disk weight",
and KVM,
which Beam lacks and Google's qualifying families offer.

## What an `mvm` `gcloud` backend would need

Sized from the existing backends,
whose production source this run counted:

- Beam:
  36 files,
  about 10,240 lines,
  including about 5,150 lines across the `run-commit`,
  commit,
  toolchain,
  clone,
  update,
  and exec files.
- Hetzner:
  21 files,
  about 5,604 lines.
- OVH:
  43 files,
  about 13,514 lines.

A `gcloud` backend at the same contract would need,
without this page writing it:

- Registry and command wiring:
  a `gcloud` kind beside `beam`,
  `hetzner`,
  `libvirt`,
  and `ovh`,
  a command variable in the `MVM_BEAM_COMMAND` JSON-array form,
  and helptext that names the project and account `gcloud` itself holds,
  which the backend reads by name and never prints whole.
- Configuration:
  project,
  region,
  and zone from `gcloud` config or environment overrides,
  with no project identifier written in code or committed,
  and masking of every identifier,
  address,
  and link `gcloud` output carries,
  in the shape Beam's runner already masks.
- Machine resolution:
  the floors of `size-request.ts` mapped onto predefined types or custom types,
  with refusal rules for sizes Google's grid rejects,
  `--server-type` honoured as a machine type name,
  `--location` honoured as a region or zone,
  and a spot-then-standard order across zones and families.
- Quota handling:
  reads of the regional and global quotas at create time,
  a wait on quota refusals bounded by `--quota-wait-seconds`,
  and no request for preemptible quota anywhere in the code.
- Lifecycle:
  create,
  clone from image or snapshot,
  list by label,
  destroy with a confirming read,
  destroy-all and leftovers by label prefix,
  and an update command that reports the image situation,
  in the shapes the other cloud backends already implement.
- Exec and transfer:
  SSH through IAP or to an external address,
  reusing the hetzner and OVH SSH machinery,
  exit code and stream separation,
  `shell` allowed,
  and key handling that a workstation probe approves first.
- `run-commit`:
  the Beam suite's provider-independent parts,
  commit-source checks,
  toolchain pins,
  and guest script,
  re-pointed at a template boot disk,
  a template lock,
  image refresh with Google's creation rate limit respected,
  and the disk-weight probe with its weightless fallback.
- Sizes:
  a listing that needs prices Google does not print through `gcloud machine-types describe`,
  so either dated rates in config,
  as Beam's backend carries,
  or a Billing Catalog API read with the signed-in account's token,
  plus the boot disk in the printed hour.
- Suspend and idle:
  the backend's own idle timer suspending instances,
  and resume before exec,
  if parity with Beam's pause is wanted at all.
- Tests:
  a stand-in `gcloud` command fixture in the shape of Beam's 1,408-line fixture,
  and unit suites over built output,
  at the scale the hetzner and OVH suites set.

A fair estimate from those counts is between the hetzner backend and the Beam backend:
roughly 6,000 to 9,000 production lines with tests of the same order,
before the `run-commit` adaptation sharing.
The estimate's largest uncertainty is the template refresh,
because Google's six-in-sixty-minutes machine-image limit may force a design this page has not settled:
a pool of image copies,
or custom images from snapshots,
each with its own cleanup.

## What Google Cloud does not give this repository

Stated plainly,
so the ranking can weigh them:

- No substitute runs at Beam's spot price for the default size.
  The cheapest exact shape costs about 1.4 to 1.9 times Beam spot,
  and the nested-virtualization-capable shape about 2.6 to 2.8 times,
  before disk.
- No more than 32 vCPUs run at once today,
  project-wide,
  whatever the regional quota of 200 suggests.
- No exec channel meeting `mvm`'s contract without SSH,
  keys,
  and either an external address or an IAP tunnel with a bulk-transfer warning.
- No machine-image template that can be created from boundlessly,
  and none that can be edited in place.
- No per-millisecond billing,
  and no stated startup time this page could cite.
- No provider-placed machines:
  zone,
  family,
  and quota management become the caller's work.
- No proof in this run of the two claims a first machine must settle:
  which quota pool a Spot VM draws while `PREEMPTIBLE_CPUS` reads 0,
  resting on documentation alone,
  and whether Google's Ubuntu kernel carries `io.weight`.

## Options

### Option B: add an `mvm` `gcloud` backend beside Beam

Pros:

- Keeps Beam's cheaper spot price and proven exec path for the work they already run.
- Adds the two capabilities Beam cannot give:
  nested virtualization and a guest kernel that can carry a disk weight.
- Uses the signed-in project that already exists,
  with Compute Engine enabled and billing on.
- Fits the standing backend contract that hetzner and OVH already satisfy over SSH.

Cons:

- Builds and maintains a second cloud backend,
  sized in the section of that name.
- Runs at two to three times Beam's spot price for the default size.
- Starts under a 32 vCPU global quota and an unproven spot quota pool.
- Needs a template design that respects Google's machine-image creation limit.

### Option A: keep Beam only

Pros:

- No new backend to build or maintain.
- The cheapest spot price measured for the default size,
  with per-millisecond billing and the measured template overheads.
- Matches the standing decision that everything should be able to run on Beam.

Cons:

- No nested virtualization,
  so no Android emulator and no KVM guest.
- No disk weight,
  because Beam's kernel exposes no `io.weight`,
  and the container-limit work keeps its documented workaround.
- No interactive shell on rented machines.

### Option D: defer and probe first

Pros:

- One authorised machine settles,
  by invocation,
  the spot quota pool,
  the Ubuntu kernel's `io.weight` support,
  IAP tunnel behaviour on this workstation,
  and create-to-shell time.
- No backend is built on unproven assumptions.

Cons:

- Runs no repository work on Google Cloud by itself.
- Spends a quota-increase request and a probe run while Beam stays the only path.
- Leaves the owner's question answered by documents alone.

### Option C: replace Beam with Google Cloud

Pros:

- One rented backend instead of two,
  with nested virtualization,
  kernel choice,
  and SSH shells.
- Custom machine types keep arbitrary sizing within Google's grid.

Cons:

- Pays two to three times Beam's spot price at the default size for every run.
- Fails today's scale gate:
  32 global vCPUs against Beam's account limit,
  which the owner can also raise by plan.
- Loses per-millisecond billing,
  provider placement,
  and the measured 14.7-second template creation,
  and gains Google's six-in-sixty-minutes image limit.
- Discards a backend whose cleanup routes are already controlled by tests.

Ranking:
B > A > D > C,
because B adds Google Cloud's two missing capabilities while keeping Beam's cheaper,
proven path for existing work,
and its costs are bounded by the backend build.
Second is A,
because it keeps both gaps,
no KVM and no disk weight,
with no route to close either.
Third is D,
because deferral runs nothing and answers nothing that one authorised probe inside B would not answer better.
Last is C,
because it pays more for every run,
hits the 32 vCPU global cap at once,
and gives up measured behaviour for capabilities B already provides beside Beam.

## Recommendation

Adopting any option is a later,
separate decision,
per the repository's technology-choice rules,
and this page is the evaluation that precedes that decision,
not the decision record.
One hard gate applies to the options as ranked:
a project-wide limit of 32 vCPUs today fails any option that must run the repository's concurrent work on Google Cloud alone,
which is option C,
while option B passes that gate because Beam remains the provider for work Google Cloud cannot yet hold.
On the evidence here,
the recommendation is option B,
with the probe in option D as its first step,
taken when the owner authorises creating one machine:
confirm the Spot VM's quota pool while `PREEMPTIBLE_CPUS` reads 0,
probe the Ubuntu image's kernel for `io.weight`,
time create-to-shell,
and only then build the backend sized in this page.
Option C should not be adopted while `CPUS_ALL_REGIONS` stands at 32
and the spot price stands at two to three times Beam's,
whatever the quota answer turns out to be.
