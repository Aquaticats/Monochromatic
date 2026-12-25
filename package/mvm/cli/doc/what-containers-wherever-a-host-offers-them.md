# What containers wherever a host offers them do

Status:
unapproved and non-final.
A Pi run wrote this page on 2026-12-20T04:15:00-05:00,
updated 2026-12-22T14:15:04-05:00 for container `run-commit`,
and its report cites no owner acceptance.
What is done:
the container routes run a job in a container unless it declares a need only a virtual machine meets,
the virtual provider gives a job without such a need to the cheapest offer,
container or virtual machine
(since 2026-12-25,
[decision](../../../../doc/decision/a-container-never-costs-more-than-the-machine-it-replaces.md)),
each container host has its route
(`podman`,
`beam-container`,
`gcloud-run`),
and Cloud Run prices are read from Google Cloud's own catalog.
For `run-commit`,
a container job uses Podman first while `LXO` admits it,
then the cheapest offer,
Beam's container sandbox or a virtual machine,
through the shared core;
Google Cloud Run jobs are passed over with their no-standing-filesystem reason,
and the refusal names every passed-over offer and suggests `--needs-vm`.
A container request that names an image or location is told that leaving the
flag out brings Beam back when the offer plan excludes it.
What is checked:
the unit tests in
`src/backend/asks-each-place-in-turn/containers-where-a-host-offers-them.unit.test.ts`,
`src/backend/asks-each-place-in-turn/run-commit-container-offers.unit.test.ts`
and
`src/backend/asks-each-place-in-turn/plan-cloud-offers-beam-container-notes.unit.test.ts`,
the existing price-list,
virtual-provider and MCP suites,
`lint.types` and `lint` for `package/mvm/cli` and `package/mcp/mvm`,
and one real `mvm run --vcpus 1 --memory 1 -- true` at each of Podman,
Beam's container sandbox and Google Cloud Run jobs,
with each host's listing read after the destroy showed none of mvm's stood.
The real Beam sandbox probe behind `run-commit` preparation is recorded in
[what a Beam container run-commit starts from](what-a-beam-container-run-commit-starts-from.md).
What is open:
no live run was made of a container through `auto` itself
beyond the direct route runs above,
no full live `run-commit` ran through `auto`,
and AWS has no mvm backend yet,
so no AWS container route exists.

## The owner's decision

The owner wrote on 2026-12-19:
"Container support was obviously necessary.
For all hosts who provide containers.
And work that can run containers shouldn't run in VMs!"
and before that:
"Don't waste anyone's money or compute."
On 2026-12-25 the owner narrowed the first,
asked whether another company's cheaper machine may take a job before a container:
"Cheapest first."
The record is
[the owner answers of 2026-12-19](../../../../doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md),
sections "Work that can run in a container never runs in a virtual machine" and
"Cutting waste is automatic".

## What a job declares

`--needs-vm <need>` on `mvm create`,
`mvm run` and `mvm sizes`,
`needs_vm` on the MCP tools,
and `needs` on a create request declare a need only a virtual machine meets:
`own-kernel`,
`kernel-modules`,
`kvm`,
`nested-podman` and
`container-kernel-missing-system-call`.
With none declared a container can run the job,
and the virtual provider gives it to the cheapest offer of either kind.
A local-only request
(ReactOS,
a Windows image,
`--screen on`,
`--network none`,
a local custom template)
is also one only a virtual machine meets.

The wrapper's guest recipe declares `kernel-modules` on its creates,
and the ZFS binding's guest recipe declares `kernel-modules` on its creates.
No Android emulator under this tree creates its machine through `mvm`;
the Android work a `run-commit` prepares already names KVM in its work needs,
and an emulator caller added later declares `kvm` on its create.

## Container offers and their prices

A container job's offers are:

- this workstation's Podman while the `LXO` lines admit the job,
  at zero USD per hour,
  and last when only its load passed it over;
- Beam's container sandbox at the floors' vCPUs and memory,
  the default floors 4 vCPUs and 8 GiB when the caller writes no number,
  priced by Beam's published CPU tier rates
  (`https://www.beam.cloud/pricing.md`,
  read 2026-12-20:
  sandboxes use the same tier rates as VMs),
  asked for on the spot tier first,
  so its cost line uses the 0.0063 USD per vCPU-hour and 0.00135 USD per GiB-hour of spot,
  0.0360 USD per hour at the default floors,
  and 0.05 USD per vCPU-hour and 0.01 USD per GiB-hour of performance,
  0.2800 USD per hour at those floors,
  where 1 vCPU and 1 GiB cost 0.0077 USD per hour on spot and 0.0600 USD per hour on performance),
  in region `global`;
- Google Cloud Run jobs at the smallest allowed Cloud Run size meeting the
  floors (at least 1 vCPU and 512 MiB;
  the allowed vCPU values and their
  memory ceilings come from
  <https://cloud.google.com/run/docs/configuring/jobs/cpu> and
  <https://cloud.google.com/run/docs/configuring/jobs/memory-limits>,
  read 2026-12-20),
  in every region the Cloud Run price list names or the `--location` list,
  priced from the Cloud Billing Catalog's Cloud Run SKUs
  (`services/152E-C115-5142/skus`,
  the `Jobs CPU in <region>` and `Jobs Memory in <region>` rows,
  read 2026-12-20:
  for example `us-central1` CPU 0.000018 USD per vCPU-second and memory
  0.000002 USD per GiB-second,
  which is 0.0648 and 0.0072 USD per hour).

A virtual-machine job's offers are unchanged from round 4a:
this workstation's libvirt while `LXO` admits it,
Beam's spot,
shared and performance VM tiers,
and Google Cloud Compute Engine machine types in every zone.
`planCloudOffers` collects the offers and `offers-worth-their-price.ts` orders them:
every priced offer by price,
a container before a machine of the same price,
then offers without a price,
with Beam containers dearer than Beam's machine left out.
A job that needs a virtual machine is offered no container.

A capacity or quota refusal moves to the next offer.
A name-taken or request refusal stops the create.

## The container routes

- **`podman`**:
  `podman create --name mvm-<name> --label mvm=true ...`,
  `podman start`,
  `podman exec <name> /bin/sh -c <line>`,
  `podman cp`,
  `podman ps --all --filter label=mvm=true --format json`,
  and `podman rm --force`.
  `MVM_PODMAN_COMMAND` names a stand-in command.
  The default image is `docker.io/library/alpine:latest`.
- **`beam-container`**:
  `beam container create --name mvm-<name> --cpu ... --memory ... --ttl 900 --format json`,
  `beam container exec <id> -- /bin/sh -c <line>`,
  `beam container cp`,
  `beam container list --format json`,
  and `beam container stop <id>`.
  The route never asks for a VM-backed sandbox.
  It stores the container identifier in
  `~/.local/share/mvm/container-routes/beam-container/<name>.json`
  (moved by `MVM_CONTAINER_ROUTES_DIR`).
  Beam's container CLI takes no image reference and no location,
  so both are refused there.
- **`gcloud-run`**:
  `gcloud run jobs create mvm-<name> --image=... --region=... --cpu=... --memory=...Mi --command=/bin/sh,-c --labels=mvm=true,mvm-name=<name>`,
  `gcloud run jobs execute mvm-<name> --region=... --args=<line> --wait`,
  reading logs through `gcloud logging read`,
  `gcloud run jobs list --region=...`,
  and `gcloud run jobs delete --region=...`.
  The region comes from the offer or `us-central1`,
  and the job's region and name live in
  `~/.local/share/mvm/container-routes/gcloud-run/<name>.json`.
  A plain `run` or `exec` prints the command's own standard output and error
  and ends with the command's own exit code once its execution ends,
  read from Cloud Logging entries with both streams apart.
  A command line holding a comma is refused because Cloud Run passes its
  command through a comma-separated flag.
  File push and pull are refused because a job has no standing filesystem,
  so `run-commit` has no port for this route.

Hetzner's documentation lists servers,
volumes,
firewalls,
floating IPs and placement groups
(<https://docs.hetzner.com/cloud/>,
read 2026-12-20) and no managed container service,
so Hetzner has no container route.
OVHcloud's Serverless container guides are marked "Coming soon:
Serverless is not open yet" and the public alpha is not open
(<https://docs.ovhcloud.com/de/guides/public-cloud/serverless/deploy-first-container>,
read 2026-12-20),
and the owner's standing word leaves OVHcloud unprovisioned;
it has no container route.

## What rests on what

The stand-in tests in
`src/backend/asks-each-place-in-turn/containers-where-a-host-offers-them.unit.test.ts`
show:
a container job takes a Beam container on the spot tier before Beam's machine of the same price,
a cheaper machine of another company before that container,
and the next cheapest offer when one has no room or its quota is full,
this workstation's Podman first while `LXO` admits it,
a virtual-machine job takes the cheapest virtual-machine offer and never a
container,
and a Cloud Run job is taken only after every cheaper machine refused.
The fixture Cloud Run rates in
`src/backend/price-lists/fixture.price-lists.ts` are copied from the Cloud
Billing Catalog response read on 2026-12-20,
and no claim about the live service rests on them.
The real runs are recorded in the run's report and kept logs;
their listing reads after destroy are the evidence that no container of mvm's
stood.
