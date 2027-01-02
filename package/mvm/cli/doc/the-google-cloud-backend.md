# The Google Cloud backend

`exec`,
`push` and `pull` share one SSH connection to a machine,
kept open for a short while,
so only the first of a row of calls asks Google Cloud where the machine stands
([what a call to a Google Cloud machine travels](what-a-call-to-a-google-cloud-machine-travels.md)).

`mvm --backend gcloud` asks Compute Engine over HTTPS (`compute.googleapis.com`)
for everything it only reads (instances,
disks,
zones,
machine types,
images and one machine,
disk or region by name) and for the writes a `run-commit` and a `destroy` make:
`compute instances create`,
`compute instances delete` (with `--delete-disks=all`),
`compute disks create`,
`compute disks delete`,
`compute disks update --update-labels`,
and the matching creates and deletes of `mvm create` and `mvm destroy`;
each operation answer is waited for by its own name through the zone's operations wait call,
except the delete of a `run-commit` machine whose kept template disk stays:
that run answers once Google returned the delete's operation,
which Google carries out without the run,
and a delete request Google refused or left unanswered still says the machine may stand and ends nonzero;
each write carries a random `requestId` UUID kept across retries of one wish,
and `MVM_GCLOUD_COMMAND` names a stand-in command that every read and write goes through as before.
Writes stay with the `gcloud` command when they are not one of those,
with one line saying why:
`instances stop`,
`instances get-serial-port-output`,
`images create` and `images delete`,
`snapshots create` and `snapshots delete`,
Cloud Router and NAT creates and deletes,
and an `instances create` that asks for a custom machine type,
accelerator,
nested virtualization,
snapshot boot,
`--force`,
guest OS features,
or any flag this HTTPS path does not translate.
SSH,
file transfer and tunnels always use `gcloud`.
Anything a read or a write cannot answer over HTTPS falls back to `gcloud` with one line saying why.
The project is `MVM_GCLOUD_PROJECT` when set,
otherwise the `core/project` of `gcloud`'s active configuration file,
never starting `gcloud` for it;
the access token is the active account's token in `gcloud`'s own
`access_tokens.db` when it is valid for a few minutes more,
otherwise mvm starts `gcloud auth print-access-token` once,
which renews that database,
and mvm stores no token of its own.
Every diagnostic masks the project id to its first two letters and an ellipsis,
as `bl...`,
and no token,
account or project id stands in a log line or error.
There is no default region:
every zone `gcloud compute zones list` answers is searched in its own order,
and `--location` or `MVM_GCLOUD_ZONES` replaces that list with comma-separated or
whitespace-separated zones and regions,
a region expanding to its zones in gcloud's order.
`sizes` reads a day's kept copy of that zone list when neither names entries;
other commands ask each time.
`MVM_GCLOUD_NETWORK` chooses how a machine reaches the network:

- `iap-external-ip`,
  the default:
  SSH and file transfer through an IAP tunnel,
  and an external address of its own for what the machine downloads.
  The address costs 0.0025 USD an hour on a spot machine and 0.005 USD otherwise,
  and what comes in costs nothing
  ([why](../../../../doc/decision/google-machines-have-their-own-address-instead-of-cloud-nat.md)).
  Google allows a few such addresses at once in a region;
  a region without a free one is left out and the next one is asked.
- `iap-nat`:
  no external address,
  the same tunnel,
  and every download through Cloud NAT,
  which bills each GiB.
- `external-ip`:
  SSH straight to the external address,
  which needs port 22 open to this computer.

`MVM_GCLOUD_MACHINE_TYPE` and `--server-type` name a machine type outright and refuse a floor beside them,
naming both ways.

With the `iap-nat` route,
before mvm makes a machine in a region it reads the project's routers,
the standing router and public NAT pair's settings,
and the project's `ROUTERS-per-project` quota through `gcloud quotas info describe ROUTERS-per-project`.
When the region has no router with a public NAT on `default`,
mvm creates `mvm-iap-router-<region>` and `mvm-iap-nat-<region>` with the standing pair's settings copied at run time,
says so in one line,
and keeps both;
later runs find them.
The names are the claim:
two runs that pick the same new region at once both treat an `already exists` answer as success,
with no lock of mvm's.
When the project's router quota leaves no room,
mvm leaves out the region,
says which region it left out and that the quota can be raised,
and takes its cheapest fitting option in a region that already has a NAT.
That line is no sign of a wait:
Google is asked for no router then.
Traced on 2026-12-31,
the time after it went into the disk and the machine:
in one first call Google took 26.8 s for the disk and 5.6 s for the machine,
in another 0.6 s and 5.8 s.
Asking regions with a router first was written and left out,
because the quota is small,
idle pairs stay until somebody removes them,
and the router had cost no time.

An idle pair costs nothing for the Cloud Router,
which Google's price list says is provided free of charge
([Cloud Router pricing](https://cloud.google.com/network-connectivity/pricing?hl=en#:~:text=Cloud%20Router%20is%20provided%20free%20of%20charge)),
and a public NAT gateway bills per VM assigned to it at 0.0014 USD per hour each up to 32 VMs,
0.045 USD per GiB processed in either direction,
and 0.005 USD per hour for each external address it holds
([Cloud NAT pricing](https://cloud.google.com/nat/pricing?hl=en#:~:text=Up%20to%2032%20VM%20instances))
around the clock,
so an idle pair with no address held costs 0 USD.
The [decision on the router and Cloud NAT](../../../../doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md#mvm-makes-the-router-and-cloud-nat-a-region-lacks-and-keeps-them)
records the measured quota and the owner's choice;
mvm reads that quota at run time and never types the number.
`mvm --backend gcloud leftovers` names every kept `mvm-` Cloud Router and its public Cloud NAT as kept on purpose,
separate from leftovers,
ending each line with `mvm --backend gcloud remove-network <router name>`;
that command deletes the NATs first and then the router,
and refuses any name that does not start `mvm-`.

The backend's host SSH keypair lives under `MVM_GCLOUD_DATA_DIR`
(`~/.local/share/mvm/gcloud` by default),
with its host-key policy file `known_hosts` beside it;
`ssh-keygen` generates the keypair on first use,
and only the public half goes into instance metadata for the `ubuntu` account.
The metadata also carries a `user-data` text that gives the guest its short name,
`mvm-<name>`,
in `/etc/hostname`,
as on every other backend.
Without that file Google Cloud's lease names the guest by its full internal domain name,
which includes the project,
wherever that fits into the kernel's 64 characters.
A machine a `run-commit` job makes for itself keeps the name the lease gives it.
On a host whose AppArmor profile confines `ssh-keygen` to `~/.ssh` and a named folder,
point `MVM_GCLOUD_DATA_DIR` at a directory that program may write to,
or widen the profile.
The backend passes `--plain` and explicit OpenSSH options through `--ssh-flag` and `--scp-flag`,
including `-F /dev/null`,
the managed key,
the backend's known-hosts file and `StrictHostKeyChecking=accept-new`,
so this workstation's unreadable system SSH config cannot stop a connection
and a new machine's host key is recorded on first connection
(`doc/troubleshooting/openssh-refuses-this-machines-ssh-config-symlink-owned-by-nobody.md`).
OpenSSH needs write access to that `known_hosts` file;
on this host `/etc/apparmor.d/local/ssh` grants only read access there,
so `ssh` prints `Failed to add the host to the list of known hosts` until the coordinating session widens the profile
([troubleshooting record](../../../../doc/troubleshooting/ssh-apparmor-profile-refuses-writing-mvm-gcloud-known-hosts.md)).

Every machine is made with `--no-service-account --no-scopes`,
no project credential in the guest,
labels `mvm=true` and,
for a round-shaped name of two lowercase letters and a hyphen,
`mvm-round=<first three characters>`,
and the created line names Google Cloud,
the machine type,
the provisioning model,
the zone and region,
the price list's read date and the hourly figure excluding tax.
Compute Engine prices come from the Cloud Billing Catalog API's Compute Engine SKUs
(`6F81-5844-456A`) read with the existing `gcloud` login,
or from a dated copy refreshed daily under `~/.cache/mvm/price-lists/` (moved by `MVM_PRICE_LISTS_DIR`);
all fitting types in all selected zones are ordered cheapest first by the rate the list gives,
spot before standard where spot is cheaper.
Google's [method reference](https://cloud.google.com/billing/docs/reference/rest/v1/services.skus/list#Authorization-scopes)
says that request "Requires one of the following OAuth scopes",
and lists `https://www.googleapis.com/auth/cloud-platform`,
`https://www.googleapis.com/auth/cloud-billing`
and `https://www.googleapis.com/auth/cloud-billing.readonly`.
mvm names the right `https://www.googleapis.com/auth/cloud-billing.readonly` when Google refuses the price list,
saying the account is missing it when Google's words name insufficient scopes,
and always says the machine runs without a price.
The request cannot be made with no right:
Google accepts only those OAuth scopes.
Google's [page on reading public prices](https://cloud.google.com/billing/v1/how-tos/catalog-api?hl=en)
says "Before you can use the Cloud Billing Catalog API,
you'll need to enable the Cloud Billing API and get an API key.",
so the Cloud Billing API (`cloudbilling.googleapis.com`) must be enabled in the project,
while mvm sends the existing `gcloud` login's OAuth token rather than an API key.
A stale copy names its old date and refresh failure,
and an unreadable list names its fallback.
Spot is asked for first with `--instance-termination-action=DELETE`;
a capacity refusal moves to the next priced option,
and a family-and-region quota refusal moves to the next priced option it asks,
leaves out the other options of that family in that region asking at least as many processors for the pass,
names in one line the option it asks next or says none is left in the pass,
and says in one line how many it left out;
a preemptible quota refusal leaves out spot options only;
when a pass over the priced options makes no machine and at least one was refused for a quota of its family and region,
the create waits for room or refuses at once at `--quota-wait-seconds 0`,
repeats all options until one is accepted,
and says in its waiting line when other options had no place,
reading the quota through `gcloud quotas info describe` and counting running machines.
Its waiting lines are the shared ones,
the first full and the rest short,
printed at the start,
at once when the reason or place changes and otherwise every three minutes;
they report the processors mvm's running machines hold and how many carry the caller's prefix,
or say which count is not known.
The line saying a Google Cloud write went over HTTPS is printed for the first try only,
not on every retry of a wait,
and the accepted line says how many tries were refused.
A `run-commit` candidate boot disk stands through a quota wait so the next try attaches it;
the disk is removed when the wait ends without room,
the create is given up,
or a signal ends the run,
and a wait that ends without room names the quota Google Cloud refused and that `--backend auto` would go on to another provider.
`MVM_GCLOUD_QUOTA_RETRY_MS`,
`MVM_GCLOUD_DESTROY_POLL_MS` and `MVM_GCLOUD_SSH_READY_POLL_MS` override the 20-second quota retry interval,
the one-second destroy listing poll interval and the two-second SSH readiness
poll interval when they hold positive whole numbers,
for a slow host or a test that supplies its own waits.
`MVM_GCLOUD_LIST_TIMEOUT_MS`,
`MVM_GCLOUD_ANSWER_WAIT_MS` and `MVM_GCLOUD_ANSWER_PAUSE_MS` override the one-minute listing deadline,
the two-minute bounded wait for an answer and the first pause between two tries,
which doubles up to fifteen seconds,
the same way.
A Compute Engine delete of a machine,
disk,
image,
snapshot,
Cloud Router or Cloud NAT,
or a disk label write,
that got no answer is asked again inside that two-minute bound,
with the same request id where the write goes over HTTPS;
not found on a repeat is done,
and a delete still unanswered at the bound is settled by one read of the listings,
which reports the resource gone when the listing no longer names it.
A command on a fresh instance is tried again every two seconds while IAP answers
`4047: 'Failed to lookup instance'` or `4003: 'failed to connect to backend'`,
up to 120 seconds;
a readiness probe that ended without an exit status,
its deadline having ended it or a signal,
is tried again the same way inside the time the readiness wait already has;
the probe's first IAP connection took 31.335 seconds
([what the Google Cloud probe measured](what-the-google-cloud-probe-measured.md),
section `2. Startup`) and a real default `mvm run` on 2026-12-20 waited 31.729 seconds from its first attempt,
35.998 seconds after the machine was ready;
120 seconds is 3.8 times the slower measured wait.
mvm's own IAP tunnel asks again after a second while IAP closes the connect with
code `4047` (`Failed to lookup instance`),
for up to 60 seconds over all asks,
says nothing about it unless that bound is reached,
and falls back to `gcloud` only for failures asking again does not cure;
the bound is 2.5 times the longest of five real machines measured on 2026-12-26 and 2026-12-27,
where IAP stopped answering 4047 between 17.839 and 23.741 seconds after the create returned.
`MVM_GCLOUD_IAP_NOT_KNOWN_PAUSE_MS` and `MVM_GCLOUD_IAP_NOT_KNOWN_BOUND_MS`
override the pause and the bound the same way.
The kept connection's 120-second wait passes its remaining time into the tunnel
and ends the opener at it,
so the two waits do not add up.
Any other SSH failure ends at once with its own words.
A failed,
interrupted or unreadable create removes its instance and any labelled disk it left;
a create command that gave no answer is answered for by the instance listing:
a machine the listing names as standing is kept as the created one,
and only a listing that answered with none standing removes the candidate disk
and reports the create failed,
while a listing that never answered says this computer got no answer from gcloud;
a name-conflict refusal leaves another caller's machine alone.
A create may name `--delete-after DURATION` to have Google Cloud delete the machine whatever happens here,
passing `--max-run-duration=<DURATION>` beside `--instance-termination-action=DELETE`
on both spot and standard machines;
a create without the option passes the flags it passed before.
Google's [limits on VM run time](https://docs.cloud.google.com/compute/docs/instances/limit-vm-runtime)
name the shortest duration 30 seconds and the longest 120 days,
require the termination action of stop or delete on a standard machine while a spot machine defaults to stop,
and measure a duration from the last time the machine entered `RUNNING`,
with automatic termination possibly taking up to 30 seconds longer.
The option's name holds no number and no unit;
every other backend refuses it,
saying its provider has no such setting.
The machines of `run` and `run-commit` get an end without it
(see [A machine made for one command has an end](running-commands-in-a-machine.md#a-machine-made-for-one-command-has-an-end)).
The default image family is `ubuntu-2604-lts-amd64` in `ubuntu-os-cloud`,
Ubuntu 26.04 LTS (`https://docs.cloud.google.com/compute/docs/images/os-details`,
read 2026-12-31),
with a 50 GiB boot disk,
the size a guest on this host gets too,
whose type follows the machine family:
N4,
N4A,
N4D,
C3,
C4,
C4A,
C4D and C4N take `hyperdisk-balanced`,
and N2 and E2 take `pd-balanced`,
because Compute Engine refuses `pd-balanced` for `n4-highcpu-4` and `n4a-highcpu-1`
(`doc/troubleshooting/compute-engine-n4-machines-refuse-a-pd-balanced-boot-disk.md`).
A choice by floors takes only machine types whose architecture matches the image:
the default amd64 image excludes ARM64 types such as `n4a-highcpu-1` and `c4a-highcpu-4`,
and an `arm64` image name takes only ARM64 types
(`doc/troubleshooting/compute-engine-arm64-machine-types-need-an-arm64-image.md`).
When no predefined type meets the floors,
a custom E2 type is made at the floors and the line names its published 5% premium.

A create with no `--image` also reads one
`gcloud compute images list --no-standard-images --filter="labels.mvm=true OR labels.mvm=cachyos-plain OR labels.mvm=cachyos-devtools"` call
started beside its machine-type plan,
and boots the newest mvm-labelled dev-tools image under 24 hours old when its disk fits the 50 GiB boot disk;
a dev-tools image carries `mvm=true`,
`mvm-image-made-at`,
`mvm-image-base` and `mvm-image-digest`,
and only one whose `mvm-image-base` is the default family is chosen,
so a stored image baked from another Ubuntu release is left out.
Otherwise it boots the plain `ubuntu-2604-lts-amd64` family,
says so in one line,
and starts a bake in the detached user unit `mvm-gcloud-stored-image-bake`;
an unreadable listing or a refused stored image falls back to the plain family with a line saying why.
`--image ubuntu-plain` boots the plain family and starts no bake,
and a named `--image`,
an arm64 create and a create too small for the image's disk keep what they did before.
Expired mvm-labelled images met by a listing are deleted,
`mvm --backend gcloud update` removes expired images it meets,
and `mvm --backend gcloud leftovers` names each stored image with its age and
`mvm --backend gcloud remove-image <name>`;
neither that command nor any other touches an image without mvm's label.
A Google Cloud `run-commit` with no kept template disk makes its fresh disk the same way:
it reads the same listing beside its machine choice,
uses the same `gcloudBootImageOf` rules (age,
architecture,
disk size),
and boots the stored image when one fits.
The disk made from a stored image is 50 GiB,
the image's own disk size,
where the plain-family run-commit disk stays 20 GiB;
its labels stay `mvm=true`,
`mvm-run-commit` and `mvm-run-host` until saved as the template,
so no image label reaches the disk.
A refused stored image falls back to the plain family with one line saying why
and starts one bake;
no image starts one detached bake in `mvm-gcloud-stored-image-bake`.
In its own zone a kept template disk still wins over any image.
When that zone has no machine to rent,
the machine in another zone starts from the stored image and builds no tools again.
A kept disk that disappears before its instance create is reported in one line,
and the fresh disk then boots from the stored image.
The guest preparation skips every component the image manifest names with the
same release and install-line digest (Git,
Node,
pnpm,
Pants,
Rust,
cargo-shadow,
the linter,
age and age-keygen,
file-enforcer,
slint-viewer,
sops,
ripgrep,
nextest,
Podman,
OpenSSH,
PowerShell 7,
git-lfs and the Ubuntu packages),
and installs only a component whose entry differs or is absent.
The rules,
the life of an image,
the disk size,
its cost and the cited Google Cloud pages are in
[what a baked dev-tools image in Google Cloud is](what-a-baked-dev-tools-image-in-google-cloud-is.md).

`mvm --backend gcloud create <name> --image cachyos-plain` starts a machine that runs plain CachyOS Server Edition,
logged into as `cachyos`.
It ran on real machines on 2026-12-23:
a `c3-highcpu-4` (gVNIC,
NVMe disk) booted CachyOS,
the first `exec` right after `create` answered,
`cloud-init` was done,
`sudo` and `pacman` worked,
the root partition had grown to the 50 GB disk,
and `destroy` took the machines away.
The N1 family,
virtio-net and SCSI disks were not tried.
Google Cloud has no CachyOS image,
so when no CachyOS image under 24 hours old is stored,
the create makes one before it starts the machine and says to expect about 5 minutes for the whole create
(measured:
294 seconds,
248 of them for the image;
42 seconds from the stored image).
To make it,
a small spot machine from the plain Ubuntu family downloads CachyOS's published `.raw.zst`,
checks its SHA-256 against the release's `SHA256SUMS`,
writes it onto a second disk,
and an image is made from that disk.
Google Cloud deletes that small machine and its disks by itself
(`--max-run-duration`) once the bounds of all its steps have passed,
so a create that is killed leaves no machine standing.
The small machine is never stopped,
because Compute Engine drops that limit from a stopped machine,
so the image is made from the second disk while the machine runs (`--force`);
that way of making it was not tried on a real machine.
The create fails when the image cannot be made or is refused;
it never starts another system.
Another create on the same computer waits for the one making the image.
Interrupting the create while the image is being made removes what it made.
The image is the baseline `x86-64` one on every machine type,
because N1 machines can run on processors without the AVX2 that `x86-64-v3` needs.
It carries the label `mvm=cachyos-plain`,
so no create takes it for the Ubuntu dev-tools image,
and `leftovers`,
`update` and `remove-image` handle it like the others.
`mvm --backend gcloud create <name> --image cachyos` starts a CachyOS machine with the repository's dev tools,
logged into as `cachyos`.
On 2026-12-23 a real bake took 16 minutes,
and a machine from its image was ready after 42 seconds.
It boots the newest stored CachyOS dev-tools image under 24 hours old,
preferring one of the recipe this checkout's `chromapm.lock.json` makes.
An image of another recipe is booted too,
the create says so,
and a bake starts beside it.
When no such image is stored,
the create boots plain CachyOS at once (making the plain image first when none is stored),
says the machine has no dev tools,
and starts a bake in the user unit `mvm-gcloud-stored-image-bake-cachyos`,
so the next create has them.
Where no `chromapm.lock.json` is found,
a standing image is booted,
and without one the machine is plain and no bake starts.
The baked image carries the label `mvm=cachyos-devtools`,
so no create takes it for another image,
and `leftovers`,
`update` and `remove-image` handle it like the others.
How it is baked is in
[what a baked dev-tools image in Google Cloud is](what-a-baked-dev-tools-image-in-google-cloud-is.md#the-cachyos-image).
A bake can be run by hand as `env MVM_DEV_TOOLS_SYSTEM=cachyos mvm --backend gcloud bake-stored-image`.

`mvm --backend gcloud list` reads `gcloud compute instances list --format=json`,
prints each `mvm-` machine with its state,
size and region,
adds `gone at <time>` when Compute Engine reports the machine's run-time limit in `terminationTimestamp`,
and masks every project id,
address and provider link.
It takes the sizes of the listed machines from the kept machine types,
asks for the types of those machines only when the kept ones do not answer,
and asks nothing about types when it lists no machine.
A zone that does not answer is named,
and the listing ends nonzero beside the machines the other zones showed;
[what a Google Cloud listing asks](what-a-google-cloud-listing-asks.md)
says which questions run and how long they took.
A create,
`run-commit` and `sizes` keep the machine types each zone offers for a day under mvm's cache folder,
in `gcloud-machine-types/`,
so only the first of them in a day waits for them,
whichever worktree's build of mvm reads them;
delete that folder to have the types read anew.
`sizes` keeps the zone list beside them there for the same day,
as `zones-<digest of the project id>.shape-1.json`,
so a listing with both kept answers young starts no `gcloud` and sends no request.
A list of types that did not arrive whole
(the command was ended,
at its deadline of three minutes or by a signal,
or its JSON stops in the middle) is asked for once more before the listing is given up,
and a message that quotes `gcloud` shows the beginning,
the end and the length of a long output.
An `instances list` or `disks list` that ended without an answer
(at its deadline,
by a signal,
or with JSON that stops in the middle) is asked again with pauses until it answers or two minutes pass;
only an answer that came and named no machine,
or named it stopped or terminated,
says a machine is gone,
and a wait in which every try stayed without an answer says this computer got no answer from gcloud instead.
When a `run-commit` machine is gone,
mvm asks Google Cloud's zone operations for that one machine only:
`compute.instances.preempted` says Google took it back and `delete` says somebody ended it,
while a failed or empty question leaves the reason unknown.
A preemption or an unknown reason counts against Google,
so it starts the command again under `--again-when-taken-away`
and writes the spot-machine log line as taken away
(with `unknown` as its reason when no operation gave one).
A machine Google records as deleted is not counted against Google,
does not start again,
and its spot-machine log line stays kept.
The log line names the machine it recorded.
Under `auto` a zone that does not answer is said,
and a create goes on unless the name may stand in that zone.
A listing or create also removes the folders under the vms directory named for
Google Cloud machines the listing no longer carries,
as a destroy does,
while kept Cloud Router and NAT pairs stay as a destroy leaves them.
`mvm --backend gcloud destroy <name>` searches every zone,
deletes each machine of the name,
and returns only once two listing reads an interval apart find the machine and its boot disk gone;
a destroy that cannot confirm it says so and names `mvm --backend gcloud list` and
`mvm --backend gcloud destroy <name>`.
`mvm --backend gcloud leftovers` names folders under the vms directory that no Google Cloud machine is behind,
any kept `run-commit` template disk with its zone,
label and age,
every stored dev-tools image with its age,
and every kept `mvm-` Cloud Router and NAT pair as kept on purpose,
apart from those leftovers;
each line ends with the command that really removes that kind of thing
(`mvm --backend gcloud destroy <name>` for a folder,
`mvm --backend gcloud remove-template <template name>` for a template disk,
`mvm --backend gcloud remove-image <name>` for a stored image,
`mvm --backend gcloud remove-network <router name>` for a kept pair).
`mvm --backend gcloud sizes` reads the real machine types offered in the selected zones,
filters them to the floors of 4 vCPUs and 8 GiB when neither number is written,
or to 2 GiB of memory for each named `--vcpus` when only `--vcpus` is written,
says when they were read if they came from the kept answer,
and marks the cheapest fitting type by the spot rate from Google Cloud's price list read at the choice;
a machine type with no price row falls back to the smallest by vCPUs and then memory,
and its row names the price-list read date or the named fallback.

`mvm --backend gcloud exec` and `shell` run through `gcloud compute ssh` as the `ubuntu` account,
and `push` and `pull` move one file through `gcloud compute scp --compress`
when the login account may reach the path.
A path below `/root` uses the same two ways as `run-commit --pull`:
pull copies with root and fetches with `scp`,
then falls back to base64 over SSH;
push stages with `scp` for root to install,
then falls back to base64 over SSH,
each fallback holding the whole file as one text and ending at about 400 MB.
IAP TCP forwarding is documented as not intended for bulk transfer and disconnects
after an hour of inactivity;
a compressed chunk route over `gcloud compute ssh` is left for a later change
because no IAP transfer bound has been measured yet.
`mvm --backend gcloud clone` snapshots the source disk with `gcloud compute snapshots create`,
creates the destination in the source's zone,
and deletes the temporary snapshot on the way out,
including on failure;
it refuses `--server-type` and honours the source's size and zone.
`mvm --backend gcloud update` checks the login and project by a read-only listing,
reports the current default image and the price list's read date or named fallback,
and removes the expired dev-tools images that listing meets.
`mvm --backend gcloud run` uses the shared ephemeral teardown.

A live,
billed integration test lives at `src/backend/gcloud/provision.expensive.unit.test.ts`.
It is excluded from `test:unit` (the `.expensive.` marker) and makes a machine only with `MVM_GCLOUD_LIVE_TEST=1`,
which the owner has not authorized.
Without it the test fails,
as [every live billed test](live-tests-that-cost-money.md) does:

```sh
# package/mvm/cli: run the expensive gcloud test only after authorization
pants --no-pantsd export-codegen //package/mvm/cli:test.gcloud
```

The backend is registered as `gcloud`,
its stored-credential list is empty,
and the MCP server lists it among the backends it accepts.
