/**
 Shared types, constants and path helpers of the provider record.

 @module
 */

import { join, } from 'node:path';

import { DATA_DIR, } from '../config.ts';
import { validateGcloudName, } from './machine-name-rules.ts';
import type { RentalKind, } from './rental-kind.ts';

//region Constants

/**
 Environment variable moving the provider-record folder, for tests and throwaway
 homes.
 */
export const PROVIDER_RECORDS_DIR_ENV = 'MVM_PROVIDER_RECORDS_DIR';

/**
 Current record format version.
 */
export const PROVIDER_RECORD_VERSION = 1;

/**
 Name of the folder under `DATA_DIR` that holds provider records.
 */
export const PROVIDER_RECORDS_FOLDER_NAME = 'provider-records';

//endregion Constants

//region Sentinel values

/**
 Returned when no provider record stands for a name.
 */
export const NO_PROVIDER_RECORD: unique symbol = Symbol('returned when no provider record stands for the name');

//endregion Sentinel values

//region Types

/**
 A host computer the auto chain may make a machine on.
 */
export type HostProviderName = 'hyper-v' | 'utm';

/**
 Provider a machine was made on within the auto chain.
 */
export type ProviderName =
  | 'aws'
    | 'beam'
    | 'beam-container'
    | 'gcloud'
    | 'gcloud-run'
    | 'libvirt'
    | 'podman';

/**
 A place of the auto chain: a cloud or local provider, or a host computer.
 */
export type ChainPlaceName = ProviderName | HostProviderName;

/**
 Every host place of the auto chain.
 */
export const HOST_PROVIDER_NAMES: readonly HostProviderName[] = [
  'hyper-v',
  'utm',
];

/**
 Whether `value` names a host place.

 @param value - candidate place word

 @returns whether it is a {@link HostProviderName}

 @example
 ```ts
 isHostProviderName('utm'); // true
 ```
 */
export function isHostProviderName(value: string,): value is HostProviderName {
  /**
   The same list, typed so that any text can be looked up in it.
   */
  const known: readonly string[] = HOST_PROVIDER_NAMES;
  return known.includes(value,);
}

/**
 Whether `value` names a place of the auto chain, cloud, local or host.

 @param value - candidate place word

 @returns whether it is a {@link ChainPlaceName}

 @example
 ```ts
 isChainPlaceName('beam'); // true
 ```
 */
export function isChainPlaceName(value: string,): value is ChainPlaceName {
  return isProviderName(value,) || isHostProviderName(value,);
}

/**
 Provider a machine record may name, including the rented backends outside the
 auto chain.
 */
export type RecordProviderName =
  | ProviderName
    | 'hetzner'
    | 'ovh'
    | 'hyper-v'
    | 'utm';

/**
 Every provider a machine record may name that belongs to the virtual provider
 chain, in chain order.
 */
export const PROVIDER_NAMES: readonly ProviderName[] = [
  'libvirt',
  'beam',
  'gcloud',
  'aws',
  'podman',
  'beam-container',
  'gcloud-run',
];

/**
 Every provider a machine record may name, in record order.
 */
export const RECORD_PROVIDER_NAMES: readonly RecordProviderName[] = [
  ...PROVIDER_NAMES,
  'hetzner',
  'ovh',
  'hyper-v',
  'utm',
];

/**
 Whether `value` names one of the providers a record may carry.

 @param value - candidate provider word

 @returns whether it is a {@link ProviderName}

 @example
 ```ts
 isProviderName('podman'); // true
 isProviderName('aws'); // true
 ```
 */
export function isProviderName(value: string,): value is ProviderName {
  /**
   The same list, typed so that any text can be looked up in it.
   */
  const known: readonly string[] = PROVIDER_NAMES;
  return known.includes(value,);
}

/**
 Whether `value` names one of the providers a record may carry.

 @param value - candidate provider word

 @returns whether it is a {@link RecordProviderName}

 @example
 ```ts
 isRecordProviderName('hetzner'); // true
 isRecordProviderName('aws'); // true
 ```
 */
export function isRecordProviderName(value: string,): value is RecordProviderName {
  /**
   The same list, typed so that any text can be looked up in it.
   */
  const known: readonly string[] = RECORD_PROVIDER_NAMES;
  return known.includes(value,);
}

/**
 What a record says about the machine it names.
 */
export type ProviderRecordState = 'creating' | 'ready' | 'refused';

/**
 One machine's provider record.
 */
export type ProviderRecord = {
  /**
   Record format version.
   */
  readonly version: number;
  /**
   Machine name without mvm's prefix.
   */
  readonly name: string;
  /**
   Provider holding the machine.
   */
  readonly provider: RecordProviderName;
  /**
   Whether the machine was rented as spot or on-demand, when the backend knows.
   */
  readonly rental?: RentalKind;
  /**
   What owned the machine: present only for a machine a run made for itself,
   which a later command of the same provider ends when its owner is gone.
   */
  readonly owner?: 'run';
  /**
   Computer the record was written on, so a record of another computer is never
   acted on here.
   */
  readonly computer?: string;
  /**
   Worktree words that named the machine, so a listing can say what made it.
   */
  readonly worktree?: string;
  /**
   Account a `run-commit` machine's command ran as: `root` or `ubuntu`.
   */
  readonly commandUser?: string;
  /**
   Whether a create is in progress, finished, or left a refusal note.
   */
  readonly state: ProviderRecordState;
  /**
   Random identifier of one create attempt.
   */
  readonly attempt: string;
  /**
   ISO 8601 timestamp with offset when this record was written.
   */
  readonly createdAt: string;
  /**
   Process that owns this record.
   */
  readonly pid: number;
  /**
   Start time of the owner process, so a reused process number is told apart.
   */
  readonly processStart: string;
  /**
   Process namespace of the owner.
   */
  readonly processNamespace?: string;
  /**
   Compute Engine zone of a Google Cloud machine, when known.
   */
  readonly zone?: string;
  /**
   Compute Engine project of a Google Cloud machine, when known.
   */
  readonly project?: string;
  /**
   Provider's own name for the machine, such as `mvm-<name>`.
   */
  readonly providerName?: string;
  /**
   SSH alias of the host computer a host backend made the machine on.
   */
  readonly host?: string;
  /**
   Sentence written for the owner, such as an all-providers-full refusal.
   */
  readonly note?: string;
};

/**
 What reading one process's start time answered.
 */
export type ProcessStartAnswer =
  | {
    readonly found: true;
    readonly start: string
  }
    | {
      readonly found: false;
      readonly gone: boolean;
    };

/**
 The file and process operations a record store uses.
 */
export type ProviderRecordIo = {
  readonly mkdir: (path: string,) => Promise<void>;
  readonly readFile: (path: string,) => Promise<string>;
  readonly readdir: (path: string,) => Promise<string[]>;
  readonly openExclusive: (
    path: string,
    data: string,
  ) => Promise<void>;
  readonly writeTemp: (
    path: string,
    data: string,
  ) => Promise<void>;
  readonly rename: (
    from: string,
    to: string,
  ) => Promise<void>;
  readonly unlink: (path: string,) => Promise<void>;
  readonly flushDir: (path: string,) => Promise<void>;
  readonly processStartOf: (pid: number,) => Promise<ProcessStartAnswer>;
  readonly processNamespaceOf: (pid: number,) => Promise<string>;
  readonly isAlive: (pid: number,) => boolean;
};

/**
 Optional overrides of one or more file and process operations.
 */
export type ProviderRecordIoOverrides = {
  readonly mkdir?: ProviderRecordIo['mkdir'];
  readonly readFile?: ProviderRecordIo['readFile'];
  readonly readdir?: ProviderRecordIo['readdir'];
  readonly openExclusive?: ProviderRecordIo['openExclusive'];
  readonly writeTemp?: ProviderRecordIo['writeTemp'];
  readonly rename?: ProviderRecordIo['rename'];
  readonly unlink?: ProviderRecordIo['unlink'];
  readonly flushDir?: ProviderRecordIo['flushDir'];
  readonly processStartOf?: ProviderRecordIo['processStartOf'];
  readonly processNamespaceOf?: ProviderRecordIo['processNamespaceOf'];
  readonly isAlive?: ProviderRecordIo['isAlive'];
};

/**
 The provider-record store one folder backs.
 */
export type ProviderRecordStore = {
  readonly dir: string;
  read: (name: string,) => Promise<ProviderRecord | typeof NO_PROVIDER_RECORD>;
  list: () => Promise<readonly ProviderRecord[]>;
  writeCreating: (record: ProviderRecord,) => Promise<void>;
  writeReplacing: (record: ProviderRecord,) => Promise<void>;
  remove: (name: string,) => Promise<void>;
  ownerIsAlive: (record: ProviderRecord,) => Promise<boolean>;
  identity: (pid?: number,) => Promise<{
    readonly pid: number;
    readonly processStart: string;
    readonly processNamespace?: string;
    readonly computer?: string
  }>;
  pathOf: (name: string,) => string;
};

//endregion Types

//region Error

/**
 Raised when another create already claimed a record of the same name.
 */
export class ProviderRecordExistsError extends Error {
  /**
   Machine name the existing record holds.
   */
  readonly recordName: string;

  /**
   @param cause - operating system error that reported the collision
   
   @param name - machine name whose record already exists
   */
  constructor({
    cause,
    name,
  }: {
    readonly cause?: unknown;
    readonly name: string;
  },) {
    super(
      `a provider record already stands for ${name}; another create may be making that machine now`,
      cause === undefined ? undefined : { cause, },
    );
    this.name = 'ProviderRecordExistsError';
    this.recordName = name;
  }
}

//endregion Error

//region Folder and path

/**
 Folder holding provider records now: the override when it names one, otherwise
 `provider-records` under the account's data folder.

 @returns absolute folder path

 @example
 ```ts
 providerRecordsDir(); // '~/.local/share/mvm/provider-records'
 ```
 */
export function providerRecordsDir(): string {
  /**
   Override the environment names, or empty text.
   */
  const override = (process.env[PROVIDER_RECORDS_DIR_ENV] ?? '').trim();
  if (override !== '')
    return override;
  return join(
    DATA_DIR,
    PROVIDER_RECORDS_FOLDER_NAME,
  );
}

/**
 Path of one machine's record, after validating the name so no name can escape
 the folder.

 @param dir - folder records live in

 @param name - machine name without mvm's prefix

 @returns absolute path of the record file

 @throws Error when the name is not a valid machine name

 @example
 ```ts
 providerRecordPath({ dir: '/data/provider-records', name: 'dev-01' });
 ```
 */
export function providerRecordPath({
  dir,
  name,
}: {
  readonly dir: string;
  readonly name: string;
},): string {
  validateGcloudName(name,);
  return join(
    dir,
    `${name}.json`,
  );
}

//endregion Folder and path

//region Reading shapes

/**
 Whether a parsed value has a provider record's shape.

 @param value - parsed JSON value

 @returns whether it is a readable provider record

 @example
 ```ts
 isProviderRecord(value);
 ```
 */
export function isProviderRecord(value: unknown,): value is ProviderRecord {
  if ((typeof value) !== 'object') {
    return false;
  }
  if (value === null) {
    return false;
  }
  if (Array.isArray(value,)) {
    return false;
  }
  if ((!('version' in value))
    || (!('name' in value))
    || (!('provider' in value))
    || (!('state' in value))
    || (!('attempt' in value))
    || (!('createdAt' in value))
    || (!('pid' in value))
    || (!('processStart' in value))) {
    return false;
  }
  if (value.version !== PROVIDER_RECORD_VERSION) {
    return false;
  }
  if ((typeof value.name) !== 'string') {
    return false;
  }
  if (((typeof value.provider) !== 'string') || (!isRecordProviderName(value.provider,))) {
    return false;
  }
  if (('owner' in value) && (value.owner !== 'run')) {
    return false;
  }
  if (('rental' in value) && ((value.rental !== 'spot') && (value.rental !== 'on-demand'))) {
    return false;
  }
  if (('computer' in value) && ((typeof value.computer) !== 'string')) {
    return false;
  }
  if (('processNamespace' in value) && ((typeof value.processNamespace) !== 'string')) {
    return false;
  }
  if (('worktree' in value) && ((typeof value.worktree) !== 'string')) {
    return false;
  }
  if (('commandUser' in value) && ((typeof value.commandUser) !== 'string')) {
    return false;
  }
  if (('host' in value) && ((typeof value.host) !== 'string')) {
    return false;
  }
  if (
    (value.state !== 'creating') && (value.state !== 'ready')
      && (value.state !== 'refused')
  ) {
    return false;
  }
  if ((typeof value.attempt) !== 'string') {
    return false;
  }
  if ((typeof value.createdAt) !== 'string') {
    return false;
  }
  if ((typeof value.pid) !== 'number') {
    return false;
  }
  return (typeof value.processStart) === 'string';
}

/**
 Serializes a record with a trailing newline, dropping absent optional fields.

 @param record - record to serialize

 @returns JSON text

 @example
 ```ts
 const text = recordText(record);
 ```
 */
export function recordText(record: ProviderRecord,): string {
  /**
   Record with optional fields left out when absent.
   */
  const plain: Record<string, unknown> = {
    attempt: record.attempt,
    createdAt: record.createdAt,
    name: record.name,
    pid: record.pid,
    processStart: record.processStart,
    provider: record.provider,
    state: record.state,
    version: record.version,
  };
  if (record.zone !== undefined)
    plain.zone = record.zone;
  if (record.project !== undefined)
    plain.project = record.project;
  if (record.providerName !== undefined)
    plain.providerName = record.providerName;
  if (record.note !== undefined)
    plain.note = record.note;
  if (record.owner !== undefined)
    plain.owner = record.owner;
  if (record.computer !== undefined)
    plain.computer = record.computer;
  if (record.worktree !== undefined)
    plain.worktree = record.worktree;
  if (record.commandUser !== undefined)
    plain.commandUser = record.commandUser;
  if (record.processNamespace !== undefined)
    plain.processNamespace = record.processNamespace;
  if (record.host !== undefined)
    plain.host = record.host;
  if (record.rental !== undefined)
    plain.rental = record.rental;
  return `${JSON.stringify(
    plain,
    null,
    2,
  )}\n`;
}

//endregion Reading shapes
