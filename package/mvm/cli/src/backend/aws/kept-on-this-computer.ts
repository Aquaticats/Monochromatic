/**
 What the AWS backend keeps on this computer: the SSH keypair it reaches its
 machines with, their host keys, one record for each machine it makes, and the
 regions where it made Amazon's default network.

 The private half of the key stays here and is copied into no machine. A record
 holds no account number and no address.

 @module
 */

import {
  access,
  mkdir,
  readdir,
  readFile,
  rename,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import { DATA_DIR, } from '../../config.ts';
import { spawn, } from '../../spawn.ts';
import { AWS_DATA_DIR_ENV, } from './machine-settings.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Folder

/**
 The folder this backend keeps its files in.

 @returns `MVM_AWS_DATA_DIR`, or `aws` under mvm's data folder

 @example
 ```ts
 awsDataDir(); // '<data dir>/aws'
 ```
 */
export function awsDataDir(): string {
  /**
   Override from the environment.
   */
  const override = process.env[AWS_DATA_DIR_ENV] ?? '';
  return (override === '')
    ? join(
      DATA_DIR,
      'aws',
    )
    : override;
}

/**
 @returns path of the private key

 @example
 ```ts
 awsPrivateKeyPath(); // '<data dir>/aws/id_ed25519'
 ```
 */
export function awsPrivateKeyPath(): string {
  return join(
    awsDataDir(),
    'id_ed25519',
  );
}

/**
 @returns path of the file holding the host keys of the machines

 @example
 ```ts
 awsKnownHostsPath(); // '<data dir>/aws/known_hosts'
 ```
 */
export function awsKnownHostsPath(): string {
  return join(
    awsDataDir(),
    'known_hosts',
  );
}

/**
 Whether an error says a file is not there.

 @param error - caught value

 @returns whether it is ENOENT
 */
function isAbsent(error: unknown,): boolean {
  return Error.isError(error,) && ('code' in error)
    && (error.code === 'ENOENT');
}

/**
 Makes the keypair when there is none, and reads its public half.

 @returns the public key line

 @throws {@link ExecutableNotFoundError} when `ssh-keygen` cannot be started

 @example
 ```ts
 const publicKey = await readAwsPublicKey();
 ```
 */
export async function readAwsPublicKey(): Promise<string> {
  try {
    await access(awsPrivateKeyPath(),);
  }
  catch (error: unknown) {
    if (!isAbsent(error,))
      throw error;
    await mkdir(
      awsDataDir(),
      { recursive: true, },
    );
    await spawn({
      args: [
        '-t',
        'ed25519',
        '-f',
        awsPrivateKeyPath(),
        '-N',
        '',
        '-C',
        'mvm',
        '-q',
      ],
      command: 'ssh-keygen',
      notFoundRemedy: 'The aws backend needs an OpenSSH client (`ssh-keygen`) on PATH.',
    },);
  }
  return (await readFile(
    `${awsPrivateKeyPath()}.pub`,
    'utf8',
  )).trim();
}

//endregion Folder

//region Records

/**
 What this computer keeps about one machine it asked for.

 @example
 ```ts
 const record: AwsMachineRecord = { endsAt: '2026-12-26T00:00:00Z', instanceId: 'i-0', name: 'dev', region: 'us-east-1' };
 ```
 */
export type AwsMachineRecord = {
  readonly name: string;
  /**
   Region the last request went to, or empty text before the first request.
   */
  readonly region: string;
  /**
   When the machine is set to end.
   */
  readonly endsAt: string;
  /**
   Process making the machine, absent once the create has ended.
   */
  readonly makerProcess?: number;
  readonly instanceId?: string;
  readonly zone?: string;
  readonly memoryGiB?: number;
  /**
   Market the machine was rented from, so a run can tell a spot machine taken
   back from any other machine that ended.
   */
  readonly market?: 'on-demand' | 'spot';
  /**
   Name of the schedule that deletes the machine at its time.
   */
  readonly scheduleName?: string;
};

/**
 Folder of the records.

 @returns its path
 */
function recordFolder(): string {
  return join(
    awsDataDir(),
    'machines',
  );
}

/**
 File of one machine's record.

 @param name - machine name, already validated

 @returns its path
 */
function recordPath(name: string,): string {
  return join(
    recordFolder(),
    `${name}.json`,
  );
}

/**
 Whether a parsed value is a record.

 @param value - parsed JSON value

 @returns whether it names a machine, a region and an end
 */
function isMachineRecord(value: unknown,): value is AwsMachineRecord {
  return isRecord(value,) && ((typeof value.name) === 'string')
    && ((typeof value.region) === 'string')
    && ((typeof value.endsAt) === 'string');
}

/**
 Sentinel for a name this computer keeps no record of.
 */
export const NO_AWS_RECORD: unique symbol = Symbol('returned when this computer keeps no record of an AWS machine');

/**
 Reads one machine's record.

 @param name - machine name

 @returns the record, or {@link NO_AWS_RECORD}

 @throws Error when the file is there and holds no record

 @example
 ```ts
 const record = await readAwsRecord('dev');
 ```
 */
export async function readAwsRecord(name: string,): Promise<AwsMachineRecord | typeof NO_AWS_RECORD> {
  try {
    /**
     The file's parsed text.
     */
    const parsed: unknown = JSON.parse(await readFile(
      recordPath(name,),
      'utf8',
    ),);
    if (!isMachineRecord(parsed,))
      throw new Error(`${recordPath(name,)} holds no record of a machine; remove it by hand`,);
    return parsed;
  }
  catch (error: unknown) {
    if (isAbsent(error,))
      return NO_AWS_RECORD;
    throw error;
  }
}

/**
 Writes one machine's record, replacing the one there, in one step a reader
 sees whole.

 @param record - record to keep

 @example
 ```ts
 await writeAwsRecord({ endsAt, name: 'dev', region: 'us-east-1' });
 ```
 */
export async function writeAwsRecord(record: AwsMachineRecord,): Promise<void> {
  await mkdir(
    recordFolder(),
    { recursive: true, },
  );
  /**
   File written first, then moved over the record.
   */
  const staged = `${recordPath(record.name,)}.${String(process.pid,)}`;
  await writeFile(
    staged,
    JSON.stringify(record,),
  );
  await rename(
    staged,
    recordPath(record.name,),
  );
}

/**
 Writes the first record of a name, only where none stands.

 @param record - record to keep

 @returns whether it was written; false means another one stands

 @example
 ```ts
 const claimed = await claimAwsRecord({ endsAt, makerProcess: process.pid, name: 'dev', region: '' });
 ```
 */
export async function claimAwsRecord(record: AwsMachineRecord,): Promise<boolean> {
  await mkdir(
    recordFolder(),
    { recursive: true, },
  );
  try {
    await writeFile(
      recordPath(record.name,),
      JSON.stringify(record,),
      { flag: 'wx', },
    );
    return true;
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'EEXIST'))
      return false;
    throw error;
  }
}

/**
 Forgets one machine.

 @param name - machine name

 @example
 ```ts
 await removeAwsRecord('dev');
 ```
 */
export async function removeAwsRecord(name: string,): Promise<void> {
  await rm(
    recordPath(name,),
    { force: true, },
  );
}

/**
 Names of the machines this computer keeps a record of.

 @returns the names, sorted

 @example
 ```ts
 const names = await awsRecordNames();
 ```
 */
export async function awsRecordNames(): Promise<readonly string[]> {
  try {
    return (await readdir(recordFolder(),))
      .filter(function isRecordFile(file,) {
        return file.endsWith('.json',);
      },)
      .map(function nameOf(file,) {
        return file.slice(
          0,
          -'.json'.length,
        );
      },)
      .toSorted();
  }
  catch (error: unknown) {
    if (isAbsent(error,))
      return [];
    throw error;
  }
}

/**
 Whether the create that wrote a record is still at work.

 @param record - a record

 @returns whether its maker's process runs

 @example
 ```ts
 makerRuns({ endsAt, name: 'dev', region: '' }); // false
 ```
 */
export function makerRuns(record: AwsMachineRecord,): boolean {
  if (record.makerProcess === undefined)
    return false;
  try {
    // Signal 0 is sent to nothing: the call only says whether the process is there.
    process.kill(
      record.makerProcess,
      0,
    );
    return true;
  }
  catch (error: unknown) {
    l.debug(`process ${String(record.makerProcess,)} is gone: ${Error.isError(error,) ? error.name : 'no answer'}`,);
    return false;
  }
}

//endregion Records

//region Default networks

/**
 Folder holding one empty file for each region where mvm made Amazon's default
 network, which carries no tag that would say so.

 @returns its path
 */
function defaultNetworkFolder(): string {
  return join(
    awsDataDir(),
    'default-networks-made',
  );
}

/**
 Notes that mvm made the default network of a region.

 @param region - region

 @example
 ```ts
 await noteDefaultNetworkMade('us-east-2');
 ```
 */
export async function noteDefaultNetworkMade(region: string,): Promise<void> {
  await mkdir(
    defaultNetworkFolder(),
    { recursive: true, },
  );
  await writeFile(
    join(
      defaultNetworkFolder(),
      region,
    ),
    '',
  );
}

/**
 The regions whose default network mvm made from this computer.

 @returns their names, sorted

 @example
 ```ts
 const regions = await defaultNetworksMade();
 ```
 */
export async function defaultNetworksMade(): Promise<readonly string[]> {
  try {
    return (await readdir(defaultNetworkFolder(),)).toSorted();
  }
  catch (error: unknown) {
    if (isAbsent(error,))
      return [];
    throw error;
  }
}

//endregion Default networks
