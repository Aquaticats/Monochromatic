# Containers wherever a host offers them

A backend that names a container route runs a job in a container,
and `auto` runs it on the cheapest offer,
container or virtual machine,
unless the job declares a need only a virtual machine meets.
The declaration is `--needs-vm <need>` on `mvm create`,
`mvm run` and `mvm sizes`,
the MCP tools' `needs_vm` argument,
or the `needs` property of a create request;
its words are `own-kernel`,
`kernel-modules`,
`kvm`,
`graphics-card`,
`nested-podman` and `container-kernel-missing-system-call`.
A local-only request (ReactOS,
a Windows image,
`--screen on`,
`--network none`,
a local custom template) is also one only a virtual machine meets.

The package's own calls:

```sh
# package/mvm/cli: a container job, the default, and the same job declaring a VM need
mvm --backend auto run -- true
mvm --backend auto run --needs-vm own-kernel -- true
mvm --backend podman run --vcpus 1 --memory 1 -- true
mvm --backend beam-container run --vcpus 1 --memory 1 -- true
mvm --backend gcloud-run run --vcpus 1 --memory 1 -- true
```

Each host that offers containers has its route:

- **this workstation's Podman** (`podman`,
   and first in the virtual provider):
   Linux only;
   `podman ps --all --filter label=mvm=true` lists what mvm may sweep;
   `MVM_PODMAN_COMMAND` names a stand-in command;
   the image is Alpine unless `--image` names another;
   a create that writes neither `--vcpus` nor `--memory` gives the container the default floors 4 vCPUs and 8 GiB,
   and a caller writing one number gets that number and the default floor for the other
   (`DEFAULT_CONTAINER_ALLOCATION` in `src/backend/size-request.ts`);
   `--image cachyos-plain` makes the container from CachyOS's own image
   for the x86-64 level this host's processor runs
   (`docker.io/cachyos/cachyos-v4:latest`,
   else `-v3`,
   else plain `cachyos`),
   and refuses that name on a host that is not x86-64;
   `--image cachyos` makes the container from the newest CachyOS dev-tools image when one stands,
   says in one line how old it is and starts a bake in its own background unit beside it when it is older than a day,
   and uses the plain CachyOS image at once and starts that bake when none stands.
- **Beam's container sandbox** (`beam-container`):
   made on the cheapest capacity tier with room,
   spot before shared before performance,
   through a Python handler `mvm` hands to `beam image build`,
   because `beam container create` has no flag for the tier
   ([why](../../../../doc/troubleshooting/beam-container-create-has-no-flag-for-the-cpu-tier.md));
   Beam ends a spot sandbox when it takes the capacity back;
   then `beam container exec`,
   `beam container cp`,
   `beam container list` and `beam container stop`;
   a plain container sandbox and never `use_vm=True`;
   a create that writes no number gets the default floors 4 vCPUs and 8 GiB,
   a create that names only `--vcpus` gets 2 GiB of memory for each named processor,
   and `--memory` always wins,
   which at Beam's published rates cost 0.0360 USD per hour on the spot tier a create asks first
   and 0.2800 USD per hour on the performance tier,
   where 1 vCPU and 1 GiB cost 0.0077 USD per hour on spot and 0.0600 USD per hour on performance;
   the sandbox's identifier is the provider name stored in its route record;
   `--image cachyos-plain` makes the container from CachyOS:
   `mvm` has `beam image build` build it from `docker.io/cachyos/cachyos:latest`,
   the image for every x86-64 processor,
   because Beam runs the sandbox on a processor nobody chose,
   with a shell,
   coreutils,
   `git`,
   `flock`,
   `curl` and `tar`,
   and starts the sandbox from the built image's ID.
   `mvm` hands the build a Python handler of its own with `ignore_python = True`,
   not `--dockerfile`:
   without that switch Beam's builder installs a Python with `apt-get` into an image that has none,
   which a CachyOS build does not survive.
   No image older than 24 hours is used,
   because a stored image costs money for every hour it is kept;
   a local dev-tools image is used however old it is and renewed beside the run.
   The time `mvm` first asked for an image stands inside the Containerfile's one `RUN` line,
   and this computer records it under `mvm`'s cache folder,
   in `beam-container-cachyos-plain-images/`.
   While that time is under 24 hours old,
   a create asks for the same text,
   Beam answers the image it already holds,
   and the create says how old it is.
   After that,
   or when nothing is recorded,
   the record cannot be read,
   or the clock reads earlier than a time in the record,
   the create asks for a new text,
   Beam builds a new image,
   and the create says so
   (on 2026-12-23 a create took 44 seconds with a build and 3 without).
   A clock set back by less than the time since the last create is not noticed,
   and lengthens that image's day by as much.
   Creates started at the same moment ask for one image;
   whether Beam then builds it once or once for each was not measured.
   Each computer keeps its own record,
   so two computers ask for two images.
   A build that fails ends the create with Beam's words,
   and the next create has it built.
   **Every image stays at Beam**,
   one more for each day this computer creates such a container,
   because its CLI has no command to remove one.
   `--image cachyos` (with the dev tools),
   any other image and any location are refused there.
- **Google Cloud Run jobs** (`gcloud-run`):
   `gcloud run jobs create`,
   `execute --wait`,
   `delete` and `list`;
   the region is the offer's region,
   `us-central1` when none is named;
   the job's region and name live in its route record;
   what a command prints is read from Cloud Logging once its execution ended,
   with its normal and error output apart and at most the last 5000 lines of it,
   and the call ends with the command's own exit code;
   `MVM_GCLOUD_RUN_LOG_WAIT_MS` overrides the 30 seconds it waits for the log to hold the execution's end;
   a command line holding a comma cannot be passed as the single comma-separated
   argument Cloud Run takes and is refused.
   `mvm run-commit` does not use this route:
   a job has no standing filesystem between executions and refuses file push and pull.

Hetzner's documentation lists servers,
volumes,
firewalls,
floating IPs and placement groups,
and no managed container service,
so Hetzner has no container route.
OVHcloud's Serverless container documentation is marked coming soon and unopened to the public (read 2026-12-20),
and the owner's standing word leaves OVHcloud unprovisioned;
it has no container route.
The AWS backend has no containers yet;
its `create`,
`exec`,
`push`,
`pull`,
`list`,
`destroy`,
`leftovers`,
`sizes` and `run-commit` work,
and its `run` and clones are not built.

Prices for container offers come from each host's own list:
Beam's published CPU pricing tiers,
which are the same for a sandbox and a virtual machine,
and Google Cloud's Cloud Billing Catalog Cloud Run SKUs
(`services/152E-C115-5142/skus`,
the `Jobs CPU in <region>` and `Jobs Memory in <region>` rows),
kept in dated copies beside the Compute Engine and Beam ones.

## What a container may cost

`auto` asks the cheapest offer first,
whichever company makes it and whether it is a container or a machine
([decision](../../../../doc/decision/a-container-never-costs-more-than-the-machine-it-replaces.md)):

- a container goes before a machine of the same price,
   because it takes less of anyone's computer;
- a container dearer than the same company's cheapest machine of at least its size is never taken
   where the company counts containers and machines against one limit,
   as Beam does,
   because it has room only when the cheaper machine has it too;
- any other container,
   such as a Cloud Run job,
   waits in the order of its price.

A job whose `--image` is a container image,
such as `docker.io/library/alpine`,
goes to containers alone,
because no virtual machine boots one.
`ubuntu`,
`ubuntu-plain`,
`cachyos` and `cachyos-plain` mean the same system on both,
so a machine takes those too.

`mvm --backend auto sizes` prints the order,
and names each container that is never taken with the machine that costs less.
A container runs commands as root.
A Google Cloud or Amazon machine that takes such a job runs the commands of `run` and `exec` as an ordinary account,
and the answer says so.

Every company's list is read before the first offer is asked.
On 2026-12-25 Google Cloud's took 2 to 3.5 seconds and Amazon's 15,
which asks each region anew every time.
