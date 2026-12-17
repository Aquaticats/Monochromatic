# Compute and release choices for the wrapper and shadows

## Everything has to be able to run on Beam

Asked on 2026-12-16 what runs on Beam from now on,
with the choice between the wrapper's heavy steps,
all heavy builds,
and the release suite alone,
the owner wrote,
recorded 2026-12-16T21:09:10-05:00:
"Everything should be able to run on Beam,
that's the entire point."

The owner decided that sentence and nothing more.
What follows is the session's reading of it,
corrected 2026-12-16T21:12:15-05:00:

- The goal is one general way that takes any work of this repository to Beam,
  never a route of one package.
- Which kind of machine it uses is open.
  The wrapper's own steps need a virtual machine,
  because a container there lacks `openat2` and cannot run `podman`
  ([the measurement](../../package/git-policy/cli/doc/whether-our-beam-work-runs-in-a-sandbox-or-a-container-2026-12-16.md)).
  That says nothing about a TypeScript build or a lint,
  which use neither.
  A sandbox does keep prepared state,
  as a file system image that comes back in about a second after its first use.
- What cannot run there is named with its reason and with what it would take.

## Four releases the owner chose on 2026-12-16

Asked which waiting releases to prepare,
the owner chose all four,
recorded 2026-12-16T21:09:10-05:00:
`forbidden-strings`,
`nested-wayland-session`,
the npm packages `logger-core` and `fs-path-core`,
and the editor.
For the npm release the owner chose "You do both (Recommended)":
the session merges the version pull request and starts the publish run.
That answer is for this release;
the standing way stays the one of [npm publishing](npm-publishing.md).

## Offload from 60% local use, and on-demand when spot is unavailable

The bar is 60% since 2026-12-16.
The owner wrote,
recorded 2026-12-16T20:40:34-05:00:
"Change the 75% rule to 60%."
Everything else in this section stands,
and where it says 75% it records the bar of 2026-12-15.

The owner wrote on 2026-12-15,
recorded 2026-12-15T18:51:35-05:00:
"I'm changing the local resources rule to prefer offload once local is >=75%.
I'm also changing the Beam rule to fallback to on demand if spot is unavailable."

- Local resources still come first.
  Once any local resource is at 60% or more,
  new work goes to external resources by preference.
- External compute is `beam`,
  on spot capacity,
  and on on-demand capacity when spot is unavailable.
- Asked what the 75% is of,
  the owner wrote,
  recorded 2026-12-15T18:54:57-05:00:
  "75% of anything.
  Literally anything,
  to keep the rule general."
  So no list of resources belongs in the rule.
- The session then held new work back because memory was at 80%,
  and called that the rule.
  The owner wrote,
  recorded 2026-12-15T19:02:22-05:00:
  "What?
  The meaning of that rule is to both save money and ensure we are never blocked."
  So a full machine is a reason to start work on `beam`,
  never a reason to wait.
- The next section's sentences on spot only,
  on no on-demand capacity and on staying local while spot is unavailable are superseded.
  Its word on OVH stands:
  start none.

## Local resources first from 2026-12-14T13:28:28+00:00

The owner changed the default because the OVH credits are nearly exhausted.
Use local resources whenever they can do the work.
External resources may handle work that cannot run locally or just the portion beyond local capacity.
This applies to resources of any kind.

For external compute,
use `beam` with spot capacity only.
If spot capacity is unavailable,
continue whatever work fits locally.
Do not start OVH resources or use on-demand capacity.
The earlier provider and sizing instructions below are historical.

Keep the prebuilt release and cache policy.
Batch publication at milestones,
for critical fixes or when planned work on the component has landed.

## Instructions received on 2026-12-12T02:37:26+00:00

The owner asked for work that needs no virtual machine to use the existing OVHcloud Kubernetes cluster.
Use it first.
If the owner must unblock the cluster,
explain the exact action needed and run suitable work locally in the meantime.
The correction at 2026-12-12T02:38:07+00:00 ruled out making local execution the default.

Keep machine-specific checks on an [OVHcloud guest](./mvm-gains-an-ovhcloud-backend-billed-by-the-second.md).
A guest can provide its own kernel,
boot sequence,
mounts or block devices.
A cluster job can consume a build from GitHub or a checkout without needing a guest.

The owner gave standing permission to publish prebuilt component binaries on GitHub Releases.
Use [the release workflow](./releases-run-in-ci.md) and the
[wrapper release policy](./wrapper-merges-and-publishes-do-not-wait-for-reviews-or-mutation-runs.md).
Reuse verified downloads,
dependency caches and matching build outputs.
A locally changed test still needs a build of that change.
A released executable cannot substitute for a test binary compiled with test switches.

## Time and cost, clarified on 2026-12-12T02:42:50+00:00

The owner authorized billable nodes at 2026-12-12T02:40:11+00:00
and asked for a larger node whenever it would meaningfully shorten the work.
Check what determines the finish time.
A worker can run independent jobs together or give a compiler more memory.
Check how much work is runnable alongside a download or a queued release before adding capacity.
Avoid leaving capacity billed once its work ends.

## How Codex applied the decisions on 2026-12-12T02:54:51+00:00

Unapproved implementation record.
The existing free control plane in `BHS5` reported no pools or nodes through OVHcloud,
and the Kubernetes nodes API agreed.
Codex created a temporary hourly `d2-8` pool that can scale from zero to one node.
The OVHcloud size listing gave CAD 0.06392 per hour before tax for that size.
Only the invoice can establish the amount billed.
Kubernetes reported `3830m` CPU and `6047720Ki` memory allocatable.
The release checks run as an unprivileged user with a read-only root and no service account token.
A job-local cache separates archives by digest and verifies each hit before extraction.

Codex checked the public archives and ran Linux x86-64 commands on the worker.
The [integration record][checks] tracks results and gaps.

[checks]: ../../package/git-policy/cli/doc/wrapper-and-shadow-integration-after-the-encrypted-sweep-2026-12-11.md

A Git guest that had already compiled the integration tests supplied matching executables to the ZFS guest.
Codex checked the digest after both transfers and the guest ran the named tests.
The test executables stay private to the run.

## Worker and cache checks on 2026-12-12T03:40:58+00:00

Codex used the `d2-8` node to verify the published archives while the `c3-32` node built Git's test targets.
Only the latter needed a Rust compiler.
The builder had 16 virtual CPUs and the job requested 13.
The catalogue read by `mvm --backend ovh sizes --location BHS5 --server-type c3-32`
gave CAD 0.68164 per hour before tax for an instance with local storage and a public IPv4 address.
These are catalogue rates for the sizes.
No invoice or comparison with a smaller build worker was available.

The build kept the downloaded tools and a Cargo target directory across revisions in the same job.
On an unchanged offline build of `a5b137be85`,
Cargo marked 334 of 334 artifacts fresh.
The cache disappeared with the job.
Use versioned GitHub archives and the lock's digest across jobs.
Keep builds that enable test switches out of the installation path.
No compiled test executable was attached to a release.

The Kubernetes job and the ZFS guest had different C libraries.
The test build targeted the guest's glibc 2.39.
Codex checked the transfer digest before running the named tests in the guest.
The guest supplied the kernel and mounts.
The cluster did the builds and source checks.

The provider reported no pools at 2026-12-12T03:40:37+00:00.
Kubernetes had no nodes.
The test namespace was empty but its deletion still needed the metrics API.
Keep the last worker until the namespace is gone.
The [cleanup note](../troubleshooting/kubernetes-namespace-remains-when-the-last-worker-leaves.md)
records the metrics service diagnosis and recovery.
The [integration record][checks] records the cleanup and installation checks.

## Published installs and worker retirement at 2026-12-12T04:46:26+00:00

Codex used a temporary `c3-32` worker for the shared shadow and Git checks,
including the checks of the published binaries.
An initial container could not reach the Node distribution site.
A fresh job reused the node and finished the checks.
The ten-tool installation under a fresh data root installed ten and failed none.
Repeating through the installed launcher twice kept ten on both runs.
The [integration record][checks] distinguishes file reuse from a change of launcher.
The real kernel and service cases stayed separate from the unprivileged pod.

The Kubernetes API confirmed the test namespace and its workloads gone before the node pool deletion request.
At 2026-12-12T04:46:26+00:00 OVHcloud reported zero pools.
The cluster reported zero nodes.
The free control plane remains.

## Git release checks at 2026-12-12T06:02:25+00:00

Codex used the cluster to exercise the real service during worktree removal and replacement.
The first `d2-8` pool had no ready worker when the build needed to start.
The new `c3-32` worker became ready at 05:01:30 UTC.
Codex deleted the `d2-8` pool when it became ready at 05:02:50 UTC.
There is no paired comparison of build times on these sizes.
The build worker reused compiled dependencies for the targeted corrections.
The cluster reported no nodes or pools at 05:49:35 UTC.

The archive check used a separate `c3-8` worker.
The first Node download failed with `curl: (6) Could not resolve host: nodejs.org`
and `curl: (7) Failed to connect to nodejs.org:443`.
A retry with bounded connection retries on the same worker succeeded.
It checked the release archives against their SHA-256 digests,
then reread and verified both Git archives from the cache.
The worker ran the published x86-64 executables.
It compiled none of them.
The [integration record][checks] gives the commands and outcomes.
The [CI cache decision](./ci-caching.md) keeps release binaries built from clean inputs.
Consumer jobs can use those published archives without repeating the release build.

The Kubernetes API confirmed the namespace gone at 06:01:26 UTC.
OVHcloud accepted pool deletion at 06:01:27 UTC.
Kubernetes reported zero nodes at 06:02:17 UTC.
At 06:02:25 UTC OVHcloud reported zero pools.
The separate OVHcloud guest inventory in the branch scan also returned no machines.
The free control plane remains.
Codex removed the temporary cluster credentials from the local run directory.
These are observations of this run,
pending owner review.

## Checking the source changes at 2026-12-12T06:37:08+00:00

Codex used a single `c3-32` worker and kept its compiler cache for the successive repairs.
The [integration record][checks] separates the Kubernetes tests from the cases needing Btrfs
or a user service manager on the workstation.
The job ended successfully at 06:36:05 UTC.
Kubernetes reported the namespace absent at 06:36:24 UTC before the pool deletion request.
The guest inventory was empty.
At 06:37:08 UTC the two APIs reported zero pools and zero nodes in the free cluster.
Codex removed the run's temporary credentials and checked the directory was gone at 06:37:42 UTC.
The results await owner review.

## Check cold boots and release installs at 2026-12-12T10:36:44+00:00

The Kubernetes jobs used `c3-32` nodes for source builds and shared each job's Cargo output across changes.
A repeated invocation built the same test candidate again at `c11b3c7b65`.
Codex removed the redundant build from the command.
The last job ended at 10:18:05 UTC.
The namespace was gone at 10:18:24 UTC.
At 10:19:26 UTC the provider reported zero pools and Kubernetes reported zero nodes.
Codex checked that the run's temporary credential directory was gone at 10:19:55 UTC.

The encrypted checkout tests needed their own kernel and startup services.
The `d2-8` ran those [guest cases][checks] with the published executables.
Codex saved a private,
checksum-verified archive of the isolated guest and its pending cleanup test for reuse.
OVHcloud reported the machine absent at 10:36:44 UTC.
The subsequent inventory showed zero machines.
These are Codex's measurements and await owner review.

### Compute estimate

Codex used the following resource windows observed on 2026-12-12 in UTC.
Each ends at the recorded removal or the observation of absence.
Times are rounded to seconds.
The catalogue rates in Canadian dollars per hour before tax are for the corresponding BHS5 size.

- Release archives on `d2-8` from 02:41:52 to 03:10:34 at CAD 0.06392 per hour.
- Test builds on `c3-32` from 02:58:29 to 03:40:37 at CAD 0.68164 per hour.
- Published installation on `d2-8` from 03:43:01 to 03:58:38 at CAD 0.06392 per hour.
- ZFS guest on `d2-8` from 01:39:39 to 03:36:24 at CAD 0.06392 per hour.
- Guest gate on `c3-16-flex` from 02:22:55 to 02:54:40 at CAD 0.307985 per hour.
- Integrated checks on `c3-32` from 04:00:15 to 04:46:26 at CAD 0.68164 per hour.
- First service worker request on `d2-8` from 04:50:43 to 05:03:57 at CAD 0.06392 per hour.
- Service builds and live tests on `c3-32` from 04:57:44 to 05:49:35 at CAD 0.68164 per hour.
- Published service replacement on `c3-8` from 05:51:19 to 06:02:26 at CAD 0.17375 per hour.
- Source and test fixes on `c3-32` from 06:16:13 to 06:37:08 at CAD 0.68164 per hour.
- ZFS kernel and service checks on `d2-8` from 06:52:44 to 10:36:44 at CAD 0.06392 per hour.
- Git integration on `c3-32` from 07:07:51 to 08:36:45 at CAD 0.68164 per hour.
- Git help and startup checks on `c3-32` from 08:38:55 to 09:07:03 at CAD 0.68164 per hour.
- Probe checks on `c3-32` from 09:32:33 to 10:19:27 at CAD 0.68164 per hour.
- Snapshot recovery on `c3-32` from 10:39:52 to 11:29:51 at CAD 0.68164 per hour.
- Exported ZFS replay on `d2-8` from 11:06:33 to 11:49:41 at CAD 0.06392 per hour.
- Checked dataset identity and mount propagation on `c3-32` from 11:49:31 to 12:33:51 at CAD 0.68164 per hour.
- Real OpenZFS reboot and refusal checks on `d2-8` from 12:14:35 to 13:12:50 at CAD 0.06392 per hour.
- Git directory selection and mount advice on `c3-32` from 12:38:32 to 13:12:48 at CAD 0.68164 per hour.
- Released mount check and offline package repair on `d2-8` from 13:25:50 to 13:41:23 at CAD 0.06392 per hour.
- Package queue and repair checks on `c3-32` from 13:38:32 to 14:00:16 at CAD 0.68164 per hour.
- Real private mount copies on `d2-8` from 14:09:26 to 14:24:42 at CAD 0.06392 per hour.
- Removal recovery checks on `c3-32` from 14:30:47 to 15:16:29 at CAD 0.68164 per hour.
- Cancellation and retry in OpenZFS on `d2-8` from 15:24:57 to 15:39:41 at CAD 0.06392 per hour.
- Snapshot and copy protection checks on `c3-32` from 15:35:02 to 16:23:39 at CAD 0.68164 per hour.

Codex multiplied each window in seconds by its rate and divided by 3,600.
The closed windows through 16:23:39 UTC total CAD 7.25 before tax.
This covers the listed resources only.
It excludes any transfer fees,
provider rounding and unobserved time.
Creation and deletion requests can include time when no node is running.
Only provider billing can establish the actual charge.

### Reclaim the reboot checks at 2026-12-12T13:13:00+00:00

After the Kubernetes job succeeded,
Codex confirmed zero test namespaces,
worker nodes and node pools.
The local access file and temporary identifiers were removed.
The guest shut down cleanly and OVHcloud confirmed deletion of the enclosing machine.
A separate listing found no VM under that run's prefix.
The cluster remains available.

### Offline recovery checks at 2026-12-12T13:41:23+00:00

Codex powered off the guest after the released service and the registry tests.
OVHcloud confirmed that the enclosing VM was gone and a separate prefix listing was empty.
The unapproved estimate for this window is CAD 0.0166.
The package repair checks ran on a separate worker.

### Verify the queue and retire the node at 2026-12-12T14:00:16+00:00

The `c3-32` worker reused one Cargo cache for the repair library,
Git tests and Clippy.
The failing controls and corrected versions ran in the same job.
Its last stage passed.
Codex confirmed the job succeeded,
removed the namespace and requested removal of the worker pool.
OVHcloud reported no workers,
cluster pools or nodes.
The namespace was absent and Codex removed the temporary Kubernetes credentials and identifiers.
The unapproved estimate for this window is CAD 0.2469.

### Check the root scan across namespaces at 2026-12-12T14:24:42+00:00

The kernel test reused the prepared image and the released binary.
Codex shut down the guest and checked the host process and serial console after the agent socket closed.
OVHcloud confirmed deletion of the host and a new listing matched no instance.
This window adds an estimated CAD 0.0163 before tax.

### Reuse the test build for ZFS cancellation and retry at 2026-12-12T15:16:29+00:00

One `c3-32` worker reused its build and registry caches through the failing and corrected runs.
The [guest incident](../troubleshooting/git-zfs-removal-reports-snapshot-loss-before-any-delete.md)
lists the checks that needed a separate namespace.
The terminal stage passed 467 selected tests and both Clippy configurations.
Codex verified that Kubernetes removed the namespace,
no other workload remained on the worker and OVHcloud removed the pool.
The cluster showed no nodes or pools.
The measured window adds an estimated CAD 0.52 before tax.

### Guest retry with the released client and service at 2026-12-12T15:39:41+00:00

Codex reused the guest image and the verified x86-64 release for both sides of the mount request.
The guest powered down and both process checks returned zero.
OVHcloud removed the host and the next list showed no matching instance.
The measured window adds an estimated CAD 0.0157 before tax.

### Retire the snapshot and copy protection worker at 2026-12-12T16:23:39+00:00

Codex ran the Rust checks on Kubernetes,
reusing the inputs and build output across changes.
The final selection passed 599 tests and both Clippy modes.
The Btrfs and mount namespace controls ran on the host.
The job succeeded and the namespace disappeared.
OVHcloud reported zero pools and zero nodes.
Codex removed the local copies of the credentials for this run.
The estimated window adds CAD 0.5523 before tax.

### Trace guest startup and reuse the build worker at 2026-12-12T17:29:48+00:00

The kernel trace and cold boots used a VM.
Kubernetes handled Rust tests and Clippy on a `c3-32` worker.
The worker reused build outputs across Git and Cargo changes.
The VM ran downloaded release binaries against the same disposable pool image.
Codex confirmed the worker job ended,
the namespace was gone,
the OVHcloud pool and node lists were empty and the instance was removed.
The measured request to removal windows add an estimated CAD 0.3383 for the worker and CAD 0.0648 for the VM before tax.
The cumulative estimate at that point was CAD 7.6505 before tax.
This estimate excludes the next worker.

### Retire the worker for the snapshot and removal checks at 2026-12-12T17:54:42+00:00

Codex requested a `c3-32` pool at 17:31:47 UTC.
The job shared its Cargo downloads and builds across revisions.
The process watching the worker collected 58 adopted children.
The [Cargo timeout controls](../troubleshooting/cargo-shadow-git-timeout-tests-leave-a-sleeper-in-the-process-group.md)
show why the container's first process must collect exited children while the job runs.
The job succeeded and the test namespace was gone before the pool was removed.
OVHcloud reported no nodes or pools.
Codex removed this worker's local credentials.
At CAD 0.68164 per hour the observed window adds an estimated CAD 0.2604.
The cumulative estimate through that window was CAD 7.9109 before tax.
It excludes subsequent work and provider adjustments.

### Retire the worker for read-only status and Cargo timeouts at 2026-12-12T18:20:55+00:00

Codex used one `c3-32` pool requested at 18:04:50 UTC.
The job reused its build directory across revisions,
collected 124 adopted children and exited successfully.
The test namespace disappeared,
OVHcloud reported zero nodes and zero pools,
and Codex removed the worker's local credentials.
The measured window adds an estimated CAD 0.1827 at CAD 0.68164 per hour.
The cumulative estimate was CAD 8.0935 before tax,
provider rounding or transfer charges.
It excludes the next event handler checks.

### Retire the worker for the ZFS event handler at 2026-12-12T18:50:30+00:00

Codex requested a `c3-32` pool at 18:28:54 UTC.
The same worker reused Cargo downloads and builds for the handler,
readiness,
source and Clippy checks.
User namespace and Btrfs controls ran on the host after the pod denied namespace creation
and its work directory lacked Btrfs.
The worker collected eight adopted children and the job succeeded.
The namespace disappeared before pool deletion.
OVHcloud reported zero nodes and pools and Codex removed the temporary credentials.
At CAD 0.68164 per hour the window adds an estimated CAD 0.2453.
The cumulative estimate was CAD 8.3389 before tax,
rounding or transfer charges.
It excludes the next guest.

### Retire the real ZED guest at 2026-12-12T19:12:06+00:00

The `d2-8` window ran from 18:52:42 UTC to 19:12:06 UTC.
The first boot used the published Git wrapper and root handler in an encrypted pool.
A second guest root on the same machine reused the cached test executable for the event ordering checks.
Both boots required a real ZFS module,
service manager and ZED.
Neither compiled the wrapper.
Codex confirmed shutdown,
then `mvm` verified deletion by listing and by instance ID.
A fresh listing found no VMs.
At CAD 0.06392 per hour the window adds an estimated CAD 0.0207.
The cumulative compute estimate was CAD 8.3595 before tax,
rounding or transfer charges.

### Retire the Ubuntu event ordering guest at 2026-12-12T19:31:30+00:00

Codex requested a `c3-8` in `BHS5` at 19:23:07 UTC.
The guest had four CPUs for the four jobs that build OpenZFS for the running Ubuntu kernel.
The driver checked the cached test binary before requesting the machine.
The guest received that executable and verified it by digest.
The previous preparation step had already started installing Rust and compiling nextest.
Codex stopped that install and ran the test in the same guest.
The driver now skips Rust for this prebuilt test.

`mvm` confirmed deletion at 19:31:30 UTC by both listing and instance ID.
A fresh OVH listing reported no VMs.
The catalogue rate of CAD 0.17375 per hour gives a window estimate of CAD 0.0243.
The cumulative compute estimate was CAD 8.3838 before tax,
rounding or transfer charges.

### Avoid compiling nextest during guest setup at 2026-12-12T19:54:43+00:00

The binding's `prepare` now takes the Linux binary from the pinned upstream nextest release.
A checksum check protects extraction from both a fresh download and the guest's saved archive.
Codex verified installation,
reuse and recovery from a corrupt archive inside a disposable container.
The [checks][nextest-reuse] did not rent a machine.
No reduction in billed time has been measured.

[nextest-reuse]: ../../package/git-policy/cli/doc/wrapper-and-shadow-integration-after-the-encrypted-sweep-2026-12-11.md

### Retire the worker for the namespace and ZFS retry checks at 2026-12-12T20:57:06+00:00

Codex requested the `c3-32` pool at 20:18:41 UTC.
The pod reused the Rust downloads and build directory for the namespace checks,
the failed controls and the corrected builds.
Of the 441 selected tests,
431 passed in the pod.
Ten needed permission to create namespaces and passed on the workstation.
The worker passed 99 tests with the retry feature and 150 with the release settings.
Those selections overlap.
All three Clippy configurations passed and the process at PID 1 collected 38 adopted children.
The job succeeded and its namespace disappeared before pool deletion.
OVH reported no worker pools and no nodes at 20:57:06 UTC.
Codex removed the temporary credentials.

Using CAD 0.68164 per hour for the request to removal window adds an estimated CAD 0.4364.
The running compute estimate is CAD 8.8202 before tax,
provider rounding or transfers.

## Verify Cargo cleanup on ext4 at 2026-12-12T21:33:10+00:00

Codex requested a `c3-32` worker at 21:09:03 UTC.
A single pod kept the Rust downloads and compiled dependencies across the profile and trash checks.
The ext4 volume reproduced inode reuse on replacement and the deletion of fixture files.
The corrected cleanup passed all 462 selected tests.
After additional controls and a Clippy correction,
19 focused tests and release Clippy passed.
The selections overlap.
The host provided ZFS,
mount namespaces and tracing for the checks the pod could not exercise.
No VM was provisioned for these checks.

The job succeeded and its process at PID 1 collected seven adopted children.
Codex verified that the namespace was gone and no other workloads used the worker.
OVH accepted the pool deletion at 21:32:08 UTC and reported no pools or nodes at 21:33:10 UTC.
Codex removed the temporary credentials and allocation records.
The request to removal interval was 1,447.104 seconds.
At CAD 0.68164 per hour this adds an estimated CAD 0.2740.
The running compute estimate is CAD 9.0942 before tax,
provider rounding or transfers.

## Test the commit server retry and waiting command at 2026-12-12T22:23:49+00:00

Codex requested one `c3-32` at 21:39:26 UTC and reused the pod's build directory for the server,
client and waiting command.
The last selection passed 96 tests with the feature enabled and 64 with it disabled.
Clippy passed in both builds.
A separate control selected by a source filter needed Btrfs.
It passed on the workstation's Btrfs mount.
No VM ran these checks.

The job exited successfully.
Its process at PID 1 collected 13 adopted children.
The worker had no other workloads and the namespace was gone when OVH accepted the deletion at 22:22:58 UTC.
OVH reported zero nodes and pools at 22:23:49 UTC.
Codex removed the private allocation records and credentials.
The request to observed removal interval was 2,662.558 seconds,
or an estimated CAD 0.5041 at CAD 0.68164 per hour.
The running estimate is CAD 9.5984 before tax,
provider rounding or transfers.

## Check the waiting command and its controls at 2026-12-12T22:53:22+00:00

Codex requested a `c3-32` at 22:24:05 UTC.
The worker reused the build directory for the retry and ordinary builds,
the test inventories and the isolated comparison for the kernel gate.
The comparison was only for the encrypted test clone.
It went to the isolated guest and was excluded from publication.
No rented VM was used.

The job succeeded and collected five adopted processes.
The namespace was gone and no other workloads remained on that node
when OVH accepted deletion at 22:51:30 UTC.
After a session restart Codex checked the cluster through the OVH API.
It was ready with zero nodes and pools at 22:53:22 UTC.
The private allocation records and credentials were removed.
The 1,756.365 seconds from request through that observation
give an upper estimate of CAD 0.3326 at CAD 0.68164 per hour.
The running estimate is CAD 9.9309 before tax,
provider rounding or transfers.
The exact retirement instant is unknown.

## Verify the retry cap and late receipts at 2026-12-13T00:00:16+00:00

Codex requested one `c3-32` at 23:11:23 UTC on December 12.
The same Kubernetes job and build directory served the timing fixture,
the production build and the controls for late events.
The last selected runs at `f3c9f2eb21` passed 281 tests with the retry enabled and 253 with it disabled.
Both Clippy configurations passed.
The local guest supplied the kernel mounts and event service that these tests exercise.
The guest received the worker's checked binaries by digest.
No OVH virtual machine was rented for these checks.

After the job reported success,
Codex checked the namespace identity,
verified the namespace was gone and checked the worker for other workloads.
OVH accepted deletion at 23:59:15 UTC.
The free cluster reported zero nodes at 00:00:06 UTC on December 13,
then zero nodes and zero pools at 00:00:16 UTC.
The private allocation files and credentials were removed.
The request to that last observation spans 2,932.362 seconds,
an upper estimate of CAD 0.5552 at CAD 0.68164 per hour.
The running estimate is CAD 10.4862 before tax,
provider rounding or transfers.
The exact retirement instant and invoice remain unknown.

## Compare duplicate and unanswered events at 2026-12-13T01:07:06+00:00

Codex used one hourly `c3-32` in the existing free BHS5 cluster.
The request began at 2026-12-13T00:22:41.413+00:00.
The worker started at 2026-12-13T00:27:03+00:00.
One pod reused the Git dependencies for optimized controls,
both Clippy modes and focused tests.
It also built the four shadows for both Linux musl targets in a separate directory,
preserving the C and Rust build caches between targets and packages.

- The Git comparison copies matched their worker digests on transfer to the existing private OpenZFS guest.
  Both Clippy modes passed,
  along with 357 selected library checks and four binary checks.
- The broader library filter ran 2,226 tests.
  Of those,
  2,154 passed in the pod.
  All 72 failures passed by name with the required host facilities,
  71 on ZFS with user namespaces available and the cross-device case on Btrfs.
  The pod's completion signal records a clean worker shutdown.
  It does not establish that every test passed inside Kubernetes.
- The worker was stopped after the result and binary transfers.
  Codex verified the namespace identity and absence of other workloads,
  removed the test namespace and pool,
  and discarded the temporary access material.
  The control plane reported zero pools and zero nodes at 2026-12-13T01:07:06.228+00:00.

The 2,664.815 second interval at CAD 0.68164 per hour gives an upper estimate of CAD 0.5046.
The running estimate is CAD 10.9907 before tax.
The provider's invoice determines the charge.

## Verify ZFS cancellation and ownership evidence at 2026-12-13T02:03:07+00:00

Codex requested one `c3-32` on the free BHS5 cluster at 2026-12-13T01:25:18.195+00:00.
The service reported creation at 2026-12-13T01:25:25+00:00.
The worker reused build output across source changes.
The [guest results][guest-results-86] cover the operations that need OpenZFS.

- `fd7a16967c` passed 860 of the 892 selected library tests in Kubernetes.
  All 32 needing facilities unavailable to the pod passed by name on the host.
  Removing the check for an unreadable mount table made the staging control fail.
  The repaired reader,
  report and cancellation runs passed 945 tests on `d8c6406f00` and 962 tests on `4b7cee8729`.
- `2f3ff2d3ec` passed 438 source and cancellation checks and both selected `doctor` command tests.
  Clippy flagged missing explicit returns and a reused binding.
  The worker checked `9aba78c027` with both the release and test switches and both checks passed.
  These overlapping selections are separate observations.
- The pod exited successfully.
  Codex verified the namespace identity and the absence of other workloads on the worker.
  The namespace was gone before the pool deletion request at 2026-12-13T02:02:05.889+00:00.
  OVH reported zero nodes and zero pools at 2026-12-13T02:03:07.097+00:00.
  Codex removed the temporary cluster access material and checked its absence.

The 2,268.902 second interval at CAD 0.68164 per hour gives an upper estimate of CAD 0.4296.
The running estimate is CAD 11.4203 before tax.
The provider's invoice determines the charge.

[guest-results-86]: ../../package/git-policy/cli/doc/wrapper-and-shadow-integration-after-the-encrypted-sweep-2026-12-11.md

## Check bounded Git lock record reads at 2026-12-13T03:07:11+00:00

Codex used one `c3-32` in the existing free BHS5 cluster from 2026-12-13T02:42:20.196+00:00.
The worker reused dependencies between changes to the reader and writer.
It ran a [control for a conflicting lock][conflicting-holder] without its guard,
observed the expected failure and restored the guard.

- One selection included controls that use trace or namespace access.
  Those ran on the workstation.
  The workstation also ran the snapshot control on Btrfs.
- The first build of the folder check specified a target outside the directory the build task reserves for fresh output.
  The task refused it.
  With the build directory set for that task,
  the worker built `813889af86`,
  passed all 670 selected tests and finished both Clippy configurations.
  This selection left 11,716 tests out.
- The job succeeded.
  Codex verified the namespace identity,
  observed its removal and found no other workloads on the node.
  OVH accepted deletion of the pool at 2026-12-13T03:06:11.188+00:00
  and reported zero nodes and zero pools at 2026-12-13T03:07:11.954+00:00.
  Codex removed the temporary credentials and pool records and verified their absence.

The 1,491.758 second interval at CAD 0.68164 per hour gives an upper estimate of CAD 0.2825.
The running estimate is CAD 11.7028 before tax.
The provider's invoice determines the charge.

[conflicting-holder]: ../troubleshooting/git-lock-record-cleanup-stays-on-the-same-files.md

## Check queued jobs and private file creation at 2026-12-13T04:24:34+00:00

Codex recorded this run for owner review.
The cost is an estimate.

- The free cluster in BHS5 gained a `c3-32` pool for the Git wrapper at 2026-12-13T03:34:43.881+00:00.
  The same worker ran the checks for the lock directory,
  the failed jobs and the permissions of the files the root service publishes.
  It also ran the controls with the guards removed.
- The container passed all 792 tests in the selection that included the process namespace checks.
  The 123 executable tests reported success but acknowledged the absence of the tracer for 74 controls.
  Codex ran those on the workstation and repaired a counter that missed paths relative to a directory descriptor.
- Another selection passed 1,980 of 2,051 tests.
  The workstation ran the 71 failures again with access to the facilities they exercised.
  The signing case needed the test key rule in the [AppArmor record][worker-key].
  The worker also reproduced the two mask failures using a private creation mask in a child process.
  After the change it passed 92 selected tests and Clippy with and without the test switches.
  See the [Git checks][worker-git-tests] for the limits of these selections.
- Job `wrapper-package-tests` succeeded.
  Codex checked the namespace identity,
  requested removal at 2026-12-13T04:23:20.410+00:00 and verified its absence and no other workloads on the node.
  OVH accepted the pool deletion at 2026-12-13T04:23:32.371+00:00.
  At 2026-12-13T04:24:34.064+00:00 the cluster was ready with zero nodes and zero pools.
  Codex removed the temporary credentials and allocation records and checked their absence.

The 2,990.183 second interval at CAD 0.68164 per hour gives an upper estimate of CAD 0.5662.
The running estimate is CAD 12.2690 before tax.
The provider's invoice determines the charge.

[worker-key]: ../troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md
[worker-git-tests]:
  ../../package/git-policy/cli/doc/wrapper-and-shadow-integration-after-the-encrypted-sweep-2026-12-11.md

## Check Git process results at 2026-12-13T05:20:05+00:00

Codex checked this run and its retirement.
The record awaits owner review.

- The free BHS5 cluster accepted a `c3-32` worker request at 2026-12-13T05:05:07.767+00:00.
  The worker built the Git wrapper and passed 341 selected tests at `5b2ccc8f3c`.
  The same pod kept the compiler outputs for the reporting changes at `c69efdedff`.
  It passed all 26 tests in the second selection.
  Both revisions passed Clippy with and without the test switches.
  The [command checks][worker-git-outcomes] used local process tracing and disposable homes.
- The job `wrapper-package-tests` finished with exit status zero.
  Codex requested namespace removal at 2026-12-13T05:18:51.937+00:00.
  The namespace was gone and the worker had no other application workloads at 2026-12-13T05:19:03.588+00:00.
  OVH accepted pool deletion at 2026-12-13T05:19:04.310+00:00.
  At 2026-12-13T05:20:05.058+00:00 the cluster was ready with zero nodes and zero pools.
  The temporary credential directory was empty after removal.

The 897.291 second interval at CAD 0.68164 per hour gives an upper estimate of CAD 0.1699.
The running estimate is CAD 12.4389 before tax.
The provider's invoice determines the charge.

[worker-git-outcomes]: ../troubleshooting/git-recommends-reinstalling-after-a-refused-start-or-lost-wait.md

## Test cleanup after repeated successful installs at 2026-12-13T05:45:41+00:00

Codex checked the following on the free BHS5 cluster.
This account awaits owner review.

- OVH accepted a `c3-32` worker request at 2026-12-13T05:37:11.576+00:00.
  The worker reported `15770m` CPU and `30199696Ki` memory allocatable.
  Its pod ran the `mpm-shadow` debug suite on `365237095f`.
  Across 22 binaries 1,618 tests passed and nine were skipped.
  Both Clippy configurations passed on that same worker.
- A rootless local container provided the [real user service manager][worker-mpm-burst].
  The command and its tests ran against disposable checkouts.
  No virtual machine was requested.
- The job exited zero.
  By 2026-12-13T05:44:56.137+00:00 the namespace was absent and the worker had no other application workloads.
  OVH accepted deletion at 2026-12-13T05:44:56.863+00:00.
  At 2026-12-13T05:45:41.432+00:00 the cluster was ready with zero nodes and zero pools.
  Codex removed the temporary credentials and pool records and checked that the private directory was empty.

The 509.856 second interval at CAD 0.68164 per hour gives an upper estimate of CAD 0.0965.
The running estimate is CAD 12.5354 before tax.

## Cargo under Ubuntu's shell and user manager at 2026-12-13T06:58:04+00:00

Codex recorded these checks for [Cargo's scope start tests][worker-cargo-dash].
The cost is an estimate before tax,
pending the bill.

- At 2026-12-13T06:44:12.954+00:00 OVH accepted the `c3-32` request in BHS5.
  The Kubernetes worker built the parent and fixed programs,
  ran the direct controls and packaged the same tests for reuse with a real user manager.
  The pod had a read-only control group mount and no user manager.
- The job succeeded.
  At 2026-12-13T06:52:52.810+00:00 the namespace was absent with no application workload left on the node.
  OVH accepted deletion at 2026-12-13T06:52:53.493+00:00.
  By 2026-12-13T06:53:44.980+00:00 the cluster was ready with zero pools and zero nodes.
  Codex removed the generated job credentials.
- The rented-machine control required a writable control group and a real user manager.
  `mvm` requested an Ubuntu 26.04 `d2-4` in BHS5 at 2026-12-13T06:49:40.040+00:00.
  It ran the worker's artifacts and the published program on the same fixture.
  The project listing confirmed deletion by 2026-12-13T06:58:04.945+00:00.
  A local rootless container supplied the separate check of the historical systemd patch release.

The worker's 572.026 seconds at CAD 0.68164 per hour add about CAD 0.1083.
Counting an entire hour of the guest with its address and local storage adds CAD 0.03732.
The running estimate is CAD 12.6810 before tax.

[worker-cargo-dash]: ../../package/cargo-shadow/cli/doc/what-dash-and-the-user-manager-did-with-the-same-stale-lockfile-2026-12-13.md

## Cargo scope diagnostics at 2026-12-13T07:20:50+00:00

Codex recorded the worker used to verify [the scope warnings][worker-cargo-dash].
The estimate excludes tax and awaits the bill.

- OVH accepted a BHS5 `c3-32` request at 2026-12-13T07:04:51.540+00:00.
  The pod reused its source tree and Cargo build directory across the test changes.
  It built checksummed nextest archives and the executable.
  Removing the close in an isolated copy made the dash control catch the pipe leak.
  The worker verified the restored source before the broader tests.
- Clippy passed.
  The debug library run passed 1,283 controls,
  failed 193 and excluded 30.
  Replaying the same archive provides the facilities absent from the pod.
  The Kubernetes job's success records orderly shutdown only.
- At 2026-12-13T07:19:34.055+00:00 the namespace was gone with no application workload remaining.
  OVH accepted deletion at 2026-12-13T07:19:34.760+00:00.
  At 2026-12-13T07:20:33.946+00:00 the free cluster was ready with zero nodes and zero pools.
  Codex removed only that job's credentials and records and verified that the private directory was empty.

The 942.406 second interval at CAD 0.68164 per hour adds about CAD 0.1784.
The running estimate is CAD 12.8595 before tax.

[worker-mpm-burst]: ../troubleshooting/chromapm-successful-installs-stop-the-cleanup-watcher.md

## Checking shadow identities and Git's backup report at 2026-12-13T08:45:07+00:00

Codex used one BHS5 `c3-32` for Git and all four shadows.
This record is unapproved.
The invoice is outstanding.

- The node request command began at 2026-12-13T08:13:25.970+00:00.
  The pod shared its checkout and Cargo build directory across changes.
  The cached builds could run offline.
- In the pod's checkout,
  pnpm's comparison caught a comment added to search's `shadow_identity/elf_section.rs`.
  After Codex restored those bytes and checked the diff,
  the comparison passed for pnpm,
  search,
  Cargo and mpm.
  Search also passed its six process name tests.
  The combined step failed on the separate Git control,
  which then ran separately and caught the old placeholder.
- On `b89d2b96be` the pod passed the selected 869 Git library tests,
  six binary tests and Clippy with the test switches.
  The checked binary reached the ZFS guest with the same SHA-256.
  That guest alone supplied the live clone and mount tests.
- The namespace was gone with no workload left on the node at 2026-12-13T08:42:39.667+00:00.
  OVH accepted pool removal at 2026-12-13T08:42:40.672+00:00.
  At 2026-12-13T08:43:39.361+00:00 the free cluster was ready with zero nodes and pools.
  Kubernetes also reported zero persistent claims at 2026-12-13T08:44:36.184+00:00.
  Codex removed this job's local credentials and records and checked the empty private directory.

Counting the full 1,813.391 seconds from command start at CAD 0.68164 per hour adds about CAD 0.3434.
The running estimate is CAD 13.2029 before tax.

## Live clone readings and Cargo journal tests at 2026-12-13T09:28:46+00:00

Codex checked the following on a shared `c3-32` worker.
These measurements are unapproved.
The cost estimate still needs the invoice.

- The request began at 2026-12-13T08:57:55.886+00:00.
  The same pod reused dependencies and compiled test targets across revisions.
  It passed 73 mpm tests,
  47 pnpm tests and 31 search tests.
- Both Git controls failed on `f2b6a13627`.
  With the checkout check and the relative registration fix on `2920f65703`,
  the pod passed 993 selected Git library tests and six binary tests.
  Only the separate OpenZFS guest checked a live encrypted checkout.
- The Cargo selection passed 29 of 31 in that pod.
  It had neither a machine ID nor a user manager.
  Seven of eight identity tests failed before the journal fixture supplied its own machine.
  On `1a03571f6d` the eight passed,
  as did 30 timeout and lockfile tests.
  The user service test ran separately on the workstation.
- The pod passed Cargo Clippy on `d13487abb6`.
  The same build's 13,374,822 byte nextest archive passed its SHA-256 check after transfer.
  The Cargo package records the service and mount checks.
- The test namespace was absent and no work remained at 2026-12-13T09:27:45.020+00:00.
  OVH accepted pool removal at 2026-12-13T09:27:45.808+00:00.
  The free cluster was ready with zero pools and nodes at 2026-12-13T09:28:38.383+00:00.
  The inventory at 2026-12-13T09:28:46.393+00:00 also found zero persistent claims.
  Codex removed only the credentials and records for this job and checked the empty directory.

At CAD 0.68164 per hour,
the full 1,842.497 seconds from request to observed retirement add about CAD 0.3489.
The running estimate is CAD 13.5518 before tax.

## Damaged binding regression at 2026-12-13T09:53:21+00:00

Codex used one `c3-32` worker and the existing ZFS guest.
The result is unapproved.

- The pool request command started at 2026-12-13T09:40:43.100+00:00.
  The bootstrap download retried a connection refusal and passed checksum verification.
  The same pod reused its Cargo dependencies and build directory for both source revisions.
- The new test at `e7e0c82ebc` failed on the registration verdict.
  At `bbd7005aa5`,
  Clippy passed and nextest reported 993 library tests and 6 command tests passing.
  Codex verified the executable's SHA-256 on transfer and again in the guest.
- The namespace was gone before the pool removal request.
  At 2026-12-13T09:53:21.452+00:00 the cluster reported no workers or pools.
  A separate inventory also found no persistent claims.
  Codex verified the private job files against the pool name and removed them.

At CAD 0.68164 per hour,
the 758.352 second interval adds an estimated CAD 0.1436.
The running estimate is CAD 13.6954 before tax,
subject to the invoice.

## Git lock cleanup and portable test archives at 2026-12-13T10:44:17+00:00

Codex ran one `c3-32` worker on the supplied cluster.
The result and estimate await owner review.

- The pool request began at 2026-12-13T10:12:15.231+00:00.
  Reusing the pod let the reproducer,
  repair and replay checks share the Rust installation and Cargo cache.
- The test at `ca490d0bf5` reproduced the scan of private saved files.
  With the repair the worker passed 465 of 469 selected library controls and all five lock command controls.
  The same archive passed the remaining library controls on the workstation with PID namespaces and tracing.
- At `aec053fe2a` Clippy passed.
  The worker wrote a 91,097,673-byte test archive.
  Codex compared its digest after transfer and replayed it without recompiling.
  The [test lists](../troubleshooting/git-wrapper-nextest-archive-still-uses-the-build-host-path.md)
  account for the four commands that needed `strace`.
- The namespace was gone and no workload remained when the provider accepted pool deletion.
  The cluster reported zero nodes and pools at 2026-12-13T10:44:17.389+00:00.
  Another inventory at 2026-12-13T10:44:35.104+00:00 also found zero persistent claims.
  Codex verified the pool identity and file ownership,
  removed the private job files and confirmed the directory was empty.

At CAD 0.68164 per hour,
the request to observed retirement interval of 1,922.158 seconds adds an estimated CAD 0.3639.
The running estimate is CAD 14.0593 before tax,
subject to the invoice.

## Git staging diagnostics and account checks at 2026-12-13T11:16:12+00:00

Codex reused a `c3-32` worker for the failing examples,
the fixes,
Clippy and the portable test archives.
The checks and estimated cost await owner review.

- OVH received the request at 2026-12-13T10:53:17.628+00:00.
  The worker used the supplied Kubernetes cluster and shared the existing Cargo build between revisions.
- The initial group passed 1,157 of 1,160 library tests.
  Two tests required private mount namespaces and the worker refused `unshare`.
  Another expected the pod's numeric UID to have an account entry.
  Replaying the downloaded archive passed those tests and the three staging checks on the host.
- At `93a8e5d012` both account tests and the neighbouring staging check passed on the worker.
  The pod kept its numeric UID.
  The host used the matching archive for seven passes including both kernel checks.
  No second build was needed for the host.
- The namespace was absent at 2026-12-13T11:14:59.825+00:00.
  OVH accepted pool deletion at 2026-12-13T11:15:00.557+00:00.
  The cluster reported zero nodes and pools at 2026-12-13T11:16:01.274+00:00.
  A fresh inventory at 2026-12-13T11:16:12.582+00:00 found zero nodes,
  pools and persistent claims.
  Codex removed this job's private files after verifying the pool and ownership.

The interval of 1,363.646 seconds at CAD 0.68164 per hour adds an estimated CAD 0.2582.
The running estimate is CAD 14.3175 before tax,
subject to the invoice.

## Reuse native dependencies for Git and the shadows at 2026-12-13T12:12:24+00:00

Codex used a single `c3-32` worker in BHS5.
These checks and the cost estimate await owner review.

- The request started at 2026-12-13T11:36:45.746+00:00.
  A locked fetch for Git across all targets stored 330 archives totalling 63,826,480 bytes.
  Of those,
  24 were for Windows.
  A fresh cache for the worker target alone stored 279 archives totalling 32,321,674 bytes.
  Adding the four shadows raised that to 302 archives totalling 43,569,754 bytes,
  with none for Windows.
  These are archive sizes on disk.
  They exclude the registry index and expanded source.
- The worker reproduced the incorrect checkout advice and passed all 35 selected Git tests after repair.
  Clippy passed and the portable archive ran 11 checks on the workstation without another build.
  The worker also checked the ZFS allowance and the refusal delay.
  The ZFS kernel check used a disposable guest with the worker's executable.
- The same worker ran offline checks for all four shadows.
  Cargo passed seven,
  mpm passed four,
  pnpm passed six and search passed four.
  Keeping the same cache path matters.
  Changing roots rebuilt dependencies that the worker had already compiled.
- The test namespace was gone at 2026-12-13T12:08:42.238+00:00.
  OVH accepted pool deletion at 2026-12-13T12:08:43.273+00:00.
  The cluster reported zero pools and nodes at 2026-12-13T12:09:44.525+00:00.
  Another inventory at 2026-12-13T12:11:34.208+00:00 also found zero persistent claims.
  Codex checked ownership and removed this worker's temporary access files.

The interval of 1,978.779 seconds at CAD 0.68164 per hour adds an estimated CAD 0.3747.
The running estimate is CAD 14.6922 before tax,
subject to the invoice.

## Check mpm updates on the shared Kubernetes cluster at 2026-12-13T13:36:21+00:00

Codex ran these checks.
The cost figures are estimates pending the invoice and owner review.

- The BHS5 `c3-32` request at 2026-12-13T12:35:24.513+00:00 covered the installer changes.
  The selected suite passed 31 tests and skipped 1,348.
  Clippy checked both the release and test configurations.
  The pool and node counts reached zero at 2026-12-13T12:47:14.187+00:00.
- A fresh BHS5 `c3-32` requested at 2026-12-13T13:00:19.314+00:00 kept the same build cache through the release list,
  concurrent registry and host lookup changes.
  The selections overlap.
  The last run passed 141 tests and skipped 1,246.
  Both Clippy configurations passed.
  The resulting executable also ran against isolated HTTPS services with and without spare threads.
- The test namespace was gone at 2026-12-13T13:35:08.104+00:00.
  OVH accepted pool removal at 2026-12-13T13:35:08.925+00:00.
  Both counts reached zero at 2026-12-13T13:36:00.017+00:00.
  A separate inventory at 2026-12-13T13:36:21.779+00:00 confirmed zero pools,
  nodes and persistent claims.
  Codex removed the temporary access files for both runs.

At CAD 0.68164 per hour the intervals of 709.674 and 2,140.703 seconds add CAD 0.1344 and CAD 0.4053.
The running estimate before tax is CAD 15.2319.

## Compare ZFS listing reads at 2026-12-13T14:16:30+00:00

Codex requested the BHS5 `c3-32` at 2026-12-13T13:57:07.766+00:00.
The same worker used the fetched Cargo dependencies offline for both test archives,
the check with test switches and the optimized wrapper.
The pod refused `unshare` before 32 of 41 initial tests could reach their assertions.
Codex transferred the compiled archives and matched their SHA-256 digests before running them on the host.
That kept the live OpenZFS work in the existing disposable guest.

A repeated fetch of an already present commit returned `fatal: shallow file has changed since we read it`.
Both objects resolved to the requested commits.
The comparison checked out those objects offline and checked each revision.
The optimized build used the package's own target folder
and the worker's local link to `@monochromatic-dev/caught-value-core`.

The test namespace was absent and the node had no other workloads at 2026-12-13T14:15:19.476+00:00.
OVH reported zero pools and nodes at 2026-12-13T14:16:11.504+00:00.
The inventory at 2026-12-13T14:16:30.520+00:00 confirmed zero persistent claims as well.
Codex removed this run's temporary access files.
The estimate for 1,143.738 seconds at CAD 0.68164 per hour is CAD 0.2166.
The running estimate before tax is CAD 15.4485.
Actual billing and owner review remain open.

## Replaying the Cargo shadow tests across hosts at 2026-12-13T15:34:21+00:00

Codex requested one `c3-32` worker in BHS5 at 2026-12-13T14:53:40.536+00:00.
The worker ran the grouped base lockfile tests and Clippy.
It kept the build directory between revisions and exported a release nextest archive.
The workstation replayed the tests that require a user manager from the same archive.
The [Cargo checks][cargo-replay] record the distinction between failed and passing runs.

The test namespace was gone at 2026-12-13T15:31:29.570+00:00.
OVH reported zero pools and nodes at 2026-12-13T15:32:31.035+00:00.
The inventory at 2026-12-13T15:33:04.812+00:00 also showed zero persistent claims.
Codex removed the temporary cluster access files.
The estimate for 2,330.499 seconds at CAD 0.68164 per hour is CAD 0.4413.
The running estimate before tax is CAD 15.8898.

## Frozen lock checks and compiler probes at 2026-12-13T16:11:29+00:00

Codex requested one `c3-32` in BHS5 at 2026-12-13T15:55:23.712+00:00.
The regression failed at the expected diagnostic on the old code.
The same node built the fix,
checked Clippy in the release profile and packed the binaries at `8847e0cd20`.
The transferred archive matched its SHA-256.
The [workstation replay][frozen-probes] exercised the real user manager using those binaries.
It included a test that the pod could not start without a session bus.

The job succeeded and the test namespace was gone before pool deletion.
OVH showed zero nodes and pools at 2026-12-13T16:11:18.382+00:00.
The separate inventory at 2026-12-13T16:11:29.564+00:00 also found zero persistent claims.
Codex removed the temporary access files.
From request to observed retirement 954.670 seconds elapsed.
At CAD 0.68164 per hour the estimated cost is CAD 0.1808.
The running estimate before tax is CAD 16.0706.

## Confined ZFS removal and source checks at 2026-12-13T17:34:36+00:00

Codex requested one `c3-32` in BHS5 at 2026-12-13T17:18:45.676+00:00.
The node reused its dependencies and build files across revisions.
The first selection passed 406 of 412 tests.
Four source checks found changes to make and two private mount tests needed `unshare` permission.
The node also proved each new descriptor guard by breaking it on disposable source.
Both tests failed with their checks removed and passed again after restoration.
At `3767de8ef1` the node passed 338 selected tests and Clippy.
The workstation passed both private mount tests and three namespace checks at that revision.
The OpenZFS and AppArmor checks used the existing offline guest.

The completed job and its namespace were gone before pool deletion.
OVH showed zero nodes and pools at 2026-12-13T17:34:25.698+00:00.
The inventory at 2026-12-13T17:34:36.718+00:00 also found zero persistent claims.
Codex removed the temporary access files.
The 940.022 seconds from request through observed retirement add an estimated CAD 0.1780 at CAD 0.68164 per hour.
The running estimate before tax is CAD 16.2486.
Actual billing remains unverified.

[frozen-probes]:
  ../../package/cargo-shadow/cli/doc/the-cost-of-asking-rustc-for-its-version-in-a-frozen-install-2026-12-13.md
Actual billing and owner review remain open.

[cargo-replay]:
  ../../package/cargo-shadow/cli/doc/reading-a-group-of-base-lockfiles-during-cargo-install-and-update-2026-12-13.md

## Reboot recovery and packed commits at 2026-12-13T19:40:16+00:00

Codex requested a single hourly `c3-32` in BHS5 at 2026-12-13T19:23:20.952+00:00.
The first run at `3242f11d42` passed 1,017 selected Git checks.
Clippy found shadowed names and redundant matches in the probe and an implicit temporary directory in a Cargo test.
The same worker reused the build directory for `8e06d43e36`.
Both Clippy jobs and all 331 follow-up Git checks passed.
The selections overlap.
The workstation replayed the worker's 14,609,118-byte release test archive after checking its SHA-256.
Cargo passed 1,593 tests with 30 excluded by the default selection.
The source checkout and its siblings were available for those tests.
The [reboot checks][reboot-work] used a disposable local kernel with ZFS and AppArmor.
No OVH guest ran for this batch.

The job exited successfully.
The namespace disappeared before the pool deletion request at 2026-12-13T19:38:38.865+00:00.
OVH reported no nodes,
pools or persistent claims at 2026-12-13T19:39:42.941+00:00.
A separate inventory confirmed those counts before Codex removed the temporary access files.
At the recorded CAD 0.68164 per hour,
981.989 seconds through observed retirement add an estimated CAD 0.1859.
The running estimate before tax is CAD 16.4345.
Actual billing and owner review remain open.

[reboot-work]: ../../package/git-policy/cli/doc/zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md

## Git worktree removal on 2026-12-13

Codex requested one hourly `c3-32` in BHS5 at 22:36:00 UTC.
The Kubernetes worker offered 15,770 millicores and 30,199,696 KiB of allocatable memory.
The test pod requested 13 CPUs and 21 GiB.
It had no service account token and used one disposable build directory.
A first connection closed while the worker was joining.
A retry on the same worker succeeded.

The regression reproduced the Git LFS refusal before the change.
The final Nextest runs passed 146 selected tests and all 312 source checks.
Clippy passed on all targets.
The same test executable passed the six Btrfs checks and four slot checks on the workstation.
Codex verified the transferred executable's digest before running it.
The [live comparison](../runbook/zfs-checkout-migration-and-boot-setup.md#space-and-removal-checks)
used a separate client from the same build directory.

The namespace disappeared at 23:05:54 UTC.
Kubernetes and OVH reported zero nodes,
pools and persistent claims by 23:07:13 UTC.
The 1,873 seconds from request to observed retirement add an estimated CAD 0.3546
at the recorded hourly rate of CAD 0.68164.
The cumulative estimate is CAD 16.7891 before tax.
Only the provider invoice establishes the charge.

## Measuring Git and launcher startup at 2026-12-14T00:30:03+00:00

Codex requested one hourly `c3-64` in BHS5 at 2026-12-13T23:45:22+00:00.
The worker offered 31,690 millicores and 62,400,952 KiB of allocatable memory.
One unprivileged pod requested 25 CPUs and 40 GiB without a service account token.
The default and ThinLTO builds ran in parallel with separate build directories.
Subsequent comparisons reused the compiler,
downloaded dependencies and build outputs on the same worker.
The [measurements](../../package/git-policy/cli/doc/what-the-git-wrapper-and-launcher-spend-on-a-background-command-2026-12-14.md)
cover the release builds and the workstation comparisons.

The worker's Git 2.47.3 disagreed with six controls for Git 2.56.
All six passed with Git 2.56.1 in disposable workstation fixtures using the same test executable after digest verification.
The two native lock controls ran under tracing on the worker.

The pod exited successfully and its namespace disappeared at 2026-12-14T00:28:26+00:00.
Kubernetes and OVH reported zero worker nodes,
persistent claims and pools by 2026-12-14T00:30:03.399+00:00.
Rounding the observation interval up to 2,682 seconds at CAD 1.26584 per hour gives an estimate of CAD 0.9431.
The cumulative estimate is CAD 17.7322 before tax.
Only the provider invoice establishes the charge.

## Native package manager and shadow verification on 2026-12-14

One hourly `c3-64` node in the existing BHS5 Kubernetes cluster ran the Git worktree repair tests,
the package manager upgrade fixtures and the optimized shadow suites.
The Rust dependencies came from the local cache and were checked against the respective locks.
The workstation reused the worker's nextest archives for the controls that need its installed tools,
its filesystems or its systemd user manager.

The request was at 2026-12-14T10:41:21+00:00.
The pod finished with status zero at 2026-12-14T12:43:51+00:00.
The namespace was gone before pool deletion.
At 2026-12-14T12:46:04+00:00 OVH reported zero pools and workers.
Kubernetes also reported zero nodes,
persistent volumes and claims.
The request-to-observation interval rounds up to 7,484 seconds.
The estimate at CAD 1.26584 per hour is CAD 2.6315.
The cumulative estimate before tax is CAD 20.3637.
These are elapsed-time estimates.
The provider's invoice determines the charge.

## Proposed agent guidance

Codex proposes tightening the supplied-resource rule in `AGENTS.md` to retain the existing general duty
and make the cluster preference explicit.
The instructions in this decision already apply.

> Verify and use supplied resources first.
> Use OVHcloud Kubernetes for ordinary jobs and guests for machine-specific checks.
> If cluster access needs the owner,
> explain the fix and run locally meanwhile.
