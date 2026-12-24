# Can Hetzner boot a CachyOS image of our own

Status:
unapproved and non-final.
A Pi run wrote this page on 2026-12-23T18:40:00-05:00,
and its report cites no owner acceptance.
What is done:
the page answers whether a Hetzner Cloud machine can run a CachyOS image of our own,
how a CachyOS disk gets onto a machine and into a stored image,
what it costs,
how long the image is kept,
what of it `mvm` has already,
and what only a real machine can show.
What is checked:
Hetzner's Cloud API specification and documentation read on 2026-12-23,
CachyOS Server Edition release `2026.11.30` at commit `b7f69791a911389c4e39707fea7cf981e6fab0d8`,
upstream `cloud-init` at commit `f8677636e7dc3ae0ac6ceb826eb368e48e3ee34b`,
`hcloud-upload-image` at commit `add1bceabce1bdea59cf5b6445320ca93fae40c8`,
the `mvm` sources at the lines linked,
and Hetzner's pricing pages read on 2026-12-23.
No Hetzner machine was rented and no image was built in this run.
What is open:
whether the rescue image has every tool and enough space,
which x86-64 level a given Hetzner type exposes,
whether the image boots through Hetzner's firmware and `cloud-init` datasource,
and whether Hetzner's `vendor_data` blocks the `cachyos` login.

## The answer

- **Yes,
   by writing the disk in rescue mode and snapshotting the server.**
   Hetzner Cloud has no direct disk upload;
   its only custom image is a snapshot of a server's root disk
   ([`hcloud-upload-image` README][hcloud-upload-image-readme],
   Cloud API operation `create_server_image` in [the API specification][hetzner-api]).
   A temporary x86 server boots Hetzner's rescue system,
   downloads a CachyOS disk image,
   writes it to `/dev/sda`,
   shuts down,
   and is snapshotted into a stored snapshot image.
- **The fitting release file is `cachyos-server-x86-64.raw.zst`.**
   CachyOS lists `.raw.zst` for Hetzner Cloud with `hcloud-upload-image`
   ([README line 21][readme-line-21]) and gives a Hetzner upload example
   ([README lines 85 to 95][readme-lines-85-to-95]).
   The `2026.11.30` release lists `cachyos-server-x86-64.raw.zst` at 407,550,297 bytes
   ([release 2026.11.30][cachyos-release]).
   The `.qcow2` asset is not the first choice:
   Hetzner's rescue root is a small RAM-backed filesystem,
   observed at 960 MB on x86 on 2025-05-03,
   so `hcloud-upload-image` limits `.qcow2` to that size and needs `qemu-img`,
   while a raw image is limited only by the server's root disk
   ([the tool's upload documentation][the-tool-s-upload-documentation],
   [its observed rescue size][its-observed-rescue-size]).
- **The image covers both firmware modes and names the Hetzner datasource.**
   CachyOS builds a hybrid BIOS plus UEFI GRUB disk with a BIOS boot partition and an ESP
   ([README line 45][readme-line-45],
   [cloud profile lines 1 to 31][cloud-profile-lines-1-to-31],
   [BIOS boot partition][bios-boot-partition],
   [ESP][esp]).
   Hetzner Cloud firmware differs by type:
   community reports place CX on legacy BIOS and CPX and CCX on UEFI
   ([srvos issue 732][srvos-uefi],
   [Guix commit b5e047f][guix-commit-b5e047f]),
   and Hetzner says newer dedicated models ship UEFI without legacy BIOS
   ([Hetzner UEFI page][hetzner-uefi]).
   The CachyOS cloud configuration lists `Hetzner` in `datasource_list`
   ([`99-cachyos.cfg` lines 27 to 38][99-cachyos-cfg-lines-27-to-38]),
   and upstream `cloud-init` detects DMI vendor `Hetzner`
   ([`DataSourceHetzner.py` lines 223 to 234][datasourcehetzner-py-lines-223-to-234]),
   reads `http://169.254.169.254/hetzner/v1/`
   ([lines 40 to 44][lines-40-to-44]),
   and passes `public-keys` to the guest
   ([line 175][line-175]).
- **The baseline `x86-64` image is the safe first choice.**
   CachyOS recommends `x86-64-v3` for modern cloud and KVM VMs
   and the baseline for shared-vCPU fleets where AVX2 may be masked
   ([README lines 11 to 12][readme-lines-11-to-12]).
   Hetzner's CPU table lists CX as Xeon Scalable 1st or 2nd Gen or EPYC 2nd or 3rd Gen,
   CPX and CCX in the EU as EPYC 4th or 5th Gen,
   in Singapore as EPYC 4th Gen,
   and in the US as EPYC 3rd Gen
   ([Hetzner technical FAQ][hetzner-cpu-faq]).
   All those x86 generations support AVX2 on paper,
   so `x86-64-v3` should run on them,
   but only CPX and CCX in the EU and Singapore carry EPYC 4th or 5th Gen for AVX-512 and `x86-64-v4`.
   `mvm`'s Google Cloud bake chose the baseline on every type
   because N1 processors can lack AVX2
   ([`README.md:1061`](../README.md#L1061-L1062)),
   and only a real guest shows its exposed flags.
- **The smallest listed x86 type is CPX02,
   but its 1 GB RAM is risky for rescue.**
   On 2026-12-23 the regular pricing page listed CPX02 at 1 AMD vCPU,
   1 GB RAM,
   20 GB NVMe,
   EUR 0.0088 per hour and EUR 5.49 per month cap,
   excluding VAT,
   and CPX12 at 1 vCPU,
   2 GB RAM,
   40 GB NVMe,
   EUR 0.0160 per hour
   ([regular pricing page][hetzner-pricing-regular]).
   The cost-optimized page marked CX23,
   2 Intel or AMD vCPUs,
   4 GB RAM,
   40 GB NVMe,
   EUR 0.0096 per hour,
   not available on that date
   ([cost-optimized pricing page][hetzner-pricing-cost]).
   Hetzner bills server usage in whole hours rounded up
   ([billing FAQ][hetzner-billing]),
   so one bake costs at least EUR 0.0088 on CPX02 or EUR 0.0160 on CPX12,
   plus snapshot storage.
   The Arch Wiki warns that Hetzner's rescue system uses server RAM and a 1 GB server may
   not have enough space to download a cloud image
   ([Arch Linux on a VPS][archwiki-hetzner]).
   A CPX12,
   or a CPX02 only after a real test,
   is the safe bake machine.
- **A snapshot costs EUR 0.0143 per GB per month,
   billed on compressed size.**
   The pricing page gives EUR 0.0143 per GB per month excluding VAT
   ([pricing page][hetzner-pricing-regular]),
   and Hetzner bills only the compressed snapshot space and prorates a fraction of a month
   ([billing FAQ][hetzner-billing]).
   The API reports `image_size` as the value relevant for calculating a snapshot's cost
   ([API specification][hetzner-api],
   operation `create_server_image`).
   The exact `image_size` is unknown until a real snapshot exists.
   At EUR 0.0143 per GB month,
   a 2 GB image costs EUR 0.0286 per month
   and about EUR 0.0010 for a day;
   a 0.4 GB image costs about EUR 0.0057 per month.
   Incoming traffic is free
   ([billing FAQ][hetzner-billing]),
   so downloading the release file does not add egress cost.
- **Hetzner keeps a snapshot until someone deletes it;
   `mvm`'s policy is 24 hours.**
   Hetzner says snapshots are never deleted or updated automatically
   ([snapshot overview][hetzner-snapshots],
   [snapshot FAQ][hetzner-snapshots-faq]).
   `mvm`'s owner decided every cloud image expires after 24 hours
   ([planning lines 117 to 133][planning-lines-117-to-133],
   [`stored-image-lifetime.ts:32`][stored-image-lifetime-ts-32]).
   The Hetzner backend has no stored-image reader and no 24-hour sweep today;
   its `destroy --all` sweep selects only snapshots labelled `mvm=true`
   ([`destroy-and-list.ts:269`][destroy-and-list-ts-269],
   [`config.ts:151`](../src/backend/hetzner/config.ts#L151)).
   A CachyOS image labelled `mvm=cachyos-plain`,
   as Google Cloud labels its image
   ([`cachyos-image-labels.ts:53`][cachyos-image-labels-ts-53]),
   is therefore not found by that sweep.
   Hetzner's label selector supports `mvm in (true,cachyos-plain)`
   ([API specification][hetzner-api],
   section "Label Selector"),
   so a clean-up can select both without treating CachyOS as the dev-tools image.
- **A Hetzner server cannot be told to delete itself.**
   A read of the Cloud API specification on 2026-12-23 found no server expiry,
   run-duration limit or termination action;
   `auto_delete` appears only in Primary IP operations.
   `mvm` refuses `--delete-after` on every backend except Google Cloud,
   saying the provider has no such setting
   ([`delete-after.ts:45`](../src/backend/delete-after.ts#L45-L47),
   [`registry.ts:355`](../src/backend/registry.ts#L355-L360)).
   If `mvm` is killed during a bake,
   a temporary server and a snapshot can remain and keep billing.

## How a CachyOS disk gets onto a Hetzner Cloud machine and into an image

All requests go to `https://api.hetzner.cloud/v1`
([`api.ts:33`](../src/backend/hetzner/api.ts#L33)) with `Authorization: Bearer $HCLOUD_TOKEN`;
`mvm` already reads that token from `HCLOUD_TOKEN` or the encrypted store
([`config.ts:29`](../src/backend/hetzner/config.ts#L29),
[`README.md:3900`](../README.md#L3899-L3906)).

1.  **Ensure a project SSH key.**
    `POST /ssh_keys` with `name` and `public_key` returns an SSH key ID
    ([API specification][hetzner-api],
    operation `create_ssh_key`).
    `mvm` already keeps a managed keypair and uploads its public key when the project lacks it
    ([`ssh-key.ts:226`](../src/backend/hetzner/ssh-key.ts#L226-L251)).
2.  **Create a stopped temporary server.**
    `POST /servers` with `name`,
    `server_type` (CPX12 or CPX02),
    `image` (a bootable system image,
    for example `ubuntu-24.04`),
    `location` (`fsn1`,
    `nbg1` or `hel1`),
    `ssh_keys` with the key ID,
    `labels` including `mvm=true`,
    and `start_after_create: false`
    ([API specification][hetzner-api],
    operation `create_server`).
    `hcloud-upload-image` creates its helper stopped so rescue is enabled before the first boot
    ([`client.go:400`][client-go-400]).
    `mvm`'s `createServer` helper always sends `start_after_create: true`
    ([`api-resources.ts:87`][api-resources-ts-87]),
    so this flow needs a wrapper option or a power-off before rescue.
3.  **Enable rescue mode.**
    `POST /servers/{id}/actions/enable_rescue` with `{"type":"linux64","ssh_keys":[KEY_ID]}`
    returns a root password and an action
    ([API specification][hetzner-api],
    operation `enable_server_rescue`).
    Rescue stays active for 60 minutes or until the first boot into it,
    and enabling it does not reboot the server
    ([Hetzner rescue guide][hetzner-rescue],
    [API specification][hetzner-api]).
4.  **Boot the server into rescue.**
    If the server was created stopped,
    `POST /servers/{id}/actions/poweron`;
    if it is running,
    `POST /servers/{id}/actions/reset` cuts power and starts it again
    ([API specification][hetzner-api],
    operations `poweron_server` and `reset_server`).
    Wait for the returned action to report `success`.
    `hcloud-upload-image` enables rescue first and then powers the stopped server on
    ([`client.go:241`][client-go-241]).
5.  **SSH into rescue and write the disk.**
    Connect as `root` to the server's public IPv4
    ([Hetzner rescue guide][hetzner-rescue]).
    Inside rescue,
    download the release's `SHA256SUMS` and `cachyos-server-x86-64.raw.zst`,
    check that exactly one line names the file and its digest matches,
    then decompress and write it to `/dev/sda` and `sync`.
    `mvm` already has that script for Google Cloud
    ([`cachyos-disk-write-script.ts:30`][cachyos-disk-write-script-ts-30]):
    ```sh
    # package/mvm/cli/src/backend/gcloud/cachyos-disk-write-script.ts
    curl --fail --location --silent --show-error --retry 3 --proto-redir =https --output "$work/$file" "$release/$file"
    printf '%s  %s\n' "${matches,,}" "$work/$file" | sha256sum --check --status
    zstd --decompress --stdout "$work/$file" \
      | dd of=/dev/sda bs=4M iflag=fullblock conv=sparse,fsync,notrunc status=none
    sync
    ```
    `hcloud-upload-image` instead uses `wget`,
    `zstd -cd`,
    `dd of=/dev/sda bs=4M conv=sparse`
    and clears the disk first with `blkdiscard --force /dev/sda`
    ([`client.go:310`][client-go-310],
    [`client.go:596`][client-go-596]).
    The rescue filesystem is RAM-backed,
    so the temporary copy of the 407 MB archive must fit there;
    a streaming download with no temporary file avoids that need,
    but the Google Cloud script currently saves the archive under `/var/tmp`.
6.  **Shut the server down before snapshotting.**
    Run `shutdown now` over SSH as `hcloud-upload-image` does
    ([`client.go:336`][client-go-336]),
    or call `POST /servers/{id}/actions/shutdown`
    and poll `GET /servers/{id}` until `status` is `off`.
    The API says `shutdown`'s action status only reports that the request was sent,
    while `POST /servers/{id}/actions/poweroff` cuts power and reports the stop,
    and `create_server_image` recommends shutting down for a consistent image
    ([API specification][hetzner-api]).
7.  **Create the stored snapshot with labels.**
    `POST /servers/{id}/actions/create_image` with `{"description":"...","type":"snapshot","labels":{...}}`
    returns an action and an image
    ([API specification][hetzner-api],
    operation `create_server_image`).
    Wait for the action to report `success`;
    the response image has `id` and `image_size`.
    A snapshot is independent of the server and survives server deletion;
    a backup is bound to the server and deleted with it
    ([API specification][hetzner-api],
    [snapshot FAQ][hetzner-snapshots-faq]).
    Labels use keys and values up to 63 characters with letters,
    digits,
    dashes,
    underscores or dots
    ([API specification][hetzner-api],
    section "Labels").
    Use the same three labels Google Cloud uses for the plain CachyOS image,
    `mvm=cachyos-plain`,
    `mvm-image-made-at` with the epoch milliseconds,
    and `mvm-image-digest` with the first 12 hex characters of the recipe digest
    ([`cachyos-image-labels.ts:53`][cachyos-image-labels-ts-53],
    [`stored-image-labels.ts:22`][stored-image-labels-ts-22]).
8.  **Delete the temporary server.**
    `DELETE /servers/{id}` immediately removes the server and returns an action
    ([API specification][hetzner-api],
    operation `delete_server`).
    `mvm` already waits for such an action to report `success`
    ([`destroy-and-list.ts:154`][destroy-and-list-ts-154],
    [`delete-wait.ts:66`](../src/backend/hetzner/delete-wait.ts#L66)).
    Billing for a server stops only when the server is deleted,
    and a powered-off server still bills
    ([billing FAQ][hetzner-billing]).
    `hcloud-upload-image` deletes its temporary server in a deferred cleanup after image creation
    ([`client.go:427`][client-go-427]).
9.  **Boot a machine from the snapshot by image ID.**
    `POST /servers` accepts an image ID or name in `image`
    ([API specification][hetzner-api],
    operation `create_server`),
    but a snapshot has no name;
    the API says `image.name` is set only for system images
    ([API specification][hetzner-api],
    image schema),
    and `rebuild` accepts a name only for system images too.
    Pass the numeric snapshot image ID and the managed key ID.
    The guest's `cloud-init` reads the Hetzner datasource and its `public-keys`
    ([`DataSourceHetzner.py:167`][datasourcehetzner-py-167]):
    the CachyOS config creates user `cachyos` with passwordless `sudo`,
    keeps root disabled,
    disables SSH password auth,
    and grows the root partition to the rented disk
    ([`99-cachyos.cfg` lines 3 to 24][99-cachyos-cfg-lines-3-to-24]).
10. **Delete the stored snapshot when it is no longer wanted.**
    `DELETE /images/{id}` deletes a snapshot
    ([API specification][hetzner-api],
    operation `delete_image`);
    `mvm` already has `deleteImage`
    ([`api-resources.ts:489`][api-resources-ts-489]),
    but the Hetzner backend exposes no `removeImage` command,
    so `mvm --backend hetzner remove-image` refuses with the message that the backend stores no image
    ([`hetzner/index.ts:41`](../src/backend/hetzner/index.ts#L41-L55),
    [`commands-about-what-a-backend-keeps.ts:101`][commands-about-what-a-backend-keeps-ts-101]).

## Does the rescue system have curl, zstd and sha256sum

Hetzner documents the rescue system as a minimal Linux distribution and lists no packages
([Hetzner rescue guide][hetzner-rescue]).
The evidence found for each tool is indirect:

- **`curl`**:
   a community Packer build with `rescue = "linux64"` runs `curl` and `sha256sum -c -` inside the
   Hetzner Cloud rescue system
   ([Packer hcloud post][packer-hcloud-post]),
   and the Arch Wiki's Hetzner Cloud guide downloads its cloud image with `curl`
   ([Arch Linux on a VPS][archwiki-hetzner]).
   `hcloud-upload-image` uses `wget` instead
   ([`client.go:600`][client-go-600]).
- **`sha256sum`**:
   the same Packer build checks a digest with `sha256sum -c -` inside the same rescue system
   ([Packer hcloud post][packer-hcloud-post]).
   The Google Cloud CachyOS script also makes `awk`,
   `sha256sum`,
   `zstd`,
   `dd`,
   `mktemp` and `sync` requirements
   ([`cachyos-disk-write-script.ts:30`][cachyos-disk-write-script-ts-30]).
- **`zstd`**:
   no Hetzner page lists it.
   `hcloud-upload-image` runs `zstd -cd` in the rescue system for zstd-compressed uploads,
   and CachyOS's README points Hetzner users to that tool with a `.raw.zst` file
   ([`client.go:610`][client-go-610],
   [CachyOS README lines 85 to 95][readme-lines-85-to-95]).
   That is the strongest evidence that `zstd` exists there,
   but it is the tool's code and not a Hetzner promise.
- **The other tools**:
   `bash` is needed for `pipefail` in `hcloud-upload-image`
   ([`client.go:631`][client-go-631]),
   and `dd` and `sync` are both called in its write command
   ([`client.go:617`][client-go-617]).
   `awk` and `mktemp` remain unmentioned by any Hetzner or community source read here.
   A real rescue boot with a `command -v` probe settles all of them.

## What one bake costs

- The temporary server bills by the hour rounded up,
   so a bake of a few minutes costs one whole hour
   ([billing FAQ][hetzner-billing]).
   On 2026-12-23 CPX02 listed EUR 0.0088 per hour,
   CPX12 listed EUR 0.0160 per hour,
   and CX23 listed EUR 0.0096 per hour while marked not available
   ([regular pricing page][hetzner-pricing-regular],
   [cost-optimized pricing page][hetzner-pricing-cost]).
   Those prices exclude VAT and include IPv4 on the pricing page;
   Hetzner's billing FAQ says server and Primary IP appear separately on invoices
   ([billing FAQ][hetzner-billing]).
- Snapshot storage is EUR 0.0143 per GB per month excluding VAT,
   prorated for part of a month and billed on compressed space
   ([pricing page][hetzner-pricing-regular],
   [billing FAQ][hetzner-billing]).
   The API's `image_size` is the billed size
   ([API specification][hetzner-api]).
   The `.qcow2` asset's header reports a 2,139,320,832-byte virtual disk,
   about 2 GiB,
   measured from the `2026.11.30` release asset;
   the raw image is the same virtual disk compressed to 407,550,297 bytes.
   The snapshot's compressed `image_size` can therefore be under 2 GB,
   and only a real snapshot shows the exact value.
- A 24-hour image costs one thirtieth of its monthly snapshot price
   ([planning lines 168 to 169][planning-lines-168-to-169]).
   At 2 GB that is about EUR 0.0010 for the day;
   at 0.4 GB it is about EUR 0.0002.
   One bake on CPX12 therefore costs at least EUR 0.0160 plus that snapshot fraction,
   and one on CPX02 costs at least EUR 0.0088 if 1 GB RAM proves enough.
- Incoming traffic is not billed
   ([billing FAQ][hetzner-billing]),
   so the 407 MB download adds no egress charge.
   No bake time was measured here;
   Google Cloud measured 248 seconds for its image bake on real machines
   ([`cachyos-image-for-create.ts:35`][cachyos-image-for-create-ts-35]),
   and a Hetzner bake has never been timed.

## How long the stored image is kept

Hetzner keeps a snapshot until a user deletes it:
snapshots are never deleted or updated automatically,
and they survive the server they were taken from
([snapshot overview][hetzner-snapshots],
[snapshot FAQ][hetzner-snapshots-faq]).
Hetzner also says a snapshot is not location bound and a new server's architecture must match it
([snapshot FAQ][hetzner-snapshots-faq]).

`mvm`'s owner decided on 2026-12-23 that every cloud image expires after 24 hours,
no create uses an image from 24 hours on,
and an expired image is removed when a command meets it
([planning lines 117 to 133][planning-lines-117-to-133]).
The shared constant is `STORED_IMAGE_LIFETIME_MS = MS_PER_DAY`
([`stored-image-lifetime.ts:32`][stored-image-lifetime-ts-32]),
and an image is expired once its `mvm-image-made-at` time is at least 24 hours old
([`stored-image-lifetime.ts:130`][stored-image-lifetime-ts-130]).

The Hetzner backend has none of that stored-image machinery today:

- `mvm --backend gcloud` lists both `mvm=true` and `mvm=cachyos-plain` images and deletes expired ones
   ([`stored-image-store.ts:105`][stored-image-store-ts-105],
   [`stored-image-store.ts:235`][stored-image-store-ts-235]).
- `mvm --backend hetzner` lists snapshot images only with `MVM_LABEL_SELECTOR`,
   which is `mvm=true`
   ([`destroy-and-list.ts:269`][destroy-and-list-ts-269],
   [`config.ts:151`](../src/backend/hetzner/config.ts#L151)).
- The Hetzner backend has no `removeImage` or `bakeStoredImage` member
   ([`hetzner/index.ts:41`](../src/backend/hetzner/index.ts#L41-L55),
   [`types.ts:441`](../src/backend/types.ts#L441-L447)).
- The shared lock already reclaims a lock file whose owning process is gone
   ([`stored-image-bake-lock.ts:340`][stored-image-bake-lock-ts-340]).
   A Hetzner CachyOS bake can reuse it with its own backend name,
   as the Google Cloud CachyOS bake uses `gcloud-cachyos-plain`
   ([`cachyos-image-bake.ts:77`][cachyos-image-bake-ts-77]).

So a CachyOS snapshot must carry the three labels and the Hetzner clean-up must select
`mvm in (true,cachyos-plain)` or read the `mvm` label value.
Otherwise the snapshot stays and bills until a person deletes it.

## What mvm has already

- A full Hetzner backend with token reading,
   location fallback,
   managed SSH key upload,
   server create,
   clone,
   destroy,
   destroy-all,
   list,
   exec,
   sizes and update
   ([`hetzner/index.ts:41`](../src/backend/hetzner/index.ts#L41-L55),
   [`ssh-key.ts:226`](../src/backend/hetzner/ssh-key.ts#L226-L251),
   [`create-with-fallback.ts:57`][create-with-fallback-ts-57]).
- Typed API helpers for the flow's last half:
   `createServer`,
   `createImage`,
   `deleteImage` and `listImages`
   ([`api-resources.ts:54`][api-resources-ts-54],
   [`api-resources.ts:400`][api-resources-ts-400]).
   The clone path already snapshots a server with `mvmLabels` and deletes the snapshot by ID
   ([`lifecycle.ts:456`](../src/backend/hetzner/lifecycle.ts#L456-L477),
   [`lifecycle.ts:266`](../src/backend/hetzner/lifecycle.ts#L266-L286)).
- Labels `mvm=true` and `mvm-os=linux` on every mvm-created server and snapshot
   ([`create-with-fallback.ts:57`][create-with-fallback-ts-57]),
   and a delete wait that reads the provider action
   ([`destroy-and-list.ts:154`][destroy-and-list-ts-154]).
- On Google Cloud,
   a complete plain CachyOS helper bake:
   `.raw.zst` download with `SHA256SUMS` check,
   a disk-write script,
   image labels,
   a separate bake lock,
   a 24-hour stored-image reader,
   and an abort guard that removes what a failed bake made
   ([`cachyos-image-bake.ts:179`][cachyos-image-bake-ts-179],
   [`cachyos-image-for-create.ts:130`][cachyos-image-for-create-ts-130]).
   That is the pattern a Hetzner bake would copy.

What the Hetzner backend does not have:

- No CachyOS constants or file choice under `src/backend/hetzner/`.
- No `enable_rescue`,
   `reset`,
   `poweron`,
   `shutdown` or `poweroff` wrapper.
- `createServer` always sends `start_after_create: true`
   ([`api-resources.ts:87`][api-resources-ts-87]),
   unlike the stopped helper `hcloud-upload-image` creates.
- No stored-image reader,
   lifetime check,
   or 24-hour sweep for Hetzner,
   and the existing snapshot sweep selects only `mvm=true`.
- No `removeImage` or `bakeStoredImage` member on the Hetzner backend,
   and `mvm --backend hetzner create --image cachyos-plain` would pass the literal
   `cachyos-plain` to `resolveHetznerImage` and then to `POST /servers`,
   because an unknown shorthand is returned unchanged
   ([`images.ts:62`](../src/backend/hetzner/images.ts#L62-L72)).
- No `--delete-after` support,
   refused before provider contact
   ([`delete-after.ts:45`](../src/backend/delete-after.ts#L45-L47),
   [`registry.ts:355`](../src/backend/registry.ts#L355-L360)).

## What is left if mvm is killed

- **A temporary server,
   if it was created before the kill.**
   Hetzner has no server expiry,
   bills a server until it is deleted,
   and bills a powered-off server as well
   ([billing FAQ][hetzner-billing]).
   A server created through `createWithFallback` carries `mvm=true`,
   so `mvm --backend hetzner list` shows it and `mvm --backend hetzner destroy --all` deletes it
   ([`destroy-and-list.ts:206`][destroy-and-list-ts-206]).
   If rescue was enabled and never booted,
   Hetzner disables rescue after 60 minutes or on the first boot
   ([Hetzner rescue guide][hetzner-rescue],
   [API specification][hetzner-api]).
   The server then stays on its original system image until deleted.
- **A snapshot,
   if `create_image` succeeded before the kill.**
   It remains after the server is deleted,
   is billed for its compressed size,
   and keeps billing until deleted
   ([snapshot overview][hetzner-snapshots],
   [billing FAQ][hetzner-billing]).
   If it carries `mvm=cachyos-plain`,
   the current `destroy --all` sweep does not select it
   ([`destroy-and-list.ts:269`][destroy-and-list-ts-269]);
   a person must call `DELETE /images/{id}` or a new sweep must select it.
   If the kill happened while `create_image` was running,
   the action may still finish and leave a snapshot.
- **A local bake lock,
   if a bake had claimed one.**
   The next claim removes the stale lock when its recorded PID is no longer alive
   ([`stored-image-bake-lock.ts:340`][stored-image-bake-lock-ts-340]).
   A lock whose owner PID was reused by an unrelated process stays until that process exits,
   because the lock records only PID and start time.
- **A partially written root disk,
   if the kill happened during the write.**
   The server remains and its disk is incomplete;
   it should be deleted and restarted rather than snapshotted.
   A `SIGINT` or `SIGTERM` handler with an `await using` cleanup like Google Cloud's bake guard
   makes the script remove what it made,
   but `SIGKILL` and a host crash bypass it,
   and Hetzner itself deletes nothing by itself.

## What only a real machine can show

- Which of `curl`,
   `wget`,
   `zstd`,
   `sha256sum`,
   `awk`,
   `mktemp`,
   `dd`,
   `sync` and `bash` exist in the `linux64` rescue system,
   and their versions.
   Hetzner documents no package list.
- Whether CPX02's 1 GB RAM has room for the 407 MB archive and SHA256SUMS in its RAM-backed rescue filesystem,
   and what the rescue root size is on CPX02 and CPX12.
   The 960 MB figure is one observation on x86 from 2025-05-03
   ([`client.go:47`][its-observed-rescue-size]).
- Which firmware a chosen server type boots,
   whether the hybrid CachyOS GRUB boots under both CX's legacy BIOS and CPX or CCX's UEFI,
   and whether the image then stays reachable by SSH.
   CachyOS's README names Hetzner as a legacy BIOS host
   ([README line 45][readme-line-45]),
   while community reports put CPX and CCX on UEFI
   ([srvos issue 732][srvos-uefi]).
- Whether `cloud-init` selects `DataSourceHetzner`,
   reads the metadata at `169.254.169.254`,
   creates `cachyos`,
   injects the SSH key into `cachyos`,
   and grows `/` to the rented disk.
   The config has `disable_root: true` and creates `cachyos` with passwordless sudo
   ([`99-cachyos.cfg` lines 3 to 24][99-cachyos-cfg-lines-3-to-24]),
   and `DataSourceHetzner` stores Hetzner's `vendor_data` in `vendordata_raw`
   ([line 177][line-177]).
   The Arch Wiki reports that Hetzner's `vendor_data` overrides the distro and sets the default
   user to root without setting `disable_root: false`,
   which blocks login
   ([Arch Linux on a VPS][archwiki-hetzner]).
   Whether that happens with this CachyOS config is unmeasured.
- The CPU flags each Hetzner type exposes to the guest,
   whether `x86-64-v3` runs on CX,
   CPX and CCX,
   and whether an `x86-64-v4` snapshot fails on CX or US CPX and CCX.
- The real time for download,
   write,
   shutdown and `create_image`,
   the snapshot's `image_size`,
   its true monthly cost,
   and whether `shutdown now` or the API's `poweroff` leaves a snapshot that boots cleanly.
- Whether a snapshot taken on one type boots after a move to another type and location.
   Hetzner says a snapshot is not location bound and its architecture must match
   ([snapshot FAQ][hetzner-snapshots-faq]),
   but the CPU level and firmware of the target type are not part of the snapshot's contract.

[hetzner-api]: https://docs.hetzner.cloud/cloud.spec.json
[hetzner-billing]: https://docs.hetzner.com/cloud/billing/faq/
[hetzner-snapshots]: https://docs.hetzner.com/cloud/servers/backups-snapshots/overview/
[hetzner-snapshots-faq]: https://docs.hetzner.com/cloud/servers/backups-snapshots/faq/
[hetzner-rescue]: https://docs.hetzner.com/cloud/servers/getting-started/rescue-system/
[hetzner-cpu-faq]: https://docs.hetzner.com/cloud/technical-details/faq/
[hetzner-pricing-regular]: https://www.hetzner.com/cloud/regular-performance/
[hetzner-pricing-cost]: https://www.hetzner.com/cloud/cost-optimized/
[hetzner-uefi]: https://docs.hetzner.com/robot/dedicated-server/operating-systems/uefi/
[cachyos-release]: https://github.com/CachyOS/Server-Edition/releases/tag/2026.11.30
[srvos-uefi]: https://github.com/nix-community/srvos/issues/732
[archwiki-hetzner]: https://wiki.archlinux.org/title/Arch_Linux_on_a_VPS#Hetzner_Cloud

[hcloud-upload-image-readme]: https://github.com/apricote/hcloud-upload-image/blob/add1bceabce1bdea59cf5b6445320ca93fae40c8/README.md#L16-L27
[readme-line-21]: https://github.com/CachyOS/Server-Edition/blob/b7f69791a911389c4e39707fea7cf981e6fab0d8/README.md#L21
[readme-lines-85-to-95]: https://github.com/CachyOS/Server-Edition/blob/b7f69791a911389c4e39707fea7cf981e6fab0d8/README.md#L85-L95
[the-tool-s-upload-documentation]: https://github.com/apricote/hcloud-upload-image/blob/add1bceabce1bdea59cf5b6445320ca93fae40c8/docs/reference/cli/hcloud-upload-image_upload.md#L10-L18
[its-observed-rescue-size]: https://github.com/apricote/hcloud-upload-image/blob/add1bceabce1bdea59cf5b6445320ca93fae40c8/hcloudimages/client.go#L47-L49
[readme-line-45]: https://github.com/CachyOS/Server-Edition/blob/b7f69791a911389c4e39707fea7cf981e6fab0d8/README.md#L45
[cloud-profile-lines-1-to-31]: https://github.com/CachyOS/Server-Edition/blob/b7f69791a911389c4e39707fea7cf981e6fab0d8/mkosi.profiles/cloud/mkosi.conf#L1-L31
[bios-boot-partition]: https://github.com/CachyOS/Server-Edition/blob/b7f69791a911389c4e39707fea7cf981e6fab0d8/mkosi.repart/00-bios.conf#L1-L5
[esp]: https://github.com/CachyOS/Server-Edition/blob/b7f69791a911389c4e39707fea7cf981e6fab0d8/mkosi.repart/01-esp.conf#L1-L7
[guix-commit-b5e047f]: https://codeberg.org/guix/guix/commit/b5e047ff9b400585cff590b7ee2f1629b24f6148
[99-cachyos-cfg-lines-27-to-38]: https://github.com/CachyOS/Server-Edition/blob/b7f69791a911389c4e39707fea7cf981e6fab0d8/mkosi.extra/etc/cloud/cloud.cfg.d/99-cachyos.cfg#L27-L38
[datasourcehetzner-py-lines-223-to-234]: https://github.com/canonical/cloud-init/blob/f8677636e7dc3ae0ac6ceb826eb368e48e3ee34b/cloudinit/sources/DataSourceHetzner.py#L223-L234
[lines-40-to-44]: https://github.com/canonical/cloud-init/blob/f8677636e7dc3ae0ac6ceb826eb368e48e3ee34b/cloudinit/sources/DataSourceHetzner.py#L40-L44
[line-175]: https://github.com/canonical/cloud-init/blob/f8677636e7dc3ae0ac6ceb826eb368e48e3ee34b/cloudinit/sources/DataSourceHetzner.py#L175
[readme-lines-11-to-12]: https://github.com/CachyOS/Server-Edition/blob/b7f69791a911389c4e39707fea7cf981e6fab0d8/README.md#L11-L12
[planning-lines-117-to-133]: ../../../../doc/planning/mvm-default-images-carry-the-repositorys-dev-tools.md#L117-L133
[stored-image-lifetime-ts-32]: ../src/backend/stored-cloud-images/stored-image-lifetime.ts#L32
[destroy-and-list-ts-269]: ../src/backend/hetzner/destroy-and-list.ts#L269-L279
[cachyos-image-labels-ts-53]: ../src/backend/gcloud/cachyos-image-labels.ts#L53-L68
[client-go-400]: https://github.com/apricote/hcloud-upload-image/blob/add1bceabce1bdea59cf5b6445320ca93fae40c8/hcloudimages/client.go#L400-L413
[api-resources-ts-87]: ../src/backend/hetzner/api-resources.ts#L81-L88
[client-go-241]: https://github.com/apricote/hcloud-upload-image/blob/add1bceabce1bdea59cf5b6445320ca93fae40c8/hcloudimages/client.go#L241-L272
[cachyos-disk-write-script-ts-30]: ../src/backend/gcloud/cachyos-disk-write-script.ts#L30-L41
[client-go-310]: https://github.com/apricote/hcloud-upload-image/blob/add1bceabce1bdea59cf5b6445320ca93fae40c8/hcloudimages/client.go#L310-L343
[client-go-596]: https://github.com/apricote/hcloud-upload-image/blob/add1bceabce1bdea59cf5b6445320ca93fae40c8/hcloudimages/client.go#L596-L634
[client-go-336]: https://github.com/apricote/hcloud-upload-image/blob/add1bceabce1bdea59cf5b6445320ca93fae40c8/hcloudimages/client.go#L336-L343
[stored-image-labels-ts-22]: ../src/backend/gcloud/stored-image-labels.ts#L22-L33
[destroy-and-list-ts-154]: ../src/backend/hetzner/destroy-and-list.ts#L154-L167
[client-go-427]: https://github.com/apricote/hcloud-upload-image/blob/add1bceabce1bdea59cf5b6445320ca93fae40c8/hcloudimages/client.go#L427-L441
[datasourcehetzner-py-167]: https://github.com/canonical/cloud-init/blob/f8677636e7dc3ae0ac6ceb826eb368e48e3ee34b/cloudinit/sources/DataSourceHetzner.py#L167-L177
[99-cachyos-cfg-lines-3-to-24]: https://github.com/CachyOS/Server-Edition/blob/b7f69791a911389c4e39707fea7cf981e6fab0d8/mkosi.extra/etc/cloud/cloud.cfg.d/99-cachyos.cfg#L3-L24
[api-resources-ts-489]: ../src/backend/hetzner/api-resources.ts#L489-L493
[commands-about-what-a-backend-keeps-ts-101]: ../src/commands-about-what-a-backend-keeps.ts#L101-L107
[packer-hcloud-post]: https://tatusl.dev/posts/customized-hcloud-images-with-packer/
[client-go-600]: https://github.com/apricote/hcloud-upload-image/blob/add1bceabce1bdea59cf5b6445320ca93fae40c8/hcloudimages/client.go#L600-L602
[client-go-610]: https://github.com/apricote/hcloud-upload-image/blob/add1bceabce1bdea59cf5b6445320ca93fae40c8/hcloudimages/client.go#L610-L611
[client-go-631]: https://github.com/apricote/hcloud-upload-image/blob/add1bceabce1bdea59cf5b6445320ca93fae40c8/hcloudimages/client.go#L631-L632
[client-go-617]: https://github.com/apricote/hcloud-upload-image/blob/add1bceabce1bdea59cf5b6445320ca93fae40c8/hcloudimages/client.go#L617-L630
[planning-lines-168-to-169]: ../../../../doc/planning/mvm-default-images-carry-the-repositorys-dev-tools.md#L168-L169
[cachyos-image-for-create-ts-35]: ../src/backend/gcloud/cachyos-image-for-create.ts#L35-L40
[stored-image-lifetime-ts-130]: ../src/backend/stored-cloud-images/stored-image-lifetime.ts#L130-L142
[stored-image-store-ts-105]: ../src/backend/gcloud/stored-image-store.ts#L105-L145
[stored-image-store-ts-235]: ../src/backend/gcloud/stored-image-store.ts#L235-L305
[stored-image-bake-lock-ts-340]: ../src/backend/stored-cloud-images/stored-image-bake-lock.ts#L340-L348
[cachyos-image-bake-ts-77]: ../src/backend/gcloud/cachyos-image-bake.ts#L77
[create-with-fallback-ts-57]: ../src/backend/hetzner/create-with-fallback.ts#L57-L62
[api-resources-ts-54]: ../src/backend/hetzner/api-resources.ts#L54-L89
[api-resources-ts-400]: ../src/backend/hetzner/api-resources.ts#L400-L493
[cachyos-image-bake-ts-179]: ../src/backend/gcloud/cachyos-image-bake.ts#L179-L290
[cachyos-image-for-create-ts-130]: ../src/backend/gcloud/cachyos-image-for-create.ts#L130-L200
[destroy-and-list-ts-206]: ../src/backend/hetzner/destroy-and-list.ts#L206-L279
[line-177]: https://github.com/canonical/cloud-init/blob/f8677636e7dc3ae0ac6ceb826eb368e48e3ee34b/cloudinit/sources/DataSourceHetzner.py#L177
