/**
 The provider record store: atomic `creating` and `ready` writes, the exclusive
 claim, reconciliation reads, and the process-owner check.

 A machine made through the virtual provider lives on one of three providers:
 this machine's libvirt, Beam, or Google Cloud. The record under the account's
 `mvm` data folder is the routing hint that lets a follow-up call name the
 virtual provider and still reach the machine, and its atomic writes are what
 make a crash in the middle of a create recoverable: the provider listings stay
 the authority for which machines exist, and a record is only a hint about
 where to look.

 A record with `owner` set to `run` names a machine a `run` or `run-commit` made
 for itself; a later command of that provider ends the machine once the owner
 process has ended and removes the record. Records of machines a person created
 carry no owner and are never ended by that sweep.

 @module
 */

import { join, } from 'node:path';

import { computerMark, } from './computer-mark.ts';
import { ownerProcessIsAlive, } from './process-owner.ts';
import { DEFAULT_RECORD_IO, } from './provider-record-io.ts';
import {
  isProviderRecord,
  NO_PROVIDER_RECORD,
  providerRecordPath,
  providerRecordsDir,
  ProviderRecordExistsError,
  recordText,
  type ProviderRecord,
  type ProviderRecordIo,
  type ProviderRecordIoOverrides,
  type ProviderRecordStore,
} from './provider-record-types.ts';

export * from './provider-record-types.ts';
export { DEFAULT_RECORD_IO, } from './provider-record-io.ts';

//region Constants

/**
 Prefix of a temporary file a crash before its rename may leave, which readers
 ignore and the next write removes.
 */
const TEMP_PREFIX = '.';

/**
 Suffix of a temporary record file.
 */
const TEMP_SUFFIX = '.tmp';

//endregion Constants

//region The store

/**
 Builds a record store over one folder.

 @param dir - folder records live in

 @param overrides - operations replacing the default file and process reads

 @returns the store

 @example
 ```ts
 const store = createProviderRecordStore({ dir: providerRecordsDir() });
 ```
 */
export function createProviderRecordStore({
  dir = providerRecordsDir(),
  overrides = {},
}: {
  readonly dir?: string;
  readonly overrides?: ProviderRecordIoOverrides;
} = {},
): ProviderRecordStore {
  /**
   Operations this store uses.
   */
  const io: ProviderRecordIo = {
    ...DEFAULT_RECORD_IO,
    ...overrides,
  };
  /**
   Removes dot temporary files this name may have left.

   @param name - machine name whose temporary files are removed
   */
  async function removeTemps(name: string,): Promise<void> {
    try {
      /**
       Entries of the record folder.
       */
      const entries = await io.readdir(dir,);
      for (const entry of entries) {
        if (
          entry.startsWith(`${TEMP_PREFIX}${name}.`,)
            && entry.endsWith(TEMP_SUFFIX,)
        ) {
          // oxlint-disable-next-line no-await-in-loop -- one temporary file at a time, each best-effort
          await io.unlink(join(
            dir,
            entry,
          ),);
        }
      }
    }
    catch (error: unknown) {
      if (!(Error.isError(error,) && ('code' in error)
        && (error.code === 'ENOENT'))) {
        throw error;
      }
    }
  }

  /**
   Writes one record through a temporary file and an atomic rename.

   @param claim - whether the final path must be created exclusively first

   @param record - record to write
   */
  async function writeAtomic({
    claim,
    record,
  }: {
    readonly claim: boolean;
    readonly record: ProviderRecord;
  },): Promise<void> {
    await io.mkdir(dir,);
    /**
     Final path of the record.
     */
    const path = providerRecordPath({
      dir,
      name: record.name,
    },);
    /**
     State of this write's claim placeholder.
     */
    const state = { claimed: false, };
    if (claim) {
      try {
        await io.openExclusive(
          path,
          '',
        );
        state.claimed = true;
      }
      catch (error: unknown) {
        throw new ProviderRecordExistsError({
          ...(error === undefined ? {} : { cause: error, }),
          name: record.name,
        },);
      }
    }
    await removeTemps(record.name,);
    /**
     Temporary file beside the final one, named with a leading dot so readers
     ignore it.
     */
    const tempPath = join(
      dir,
      `${TEMP_PREFIX}${record.name}.${record.attempt}.tmp`,
    );
    try {
      await io.writeTemp(
        tempPath,
        recordText(record,),
      );
      await io.rename(
        tempPath,
        path,
      );
      await io.flushDir(dir,);
    }
    catch (error: unknown) {
      try {
        await io.unlink(tempPath,);
      }
      catch (unlinkError: unknown) {
        // The temporary file may not exist, and the write failure is the one to report.
        if (!(Error.isError(unlinkError,)))
          throw unlinkError;
      }
      if (state.claimed) {
        try {
          await io.unlink(path,);
        }
        catch (unlinkError: unknown) {
          // The claim may already have been replaced by the rename, which is the one to report.
          if (!(Error.isError(unlinkError,)))
            throw unlinkError;
        }
      }
      throw error;
    }
  }

  return {
    dir,
    async identity(pid = process.pid,): Promise<{
      readonly pid: number;
      readonly processStart: string;
      readonly processNamespace: string;
      readonly computer: string
    }> {
      if ((pid !== process.pid) && (!io.isAlive(pid,))) {
        throw new Error(
          `process ${String(pid,)} does not exist, so no machine can end with it; --end-with-process needs the number of a running process, and nothing was created`,
        );
      }
      /**
       Start time of the named process, or empty text when the platform has no `/proc`.
       */
      const start = await io.processStartOf(pid,);
      return {
        computer: await computerMark(),
        pid,
        processNamespace: await io.processNamespaceOf(pid,),
        processStart: start.found ? start.start : '',
      };
    },
    async list(): Promise<readonly ProviderRecord[]> {
      try {
        /**
         File names of the record folder.
         */
        const entries = await io.readdir(dir,);
        /**
         Records read from those files.
         */
        const records: ProviderRecord[] = [];
        for (const entry of entries) {
          if (entry.startsWith(TEMP_PREFIX,) || (!entry.endsWith('.json',)))
            continue;
          try {
            /**
             Text of one record file.
             */
            // oxlint-disable-next-line no-await-in-loop -- one record file at a time
            const text = await io.readFile(join(
              dir,
              entry,
            ),);
            /**
             Parsed record value.
             */
            const parsed: unknown = JSON.parse(text,);
            if (isProviderRecord(parsed,)) {
              records.push(parsed,);
            }
          }
          catch (error: unknown) {
            // A corrupt or vanished record is not fatal to cleanup: listings are the authority for machines.
            if (!(Error.isError(error,)))
              throw error;
          }
        }
        return records;
      }
      catch (error: unknown) {
        if (Error.isError(error,) && ('code' in error)
          && ((error.code === 'ENOENT') || (error.code === 'ENOTDIR')))
          return [];
        throw error;
      }
    },
    async ownerIsAlive(record: ProviderRecord,): Promise<boolean> {
      return await ownerProcessIsAlive({
        io,
        pid: record.pid,
        ...(record.processNamespace === undefined ? {} : { processNamespace: record.processNamespace, }),
        processStart: record.processStart,
      },);
    },
    pathOf(name: string,): string {
      return providerRecordPath({
        dir,
        name,
      },);
    },
    async read(name: string,): Promise<ProviderRecord | typeof NO_PROVIDER_RECORD> {
      /**
       Path of the record to read.
       */
      const path = providerRecordPath({
        dir,
        name,
      },);
      try {
        /**
         Text of the record file.
         */
        const text = await io.readFile(path,);
        /**
         Parsed JSON value.
         */
        const parsed: unknown = JSON.parse(text,);
        return isProviderRecord(parsed,) ? parsed : NO_PROVIDER_RECORD;
      }
      catch (error: unknown) {
        if (!(Error.isError(error,)))
          throw error;
        return NO_PROVIDER_RECORD;
      }
    },
    async remove(name: string,): Promise<void> {
      /**
       Path of the record to remove.
       */
      const path = providerRecordPath({
        dir,
        name,
      },);
      try {
        await io.unlink(path,);
      }
      catch (error: unknown) {
        if (Error.isError(error,) && ('code' in error)
          && (error.code === 'ENOENT'))
          return;
        throw error;
      }
      await removeTemps(name,);
    },
    async writeCreating(record: ProviderRecord,): Promise<void> {
      await writeAtomic({
        claim: true,
        record,
      },);
    },
    async writeReplacing(record: ProviderRecord,): Promise<void> {
      await writeAtomic({
        claim: false,
        record,
      },);
    },
  };
}

//endregion The store
