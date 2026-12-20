# OVHcloud's Public Cloud API answers 404 for a storage-only region, names a GPU driver image the newest Ubuntu, and counts a size's memory in thousands

> Moved 2026-12-20 by the advisor package move into `package/advisor`
> (`doc/planning/claude-code-mcp-advisor.md`);
> paths in this record are updated to their current location,
> and historical package names below keep their original text:
> `@monochromatic-dev/agent-harness-shared-advisor` is now `@monochromatic-dev/advisor-core`;
> `@monochromatic-dev/pi-plugin-advisor` is now `@monochromatic-dev/advisor-pi-plugin`;
> `@monochromatic-dev/dsh-plugin-advisor` is now `@monochromatic-dev/advisor-dsh-plugin`.

Status:
unapproved and non-final,
written by a Pi round on 2026-11-30,
and the owner declares completion.
What is done:
the round's and the session's captures of OVHcloud's answers read and restated,
the provider's published pages read and each citation checked in a browser,
this repository's reading of those answers read at `path:line`,
and a harness,
`controls.mjs`,
run against built code over hand-made records.
What is open:
no call reached OVHcloud for this record,
so nothing here observes a fresh provider answer,
and the questions "What is not answered" lists have no answer.
Who wrote what:
every paragraph says whether it rests on a capture,
on a document,
or on the harness,
and "What this record rests on" collects them.

## What you see

### A create's first read is answered 404 for a region the project itself lists

The billed live test of 2026-11-28T04:18:56-05:00 ended after 8.7 s
and made no machine.
Its own line,
from the capture the round kept beside its run
(`~/temp/agent/ovhcloud-billed-live-test-of-the-mvm-backend-2026-11-28/keep/test-ovh.log`,
restated under "Verification"):

```text
OvhApiError: OVHcloud GET /v1/cloud/project/<project>/flavor?region=BHS answered 404: not found: failed to get region for project: not found: region BHS not found
```

`BHS` is not a name this backend invented:
it is a region the project's own listing carries,
and the region's record,
read in the same round,
holds the services `storage`,
`key-manager`,
`storage-s3-high-perf` and `storage-s3-standard`.
What it does not hold is an `instance` service.
`BHS5`,
the instance region beside it,
answered a flavor list of 182 sizes.

The same 404 answered for every region of that project that offers no instance service,
which the round's read of all 18 of its regions settled,
and no region that offers one answered it
(the count is under "Verification").

### A create OVHcloud accepts can stand without reaching `ACTIVE`

The second billed run,
2026-11-28T04:38:34-05:00,
made a machine OVHcloud accepted with `monthlyBilling` false.
It did not reach `ACTIVE` within the 300 s the backend waits,
the backend deleted it at 04:43:45,
the project listed it as `DELETING` until 04:48:42,
and listed no instance at 04:49:59
(`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md:194-199`).
The status it stood in while it waited was not logged,
so whether the minute it existed was billed is not known:
the [billing guide][billing-meter] says the meter starts at `ACTIVE`,
and the time in `BUILD` is not billed.

### The image the backend booted was a GPU driver image

The same run booted `Ubuntu 26.04 - NVIDIA - v595` on the smallest size in stock,
`d2-2`,
because the backend took the newest active image whose name starts with `ubuntu`
(`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md:200-204`).
A live catalogue of 2026-11-28 lists,
after a plain release,
a `- UEFI` variant of it and then that GPU driver image,
so `ubuntu` alone was a name for whichever of the three OVHcloud published last.

### A size's memory number is its label, not what the guest holds

`mvm` prints both numbers,
and this is the line a create wrote on 2026-11-29T01:25:43Z
(`doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/gb-r1-create-and-destroy.txt:6`):

```text
[info] [2026-11-29T01:25:43.869Z] [mvm] [ovhCreate] creating mvm-gb-r1 (flavor b3-8-flex with 2 vCPUs, 8000 MiB (7.81 GiB) of memory, which OVHcloud lists as 8 GiB, 50 GB of disk, image Ubuntu 24.04) in BHS5
```

Two billed runs on 2026-11-28 measured what stands behind the label `4` of `d2-4`:
one read the guest's own total as `3,906,272 kB`
and the other read `3,906,276 kB` beside the firmware's `Size: 4000 MB`
and the kernel's `Memory: 2901048K/4095460K available`
(`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md:500-521`).
So a size listed with 4 holds 4000 MiB,
which is 3.91 GiB,
and its guest reports about 3.73 GiB after the kernel's own reservation,
under a floor typed as `--memory 4`.
In its [guide to the OpenStack client][openstack-guide],
OVHcloud prints the same `4000` for that size.

### A quota refusal arrives as a 403 naming the quota

The create of 2026-11-28T22:33:48Z asked for `b3-8-flex` in a project holding five machines of 8000 MiB.
OVHcloud refused it,
made nothing,
and billed nothing
(`doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/gb-o5-outside-lock-quota-refusal.txt:17`):

```text
mvm: OVHcloud POST /v1/cloud/project/<project>/instance answered 403: Quota exceeded for ram: Requested 8000, but already used 40000 of 44000 ram
```

Read the two numbers in it together:
the region's memory quota is 44000,
five machines of 8000 fill 40000 of it,
and OVHcloud states this size's own charge as 8000.
A status a reader knows as "forbidden" is therefore also how a project with no room answers.

### A flexible twin states 50 GB and carries its plain size's plan code

The project's size list for its Canadian instance region,
read on 2026-11-28T16:12:28-05:00,
holds 182 sizes,
94 of them for Linux,
38 of those named `-flex`.
Every twin states 50 GB of disk where its plain size states 25 to 400 GB,
and every twin carries its plain size's hourly plan code
(`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md:568-583`).
So `b3-16-flex`,
a size a person might read as a 16 vCPU machine with the 100 GB disk of `b3-16`,
is a 50 GB machine at the price of `b3-16.consumption`,
and a machine created on a plain size with 400 GB of local disk is a different machine.

## Why it happens

OVHcloud's Public Cloud API is closed source.
There is no code path to trace and nothing to quote at a line,
so every paragraph here is two things instead:
one of the provider's own published pages,
cited with a text fragment and confirmed in a browser on 2026-11-30,
and what the project's own answers showed on 2026-11-28 and 2026-11-29,
cited to the capture that printed it.
This repository's reading of those answers keeps a repo-relative path and a line.

### The project's region list is not the API's list of regions that make machines

The schema types a region's `services` as a list of components,
each a name,
a status and an endpoint
(`package/mvm/cli/src/backend/ovh/types.ts:376-383`):

```ts
/**
 One service a region offers, from the schema's `cloud.Component`.

 A project lists regions that offer storage only beside the regions that create
 instances, under names that differ by a digit (`BHS` beside `BHS5`). The
 service named `instance` tells them apart: read from a live project on
 2026-11-28, every region that listed it answered the flavor list, and every
 region that did not answered 404. The schema types `name` as a bare string, so
 that name is taken from the live answer and not from the schema.
 */
```

A region that offers storage only is a region in the API's own sense:
it has a record,
it has a status of `UP`,
and it carries object-storage services with endpoints.
What it has no endpoint for is compute,
and the flavor list belongs to compute.
OVHcloud's [guide to its instance concepts][key-concepts-az] describes regions by the
availability zones a machine is spread across,
one zone or three,
and says nothing about a region that exists only for storage.

Nine of the project's 18 regions are such regions on 2026-11-28,
and all nine answered 404 to a flavor list
(measured under "Verification").

### The catalogue marks an image that ships software on top of a distribution

A live catalogue of 2026-11-28 carries a tag on every image that ships preinstalled software,
beside a second tag naming it,
and no tag at all on a plain distribution image
(`package/mvm/cli/src/backend/ovh/images.ts:55-63`):

```ts
/**
 The tag OVHcloud's catalogue puts on an image that ships preinstalled software
 on top of a distribution. Read from a live project's catalogue on 2026-11-28:
 every such image carried it beside a second tag naming the software
 (`nvidia_ngc` on the GPU driver images, and `docker`, `plesk`, `cpanel`, `n8n`),
 and every plain distribution image carried no tag at all. The schema types
 `tags` as bare strings, so this value is from that answer and not from the
 schema.
 */
```

OVHcloud's own guide to its instances names the same categories,
images of a Linux distribution and images with preinstalled applications,
naming cPanel,
Plesk,
Docker and [NVIDIA GPU Cloud][key-concepts-ngc] among the latter.
What the guide does not say is which of them a request for `Ubuntu` stands for,
and the three fields the schema gives an image for compatibility cannot tell them apart:
every Ubuntu image in that region stated a disk floor of 0,
a memory floor of 0 and no flavor type
(`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md:229-234`).
The tags are what does tell them apart,
and each release also has a `- UEFI` variant published a minute after it,
so a name extending another match's name is a variant of it,
not a release
(`images.ts:127-159`).

### A size's memory number counts thousands

A size's `ram` field is the label OVHcloud sells the size by,
and the label's unit is thousands of mebibytes rather than gibibytes
(`package/mvm/cli/src/backend/ovh/size-words.ts:129-140`):

```ts
/**
 Mebibytes in one unit of the number OVHcloud's catalogue lists for a size.

 Measured once, on a size listed with 4: its guest's firmware memory device read
 `Size: 4000 MB` and its kernel's boot line read `Memory: 2901048K/4095460K`, so a
 size listed with 4 holds 4000 MiB, which is 3.91 GiB, and neither 4 GiB nor 4 GB
 in thousands. OVHcloud's own guide to the OpenStack client prints `4000` in the
 RAM column of the same size
 (`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`, "What a
 size's memory number comes to inside the guest").
 */
const MEBIBYTES_PER_LISTED_UNIT = 1_000;
```

A floor is compared with that label,
number for number
(`flavors.ts:700-703`):

```ts
const fitting = kept.filter(function fitsFloors(flavor,) {
  return ((request.vcpus === undefined) || (flavor.vcpus >= request.vcpus))
    && ((request.memoryGiB === undefined) || (flavor.ram >= request.memoryGiB));
},);
```

so `--memory 8` is met by a machine whose guest sees 8000 MiB less the kernel's own reservation,
and `--memory 9` is what a caller types for a full 8 GiB inside the guest.
The owner settled which of the two readings a floor takes:
the provider's label,
with the size's true amount printed beside it
(`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md:531-543`).

### A quota refusal is a 403 whose message carries the quota

OVHcloud's own Python client maps five codes under a 403,
each of them a fault of the caller's request or key,
and raises its generic `APIError` for any other 403
(`ovh/client.py:522-543` at commit `3a1485d056` of `ovh/python-ovh`).
None of the five is a quota,
and the refusal this record captured carries no `errorCode` at all,
so its quota is only in the message.
This backend reads the message for the word `quota`
(`package/mvm/cli/src/backend/ovh/quota-refusal.ts:72-77`):

```ts
return error.message
  .toLowerCase()
  .includes(QUOTA_WORD,)
  || error.errorCode
    .toLowerCase()
    .includes(QUOTA_WORD,);
```

A refusal worded another way is reported as the failure it is and never retried in the next region
(`quota-refusal.ts:1-24`).

The quota is the provider's,
and each region holds its own:
OVHcloud's [guide to increasing a quota][quota] shows the console's quotas
"This tab shows a summary of your project's current quotas by region".
This backend reads it with `GET /cloud/project/{serviceName}/quota` before anything is made,
and its local room check charges a size its label in gibibytes
(`package/mvm/cli/src/backend/ovh/room.ts:36`,
`room.ts:160`):

```ts
const MEGABYTES_PER_GIBIBYTE = 1024;
```

```ts
memory: (flavor?.ram ?? 0) * MEGABYTES_PER_GIBIBYTE,
```

That is 8192 MB for a size the provider itself charges 8000 for,
so the local check is 192 MB stricter than the meter the refusal quotes.
The difference is 2.4 percent of the size,
and whether a region with exactly 8000 of 44000 left would accept the create is not measured here:
one refusal states the provider's charge,
and the code states the local one.

### A flexible twin is found by name, and the region decides what it holds

OVHcloud's [guide to creating an instance][flexible] states the option as "Flexible instance
(available for eligible models only):
single 50 GB disk,
allows resizing to higher or lower models".
In the API the same choice is the twin whose name is the plain size's name with `-flex` on the end,
and this backend finds it by that name alone
(`package/mvm/cli/src/backend/ovh/flavors.ts:176-200`):

```ts
const twin = flavors.find(function sameNameWithSuffix(candidate,) {
  return candidate.name === `${flavor.name}${FLEX_SUFFIX}`;
},);
```

No `d2` size has a twin,
so as built the cheapest machines of the families `d2`,
`i1`,
`t1` and `t2` are not flexible.
When a plain size and its twin both fit,
the ordering puts the smaller disk first and then the plain size
(`flavors.ts:348-370`),
so a sized ask takes the twin where the plain size's disk is larger than 50 GB,
and the plain size where both state 50 GB
(`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md:585-599`).

## What the command does now

The backend reads a region's record before it asks that region for a flavor list,
and keeps a region only when its status is `UP` and its `services` hold an `instance` service that is `UP`
(`regions.ts:56-63`):

```ts
function offersInstances(region: OvhRegion,): boolean {
  return region
    .services
    .some(function isInstanceServiceUp(service,) {
      return (service.name === REGION_INSTANCE_SERVICE)
        && (service.status === SERVICE_STATUS_UP);
    },);
}
```

`--location` and `MVM_OVH_REGIONS` still replace that list,
so a caller can still name a storage-only region,
and the walk then ends on the 404 under "What does not work".

A create walks the kept regions,
takes the first whose quota holds the machine,
and every command finds the machine wherever it stands
(`package/mvm/cli/README.md`,
"Regions and quota").
An answer that is not a `NoSizeFitsError` or a `NoFlavorInStockError`,
a 404 on a flavor list among them,
ends the walk instead of moving to the next region
(`package/mvm/cli/src/backend/ovh/create-plan.ts:536-557`).

A shorthand stands for a plain image only:
an image tagged `application`,
and an image whose name extends another match's name,
are left out,
and a name typed whole is taken as asked
(`images.ts:306-332`).
A create's line states the size's label and what the machine holds,
in mebibytes and gibibytes,
built in one place so the listing and the refusals word it the same way
(`size-words.ts:165-180`).

A create that ends on a 403 whose message or code carries `quota` moves to the next region with nothing left behind,
and a 403 worded another way is the failure it is
(`quota-refusal.ts:61-78`,
`package/mvm/cli/src/backend/ovh/provisioning.ts:212-227`).

A create's wait reads one instance every three seconds and gives up at 300 s
(`package/mvm/cli/src/backend/ovh/instances.ts:64`),
and the machine is deleted before the failure is reported
(`package/mvm/cli/src/backend/ovh/discarding.ts:74-97`).
The wait is the sibling defect's subject as well:
`doc/troubleshooting/mvm-ovh-destroy-wait-fails-on-a-500-from-the-listing.md`.

## Verification

### The versions

OVHcloud's Public Cloud API publishes no version of its own;
the answers quoted here are the `/v1/cloud/project/` answers of 2026-11-28 and 2026-11-29,
read through `ca.api.ovh.com`.
The client under test is `@monochromatic-dev/mvm-cli` 0.0.2,
an unpublished workspace package,
which this branch started from at `af5673fa8d` (2026-11-29T22:10:35-05:00)
and which `origin/main` had reached at `ca5413de6c` (2026-11-29T23:13:44-05:00);
every line this record cites was checked again after that merge.
The provider's pages cited here were read on 2026-11-30.

### The harness

`controls.mjs` runs this backend's own selectors over records written by hand,
with no network and no OVHcloud call.
Save it anywhere and run it with a Node that strips types,
which this machine's does,
from a checkout whose `package/mvm/cli` has been built,
naming that checkout twice:

```sh
# anywhere
node controls.mjs <checkout> <checkout>
```

```js
// controls.mjs
import { pathToFileURL } from 'node:url';

const [builtCheckout, sourceCheckout = builtCheckout] = process.argv.slice(2);
if (builtCheckout === undefined) {
  throw new Error('name the checkout to read: node controls.mjs <checkout> [<source checkout>]');
}

const built = await import(
  pathToFileURL(`${builtCheckout}/package/mvm/cli/dist/final/node/index.mjs`).href
);

// A project lists regions that offer storage only beside the ones that create
// instances, both UP, under names that differ by a digit.
const regions = [
  {
    continentCode: 'NA',
    countryCode: 'ca',
    name: 'BHS5',
    services: [
      { endpoint: 'https://compute.ca.example.invalid/', name: 'instance', status: 'UP' },
      { endpoint: 'https://storage.ca.example.invalid/', name: 'storage', status: 'UP' },
    ],
    status: 'UP',
    type: 'region',
  },
  {
    continentCode: 'NA',
    countryCode: 'ca',
    name: 'BHS',
    services: [
      { endpoint: 'https://storage.ca.example.invalid/', name: 'storage', status: 'UP' },
    ],
    status: 'UP',
    type: 'region',
  },
];

// A release, a "- UEFI" variant published after it, and a GPU driver image
// published after that.
const images = [
  { creationDate: '2026-04-01T00:00:00Z', id: 'image-ubuntu-2404', minDisk: 0, minRam: 0, name: 'Ubuntu 24.04', status: 'active', tags: [], user: 'ubuntu', visibility: 'public' },
  { creationDate: '2026-08-01T00:00:00Z', id: 'image-ubuntu-2604', minDisk: 0, minRam: 0, name: 'Ubuntu 26.04', status: 'active', tags: [], user: 'ubuntu', visibility: 'public' },
  { creationDate: '2026-08-01T00:01:00Z', id: 'image-ubuntu-2604-uefi', minDisk: 0, minRam: 0, name: 'Ubuntu 26.04 - UEFI', status: 'active', tags: [], user: 'ubuntu', visibility: 'public' },
  { creationDate: '2026-09-01T00:00:00Z', id: 'image-ubuntu-2604-nvidia', minDisk: 0, minRam: 0, name: 'Ubuntu 26.04 - NVIDIA - v595', status: 'active', tags: ['application', 'nvidia_ngc'], user: 'ubuntu', visibility: 'public' },
];

// Sizes from the live catalogue of 2026-11-28, which states each size's memory
// as a label.
const sizes = [
  { available: true, disk: 25, id: 'size-d2-2', name: 'd2-2', osType: 'linux', ram: 2, vcpus: 1 },
  { available: true, disk: 50, id: 'size-d2-4', name: 'd2-4', osType: 'linux', ram: 4, vcpus: 2 },
  { available: true, disk: 50, id: 'size-d2-8', name: 'd2-8', osType: 'linux', ram: 8, vcpus: 4 },
  { available: true, disk: 50, id: 'size-b3-8-flex', name: 'b3-8-flex', osType: 'linux', ram: 8, vcpus: 2 },
];

const report = (label, value) => {
  console.log(`${label}: ${typeof value === 'string' ? value : JSON.stringify(value)}`);
};

// The default region list keeps only regions that offer an instance service.
report('default regions over both records', built.selectDefaultRegions({
  details: regions,
  endpointRoot: 'https://ca.api.ovh.com',
}));

// A shorthand names a plain image even when a variant and a GPU image came after it.
report('selectImage with shorthand "ubuntu"', built.selectImage({
  flavor: sizes[1],
  images,
  region: 'BHS5',
  shorthand: 'ubuntu',
}).name);

// A name typed whole is taken as asked, GPU image and all, by design.
report('selectImage with the GPU image named whole', built.selectImage({
  flavor: sizes[1],
  images,
  region: 'BHS5',
  shorthand: 'Ubuntu 26.04 - NVIDIA - v595',
}).name);

// The label stays and what the machine holds is stated beside it.
report('describeSize of d2-4', built.describeSize({ flavor: sizes[1] }));

// The floor is compared with the label.
report('flavorsThatFit for --memory 4 --vcpus 2', built.flavorsThatFit({
  flavors: sizes,
  priceChoice: { kind: 'unpriced' },
  request: { memoryGiB: 4, vcpus: 2 },
}).flavors.map((flavor) => `${flavor.name} (listed ram ${String(flavor.ram)})`));

// An explicit --location bypasses the instance-service filter.
report('resolveRegions("bhs")', await built.resolveRegions('bhs'));

// The room check charges a size its label in gibibytes, `ram` x 1024 MB.
const roomModule = await import(
  pathToFileURL(`${sourceCheckout}/package/mvm/cli/src/backend/ovh/room.ts`).href
);
console.log(`roomFor exported by the built copy: ${typeof built.roomFor}`);
report('roomFor b3-8-flex, region holding 8000 of 44000 MB', roomModule.roomFor({
  flavor: sizes[3],
  quota: { maxCores: 34, maxInstances: 8, maxRam: 44_000, usedCores: 8, usedInstances: 4, usedRAM: 36_000 },
  region: 'BHS5',
}));

// A twin is found by name alone, and only some families have one.
const b3_8 = { available: true, disk: 50, id: 'size-b3-8', name: 'b3-8', osType: 'linux', ram: 8, vcpus: 2 };
const flavors = [
  ...sizes,
  b3_8,
  { available: true, disk: 100, id: 'size-b3-16', name: 'b3-16', osType: 'linux', ram: 16, vcpus: 4 },
  { available: true, disk: 50, id: 'size-b3-16-flex', name: 'b3-16-flex', osType: 'linux', ram: 16, vcpus: 4 },
];
report('flexTwinOf b3-8', built.flexTwinOf({ flavor: b3_8, flavors }).twin?.name ?? 'none');
report('flexTwinOf b3-8-flex', built.flexTwinOf({ flavor: sizes[3], flavors }).kind);
report('flexTwinOf d2-4', built.flexTwinOf({ flavor: sizes[1], flavors }).kind);
report('orderFlavors over the b3-16 pair', built.orderFlavors({ flavors }).map((flavor) => flavor.name));
```

What it printed on 2026-11-30,
in a scope of its own:

```text
default regions over both records: ["BHS5"]
selectImage with shorthand "ubuntu": Ubuntu 26.04
selectImage with the GPU image named whole: Ubuntu 26.04 - NVIDIA - v595
describeSize of d2-4: 2 vCPUs, 4000 MiB (3.91 GiB) of memory, which OVHcloud lists as 4 GiB, 50 GB of disk
flavorsThatFit for --memory 4 --vcpus 2: ["d2-4 (listed ram 4)","b3-8-flex (listed ram 8)","d2-8 (listed ram 8)"]
resolveRegions("bhs"): ["bhs"]
roomFor exported by the built copy: undefined
roomFor b3-8-flex, region holding 8000 of 44000 MB: {"kind":"short","line":"region BHS5 has no room for b3-8-flex (2 vCPUs, 8 GiB): memory: 36000 of 44000 used","missing":["memory: 36000 of 44000 used"]}
flexTwinOf b3-8: b3-8-flex
flexTwinOf b3-8-flex: none
flexTwinOf d2-4: none
orderFlavors over the b3-16 pair: ["d2-2","d2-4","b3-8","b3-8-flex","d2-8","b3-16-flex","b3-16"]
```

Two things about that output are worth reading twice.
The built copy exports no `roomFor`
(`typeof built.roomFor` is `undefined`),
so the room check is called from the source module,
which is what the record's `room.ts` citations name.
And `orderFlavors` puts `b3-8` beside `b3-8-flex` there,
where the live list states both at 50 GB of disk:
the plain size comes first among equals,
which is why a sized ask at 50 GB both on the plain size and the twin takes the plain size.

The harness shows what this backend does with records.
It cannot show what OVHcloud answers,
and no claim in section `The harness` about the provider rests on it.

### The catalogues

Records that work cleanly:

- a region record whose `services` hold `instance` at `UP`,
  beside a record whose services hold `storage` only:
  `selectDefaultRegions` keeps the first and drops the second.
- a catalogue whose newest `ubuntu` match is a `- UEFI` variant and then a GPU driver image:
  `selectImage` with `ubuntu` names the plain release,
  and the same call naming the GPU image whole returns it.
- a `b3-8` plain size beside its `-flex` twin:
  `flexTwinOf` finds the twin by name,
  and a `d2` size reports that the region lists no twin.
- a project with no room left:
  `roomFor` answers `short` and names the memory number that is short.

Records that fail,
each with what a caller reads:

- a region that offers storage only,
  named with `--location`:
  the filter is bypassed (`resolveRegions("bhs")` returns it),
  the flavor list is asked for,
and OVHcloud answers 404 (the capture under "What you see").
- `--memory 4` on a size labelled 4:
  the floor is met,
and the guest sees 3.73 GiB rather than 4.
- a size's label read as gibibytes:
  the room check charges 8192 MB where OVHcloud charges 8000,
  and a region with 8000 to 8191 MB left is passed over locally.
- a `403` read as "no right":
  the same status carries a project's quota,
  and only the word in the message tells the two apart.

### The captures this record rests on

Each of these stands in the repository or in a round's kept scratch,
and each is quoted whole here so no scratch path is the only copy:

The 18 regions of the project,
read on 2026-11-28
(`~/temp/agent/ovhcloud-billed-live-test-of-the-mvm-backend-2026-11-28/keep/regions-and-flavors.json`,
one row per region,
each with the region's record and its flavor read):

- `BHS` offers no `instance` service and its flavor read is the 404 above;
- `CA-EAST-TOR` is `DOWN` and offers none,
  and its flavor read is a 404;
- `DE`,
  `GRA`,
  `RBX`,
  `RBX-ARCHIVE`,
  `SBG`,
  `UK` and `WAW` offer none,
  and each flavor read is a 404;
- `BHS5`,
  `DE1`,
  `GRA11`,
  `RBX-A`,
  `SBG5`,
  `UK1` and `WAW1`,
  one availability zone each,
  and `EU-SOUTH-MIL` and `EU-WEST-PAR`,
  three zones each,
  offer `instance` at `UP` and answered 182,
173,
191,
158,
161,
173,
173,
92 and 93 sizes.

Counted from that file on 2026-11-30 with node:
18 rows;
9 with an `instance` service at `UP`,
every one of them with a flavor count and no error;
9 without,
every one of them with `flavors` -1 and the 404.
No row has an `instance` service and a 404,
and no row without one answered a flavor list.

The project's size list for `BHS5`,
read on 2026-11-28
(`keep/live-flavor-list-BHS5-2026-11-28.txt` of the scratch folder
`~/temp/agent/mvm-cli-every-ovhcloud-machine-is-a-flexible-instance-and-a-creates-line-says-what-the-size-holds-scratch`):

- its first line reads `region BHS5: 182 sizes, 79 in the kept families`,
  where the kept families `b2`,
`b3`,
`c2`,
`c3`,
`d2`,
`r2` and `r3` hold 79 of the 182;
- 38 of the 79 are named `-flex`;
- every one of the 38 states `disk=50`;
- `b3-8` and `b3-8-flex` both read `vcpus=2 ram=8 disk=50 available=true hourly=b3-8.consumption`;
- the three `d2` sizes read `d2-2 vcpus=1 ram=2 disk=25`,
  `d2-4 vcpus=2 ram=4 disk=50` and `d2-8 vcpus=4 ram=8 disk=50`,
  each `available=true` and no `-flex` row beside any of them.

Counted from that file on 2026-11-30 with `rg -c`:
80 lines,
one header and 79 sizes,
38 of the lines matching `-flex`.

The quota refusal and the create line are quoted under "What you see",
from `doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/`.

## What a caller does

These are the workarounds this repository uses.
Each states what it gives up.

- Keep a create on the default region list,
  and name regions with `--location` only from that list.
  Where the list comes from is the project's own records,
  so a region OVHcloud adds later is used without a change here.
  Gives up:
  a region typed by hand that offers storage only ends the create on a 404,
  and the 404 says the region is not found rather than that it has no compute.
- Boot a plain release by asking for it whole,
  as `--image "Ubuntu 24.04"`,
  rather than by the shorthand `ubuntu`.
  A shorthand already keeps to plain images,
  so this matters when a specific release is what a test needs.
  Gives up:
  a pinned name dates,
and an image OVHcloud withdraws is a create that fails by name.
- Ask for one more gibibyte than the guest needs:
  `--memory 9` for a full 8 GiB inside the guest.
  The create's line states the label and the amount beside it,
  so a person can read what the guest will see before the money is spent.
  Gives up:
  the next size up may not exist,
  or may be priced past what the ask is worth,
  and the floor is still the provider's label rather than a strict amount.
- Read a create's `403` for the word `quota` before treating it as a fault.
  A caller's own check of a create's failure can do what `quotaRefusal` does:
  a 4xx whose message or code carries `quota` is the project's room,
  and the next region may have some.
  Gives up:
  a wording change turns a full region into a hard failure,
  and nothing in a status alone tells the two apart.
- Name the plain size when local disk matters,
  as `--server-type b3-12`,
  because every twin states 50 GB.
  Gives up:
  the plain size is not flexible,
  so it cannot be resized the way a twin can,
  and its price is the same as the twin's despite the larger disk.

## What does not work

- Asking a storage-only region for its flavor list.
  OVHcloud answers 404 with `region not found`,
  the walk treats it as a fault rather than as a region that cannot make machines,
  and the create ends before any other region is tried.
- Treating a region's status of `UP` as "this region makes machines".
  Nine of the project's 18 regions were `UP` and made none.
- Choosing an image by the newest name that matches a shorthand.
  A `- UEFI` variant and a GPU driver image are published after the plain release,
  and the fields the schema gives an image for compatibility state no difference between them.
- Reading a size's `ram` as gibibytes.
  A size labelled 4 holds 4000 MiB and its guest reports about 3.73 GiB.
- Reading its `ram` as a plain number of megabytes either.
  The label counts thousands of mebibytes,
  which is neither 3815 MiB (4 GB counted in thousands) nor 4096 MiB (4 GiB);
  the firmware's memory device is what settled it.
- Reading a `403` as "the caller's key or rights are wrong".
  OVHcloud states a project's quota in a `403` with no `errorCode`,
  so the status alone sends a caller to the wrong remedy.
- Assuming a size with `-flex` on the end has the disk of its plain size.
  Every twin states 50 GB.
- Assuming the local room check and the provider's meter count the same amount.
  The check charges 8192 MB for a size the provider charges 8000,
  so a region with 8000 to 8191 MB free is passed over by this backend although the provider would take the create.

## What is not answered

- Whether a flavor list for a storage-only region answers 404 for every account,
  or whether this project's region set is what does it.
  The capture is one project's 18 regions on one day.
- Whether the create of 04:38:34 was billed.
  It never reported `ACTIVE`,
  and the statuses it passed through were not logged,
  so the meter's own rule,
  that it starts at `ACTIVE` and stops only at delete
  ([the billing guide][billing-meter],
  [the same guide][billing-stops]),
  does not settle it.
- Whether a twin's plan code is its plain size's in every subsidiary or only in the Canadian catalogue.
  The one read is Canadian.
- Whether a region with 8000 to 8191 MB of memory free accepts a size the local check refuses.
  The provider's charge of 8000 is in one refusal and the local 8192 is in the code;
  no create was aimed at that window.
- Whether a quota refusal always carries the word `quota`.
  One refusal does,
and the backend's reading is built on the word.

## Upstream filing decision

### The tool and its out-of-scope check

The tool is OVHcloud's Public Cloud API,
a closed service with published documentation and no public source.
`README.md`,
`SECURITY.md` and the repository's own guides are the only contact surface.
`.out-of-scope/` was read on 2026-11-30:
it holds `bun-install.md`,
`cargo-workspace.md`,
`claude-code-upstream-bugs.md`,
`codex-harness.md`,
`jsr.md`,
`lightningcss.md`,
`low-impact-typescript-formatting.md`,
`module-es-monolith.md`,
`pi-gpt55-long-context.md`,
`terminal-title-fork-parity-tests.md`,
`typescript-project-references.md`,
and none of them covers OVHcloud or a hosted API.
So no exemption applies,
and the duplicate search and the six constraints follow.

### The duplicate search

Run on 2026-11-30,
with `gh`,
in this order:

- `gh search issues --repo ovh/python-ovh "flavor list 404 region storage"`,
  `--limit 10`:
  no result.
- `gh search issues --repo ovh/ovhcloud-docs "flavor list 404 region storage"`:
  no result.
- `gh search issues --repo ovh/python-ovh "region not found flavor"`:
  no result.
- `gh search issues --repo ovh/ovhcloud-docs "region not found flavor"`:
  no result.
- `gh search issues --repo ovh/python-ovh "quota exceeded ram"`:
  no result.
- `gh search issues --repo ovh/ovhcloud-docs "quota exceeded ram"`:
  no result.
- `gh search issues "ovhcloud quota exceeded ram"`,
  all repositories,
  `--limit 10`:
  no result.
- `gh search issues "ovh flavor 404 region"`,
  all repositories,
  `--limit 10`:
  ten results,
every one about an HTTP 404 in an unrelated project,
  found by the word "404" rather than by the subject;
nothing on OVHcloud.
- `gh search prs --repo ovh/python-ovh "region" --limit 5`:
  one closed pull request,
"Exclude args with None value from query string" (2017),
  which is the client's query-string handling and not this behaviour.
- `gh search issues --repo Aquaticats/Monochromatic "ovh region flavor 404" --limit 10`:
  one result,
issue 404,
`fix(advisor-pi-plugin): handle terminal provider responses under one deadline`,
  an unrelated issue found by its number.
- `gh search issues --repo Aquaticats/Monochromatic "ovh memory label"`:
  no result.
- `gh search issues --repo Aquaticats/Monochromatic "quota exceeded ram"`:
  no result.

No OVHcloud issue tracker is public:
the provider's documentation pages route a question to community and support,
and `ovh/ovhcloud-docs` is the documentation repository,
whose issues are about the guides.
There is therefore no tracker in which this behaviour has a duplicate to join.

### Work in progress

- In this repository,
  two issues stand beside this record and neither covers it:
  issue 6662 (a create with a name already in use makes a second billed machine,
  open),
  and issue 6663 (the Hetzner backend's destroy returns on acceptance,
  open).
- In `ovh/python-ovh` and `ovh/sdk-python`,
  no open or draft pull request was found touching a region or a flavor list
  (`gh search prs` above,
and the repositories' own lists read through the search).
- No comment on any near-miss issue claims this work,
  because no near-miss issue was found.

No work in progress changes what a filing would be.

### The six constraints

1. Is it really upstream's fault?
   Yes for the parts this record measures,
   and the answer differs by part:
   the 404 for a storage-only region is the provider's own answer,
   the GPU driver image being the newest `ubuntu` match is the catalogue's naming,
   the memory label is the provider's published number,
   and the quota in a `403` is the provider's envelope.
   It is not a wording complaint:
   each is what the API does.
2. Can upstream fix it?
   Yes,
each is fixable by the provider:
   a region with no compute could answer an empty list rather than 404,
   an image could state whether it is a distribution or an application,
   a size's `ram` could publish its unit,
   and a full project could answer a status of its own.
   None of that is architectural.
3. Are they supporting this use case?
   Yes for the API's documented use:
   OVHcloud's guides document creating an instance through the API and through the OpenStack client,
   which is exactly the call that met the 404 and the `403`.
4. Would the repository welcome our contribution?
   Not applicable in the form this record can offer:
   the contact surface is a support request and a documentation repository,
   and no `CONTRIBUTING` policy was found that forbids a report.
   No trust or blocklist system was found,
   because no repository of the provider's is the target.
5. Will they likely fix it?
   Unknown,
and no signal either way:
   no issue,
no stated non-goal and no maintainer statement was found on any of the five behaviours.
6. Have we prototyped a minimal fix compatible with their architecture?
   No,
and it cannot be done from here:
   the fix is inside a closed service.
   This the one constraint that fails,
   and it fails by the shape of the tool rather than by the size of a change.

### The risk to the poster

Filing here means a support ticket to OVHcloud,
or a documentation issue in `ovh/ovhcloud-docs`,
under the name of whoever sends it.
A support ticket states an account and a project identifier,
so it cannot carry this record's captures as they stand:
the project identifier is masked in every line in section `The risk to the poster`,
and unmasking it is a decision only the account's owner can take.
An account that reports five behaviours in one ticket risks a support answer that reads it as a misconfiguration,
and the record's own counting of regions,
one project's 18 on one day,
is thin evidence for a rule that holds always.
A documentation issue is lower risk and lower value:
the guides are not where the behaviours are wrong.

No recommendation to file is made:
constraint 6 fails,
the duplicate search found no tracker to file in,
and the reproduction is this backend's own harness rather than a clean-room one.

### The draft, do not file as-is

~~~md
# Public Cloud API: a region that offers no instance service answers 404 to a flavor list, and a full project answers 403 to a create

## What I did

From a script using the public cloud API under `/v1/cloud/project/`, with a project of my own:

1. read `GET /cloud/project/{serviceName}/region`, then each region's
   `GET /cloud/project/{serviceName}/region/{regionName}`;
2. read each region's `GET /cloud/project/{serviceName}/flavor?region={regionName}`;
3. asked for one `b3-8-flex` instance in a region whose memory quota was full.

## What I got

The project listed 18 regions. Nine of them carry an `instance` service whose status is `UP`,
and each of those answered a flavor list (92 to 191 sizes).
The other nine carry `storage`, `key-manager` and `storage-s3-*` services, no `instance` service,
and each answered:

    OVHcloud GET /v1/cloud/project/<project>/flavor?region=BHS answered 404: not found: failed to get region for project: not found: region BHS not found

`BHS` is a name from the project's own region listing, and its region record reads `"status": "UP"`.

The create in the full region answered:

    OVHcloud POST /v1/cloud/project/<project>/instance answered 403: Quota exceeded for ram: Requested 8000, but already used 40000 of 44000 ram

## What I would like to know

1. Is a flavor list for a region that offers storage only meant to answer 404,
   or should it answer an empty list?
   The 404's message says the region is not found, which reads as a wrong region name.
2. Is a quota refusal meant to arrive as 403?
   Your Python client maps five 403 `errorCode` values to faults of the request or key
   and every other 403 to a generic forbidden error,
   so a client has to read the message text.

## What I did not test

One project, one day, one region set. I did not test a second account, and I made no other create.
~~~

## What this record rests on

- Observed by this round on 2026-11-30:
  the harness and its output,
  every count stated as measured,
  the five provider pages and seven text fragments in a browser,
  `.out-of-scope/` and the duplicate searches' results.
- A round's capture,
  quoted in section `What this record rests on` and restated so it survives the scratch folder:
  the 404 line and the 18 regions (`keep/test-ovh.log` and `keep/regions-and-flavors.json`
  of `~/temp/agent/ovhcloud-billed-live-test-of-the-mvm-backend-2026-11-28/`),
  the size list (`keep/live-flavor-list-BHS5-2026-11-28.txt` of the scratch folder named in the capture list),
  all from the rounds of 2026-11-28.
- The session's decision record,
  cited by path and line:
  the create that never reached `ACTIVE`,
  the image it booted,
  the two memory readings,
  the size list's counts,
  and the owner's choice of the label.
- A repository file,
  cited by path and line:
  the create line of `gb-r1` and the quota refusal of `gb-o5`,
  both under `doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/`.
- This repository's source,
  cited by path and line,
  which is the reading of those answers under test.
- Nothing here is a stand-in for a provider answer:
  the harness's records are hand-made and say so,
  and every claim about OVHcloud rests on a capture or on a page.

[billing-meter]: https://docs.ovhcloud.com/en/guides/public-cloud/cross-functional/analyze-billing#:~:text=the%20billing%20meter%20starts%20when%20an%20instance%20reaches%20the%20ACTIVE%20status
[billing-stops]: https://docs.ovhcloud.com/en/guides/public-cloud/cross-functional/analyze-billing#:~:text=stops%20when%20the%20instance%20is%20deleted
[openstack-guide]: https://docs.ovhcloud.com/en/guides/public-cloud/compute/starting-with-nova#:~:text=d2%2D4
[key-concepts-az]: https://docs.ovhcloud.com/en/guides/public-cloud/compute/key-concepts#:~:text=Triple%20Availability%20Zone
[key-concepts-ngc]: https://docs.ovhcloud.com/en/guides/public-cloud/compute/key-concepts#:~:text=NVIDIA%20GPU%20Cloud
[quota]: https://docs.ovhcloud.com/en/guides/public-cloud/cross-functional/increasing-public-cloud-quota#:~:text=quotas%20by%20region
[flexible]: https://docs.ovhcloud.com/en/guides/public-cloud/compute/getting-started#:~:text=Flexible%20instance
