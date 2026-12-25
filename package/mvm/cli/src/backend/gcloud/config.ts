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
import { DEFAULT_LINUX_DISK_GIB, } from '../size-request.ts';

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

/**
 Environment variable naming the command that runs `ssh`, as a JSON array of
 non-empty strings.
 */
export const GCLOUD_SSH_COMMAND_ENV = 'MVM_GCLOUD_SSH_COMMAND';

/**
 Environment variable naming the command that runs `scp`, as a JSON array of
 non-empty strings.
 */
export const GCLOUD_SCP_COMMAND_ENV = 'MVM_GCLOUD_SCP_COMMAND';

/**
 Environment variable naming the seconds a kept SSH connection stays open with no
 call on it.
 */
export const GCLOUD_CONNECTION_IDLE_ENV = 'MVM_GCLOUD_CONNECTION_IDLE_SECONDS';

/**
 Environment variable naming the milliseconds the `true` that shows a kept
 connection alive may take.
 */
export const GCLOUD_CONNECTION_PROBE_ENV = 'MVM_GCLOUD_CONNECTION_PROBE_MS';

/**
 Seconds a kept SSH connection stays open with no call on it, unless
 {@link GCLOUD_CONNECTION_IDLE_ENV} says otherwise: long enough to carry the
 calls a gate makes in a row, short enough that nothing stays behind.
 */
const DEFAULT_CONNECTION_IDLE_SECONDS = 60;

/**
 The command mvm runs for one OpenSSH program: the executable and any leading
 arguments.

 @param variable - environment variable that may name the command

 @param program - program run when the variable is unset or empty

 @returns executable followed by its leading arguments

 @throws {@link ToolCommandConfigError} when the variable is not a JSON array of non-empty strings

 @example
 ```ts
 gcloudOpenSshCommand({ variable: GCLOUD_SSH_COMMAND_ENV, program: 'ssh' }); // ['ssh']
 ```
 */
export function gcloudOpenSshCommand({
  variable,
  program,
}: {
  readonly variable: string;
  readonly program: 'scp' | 'ssh';
},): readonly [
  string,
  ...string[],
] {
  /**
   Value of the variable, empty text when unset.
   */
  const value = process.env[variable] ?? '';
  if (value === '') {
    return [program,];
  }
  return parseToolCommand({
    example: JSON.stringify([program,],),
    value,
    variable,
  },);
}

/**
 Seconds a kept SSH connection stays open with no call on it, from
 {@link GCLOUD_CONNECTION_IDLE_ENV} or the default.

 @returns the seconds

 @throws Error when the variable is not a whole number above zero

 @example
 ```ts
 gcloudConnectionIdleSeconds(); // 60
 ```
 */
export function gcloudConnectionIdleSeconds(): number {
  /**
   Value of the variable, empty text when unset.
   */
  const value = process.env[GCLOUD_CONNECTION_IDLE_ENV] ?? '';
  if (value === '')
    return DEFAULT_CONNECTION_IDLE_SECONDS;
  /**
   The number the variable names.
   */
  const seconds = Number(value,);
  if ((!Number.isInteger(seconds,)) || (seconds <= 0)) {
    throw new Error(`${GCLOUD_CONNECTION_IDLE_ENV} must be a whole number of seconds above zero`,);
  }
  return seconds;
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
 Boot disk size in gibibytes of a created machine, the same as this host's
 default.
 */
export const GCLOUD_BOOT_DISK_SIZE_GB: number = DEFAULT_LINUX_DISK_GIB;

/**
 Size in gibibytes of the disk a `run-commit` job prepares and keeps as a
 template. A kept disk is billed for as long as it stands, so it stays at the size
 such jobs have run with.
 */
export const GCLOUD_RUN_COMMIT_DISK_SIZE_GB = 20;

/**
 Default public image family booted when `--image` names none.
 */
export const GCLOUD_DEFAULT_IMAGE_FAMILY = 'ubuntu-2404-lts-amd64';

/**
 Project publishing {@link GCLOUD_DEFAULT_IMAGE_FAMILY}.
 */
export const GCLOUD_DEFAULT_IMAGE_PROJECT = 'ubuntu-os-cloud';

/**
 Image name asking for the plain default family and no stored dev-tools image,
 so that create starts no bake either.
 */
export const GCLOUD_PLAIN_IMAGE_NAME: string = 'ubuntu-plain';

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
 Machine families whose Compute Engine boot disk must be Hyperdisk Balanced.

 The N4 family refuses a `pd-balanced` boot disk, measured on 2026-12-19
 (`doc/troubleshooting/compute-engine-n4-machines-refuse-a-pd-balanced-boot-disk.md`):
 Compute Engine answered `pd-balanced disk type cannot be used by n4-highcpu-4
 machine type`, and `hyperdisk-balanced` worked. Google's Hyperdisk machine
 series table names the N4, C4 and C4A families as Hyperdisk-only and allows
 C3 either way, while N2 and E2 take Persistent Disk for a boot disk; the
 first entry of that reading is the measured refusal, the rest rest on the
 published Hyperdisk series table read on 2026-12-19. A live run on 2026-12-20
 then answered `pd-balanced disk type cannot be used by n4a-highcpu-1 machine
 type`; the C4D, C4N, N4A and N4D fourth-generation families join the list from
 Google's general-purpose machine-series table.
 */
const HYPERDISK_BOOT_DISK_FAMILIES: ReadonlySet<string> = new Set([
  'c3',
  'c4',
  'c4a',
  'c4d',
  'c4n',
  'n4',
  'n4a',
  'n4d',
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
 Whether a machine type can boot from a disk that stands already, such as the kept disk of `run-commit`.

 Compute Engine answered `hyperdisk-balanced disk type cannot be used by n2-standard-4 machine type` on 2026-12-24, when a
 full C3 quota had made `run-commit` offer its kept disk to an N2 machine. C3 boots from either type.

 @param diskType - disk type as the listing names it, empty when the listing named none

 @param machineType - Compute Engine machine type name

 @returns whether the type fits, and true for a disk whose type is not known, so that Compute Engine decides

 @example
 ```ts
 machineTypeBootsFromDiskType({ diskType: 'hyperdisk-balanced', machineType: 'n2-standard-4' }); // false
 ```
 */
export function machineTypeBootsFromDiskType({
  diskType,
  machineType,
}: {
  readonly diskType: string;
  readonly machineType: string;
},): boolean {
  return (diskType === '')
    || (diskType === bootDiskTypeForMachineType(machineType,))
    || ((diskType === 'pd-balanced') && machineType.startsWith('c3-',));
}

/**
 One price row read from Google Cloud's own price list: a machine type in one
 region, what it holds, its spot and standard rates when the list carries them,
 the date the list was read and the boot disk type it accepts.

 @example
 ```ts
 const row: GcloudPriceRow = {
   bootDiskType: 'hyperdisk-balanced',
   machineType: 'n4-highcpu-4',
   memoryGiB: 8,
   priceStatus: 'current',
   readOn: '2026-12-19',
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
   Spot price in USD per hour, excluding tax, when the price list carries it.
   */
  readonly spotUsdPerHour?: number;
  /**
   Standard on-demand price in USD per hour, when the price list carries it.
   */
  readonly standardUsdPerHour?: number;
  /**
   Whether the row came from a current or a stale dated price list.
   */
  readonly priceStatus: 'current' | 'stale';
  /**
   Calendar day the price list was read, as `YYYY-MM-DD`.
   */
  readonly readOn: string;
  /**
   Why a stale price list was used, absent when current.
   */
  readonly priceReason?: string;
  /**
   Boot disk type the machine type accepts.
   */
  readonly bootDiskType: GcloudBootDiskType;
};

/**
 Sentinel returned when the Google Cloud price list holds no row for a machine
 type in a region.
 */
export const NO_PRICE_ROW: unique symbol = Symbol('answers when the Google Cloud catalog lists no hourly rate for one machine type and region');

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
 Environment variable overriding {@link LIST_TIMEOUT_MS}, in milliseconds, for
 a test that cannot wait a real minute; invalid or non-positive values keep the
 default.
 */
export const LIST_TIMEOUT_ENV = 'MVM_GCLOUD_LIST_TIMEOUT_MS';

/**
 Reads the deadline of one listing command from {@link LIST_TIMEOUT_ENV} or
 {@link LIST_TIMEOUT_MS}.

 @returns milliseconds

 @example
 ```ts
 gcloudListTimeoutMs(); // 60_000 without the variable
 ```
 */
export function gcloudListTimeoutMs(): number {
  /**
   Milliseconds the variable holds, or NaN when it holds anything else.
   */
  const configured = Math.trunc(Number(process.env[LIST_TIMEOUT_ENV] ?? '',),);
  return ((Number.isFinite(configured,)) && (configured > 0))
    ? configured
    : LIST_TIMEOUT_MS;
}

/**
 Longest one `gcloud compute machine-types list` may take, a bound of its own
 because it is the one listing that grows with every type of every zone.

 On 2026-12-25 the listing of 130 zones took 50.7 s and printed 22,479,386 bytes
 with every field, at a one-minute load average of 121 to 127 (`gcloud` 596.0.1),
 under ten seconds short of {@link LIST_TIMEOUT_MS}, which the night before had
 ended it three times (issue 7302). Three times that measurement, rounded to
 three minutes.
 */
export const MACHINE_TYPES_LIST_TIMEOUT_MS = 180_000;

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
 Environment variable overriding {@link DESTROY_POLL_MS}, in milliseconds, for a
 caller that needs the listing read sooner; invalid or non-positive values keep
 the default.
 */
export const DESTROY_POLL_ENV = 'MVM_GCLOUD_DESTROY_POLL_MS';

/**
 Reads the delay between listing reads while a destroy waits.

 @returns milliseconds from {@link DESTROY_POLL_ENV}, or {@link DESTROY_POLL_MS}
 when unset or unusable

 @example
 ```ts
 gcloudDestroyPollMs(); // 1_000 without the variable
 ```
 */
export function gcloudDestroyPollMs(): number {
  /**
   Whole number of milliseconds the variable holds, or NaN when it holds anything else.
   */
  const configured = Math.trunc(Number(
    process.env[DESTROY_POLL_ENV]
      ?? '',
  ),);
  return ((Number.isFinite(configured,)) && (configured > 0))
    ? configured
    : DESTROY_POLL_MS;
}

/**
 How many reads in a row must find the machine and its boot disk gone before a
 destroy calls them gone.
 */
export const SETTLED_GONE_READS = 2;

//endregion Judge and wait limits
