# Can an OVHcloud machine run a CachyOS image of our own

Status:
unapproved and non-final.
A Pi run wrote this page on 2026-12-23T18:47:00-05:00,
from a branch that changes no source file,
and its report cites no owner acceptance.
What is done:
the page answers whether the login mvm holds can use OVHcloud's image service,
whether the image service imports CachyOS's file by address,
which CachyOS release file fits,
what storing an image costs and how long OVHcloud keeps it,
whether an image can carry a delete time or a label that a 24-hour clean-up finds,
which OVHcloud machine types show the processor level CachyOS needs,
what is left if mvm is killed on the way,
and what of all this mvm already has.
What is checked:
OVHcloud Public Cloud documentation read on 2026-12-23,
the OVHcloud API schema at `https://eu.api.ovh.com/v1/cloud.json` read on 2026-12-23,
OpenStack Image API v2 documentation read on 2026-12-23,
the OVHcloud Public Cloud price page for Canada read on 2026-12-23,
the CachyOS Server Edition release `2026.11.30` at repository commit `b7f69791a911389c4e39707fea7cf981e6fab0d8`,
the baseline `.qcow2` downloaded and read with `qemu-img info` on this workstation,
and the mvm sources linked under each claim.
No OpenStack user was created or used,
no image was uploaded or imported,
no machine was rented,
and no OVHcloud API credential was used.
What is open:
what only a real OpenStack user and a real machine can show,
listed under "What only a real machine can show".

## The answer

- The OVHcloud API login mvm has cannot upload or import an image.
   mvm signs requests to OVHcloud's own API with the three script keys it already holds.
   That API's image routes are reads.
   OVHcloud's own schema has no image create,
   upload or import route.
   The image service is OpenStack Glance,
   and OVHcloud's guide reaches it with an OpenStack user's username and password.
   mvm holds no OpenStack user credential.
   The same OVHcloud login can still boot an image by identifier,
   and can snapshot an instance and delete the snapshot.
- Import by address is available in Glance and is not promised by OVHcloud's Public Cloud pages.
   Glance has a `web-download` import workflow that takes a URL and downloads server-side.
   Whether a cloud enables it is per cloud,
   and a cloud answers `GET /v2/info/import` with its `import-methods`.
   OVHcloud's Public Cloud guide documents only a local file upload or Horizon,
   and OVHcloud's hosted private cloud guide says `web_download` is disabled there.
   What the Public Cloud Glance endpoint answers is for a real OpenStack user to read.
- The baseline `.qcow2` fits the route OVHcloud documents.
   OVHcloud accepts `raw` or `qcow2` and creates a private image from a local file with the OpenStack CLI,
   whose example passes `raw`.
   The CachyOS release publishes an OpenStack-targeted `qcow2` for each x86-64 level.
   That disk is hybrid BIOS and UEFI with GRUB,
   has virtio drivers and GPT auto-discovery in its initramfs,
   and ships cloud-init configured with the `OpenStack` datasource and a default user named `cachyos`.
- Storage costs CA$0.0158 per GB-month,
   or CA$0.000022 per GB-hour,
   in the Canada price list.
   The price page bills the Private Image Catalog by space used with a granularity of one GB.
   It lists the same monthly figure for Instance Backup.
   OVHcloud's billing page says images and snapshots are billed per GB per month regardless of source.
   The size OVHcloud reads is not stated,
   so the baseline image costs between CA$0.0158 and CA$0.0474 a month depending on the size and unit it bills.
- OVHcloud gives an image no deletion time and no writable label through the OVHcloud API.
   The image schema has `creationDate`,
   `name` and a read-only `tags` field,
   and the API schema has no image update route.
   Glance images have key-value properties and tags,
   but no expiry field either.
   The 24-hour lifetime is mvm's own rule,
   applied by reading a label mvm wrote and comparing it with the current time.
   A clean-up that reads that label from a Glance image needs an OpenStack credential,
   not the OVHcloud API login mvm has.
   mvm's OVHcloud backend has no such stored-image clean-up today.
- No OVHcloud flavor states an x86-64 level.
   The flavor schema lists vCPUs,
   RAM,
   disk and capabilities,
   with no processor model.
   OVHcloud's price page states clock speeds for the general-purpose ranges.
   An OVHcloud roadmap answer names AMD EPYC Milan for some ranges.
   The safe choice is the baseline `x86-64` file;
   a `v3` or `v4` file needs a probe inside a real OVHcloud machine first.
- mvm has no CachyOS support on OVHcloud today.
   Its OVHcloud backend reads images and snapshots,
   creates machines from an image identifier,
   snapshots during clone,
   and sweeps `mvm-` named snapshots in `destroy --all --no-enforce-one-round`.
   It has no image uploader,
   no image deleter,
   no stored-image catalogue,
   and no age-based clean-up.
   The CachyOS image downloader,
   checksum check and stored-image lifetime rules exist elsewhere in mvm.

## The OVHcloud login mvm holds, and what it can call

mvm's OVHcloud backend takes `OVH_ENDPOINT`,
`OVH_APPLICATION_KEY`,
`OVH_APPLICATION_SECRET` and `OVH_CONSUMER_KEY` from the environment,
and the project from `MVM_OVH_PROJECT_ID`
([`config.ts`](../src/backend/ovh/config.ts#L33-L56)).
It signs each request with those keys and the timestamp from OVHcloud's `/1.0/auth/time`
([`api-signature.ts`](../src/backend/ovh/api-signature.ts#L101-L139),
[`api.ts`](../src/backend/ovh/api.ts#L512-L607)).
Every cloud call is prefixed `/v1/cloud/project/<project>`
([`api-resources.ts`](../src/backend/ovh/api-resources.ts#L38)).

The image and snapshot calls in the backend are:

- `GET /cloud/project/{serviceName}/image` to list a region's images
   ([`listImages`](../src/backend/ovh/api-resources.ts#L432-L441)).
- `GET /cloud/project/{serviceName}/image/{imageId}` to read one image
   ([`getImage`](../src/backend/ovh/api-resources.ts#L484-L513)).
- `POST /cloud/project/{serviceName}/instance` with an `imageId` to make a machine
   ([`createInstance`](../src/backend/ovh/api-resources.ts#L344-L372)).
- `POST /cloud/project/{serviceName}/instance/{instanceId}/snapshot` to make a snapshot
   ([`createSnapshot`](../src/backend/ovh/api-resources.ts#L669-L681)).
- `GET /cloud/project/{serviceName}/snapshot` and `DELETE .../snapshot/{imageId}`
   ([`listSnapshots`](../src/backend/ovh/api-resources.ts#L693-L698),
   [`deleteSnapshot`](../src/backend/ovh/api-resources.ts#L711-L722)).

The OVHcloud API schema at `https://eu.api.ovh.com/v1/cloud.json`,
read on 2026-12-23,
has `GET` routes for `/cloud/project/{serviceName}/image` and `/image/{imageId}`,
and no `POST`,
`PUT` or `DELETE` route for an image.
A search for `createImage` or an import action finds none.
The schema does have `POST /cloud/project/{serviceName}/instance/{instanceId}/snapshot`
and `DELETE /cloud/project/{serviceName}/snapshot/{snapshotId}`.
So the login mvm already has can boot an image that already exists,
can save a running instance's disk as a snapshot,
and can delete that snapshot,
but cannot upload a file into the image catalogue.

OVHcloud's guide says access to Horizon and the OpenStack APIs is established with username and password pairs called OpenStack users
([Managing OpenStack users](https://docs.ovhcloud.com/en/guides/public-cloud/cross-functional/create-and-delete-a-user#managing-openstack-users)).
Its upload guide lists an OpenStack user as a prerequisite,
downloads an OpenStack RC file from the project,
and asks for that user's password when the file is sourced
([Uploading your own image](https://docs.ovhcloud.com/en/guides/public-cloud/compute/upload-own-image#before-starting)).
The OpenStack CLI is installed with `pip3 install python-openstackclient`
([Preparing the OpenStack API environment](https://docs.ovhcloud.com/en/guides/public-cloud/cross-functional/compute-prepare-openstack-api-environment#installing-the-openstack-client)).
mvm's existing login does not include such a user's password.

## How a CachyOS disk becomes an image and a machine

The route OVHcloud documents runs in this order:
download the CachyOS file,
select an OpenStack user's RC file,
create a Glance image from the file,
wait for the image to become active,
create a machine from that image,
and delete the image when done.
An untried shortcut is Glance's `web-download` import,
which keeps the file remote.

### The CachyOS file that fits

The CachyOS Server Edition release `2026.11.30` publishes a `qcow2` file for each x86-64 level
([release](https://github.com/CachyOS/Server-Edition/releases/tag/2026.11.30),
[repository](https://github.com/CachyOS/Server-Edition/tree/b7f69791a911389c4e39707fea7cf981e6fab0d8)).
The baseline asset `cachyos-server-x86-64.qcow2` is 541,926,912 bytes.
`qemu-img info` on the downloaded file reports `qcow2`,
virtual size 1.99 GiB (2,139,320,832 bytes),
and disk size 391 MiB.

The release README maps formats to targets:
the `.qcow2` images target "Proxmox VE,
KVM/libvirt,
OpenStack,
Vultr,
DigitalOcean",
and the `.raw.zst` images target "Hetzner,
AWS,
GCP",
raw disk imaging and ISO builders
([README](https://github.com/CachyOS/Server-Edition/blob/b7f69791a911389c4e39707fea7cf981e6fab0d8/README.md#L7-L22)).
A `.raw.zst` would need decompression first;
the `.qcow2` is one of the formats OVHcloud's guide calls recommended,
and its OpenStack CLI example passes `--disk-format raw`
([Uploading your own image](https://docs.ovhcloud.com/en/guides/public-cloud/compute/upload-own-image#before-starting)).
The `-rootfs.tar.zst` assets hold no kernel and are not bootable disks.

The baseline image is the safe level for OVHcloud because no OVHcloud flavor states a processor level;
the level question is under "Which machine types show the processor level CachyOS needs".

The image's boot layout and guest configuration fit OVHcloud's requirements:

- Hybrid BIOS and UEFI via GRUB,
   with a 1 MiB BIOS boot partition,
   a 512 MiB FAT32 EFI system partition,
   and an ext4 root partition
   ([profile config](https://github.com/CachyOS/Server-Edition/blob/b7f69791a911389c4e39707fea7cf981e6fab0d8/mkosi.profiles/cloud/mkosi.conf#L1-L19),
   [BIOS partition](https://github.com/CachyOS/Server-Edition/blob/b7f69791a911389c4e39707fea7cf981e6fab0d8/mkosi.repart/00-bios.conf#L1-L5),
   [ESP](https://github.com/CachyOS/Server-Edition/blob/b7f69791a911389c4e39707fea7cf981e6fab0d8/mkosi.repart/01-esp.conf#L1-L8),
   [root partition](https://github.com/CachyOS/Server-Edition/blob/b7f69791a911389c4e39707fea7cf981e6fab0d8/mkosi.repart/10-root.conf#L1-L10)).
- Virtio block,
   network,
   SCSI and console modules plus NVMe in the initramfs,
   with systemd-based initramfs and no hardcoded root UUID
   ([initramfs config](https://github.com/CachyOS/Server-Edition/blob/b7f69791a911389c4e39707fea7cf981e6fab0d8/mkosi.skeleton/etc/mkinitcpio.conf.d/10-cachyos-server.conf#L1-L9)).
- cloud-init with the `OpenStack` datasource in `datasource_list`,
   a default user `cachyos` with passwordless sudo,
   disabled root login and password authentication,
   and root partition and filesystem growth on first boot
   ([cloud-init config](https://github.com/CachyOS/Server-Edition/blob/b7f69791a911389c4e39707fea7cf981e6fab0d8/mkosi.extra/etc/cloud/cloud.cfg.d/99-cachyos.cfg#L1-L38)).
- cloud-init and the QEMU guest agent enabled in the image's systemd preset
   ([preset](https://github.com/CachyOS/Server-Edition/blob/b7f69791a911389c4e39707fea7cf981e6fab0d8/mkosi.extra/usr/lib/systemd/system-preset/80-cachyos-server.preset#L1-L15)).

OVHcloud's upload guide recommends cloud-init and the QEMU guest agent,
and asks for `--property image_original_user=<username>` so cloud-init works
([Uploading your own image](https://docs.ovhcloud.com/en/guides/public-cloud/compute/upload-own-image#uploading-your-image)).
So an upload should pass `image_original_user=cachyos`.
mvm reads the image's `user` field and connects as that account,
and refuses an image whose `user` is empty
([`provisioning.ts`](../src/backend/ovh/provisioning.ts#L305-L313)).

### Upload through an OpenStack user with the CLI

OVHcloud's guide says to download the OpenStack RC file from the Public Cloud project,
source it,
and enter the OpenStack user's password
([Uploading your own image](https://docs.ovhcloud.com/en/guides/public-cloud/compute/upload-own-image#uploading-your-image)).
The guide then creates a private image from the local file with
`openstack image create --disk-format raw --container-format bare --file ... --private`
and passed properties for the distribution,
disk bus,
SCSI model,
QEMU guest agent and original user.

For the baseline CachyOS disk,
with the RC file sourced and the file downloaded and checksum-checked from the release's `SHA256SUMS`:

```sh
# Run in a shell where the OpenStack RC file is sourced; no file path.
openstack image create --disk-format qcow2 --container-format bare --file cachyos-server-x86-64.qcow2 --private --property distribution=cachyos --property hw_scsi_model=virtio-scsi --property hw_qemu_guest_agent=yes --property image_original_user=cachyos cachyos-plain
```

`--disk-format qcow2` is the file's actual format;
`--container-format bare` fits a single disk.
The guide's property set is an example,
and it suggests setting the properties that let live snapshot and cloud-init work
([Uploading your own image](https://docs.ovhcloud.com/en/guides/public-cloud/compute/upload-own-image#uploading-your-image)).
`openstack image create --file` streams the file from the workstation to Glance,
and the resulting image is a private image in the Private Image Catalog that the price page lists.

The command streams 541,926,912 bytes.
How long that takes depends on the upload bandwidth from the workstation,
which was not measured here.

### Upload or import through the Glance REST API

If mvm talks to Glance directly instead of spawning the CLI,
the calls are the OpenStack Image API v2 calls:

1. Create the image with `POST /v2/images`.
   The body names the image and the format,
   and sets `visibility` to `private` and `disk_format` to `qcow2`.
   The reply carries the new image's `id` and status `queued`.
2. Upload the file with `PUT /v2/images/{image_id}/file`.
   The body is the raw bytes of the qcow2.
   The image moves through `saving` to `active`.
3. Poll `GET /v2/images/{image_id}` until `status` is `active`,
   or the import fails with a status such as `killed`.
4. Optionally set properties on `PATCH /v2/images/{image_id}`
   and tags on `PUT /v2/images/{image_id}/tags/{tag}`.

The image creation call accepts additional key-value properties,
with string values,
and reserves names starting with `os_` and `_`
([OpenStack Image API v2, create image](https://docs.openstack.org/api-ref/image/v2/index.html#create-image)).
Tags are separate strings on an image
([OpenStack Image API v2, add image tag](https://docs.openstack.org/api-ref/image/v2/index.html#add-image-tag)).
Neither route has a deletion time.

OVHcloud's guide does not describe a REST example;
it uses the OpenStack CLI,
which issues these calls.
The endpoint URLs come from the OpenStack RC file's service catalogue.

### Import by address with `web-download`

Glance's Image API v2 has an interoperable image import call,
`POST /v2/images/{image_id}/import`,
and one of its methods is `web-download`.
OpenStack's documentation says:

> In the `web-download` workflow,
> the data is made available to the Image service by being posted to an accessible location with a URL that you know.

and:

> The image status must be `queued`.

and:

> The acceptable set of URLs for the `web-download` import method may be restricted in a particular cloud.
> Consult the cloud's local documentation for details.

and:

> If the image import process is not enabled in your cloud,
> this request will result in a 404 response code with an appropriate message.

([OpenStack Image API v2, import an image](https://docs.openstack.org/api-ref/image/v2/index.html#import-an-image),
[the web-download method](https://docs.openstack.org/api-ref/image/v2/index.html#the-web-download-import-method)).

A cloud advertises its import methods at `GET /v2/info/import`
([import methods and values discovery](https://docs.openstack.org/api-ref/image/v2/index.html#import-methods-and-values-discovery)).
So the cheap check is,

```sh
# Run in a shell where the OpenStack RC file is sourced; no file path.
openstack image import info
```

or the equivalent `GET /v2/info/import`.
If `web-download` is listed,
the CachyOS release's GitHub "latest download" URL for `cachyos-server-x86-64.qcow2`
is a public HTTPS URL that redirects to its release asset.

OVHcloud's Public Cloud guide says images are imported with the OpenStack CLI or Horizon
and draws no `web-download` path
([Uploading your own image](https://docs.ovhcloud.com/en/guides/public-cloud/compute/upload-own-image#uploading-your-image)).
OVHcloud's guide for its hosted private cloud SNC Cloud Platform says `web_download` is not functional there
and that direct upload from the local machine is the supported method
([Managing Glance images](https://docs.ovhcloud.com/en/guides/hosted-private-cloud/cloud-platform/snc-cloud-platform-glance-image-management#available-import-methods)).
That guide is for SNC Cloud Platform,
not Public Cloud,
so it shows that OVHcloud disables the method on one product,
and does not settle what Public Cloud advertises.
No Public Cloud OpenStack user was tried here,
so whether Public Cloud lists `web-download`,
whether its network reaches GitHub's redirect target,
and whether it accepts the result are all open.

If `web-download` works,
the flow is one create call with status `queued`,
one import call with a JSON body naming `method: "web-download"` and the URL,
and polling until `active`.
There is no upload from the workstation and no downloaded file to checksum locally.
If it does not,
the file must be uploaded as in the previous sections.

### Create a machine from the image

OVHcloud's OpenStack guide creates an instance with `openstack server create`,
passing a flavor,
an image,
a key pair and a network
([Starting with the OpenStack API](https://docs.ovhcloud.com/en/guides/public-cloud/compute/starting-with-nova#creating-an-instance)).
With the created image's name or identifier:

```sh
# Run in a shell where the OpenStack RC file is sourced; no file path.
openstack server create --flavor b3-8 --image cachyos-plain --key-name <ssh-key-name> --network Ext-Net --wait cachyos-test
```

The image must be in the same region as the flavor,
and the image must report `status` `active`.
Glance image status goes from `queued` to `saving` to `active`
([OpenStack Image API v2](https://docs.openstack.org/api-ref/image/v2/index.html)).

Through mvm's existing OVHcloud backend,
no OpenStack CLI or credential is needed after the image exists.
mvm lists the region's images,
resolves `--image`,
and posts an instance with `imageId`,
`flavorId`,
`region`,
`sshKeyId` and `name`
([`createInstance`](../src/backend/ovh/api-resources.ts#L344-L372),
[`ovhCreate`](../src/backend/ovh/lifecycle.ts#L110-L194)).
It waits for the image's status to be `active`,
where it reads the image user and connects as that account
([`USABLE_IMAGE_STATUS`](../src/backend/ovh/instance-waits.ts#L52-L63),
[`provisioning.ts`](../src/backend/ovh/provisioning.ts#L305-L313)).
It would see an uploaded private image through `GET /cloud/project/{serviceName}/image` in that region,
provided the image is in the region the create asks for.

mvm's image shorthand match compares normalized names:
lower case with runs of whitespace turned into hyphens,
and any active image whose normalized name starts with the shorthand is a candidate
([`images.ts`](../src/backend/ovh/images.ts#L278-L366)).
An image named `cachyos-plain` would match the shorthand `cachyos-plain` as a whole-name match,
and would also match the shorthand `cachyos`.
An image named `mvm-cachyos-plain-...`,
the Google Cloud naming,
would not match the shorthand `cachyos-plain`,
because its name starts with `mvm-`;
the shorthand `mvm-cachyos-plain` or the whole name would match it.
The match also drops images that declare a larger `minDisk` or `minRam` than the flavor has,
or that restrict themselves to other flavor families by `flavorType`.
The OVHcloud backend has no CachyOS refusal or CachyOS naming of its own,
unlike the Google Cloud backend's refusal of `--image cachyos`
([`create.ts`](../src/backend/gcloud/create.ts#L150-L154)).

The machine's root filesystem grows to the flavor's disk on first boot through cloud-init's `growpart` and `resize_rootfs`.
A flavor's disk needs room for the image's virtual disk of 1.99 GiB,
and mvm also drops an image whose own `minDisk` exceeds the flavor's disk.

Another route uses only the OVHcloud login mvm has:
boot a helper instance,
write the CachyOS disk onto it,
snapshot it with `POST /cloud/project/{serviceName}/instance/{instanceId}/snapshot`,
and boot a machine from the snapshot identifier.
Nothing here tried that route.
The snapshot schema does list `user`,
`tags`,
`size`,
`creationDate` and `canBeDeleted`,
but `--image` resolution reads `/image` while snapshots come from `/snapshot`,
so that route also needs a resolver over the snapshot list.

### Delete the image

Glance deletes an image with `DELETE /v2/images/{image_id}`
([OpenStack Image API v2, delete image](https://docs.openstack.org/api-ref/image/v2/index.html#delete-image)).
The OpenStack CLI equivalent is `openstack image delete cachyos-plain`.

OVHcloud's OVHcloud API has `DELETE /cloud/project/{serviceName}/snapshot/{snapshotId}` for snapshots,
but no delete route for a Glance image.
mvm's OVHcloud backend has no `removeImage`,
and its backend contract has image removal only where a backend implements it,
which Google Cloud and Beam do and OVHcloud does not
([`types.ts`](../src/backend/types.ts#L435-L445),
[`gcloud/index.ts`](../src/backend/gcloud/index.ts#L95-L105),
[`beam/index.ts`](../src/backend/beam/index.ts#L92-L100)).
Deleting an uploaded image therefore takes an OpenStack user,
or a console/Horizon session with that user,
until mvm holds one.

## What storing the image costs

OVHcloud's Public Cloud price page for Canada,
read on 2026-12-23,
lists the **Private Image Catalog** at CA$0.000022 per GB per hour and CA$0.0158 per GB per month,
excluding VAT.
It carries the note "Storage replicated x3".
It says images are "charged according to the space used,
with a granularity of 1 GB"
([Public Cloud prices, Private Image Catalog](https://www.ovhcloud.com/en-ca/public-cloud/prices/#private-image-catalog)).
The same page lists **Instance Backup** at CA$0.0158 per GB per month
([Public Cloud prices, Instance Backup](https://www.ovhcloud.com/en-ca/public-cloud/prices/#instance-backup)),
and says the Public Image Catalog is free.
Neither entry states a multiplier for the triple replication,
so the listed figure is what the page says per GB.

OVHcloud's billing guide says both snapshots and images of instances,
excluding OVHcloud's own image catalogue,
are billed at a flat rate per GB per month regardless of the original instance and image type,
and that a usage counter runs from creation until removal
([Public Cloud billing](https://docs.ovhcloud.com/en/guides/public-cloud/cross-functional/analyze-billing#instance-snapshots-and-images)).

The baseline `cachyos-server-x86-64.qcow2` is 541,926,912 bytes on disk,
or 0.505 GiB,
and its virtual disk is 1.992 GiB.
Neither the price page nor the guide says which of those sizes is billed.
On the stored file size rounded up to one GB,
one image costs CA$0.0158 a month (about CA$0.000022 an hour).
On the virtual size rounded up to two GiB,
one image costs CA$0.0316 a month (about CA$0.000044 an hour);
if the page's GB means decimal gigabytes,
1.992 GiB is 2.139 GB and rounds up to three GB,
which costs CA$0.0474 a month.
The hourly and monthly figures agree at 720 hours a month;
using 730 hours,
the monthly figure is about CA$0.01606 per GB.
The guide adds that keeping the image small makes it cheaper per month and makes instances spawn faster
([Uploading your own image](https://docs.ovhcloud.com/en/guides/public-cloud/compute/upload-own-image#before-starting)).

For the baked dev-tools image,
the stored size will be larger by whatever the dev-tools packaging adds;
that size was not measured here.

## How long OVHcloud keeps the image

OVHcloud keeps an uploaded image until someone deletes it.
OVHcloud's billing guide says a usage counter runs from creation until removal,
and its snapshot guide warns that a snapshot must be deleted separately if one no longer wishes to be billed for it,
and that deleting an instance does not delete the options attached to it
([Taking a snapshot of an instance](https://docs.ovhcloud.com/en/guides/public-cloud/compute/save-an-instance#:~:text=The%20instance%20snapshot%20option%20must%20be%20deleted%20separately)).
The schema has `creationDate` on images and snapshots,
and no expiry field,
and no image update route.

OVHcloud's console can take automatic snapshots of an instance on a schedule,
using a workflow and cron trigger,
and a schedule can rotate the last 7 or 14 daily snapshots
([Taking a snapshot of an instance](https://docs.ovhcloud.com/en/guides/public-cloud/compute/save-an-instance#:~:text=Rotation%207)).
That schedules snapshots of an instance;
it does not delete a stored image after a lifetime.

The 24-hour lifetime in mvm is therefore mvm's rule,
not OVHcloud's.
In the provider-neutral stored-image module,
the lifetime is one day,
and an image is expired once its recorded creation time is that old or older
([`stored-image-lifetime.ts`](../src/backend/stored-cloud-images/stored-image-lifetime.ts#L26-L32),
[`isStoredCloudImageExpired`](../src/backend/stored-cloud-images/stored-image-lifetime.ts#L115-L141)).
The Google Cloud backend writes `mvm-image-made-at=<milliseconds since the epoch>`,
`mvm-image-digest=<first 12 characters of the digest>`,
and,
for a CachyOS image,
`mvm=cachyos-plain`
([`cachyos-image-labels.ts`](../src/backend/gcloud/cachyos-image-labels.ts#L18-L96)).
Nothing in mvm deletes stored images by a timer;
the clean-up runs when some operation lists images and finds an expired one,
or a failed or interrupted bake removes what it made
([`stored-image-bake-cleanup.ts`](../src/backend/stored-cloud-images/stored-image-bake-cleanup.ts#L1-L49),
[`stored-image-bake-lock.ts`](../src/backend/stored-cloud-images/stored-image-bake-lock.ts#L1-L11)).

## Can an image carry a delete time or a label the 24-hour clean-up finds

Through the OVHcloud API schema read here,
no.
`cloud.image.Image` has `creationDate`,
`name` and `tags`,
but the schema exposes no image create or update route,
so a caller cannot set `tags` or any other field on an OVHcloud image through that API.
The `tags` field is listed as read-only on both `cloud.image.Image` and `cloud.image.Snapshot`,
and both list `creationDate`;
neither schema has an expiry field.

Through Glance,
an image has free-form key-value properties set at create or update time,
and string tags added with `PUT /v2/images/{image_id}/tags/{tag}`
([OpenStack Image API v2, images](https://docs.openstack.org/api-ref/image/v2/index.html#images)).
OVHcloud's OpenStack CLI example itself passes `--property` values,
so properties work through the documented route.
mvm's existing label names could be stored as Glance properties:
`mvm`,
`mvm-image-made-at` and `mvm-image-digest`.
Whether OVHcloud's OVHcloud API `GET /cloud/project/{serviceName}/image`
shows those Glance properties in its `tags` field is not stated in the schema or guide,
and was not tried.

Neither Glance nor OVHcloud has a delete-time field.
A 24-hour clean-up would have to be mvm's own operation:
list the project's private images,
read the property that records when mvm made the image,
delete the ones older than 24 hours,
and delete their Glance image through an OpenStack user's credential.
That clean-up does not exist in mvm's OVHcloud backend today.
Until it does,
an image left behind stays billed and no OVHcloud field deletes it.

mvm's `destroy --all --no-enforce-one-round` sweeps the OVHcloud snapshot list for names starting with `mvm-`
and deletes them
([`destroy-and-list.ts`](../src/backend/ovh/destroy-and-list.ts#L318-L356)).
That sweep is a name-prefix sweep over snapshots,
not an age check and not over Glance images.
An uploaded CachyOS image named `mvm-cachyos-plain-...` would not appear in that snapshot list,
because it is a Glance image rather than an instance snapshot.
It would also not be swept by `destroy --all --no-enforce-one-round` unless the OVHcloud backend is changed to list and delete images too.

## Which machine types show the processor level CachyOS needs

The CachyOS README names the x86-64 levels:

- `x86_64`:
  the baseline,
  safest for shared-vCPU cloud;
- `x86_64_v3`:
  needs AVX2 and BMI2,
  recommended for modern cloud,
  KVM and Proxmox;
- `x86_64_v4`:
  needs AVX-512,
  for dedicated hosts;
- `znver4`:
  for Zen 4 and Zen 5.

([CachyOS Server Edition README](https://github.com/CachyOS/Server-Edition/blob/b7f69791a911389c4e39707fea7cf981e6fab0d8/README.md#L1-L30)).

No OVHcloud flavor schema field states a processor model or an x86-64 level.
The schema's `cloud.flavor.Flavor` has `vcpus`,
`ram`,
`disk`,
`osType`,
`capabilities` and a `name`,
with no CPU model or instruction-set field
(`https://eu.api.ovh.com/v1/cloud.json`,
read 2026-12-23).
OVHcloud's price page states clock speeds only:
for general-purpose instances,
b3 vCores are clocked at 2 GHz and higher,
c3 at 2.3 GHz and higher,
and r3 at 2 GHz and higher
([Public Cloud prices](https://www.ovhcloud.com/en-ca/public-cloud/prices/)).
That page does not name a CPU generation.

Two other sources name generations,
and neither is the API schema:

- An OVHcloud roadmap answer from 2023-11-16 names AMD EPYC Milan for the first generation of B3,
   C3 and R3,
   and EPYC Genoa for the generation after it
   ([roadmap issue 352](https://github.com/ovh/public-cloud-roadmap/issues/352)).
   AMD's EPYC 7003 white paper names Milan's cores Zen 3 and lists AVX2 among its instruction-set features
   ([AMD EPYC 7003 processor microarchitecture overview](https://www.amd.com/content/dam/amd/en/documents/epyc-technical-docs/white-papers/overview-amd-epyc7003-series-processors-microarchitecture.pdf)),
   so a v3 file should run on Milan,
   but that post is a roadmap comment,
   not a per-flavor API field,
   and does not cover every current range or region.
- OVHcloud's price page gives clock speeds,
   which do not determine AVX2 or AVX-512 support.

So the baseline `cachyos-server-x86-64.qcow2` is the only file that fits without a probe.
A `v3` file likely runs on b3,
c3 and r3 machines if the roadmap comment still describes their hardware,
but that is not documented per flavor.
A `v4` file needs AVX-512 and should not be assumed on any shared-vCPU flavor.
The level of a specific flavor in a specific region is what only a real machine can show:
boot the baseline image,
read `lscpu` and `/proc/cpuinfo` flags or run the CachyOS level probe inside the guest,
and then decide whether the v3 or v4 file is safe.

mvm already detects the level on a running machine with the glibc loader's `--help` output in
[`cachyos-image.ts`](../../../cachyos-image/core/src/cachyos-image.ts),
and its Google Cloud CachyOS bake bakes the baseline `x86-64` level on every machine type because an N1 machine can predate Haswell
([`cachyos-image-bake.ts`](../src/backend/gcloud/cachyos-image-bake.ts#L1-L80)).

## What is left if mvm is killed on the way

A kill at a different moment leaves a different leftover.

### Killed while a CachyOS image is being uploaded or baked

mvm has no OVHcloud image uploader or CachyOS bake today,
so there is no such path to kill.
When one is built,
an upload interrupted halfway can leave a Glance image in `queued` or `saving` state that keeps being billed.
OVHcloud bills an image from creation until removal,
and the guide gives no automatic cleanup for a failed upload.

If mvm builds the image from a rented helper machine instead of uploading a local file,
the helper machine is billed hourly while it exists,
and its snapshot is billed monthly until deleted.
mvm's Google Cloud bake uses a lock for one bake at a time and removes what a failed or interrupted bake made;
the OVHcloud backend has no equivalent.

### Killed during a plain create or a run

If mvm is killed with `SIGINT` or `SIGTERM` during `mvm run`,
the shared `ephemeralRun` installs signal handlers and runs its teardown,
which for OVHcloud deletes the instance
([`ephemeral-run.ts`](../src/backend/ephemeral-run.ts#L350-L381),
[`ovh/exec.ts`](../src/backend/ovh/exec.ts#L220-L246)).
If the teardown itself fails,
mvm says the machine may still stand.

If mvm is killed with `SIGKILL`,
or during a plain `create` rather than `run`,
no signal handler runs.
`ovhCreate` creates the instance and then waits for it to run,
and `ephemeralRun`'s signal handling is used by `run`,
not by `create`.
A killed `create` leaves the instance behind,
and nothing catches the kill to delete it.
The next `mvm list` shows it,
and `mvm destroy --all --no-enforce-one-round` deletes instances whose names start with `mvm-`
([`destroy-and-list.ts`](../src/backend/ovh/destroy-and-list.ts#L291-L356)).

### Killed during clone

`ovhClone` snapshots the source instance,
registers the snapshot for deletion when the scope exits,
waits for the snapshot to become ready,
creates the clone from the snapshot id,
and deletes the snapshot on the way out
([`lifecycle-clone.ts`](../src/backend/ovh/lifecycle-clone.ts#L181-L226)).
If mvm is killed before that scope exit runs,
the snapshot stays behind.
OVHcloud bills a snapshot by its size every month until deleted
([`discarding.ts`](../src/backend/ovh/discarding.ts#L112-L144)).
Its name starts with `mvm-`,
so a later `mvm destroy --all --no-enforce-one-round` deletes it with the snapshot name sweep.
If the clone itself was created,
the clone instance is also left behind,
with the same `mvm-` name prefix and the same sweep.

## What of this mvm already has

### Already there

- OVHcloud API authentication with the existing environment keys,
   including request signing and clock offset
   ([`api.ts`](../src/backend/ovh/api.ts#L512-L607),
   [`api-signature.ts`](../src/backend/ovh/api-signature.ts#L101-L139)).
- Listing images and reading one,
   with the image fields `name`,
   `user`,
   `status`,
   `size` and `creationDate`
   ([`api-resources.ts`](../src/backend/ovh/api-resources.ts#L432-L505),
   [`types.ts`](../src/backend/ovh/types.ts#L244-L303)).
- Creating an instance from any image id and waiting for the image status `active`
   ([`createInstance`](../src/backend/ovh/api-resources.ts#L344-L372),
   [`instance-waits.ts`](../src/backend/ovh/instance-waits.ts#L37-L63)).
- Snapshot creation,
   snapshot list,
   snapshot delete,
   and clone from a snapshot
   ([`api-resources.ts`](../src/backend/ovh/api-resources.ts#L669-L722),
   [`lifecycle-clone.ts`](../src/backend/ovh/lifecycle-clone.ts#L181-L226)).
- Launching from an image whose `user` field names the login account,
   and refusing an empty `user`
   ([`provisioning.ts`](../src/backend/ovh/provisioning.ts#L305-L313)).
- `destroy --all --no-enforce-one-round` sweeping `mvm-` instances and `mvm-` snapshots,
   and reporting snapshots it could not delete with the monthly charge note
   ([`destroy-and-list.ts`](../src/backend/ovh/destroy-and-list.ts#L291-L356),
   [`discarding.ts`](../src/backend/ovh/discarding.ts#L112-L144)).
- The CachyOS Server Edition URLs,
   per-level file names,
   `SHA256SUMS` check,
   and default user `cachyos`
   ([`cachyos-server-edition.ts`](../src/cachyos-server-edition.ts#L47-L56),
   [`cachyos-server-edition.ts`](../src/cachyos-server-edition.ts#L109-L124)).
- The CachyOS guest level probe and the Google Cloud CachyOS bake,
   including stored-image labels for `cachyos-plain`
   ([`cachyos-image.ts`](../../../cachyos-image/core/src/cachyos-image.ts),
   [`cachyos-image-bake.ts`](../src/backend/gcloud/cachyos-image-bake.ts#L1-L120),
   [`cachyos-image-labels.ts`](../src/backend/gcloud/cachyos-image-labels.ts#L1-L80)).
- The 24-hour stored-image lifetime rule and expiry selection,
   shared across cloud backends
   ([`stored-image-lifetime.ts`](../src/backend/stored-cloud-images/stored-image-lifetime.ts#L26-L32),
   [`storedImagesAt`](../src/backend/stored-cloud-images/stored-image-lifetime.ts#L189-L239)).

### Not there on OVHcloud

- An OpenStack user credential and token request,
   or a Glance client,
   or an OpenStack CLI invocation.
- An image uploader or Glance import.
- An image deleter,
   and an image-removal operation in the OVHcloud backend.
- A stored-image catalogue with `made-at` and digest properties.
- An age-based clean-up or a create-time replacement of an old stored image.
- Any CachyOS support on the OVHcloud backend:
   no mention of CachyOS,
   no refusal of `--image cachyos`,
   no CachyOS bake,
   and no CachyOS image name in the OVHcloud backend.
- A `--delete-after` for OVHcloud:
   the flag is refused on every backend except Google Cloud
   ([`delete-after.ts`](../src/backend/delete-after.ts#L35-L48)).

The issue for CachyOS guests lists the rented backends that take an image of our own:
Google Cloud,
Beam,
Hetzner and OVHcloud,
with a stored image expiring after 24 hours
([issue 7257](https://github.com/Aquaticats/Monochromatic/issues/7257)).
Google Cloud has the bake;
OVHcloud has none of it yet.

### What a first implementation on OVHcloud would need

To make OVHcloud take a CachyOS image of our own,
the work is:

1. Choose the upload path:
   an OpenStack user and Glance upload or import,
   or a rented helper instance whose disk is prepared and snapshotted through the existing OVHcloud API.
   The OpenStack user path matches OVHcloud's guide;
   the snapshot path uses only the login mvm has but needs a helper instance and a way to write the CachyOS disk onto its root disk and boot it,
   which was not tried here.
2. Read the Glance endpoint and token from the OpenStack user's credential,
   or add that credential to mvm's configuration,
   since the OVHcloud API keys cannot make a Glance call.
3. Download the baseline `.qcow2` and verify it with the release `SHA256SUMS`,
   using the code that already exists for CachyOS Server Edition;
   or use `web-download` if a real Public Cloud project advertises it.
4. Create the Glance image with `image_original_user=cachyos` and mvm's `made-at` and digest properties.
5. Decide the x86-64 level.
   The baseline file works without knowing the flavor's CPU;
   a v3 or v4 image needs a probe inside a real OVHcloud machine and a rule for which flavors get which level.
6. Add an OVHcloud stored-image reader,
   a 24-hour expiry check and an image deleter that calls Glance,
   or use a different lifetime record if Glance properties do not show through the OVHcloud API.
7. Keep `destroy --all --no-enforce-one-round` aware of stored images in the project,
   either sweeping by image name prefix or leaving them for the age clean-up,
   and never deleting an image another machine is still booting from.

## What only a real machine can show

Everything here needs an OpenStack user in a Public Cloud project and,
for the boot checks,
a rented instance.
None was done in this investigation.

1. Whether the project's Glance advertises `web-download` in `GET /v2/info/import`,
   and whether OVHcloud's network lets Glance reach the GitHub release asset URL and redirect.
2. Whether an uploaded image with `image_original_user=cachyos` appears in
   `GET /cloud/project/{serviceName}/image` in the target region with `user` `cachyos`,
   `status` `active`,
   and the `size`,
   `minDisk` and `creationDate` expected.
3. Whether the uploaded image's Glance properties appear in the OVHcloud API's `tags` field or anywhere mvm can read.
4. What OVHcloud bills for a private image of this size:
   the stored qcow2 size or the virtual disk size,
   and whether the first monthly bill matches one of the figures above.
5. Whether the baseline image boots under OVHcloud's firmware and network,
   whether cloud-init finds the OpenStack datasource,
   injects the SSH key from OVHcloud metadata,
   and creates the `cachyos` user.
6. Whether the initramfs mounts the root disk on the flavor's virtio disk,
   and whether `growpart` and `resize_rootfs` grow it to the flavor's disk.
7. Whether a b3,
   c3 or r3 machine in the chosen region supports the `x86_64_v3` file,
   and whether any flavor supports `x86_64_v4`.
8. Whether Glance refuses to delete a private image while an instance booted from it is running,
   the refusal OVHcloud's snapshot guide states for an instance snapshot,
   and whether API deletion removes the billed resource promptly.
9. What a killed OpenStack upload leaves behind in the project,
   and whether a `queued` image can be deleted without waiting.
10. Which size and unit OVHcloud bills for a private image,
    since the schema describes `size` in GiB while the price page says GB,
    so whether the qcow2's stored size or virtual size rounds to one,
    two or three GB.

## Sources

- [Uploading your own image](https://docs.ovhcloud.com/en/guides/public-cloud/compute/upload-own-image),
  OVHcloud Public Cloud guide,
  last updated 2026-11-05,
  read 2026-12-23.
- [Managing OpenStack users](https://docs.ovhcloud.com/en/guides/public-cloud/cross-functional/create-and-delete-a-user),
  OVHcloud public guide,
  read 2026-12-23.
- [Preparing an environment for using the OpenStack API](https://docs.ovhcloud.com/en/guides/public-cloud/cross-functional/compute-prepare-openstack-api-environment),
  OVHcloud guide,
  read 2026-12-23.
- [Information regarding Public Cloud billing options](https://docs.ovhcloud.com/en/guides/public-cloud/cross-functional/analyze-billing),
  OVHcloud guide,
  read 2026-12-23.
- [Starting with the OpenStack API](https://docs.ovhcloud.com/en/guides/public-cloud/compute/starting-with-nova),
  OVHcloud guide,
  read 2026-12-23.
- [Taking a snapshot of an instance](https://docs.ovhcloud.com/en/guides/public-cloud/compute/save-an-instance),
  OVHcloud guide,
  read 2026-12-23.
- [Public Cloud prices for Canada](https://www.ovhcloud.com/en-ca/public-cloud/prices/),
  OVHcloud price page,
  read 2026-12-23.
- [Managing Glance images](https://docs.ovhcloud.com/en/guides/hosted-private-cloud/cloud-platform/snc-cloud-platform-glance-image-management),
  OVHcloud SNC Cloud Platform guide,
  read 2026-12-23.
- [OVHcloud API schema for cloud](https://eu.api.ovh.com/v1/cloud.json),
  read 2026-12-23.
- [OpenStack Image API v2](https://docs.openstack.org/api-ref/image/v2/index.html),
  OpenStack documentation,
  read 2026-12-23.
- [CachyOS Server Edition release 2026.11.30](https://github.com/CachyOS/Server-Edition/releases/tag/2026.11.30) and [repository at b7f69791a911389c4e39707fea7cf981e6fab0d8](https://github.com/CachyOS/Server-Edition/tree/b7f69791a911389c4e39707fea7cf981e6fab0d8),
  read 2026-12-23.
- [AMD EPYC 7003 processor microarchitecture overview](https://www.amd.com/content/dam/amd/en/documents/epyc-technical-docs/white-papers/overview-amd-epyc7003-series-processors-microarchitecture.pdf),
  AMD white paper,
  read 2026-12-23.
- [Roadmap issue 352](https://github.com/ovh/public-cloud-roadmap/issues/352),
  OVHcloud Public Cloud roadmap,
  read 2026-12-23.
- [Issue 7257](https://github.com/Aquaticats/Monochromatic/issues/7257),
  CachyOS guests,
  read 2026-12-23.
