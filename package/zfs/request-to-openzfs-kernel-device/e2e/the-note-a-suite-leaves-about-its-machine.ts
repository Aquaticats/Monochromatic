// The note a suite leaves about each machine it rents, in the same store and shape `mvm` itself writes and sweeps.
//
// What:  writes one run-owned provider record under `mvm`'s provider-record folder before a suite's guest is asked
//        for, marks it ready once the provider answered, adopts the record `mvm --backend auto create` wrote, and
//        removes the record only after the destroy confirmed the machine gone.
// Why the same note: `mvm` already ends every run-owned machine whose owner process has ended, on the next command of
//        that provider (`package/mvm/cli/src/backend/run-owned-machines.ts`, `workOnEndedRunMachines`), and the
//        `run-commit` path already writes exactly this record before its create and removes it after its destroy
//        (`ownedRunRecordPort` in the same file). A killed suite needs no sweep of its own: its notes stay, and
//        `mvm` ends the machines. This module writes only the record fields `isProviderRecord` and `recordText`
//        accept (`package/mvm/cli/src/backend/provider-record-types.ts`).
// Why the owner may be another process: the suite runs each create and destroy as a child program, and a child ends
//        when its step returns; the note must name the long-lived suite process, or `mvm` would sweep a live guest
//        the moment the child exits. The suite hands its own process identity to its children in
//        `ZFS_SUITE_OWNER_IDENTITY`.

import { randomUUID, } from 'node:crypto';
import {
  mkdir,
  open,
  readFile,
  rename,
  unlink,
  writeFile,
} from 'node:fs/promises';
import { homedir, hostname, } from 'node:os';
import { dirname, join, } from 'node:path';

import type { GuestBackendKind, } from './guest-backend.ts';

//region Constants

/**
 Environment variable naming the provider-record folder, at `mvm`'s own name for it
 (`PROVIDER_RECORDS_DIR_ENV` in `package/mvm/cli/src/backend/provider-record-types.ts`).
 */
export const PROVIDER_RECORDS_DIR_ENV = 'MVM_PROVIDER_RECORDS_DIR';

/**
 Environment variable through which the suite hands its own process identity to its child steps.
 */
export const SUITE_OWNER_IDENTITY_ENV = 'ZFS_SUITE_OWNER_IDENTITY';

/**
 Record format version `mvm` reads (`PROVIDER_RECORD_VERSION`).
 */
const PROVIDER_RECORD_VERSION = 1;

/**
 Index of the start field in `/proc/<pid>/stat` after the parenthesized name, as `mvm` reads it
 (`PROCESS_START_FIELD_INDEX` in `package/mvm/cli/src/backend/provider-record-io.ts`).
 */
const PROCESS_START_FIELD_INDEX = 19;

/**
 Backends whose machines a suite may rent and whose names a provider record may carry.
 `auto` is not one of them: `mvm` records the concrete provider it landed on.
 */
export type NotedProvider = Exclude<GuestBackendKind, 'auto'>;

/**
 What a provider record says about a machine.
 */
export type NoteState = 'creating' | 'ready';

//endregion Constants

//region Identity and folder

/**
 The process identity `mvm`'s sweep compares against a live process: the process number and its start field.
 */
export type OwnerIdentity = {
  readonly pid: number;
  readonly processStart: string;
};

/**
 Reads one process's start field from `/proc/<pid>/stat`, or empty text where it cannot be read.

 @param pid - process number to read

 @returns the start field, or empty text
 */
async function processStartOf(pid: number,): Promise<string> {
  try {
    /**
     The stat line of the process.
     */
    const text = await readFile(
      `/proc/${String(pid,)}/stat`,
      'utf8',
    );
    /**
     Offset after the parenthesized process name.
     */
    const close = text.lastIndexOf(')',);
    if (close === (-1))
      return '';
    return text.slice(close + 2,)
      .trim()
      .split(' ',)
      .at(PROCESS_START_FIELD_INDEX,)
      ?? '';
  }
  catch {
    return '';
  }
}

/**
 This computer's stable mark, as `mvm` computes it (`computerMark` in `package/mvm/cli/src/backend/computer-mark.ts`).

 @returns the mark
 */
async function computerMark(): Promise<string> {
  try {
    /**
     Trimmed text of `/etc/machine-id`.
     */
    const id = (await readFile(
      '/etc/machine-id',
      'utf8',
    ))
      .trim();
    if (id !== '')
      return id;
  }
  catch {
    // Without a machine id the host name stands for this computer, as mvm does.
  }
  return hostname();
}

/**
 The process identity the notes of this run name as their owner: the suite's own when it handed one to this child,
 otherwise this process.

 @returns the owner's process number and start field

 @example
 ```ts
 await ownerIdentity();
 ```
 */
export async function ownerIdentity(): Promise<OwnerIdentity> {
  /**
   The identity the suite handed down, or empty text.
   */
  const handed = (process.env[SUITE_OWNER_IDENTITY_ENV] ?? '').trim();
  if (handed !== '') {
    /**
     The parsed identity, when the suite wrote one.
     */
    const parsed: unknown = JSON.parse(handed,);
    if (((typeof parsed) === 'object') && (parsed !== null)
      && ('pid' in parsed) && ('processStart' in parsed)
      && ((typeof parsed.pid) === 'number') && ((typeof parsed.processStart) === 'string')) {
      return {
        pid: parsed.pid,
        processStart: parsed.processStart,
      };
    }
  }
  return {
    pid: process.pid,
    processStart: await processStartOf(process.pid,),
  };
}

/**
 The folder `mvm` keeps provider records in, from `MVM_PROVIDER_RECORDS_DIR` or the account's data folder.

 @returns the absolute folder path
 */
export function providerRecordFolder(): string {
  /**
   The folder the environment names, or empty text.
   */
  const override = (process.env[PROVIDER_RECORDS_DIR_ENV] ?? '').trim();
  if (override !== '')
    return override;
  return join(
    homedir(),
    '.local',
    'share',
    'mvm',
    'provider-records',
  );
}

/**
 One machine's record path, checked so a name cannot leave the folder.

 @param name - machine name without `mvm`'s prefix

 @returns the file path
 *
 * @throws Error when the name holds a path separator or is empty
 */
function recordPathOf(name: string,): string {
  if ((name === '') || name.includes('/',) || name.includes('\\',) || name.includes('..',))
    throw new Error(`'${name}' is no machine name a provider record can stand for`,);
  return join(
    providerRecordFolder(),
    `${name}.json`,
  );
}

//endregion Identity and folder

//region Reading and writing a note

/**
 The record `mvm` reads, as far as this module writes it.
 */
type ProviderRecord = {
  readonly attempt: string;
  readonly computer: string;
  readonly createdAt: string;
  readonly name: string;
  readonly owner: 'run';
  readonly pid: number;
  readonly processStart: string;
  readonly provider: NotedProvider;
  readonly providerName: string;
  readonly state: NoteState;
  readonly version: number;
};

/**
 A timestamp in ISO 8601 with the local offset, as `isoWithOffset` in `mvm` writes it.

 @param date - the moment

 @returns the text
 */
function isoWithOffset(date: Date,): string {
  /**
   Offset of local time from UTC, in minutes.
   */
  const offset = -date.getTimezoneOffset();
  /**
   Sign of that offset.
   */
  const sign = offset >= 0 ? '+' : '-';
  /**
   Hours of that offset, padded.
   */
  const hours = String(Math.floor(Math.abs(offset,) / 60,),)
    .padStart(
      2,
      '0',
    );
  /**
   Minutes of that offset, padded.
   */
  const minutes = String(Math.abs(offset,) % 60,)
    .padStart(
      2,
      '0',
    );
  return date.toISOString()
    .slice(
      0,
      19,
    )
    + `${sign}${hours}:${minutes}`;
}

/**
 Writes one record atomically, excluding an existing file when `claim` is set.

 @param path - the record file

 @param record - the record

 @param claim - whether an existing record must refuse the write

 @throws Error when a claimed record already stands or the write fails
 */
async function writeRecord({
  path,
  record,
  claim,
}: {
  readonly path: string;
  readonly record: ProviderRecord;
  readonly claim: boolean;
},): Promise<void> {
  await mkdir(
    dirname(path,),
    { recursive: true, },
  );
  /**
   The record's text, as `recordText` of `mvm` writes it.
   */
  const text = `${JSON.stringify(
    record,
    null,
    2,
  )}\n`;
  if (claim) {
    /**
     The exclusively opened record file.
     */
    const handle = await open(
      path,
      'wx',
    );
    try {
      await handle.writeFile(
        text,
        'utf8',
      );
    }
    finally {
      await handle.close();
    }
    return;
  }
  /**
   Temporary file this replacement writes before its rename.
   */
  const temporary = `${path}.${String(process.pid,)}.tmp`;
  await writeFile(
    temporary,
    text,
    'utf8',
  );
  await rename(
    temporary,
    path,
  );
}

/**
 The note of one machine as far as writing or adopting it needs.

 @param input - machine name, concrete provider, state and owner identity

 @returns the record written

 @example
 ```ts
 await writeCreatingRunOwnedNote({ name: 'suite-part-1', provider: 'gcloud', owner: await ownerIdentity() });
 ```
 */
export async function writeCreatingRunOwnedNote({
  name,
  provider,
  owner,
}: {
  readonly name: string;
  readonly provider: NotedProvider;
  readonly owner: OwnerIdentity;
},): Promise<void> {
  await writeRecord({
    // Replacing a stale note of the same name is safe: the create step refuses a name a listing still holds, and a
    // note is a hint for mvm's sweep, never the authority on whether a machine stands.
    claim: false,
    path: recordPathOf(name,),
    record: {
      attempt: randomUUID(),
      computer: await computerMark(),
      createdAt: isoWithOffset(new Date(),),
      name,
      owner: 'run',
      pid: owner.pid,
      processStart: owner.processStart,
      provider,
      providerName: `mvm-${name}`,
      state: 'creating',
      version: PROVIDER_RECORD_VERSION,
    },
  },);
}

/**
 Marks this machine's note ready once the provider answered.

 @param input - machine name and the provider that took it

 @throws Error when no readable note stands for the machine
 */
export async function markRunOwnedNoteReady({
  name,
  provider,
}: {
  readonly name: string;
  readonly provider: NotedProvider;
},): Promise<void> {
  /**
   The note as it stands.
   */
  const existing = await readNoteOf(name,);
  if (existing === undefined)
    return;
  await writeRecord({
    claim: false,
    path: recordPathOf(name,),
    record: {
      ...existing,
      provider,
      state: 'ready',
    },
  },);
}

/**
 Reads one note, or nothing when none stands or it is unreadable.

 @param name - machine name

 @returns the parsed note, or undefined
 */
async function readNoteOf(name: string,): Promise<ProviderRecord | undefined> {
  try {
    /**
     Parsed record text.
     */
    const parsed: unknown = JSON.parse(await readFile(
      recordPathOf(name,),
      'utf8',
    ),);
    if (!isReadableNote(parsed))
      return undefined;
    return parsed;
  }
  catch {
    return undefined;
  }
}

/**
 Adopts the record `mvm --backend auto create` wrote for this name, rewriting it as run-owned so `mvm`'s sweep
 ends the machine when the suite's process has ended.

 @param input - machine name and owner identity

 @returns whether a record was adopted
 */
export async function adoptMachineNoteAsRunOwned({
  name,
  owner,
}: {
  readonly name: string;
  readonly owner: OwnerIdentity;
},): Promise<boolean> {
  /**
   The record `mvm` wrote, when it wrote one.
   */
  const existing = await readNoteOf(name,);
  if (existing === undefined)
    return false;
  await writeRecord({
    claim: false,
    path: recordPathOf(name,),
    record: {
      ...existing,
      computer: existing.computer ?? await computerMark(),
      owner: 'run',
      pid: owner.pid,
      processStart: owner.processStart,
    },
  },);
  return true;
}

/**
 Removes this machine's note, after the destroy confirmed the machine gone.

 @param name - machine name
 */
export async function removeRunOwnedNote({ name, }: { readonly name: string },): Promise<void> {
  try {
    await unlink(recordPathOf(name,),);
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error) && (error.code === 'ENOENT'))
      return;
    throw error;
  }
}

/**
 Whether a parsed value is a record this module can read back as a note.

 @param value - the parsed JSON value

 @returns whether it holds the fields the note reader uses
 */
function isReadableNote(value: unknown,): value is ProviderRecord {
  return ((typeof value) === 'object') && (value !== null)
    && ('attempt' in value) && ((typeof value.attempt) === 'string')
    && ('createdAt' in value) && ((typeof value.createdAt) === 'string')
    && ('name' in value) && ((typeof value.name) === 'string')
    && ('owner' in value) && (value.owner === 'run')
    && ('pid' in value) && ((typeof value.pid) === 'number')
    && ('processStart' in value) && ((typeof value.processStart) === 'string')
    && ('provider' in value) && ((typeof value.provider) === 'string')
    && ('providerName' in value) && ((typeof value.providerName) === 'string')
    && ('state' in value) && ((value.state === 'creating') || (value.state === 'ready'))
    && ('version' in value) && ((typeof value.version) === 'number')
    && ('computer' in value) && ((typeof value.computer) === 'string');
}

//endregion Reading and writing a note
