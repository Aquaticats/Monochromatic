/**
 Google Cloud backend configuration: the command that drives `gcloud`, the
 tunables, the zone and name rules, the pinned price table and its boot disk
 types.

 The backend drives the `gcloud` command rather than Compute Engine's HTTP API,
 so the account credential stays in `gcloud`'s own configuration and this
 backend never reads it. The private key never leaves this host, the project id
 stays masked in every message and log, and each price row names the day it was
 read.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import { parseToolCommand, } from '../../libvirt-tools.ts';

//region Command

/**
 Environment variable naming the command that runs `gcloud`, as a JSON array of
 non-empty strings, as `MVM_BEAM_COMMAND` names `beam`.
 */
export const GCLOUD_COMMAND_ENV = 'MVM_GCLOUD_COMMAND';

/**
 Advice shown when the `gcloud` command cannot be found or started.
 */
export const GCLOUD_REMEDY =
  'The gcloud backend needs the Google Cloud CLI (`gcloud`) on PATH, or MVM_GCLOUD_COMMAND set to a JSON array naming it (for example ["gcloud"]).';

/**
 The command mvm runs for every Google Cloud operation: the executable and any
 leading arguments, read from {@link GCLOUD_COMMAND_ENV} at call time so a test
 can point it at a stand-in.

 @returns executable followed by its leading arguments

 @throws {@link ToolCommandConfigError} when the variable is not a JSON array of non-empty strings

 @example
 ```ts
 gcloudCommand(); // ['gcloud']
 ```
 */
export function gcloudCommand(): readonly [
  string,
  ...string[],
] {
  /**
   Value of the variable, empty text when unset.
   */
  const value = process.env[GCLOUD_COMMAND_ENV] ?? '';
  if (value === '') {
    return ['gcloud',];
  }
  return parseToolCommand({
    example: JSON.stringify(['gcloud',],),
    value,
    variable: GCLOUD_COMMAND_ENV,
  },);
}

//endregion Command

//region Tunables

/**
 Environment variable naming the project id, which takes precedence over the
 project `gcloud` itself is configured with.
 */
export const GCLOUD_PROJECT_ENV = 'MVM_GCLOUD_PROJECT';

/**
 Environment variable naming the ordered zone list, comma-separated or
 whitespace-separated, which takes precedence over every zone `gcloud` lists.
 */
export const GCLOUD_ZONES_ENV = 'MVM_GCLOUD_ZONES';

/**
 Environment variable naming a machine type outright, the backend's word for
 `--server-type`.
 */
export const GCLOUD_MACHINE_TYPE_ENV = 'MVM_GCLOUD_MACHINE_TYPE';

/**
 Environment variable choosing how a machine reaches the network: `iap-nat` or
 `external-ip`.
 */
export const GCLOUD_NETWORK_ENV = 'MVM_GCLOUD_NETWORK';

/**
 The network route a create takes when {@link GCLOUD_NETWORK_ENV} names none:
 an IAP tunnel for SSH and file transfer with Cloud NAT for egress, the owner's
 answer of 2026-12-19
 (`doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`,
 "The design's questions, answered at about 18:40").
 */
export const DEFAULT_NETWORK_ROUTE: GcloudNetworkRoute = 'iap-nat';

/**
 How a rented Google Cloud machine reaches the network.

 @example
 ```ts
 const route: GcloudNetworkRoute = 'iap-nat';
 ```
 */
export type GcloudNetworkRoute = 'external-ip' | 'iap-nat';

/**
 The project id named through {@link GCLOUD_PROJECT_ENV}, or empty text when the
 environment names none.

 @returns the trimmed project id, or `''`

 @example
 ```ts
 gcloudProjectOverride(); // '' unless MVM_GCLOUD_PROJECT is set
 ```
 */
export function gcloudProjectOverride(): string {
  return (process.env[GCLOUD_PROJECT_ENV] ?? '').trim();
}

/**
 Reads whether `c` separates entries of a zone list held as one string: a comma
 or any ASCII whitespace.

 @param c - character to inspect

 @returns whether `c` separates two entries

 @example
 ```ts
 isZoneListSeparator(','); // true
 isZoneListSeparator('a'); // false
 ```
 */
function isZoneListSeparator(c: string,): boolean {
  return (c === ',')
    || (c === ' ')
    || (c === '\t')
    || (c === '\n')
    || (c === '\r');
}

/**
 Parses a zone list written as one string into its entries, in the order given.

 @param raw - comma-separated or whitespace-separated zones, or omitted

 @returns ordered non-empty entries, or none when the text is empty

 @example
 ```ts
 parseGcloudZoneList('us-central1-a, northamerica-northeast1-a');
 // ['us-central1-a', 'northamerica-northeast1-a']
 ```
 */
export function parseGcloudZoneList(raw?: string,): readonly string[] {
  if ((raw === undefined) || (raw.trim() === ''))
    return [];
  /**
   Entries collected so far; appended once per run of non-separating characters.
   */
  const entries: string[] = [];
  /**
   Inclusive start of the entry under the cursor.
   */
  let start = -1;
  for (let index = 0; index <= raw.length; index += 1) {
    /**
     Character at the cursor, or the sentinel that closes the last entry.
     */
    const c = raw.charAt(index,);
    /**
     Whether the cursor stands at the end of the text or on a separator.
     */
    const atBreak = (index === raw.length) || isZoneListSeparator(c,);
    if (atBreak) {
      if (start !== (-1)) {
        entries.push(raw.slice(
          start,
          index,
        ),);
        start = -1;
      }
      continue;
    }
    if (start === (-1)) {
      start = index;
    }
  }
  return entries;
}

/**
 The zone or region entries a caller named through `--location` or
 {@link GCLOUD_ZONES_ENV}; `--location` wins, as it does on every other cloud
 backend.

 @param location - per-invocation location text, or omitted

 @returns the entries in the order given, or none when neither names any

 @example
 ```ts
 gcloudZonesOverride('northamerica-northeast1');
 ```
 */
export function gcloudZonesOverride(location?: string,): readonly string[] {
  /**
   Entries the per-invocation option names.
   */
  const fromLocation = parseGcloudZoneList(location,);
  if (fromLocation.length > 0) {
    return fromLocation;
  }
  return parseGcloudZoneList(process.env[GCLOUD_ZONES_ENV],);
}

/**
 Reads the machine type named outright by `--server-type` or
 {@link GCLOUD_MACHINE_TYPE_ENV}, the explicit option winning.

 @param override - per-invocation machine type, or omitted

 @returns the named machine type, or `''` when mvm picks one from the floors

 @example
 ```ts
 gcloudMachineTypeOverride('n4-highcpu-4'); // 'n4-highcpu-4'
 ```
 */
export function gcloudMachineTypeOverride(override?: string,): string {
  /**
   Explicit option when given, else the environment variable.
   */
  const candidate = override ?? process.env[GCLOUD_MACHINE_TYPE_ENV];
  return ((candidate === undefined) || (candidate === '')) ? '' : candidate;
}

/**
 Reads the network route the environment asks for, defaulting to
 {@link DEFAULT_NETWORK_ROUTE}.

 @returns the chosen route

 @throws Error when the variable names anything but `iap-nat` or `external-ip`

 @example
 ```ts
 gcloudNetworkRoute(); // 'iap-nat' unless MVM_GCLOUD_NETWORK says otherwise
 ```
 */
export function gcloudNetworkRoute(): GcloudNetworkRoute {
  /**
   Trimmed value of the variable, empty when unset.
   */
  const raw = (process.env[GCLOUD_NETWORK_ENV] ?? '').trim();
  if (raw === '') {
    return DEFAULT_NETWORK_ROUTE;
  }
  if ((raw === 'iap-nat') || (raw === 'external-ip')) {
    return raw;
  }
  throw new Error(
    `${GCLOUD_NETWORK_ENV} names the route a machine reaches the network on, either "iap-nat" (no external address, SSH through IAP and egress through Cloud NAT) or "external-ip" (an ephemeral external address), and "${raw}" is neither`,
  );
}

//endregion Tunables

//region Machines and naming

/**
 Default boot disk size in gibibytes, matching the local backend's default disk
 of 20G in `package/mvm/cli/src/config.ts`.
 */
export const GCLOUD_BOOT_DISK_SIZE_GB = 20;

/**
 Default public image family booted when `--image` names none.
 */
export const GCLOUD_DEFAULT_IMAGE_FAMILY = 'ubuntu-2404-lts-amd64';

/**
 Project publishing {@link GCLOUD_DEFAULT_IMAGE_FAMILY}.
 */
export const GCLOUD_DEFAULT_IMAGE_PROJECT = 'ubuntu-os-cloud';

/**
 Login user the default Ubuntu image accepts, which `gcloud compute ssh`
 connects as.
 */
export const GCLOUD_GUEST_ACCOUNT = 'ubuntu';

/**
 Maximum length of a Compute Engine instance name, in characters.
 */
const MAX_GCLOUD_NAME_LENGTH = 63;

/**
 Whether `c` is allowed in a Compute Engine instance name: a lowercase ASCII
 letter, a decimal digit or a hyphen.

 @param c - character to inspect

 @returns whether `c` is allowed

 @example
 ```ts
 isGcloudNameChar('a'); // true
 isGcloudNameChar('A'); // false
 ```
 */
function isGcloudNameChar(c: string,): boolean {
  return ((c >= 'a') && (c <= 'z'))
    || ((c >= '0') && (c <= '9'))
    || (c === '-');
}

/**
 Validates a VM name so the resulting `mvm-<name>` is a valid Compute Engine
 instance name: at most 63 characters of lowercase letters, digits and hyphens,
 starting with a letter after mvm's prefix and ending with a letter or digit.

 @param name - candidate VM name without the mvm- prefix

 @throws Error when the resulting name is invalid

 @example
 ```ts
 validateGcloudName('dev-01'); // OK
 validateGcloudName('dev_01'); // throws (underscore)
 ```
 */
export function validateGcloudName(name: string,): void {
  /**
   Full Compute Engine instance name the create would use.
   */
  const fullName = `${VM_PREFIX}${name}`;
  if (name.length === 0) {
    throw new Error('invalid VM name: must not be empty',);
  }
  if (fullName.length > MAX_GCLOUD_NAME_LENGTH) {
    throw new Error(
      `invalid VM name "${name}": machine name ${fullName} exceeds ${String(MAX_GCLOUD_NAME_LENGTH,)} characters`,
    );
  }
  /**
   First character of the caller's name, which must be a lowercase letter.
   */
  const first = name.split('',)[0] ?? '';
  if (!((first >= 'a') && (first <= 'z'))) {
    throw new Error(
      `invalid VM name "${name}": Google Compute Engine names must begin with a lowercase letter after the mvm- prefix`,
    );
  }
  if (name.endsWith('-',)) {
    throw new Error(
      `invalid VM name "${name}": Google Compute Engine names must end with a letter or digit, not a hyphen`,
    );
  }
  for (const c of name) {
    if (!isGcloudNameChar(c,)) {
      throw new Error(
        `invalid VM name "${name}": only lowercase letters, digits and hyphens are allowed for Google Compute Engine machine names`,
      );
    }
  }
}

//endregion Machines and naming

//region Pinned prices and boot disks

/**
 Disk type a machine type accepts for its boot disk.

 @example
 ```ts
 const type: GcloudBootDiskType = 'hyperdisk-balanced';
 ```
 */
export type GcloudBootDiskType = 'hyperdisk-balanced' | 'pd-balanced';

/**
 The day the published spot rates in {@link GCLOUD_PRICE_ROWS} and the measured
 standard rate were read.

 The probe record of 2026-12-19 quotes the pricing pages and the one standard
 rate measured for `n4-highcpu-4` in `northamerica-northeast1`
 (`package/mvm/cli/doc/what-the-google-cloud-probe-measured.md`,
 sections `4. Price`).
 */
export const GCLOUD_RATES_READ_ON = '2026-12-19';

/**
 Machine families whose Compute Engine boot disk must be Hyperdisk Balanced.

 The N4 family refuses a `pd-balanced` boot disk, measured on 2026-12-19
 (`doc/troubleshooting/compute-engine-n4-machines-refuse-a-pd-balanced-boot-disk.md`):
 Compute Engine answered `pd-balanced disk type cannot be used by n4-highcpu-4
 machine type`, and `hyperdisk-balanced` worked. Google's Hyperdisk machine
 series table names the N4, C4 and C4A families as Hyperdisk-only and allows
 C3 either way, while N2 and E2 take Persistent Disk for a boot disk; the
 first entry of that reading is the measured refusal, the rest rest on the
 published Hyperdisk series table read on 2026-12-19.
 */
const HYPERDISK_BOOT_DISK_FAMILIES: ReadonlySet<string> = new Set([
  'c3',
  'c4',
  'c4a',
  'n4',
]);

/**
 The boot disk type a machine type accepts, read from its family word.

 @param machineType - Compute Engine machine type name, predefined or custom

 @returns the boot disk type the machine type accepts

 @example
 ```ts
 bootDiskTypeForMachineType('n4-highcpu-4'); // 'hyperdisk-balanced'
 bootDiskTypeForMachineType('e2-standard-4'); // 'pd-balanced'
 ```
 */
export function bootDiskTypeForMachineType(machineType: string,): GcloudBootDiskType {
  /**
   Family word before the first hyphen.
   */
  const family = machineType.split('-',)[0] ?? '';
  return HYPERDISK_BOOT_DISK_FAMILIES.has(family,) ? 'hyperdisk-balanced' : 'pd-balanced';
}

/**
 One pinned price row: a machine type in one region, what it holds, its spot
 rate, the standard rate when measured, and the boot disk type it accepts.

 @example
 ```ts
 const row: GcloudPriceRow = {
   bootDiskType: 'hyperdisk-balanced',
   machineType: 'n4-highcpu-4',
   memoryGiB: 8,
   region: 'northamerica-northeast1',
   spotUsdPerHour: 0.02964,
   standardUsdPerHour: 0.168556392,
   vcpus: 4,
 };
 ```
 */
export type GcloudPriceRow = {
  /**
   Machine type name Compute Engine knows.
   */
  readonly machineType: string;
  /**
   Virtual CPUs the type has.
   */
  readonly vcpus: number;
  /**
   Memory the type has, in gibibytes.
   */
  readonly memoryGiB: number;
  /**
   Region the price was read for.
   */
  readonly region: string;
  /**
   Spot price in USD per hour, excluding tax.
   */
  readonly spotUsdPerHour: number;
  /**
   Standard on-demand price in USD per hour when measured, absent when the
   table has no measured figure and a standard create must say so.
   */
  readonly standardUsdPerHour?: number;
  /**
   Boot disk type the machine type accepts.
   */
  readonly bootDiskType: GcloudBootDiskType;
};

/**
 Pinned hourly prices read on {@link GCLOUD_RATES_READ_ON}, one row per machine
 type and region.

 Every spot rate is the 2026-12-19 reading recorded in
 `doc/planning/google-cloud-in-place-of-beam.md`, section `Per-second billing
 and prices`. The one measured standard rate is the probe's
 `0.168556392 USD` per hour for `n4-highcpu-4` in `northamerica-northeast1`
 (`package/mvm/cli/doc/what-the-google-cloud-probe-measured.md`, section
 `4. Price`); every other standard rate is unmeasured and deliberately absent so
 a standard create says it is unmeasured instead of inventing one.
 */
export const GCLOUD_PRICE_ROWS: readonly GcloudPriceRow[] = [
  {
    bootDiskType: bootDiskTypeForMachineType('n4-highcpu-4',),
    machineType: 'n4-highcpu-4',
    memoryGiB: 8,
    region: 'northamerica-northeast1',
    spotUsdPerHour: 0.02964,
    standardUsdPerHour: 0.168556392,
    vcpus: 4,
  },
  {
    bootDiskType: bootDiskTypeForMachineType('n4-standard-4',),
    machineType: 'n4-standard-4',
    memoryGiB: 16,
    region: 'northamerica-northeast1',
    spotUsdPerHour: 0.03512,
    vcpus: 4,
  },
  {
    bootDiskType: bootDiskTypeForMachineType('c3-highcpu-4',),
    machineType: 'c3-highcpu-4',
    memoryGiB: 8,
    region: 'northamerica-northeast1',
    spotUsdPerHour: 0.04148,
    vcpus: 4,
  },
  {
    bootDiskType: bootDiskTypeForMachineType('c4-highcpu-4',),
    machineType: 'c4-highcpu-4',
    memoryGiB: 8,
    region: 'northamerica-northeast1',
    spotUsdPerHour: 0.039808,
    vcpus: 4,
  },
  {
    bootDiskType: bootDiskTypeForMachineType('c4-standard-4',),
    machineType: 'c4-standard-4',
    memoryGiB: 16,
    region: 'northamerica-northeast1',
    spotUsdPerHour: 0.046255,
    vcpus: 4,
  },
  {
    bootDiskType: bootDiskTypeForMachineType('e2-standard-4',),
    machineType: 'e2-standard-4',
    memoryGiB: 16,
    region: 'northamerica-northeast1',
    spotUsdPerHour: 0.05756,
    vcpus: 4,
  },
  {
    bootDiskType: bootDiskTypeForMachineType('c4a-highcpu-4',),
    machineType: 'c4a-highcpu-4',
    memoryGiB: 8,
    region: 'northamerica-northeast1',
    spotUsdPerHour: 0.08436,
    vcpus: 4,
  },
  {
    bootDiskType: bootDiskTypeForMachineType('c4a-standard-4',),
    machineType: 'c4a-standard-4',
    memoryGiB: 16,
    region: 'northamerica-northeast1',
    spotUsdPerHour: 0.09996,
    vcpus: 4,
  },
  {
    bootDiskType: bootDiskTypeForMachineType('n2-standard-4',),
    machineType: 'n2-standard-4',
    memoryGiB: 16,
    region: 'northamerica-northeast1',
    spotUsdPerHour: 0.106824,
    vcpus: 4,
  },
  {
    bootDiskType: bootDiskTypeForMachineType('c3-highcpu-4',),
    machineType: 'c3-highcpu-4',
    memoryGiB: 8,
    region: 'us-central1',
    spotUsdPerHour: 0.057272,
    vcpus: 4,
  },
  {
    bootDiskType: bootDiskTypeForMachineType('e2-standard-4',),
    machineType: 'e2-standard-4',
    memoryGiB: 16,
    region: 'us-central1',
    spotUsdPerHour: 0.080424,
    vcpus: 4,
  },
  {
    bootDiskType: bootDiskTypeForMachineType('n4-highcpu-4',),
    machineType: 'n4-highcpu-4',
    memoryGiB: 8,
    region: 'us-central1',
    spotUsdPerHour: 0.091592,
    vcpus: 4,
  },
  {
    bootDiskType: bootDiskTypeForMachineType('c4-highcpu-4',),
    machineType: 'c4-highcpu-4',
    memoryGiB: 8,
    region: 'us-central1',
    spotUsdPerHour: 0.101816,
    vcpus: 4,
  },
  {
    bootDiskType: bootDiskTypeForMachineType('n4-standard-4',),
    machineType: 'n4-standard-4',
    memoryGiB: 16,
    region: 'us-central1',
    spotUsdPerHour: 0.108544,
    vcpus: 4,
  },
  {
    bootDiskType: bootDiskTypeForMachineType('c4a-standard-4',),
    machineType: 'c4a-standard-4',
    memoryGiB: 16,
    region: 'us-central1',
    spotUsdPerHour: 0.107136,
    vcpus: 4,
  },
  {
    bootDiskType: bootDiskTypeForMachineType('n2-standard-4',),
    machineType: 'n2-standard-4',
    memoryGiB: 16,
    region: 'us-central1',
    spotUsdPerHour: 0.116512,
    vcpus: 4,
  },
  {
    bootDiskType: bootDiskTypeForMachineType('c4a-highcpu-4',),
    machineType: 'c4a-highcpu-4',
    memoryGiB: 8,
    region: 'us-central1',
    spotUsdPerHour: 0.090368,
    vcpus: 4,
  },
];

/**
 Sentinel returned when the pinned table holds no row for a machine type in a
 region.
 */
export const NO_PRICE_ROW: unique symbol = Symbol('returned for a machine type and region the pinned rate table does not list');

/**
 The pinned price row for one machine type in one region, when the table has
 one.

 @param machineType - machine type name

 @param region - region name

 @returns the row, or {@link NO_PRICE_ROW} when no price was read for that pair

 @example
 ```ts
 gcloudPriceRowOf({ machineType: 'n4-highcpu-4', region: 'northamerica-northeast1' });
 ```
 */
export function gcloudPriceRowOf({
  machineType,
  region,
}: {
  readonly machineType: string;
  readonly region: string;
},): GcloudPriceRow | typeof NO_PRICE_ROW {
  /**
   Row matching the machine type and region, when the table holds one.
   */
  const row = GCLOUD_PRICE_ROWS.find(function samePair(candidate,) {
    return (candidate.machineType === machineType) && (candidate.region === region);
  },);
  return row ?? NO_PRICE_ROW;
}

//endregion Pinned prices and boot disks

//region Judge and wait limits

/**
 Longest one `gcloud` listing command may take before mvm treats it as
 unanswered.

 The probe measured the create at 9.892 s and the delete at 52.171 s
 (`package/mvm/cli/doc/what-the-google-cloud-probe-measured.md`, section `2.
 Startup` and section `4. Price`); a read-only listing is bounded at sixty
 seconds, the same bound the Beam backend gives one listing read.
 */
export const LIST_TIMEOUT_MS = 60_000;

/**
 Longest one `gcloud compute instances delete` may take before mvm treats the
 delete as unconfirmed.

 The probe's delete took 52.171 s on 2026-12-19
 (`package/mvm/cli/doc/what-the-google-cloud-probe-measured.md`, section `4.
 Price`); three times that is 156.513 s, rounded to three minutes.
 */
export const DELETE_TIMEOUT_MS = 180_000;

/**
 How long a destroy keeps reading the listing for a machine its delete was
 accepted for.

 The probe's delete took 52.171 s on 2026-12-19
 (`package/mvm/cli/doc/what-the-google-cloud-probe-measured.md`, section `4.
 Price`); five times that is 260.855 s, rounded up to five minutes, never less
 than the two reads a destroy needs.
 */
export const DESTROY_TIMEOUT_MS = 300_000;

/**
 Delay between two reads of the listing while a destroy waits for a machine and
 its boot disk to leave it.
 */
export const DESTROY_POLL_MS = 1_000;

/**
 How many reads in a row must find the machine and its boot disk gone before a
 destroy calls them gone.
 */
export const SETTLED_GONE_READS = 2;

//endregion Judge and wait limits
