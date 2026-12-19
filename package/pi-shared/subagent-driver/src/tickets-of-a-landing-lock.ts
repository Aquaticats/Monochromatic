/**
 The waiting line around the landing lock: numbered ticket directories under a sibling of the lock directory, each naming
 the process that owns it in the same owner file shape the lock uses.

 The oldest live ticket is the only waiter allowed to make the lock. A ticket whose owner process is gone is stale and is
 renamed aside before removal, the same way a stale lock directory is.
 */

import {
  mkdir,
  readdir,
  readFile,
  rename,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';

//region Constants

/**
 The name of the file inside a lock or ticket directory that names the process owning it.
 */
const OWNER_FILE_NAME = 'owner.json';

/**
 The suffix of the folder beside the lock directory that holds the waiters' ticket directories.
 */
const TICKETS_FOLDER_SUFFIX = '.tickets';

/**
 The first number a waiter tries for its ticket.
 */
const FIRST_TICKET_SEQUENCE = 1;

/**
 How old a lock or ticket directory with no owner file may be before it is taken as one a killed process left between making
 the directory and writing its owner.
 */
const OWNERLESS_STALE_MILLISECONDS = 60_000;

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 The code a directory or path that is already there gives.
 */
export const EXISTING_PATH_CODE = 'EEXIST';

/**
 The code a path that is not a directory gives.
 */
const NOT_A_DIRECTORY_CODE = 'ENOTDIR';

//endregion Constants

/**
 One waiter's ticket, named by the increasing number that gives its place in the line.
 */
export type LandingLockTicket = {
  /**
   The ticket directory this waiter made.
   */
  readonly folder: string;

  /**
   The increasing number that orders this ticket among the others.
   */
  readonly sequence: number;
};

/**
 The folder of the tickets waiters take in arrival order, beside the lock directory.

 @param lockFolder - the lock directory its tickets sit beside

 @returns the tickets folder's path

 @example
 ```ts
 const tickets = landingLockTicketsFolderOf({ lockFolder: '/repo/.git/land.lock', });
 ```
 */
export function landingLockTicketsFolderOf({ lockFolder, }: { readonly lockFolder: string },): string {
  return `${lockFolder}${TICKETS_FOLDER_SUFFIX}`;
}

/**
 Reads the process number written in a lock or ticket owner file.

 @param folder - the lock or ticket directory

 @returns an object holding the process number, or an empty object when the file is absent or unreadable

 @example
 ```ts
 const holder = await ownerProcessOf('/repo/.git/land.lock',);
 ```
 */
export async function ownerProcessOf(folder: string,): Promise<{ readonly pid?: number }> {
  try {
    /**
     What the owner file holds.
     */
    const text = await readFile(
      join(
        folder,
        OWNER_FILE_NAME,
      ),
      { encoding: 'utf8', },
    );
    /**
     What the file parsed as.
     */
    const parsed: unknown = JSON.parse(text,);
    if (((typeof parsed) === 'object') && (parsed !== null)
      && ('pid' in parsed)) {
      /**
       The process number field the owner record carries.
       */
      const pid: unknown = Reflect.get(
        parsed,
        'pid',
      );
      return ((typeof pid) === 'number') ? { pid, } : {};
    }
    return {};
  }
  catch (_error: unknown) {
    // An absent or half-written owner file is read as one that names no process, which the caller may treat as stale once old.
    return {};
  }
}

/**
 Says whether a process number names a process that is still there.

 @param pid - the process number

 @returns whether the process exists

 @example
 ```ts
 const alive = processIsAlive(process.pid,);
 ```
 */
function processIsAlive(pid: number,): boolean {
  try {
    process.kill(
      pid,
      0,
    );
    return true;
  }
  catch (error) {
    // ESRCH says no process has that number; any other failure leaves the question open, which is read as alive rather than
    // taken as permission to remove a holder's lock.
    return errorCodeOf(error,) !== 'ESRCH';
  }
}

/**
 Takes a stale lock or ticket directory out of the way by renaming it first, so only one waiter's rename can succeed.

 @param staleFolder - the stale lock or ticket directory

 @returns whether this waiter moved it aside

 @example
 ```ts
 const moved = await moveStaleAside('/repo/.git/land.lock',);
 ```
 */
export async function moveStaleAside(staleFolder: string,): Promise<boolean> {
  /**
   The name this waiter moves the stale directory to.
   */
  const aside = `${staleFolder}.stale-${String(process.pid,)}-${String(Date.now(),)}`;
  try {
    await rename(
      staleFolder,
      aside,
    );
  }
  catch (error) {
    // Another waiter moved it first, or the holder released it just as this waiter looked: either way there is nothing to remove.
    if ((errorCodeOf(error,) === MISSING_PATH_CODE) || (errorCodeOf(error,) === NOT_A_DIRECTORY_CODE)) {
      return false;
    }
    throw error;
  }
  await rm(
    aside,
    {
      recursive: true,
      force: true,
    },
  );
  return true;
}

/**
 Says whether a lock or ticket directory other than ours is stale.

 @param folder - the lock or ticket directory that is already there

 @returns whether it may be moved aside

 @example
 ```ts
 const stale = await ownerFolderIsStale('/repo/.git/land.lock',);
 ```
 */
export async function ownerFolderIsStale(folder: string,): Promise<boolean> {
  /**
   The owner record the directory holds.
   */
  const owner = await ownerProcessOf(folder,);
  if (owner.pid !== undefined) {
    return !processIsAlive(owner.pid,);
  }
  try {
    /**
     What the directory itself says about when it was made.
     */
    const made = await stat(folder,);
    return (Date.now() - made.mtimeMs) > OWNERLESS_STALE_MILLISECONDS;
  }
  catch (_error: unknown) {
    // A directory that went away between the look and this stat is no longer in the way.
    return true;
  }
}

/**
 Writes the owner file naming this process in a lock or ticket directory.

 @param folder - the lock or ticket directory

 @example
 ```ts
 await writeOwnerTo('/repo/.git/land.lock',);
 ```
 */
export async function writeOwnerTo(folder: string,): Promise<void> {
  await writeFile(
    join(
      folder,
      OWNER_FILE_NAME,
    ),
    JSON.stringify({
      pid: process.pid,
      startedAt: Date.now(),
    },),
    { encoding: 'utf8', },
  );
}

/**
 Lists the entries of a tickets folder, answering no entries when the folder is not there.

 @param ticketsFolder - the folder of waiter tickets

 @returns the names the folder holds

 @example
 ```ts
 const entries = await entriesInTicketsFolder('/repo/.git/land.lock.tickets',);
 ```
 */
async function entriesInTicketsFolder(ticketsFolder: string,): Promise<string[]> {
  try {
    return await readdir(ticketsFolder,);
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return [];
    }
    throw error;
  }
}

/**
 Lists the live tickets of a tickets folder in increasing sequence order, taking stale ones out of the way.

 @param ticketsFolder - the folder of waiter tickets

 @returns the live tickets, oldest first

 @example
 ```ts
 const tickets = await liveTicketsIn('/repo/.git/land.lock.tickets',);
 ```
 */
export async function liveTicketsIn(ticketsFolder: string,): Promise<LandingLockTicket[]> {
  /**
   Every entry named by a ticket's increasing number, in sequence order.
   */
  const tickets: LandingLockTicket[] = [];
  for (const entry of await entriesInTicketsFolder(ticketsFolder,)) {
    /**
     The number the entry's name stands for.
     */
    const sequence = Number(entry,);
    /**
     Whether the entry's name is a ticket number alone.
     */
    const isSequenceName = Number.isSafeInteger(sequence,)
      && (sequence >= FIRST_TICKET_SEQUENCE)
      && (String(sequence,) === entry);
    if (!isSequenceName) {
      continue;
    }
    tickets.push({
      folder: join(
        ticketsFolder,
        entry,
      ),
      sequence,
    },);
  }
  tickets.sort(function bySequence(
    left,
    right,
  ) {
    return left.sequence - right.sequence;
  },);
  /**
   Each ticket that is still live after stale ones were moved aside.
   */
  const living = await Promise.all(tickets.map(async function liveOrMovedAside(ticket,) {
    if (await ownerFolderIsStale(ticket.folder,)) {
      await moveStaleAside(ticket.folder,);
      return undefined;
    }
    return ticket;
  },),);
  return living.filter(function isTicket(ticket,): ticket is LandingLockTicket {
    return ticket !== undefined;
  },);
}

/**
 Makes the next ticket in a tickets folder, named by an increasing number no other waiter has taken.

 @param ticketsFolder - the folder of waiter tickets

 @returns the ticket this waiter now owns

 @example
 ```ts
 const ticket = await createTicket('/repo/.git/land.lock.tickets',);
 ```
 */
export async function createTicket(ticketsFolder: string,): Promise<LandingLockTicket> {
  await mkdir(
    ticketsFolder,
    { recursive: true, },
  );
  /**
   The tickets already in line, oldest first.
   */
  const waiting = await liveTicketsIn(ticketsFolder,);
  /**
   The last ticket already in line.
   */
  const lastWaiting = waiting.at(-1,);
  /**
   The first number this waiter tries.
   */
  const firstSequence = (lastWaiting === undefined)
    ? FIRST_TICKET_SEQUENCE
    : lastWaiting.sequence + FIRST_TICKET_SEQUENCE;
  /* oxlint-disable eslint/no-await-in-loop -- the next ticket number is tried only after the last create failed with EEXIST.
     See doc/lint/sequential-awaits.md. */
  for (let sequence = firstSequence; ; sequence += 1) {
    /**
     The ticket directory this try makes.
     */
    const folder = join(
      ticketsFolder,
      String(sequence,),
    );
    try {
      await mkdir(folder,);
    }
    catch (error) {
      if (errorCodeOf(error,) === EXISTING_PATH_CODE) {
        continue;
      }
      throw error;
    }
    try {
      await writeOwnerTo(folder,);
    }
    catch (error) {
      await rm(
        folder,
        {
          recursive: true,
          force: true,
        },
      );
      throw error;
    }
    return {
      folder,
      sequence,
    };
  }
  /* oxlint-enable eslint/no-await-in-loop */
}
