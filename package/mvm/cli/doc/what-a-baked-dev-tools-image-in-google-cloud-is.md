# What a baked dev-tools image in Google Cloud is and what it costs

Status:
unapproved and non-final.
A Pi run wrote this page on 2026-12-23,
and its report cites no owner acceptance.
What is done:
the provider-neutral rules in `package/mvm/cli/src/backend/stored-cloud-images/`
decide which stored image a create may use,
what is expired,
one bake per backend at a time,
and what a failed or interrupted bake removes;
the Google Cloud backend lists and removes mvm-labelled images,
boots one when the rules allow it,
starts a detached `systemd-run --user` unit baking a fresh one
once the create has made its machine and none was usable,
and `mvm --backend gcloud remove-image` removes one named stored image.
What is checked:
the unit tests in `package/mvm/cli/src/backend/stored-cloud-images/stored-image-rules.unit.test.ts`
and `package/mvm/cli/src/backend/gcloud/gcloud-stored-image.unit.test.ts`,
the package's build and `lint.types`,
and the Google Cloud pages cited under "What Google's pages say",
read on 2026-12-23 through the web fetch tool.
What a real bake and real creates did is under "The live run".
What changed after the page's first draft:
the guest-side clearing runs the recipe's `machineTracesRemovalScript()`
(merged at 87b24836296),
then adds what Google Cloud alone leaves:
the guest agent's state,
cloud-init's seed cleanup,
and the login account's authorized keys.

## The rules, and where they live

`package/mvm/cli/src/backend/stored-cloud-images/stored-image-lifetime.ts` holds `STORED_IMAGE_LIFETIME_MS` (24 hours,
the owner's decision of 2026-12-23 in `doc/planning/mvm-default-images-carry-the-repositorys-dev-tools.md`,
section "In a cloud,
an image lives for 24 hours"),
`storedImagesAt({ images, nowMs })` and `storedImageAgeWords({ image, nowMs })`.
An image made by mvm is usable while it is under 24 hours old;
at exactly 24 hours it counts as expired and no create uses it.
Of the fresh images the newest of this checkout's recipe digest is chosen when one stands,
else the newest fresh image of any recipe.
Booting an image whose digest differs from this checkout's recipe starts one bake beside the create,
and a create with no `chromapm.lock.json` boots the newest fresh image and starts no bake.
The digest compared is the one the bake writes:
the recipe from the lock on `main` when one stands,
with the virtualization tools added.
Every rule takes `nowMs` as an argument,
so a test moves time.
An image without mvm's label is never chosen,
aged or removed.

`stored-image-bake-lock.ts` holds `claimStoredImageBake`:
one lock file per backend under the backend's data directory,
claimed by an exclusive create (`O_EXCL`),
and reclaimed only when the process that took it is gone.

`stored-image-bake-cleanup.ts` holds `storedImageBakeRemovals`:
a completed bake keeps its image and removes only the temporary machine and its disk;
a failed or interrupted bake also removes the image it may have made.

The Beam writer uses the same three modules from `package/mvm/cli/src/backend/stored-cloud-images/index.ts`.

## The labels and the name

A Google Cloud dev-tools image carries:

- `mvm=true`,
  the label every mvm cloud resource carries;
- `mvm-image-made-at=<milliseconds since the Unix epoch>`;
- `mvm-image-base=<the Ubuntu image family it was baked from>`;
- `mvm-image-digest=<the recipe digest>`.

Its name is `mvm-devtools-<YYYYMMDD>T<hhmmss>Z` in compact lowercase form plus
the first 12 hexadecimal characters of the digest,
for example `mvm-devtools-20261223t120000z-0123456789ab`.
Compute Engine label values allow lowercase letters,
digits,
underscores and hyphens only
(`gcloud compute images create --help`,
read 2026-12-23),
which is why the made-at time in the label is milliseconds and not an ISO timestamp.

## The life of an image, step by step

1. A create finds no usable stored image
   (none stored,
   every one 24 hours old or older,
   or the listing unreadable),
   or finds the newest fresh image of another recipe than this checkout's:
   it boots the plain `ubuntu-2604-lts-amd64` family when none is usable,
   or that newest stored image when one stands,
   prints one line saying why,
   and starts a bake once its machine is made,
   in that machine's zone.
   The region then has the router and public NAT pair a machine without an address of its own needs
   to reach the internet.
   Until 2026-12-23 the create named the first zone of its list instead,
   and the bake took it without asking:
   on that day its machine stood in `us-east1`,
   where no pair was,
   could download nothing,
   and the bake failed.
2. The bake is started with `systemd-run --user --unit=mvm-gcloud-stored-image-bake --collect --expand-environment=no`
   followed by this Node executable and `mvm --backend gcloud bake-stored-image`,
   with the create's environment keys,
   the repository root and the machine's zone passed by `--setenv=`.
   The start is spawned detached,
   so it outlives a create that runs inside a guarded `systemd-run --scope`.
   The create waits at most 300 ms to hear whether the unit started
   and never for the bake.
   Without `systemd-run` on `PATH`,
   or when the user service manager refuses the unit,
   the create prints why no bake was started and goes on.
3. The bake claims the backend's lock file
   (`stored-image-bake-gcloud.lock` under the backend's data directory);
   a second bake that meets it answers `already-running` and does nothing.
4. The bake reads the recipe from the repository root
   (`devToolsRecipeOf`) and computes its digest.
   The Ubuntu bake takes the releases from the `chromapm.lock.json`
   that the local branch `main` holds when it runs,
   not from the file of the checkout that started it,
   because every checkout's creates compare that digest.
   Where the folder has no `main` to read,
   it reads the folder's own file and says so.
   The CachyOS bake reads the checkout's own file,
   since its create compares recipe digests.
   When a fresh stored image of the bake's system already carries that digest,
   the bake logs one line saying no bake is needed and ends at once,
   making no machine.
   An image baked before the daily lock update still holds the earlier releases
   until it expires,
   so a machine can find the Rust toolchain one day behind
   and install the locked one itself.
5. It makes one small spot machine `mvm-bake-<digest8>-<nowMs>`
   (`n4-highcpu-2`,
   2 vCPUs,
   4 GiB,
   spot with `--instance-termination-action=DELETE`,
   a 50 GiB boot disk,
   the plain `ubuntu-2604-lts-amd64` family,
   `--no-service-account --no-scopes`,
   the IAP route and the host's public key in metadata).
6. It waits until the machine answers SSH through IAP
   (`waitForGcloudRunCommitSsh`).
7. It runs the recipe as root inside the guest through `gcloud compute ssh`,
   under the same `sudo -- systemd-run --scope --slice=workload.slice --property=IOWeight=10 -- sh -c <script>` wrapper
   `run-commit` uses (`gcloudGuestCommandWords` in `run-commit-disk-weight.ts`).
8. It clears what belongs to one machine:
   it runs the recipe's `machineTracesRemovalScript()`
   (machine identity,
   SSH host keys,
   snakeoil key,
   shell histories,
   account SSH folders,
   cloud-init instance state and logs),
   then adds what Google Cloud alone leaves:
   the guest agent's state (`/var/lib/google-guest-agent`,
   `/var/lib/google/guest-agent-state`),
   the login account's keys (`/home/ubuntu/.ssh/authorized_keys`,
   `authorized_keys2`,
   `/root/.ssh/authorized_keys`),
   and `cloud-init clean --logs --seed` when `cloud-init` is present,
   then runs `sync`.
9. The clearing script prints its start marker
   (`mvm dev tools: clearing the bake machine`) before it clears anything.
   A connection that closes after that marker may have closed
   because the guest began to halt,
   so the bake goes on to the halt wait below.
   A connection that closes before that marker never reached the guest,
   so the bake stops at once instead of waiting for a halt that cannot come.
   The clearing script's last line halts the guest
   (`systemctl halt`),
   and the bake reads the first serial port
   (`gcloud compute instances get-serial-port-output <name> --port=1`)
   until the kernel has printed `reboot: System halted`,
   for at most the bound a stop of a machine has.
   The machine is not stopped;
   see "The machine's end".
10. It makes the image from the boot disk:
    `gcloud compute images create <image name> --source-disk=<machine name> --source-disk-zone=<zone> --force
    --labels=mvm=true,mvm-image-made-at=<ms>,mvm-image-base=ubuntu-2604-lts-amd64,mvm-image-digest=<digest>`.
11. It deletes the temporary machine and confirms both machine and boot disk left the listings,
    then releases the lock.
12. A failure at any step,
    or an interrupt signal,
    removes what the bake made:
    the image if the image step was reached,
    then the machine and its boot disk,
    and releases the lock.
    Anything Google Cloud no longer holds counts as already removed.

## The machine's end

Status:
shown with the unit tests' stand-in for `gcloud` and by one real bake.
"The live run" is of an earlier bake that stopped its machine.
The one that halts its guest ran on a real machine on 2026-12-23,
from 19:08 to 19:23 local time.
Its machine was `RUNNING` with its termination time unchanged from the create until the delete after the image was made,
the serial console said that the guest had halted eight seconds after the wait for it began,
and the image was made in about two minutes.
A machine from that image was ready after 61 seconds:
no journal recovery at its first boot,
no failed unit,
and Node.js,
Cargo,
Git and Podman answered.

The bake machine is created with `--max-run-duration` and the delete termination action,
so Compute Engine deletes it and its boot disk
when the bake that made it is gone.
The time is `BAKE_HELPER_MAX_RUN_SECONDS`
(`package/mvm/cli/src/backend/gcloud/stored-image-bake-steps.ts`),
the sum of the bounds of the steps the machine has to outlive.

### Why the guest halts and the machine is not stopped

`https://docs.cloud.google.com/compute/docs/instances/limit-vm-runtime`
(read 2026-12-23):
"if you or Compute Engine stop or suspend the VM,
then Compute Engine releases the VM's compute resources back to the zone and clears the termination timestamp".
A disk has no end of its own that this page or the image pages describe;
the boot disk goes with its machine through auto-delete,
which "is enabled on the boot disks" by default
(`https://docs.cloud.google.com/compute/docs/images/create-custom`).
A stopped machine costs no CPU,
but "you keep incurring charges for the resources attached to the instance until you delete them"
(`https://docs.cloud.google.com/compute/docs/instances/suspend-stop-reset-instances-overview`).

A halted guest has run the shutdown a stop runs:
`systemd-shutdown` "will try to unmount all remaining file systems (or at least remount them read-only)"
(`man systemd-halt.service`,
systemd 262),
and only then does the kernel halt.
It never asks to be powered off,
so the machine stays `RUNNING` with its end.
That Compute Engine leaves it so rests on a user's report
(`https://stackoverflow.com/questions/58117449`,
read 2026-12-23),
not on a page of Google's.

The image page says of a running machine:
"You can create an image from a disk even while it is attached to a running VM.
However,
your image is more reliable if you put the VM in a state that is easier for the image to capture",
and names stopping it,
"so that it can shut down and stop writing any data to the persistent disk".
A halted guest has done that shutdown.

### What could differ from an image of a stopped machine

- A stop of a spot machine gives its guest "a maximum of 30 seconds" to shut down
  (the suspend,
  stop and reset page);
  a halt has no such cut.
- Units and `/usr/lib/systemd/system-shutdown/` executables that act on power-off alone do not run,
  and those that act on halt alone do.
- The console line proves the kernel halted.
  It does not prove that every file system was remounted read-only:
  `systemd-shutdown` halts even when that fails,
  as it powers off even when that fails after a stop.

### What it costs and what stands when the bake dies

A halted machine is `RUNNING`,
so it is charged as a running one while the image is made.
Spot reclaim can now fall on the machine during that time too,
which fails the bake.
A bake killed at any point leaves the machine and its disk,
and `mvm --backend gcloud list` shows the machine;
Compute Engine deletes both at the end.
`leftovers` and the next bake do not look for bake machines.

## What a create does and what it pays

- A create with no `--image` makes one extra read:
  `gcloud compute images list --no-standard-images --filter=labels.mvm=true --format=json`,
  started before the machine-type plan is read so it runs beside the plan's
  `gcloud compute machine-types list` call instead of after it.
  Its bound is the backend's 60-second listing bound (`LIST_TIMEOUT_MS`).
- When the newest fresh image fits the create's 50 GiB boot disk,
  the create passes `--image=<image name> --image-project=<project>` instead of
  `--image-family=ubuntu-2604-lts-amd64 --image-project=ubuntu-os-cloud`.
- When no usable image stands,
  the create prints one line saying why,
  starts the bake (a detached spawn that returns at once),
  and boots the plain family as before.
- When the newest fresh image of this checkout's recipe stands,
  the create passes it to `--image=` and starts no bake.
- When only another recipe's fresh image stands,
  the create boots that newest one,
  prints one line saying it was made from another recipe,
  and starts one bake beside itself.
  A fresh image of another recipe is never removed by the sweep,
  so two checkouts with different recipes each keep their own image and start one bake between them,
  not one per turn.
- An unreadable listing or a create that Google Cloud refuses on the stored
  image falls back to the plain family with a line naming the reason;
  a refused stored image is cleaned up and the same priced option is retried on the plain family.
- `--image ubuntu-plain` boots the plain family and starts no bake.
  A named `--image` other than `ubuntu-plain`,
  an arm64 create,
  and a create whose boot disk is smaller than the stored image's disk keep today's behaviour and start no bake.
- A Google Cloud `run-commit` with no kept template disk reads the same listing
  beside its machine-type choice and uses the same `gcloudBootImageOf` rules.
  Its fresh template disk boots the stored image when one fits;
  that disk is 50 GiB,
  the image's disk size,
  while the plain-family run-commit disk stays 20 GiB.
  Its labels are `mvm=true`,
  `mvm-run-commit` and `mvm-run-host`,
  plus `mvm-template` once saved,
  so an image label such as `mvm-image-made-at` never stands on the disk.
  A refused stored image falls back to the plain family with one line and starts one bake;
  no image starts the detached `mvm-gcloud-stored-image-bake` unit,
  and an image of another recipe starts one bake with a line saying why,
  that its guest preparation installs the missing dev tools on the machine,
  and that the bake ends at once when a fresh stored image already carries the bake's own recipe.
  In its own zone a kept template disk still wins over any image.
  When that zone has no machine to rent,
  the machine in another zone starts from the stored image and builds no tools again.
  The guest preparation skips each component whose manifest entry under
  `/opt/mvm-dev-tools/manifest` names the same release and the same digest of its own install lines;
  a component whose entry is absent or differs installs again,
  and an older image whose entries carry no digest installs every component once.
- An expired mvm-labelled image met while reading that listing is deleted
  (`gcloud compute images delete <name> --quiet`),
  and `mvm --backend gcloud update` reads the same listing and removes expired images it meets.
  `mvm --backend gcloud leftovers` reads the listing without deleting and names each stored image with its age and
  `mvm --backend gcloud remove-image <name>`.
  `remove-image` refuses a name no mvm-labelled image holds and removes nothing
  for it.
- The image is an extra stored resource in the project;
  the plan's price reading of 2026-12-23 gave 0.055 USD per GiB and month in
  Montreal and 0.06 in Delhi (`Storage Image` rows of the Cloud Billing catalogue,
  recorded in the planning page),
  and Google's published current row is US$0.000068493 per gibibyte hour for image storage
  (read 2026-12-23).
  A 50 GiB image kept for its one day costs roughly a thirtieth of a month,
  or at most about US$0.082 a day (50 GiB times US$0.000068493 per gibibyte hour times 24 hours),
  and the bake's `n4-highcpu-2` spot machine runs only for the minutes of the recipe.
  A `run-commit` template disk made from a stored image is 50 GiB instead of 20 GiB,
  so it is billed at the disk rate for two and a half times the space
  for its one day of life.
- Compute Engine allows one image creation per 10 minutes and at most six per 60 minutes per project
  (`https://cloud.google.com/compute/docs/images/create-custom`,
  section "Create an image",
  read 2026-12-23);
  at most one bake a day per host stays well inside that.

## What Google's pages say

Read on 2026-12-23 through the web fetch tool;
page text is quoted in translation where the tool answered in another language.

### Making an image from a disk

`https://cloud.google.com/compute/docs/images/create-custom`
(section "Create an image",
last updated 2026-03-10 UTC).
A custom image can be made from a source disk,
snapshot,
another image or a Cloud Storage tarball,
with:

```sh
gcloud compute images create IMAGE_NAME --source-disk=SOURCE_DISK --source-disk-zone=ZONE '[--labels=...]'
```

The page says to stop the VM so it stops writing to the disk for a more reliable image,
and that creating an image from a disk attached to a running instance needs `--force`.
The bake halts its guest before making the image,
so nothing writes to the disk,
and passes `--force` because Compute Engine still counts the machine as running.

### Where an image is stored, and using it from another region

The same create-custom page,
section "Select an image storage location":
without `--storage-location`,
Compute Engine stores the image in the multi-region closest to the source,
for example `us` for a disk in `us-central1`;
and "if the image is not available in a region where you create a VM,
Compute Engine caches the image in that region the first time you create a VM there".
Compute Engine's global/regional/zonal resources page
(`https://cloud.google.com/compute/docs/regions-zones/global-regional-zonal-resources`,
last updated 2026-10-27 UTC) lists images as global resources:
"an image can be used by any instance or disk resource in the same project as the image",
so an image made in one zone or region starts machines in another,
and the first start in a new region caches it there.

### What image storage costs

`https://cloud.google.com/compute/docs/images` (last updated 2026-11-10 UTC) says:
"For custom OS images,
you also incur an image storage charge while you keep your custom OS image in your project."
`https://cloud.google.com/compute/disks-image-pricing`
(section "Disk pricing" / "Custom image storage pricing";
the general-purpose pricing page `https://cloud.google.com/products/compute/pricing/general-purpose` carries
the same row) gives US$0.000068493 per 1 gibibyte hour for image storage
(read 2026-12-23),
and that network transfer for creating an image or a disk from an image is free.
The planning page records the price list's 2026-12-23 answer of 0.055 USD per
GiB and month for Montreal and 0.06 for Delhi.

### Whether an image can be told to stop being usable after a time

`https://cloud.google.com/sdk/gcloud/reference/compute/images/deprecate`
(last updated 2026-05-27 UTC) describes `gcloud compute images deprecate IMAGE --state=STATE`,
with states `ACTIVE`,
`DEPRECATED`,
`OBSOLETE` and `DELETED`.
It says for `DELETED`:
"New uses result in an error.
Setting this state will not automatically delete the image.
You must still make a request to delete the image to remove it from the image list."
For `--delete-in` and `--delete-on` it says:
"Note:
This is only informational and the image will not be deleted unless you manually delete it."
And for `--obsolete-in`:
"Note:
This is only informational and the image will not be obsoleted unless you manually obsolete it."
So deprecation does not delete an image and does not by itself stop a create from using it at a given time;
the 24-hour rule is mvm's own,
and mvm deletes expired images with `gcloud compute images delete`.

## The CachyOS image

Status:
checked with the unit tests' stand-in for `gcloud`,
and on real machines on 2026-12-23.
The first create had a plain machine ready after 47 seconds and started the bake beside it.
The bake took 16 minutes on its `e2-medium` machine,
which kept its termination time until it was deleted.
A machine from the baked image was ready after 42 seconds:
no failed unit,
Node.js,
Cargo,
Git,
Podman and Pants answered,
`pacman` installed a package with a keyring of the machine's own,
and a container ran without root.

The image is made from the other CachyOS image:
`mvm --backend gcloud bake-stored-image` with `MVM_DEV_TOOLS_SYSTEM=cachyos` in its environment,
which a create sets for the unit `mvm-gcloud-stored-image-bake-cachyos`,
starts its machine from the stored plain CachyOS image,
made first when none under 24 hours old is stored.
It holds its own lock
(`stored-image-bake-gcloud-cachyos-devtools.lock`).
The steps are those of "The life of an image",
with these differences:

- The bake machine is `mvm-cachyos-bake-<digest8>-<nowMs>`,
  logged into as `cachyos`,
  whose key cloud-init takes from the `ssh-keys` metadata.
- The recipe is the CachyOS one (`devToolsRecipeOf({ root, system: 'cachyos' })`),
  which upgrades the whole system with pacman.
- The image is `mvm-cachyos-devtools-<ms>-<digest12>`,
  labelled `mvm=cachyos-devtools`,
  `mvm-image-made-at` and the whole recipe digest as `mvm-image-digest`,
  with the plain image's guest OS features (`UEFI_COMPATIBLE,GVNIC`) and `X86_64`.

### What a create does about it

It does what the default Ubuntu create does:
boots the newest fresh image,
or a plain one while a bake runs beside it.
Its Ubuntu rule and its CachyOS rule are the same:
of two fresh images the one of this checkout's recipe wins,
and booting another one starts a bake.
Its CachyOS recipe digest is the CachyOS one,
with the virtualization tools added.

### What the clearing step takes on CachyOS

The sources are CachyOS/Server-Edition
(its `mkosi.conf`,
`mkosi.profiles/cloud`,
`mkosi.postinst.chroot` and `cachyos-pacman-init.service`,
at its commit of 2026-11-30) and the recipe's `machineTracesRemovalScript()`,
which the libvirt CachyOS bake runs.

- Machine ID:
  `/etc/machine-id`,
  emptied,
  and `/var/lib/dbus/machine-id`,
  by the recipe's script as on Ubuntu.
- SSH host keys:
  `/etc/ssh/ssh_host_*`,
  by the recipe's script.
- cloud-init's state:
  `/var/lib/cloud` and its logs,
  by the recipe's script and `cloud-init clean --logs --seed`.
  The Server Edition cloud image installs `cloud-init`.
- The account's keys:
  `/home/cachyos/.ssh`,
  taken by the recipe's removal of every account's `.ssh` folder.
- Google's guest agent state:
  not there.
  Neither package list of Server Edition has a Google guest agent.
- pacman's keyring,
  which Ubuntu has no counterpart of:
  `/etc/pacman.d/gnupg` holds a private master key that `pacman-key --init` made at the bake machine's first boot.
  It is removed,
  as Server Edition's own image build removes it,
  and `cachyos-pacman-init.service` makes a new one at the next start,
  since it runs when `trustdb.gpg` is missing.
  The script checks first that the service is enabled and fails the bake when it is not.
  The libvirt CachyOS template keeps its keyring.

The halt is the Ubuntu one.
The Server Edition image puts the serial console on `ttyS0`,
where the kernel's `reboot: System halted` goes.

### The disk and what a day of the image costs

The bake machine's boot disk,
and so the smallest boot disk the image starts on,
is 10 GB,
the plain image's size and the smallest balanced Persistent Disk.
The libvirt CachyOS dev-tools template of 2026-12-23 takes 5.5 GB,
and mvm's domain definition asks for no discard,
so by inference that figure counts blocks the bake freed again.
A real bake on the 10 GB disk ended well on 2026-12-23,
and a machine from its image had 4.3 GB in use.
A create asks for 50 GB,
and cloud-init grows the root partition to it.
At US$0.000068493 per gibibyte hour of image storage
("What image storage costs"),
a day of an image costs at most US$0.016,
had it to hold the whole disk,
and about US$0.008 for 5.5 GB.

## Using the image

`mvm --backend gcloud create <name>` boots the newest stored dev-tools image of this checkout's recipe
when the rules allow it,
else the newest of any recipe with a bake started beside it;
`mvm --backend gcloud create <name> --image ubuntu-plain` asks for the plain family by name and starts no bake.
`mvm --backend gcloud leftovers` names stored images with their age and the
`mvm --backend gcloud remove-image <name>` command.
`mvm --backend gcloud update` removes expired images it meets.
When the listing fails or an expired image cannot be removed,
the update finishes its other work and then ends with an error that names what may still stand,
so whatever started it learns of it.

## The live run

Run on 2026-12-23 in `northamerica-northeast1-a`,
with the recipe digest `83ff62a7a6a3…`:

- The first create found no stored image,
  started the plain family and a bake beside it,
  and was ready after 36 seconds.
- The bake took 9 minutes and 51 seconds on its `e2-medium` machine
  and left no machine and no disk.
- The image holds 2,488,848,256 bytes and is stored in the `us` multi-region.
- Two creates from the image were ready after 14 and 15 seconds.
  Both answered with the locked Node,
  Cargo,
  Git and Podman,
  and each had a machine ID and an SSH host key of its own.
- With its time label set to the past,
  the image was deleted when the next command swept expired images.
  That command was `leftovers`,
  which must delete nothing:
  the sweep is taken out of it,
  and a create and `update` are what removes an expired image.
  Both use the sweep that ran here;
  `update` itself met no expired image in this run.

## The slow bakes of 2027-01-01 and when the clearing connection fails

Status:
read from the bake unit's journal (`mvm-gcloud-stored-image-bake.service`) for the runs of 2026-12-31 to 2027-01-01,
masked as here (no project name,
address or account);
the code named is this checkout's.
Every quoted time is that journal's own.

No step of those runs waited out a 30-minute limit:
no `timeout 1740` stands in the bake's code path,
and the journal shows no 29-to-30-minute silent gap in any run.
The two runs of about thirty minutes were slow work,
not a wait:

- the run of 2027-01-01T20:06:54-05:00 in one European zone
  and the run of 2027-01-01T23:12:57-05:00 in the same zone are the two of about thirty minutes;
  the fast runs beside them stood in North American and Asian zones;
- in each of the two,
  compiling Git took about twice as long
  as in the fast run of 2027-01-01T20:48:13-05:00
  (the same 570 `CC` lines in 463 and 449 seconds against 225 seconds),
  and building `cargo-shadow` from `main` took 666 and 624 seconds against 418 seconds there;
- the recipe itself,
  not a wait after it,
  fills those runs:
  the gaps sit between the recipe's own step lines,
  with `CC` lines arriving throughout,
  so the guest was working,
  only slower in that zone.

The failed run of 2027-01-01T20:06:54-05:00 failed at the clearing step,
and that failure is repaired:

- its recipe finished at 20:33:08-05:00,
  then the clearing step printed `Connection timed out during banner exchange` at 20:33:33-05:00,
  before any clearing output,
  so the script never reached the guest;
- the bake still went on to wait for the halt
  and gave up 189 seconds later (20:36:43)
  with `did not report on its serial console that it had halted within 180000ms`:
  a wait for a halt that could never come,
  because nothing had told the guest to halt;
- the repair is the start marker of step 9 above:
  a clearing connection that closes before the marker now ends the bake at once with that sentence,
  and only a connection that closes after the marker goes on to the halt wait.

The successful run of 2027-01-01T23:12:57-05:00 (ended well at 23:43) saw the same clearing banner text
(`WARNING:` about NumPy,
then `Running as unit:`) and its halt wait ended in 8 seconds;
no banner-exchange timeout stands in its journal.
Whether only a real bake in that zone separates its slower processors from a neighbour's load is left open:
no real bake was started for this finding.

## The bake machine's measured size (2027-01-02T00:27:32-05:00 to 2027-01-02T01:01:45-05:00)

Status:
measured on real Google Cloud machines by one Pi run;
unapproved and non-final.
Ten spot machines were made with `--image ubuntu-plain` in `northamerica-northeast1-a`,
named under the prefix `bk-size`,
and each was destroyed as soon as its recipe ended;
a listing of that prefix then named no machine.
Every run started from the plain `ubuntu-2604-lts-amd64` family
and ran the recipe the bake reads from the lock on `main` with virtualization tools,
digest `98754ce38747d8ad8265e457be2f1bb9`,
in the guest's `bash` under the same root-started disk-weight scope as the bake.
Each step below is the time from one recipe `mvm dev tools:` line to the next,
and each run's cents are its whole recipe seconds times the spot hourly rate mvm read on 2027-01-01.
No image was made because the task forbade saving one,
so making the image is not in these seconds or cents.

The measured optimum is `n4-highcpu-2`:
0.1828 and 0.1976 cents,
against 0.2593 and 0.2756 cents at 4 vCPUs,
0.4442 and 0.4606 cents at 8,
0.7934 and 0.8410 cents at 16,
and 0.7475 and 0.7682 cents on the previous `e2-medium`.
The bake sets `BAKE_MACHINE_TYPE` in `src/backend/gcloud/stored-image-bake-arguments.ts` to `n4-highcpu-2`.
The plain CachyOS image bake shares that create argument vector and so also uses `n4-highcpu-2`;
that bake was not measured here.

Steps that did not get faster with more processors,
read from the same runs:

- Ubuntu virtualization packages stayed 25 to 38 seconds
  and the dev-tools packages stayed 34 to 57 seconds.
- The archive installs from node through podman stayed 0 to 4 seconds each
  and about 15 seconds together.
- rustup stayed 10 to 19 seconds
  and the Rust toolchain 12 to 27 seconds.
- OpenSSH build took 161 and 162 seconds on `e2-medium`,
  62 and 68 at 2 vCPUs,
  45 and 46 at 4,
  and 34 to 37 at 8 and 16.
- cargo-shadow from main took 540 and 544 seconds on `e2-medium`,
  192 and 213 at 2 vCPUs,
  138 and 147 at 4,
  and 118 to 126 at 8 and 16,
  almost flat from 8 to 16.
- git build did get faster:
  231 and 256 seconds on `e2-medium`,
  135 and 144 at 2 vCPUs,
  70 and 71 at 4,
  38 at 8,
  and 22 and 23 at 16.

The recipe script runs its steps one after another,
so none of these steps overlapped in these runs;
the image step waits for the guest to halt,
so no two of them ran at the same time.
The task changed only the size,
not the recipe's order.

All ten runs stood in `northamerica-northeast1-a`,
so these numbers do not test the slower European zone of the 2027-01-01 bakes,
and no zone ranking is offered.
Within that zone two runs of one size differed by 0 to 40 seconds:
2.8% on `e2-medium`,
8.1% on `n4-highcpu-2`,
6.3% on `n4-highcpu-4`,
3.7% on `n4-highcpu-8`,
and 6.0% on `n4-highcpu-16`.
The 4-vCPU mean cost of 0.2674 cents was 41% above `n4-highcpu-2`'s 0.1902 cents.

Beam's dev-tools template bake still requests 2 vCPUs and 4 GiB
(`BEAM_BAKE_VCPUS` and `BEAM_BAKE_MEMORY_GIB` in `src/backend/beam/stored-image-bake.ts`),
and Amazon's dev-tools image bake still requests 2 vCPUs and 4 GiB
(`vcpus: 2` and `memoryGiB: 4` in `src/backend/aws/stored-image-bake-worker.ts`).
This measurement ran only Google Cloud's spot offers,
so it does not answer what size costs least on Beam or Amazon;
both stay as they were.

- `e2-medium`.
  The machine the bake used before this measurement.
  Spot rate 0.024848 USD per hour from the price list mvm read on 2027-01-01.
  - Run 1 took 1083 seconds and cost 0.7475 cents.
    - Recipe step times:
      - Ubuntu virtualization packages 37 seconds
      - Ubuntu dev-tools packages 57 seconds
      - node 1 second
      - pnpm 1 second
      - pants 1 second
      - monochromatic-lint 1 second
      - git-policy-cli 0 seconds
      - age 1 second
      - file-enforcer 0 seconds
      - slint-viewer 0 seconds
      - dylint-link 3 seconds
      - sops 0 seconds
      - ripgrep 1 second
      - cargo-nextest 0 seconds
      - podman 1 second
      - git build 231 seconds
      - git-lfs 0 seconds
      - OpenSSH build 161 seconds
      - pwsh 3 seconds
      - rustup 19 seconds
      - Rust toolchain 25 seconds
      - cargo-shadow install 0 seconds
      - cargo-shadow from main build 540 seconds
      - links and cleanup and manifest 0 seconds
  - Run 2 took 1113 seconds and cost 0.7682 cents.
    - Recipe step times:
      - Ubuntu virtualization packages 38 seconds
      - Ubuntu dev-tools packages 53 seconds
      - node 1 second
      - pnpm 1 second
      - pants 1 second
      - monochromatic-lint 0 seconds
      - git-policy-cli 1 second
      - age 0 seconds
      - file-enforcer 1 second
      - slint-viewer 0 seconds
      - dylint-link 3 seconds
      - sops 1 second
      - ripgrep 0 seconds
      - cargo-nextest 1 second
      - podman 0 seconds
      - git build 256 seconds
      - git-lfs 0 seconds
      - OpenSSH build 162 seconds
      - pwsh 3 seconds
      - rustup 18 seconds
      - Rust toolchain 27 seconds
      - cargo-shadow install 1 second
      - cargo-shadow from main build 544 seconds
      - links and cleanup and manifest 0 seconds
- `n4-highcpu-2` with 2 vCPUs and 4 GiB.
  Spot rate 0.013372 USD per hour from the price list mvm read on 2027-01-01.
  - Run 1 took 492 seconds and cost 0.1828 cents.
    - Recipe step times:
      - Ubuntu virtualization packages 27 seconds
      - Ubuntu dev-tools packages 40 seconds
      - node 2 seconds
      - pnpm 0 seconds
      - pants 1 second
      - monochromatic-lint 0 seconds
      - git-policy-cli 1 second
      - age 0 seconds
      - file-enforcer 0 seconds
      - slint-viewer 0 seconds
      - dylint-link 2 seconds
      - sops 1 second
      - ripgrep 0 seconds
      - cargo-nextest 1 second
      - podman 1 second
      - git build 135 seconds
      - git-lfs 1 second
      - OpenSSH build 62 seconds
      - pwsh 1 second
      - rustup 10 seconds
      - Rust toolchain 14 seconds
      - cargo-shadow install 1 second
      - cargo-shadow from main build 192 seconds
      - links and cleanup and manifest 0 seconds
  - Run 2 took 532 seconds and cost 0.1976 cents.
    - Recipe step times:
      - Ubuntu virtualization packages 28 seconds
      - Ubuntu dev-tools packages 42 seconds
      - node 1 second
      - pnpm 1 second
      - pants 0 seconds
      - monochromatic-lint 1 second
      - git-policy-cli 1 second
      - age 0 seconds
      - file-enforcer 0 seconds
      - slint-viewer 0 seconds
      - dylint-link 3 seconds
      - sops 0 seconds
      - ripgrep 1 second
      - cargo-nextest 0 seconds
      - podman 1 second
      - git build 144 seconds
      - git-lfs 1 second
      - OpenSSH build 68 seconds
      - pwsh 2 seconds
      - rustup 10 seconds
      - Rust toolchain 15 seconds
      - cargo-shadow install 0 seconds
      - cargo-shadow from main build 213 seconds
      - links and cleanup and manifest 0 seconds
- `n4-highcpu-4` with 4 vCPUs and 8 GiB.
  Spot rate 0.026744 USD per hour from the price list mvm read on 2027-01-01.
  - Run 1 took 371 seconds and cost 0.2756 cents.
    - Recipe step times:
      - Ubuntu virtualization packages 28 seconds
      - Ubuntu dev-tools packages 45 seconds
      - node 1 second
      - pnpm 1 second
      - pants 1 second
      - monochromatic-lint 0 seconds
      - git-policy-cli 1 second
      - age 0 seconds
      - file-enforcer 1 second
      - slint-viewer 0 seconds
      - dylint-link 2 seconds
      - sops 1 second
      - ripgrep 0 seconds
      - cargo-nextest 0 seconds
      - podman 1 second
      - git build 71 seconds
      - git-lfs 0 seconds
      - OpenSSH build 46 seconds
      - pwsh 2 seconds
      - rustup 10 seconds
      - Rust toolchain 13 seconds
      - cargo-shadow install 0 seconds
      - cargo-shadow from main build 147 seconds
      - links and cleanup and manifest 0 seconds
  - Run 2 took 349 seconds and cost 0.2593 cents.
    - Recipe step times:
      - Ubuntu virtualization packages 27 seconds
      - Ubuntu dev-tools packages 35 seconds
      - node 1 second
      - pnpm 1 second
      - pants 1 second
      - monochromatic-lint 0 seconds
      - git-policy-cli 1 second
      - age 0 seconds
      - file-enforcer 1 second
      - slint-viewer 0 seconds
      - dylint-link 2 seconds
      - sops 0 seconds
      - ripgrep 1 second
      - cargo-nextest 0 seconds
      - podman 1 second
      - git build 70 seconds
      - git-lfs 0 seconds
      - OpenSSH build 45 seconds
      - pwsh 1 second
      - rustup 10 seconds
      - Rust toolchain 14 seconds
      - cargo-shadow install 0 seconds
      - cargo-shadow from main build 138 seconds
      - links and cleanup and manifest 0 seconds
- `n4-highcpu-8` with 8 vCPUs and 16 GiB.
  Spot rate 0.053488 USD per hour from the price list mvm read on 2027-01-01.
  - Run 1 took 299 seconds and cost 0.4442 cents.
    - Recipe step times:
      - Ubuntu virtualization packages 25 seconds
      - Ubuntu dev-tools packages 47 seconds
      - node 1 second
      - pnpm 0 seconds
      - pants 1 second
      - monochromatic-lint 1 second
      - git-policy-cli 0 seconds
      - age 0 seconds
      - file-enforcer 1 second
      - slint-viewer 0 seconds
      - dylint-link 2 seconds
      - sops 1 second
      - ripgrep 0 seconds
      - cargo-nextest 0 seconds
      - podman 1 second
      - git build 38 seconds
      - git-lfs 0 seconds
      - OpenSSH build 36 seconds
      - pwsh 1 second
      - rustup 10 seconds
      - Rust toolchain 12 seconds
      - cargo-shadow install 1 second
      - cargo-shadow from main build 121 seconds
      - links and cleanup and manifest 0 seconds
  - Run 2 took 310 seconds and cost 0.4606 cents.
    - Recipe step times:
      - Ubuntu virtualization packages 34 seconds
      - Ubuntu dev-tools packages 41 seconds
      - node 1 second
      - pnpm 1 second
      - pants 1 second
      - monochromatic-lint 0 seconds
      - git-policy-cli 1 second
      - age 0 seconds
      - file-enforcer 1 second
      - slint-viewer 0 seconds
      - dylint-link 2 seconds
      - sops 1 second
      - ripgrep 0 seconds
      - cargo-nextest 1 second
      - podman 0 seconds
      - git build 38 seconds
      - git-lfs 1 second
      - OpenSSH build 37 seconds
      - pwsh 1 second
      - rustup 10 seconds
      - Rust toolchain 13 seconds
      - cargo-shadow install 0 seconds
      - cargo-shadow from main build 126 seconds
      - links and cleanup and manifest 0 seconds
- `n4-highcpu-16` with 16 vCPUs and 32 GiB.
  Spot rate 0.106976 USD per hour from the price list mvm read on 2027-01-01.
  - Run 1 took 267 seconds and cost 0.7934 cents.
    - Recipe step times:
      - Ubuntu virtualization packages 25 seconds
      - Ubuntu dev-tools packages 34 seconds
      - node 1 second
      - pnpm 1 second
      - pants 1 second
      - monochromatic-lint 0 seconds
      - git-policy-cli 0 seconds
      - age 1 second
      - file-enforcer 0 seconds
      - slint-viewer 0 seconds
      - dylint-link 4 seconds
      - sops 0 seconds
      - ripgrep 0 seconds
      - cargo-nextest 1 second
      - podman 1 second
      - git build 22 seconds
      - git-lfs 1 second
      - OpenSSH build 34 seconds
      - pwsh 1 second
      - rustup 10 seconds
      - Rust toolchain 12 seconds
      - cargo-shadow install 0 seconds
      - cargo-shadow from main build 118 seconds
      - links and cleanup and manifest 0 seconds
  - Run 2 took 283 seconds and cost 0.8410 cents.
    - Recipe step times:
      - Ubuntu virtualization packages 26 seconds
      - Ubuntu dev-tools packages 43 seconds
      - node 1 second
      - pnpm 1 second
      - pants 1 second
      - monochromatic-lint 0 seconds
      - git-policy-cli 1 second
      - age 0 seconds
      - file-enforcer 1 second
      - slint-viewer 0 seconds
      - dylint-link 3 seconds
      - sops 0 seconds
      - ripgrep 0 seconds
      - cargo-nextest 1 second
      - podman 1 second
      - git build 23 seconds
      - git-lfs 1 second
      - OpenSSH build 35 seconds
      - pwsh 1 second
      - rustup 10 seconds
      - Rust toolchain 12 seconds
      - cargo-shadow install 1 second
      - cargo-shadow from main build 121 seconds
      - links and cleanup and manifest 0 seconds

All ten runs cost 0.0497 US dollars of machine time.
