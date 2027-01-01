/**
 Keeping one small record per run, newest records per job bounded and written
 through a hidden temporary file and a rename so a cut-off run leaves no half
 file.

 @module
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { DATA_DIR, } from '../../config.ts';
import { writeCacheFileIntoPlace, } from '../../write-cache-file-into-place.ts';
import type { RunMachineHourlyPrice, } from './machine-facts.ts';
import {
  jobKeyOf,
  type RunJob,
} from './job.ts';
import type { RunUsage, } from './run-usage.ts';
import type { RentalKind, } from '../rental-kind.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Environment variable moving the run-record folder, for tests and throwaway
 homes.
 */
export const RUN_RECORDS_DIR_ENV = 'MVM_RUN_RECORDS_DIR';

/**
 Folder under mvm's data folder holding run records.
 */
export const RUN_RECORDS_FOLDER_NAME = 'run-records';

/**
 Record format version written into each file.
 */
export const RUN_RECORD_VERSION = 1;

/**
 Newest records kept per job; older ones go when a new record is added.
 */
export const RUN_RECORDS_KEPT_PER_JOB = 20;

//endregion Constants

//region Shapes

/**
 One run's saved record.
 */
export type RunRecord = {
  /**
   Record format version.
   */
  readonly version: typeof RUN_RECORD_VERSION;
  /**
   ISO 8601 moment the record was written.
   */
  readonly date: string;
  /**
   Job the run belonged to.
   */
  readonly job: RunJob;
  /**
   Provider that ran the machine.
   */
  readonly provider: string;
  /**
   Whether the machine was a virtual machine or a container.
   */
  readonly kind: 'container' | 'virtual-machine';
  /**
   Whether the machine was rented as spot or on-demand, when it was rented.
   */
  readonly rental?: RentalKind;
  /**
   Size facts the create knew, absent when it knew none.
   */
  readonly size?: {
    readonly vcpus?: number;
    readonly memoryGiB?: number;
    readonly name?: string;
  };
  /**
   Seconds spent on machine setup and guest preparation.
   */
  readonly setupSeconds: number;
  /**
   Seconds the caller's command ran.
   */
  readonly commandSeconds: number;
  /**
   What the run cost at the create's hourly price, absent when no price was known.
   */
  readonly cost?: RunMachineHourlyPrice;
  /**
   What the job used.
   */
  readonly usage: RunUsage;
  /**
   Command exit status the run carried.
   */
  readonly status: number;
};

/**
 One job's record file contents.
 */
type RunRecordFile = {
  readonly version: typeof RUN_RECORD_VERSION;
  readonly job: RunJob;
  readonly records: readonly RunRecord[];
};

//endregion Shapes

//region Store

/**
 The folder run records live in: the environment override when set, else
 `run-records` under mvm's data folder.

 @returns absolute folder path

 @example
 ```ts
 runRecordsDir(); // '~/.local/share/mvm/run-records'
 ```
 */
export function runRecordsDir(): string {
  /**
   Value of the override variable, when it names a folder.
   */
  const override = process.env[RUN_RECORDS_DIR_ENV];
  return ((override === undefined) || (override === ''))
    ? join(
      DATA_DIR,
      RUN_RECORDS_FOLDER_NAME,
    )
    : override;
}

/**
 Whether a value is a job identity with all three string fields.

 @param value - value under test

 @returns whether it is a job identity
 */
function isRunJob(value: unknown,): value is RunJob {
  return ((typeof value) === 'object')
    && (value !== null)
    && ('command' in value)
    && (('packageFolder' in value))
    && (('repository' in value))
    && ((typeof value.command) === 'string')
    && ((typeof value.packageFolder) === 'string')
    && ((typeof value.repository) === 'string');
}

/**
 Whether two job identities name the same repository, package folder and command.

 @param left - one job identity, when present

 @param right - other job identity

 @returns whether all three fields match
 */
function sameJob({
  left,
  right,
}: {
  readonly left?: RunJob;
  readonly right: RunJob;
},): boolean {
  return (left !== undefined)
    && (left.repository === right.repository)
    && (left.packageFolder === right.packageFolder)
    && (left.command === right.command);
}

/**
 Reads one job's existing records, ignoring a missing, unreadable or foreign
 file and keeping only records of the asked job.

 @param path - record file path

 @param job - job the file should belong to

 @returns the existing records, newest first

 @example
 ```ts
 const records = await readRunRecords({ job, path });
 ```
 */
async function readRunRecords({
  job,
  path,
}: {
  readonly job: RunJob;
  readonly path: string;
},): Promise<readonly RunRecord[]> {
  try {
    /**
     Parsed JSON value of the record file.
     */
    const parsed: unknown = JSON.parse(await readFile(
      path,
      'utf8',
    ),);
    if (((typeof parsed) !== 'object') || (parsed === null)
      || (!('records' in parsed))
      || (!(Array.isArray(parsed.records))))
      return [];
    if (('job' in parsed)
      && ((!isRunJob(parsed.job,))
        || (!sameJob({
          left: parsed.job,
          right: job,
        },))))
      return [];
    return (parsed.records as readonly RunRecord[])
      .filter(function isThisJob(record,) {
        if (((typeof record) !== 'object') || (record === null))
          return false;
        if (!('job' in record))
          return true;
        /**
         Recorded job identity, when the field is an object.
         */
        const left = (('job' in record) && isRunJob(record.job,))
          ? record.job
          : undefined;
        return sameJob({
          ...((left === undefined) ? {} : { left, }),
          right: job,
        },);
      },);
  }
  catch (error: unknown) {
    tagged({
      tag: readRunRecords.name,
      l,
    },)
      .debug(`could not read the run records of ${jobKeyOf(job,)}: ${caughtValueText(error,)}`,);
    return [];
  }
}

/**
 Reads one job's records from its file under a records folder, treating a
 missing, unreadable, malformed or foreign file as no history.

 @param dir - folder records live in, defaulting to {@link runRecordsDir}

 @param job - job whose records are wanted

 @returns the job's records, newest first, or an empty list

 @example
 ```ts
 const records = await readRunRecordsForJob({ job });
 ```
 */
export async function readRunRecordsForJob({
  dir = runRecordsDir(),
  job,
}: {
  readonly dir?: string;
  readonly job: RunJob;
},): Promise<readonly RunRecord[]> {
  return await readRunRecords({
    job,
    path: join(
      dir,
      `${jobKeyOf(job,)}.json`,
    ),
  },);
}

/**
 Appends one run record to its job's file, keeping only the newest records and
 publishing the file whole through a rename.

 @param record - the record to save

 @param dir - folder records live in, defaulting to {@link runRecordsDir}

 @returns path the job's file was published under

 @example
 ```ts
 await saveRunRecord({ record });
 ```
 */
export async function saveRunRecord({
  dir = runRecordsDir(),
  record,
}: {
  readonly dir?: string;
  readonly record: RunRecord;
},): Promise<string> {
  /**
   Path of this job's file.
   */
  const path = join(
    dir,
    `${jobKeyOf(record.job,)}.json`,
  );
  /**
   Records already kept for this job.
   */
  const existing = await readRunRecords({
    job: record.job,
    path,
  },);
  /**
   New list with this run first, bounded to the kept count.
   */
  const records = [
    record,
    ...existing,
  ].slice(
    0,
    RUN_RECORDS_KEPT_PER_JOB,
  );
  /**
   Whole file contents written into place.
   */
  const file: RunRecordFile = {
    job: record.job,
    records,
    version: RUN_RECORD_VERSION,
  };
  await writeCacheFileIntoPlace({
    destPath: path,
    write: async function writeRecordFile(temporaryPath,) {
      await writeFile(
        temporaryPath,
        `${JSON.stringify(
          file,
          null,
          2,
        )}\n`,
      );
    },
  },);
  return path;
}

//endregion Store
