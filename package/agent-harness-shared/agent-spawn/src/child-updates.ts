/**
 Publish child-session state without exposing a partially written JSON file.
 All replacements run with the current record locked. The initial publication
 uses a hard link so an existing result can never be overwritten by creation.
 */

import { randomUUID, } from 'node:crypto';
import {
  link,
  mkdir,
  open,
  rename,
  unlink,
} from 'node:fs/promises';
import { dirname, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  spawnFiles,
  type SpawnRecord,
} from './child-record.ts';
import { withCurrentChild, } from './current-child.ts';

//region Active state

/**
 Only the calling user may read or change a child's transcript and result.
 */
const PRIVATE_FILE_MODE = 0o600;

/**
 Directory and identifier supplied by the receiving host.
 */
type Location = {
  readonly directory: string;
  readonly spawnId: string;
};

/**
 Publish complete JSON from a unique owner-only file next to the active state.

 @param active - state path in the host directory

 @param initial - reserve a new ID instead of updating the held file

 @param record - complete new state including any previous host fields

 @throws when the record cannot be written or an initial ID is already in use
 */
async function publish({
  active,
  initial,
  record,
}: {
  readonly active: string;
  readonly initial: boolean;
  readonly record: SpawnRecord;
},): Promise<void> {
  /**
   No scanner considers a partially written sibling a JSON record.
   */
  const temp = `${active}.${randomUUID()}.pending`;
  /**
   Session text is private to the caller.
   */
  await using file = await open(
    temp,
    'wx',
    PRIVATE_FILE_MODE,
  );
  /**
   After a rename there is no temporary entry to remove.
   */
  const staged = { present: true, };
  /**
   Only a call that created the temporary may remove it.
   */
  await using cleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      if (!staged.present) return;
      try {
        await unlink(temp,);
      } catch (error) {
        tagged({ tag: publish.name, },)
          .warn(`Cannot remove temporary child state ${temp} (${String(error,)}).`,);
      }
    },
  };
  await file.writeFile(
    JSON.stringify(record,),
    'utf8',
  );
  if (initial) {
    await link(
      temp,
      active,
    );
    return;
  }
  await rename(
    temp,
    active,
  );
  staged.present = false;
}

/**
 Reserve the spawn ID before asking the terminal to launch a child.

 @param directory - host spawns directory

 @param record - unclaimed running state

 @throws when the directory or new state cannot be created

 @example
 ```ts
 await writeInitialChild({ directory, record });
 ```
 */
export async function writeInitialChild({
  directory,
  record,
}: {
  readonly directory: string;
  readonly record: SpawnRecord;
},): Promise<void> {
  /**
   Validate the name before creating any directory.
   */
  const { active, } = spawnFiles({
    directory,
    spawnId: record.spawnId,
  },);
  await mkdir(
    dirname(active,),
    {
      recursive: true,
      mode: 0o700,
    },
  );
  await publish({
    active,
    initial: true,
    record,
  },);
}

/**
 Register only the first matching child session and keep the host's original field names.

 @param location - host directory, spawn ID, child session and transcript

 @throws when an existing record cannot be read or updated

 @example
 ```ts
 await claimChild({ directory, spawnId, sessionId, transcript });
 ```
 */
export async function claimChild(
  location: Location & {
    readonly sessionId: string;
    readonly transcript: string
  },
): Promise<void> {
  /**
   Only a validated path can identify the state to update.
   */
  const { active, } = spawnFiles(location,);
  await withCurrentChild({
    active,
    async work(record,) {
      if ((record.spawnId !== location.spawnId) || (record.sessionId !== '')
        || (record.status !== 'running')
        || (location.sessionId === '')) return;
      /**
       Pi and Claude retain the transcript field each already reads.
       */
      const fields = ('sessionFile' in record)
        ? { sessionFile: location.transcript, }
        : { transcriptPath: location.transcript, };
      await publish({
        active,
        initial: false,
        record: {
          ...record,
          ...fields,
          sessionId: location.sessionId,
        },
      },);
    },
  },);
}

/**
 Save the latest result of the claiming session until the parent consumes it.

 @param location - session and message provided by the host's completion hook

 @throws when the pending result cannot be read or saved

 @example
 ```ts
 await completeChild({ directory, spawnId, sessionId, lastMessage });
 ```
 */
export async function completeChild(
  location: Location & {
    readonly sessionId: string;
    readonly lastMessage: string
  },
): Promise<void> {
  /**
   A consumed record stays absent when an older writer wakes up.
   */
  const { active, } = spawnFiles(location,);
  await withCurrentChild({
    active,
    async work(record,) {
      if ((record.spawnId !== location.spawnId) || (record.sessionId !== location.sessionId)
        || (record.sessionId === '')) return;
      await publish({
        active,
        initial: false,
        record: {
          ...record,
          status: 'stopped',
          lastMessage: location.lastMessage,
        },
      },);
    },
  },);
}

/**
 A failed terminal launch may discard only the original unclaimed state.

 @param location - spawn ID of the failed attempt

 @returns whether this call removed the failed attempt

 @throws when the original record cannot be read or removed

 @example
 ```ts
 await discardUnclaimedChild({ directory, spawnId });
 ```
 */
export async function discardUnclaimedChild(location: Location,): Promise<boolean> {
  /**
   The lock serializes cleanup with a session that might have claimed first.
   */
  const { active, } = spawnFiles(location,);
  /**
   An already delivered record is never reconstructed here.
   */
  const discarded = await withCurrentChild({
    active,
    async work(record,) {
      if ((record.spawnId !== location.spawnId) || (record.sessionId !== '')
        || (record.status !== 'running')) return false;
      await unlink(active,);
      return true;
    },
  },);
  return discarded === true;
}

//endregion Active state
