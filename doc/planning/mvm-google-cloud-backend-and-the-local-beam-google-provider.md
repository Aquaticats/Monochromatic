# mvm's Google Cloud backend and its local, Beam, Google Cloud provider

On 2026-12-25 the owner renamed this backend to `auto`.

Status:
unapproved and non-final.
A Pi run wrote this page on 2026-12-19T18:29:03-05:00.
What is done:
this page designs the fifth `mvm` backend for Google Compute Engine through `gcloud`,
and the virtual provider that tries this machine,
then Beam,
then Google Cloud.
It quotes the owner's decision of 2026-12-19,
starts from `doc/planning/google-cloud-in-place-of-beam.md`,
reads the `mvm` backends,
its MCP server and its README,
and splits the build into rounds a writer can each finish.
What is checked:
the Beam code,
`mvm` registry,
MCP descriptions,
the wrapper gate and guest drivers,
`gcloud` 596.0.1 help and its installed error-code source,
and the read-only measurements already recorded in `doc/planning/google-cloud-in-place-of-beam.md`.
What is open:
no Compute Engine machine was created by this run,
no quota,
IAM binding or firewall rule was changed,
no code was written,
and no owner answer in this page has been given.
The owner's approval of the design,
the account setup in the owner questions,
and the probe's real measurements are still to come.
The project id is masked as `bl...` throughout.

## The owner's decision, quoted

The record is `doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`,
section "Google Cloud joins mvm behind the local machine and Beam".
Its text:

> ## Google Cloud joins mvm behind the local machine and Beam
>
> At about 17:35 the owner asked:
> "And check if gcloud can substitute Beam."
> Two runs of one brief studied it,
> and the page `doc/planning/google-cloud-in-place-of-beam.md` holds the answer:
> Compute Engine can do most of Beam's work after an `mvm` backend near the Beam or OVHcloud backend's size is built,
> and the project's global `CPUS_ALL_REGIONS` of 32 is about Beam's 30-vCPU plan.
> Asked in the question tool at about 18:14,
> the owner answered "Full backend,
> Beam overflows to gcloud.";
> the option's text was a fifth `mvm` backend for Compute Engine
> (spot first,
> standard on refusal,
> IAP or Cloud NAT,
> quota waiting,
> `run-commit`),
> starting with one probe machine in the project to measure startup,
> disk weight and price.
> Asked when a machine asked of Beam goes to Google Cloud,
> the owner answered "Capacity and outage (Recommended)":
> when Beam refuses for capacity or the account's vCPU limit,
> and when Beam's API fails or times out;
> `mvm` records which provider each machine went to,
> names it in its answer,
> and waits or refuses when Google's quota is also full.
> Minutes later the owner wrote:
> "mvm should have a virtual provider that's local -> Beam -> gcloud."
> So the overflow is a virtual provider that callers name,
> trying this machine first,
> then Beam,
> then Google Cloud.
> Leaving the local machine follows the standing rule `LXO` in `AGENTS.md`:
> local resources first,
> external ones once 60% or more of any one resource is in use or the work cannot run locally.

## The two things this page designs

The Google Cloud backend is a fifth `mvm` backend,
selected as `--backend gcloud`,
that runs one machine through Google's `gcloud` command.
It uses spot VMs first and standard VMs when spot is refused for capacity,
uses IAP or external addressing as the owner answers,
waits for or refuses Google's quota,
runs `run-commit`,
and removes every machine and disk it makes.
Its contract is the existing `Backend` contract in `package/mvm/cli/src/backend/types.ts`:
`create`,
`clone`,
`destroy`,
`destroyAll`,
`list`,
`leftovers`,
`exec`,
`pushFile`,
`pullFile`,
`shell`,
`run`,
`sizes`,
`update`,
and `runCommit`.

The virtual provider is a sixth backend,
selected as `--backend local-beam-gcloud`,
that tries the local `libvirt` backend,
then `beam`,
then `gcloud`.
It validates the request once,
measures the local resources,
records which provider each machine went to,
routes every follow-up call through that record,
and names the provider in its answer and its listing.
It also sweeps every provider when a destroy or cleanup runs,
so a machine made on any provider of the chain is found and ended.

The rule that every call names a backend stays.
There is still no default:
`resolveBackendKind` in `package/mvm/cli/src/backend/registry.ts`
still refuses a call that names neither `--backend` nor `MVM_BACKEND`,
and the MCP `backend` argument is still required by `package/mcp/mvm/src/backend.ts`.
The caller names `local-beam-gcloud` on follow-up calls too,
and the virtual provider reads its record to reach the real provider.
Naming `libvirt`,
`beam`,
`gcloud`,
`hetzner` or `ovh` directly keeps today's behavior:
that backend is used and no virtual routing happens.

## What the virtual provider is called

The backend kind is `local-beam-gcloud`.

That word tells a reader who knows only `git commit` and `git push` the whole order in the command:
this machine,
then Beam,
then Google Cloud through `gcloud`.
It also stays distinct from `libvirt`,
which is the local virtualization technology and not the chain itself.
The words considered and not chosen were:

- `virtual`:
  it is the owner's phrase and it reads as a virtual machine or virtualization,
  so a stranger cannot tell it from `libvirt`;
- `auto`:
  it says automatic choice but not what is chosen,
  and the order is the one thing a caller needs to predict;
- `fallback`:
  it says some failure moves to another provider but not which provider or order.

The `BackendKind` union in `package/mvm/cli/src/backend/types.ts` gains `'gcloud'` and `'local-beam-gcloud'`.
The registry description and the CLI help footer in `package/mvm/cli/src/cli.ts` list both,
and the MCP `BACKEND_ARGUMENT` in `package/mcp/mvm/src/backend.ts`
lists both and says that under `local-beam-gcloud` the record routes follow-ups,
while a concrete backend still has no record to route by.
The wrapper's guest records in `package/git-policy/cli/bin/mvm-guest-backend.ts` and
`package/zfs/request-to-openzfs-kernel-device/e2e/guest-backend.ts` also gain both kinds.
A backend word is still a word and not a default:
a pasted example with no backend still reaches no provider.

## The provider record, and a crash in the middle of a create

The record of one machine's provider lives under the account's `mvm` data folder,
`DATA_DIR` in `package/mvm/cli/src/config.ts`,
which is `~/.local/share/mvm`.
The folder is `provider-records`,
so the full path is `~/.local/share/mvm/provider-records/<name>.json`,
where `<name>` is the validated machine name without `mvm-`.
The name is validated before the path is built,
so no name can escape the folder.
`MVM_PROVIDER_RECORDS_DIR` moves the folder for tests and throwaway homes,
the way `MVM_OVH_DATA_DIR` and `MVM_HCLOUD_DATA_DIR` move their key folders.

One record holds:

- `version`:
  the record format version;
- `name`:
  the machine's name without `mvm-`;
- `provider`:
  `libvirt`,
  `beam`,
  or `gcloud`;
- `state`:
  `creating` or `ready`;
- `attempt`:
  a random identifier for one create attempt;
- `createdAt`:
  an ISO 8601 timestamp with offset;
- `pid` and `processStart`:
  the owner process,
  so a later call can tell a live create from a crashed one;
- `zone`:
  the Compute Engine zone for a `gcloud` machine;
- `project`:
  the Compute Engine project for a `gcloud` machine;
- `providerName`:
  the provider's own name for the machine,
  which is `mvm-<name>` on `beam` and `gcloud`,
  and `<name>` on `libvirt`.

The project id stays in the record because a follow-up call must reach the same project,
and it is never printed:
every diagnostic masks it to its first two letters and an ellipsis,
as `bl...`.

The order of a create is what makes a crash survivable:

1.  Validate the name against every provider in the chain.
2.  Check that no record and no provider listing already holds `mvm-<name>`.
   A name already held by any provider is refused and nothing is created.
3.  Write the record with state `creating` and the chosen provider,
   atomically:
   write a temporary file in the same folder,
   flush it,
   rename it over `<name>.json`,
   and flush the folder.
   The file is created with an exclusive create first,
   so two creates of one name cannot both claim it.
4.  Call the chosen provider's create.
5.  On success,
   write the record again with state `ready`,
   the provider's name and zone,
   using a temporary file and atomic rename.
6.  On failure,
   interruption or deadline,
   remove what the provider may have made,
   wait until the provider's listing finds no machine of that name,
   and only then remove the record.
   If that removal cannot confirm the machine gone,
   leave the `creating` record in place and say so.

A crash can land between any two steps:

- Before step 3,
  no provider call has been made,
  so no machine exists.
- Between step 3 and step 4,
  the record says `creating` and no machine exists on the provider.
- Between step 4 and step 5,
  the record says `creating` and the provider holds a machine under `mvm-<name>`.
- After step 5,
  the record says `ready`.

Every virtual operation reads a `creating` record as unresolved first.
If `pid` is alive and its process start matches,
another create is still in progress and the call refuses rather than racing it.
Otherwise the call reads the recorded provider's listing for `mvm-<name>`:

- if the machine exists,
  the call writes `ready` with the provider's name and continues,
  so `exec`,
  `push`,
  `pull` and `shell` reach the machine the crashed create made,
  and a repeated `create` adopts that machine and reports it;
- if no machine exists,
  `exec`,
  `push`,
  `pull` and `shell` refuse and say the create was interrupted
  and left no machine,
  while `destroy` and `list` remove the stale record after confirming the provider has none,
  and a new `create` replaces the stale record with a fresh attempt.

A temporary file left by a crash before its rename is named with a leading dot
and ignored by readers;
the next atomic write removes it.
A lost or corrupt record is not fatal to cleanup:
the provider listings are the authority for which machines exist,
so virtual `list`,
`destroy`,
`destroyAll`,
`leftovers` and `cleanup` search all three providers by name and never rely on a record alone.
A record is a routing hint for a follow-up call,
and the listings are the proof that a machine is gone.
A virtual follow-up that finds no record first asks each provider's listing for `mvm-<name>`:
one match is adopted into a record and used,
no match is a refusal naming the machine,
and two matches on different providers is a refusal naming both providers and asking for `destroy`,
which ends both.

The tests for this module use a disposable `MVM_PROVIDER_RECORDS_DIR`,
inject the provider stand-ins and the clock,
and plant a crash at each boundary above:
before the creating write,
after the creating write,
after the provider create but before the ready write,
and after the ready write.
Each case checks that a repeated operation either adopts the machine or reports the interrupted create,
and that cleanup ends every machine the stand-in holds.

## The local step and how it measures `LXO`

The local step uses the existing `libvirt` backend.
Before a create chooses local,
it decides whether the work may run locally.
The first check is whether the work can run locally at all:

- the platform must be Linux;
- `/dev/kvm` must exist and be usable;
- `virsh` and `qemu-img` must be found by the same host-tools check the libvirt backend uses;
- the request must be one the local backend can honour:
  ReactOS,
  `--screen on`,
  `--network none`,
  and a local custom template are local-only requests,
  so when the local backend cannot run,
  the call refuses and does not send them to a cloud.

The second check is the `LXO` threshold.
Rule `LXO` says local resources come first,
and external ones are preferred once 60% or more of any one resource is in use.
The local probe reads the following resources at the moment of the create,
using only reads on this host:

- **CPU**:
  two reads of `/proc/stat` at least 250 ms apart,
  whose busy fraction is `(totalDelta - idleDelta) / totalDelta`,
  where `idle` is `idle` plus `iowait` and `total` is all fields;
- **memory**:
  `(MemTotal - MemAvailable) / MemTotal` from `/proc/meminfo`,
  using `MemAvailable` and not `MemFree`,
  because reclaimable cache is not memory pressure;
- **swap**:
  `SwapTotal - SwapFree` over `SwapTotal` from `/proc/meminfo`,
  skipped when `SwapTotal` is zero;
- **disk**:
  used blocks over total blocks from `node:fs/promises` `statfs` on the
  filesystem holding `DATA_DIR` and on the filesystem holding the current worktree,
  because guest disks live under `DATA_DIR` and builds write in the worktree;
- **GPU memory and utilization**,
  when a GPU device is present:
  the values from `nvidia-smi --query-gpu=memory.used,memory.total,utilization.gpu`
  when that program exists and answers,
  with the same 60% test on memory used over total and on utilization.

A resource is at the threshold when `used * 100 >= 60 * total` (or `used / total >= 0.6`),
so exactly 60% counts as at or above.
Any one resource at or above the threshold sends the request to Beam.
The readings are logged with the resource name,
the used and total values,
the fraction,
and the source file or program,
so a person can see why a machine did not run locally.
A resource whose file or program is absent is recorded as not available,
and does not by itself send the work away;
a resource that cannot be read is recorded as unknown and does not by itself send the work away,
except that the local toolchain or `/dev/kvm` being unavailable is the "cannot run locally" case above.
The probe reads no network load and no process count,
because neither is a local capacity boundary this host allocates against;
that limit is named here so a reader knows it was left out on purpose.

The probe is a pure reader with injected paths:
`/proc/stat`,
`/proc/meminfo`,
`statfs`,
and the optional `nvidia-smi` call.
Unit tests pass fixture texts and numbers for 59%,
60% and 61%,
zero swap,
missing files,
unparseable lines,
and a failing `nvidia-smi`,
and hold that no test starts synthetic load.
A real create runs the same probe and logs the readings before choosing.

If the request is local-only and the local threshold is met,
the virtual provider refuses and names the resource and fraction that sent it away,
because `LXO` says work never waits for room and the other providers cannot run that request.
If the request can run externally and the local precheck admits it,
the virtual provider tries local first.
A local create that fails because the local backend cannot allocate what it needs,
for example missing KVM,
a failed session daemon start,
a full disk,
or a memory allocation refusal,
is treated as "cannot run locally" and moves to Beam.
A local create that fails for a request reason,
such as a name already held,
a bad image or a refused argument,
is reported and does not move to another provider.
A local machine that was made is recorded as `ready` with provider `libvirt`.

The local resource code lives in a new module `package/mvm/cli/src/backend/local-resources.ts`,
with its unit test beside it.
The threshold is a named constant in that module,
not a literal at a call site,
and its value cites `AGENTS.md` rule `LXO`.

## Exactly what Beam answers mean capacity and outage

The Beam backend already classifies some failures in `package/mvm/cli/src/backend/beam/failure.ts`
and `package/mvm/cli/src/backend/beam/create.ts`.
The virtual provider reuses those exact predicates,
and the Beam backend exports a small tagged failure result so the virtual provider does not parse a thrown message.

### Capacity and the account's vCPU limit trigger the overflow

A Beam create answer triggers the move to Google Cloud when either of these is true:

- `isCapacityRefusal(answer)` is true.
  It lower-cases both streams and returns true when the text contains one of:
  `no capacity`,
  `out of capacity`,
  `capacity exhausted`,
  `no spare capacity`,
  `no_spare_capacity`,
  `insufficient capacity`,
  `resource exhausted`,
  `resource_exhausted`,
  `no spot`,
  `spot unavailable`,
  `spot tier is unavailable`,
  `status": "capacity`,
  or `code="capacity"`;
  or when the text contains `spot` together with one of `capacity`,
  `unavailable`,
  `exhausted`,
  `no spare`,
  `sold out`,
  or `out of stock`.
- `isAccountQuotaRefusal(answer)` is true.
  It returns true when the lower-cased text contains `concurrency_limit_reached` or `cpu quota exceeded`,
  the words Beam's gateway used when the Developer plan's 30 running vCPUs were full on 2026-12-17.

The account-vCPU refusal is handled by Beam's own quota wait today.
Under the virtual provider,
the virtual step calls Beam with `quotaWaitSeconds: 0`,
so Beam removes any machine its create left and returns the account-quota refusal at once instead of waiting.
The virtual provider then tries Google Cloud,
which is the owner's "capacity or the account's vCPU limit" rule.
A direct `--backend beam` create keeps its existing behavior,
including its `--quota-wait-seconds` wait.

`isSharedSizeRefusal(answer)` is not a virtual overflow trigger.
It is Beam's own answer that the shared tier supports at most some size,
and Beam's create already uses it to try the `performance` tier.
It becomes an overflow only when the final tier's answer is a capacity or account-quota refusal.

`isNameTakenRefusal(answer)` is not an overflow trigger either.
A Beam name already exists message means another machine holds the name,
so the virtual provider fails immediately and removes nothing,
matching Beam's own rule that another caller's machine is left alone.

### An outage triggers the overflow

The virtual provider treats these Beam answers as an outage:

- `answer.timedOut` is true:
  including the create deadline of 300,000 ms in `package/mvm/cli/src/backend/beam/create.ts`,
  the listing deadline of 60,000 ms in `package/mvm/cli/src/backend/beam/machine-presence.ts`,
  the remove deadline of 120,000 ms in the same file,
  and any other Beam command's deadline;
- `answer.status` is undefined because the command ended by a signal and wrote no status;
- the command exited nonzero and none of the predicates above matched:
  this covers an API failure,
  an authentication or permission failure from Beam's service,
  an unreadable gateway answer,
  and any other error text Beam's command returned
  that is not capacity,
  account quota,
  shared size,
  or name taken;
- the command exited zero but its standard output was not the JSON mvm reads,
  which `parseBeamJson` in `package/mvm/cli/src/backend/beam/records.ts` reports as an unreadable answer;
- the `beam` command could not be started at all
  (`ExecutableNotFoundError` from `package/mvm/cli/src/spawn-errors.ts`),
  because the provider is unavailable on this host.
  A malformed `MVM_BEAM_COMMAND` value is a local configuration error and is reported rather than treated as an outage.

A read of Beam's listing that fails during a create is also an outage.
A listing that fails during virtual `list`,
`destroy`,
`destroyAll` or `leftovers` does not silently prove absence:
that operation reports Beam's failure and does not claim the machine is gone,
while the other providers' listings still report their own machines.

Every failure of a provider is logged with the provider's masked words,
and a final failure names every provider tried and why each did not take the machine.
The masked words are produced by `maskBeamText` for Beam and by the new `maskGcloudText` for Google Cloud,
which keeps project ids,
account names,
addresses,
UUIDs,
and provider links out of output.

## The Google Cloud backend

### Configuration, names, locations and prices

The backend lives under `package/mvm/cli/src/backend/gcloud/`.
It drives the `gcloud` command,
as `package/mvm/cli/src/backend/beam/` drives `beam`,
so the account credential stays in `gcloud`'s own configuration and mvm never reads it.
`MVM_GCLOUD_COMMAND` names the executable and leading arguments as a JSON array,
the way `MVM_BEAM_COMMAND` does,
so tests use a stand-in and a host can point at another install.

Its tunables are:

- `MVM_GCLOUD_PROJECT`:
  optional project id,
  otherwise read from `gcloud config get-value project`;
  the value is masked in every message and log;
- `MVM_GCLOUD_ZONES`:
  ordered zone list or comma-separated list,
  otherwise the zones of the default region read from `gcloud compute zones list`;
- `--location` and the environment precedence match the other cloud backends;
  a region name expands to its zones in `gcloud compute zones list` order;
- `MVM_GCLOUD_MACHINE_TYPE`:
  optional machine type override,
  the backend's word for `--server-type`;
- `MVM_GCLOUD_NETWORK`:
  the chosen network route from the owner answer,
  either `iap-nat` or `external-ip`;
- `MVM_PROVIDER_RECORDS_DIR`:
  moves the virtual provider's record folder.

The default zone list is the zones of `northamerica-northeast1`,
the region whose measured spot price on 2026-12-19 was the lowest fitting one
in `doc/planning/google-cloud-in-place-of-beam.md`
(`n4-highcpu-4` at 0.02964 USD per hour),
until the owner answers the region question.
`--location` and `MVM_GCLOUD_ZONES` replace it in the order given.
The project id is never printed,
and the backend passes no `--project` word of its own unless a caller gave `MVM_GCLOUD_PROJECT`;
otherwise `gcloud`'s configured project is used.

Google Compute Engine names must be lowercase letters,
digits and hyphens,
start with a letter,
end with a letter or digit,
and have at most 63 characters.
The `mvm-` prefix plus the caller's name must satisfy that rule,
so `validateGcloudName` refuses uppercase,
underscores,
leading digits after the prefix,
and names over the length limit.
The virtual provider validates a name against `gcloud`'s rule before any provider is asked,
so a name it accepts can reach any provider in the chain.

Prices stay in a table in `package/mvm/cli/src/backend/gcloud/config.ts`,
beside the day they were read,
as Beam's do.
The 2026-12-19 values in `doc/planning/google-cloud-in-place-of-beam.md` are the first table:
`n4-highcpu-4` in `northamerica-northeast1` at 0.02964 USD per hour spot,
`n4-standard-4` at 0.03512,
`c3-highcpu-4` at 0.04148,
`c4-highcpu-4` at 0.039808,
`e2-standard-4` at 0.05756,
and the `us-central1` rows recorded there.
The create line names the type,
the provisioning model,
the region or zone,
the rate table's read date,
and the hourly figure excluding tax.
The standard rate is not in the measured table yet;
the probe round measures the standard price for the chosen type on its day,
and until that value exists a standard create says the standard price is unmeasured rather than inventing one.
The Cloud Billing Catalog API is not used in the first build:
it needs billing-account access and an enabled API,
while the pinned table matches Beam's existing behavior and prints its read date.
The tradeoff is that a pinned table can be stale;
the probe and later rounds update it with a date.

### Sizes and machine types

`mvm --backend gcloud sizes` reads the real machine types with `gcloud compute machine-types list --format=json`,
filters to types that meet both floors in the selected zones,
and joins that list with the pinned price rows.
A create with no numbers asks for the default floors of 4 vCPUs and 8 GiB from
`package/mvm/cli/src/backend/size-request.ts`.
A `--vcpus` or `--memory` floor is at least that number,
as on every cloud backend.
The cheapest fitting type by the whole hour in the pinned table wins;
without a price row for a type,
the smallest fitting type by vCPUs and then memory is the fallback and the line says the price was not read.
`--server-type` and `MVM_GCLOUD_MACHINE_TYPE` name a machine type outright,
and a named type is used exactly as typed,
with a refusal naming both ways if floors are also given.
A clone refuses `--server-type`,
as OVHcloud and Hetzner do,
because it keeps its source's disk and size.
`northamerica-northeast1-a` lacks `c3-highcpu-4`,
so the zone walk skips a zone that does not offer the chosen type,
the way OVHcloud's region walk skips a region without a flavor.

### Create: spot first, standard on refusal, quota wait

One create makes an instance with:

- the machine type chosen above,
  or a custom N or E type when the floors exceed every predefined type,
  with the custom type's premium computed from the pinned rate formula and named on the line;
- the `ubuntu-2404-lts-amd64` image family from project `ubuntu-os-cloud`,
  unless `--image` names another public image or a custom image;
- a 20 GiB `pd-balanced` boot disk,
  matching the local default disk size in `package/mvm/cli/src/config.ts`;
- `--labels=mvm=true,mvm-round=<prefix>` where the round prefix is the first
  three characters of the name when the name has the round shape,
  and plain `mvm=true` otherwise;
  labels are on the instance and its boot disk so a sweep finds both;
- `--no-service-account --no-scopes`,
  which `gcloud compute instances create --help` of 596.0.1 describes as the
  way to create an instance without an attached service account and without default API access scopes,
  so the guest receives no project credential;
- no external address when the owner chooses IAP and Cloud NAT,
  or an ephemeral external address when the owner chooses external IP;
- the host's SSH public key in metadata for the fixed account `ubuntu`,
  with the private key staying on this host and never copied to the guest.

The provisioning model starts as `--provisioning-model=SPOT --instance-termination-action=DELETE`.
The delete termination action means a preempted spot machine is deleted instead of stopped,
so no stopped machine and its disk keep billing after preemption.
On a capacity failure,
the same create is tried with the standard provisioning model
(`--provisioning-model=STANDARD`) in the same zone.
A capacity failure on standard moves to the next zone in the location list.
A quota failure is not a capacity failure:
spot and standard consume the same CPU quota in this project because `PREEMPTIBLE_CPUS` is zero,
so a quota failure waits or refuses instead of asking for standard.

The failure classifier reads the codes from the installed `gcloud` source and its JSON or text error:
`ZONE_RESOURCE_POOL_EXHAUSTED`,
`ZONE_RESOURCE_POOL_EXHAUSTED_WITH_DETAILS` and `QUOTA_EXCEEDED` appear in
`/opt/google-cloud-cli/lib/googlecloudsdk/api_lib/compute/utils.py:416` in `ShouldUseYaml` and `IsQuotaExceededError`
(GPU error codes such as `GPU_ZONE_RESOURCE_POOL_EXHAUSTED` are not used by this backend).
`alreadyExists` or a name conflict refuses without removing another caller's machine.
`QUOTA_EXCEEDED` starts the quota wait.
A permission,
authentication,
zone-not-found or malformed-answer failure is reported and asks for no other zone or tier.

The quota wait reuses the existing `--quota-wait-seconds` option and its semantics:
no option waits until the provider accepts the request or the process receives `SIGINT` or `SIGTERM`,
zero fails at once on the refusal,
and a positive number waits at most that many seconds.
The wait retries the same request every second,
prints once when it starts and once when it is accepted,
and on its deadline names the provider's own quota message,
the quota the project reports through `gcloud quotas info describe`,
how many running mvm machines stand under the caller's prefix and under `mvm-` on each provider,
and that ending one lets the call work again.
No quota number is written into mvm as a constant:
the global `32` vCPU reading and the regional `200` reading of 2026-12-19 are history in the planning file,
and the limit comes from the provider's answer or its quota read at run time,
following rule `OLR`.
The wait uses the same signal handling and create cleanup as Beam.
A create that fails,
is interrupted,
ends at its deadline,
answers unreadably or reports a machine in an error state removes the
instance of the requested name when the listing holds one,
except a name-conflict refusal,
and waits until the listing no longer holds it.
The removal deletes the instance and its boot disk,
since the boot disk auto-deletes with the instance on an ordinary create;
the cleanup reads the disk list too and removes any disk with the same `mvm`
labels and name that the failed create left.
When the removal itself fails,
the error names the provider's list and destroy commands by the actual backend word `mvm --backend gcloud`,
and the virtual provider's final sentence still offers `mvm --backend local-beam-gcloud destroy <name>` as the sweep.

### Exec, shell, push, pull and IAP

`mvm --backend gcloud exec` runs a command through
`gcloud compute ssh --tunnel-through-iap --zone <zone> --ssh-key-file <key> --command <line>`,
or without the IAP flag when the owner chooses an external address.
`mvm --backend gcloud shell` opens an interactive session the same way,
which Beam cannot do.
The host key policy is kept in a file under the backend's data folder,
and a new ephemeral machine's host key is recorded after its first connection;
the machines have no secrets to lose,
but checks do not disable verification silently.

`mvm --backend gcloud push` and `pull` use
`gcloud compute scp --tunnel-through-iap --compress --zone <zone> --ssh-key-file <key>`
for one file,
or the same compressed chunk route over `gcloud compute ssh` when a file is
large enough that IAP's bulk guidance or the CLI message limit applies.
The backend records the two documented IAP limits:
IAP TCP forwarding is not intended for bulk data transfer and can rate-limit heavy users,
and it disconnects sessions after one hour of inactivity.
A long silent command therefore needs a keep-alive line or periodic output,
and a transfer larger than a tested bound uses chunks with a deadline.
The probe measures startup and a small push and pull through the chosen route;
the transfer bound is later sized from that measurement rather than typed from memory.
Standard input is forwarded on `exec` by handing `gcloud compute ssh` this process's standard input;
`standardInput: 'end'` closes it.
`pushFile` writes the absolute guest path through `scp`;
on Ubuntu the account is `ubuntu`,
and the shared folder `/mnt/shared` is made once by the guest setup,
as on OVHcloud and Beam.

### List, destroy, leftovers, clone, update and run

`mvm --backend gcloud list` calls `gcloud compute instances list --format=json` across the configured zones,
keeps names carrying the `mvm-` prefix,
and reads only the name,
zone,
status,
machine type,
and labels mvm needs.
Every provider identifier,
project id,
address,
email and link is masked before it reaches a message or a log;
the listing prints the machine name,
state,
size,
and zone (the region part),
never the project id.

Because Compute Engine names are unique per zone and not across zones,
a destroy by name searches every configured zone.
If one zone holds the name,
it deletes there;
if more than one zone holds it,
it deletes every one of that name across the configured zones,
as OVHcloud ends every machine a name holds there,
and says how many it ended.
`destroy` confirms the machine gone with two listing reads an interval apart,
as Beam's destroy does,
and confirms its boot disk gone too,
unless the disk is a `run-commit` template disk that is meant to stay.
The wait's bound is sized from the probe's measured delete time,
never less than the two reads the rule requires.
`destroy --all` sweeps every `mvm-` instance and its disks in the configured zones,
and reports any it could not confirm.
`leftovers` lists the folders no provider holds,
using the existing `cloud-machine-folder.ts` helpers,
and for `gcloud` also names any labelled disk or snapshot whose instance is gone;
`destroy --all` removes the labelled disk leftovers,
while a `run-commit` template disk is named as a template and kept unless `update` or an explicit sweep removes it.
Since 2026-12-25 a kept template disk expires 24 hours after it was made and a gcloud command that lists disks ends expired ones in the background;
the rule stands in `package/mvm/cli/README.md` under the Google Cloud `run-commit` template and in `package/mvm/cli/doc/what-a-google-cloud-run-commit-keeps-between-runs.md`.
A destroy that cannot confirm says so,
names `mvm --backend gcloud list` and `mvm --backend gcloud destroy <name>`,
and ends nonzero,
like the other cloud backends.

`clone` snapshots the source disk with `gcloud compute snapshots create`,
creates a new instance from the snapshot,
boots it,
and deletes the temporary snapshot on the way out,
including when the clone fails.
It refuses `--server-type` and honours the source's size and zone;
a source outside the configured zone list refuses plainly.
`update` checks the `gcloud` credential and project by a read-only listing or `gcloud auth list`,
and reports the current image and the pinned price table's read date;
it builds nothing locally.
`run` uses the existing `ephemeralRun` helper in `package/mvm/cli/src/backend/ephemeral-run.ts`,
passing `gcloud` as the ops kind,
so the ephemeral machine is created,
used,
and destroyed with the existing signal and failure handling.

## `run-commit` and the wrapper gate under the virtual provider

### What `run-commit` is today

`mvm run-commit` is implemented only on Beam today:
`package/mvm/cli/src/run-commit-command.ts` refuses every backend whose
`runCommit` is undefined with the message `mvm run-commit runs only on the beam backend`,
and `beamRunCommit` in `package/mvm/cli/src/backend/beam/run-commit.ts` does the whole job.
Its preflight refuses an uncommitted or untracked worktree,
checks the configured remote for the pushed commit,
strips credentials from the remote URL,
locks the worktree's template,
makes a fresh ephemeral machine from the worktree's prepared template,
runs the guest checkout and toolchain preparation script,
streams the command,
pulls named result files,
updates the template from the machine's root,
and destroys the machine on success,
failure or signal.
A named result file that cannot be pulled makes a successful command exit 1.
A destroy that cannot confirm the machine gone keeps the command's status
when it failed and makes a successful run exit 3.

### The provider-neutral run-commit core

The Beam code is split into a provider-neutral core under `package/mvm/cli/src/backend/run-commit/`
and a provider port that each backend implements.
The core owns:

- the commit preflight and remote reachability check from `package/mvm/cli/src/backend/beam/commit-source.ts`,
  `commit-remote.ts`,
  `commit-published-at-remote.ts` and `commit-git-query.ts`;
- the local template lock from `package/mvm/cli/src/backend/beam/run-commit-lock.ts`;
- the derived template and ephemeral machine names from `package/mvm/cli/src/backend/beam/run-commit-machine-name.ts`,
  including the worktree path hash and the two-letter round prefix;
- the guest checkout and preparation script built from `package/mvm/cli/src/backend/beam/commit-checkout.ts`,
  `run-commit-toolchain.ts`,
  `run-commit-work-needs.ts`,
  `run-commit-package-needs.ts`,
  `run-commit-android-toolchain.ts`,
  `run-commit-lock.ts` and `toolchain-pins.ts`;
- result pull handling from `package/mvm/cli/src/backend/beam/run-commit-results.ts`;
- the shared teardown object,
  signal handling,
  the may-still-stand sentence,
  and the exit status rules.

A provider port supplies:
`listTemplates`,
`createTemplate`,
`removeTemplate`,
`createMachine` with an optional template name,
`streamCommand`,
`pullFile`,
and `destroyMachine`.
The Beam port wraps the existing functions and keeps the current `beamRunCommit` answers and errors.
The Google Cloud port uses the persistent boot disk chosen for Q4 if the owner chooses it:
the worktree template is a boot disk named from the worktree hash,
labelled `mvm=true` and `mvm-template=<hash>`,
created from the Ubuntu image on the first run and attached to a fresh
ephemeral instance on later runs with `--no-boot-disk-auto-delete`.
The instance is deleted after the command while the template disk stays.
A create failure,
an interrupted run or a failed command removes the ephemeral instance and leaves the template disk,
as Beam leaves its template;
a failure before the template disk existed removes the disk it made.
A local lock serialises callers of one worktree on this host.
A second host's concurrent use of the same template disk is refused by Compute Engine's single-writer disk attachment,
which the port reports as a busy template rather than corrupting it;
one caller waits for the lock or uses `--name` for another template.
The machine image alternative limits creation to six images per hour and six instances per image per hour,
as the planning file records,
so it cannot carry a round's several runs without waiting.
The fresh-from-public-image alternative repeats the whole preparation on every run and is the slowest;
the probe's startup and preparation times decide whether it is acceptable.

### Local `run-commit`

The virtual provider's chain starts local only when the local backend can do the operation.
Today `libvirt` has no `runCommit`,
so the build includes a libvirt port in its own round,
reusing the provider-neutral core and the local backend's `create`,
`exec`,
`pushFile`,
`pullFile` and `destroy`.
Its template is a per-worktree qcow2 disk under `~/.local/share/mvm/run-commit/`,
created from the same Ubuntu base template the local backend already bakes.
A run boots an overlay backed by that template,
runs the same checkout and preparation script through the guest agent,
pulls results through the local file route,
and replaces the template atomically from the machine's cleaned disk while holding the template lock.
The local run uses this host's CPU,
memory and disk,
so the `LXO` probe runs before it,
and when the local threshold is met it moves to Beam.
A local-only image or screen request that cannot run on Beam is refused rather than sent to a cloud,
as above.

### The virtual `run-commit`

`mvm --backend local-beam-gcloud run-commit` runs the same preflight once,
then chooses the provider for the ephemeral machine in the chain order:

1.  local `libvirt`,
   when the `LXO` probe admits it and the local port exists;
2.  `beam`,
   when local cannot take the work or when Beam returns capacity,
   the account vCPU limit,
   an outage or a timeout from its create;
3.  `gcloud`,
   with spot first and standard on capacity refusal,
   and the `--quota-wait-seconds` wait or refusal when Google's quota is full.

The ephemeral machine is recorded with the provider that made it,
and the teardown and result pull use that recorded provider.
The same preflight refuses a dirty worktree or an unpushed commit before any provider is asked,
so a fallback never runs an unverified commit.
The template name is the same worktree hash on every provider,
so switching provider does not change which caller locks the same worktree.
The final answer names the provider that ran the command,
and a destroy failure names that provider and the command that ends it.
A Beam capacity or account-quota failure during `run-commit` cleans up the
Beam machine before the next provider is tried,
as `beamCreate` already does.
The virtual provider does not leave a machine alive between runs.

### What the wrapper gate does under the virtual provider

The wrapper gate is `native:rented:gate` in `package/git-policy/cli/bin/native-rented-gate.ts`,
with its machine steps in `package/git-policy/cli/bin/native-rented-machine*.ts`
and its guest facts in `package/git-policy/cli/bin/mvm-guest-backend.ts`.
It does not call `mvm run-commit`:
it calls `mvm create` with a chosen image and size,
then `mvm exec`,
`mvm push`,
`mvm pull`,
and `mvm destroy` for one machine that stays standing between calls.
Under `--backend local-beam-gcloud`:

- the gate's `create` passes the `LXO` probe and asks local first,
  then falls to Beam on capacity or outage,
  then to Google Cloud;
- the machine is recorded with the provider it landed on,
  and the gate's later `mvm exec`,
  `mvm push`,
  `mvm pull`,
  `mvm list`,
  and `mvm destroy` all name `--backend local-beam-gcloud` and reach it through the record;
- the gate's first line names the provider and the machine,
  and the listing rows name the provider after the state,
  so a reader sees where the round's machine stands;
- `native-rented-machine-create-of-the-round.ts` reads the prefix listing through the virtual provider,
  so a machine of the round on any provider refuses a second one;
- `native-rented-branch-cleanup.ts` and `native-rented-branch-task.ts` stop hardcoding `beam`:
  they resolve the backend the same way the gate does,
  so a branch cleanup lists and destroys the round's prefixes on every provider in the chain;
- `native-rented-machine-destroy-of-the-round.ts` lists the prefix through the virtual provider,
  destroys each name through it,
  and lists again before saying nothing of the prefix is left,
  so every machine the round made on local,
  Beam and Google Cloud is ended and proved gone;
- a failed or interrupted gate machine says which provider held it and prints the virtual destroy command,
  which sweeps all providers,
  and the actual provider's own command is named when that provider's destroy alone is the one that failed.

The gate's size and image choices per backend live in
`package/git-policy/cli/bin/native-rented-gate-machine-size.ts` and
`package/git-policy/cli/bin/native-rented-gate-machine-image.ts`.
The gate asks a backend with no named catalogue for eight vCPUs and sixteen GiB on local and OVHcloud,
but four vCPUs and sixteen GiB on Beam because the account has a concurrent-vCPU limit.
On Google Cloud and on the virtual provider it also asks four vCPUs and sixteen GiB,
because Google Cloud's global CPU quota is close to Beam's plan and the virtual provider may land on Beam.
`--flavor` is refused on `gcloud` and `local-beam-gcloud`,
as it is on Beam and libvirt,
naming the `--vcpus` and `--memory` words and the `mvm --backend ... sizes` command instead.
The gate's image line names the provider's own image:
Google Cloud's `ubuntu-2404-lts-amd64` family,
and the kernel line still prints the release the machine answers,
so a control that needs a kernel call names itself as not run rather than pretending the image promised it.
The zfs recipe's own guest record in `package/zfs/request-to-openzfs-kernel-device/e2e/guest-backend.ts`
gains the same `gcloud` and `local-beam-gcloud` entries for its guest steps,
with `powerCycles: false` for both cloud kinds,
as OVHcloud and Beam have,
because mvm never stops or resumes a rented machine.

The virtual provider also needs the local-only requests checked before a wrapper call:
`--screen on`,
`--network none`,
ReactOS and a custom template go only to `libvirt`,
so a virtual create for one of them runs only local and refuses when the local threshold or the local tools forbid it.

## Credentials, and what a rented machine holds

The Google Cloud backend uses the `gcloud` command's own account credential,
as the Beam backend uses Beam's own account credential.
mvm never reads `~/.config/gcloud`,
never copies a credential file,
and never puts a key in the repository or the encrypted store for this backend.
`MVM_GCLOUD_PROJECT` and the other `MVM_GCLOUD_*` names are tunables and not secrets;
`CREDENTIAL_NAMES_BY_BACKEND` in
`package/mvm/cli/src/backend/credentials-from-the-store.ts` gains empty lists for `gcloud` and `local-beam-gcloud`.

A rented Google Cloud machine holds no key:

- the create passes `--no-service-account --no-scopes`,
  so no service account is attached and no metadata token can be fetched;
- the host's SSH keypair is generated and kept on this host under the mvm data folder,
  and only its public half is placed in the instance metadata for the `ubuntu` account;
  the private key is never pushed into the guest;
- the guest gets no `gcloud` credential,
  no application default credentials,
  and no service account key file;
- the guest service account is excluded even though the project has an Editor binding,
  as the planning file notes;
- push and pull use the host key over `gcloud compute ssh` or `scp`,
  so no credential is written into the guest for file transfer;
- `mvm destroy` removes the instance,
  its boot disk,
  its temporary snapshot or failed-create disk,
  and does not leave a key or token behind on the provider.

The host SSH public key in metadata is removed when the machine is destroyed
where the provider still holds the instance,
and a machine destroyed with the instance takes its metadata with it.
The probe reads the guest's metadata server and confirms no service account token is issued,
and checks that no `/root/.config/gcloud` or key file exists in the guest.
The wrapper gate's guest preparation runs as the `ubuntu` account with `sudo --non-interactive --` for root steps,
the same pattern OVHcloud uses,
because `gcloud compute ssh` connects as the account's user and not as root.

## Cleanup of every machine a round made on every provider

Cleanup has two layers:
each operation cleans what its own failure or end left,
and every round sweeps what its prefix made across the whole chain.
The first layer is the existing contract of each backend,
extended to Google Cloud:

- every create that fails,
  is refused,
  is interrupted,
  ends at a deadline,
  answers unreadably or reports an error state removes the machine it may have made;
- a removal that cannot confirm the machine gone says so,
  ends nonzero,
  and names the commands to list and destroy it;
- `mvm run` and `mvm run-commit` share one teardown promise among the guard,
  the signal handler and the answer,
  and report `machineGone: false` when the destroy did not confirm it;
- a destroy returns only after two listing reads an interval apart find the machine gone,
  and for Google Cloud also confirms its disposable disk and snapshot are gone;
- a `run-commit` machine is ephemeral and its template disk is not a machine:
  a failed run removes its instance and the disk it created before a template existed,
  and leaves an existing template disk as Beam leaves its template.

The second layer is under the virtual provider:

- `list` reads all three providers' listings and prints every machine with its provider,
  so one round's `mvm --backend local-beam-gcloud list --prefix <prefix>`
  shows every machine that prefix holds on local,
  Beam and Google Cloud;
- `destroy <name>` reads the record if it has one,
  then searches every provider for `mvm-<name>`,
  ends every match on its own provider,
  confirms each gone,
  and removes the record only after every listing and provider agrees;
  a provider that cannot be read or whose destroy cannot be confirmed stops
  the record removal and makes the command end nonzero with that provider's name and command;
- `destroyAll` sweeps every provider and every labelled Google Cloud disk and
  snapshot that is not a kept `run-commit` template,
  and reports each failure without stopping the sweep of the others;
- `leftovers` lists every provider's machine folders and Google Cloud's orphaned labelled disks and snapshots;
- `ephemeralRun` and `run-commit` teardown use the recorded provider,
  and the may-still-stand sentence names the provider and a destroy command
  that ends it;
- the wrapper gate's round create,
  destroy and branch cleanup use the virtual backend's prefix listing and destroy,
  so a machine the round made on any provider is ended and proved gone before the round says nothing is left;
- the wrapper branch check's two cleanup slots stop assuming `beam`,
  as noted above;
- a run-commit template disk is swept by `destroy --all` only when the owner
  asks for a full sweep or when it is labelled orphaned,
  because it is a warm cache for a worktree and not a machine a round made;
  a failed or abandoned worktree template is named by `leftovers` and by `destroy --all` with its label,
  so a person can see what still bills.

The branch-scan rule stays:
while a machine of the round stands,
its label goes into no committed file,
no commit message and no issue,
and evidence names the round's prefix only.
The cleanup's own log may carry the prefix and counts,
never a live label or project id.
After the round destroys its machines,
the round reads the provider's own live listing for its prefix,
runs
`pants --no-pantsd run //package/mvm/cli:run -- scan-a-branch --base origin/main --live-listing <listing>`,
and mends anything it names.
A listing the round cannot obtain is not invented;
the report says the live-label class is unverified and names the merge-time scan as the deciding step.

## The probe, and its exact measurements

The owner chose to start with one probe machine in the project to measure startup,
disk weight and price.
This run creates none.
The probe is its own round and runs only after the owner answers the network
and IAM questions and performs the account steps they need.
The machine is a fresh round's temporary machine:
its name is generated with that round's two-letter prefix and a random suffix,
and the label stays out of every committed file until `mvm destroy` has
answered done and a listing of the prefix names no machine.

The probe measures the following,
and writes them to a probe record with the project id masked as `bl...`:

### 1. Machine and request

- `gcloud version`,
  with the date read;
- the exact `gcloud compute instances create` arguments,
  without project id or machine label,
  with `--provisioning-model=SPOT`,
  `--instance-termination-action=DELETE`,
  `--machine-type=n4-highcpu-4`,
  `--image-family=ubuntu-2404-lts-amd64`,
  `--image-project=ubuntu-os-cloud`,
  a 20 GiB `pd-balanced` boot disk,
  `--no-service-account --no-scopes`,
  the chosen network flags from Q1,
  and labels `mvm=true`;
- the chosen zone from Q3,
  recorded as its region and zone name;
- the `gcloud compute instances describe` fields for machine type,
  provisioning model,
  termination action,
  boot disk type and size,
  and network interface access type,
  with addresses and IDs masked.

### 2. Startup

The probe records monotonic timestamps and ISO 8601 wall-clock timestamps with offset for:

- `t0`,
  just before `gcloud compute instances create` starts;
- `t1`,
  when the create command returns successfully and the instance is reported running;
- `t2`,
  when the first `gcloud compute ssh ... --command true` answers successfully through the chosen route;
- `t3`,
  when `cloud-init status --wait` inside the guest exits zero;
- the guest's `uname -r` and `/etc/os-release` `PRETTY_NAME`.

The reported startup figures are `t1 - t0`,
`t2 - t1`,
`t3 - t0`,
and the kernel release,
each with its timestamp.
The probe does not boot twice for this first measurement;
a template boot time is measured in the gcloud `run-commit` round after the template choice is answered.

### 3. Disk weight

Inside the probe guest,
the probe records the exact command answers for:

- `uname -r`;
- `grep -w io /proc/cgroups`,
  with the enabled column;
- `cat /sys/fs/cgroup/cgroup.controllers`;
- a `systemd-run` scope with `IOWeight=100`,
  as the command below,
  and the simpler read of the scope's `io.weight` path if the shell path is empty,
  recording the exit status,
  the cgroup path,
  the file's presence,
  and its value;
- `cat /proc/mounts` filtered to cgroup2,
  and whether the `io` controller was enabled in the subtree.

The scope command the probe runs is:

```sh
# package/mvm/cli/doc/what-the-google-cloud-probe-measured.md (new probe record)
systemd-run --scope --slice=workload.slice --property=IOWeight=100 -- \
  sh -c 'cat /proc/self/cgroup; cat /sys/fs/cgroup$(cut -d: -f3 /proc/self/cgroup)/io.weight'
```

The probe answers whether `io.weight` exists in a fresh Compute Engine Ubuntu
guest and whether a systemd scope exposes it.
If it exists and a scope's value is accepted,
the `run-commit` round sets disk weight through the existing container-limit helper;
if it does not,
`run-commit` sends no disk weight and prints the one stderr line the helper already prints for Beam,
and the probe record says why.

### 4. Price

The probe records,

- the machine type,
  region and zone,
  provisioning model,
  boot disk type and size,
  and network route;
- the published spot and standard hourly rate for that machine type in that region,
  read from Google's pricing page on the probe day,
  with the page URL and the quoted passage;
- the boot disk price per GB-month and the address or NAT price when the chosen route bills one,
  read from their pricing pages on the same day;
- `t_start` and `t_end` for the whole billed life,
  the elapsed seconds,
  and the machine-hour charge computed with the one-minute minimum and per-second increments after it,
  plus the disk and network figures,
  excluding tax;
- the destroy command's answer,
  and that the instance and disk are gone.

The probe cannot read an invoice through `gcloud`;
the computed figure is the published-price estimate with its read date and quoted source,
and an invoice total stays open until a billing report or bill is read.
The probe also records the number of machines it created and destroyed
(one) and no live listing,
so no machine label enters a committed file.

### 5. Probe cleanup and checks

The probe destroys the instance with `gcloud compute instances delete <name> --zone <zone> --quiet`,
waits for two listing reads an interval apart with no such instance,
and checks `gcloud compute disks list` for the boot disk and for any disk carrying the probe labels.
The probe's own checks are the exit status of every recorded command,
its confirmation that the machine and disk are gone,
the absence of the project id and live label from the committed record,
and `pants --no-pantsd export-codegen //:check.files` before the branch is pushed.

## Dependencies, and one proposal for each

This work is TypeScript in `package/mvm/cli`,
`package/mcp/mvm`,
`package/git-policy/cli/bin` and `package/zfs/request-to-openzfs-kernel-device/e2e`.
No Rust crate is added or changed,
so no Cargo dependency is proposed.

### Google command line and provider APIs

- **Compute Engine access:
  `gcloud` CLI versus the Compute Engine REST API.**
  Proposed:
  drive `gcloud` 596.0.1 or the current release,
  with `--format=json` and its own account credential.
  Why:
  `gcloud` owns the login,
  the project,
  IAP and scp subcommands,
  and the JSON shapes for instances,
  disks,
  snapshots and machine types;
  it matches the Beam backend's pattern of driving Beam's own CLI and never reading Beam's credentials.
  Cost:
  error parsing depends on `gcloud`'s text and codes,
  which are read from the installed source and tested with a stand-in,
  and each call pays the CLI's startup.
  Not proposed:
  adding a Compute API client library and an auth library,
  which would add two npm dependencies and credential handling that the repository otherwise does not have.
- **Google APIs.**
  The backend reads and writes Compute Engine resources through `compute.googleapis.com`.
  The planning file records IAP enabled and the Compute quota reads made through `gcloud quotas info describe`.
  No Cloud Billing Catalog API is used in the first build,
  because the pinned price table carries the read date and avoids requiring billing-account access and another API;
  Cloud Billing Catalog is the alternative if the owner wants live prices later.
  Cloud Router and Cloud NAT for the IAP route are Compute Engine resources the owner creates;
  no Secret Manager,
  Artifact Registry or Container Registry API is needed,
  because images are public Ubuntu images and files move over SSH.
- **SSH.**
  Proposed:
  the host's existing OpenSSH client through `gcloud compute ssh` and `gcloud compute scp`,
  the same host dependency Hetzner and OVHcloud already need.
  Not proposed:
  a JavaScript SSH library,
  which would add a dependency and a second key implementation.

### Existing workspace libraries and Node built-ins

- `@monochromatic-dev/logger-core` for tagged logging,
  already used by every `mvm` backend.
- `@monochromatic-dev/caught-value-core` for caught-value text,
  already used by every backend.
- `@monochromatic-dev/async-time-core` for bounded waits and polling,
  already used by the Beam waits.
- `@monochromatic-dev/env-local-json-core` only if a tunable is read from the repository store;
  the first build reads the non-secret `MVM_GCLOUD_*` names from the environment and `gcloud`'s own configuration,
  so no new secret name is added.
- `nano-spawn` for starting `gcloud`,
  already used by `package/mvm/cli/src/backend/beam/runner.ts`.
- `@optique/core` and `@optique/run` for the existing CLI parser,
  already used by `mvm`.
- `node:child_process`,
  `node:fs/promises`,
  `node:crypto`,
  `node:path` and `node:os` built-ins for process start,
  atomic record files,
  `statfs`,
  random names and paths.
- `@monochromatic-dev/test-harness-core` for unit tests,
  already used by both packages;
  the Google Cloud stand-in in `package/mvm/cli/src/backend/gcloud/fixture.gcloud-cli-stand-in.ts`
  uses real captured `gcloud --format=json` shapes and error codes from the installed source,
  and every claim about real behavior notes whether it rests on that source,
  a real capture,
  or a stand-in.
- `qemu-img` and `virsh` for the local `run-commit` round,
  already the local backend's dependencies.
- No new npm dependency,
  no new Cargo dependency,
  and no new test framework is proposed.

## Build plan in rounds

Each round is a writer-sized task with its own checks.
The package tasks are run with Pants as the repository requires:
a build first,
then the package's lint and types check,
then its lint,
then its unit tests.
A package's build target is `pants --no-pantsd export-codegen //package/<path>:build`
and its other targets are named the same way.
The probe and the owner-account rounds are the only ones that reach Google Cloud,
and none runs in an unattended round that has not been authorized.

### Round 1: Owner account setup and the Google Cloud probe

Owner steps (not run by this design run):

- answer Q1 and Q2;
- enable IAP's firewall rule and grant the chosen principal the
  IAP-secured Tunnel User and Compute Instance Admin roles if IAP is chosen,
  or confirm the default-allow-ssh rule and external address quota if external IP is chosen;
- create the Cloud Router and Cloud NAT gateway if IAP and Cloud NAT are chosen;
- confirm the project used is `bl...` and that no quota,
  IAM or firewall change is made by the design run itself.

Writer round:
run the probe in "The probe,
and its exact measurements",
write the probe record with the project id masked and no live label,
destroy the machine,
confirm the instance and disk gone.
Done when:
the record holds every startup,
disk-weight and price reading with its timestamp and source,
the machine and disk are gone,
and no project id or live machine label is in the tree.

Checks:
the probe commands' exit statuses,
the two listing reads after destroy,
the `gcloud compute disks list` check,
and `pants --no-pantsd export-codegen //:check.files`.

Depends on:
the owner answers to Q1 and Q2 and the owner account steps.
Blocks:
the price and startup constants for the gcloud rounds;
the probe may run with the pinned preliminary table so rounds 2 and 3 can be written beside it.

### Round 2: Google Cloud backend base, records and listing

Scope:
new files under `package/mvm/cli/src/backend/gcloud/` for `config.ts`,
`runner.ts`,
`failure.ts`,
`records.ts`,
`machine-presence.ts`,
`destroy-and-list.ts`,
`credentials` wiring with empty credential lists,
and `sizes.ts`;
the `BackendKind` union and registry entry for `gcloud`;
the CLI help footer and backend list;
the `package/mcp/mvm` backend description and stub records for the new kind.
The runner starts `gcloud` with `--format=json`,
masks project id,
account,
addresses,
UUIDs and links,
and classifies errors using the codes read from the installed source.
List and destroy read and write no cloud machine in the unit tests;
a stand-in `gcloud` command returns captured shapes.

Done when:
`mvm --backend gcloud list` and `destroy` work through the stand-in,
masking tests pass,
zone search and two-read destroy confirmation are tested,
and `sizes` marks the cheapest fitting type from the pinned table.
Checks:
build,
`lint.types`,
`lint`,
`test.unit` for `package/mvm/cli`,
and build,
`lint.types`,
`lint`,
`test.unit` for `package/mcp/mvm`.

### Round 3: Google Cloud create, exec, push, pull, clone and quota wait

Scope:
create with spot first and standard on capacity,
quota wait and refusal from the provider's message or quota read,
machine type selection and custom type fallback,
network route,
host-only SSH key,
`--no-service-account --no-scopes`,
guest account and shared folder,
exec and shell through `gcloud compute ssh`,
push and pull through `gcloud compute scp` or compressed chunks,
run through `ephemeralRun`,
clone through a temporary snapshot,
update,
failed-create cleanup and disk removal,
and the may-still-stand sentences.
The walkthroughs in `package/mvm/cli/README.md`,
the MCP tool descriptions in `package/mcp/mvm/src/`,
and the `MVM_GCLOUD_*` tunables are documented.
An expensive live test may be added as `package/mvm/cli/src/backend/gcloud/provision.expensive.unit.test.ts`
and is excluded from the unit target,
like the OVH and Hetzner ones,
until the owner authorizes a billed run.

Done when:
the stand-in covers spot to standard fallback,
capacity to next zone,
quota wait and immediate refusal at zero,
name conflict with no removal,
failed create removing the instance and disk,
and every answer names the provider and masks the project id.
Checks:
build,
`lint.types`,
`lint`,
`test.unit` for `package/mvm/cli`;
build,
`lint.types`,
`lint`,
`test.unit` for `package/mcp/mvm`;
the probe's real create and destroy are rerun as the live check after the round.

### Round 4: The virtual provider, the provider record and `LXO`

Scope:
new `package/mvm/cli/src/backend/provider-records.ts` with atomic `creating` and `ready` writes and reconciliation;
new `package/mvm/cli/src/backend/local-resources.ts` with the `/proc` and `statfs` probes and the 60% threshold;
new `package/mvm/cli/src/backend/local-beam-gcloud/` with the chain,
name validation across providers,
local-only refusals,
Beam failure classification reuse with `quotaWaitSeconds: 0`,
record writes and crash recovery,
provider naming in `CreatedMachine`,
list,
destroy,
destroyAll,
leftovers and ephemeral-run teardown,
and the README and MCP descriptions of the record and the no-default rule.
The `BackendKind` union,
registry,
`credentials-from-the-store`,
`list-command.ts`,
`machine-may-still-stand.ts`,
and MCP stubs gain the kind;
a `VmInfo` provider field is printed after the state so the wrapper's first-word name parser still works.

Done when:
unit tests cover the record crash points,
adoption of a machine with no record,
two matches refusing,
every `LXO` resource at 59%,
60% and 61%,
missing or unreadable probes,
local-only refusal at the threshold,
Beam capacity,
account quota,
shared-size,
name-taken,
timeout,
signal and unreadable-answer cases,
quota wait on gcloud,
destroy sweeping all three providers,
and a create that every provider refuses for capacity telling the owner so
(a desktop notification and a line in the provider record),
because that refusal is when the owner adds AWS to the lineup
(the decision record of 2026-12-19,
"AWS joins the lineup when local,
Beam and Google Cloud are all full").
The red controls are shown by taking away each guard in turn:
the atomic rename test fails when the rename is removed,
the 60% boundary test fails at 59% or 61%,
and the cleanup test fails when one provider is left out of the sweep.

Checks:
build,
`lint.types`,
`lint`,
`test.unit` for `package/mvm/cli`;
build,
`lint.types`,
`lint`,
`test.unit` for `package/mcp/mvm`;
`pants --no-pantsd export-codegen //:check.files` before the push.

### Round 4a: The cheapest available machine, across providers and regions

The owner,
2026-12-19:
"Always choose the cheapest available machine.
This means we'd have to write more region code,
but it's fine."
(the decision record of 2026-12-19,
"The cheapest available machine is always chosen").

Scope:
the virtual provider orders every machine it may make,
each provider's fitting sizes in each region it can reach,
by hourly price,
spot before standard where spot is cheaper,
and makes the cheapest that answers;
a capacity or quota refusal moves to the next price up,
and the all-full notification of round 4 fires only when every one has refused.
This workstation stays first while every `LXO` resource is under 60%.
Prices come from each provider's own list:
Google Cloud's Cloud Billing Catalog for Compute Engine SKUs,
and Beam's published tier prices,
read at the choice or from a dated copy refreshed on a schedule,
never typed into the code,
and every answer names the price,
the region and the date the price was read.
Google Cloud's zone search orders regions by that price instead of by a fixed list.

Done when:
unit tests on stand-ins show the cheapest machine chosen across providers,
the next price up taken after a capacity refusal,
a stale or unreadable price list handled with a named fallback,
and the all-full notification only after every machine refused;
each guard shown red when taken away.
Checks:
build,
`lint.types`,
`lint`,
`test.unit` for `package/mvm/cli` and `package/mcp/mvm`;
`pants --no-pantsd export-codegen //:check.files` before the push.

### Round 4b: Containers wherever a host offers them, and only virtual machines for work that needs one

The owner,
2026-12-19:
"Container support was obviously necessary.
For all hosts who provide containers.
And work that can run containers shouldn't run in VMs!"
(the decision record of 2026-12-19,
"Work that can run in a container never runs in a virtual machine").

Scope:
each host mvm reaches that offers containers gets a container route
(Beam's container sandbox,
Google Cloud's container services,
this workstation's Podman,
and AWS once it joins);
whether Hetzner and OVH offer containers is read from their documentation,
and OVH stays unprovisioned by the owner's word.
A job runs in a container unless it declares a need only a virtual machine meets
(its own kernel or kernel modules,
`/dev/kvm`,
Podman inside the job,
or system calls a container's kernel lacks),
and the cheapest-first order of round 4a chooses among the offers of the kind the job needs,
with prices read from each host's own list.
The wrapper's kernel-facing tests,
the ZFS and btrfs guests and the emulators declare the virtual machine.

Done when:
unit tests on stand-ins show a container job taking the cheapest container offer and never a virtual machine,
a virtual-machine job taking the cheapest virtual-machine offer,
and a refusal moving to the next price up within the same kind;
one real container run at each new host,
cleaned up at its end.
Checks:
build,
`lint.types`,
`lint`,
`test.unit` for `package/mvm/cli` and `package/mcp/mvm`;
`pants --no-pantsd export-codegen //:check.files` before the push.

### Round 5: The wrapper gate and guest drivers under the virtual provider

Scope:
`package/git-policy/cli/bin/mvm-guest-backend.ts` gains `gcloud` and `local-beam-gcloud`;
the gate size and image files gain the gcloud and virtual answers
(4 vCPUs and 16 GiB on gcloud and virtual,
Ubuntu 24.04 family image);
`native-rented-branch-cleanup.ts` and `native-rented-branch-task.ts`
stop hardcoding `beam` and use the resolved backend;
`native-rented-machine*.ts` listings and destroy sentences name the provider and use the virtual sweep;
the zfs recipe's `guest-backend.ts` gains the two kinds;
`package/git-policy/cli/e2e/README.md` and the gate help lines describe the
new words and the round cleanup across providers.

Done when:
unit tests hold the new backend records,
the 4-vCPU gate choice on gcloud and virtual,
the `--flavor` refusal,
the resolved backend in branch cleanup and branch task,
the prefix listing and destroy through the virtual provider,
and the zfs recipe's refusal of power-cycle steps on the two cloud kinds.
The hardcoded-beam guard is shown red by restoring `'beam'` in the branch cleanup test and seeing the test fail.

Checks:
build,
`lint.types`,
`lint`,
`test.unit` for `package/git-policy/cli`;
the package's own `test:unit` target named by the brief for the wrapper's source;
build,
`lint.types`,
`lint`,
`test.unit` for `package/zfs/request-to-openzfs-kernel-device`;
and a live `native:rented:gate` run on the virtual backend after the probe,
destroying its machine and proving its prefix empty before the branch is merged.

### Round 6: Provider-neutral `run-commit` and the Google Cloud template

Scope:
extract the Beam `run-commit` core into `package/mvm/cli/src/backend/run-commit/`,
keep `beamRunCommit` behavior and answers through the Beam port,
add the Google Cloud port with the template choice the owner answers in Q4,
including persistent boot disk attach,
keep-disk instance delete,
failed-run disk cleanup,
template lock and orphan reporting,
`io.weight` support from the probe's answer,
and the virtual provider's `run-commit` preflight and ordering
(the cheapest-first order of round 4a,
a container wherever round 4b gives the job one,
this workstation first while it is admitted),
with the provider named in the answer and the machine recorded.
The `run-commit` CLI help and README stop saying the command runs only on
Beam and say which provider each chain step uses.

Done when:
the existing `run-commit.unit.test.ts` cases pass unchanged through the extracted core on the Beam port,
the stand-in tests cover a gcloud template's first run,
later run,
failed run,
interrupted run,
result pull,
template lock,
quota refusal,
spot-to-standard fallback,
and cleanup,
and the virtual order records the provider that ran.
The probe answer decides whether the `io.weight` branch is wired and tested;
if the probe found no `io.weight`,
the helper prints its one line and the test holds that it omitted the weight.

Checks:
build,
`lint.types`,
`lint`,
`test.unit` for `package/mvm/cli`;
build,
`lint.types`,
`lint`,
`test.unit` for `package/mcp/mvm`;
one live `mvm --backend gcloud run-commit` on a pushed commit after the owner authorizes the billed run,
followed by its destroy proof.

### Round 7: Local `run-commit` and the final virtual checks

Scope:
the local `libvirt` port for the provider-neutral `run-commit` core,
with the per-worktree qcow2 template under `~/.local/share/mvm/run-commit/`,
the local lock,
the `LXO` precheck,
and the atomic template replacement;
the virtual `run-commit` local branch;
README and package docs for the local template's cleanup;
the final documentation pass over the backend lists,
the MCP descriptions and the wrapper notes.

Done when:
a local `run-commit` runs a small command in a local guest,
pulls a named result,
updates its template,
and destroys its ephemeral machine,
and the virtual `run-commit` picks local first when the local probe admits it,
then the cheapest offer of the kind the job needs (container or virtual machine),
moving to the next price up on a refusal.
No test in this round makes a cloud machine.

Checks:
build,
`lint.types`,
`lint`,
`test.unit` for `package/mvm/cli`;
build,
`lint.types`,
`lint`,
`test.unit` for `package/mcp/mvm`;
`pants --no-pantsd export-codegen //:check.files` before the last push;
the merge-time branch scan and live-label proof.

## Questions only the owner can answer

These are ranked with pros and cons.
None is assumed by the build order:
the probe and the rounds that need an answer wait for it,
and the design names what would change if the other option wins.

### Q1. How Google Cloud machines reach the network

- **A:
  No external address,
  IAP tunnel for SSH and file transfer,
  and Cloud NAT for egress.**
  - Pros:
    no public SSH port and no external address quota use;
    matches the owner's words "IAP or Cloud NAT";
    every machine can still fetch GitHub and toolchains through NAT.
  - Cons:
    needs an IAP firewall rule,
    IAP-secured Tunnel User and Compute Instance Admin roles,
    and a Cloud Router and Cloud NAT gateway;
    Cloud NAT has an hourly and data charge;
    IAP is not intended for bulk transfer and disconnects after an hour of inactivity.
- **B:
  Ephemeral external address for SSH and egress.**
  - Pros:
    works with the project's existing default-allow-ssh rule and no new IAM,
    firewall or NAT resource;
    simpler and fewer moving parts;
    no NAT hourly charge.
  - Cons:
    SSH is exposed to the default rule's source range;
    consumes the regional external-address quota;
    the address is billed.
- Ranking:
  A > B,
  because A keeps SSH private and matches the owner's named route,
  while B saves account setup and NAT cost at the price of a public SSH exposure and address quota.

### Q2. Which Google principal and IAM roles the backend uses

- **A:
  The existing `gcloud` user login,
  with the IAP role added only if Q1 A wins.**
  - Pros:
    no new key file and no new long-lived credential on this host;
    the project already has the account's Editor binding;
    the same pattern as Beam's own account credential.
  - Cons:
    the host credential has broader rights than the backend needs;
    a person must grant the IAP role in the console if IAP is chosen.
- **B:
  A dedicated host service account with a local key file for `mvm`.**
  - Pros:
    the host credential can be limited to Compute Instance Admin and the IAP role;
    actions can be audited under their own principal.
  - Cons:
    creates and protects another key file on this host;
    needs owner IAM work and rotation;
    the guest service account is still excluded,
    so the separate principal is only for the host.
- Ranking:
  A > B,
  because A needs no new key or IAM work and already exists,
  while B narrows the host's rights but adds a key whose handling the owner asked to keep off machines.

### Q3. Default region and zone list for Google Cloud

- **A:
  `northamerica-northeast1`,
  all its zones.**
  - Pros:
    the measured cheapest 4-vCPU spot machine is here (`n4-highcpu-4` at 0.02964 USD per hour on 2026-12-19);
    its regional `CPUS` quota is 200 and family quota is 200;
    it has three zones so a capacity refusal can move.
  - Cons:
    not the project's currently configured `us-east1` region;
    needs the zone override on every command until it is the default.
- **B:
  `us-central1`,
  all its zones.**
  - Pros:
    measured quotas are 200 regional and 200 family;
    it has four zones;
    more zone fallback than Montreal.
  - Cons:
    its cheapest fitting 4-vCPU spot machine on 2026-12-19 was `c3-highcpu-4` at 0.057272 USD per hour,
    about 59% more than A,
    and `n4-highcpu-4` there was 0.091592,
    about 154% more.
- **C:
  `us-east1`,
  the region `gcloud` is configured with.**
  - Pros:
    no local configuration change;
    the project's configured zone `us-east1-b` is already known to it.
  - Cons:
    this design's measurements did not read its prices or quotas;
    it may repeat the higher `us-central1` price band or have less room.
- Ranking:
  A > B > C,
  because A is the cheapest measured spot and has room,
  B is measured but about 59% dearer,
  and C is unmeasured.
  `--location` and `MVM_GCLOUD_ZONES` override the default either way.

### Q4. What `run-commit` keeps between runs on Google Cloud

- **A:
  A persistent boot disk per worktree.**
  - Pros:
    fast warm boots after the first preparation;
    no six-per-hour machine-image limit;
    the disk is updated in place by the run that used it,
    like Beam's template root.
  - Cons:
    the disk bills storage while no machine runs;
    a second host cannot attach the same disk while one machine has it;
    a sweep must know which disks are warm templates and which are leftovers.
- **B:
  A machine image per worktree.**
  - Pros:
    no idle instance and no attached disk between runs;
    image storage bills at a different rate than disk;
    deleting an instance cannot leave its disk attached.
  - Cons:
    creation of a machine image is limited to six per source instance per
    hour and creating instances from one image to six per hour,
    as the planning file records;
    every run must create a new image and could wait on that limit.
- **C:
  A fresh public image every run,
  with no kept template.**
  - Pros:
    no idle storage and no rate limit;
    nothing left to sweep but the run's own instance.
  - Cons:
    every run repeats the full checkout and toolchain preparation,
    which the Beam record measured at 102 to 137 seconds on its first runs;
    the repeated compute usually costs more than the idle disk.
- Ranking:
  A > B > C,
  because A matches Beam's warm-template behavior and avoids the six-per-hour limit,
  B avoids idle disk but can block a round's runs on its rate limit,
  and C leaves out the template saving entirely.
  The choice changes the Google Cloud port's template operations in round 6.

### Q5. Whether local `run-commit` is built in this programme

- **A:
  Build it,
  so the virtual chain starts with local `run-commit`.**
  - Pros:
    the virtual provider's chain is complete on every operation;
    local resources are used first whenever `LXO` admits the work;
    it gives the wrapper a local route for pushed-commit runs without a cloud charge.
  - Cons:
    one more round;
    it adds a per-worktree qcow2 template under the local data folder that must be labelled and swept;
    the local guest consumes host disk and CPU while it runs.
- **B:
  Skip it for now,
  so virtual `run-commit` starts at Beam and then Google Cloud.**
  - Pros:
    one round less to build;
    local work still uses the chain for `create`,
    `exec`,
    `push`,
    `pull` and the wrapper gate;
    no new local template format.
  - Cons:
    the chain has a hole at `run-commit`;
    a local machine with room is passed over for a rented one,
    which is against the order the owner named.
- Ranking:
  A > B,
  because the owner's sentence names local first for the virtual provider
  and `LXO` prefers local resources when they have room,
  while B saves a round but leaves that operation outside the order.
  Round 7 implements whichever the owner chooses.

## What this design run checked, and what it left open

Checked:

- the owner decision section quoted above,
  read whole from `doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`;
- `doc/planning/google-cloud-in-place-of-beam.md`,
  including its measured quotas,
  prices,
  image,
  IAP and nested-virtualization readings;
- the Beam backend's failure predicates,
  create,
  quota wait,
  destroy,
  listing,
  runner,
  records and `run-commit` files;
- the `mvm` registry,
  types,
  CLI,
  MCP backend and tool files,
  and README;
- the wrapper gate and guest backend files,
  and the zfs recipe's guest backend;
- `gcloud` 596.0.1's help for instance create,
  ssh,
  scp,
  list,
  delete and machine-types list,
  and its installed error-code source at `/opt/google-cloud-cli/lib/googlecloudsdk/api_lib/compute/utils.py:416`;
- the rule files `AGENTS.md`,
  `package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`
  and `.agents/skills/testing-practices/SKILL.md`.

Left out or open:

- no Compute Engine machine was created,
  so startup,
  disk weight,
  real IAP throughput and an invoice remain unmeasured;
- no quota,
  IAM binding or firewall rule was changed;
- no code or test was written,
  so no package build or test was run in this design round;
- no project id was printed,
  and the project stays masked as `bl...`;
- the owner's answers to Q1 to Q5 are open;
- the probe round is blocked on the account steps in Q1 and Q2;
- the standard price for the chosen machine type is unmeasured until the probe day;
- a real Compute Engine create against the project's spot capacity was not attempted.

## One line for each issue

- No issue number or subject is named in this brief,
  and `doc/decision`,
  `doc/handover/questions-for-the-owner.md` and `package/mvm/cli/README.md`
  hold no issue about a Google Cloud backend or a local,
  Beam,
  Google Cloud provider;
  no issue was opened,
  closed or changed.
