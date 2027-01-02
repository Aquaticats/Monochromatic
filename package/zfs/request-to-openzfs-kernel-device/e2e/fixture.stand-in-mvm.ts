#!/usr/bin/env node
// A stand-in `mvm`, for holding the guest recipe's create and its removal on a host.
//
// What:  answers the four `mvm` verbs the guest recipe starts (`list`, `create`, `destroy`, `exec`) from a folder of
//        its own, and appends every call to that folder's `calls.txt`.
// Why a stand-in: the recipe's defect is what it does when `mvm create` is killed after a provider has been asked for a
//        machine, and renting one to show it is exactly what the standing bounds forbid a check from doing. No claim
//        about real `mvm` behaviour rests on this file: the check that reads it says so, and the one message it prints
//        that a real `mvm` has never answered (a provider refusing a delete) says so where it is defined.
// What it makes where a real `mvm` makes it: a real `mvm create` makes a machine's folder and the folder its share is
//        mounted from (`package/mvm/cli/src/create.ts`, `mkdir(vmDir)` and `mkdir(sharedDir)`), and this stand-in makes
//        the same two folders for the machine its scenario says a create made, under the `HOME` it was started with.
//        That is what lets a check read a store the create wrote into, which is the only way a check can show that its
//        subject wrote into the home the check gave it and not into the account's own.
// The shapes it copies, and where each was copied from:
//        `list` rows are `package/mvm/cli/src/cli.ts:218` (no machines) and `:235` (one row: the name padded to the
//        column the real one uses, then the state, then the size in parentheses); the message for a destroy of a name
//        the project does not hold is `package/mvm/cli/src/backend/ovh/instances.ts:141`.
//
// Usage: mvm [--backend <kind>] <list|create|destroy|exec> [...]
//        Every path it reads is under `MVM_STAND_IN_ROOT`, and the control files a scenario writes are always there:
//        an empty one is the control a scenario did not set.

import { randomUUID, } from 'node:crypto';
import {
  appendFile,
  mkdir,
  readFile,
  rename,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';

import { machineStoreUnder, } from './fixture.the-home-a-check-writes-under.ts';

//region The words of one call

/**
 The name column the real `mvm list` pads to (`package/mvm/cli/src/cli.ts`).
 */
const NAME_COLUMN_WIDTH = 24;

/**
 Whether a machine name holds only the characters Google Compute Engine takes.

 @param name - machine name to check

 @returns whether every character is a lowercase letter, a digit or a hyphen

 @example
 ```ts
 nameHasOnlyGoogleCharacters('zfs-suite-1'); // true
 ```
 */
function nameHasOnlyGoogleCharacters(name: string,): boolean {
  for (const character of name) {
    if (!'abcdefghijklmnopqrstuvwxyz0123456789-'.includes(character,))
      return false;
  }
  return true;
}

/**
 The name of the folder inside a machine's folder that a libvirt guest's virtiofs share is mounted from
 (`SHARED_DIR_NAME` in `package/mvm/cli/src/config.ts`).
 */
const SHARE_FOLDER = 'shared';

/**
 What `Array#indexOf` answers for a word the call does not name, so the comparison needs no bare `-1`.
 */
const NOT_AMONG_THE_WORDS = -1;

/**
 The verbs this stand-in answers, which are the ones the recipe starts for a create and a removal.
 */
const VERBS: readonly string[] = [
  'list',
  'create',
  'destroy',
  'exec',
  'push',
  'pull',
  'run-commit',
];

/**
 One file a stand-in run-commit pulls into the caller's working folder.
 */
type PulledStandInFile = {
  readonly name: string;
  readonly content: string;
};

/**
 Read the last word of a call that is not its verb, which is the name it is about.

 @param words - the words this stand-in was started with

 @param theVerb - the verb among them

 @returns the last word that is not the verb, or nothing when every word is
 */
function theNameIn({
  words,
  theVerb,
}: {
  readonly words: readonly string[];
  readonly theVerb: string;
},): string {
  /**
   Those words last first, so the name is the first of them that is not the verb.
   */
  const reversed = words.toReversed();
  return reversed.find(function anotherWord(word: string,): boolean {
    return word !== theVerb;
  },) ?? '';
}

/**
 Read the backend a call names, which is the word beside `--backend`.

 A real `mvm` resolves its backend from the same word (`package/mvm/cli/src/backend/registry.ts`), so this stand-in
 answers the verbs it is given without interpreting them further.

 @param words - the words this stand-in was started with

 @returns the backend word, or nothing when the call names no backend
 */
function backendWordIn({ words, }: { readonly words: readonly string[] },): string {
  /**
   Where `--backend` stands among those words, or -1 when the call names none.
   */
  const at = words.indexOf('--backend',);
  if (at === NOT_AMONG_THE_WORDS)
    return '';
  /**
   The word after `--backend`, when the call has one.
   */
  const besideAt = at + 1;
  /**
   The word beside `--backend`, when the call has one.
   */
  const beside = words[besideAt];
  if (beside === undefined)
    return '';
  return beside;
}

/**
 Whether a process number names a process that is still alive, or zero when the machine named none.

 @param pid - process number to check, or zero for none

 @returns whether the owner still runs
 */
function ownerIsStillAlive(pid: number,): boolean {
  if (pid === 0)
    return true;
  try {
    process.kill(
      pid,
      0
    );
    return true;
  }
  catch (error: unknown) {
    return Error.isError(error,) && ('code' in error)
      && (error.code === 'EPERM');
  }
}

/**
 The process number a create names in `--end-with-process`, or zero when it names none.

 @param words - the call's words

 @returns the process number, or zero
 */
function endWithProcessOf(words: readonly string[],): number {
  /**
   Where the option stands among the words, or -1 when it stands nowhere.
   */
  const at = words.indexOf('--end-with-process',);
  if (at === (-1))
    return 0;
  /**
   The process number word after the option.
   */
  const value = Number(words[at + 1] ?? '',);
  return (Number.isInteger(value,) && (value > 0)) ? value : 0;
}

/**
 The words this stand-in was started with, after the program's own name.
 */
const args: readonly string[] = process
  .argv
  .slice(2,);

/**
 The backend word this call names, which is what a real `mvm` would have dispatched on.
 */
const backendWord = backendWordIn({ words: args, },);

/**
 The verb of this call, when the words name one this stand-in answers.
 */
const verb = args.find(function isAVerb(word: string,): boolean {
  return VERBS.includes(word,);
},);

/**
 The name this call is about, which is the last word that is not the verb.
 */
const name = theNameIn({
  words: args,
  theVerb: verb ?? '',
},);

//endregion The words of one call

//region The folder this stand-in answers from

/**
 The environment this stand-in was started with, read once.
 */
const environment = process.env;

/**
 The folder every control file and the machine store live in, or nothing when the run named none.
 */
const root = environment.MVM_STAND_IN_ROOT ?? '';

/**
 Where the machine store lives, one machine per line.
 */
const STORE = join(
  root,
  'machines.txt',
);

/**
 The lock folder beside the machine store, which one stand-in holds while it reads, changes and writes the store.
 */
const STORE_LOCK = join(
  root,
  'machines.lock',
);

/**
 The file inside the lock folder that names the process holding the lock.
 */
const STORE_LOCK_OWNER = 'owner';

/**
 Milliseconds a stand-in waits for the machine store lock before reporting that it is still held.
 */
const STORE_LOCK_WAIT_MS = 30_000;

/**
 Milliseconds between two tries for the machine store lock.
 */
const STORE_LOCK_POLL_MS = 25;

/**
 Milliseconds after which a lock folder with no owner file counts as left by a killed process.
 */
const STORE_LOCK_NO_OWNER_MS = 5_000;

/**
 Where every call is appended, one line per call.
 */
const CALLS = join(
  root,
  'calls.txt',
);

/**
 Where the process that asked for each listing is written, one process number per line.
 */
const LISTING_ASKERS = join(
  root,
  'listing-askers.txt',
);

/**
 Milliseconds a run-commit waits for a suite that never looks for its archive machine, below the bound of the child
 command that runs the suite (`CHILD_BOUND_MS` in `fixture.the-stand-in-world-of-the-suite-claims.ts`).
 */
const LISTINGS_BOUND_MS = 25_000;

/**
 Milliseconds between two looks at who asked for a listing.
 */
const LISTINGS_LOOK_MS = 100;

/**
 Milliseconds between two looks at an event file a scenario waits for.
 */
const EVENT_POLL_MS = 50;

/**
 Milliseconds an event-file wait may last before the stand-in stops.
 */
const EVENT_WAIT_MS = 30_000;

/**
 Read a control file, which a scenario always writes and leaves empty for nothing.

 @param controlName - the control file's name under {@link root}

 @returns its trimmed text, empty when the scenario set nothing
 */
async function control({ controlName, }: { readonly controlName: string },): Promise<string> {
  /**
   Where this control file lives, under the stand-in's own folder.
   */
  const at = join(
    root,
    controlName,
  );
  try {
    return (await readFile(
      at,
      'utf8',
    )).trim();
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return '';
    throw error;
  }
}

/**
 Read a control file that holds a number, or the fallback when the scenario set nothing.

 @param controlName - the control file's name under {@link root}

 @param fallback - the number to answer when the scenario set nothing

 @returns the number the control file holds
 */
async function controlNumber({
  controlName,
  fallback,
}: {
  readonly controlName: string;
  readonly fallback: number;
},): Promise<number> {
  /**
   The text this control file holds, empty when the scenario set nothing.
   */
  const text = await control({ controlName, },);
  return (text === '') ? fallback : Number(text,);
}

/**
 Write the event file a scenario named, when it named one.

 @param fileName - name under the stand-in folder, or empty text for none
 */
async function announceEventFile({ fileName, }: { readonly fileName: string },): Promise<void> {
  if (fileName !== '')
    await writeFile(
      join(
        root,
        fileName,
      ),
      'yes\n',
    );
}

/**
 Wait until a scenario's event file appears.

 @param fileName - name under the stand-in folder, or empty text for no wait

 @returns whether the event file appeared before the bound
 */
async function waitForEventFile({ fileName, }: { readonly fileName: string },): Promise<boolean> {
  if (fileName === '')
    return true;
  /**
   When this wait stops.
   */
  const deadline = Date.now() + EVENT_WAIT_MS;
  while (Date.now() < deadline) {
    // oxlint-disable-next-line no-await-in-loop -- one look at the event file per pause
    if ((await control({ controlName: fileName, },)) === 'yes')
      return true;
    // oxlint-disable-next-line no-await-in-loop -- one look at the event file per pause
    await wait(EVENT_POLL_MS,);
  }
  return false;
}

//endregion The folder this stand-in answers from

//region The machine store

/**
 One machine this stand-in holds, in the shape `mvm list` reports one.
 */
type Machine = {
  /**
   The name the run gave the machine.
   */
  readonly name: string;
  /**
   The state the backend would report, such as `active` or `building`.
   */
  readonly state: string;
  /**
   The virtual CPUs the machine runs.
   */
  readonly vcpus: number;
  /**
   The memory the machine holds, in gibibytes.
   */
  readonly memoryGiB: number;
  /**
   Process number a create named in `--end-with-process`, or zero when it named none.
   */
  readonly endWithProcess: number;
};

/**
 Whether the process number named in the store lock still runs.

 @param owner - process number the lock names

 @returns whether that process is alive
 */
function lockOwnerRuns(owner: number,): boolean {
  return ownerIsStillAlive(owner,);
}

/**
 Whether a store lock folder has stood without an owner's number for longer than a living process needs to write it.

 @param lockPath - the lock folder path to judge
 
 @returns whether the folder is older than that; a folder that is gone is not
 */
async function storeLockHasNoOwnerForLong({ lockPath, }: { readonly lockPath: string },): Promise<boolean> {
  try {
    /**
     What the lock folder reports about when it was last changed.
     */
    const info = await stat(lockPath,);
    return (Date.now() - info.mtimeMs) > STORE_LOCK_NO_OWNER_MS;
  }
  catch (error: unknown) {
    if (
      Error.isError(error,)
        && ('code' in error)
        && (error.code === 'ENOENT')
    )
      return false;
    throw error;
  }
}

/**
 Whether a store lock folder at one path is stale: its owner process is gone, or its owner file never appeared.

 A lock whose directory appeared moments ago and has no owner file yet belongs to a live process that has not written
 its number; the five-second grace period keeps that process from losing its lock. A killed stand-in leaves its lock
 directory behind with the dead process number in 'owner', so the next stand-in removes it. A folder another process
 already released is never stale: the nonexistent folder is left for the next try to take.

 @param lockPath - the lock folder path to judge

 @returns whether the lock can be removed and tried again
 */
async function storeLockIsStaleAt({ lockPath, }: { readonly lockPath: string },): Promise<boolean> {
  try {
    /**
     The text of the lock owner file.
     */
    const text = (await readFile(
      join(
        lockPath,
        STORE_LOCK_OWNER,
      ),
      'utf8',
    )).trim();
    // The file stands for a moment before its number is written, so an empty one says no more than a missing one.
    if (text === '')
      return await storeLockHasNoOwnerForLong({ lockPath, },);
    /**
     The process number the lock names.
     */
    const owner = Number(text,);
    return !(
      Number.isInteger(owner,)
        && (owner > 0)
        && lockOwnerRuns(owner,)
    );
  }
  catch (error: unknown) {
    if (
      Error.isError(error,)
        && ('code' in error)
        && (error.code === 'ENOENT')
    ) {
      return await storeLockHasNoOwnerForLong({ lockPath, },);
    }
    throw error;
  }
}

/**
 Remove a stale store lock folder by renaming it first, so no fresh lock taken in the same moment is removed.

 @returns whether a stale lock folder was removed
 */
async function removeStaleStoreLock(): Promise<boolean> {
  /**
   The unique name this removal moves the lock folder to before deleting it.
   */
  const moved = `${STORE_LOCK}.stale.${randomUUID()}`;
  try {
    await rename(
      STORE_LOCK,
      moved,
    );
  }
  catch (error: unknown) {
    if (
      Error.isError(error,)
        && ('code' in error)
        && (error.code === 'ENOENT')
    )
      return false;
    throw error;
  }
  /**
   Whether the moved folder was still the stale lock this process judged.
   */
  const movedWasStale = await storeLockIsStaleAt({ lockPath: moved, },);
  if (movedWasStale) {
    await rm(
      moved,
      {
        recursive: true,
        force: true,
      },
    );
    return true;
  }
  try {
    await rename(
      moved,
      STORE_LOCK,
    );
  }
  catch (error: unknown) {
    if (
      !(
        Error.isError(error,)
          && ('code' in error)
          && ((error.code === 'EEXIST') || (error.code === 'ENOTEMPTY'))
      )
    )
      throw error;
  }
  return false;
}

/**
 Take the machine store lock folder with an exclusive `mkdir`, waiting at most the bound.

 @returns the held lock, which removes its folder when disposed

 @throws Error naming the lock folder and its holder when the bound is reached
 */
async function acquireStoreLock(): Promise<AsyncDisposable> {
  return await tryAcquireStoreLock({ deadline: Date.now() + STORE_LOCK_WAIT_MS, },);
}

/**
 Take the machine store lock once, retrying after a pause while another process holds it.

 @param deadline - when this wait stops

 @returns the held lock, which removes its folder when disposed

 @throws Error naming the lock folder and its holder when the bound is reached
 */
async function tryAcquireStoreLock({
  deadline,
}: {
  readonly deadline: number;
},): Promise<AsyncDisposable> {
  try {
    await mkdir(STORE_LOCK,);
    try {
      await writeFile(
        join(
          STORE_LOCK,
          STORE_LOCK_OWNER,
        ),
        `${String(process.pid,)}\n`,
      );
    }
    catch (error: unknown) {
      await rm(
        STORE_LOCK,
        {
          recursive: true,
          force: true,
        },
      );
      throw error;
    }
    return {
      async [Symbol.asyncDispose](): Promise<void> {
        await rm(
          STORE_LOCK,
          {
            recursive: true,
            force: true,
          },
        );
      },
    };
  }
  catch (error: unknown) {
    if (
      !(
        Error.isError(error,)
          && ('code' in error)
          && (error.code === 'EEXIST')
      )
    )
      throw error;
    if (await storeLockIsStaleAt({ lockPath: STORE_LOCK, },)) {
      await removeStaleStoreLock();
      return await tryAcquireStoreLock({ deadline, },);
    }
    if (Date.now() >= deadline) {
      /**
       What the owner file names, or why it could not be read.
       */
      let holder = 'an unknown process';
      try {
        holder = (await readFile(
          join(
            STORE_LOCK,
            STORE_LOCK_OWNER,
          ),
          'utf8',
        )).trim();
      }
      catch (readError: unknown) {
        if (
          !(
            Error.isError(readError,)
              && ('code' in readError)
              && (readError.code === 'ENOENT')
          )
        )
          throw readError;
      }
      throw new Error(
        `stand-in mvm: the machine store lock ${STORE_LOCK} was still held after ${String(STORE_LOCK_WAIT_MS,)} ms by process ${holder}; if that process is gone, remove that folder`,
        { cause: error, },
      );
    }
    await wait(STORE_LOCK_POLL_MS,);
    return await tryAcquireStoreLock({ deadline, },);
  }
}

/**
 Clear the machine store, as a list that finds every machine gone answers.

 @returns the change emptying the store
 */
function emptyStoreChange(): {
  readonly machines: readonly Machine[];
  readonly answer: readonly Machine[];
} {
  return {
    machines: [],
    answer: [],
  };
}

/**
 Change the machine store in one locked read, change and write.

 @param change - builds the new machine list and answer from the list read under the lock

 @returns what the change answered

 @example
 ```ts
 await changeStore({ change: (machines) => ({ machines: [...machines, added], answer: undefined }) });
 ```
 */
async function changeStore<T,>({
  change,
}: {
  readonly change: (machines: readonly Machine[]) => {
    readonly machines: readonly Machine[];
    readonly answer: T;
  };
},): Promise<T> {
  /**
   The hold on the store lock for the whole read, change and write.
   */
  await using storeLock = await acquireStoreLock();
  /**
   The machines the store holds as this change begins.
   */
  const current = await readStore();
  /**
   The changed list and this change's answer.
   */
  const changed = change(current,);
  await writeStore({ machines: changed.machines, },);
  return changed.answer;
}

/**
 Read the machine store, one `<name> <state> <vcpus> <memoryGiB>` line per machine.

 A stand-in's own shape rather than `mvm`'s: the real store is libvirt's or a provider's, and no claim about either
 rests on this file. A person reading it sees every machine the scenario says this stand-in holds.

 @returns every machine the scenario says this stand-in holds
 */
async function readStore(): Promise<readonly Machine[]> {
  /**
   Every machine the store's text names, in the order it lists them.
   */
  const machines: Machine[] = [];
  for (const line of (await readFile(
    STORE,
    'utf8',
  )).split('\n',)) {
    /**
     The four fields of one line: the name a run gave, the state, the vCPUs and the memory.
     */
    const [
      eachName = '',
      state = '',
      vcpus = '0',
      memoryGiB = '0',
      endWithProcess = '',
    ] = line.trim()
      .split(' ',);
    if (eachName !== '') {
      machines.push({
        name: eachName,
        state,
        vcpus: Number(vcpus,),
        memoryGiB: Number(memoryGiB,),
        endWithProcess: (endWithProcess === '') ? 0 : Number(endWithProcess,),
      },);
    }
  }
  return machines;
}

/**
 Write the machine store, replacing it whole.

 @param machines - every machine this stand-in holds after the call
 */
async function writeStore({ machines, }: { readonly machines: readonly Machine[] },): Promise<void> {
  /**
   One line per machine, in the store's own shape.
   */
  const lines = machines.map(function oneLine(machine: Machine,): string {
    return `${machine.name} ${machine.state} ${String(machine.vcpus,)} ${String(machine.memoryGiB,)}${
      (machine.endWithProcess === 0) ? '' : ` ${String(machine.endWithProcess,)}`
    }`;
  },);
  /**
   The temporary file this write finishes into, so a concurrent reader sees the old store or the new one.
   */
  const temporary = `${STORE}.${String(process.pid,)}.tmp`;
  await writeFile(
    temporary,
    `${lines.join('\n',)}\n`,
  );
  await rename(
    temporary,
    STORE,
  );
}

/**
 Write one control file the stand-in itself records, so a later call of the same run can read what an earlier one did.

 @param controlName - the control file's name under {@link root}

 @param text - what it holds from now on
 */
async function writeControl({
  controlName,
  text,
}: {
  readonly controlName: string;
  readonly text: string;
},): Promise<void> {
  await writeFile(
    join(
      root,
      controlName,
    ),
    text,
  );
}

/**
 Append one call to the log the check reads.

 @param callArgs - the arguments this stand-in was started with
 */
async function record({ callArgs, }: { readonly callArgs: readonly string[] },): Promise<void> {
  await mkdir(
    root,
    {
      recursive: true,
    },
  );
  await appendFile(
    CALLS,
    `${callArgs.join(' ',)
      .replaceAll(
        '\n',
        String.raw`\n`,
      )}\n`,
  );
}

/**
 How many listings the process behind this call has asked for. The suite's own process asks for the archive machine and
 looks for it, while each guest's create step is a program of its own, so a guest's listings are not counted.

 @returns the count of `list` calls of this call's parent process so far
 */
async function listingsAskedByTheSameProcess(): Promise<number> {
  try {
    /**
     The process number behind every listing, one per line.
     */
    const askers = await readFile(
      LISTING_ASKERS,
      'utf8',
    );
    return askers.split('\n',)
      .filter(function isTheSame(asker: string,): boolean {
        return asker === String(process.ppid,);
      },)
      .length;
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return 0;
    throw error;
  }
}

//endregion The machine store

//region The verbs

if (root === '') {
  console.error('stand-in mvm: MVM_STAND_IN_ROOT names no folder',);
  process.exit(64,);
}

await record({ callArgs: args, },);

/**
 The event file this stand-in waits for before it reads the store, when a scenario holds several calls at a gate.
 */
const startsWhen = await control({ controlName: 'starts-when', },);
if (!(await waitForEventFile({ fileName: startsWhen, },)))
  process.exit(1,);

/**
 The machines this call read after sweeping machines whose owner is gone.
 */
const storeState: { machines: readonly Machine[]; } = { machines: await sweepMachinesWhoseOwnerIsGone(), };

/**
 Ends every machine whose `--end-with-process` owner process is gone, as a real mvm does on its next command.

 @returns the machines that remain
 */
async function sweepMachinesWhoseOwnerIsGone(): Promise<readonly Machine[]> {
  return await changeStore({
    change: function removeGone(machines: readonly Machine[],) {
      /**
       Machines whose asking process still runs, or which named none.
       */
      const kept: Machine[] = [];
      for (const machine of machines) {
        if (ownerIsStillAlive(machine.endWithProcess,))
          kept.push(machine,);
        else
          console.error(`[info] ended ${machine.name} on the ${backendWord} backend, whose asking process is gone`);
      }
      return {
        machines: kept,
        answer: kept,
      };
    },
  },);
}

if (verb === 'push') {
  // A push writes one file on a provider; the check only needs to see the call it was given.
  process.exit(0,);
}

if (verb === 'pull') {
  /**
   The local path a pull names, which is its last word.
   */
  const localPath = args.at(-1,) ?? '';
  /**
   The guest path a pull names, which is its second-to-last word.
   */
  const guestPath = args.at(-2,) ?? '';
  /**
   The machine whose file this pull copies.
   */
  const pulledMachine = args.at(-3,) ?? '';
  /**
   A scenario's own text for this machine's suite or account log, empty when it names none.
   */
  const customPulledText = guestPath.endsWith('step10-suite.log',)
    ? await control({ controlName: `pull-log-${pulledMachine}`, },)
    : (guestPath.endsWith('step10-account.log',)
      ? await control({ controlName: `pull-account-log-${pulledMachine}`, },)
      : '');
  /**
   The stand-in log a pull writes for the two logs the add suite reads.
   */
  const pulledText = (customPulledText !== '')
    ? `${customPulledText}\n`
    : (guestPath.endsWith('step10-suite.log',)
      ? '        PASS [ 1.000s] (1/1) pkg::native_binary zfs_add_guest::a_test\n'
      : (guestPath.endsWith('step10-account.log',)
        ? '        PASS [ 1.000s] (1/1) pkg::native_binary zfs_add_guest::grants::the_add_as_the_delegated_account_makes_a_clone_that_inherits_legacy\n'
        : 'stand-in pull\n'));
  if ((localPath !== '') && (!localPath.startsWith('-',)))
    await writeFile(
      localPath,
      pulledText,
    );
  process.exit(0,);
}

if (verb === 'run-commit') {
  /**
   Listings the machine stays unlisted for: only a suite that looks for its archive machine again and again sees it, so
   a suite that asks for a guest first is refused however slow or quick this computer is.
   */
  const recordAfterListings = await controlNumber({
    controlName: 'run-commit-record-after-listings',
    fallback: 0,
  },);
  /**
   When this run-commit stops waiting for a suite that never looks.
   */
  const listingsDeadline = Date.now() + LISTINGS_BOUND_MS;
  // oxlint-disable-next-line no-await-in-loop -- one look at the askers per pause, within the deadline
  while (((await listingsAskedByTheSameProcess()) < recordAfterListings) && (Date.now() < listingsDeadline)) {
    // oxlint-disable-next-line no-await-in-loop -- one pause between two looks at the askers
    await wait(LISTINGS_LOOK_MS,);
  }
  if ((await listingsAskedByTheSameProcess()) < recordAfterListings)
    process.exit(1,);
  /**
   Where the option naming the machine stands among the words, or -1 when it stands nowhere.
   */
  const nameOptionAt = args.indexOf('--name',);
  /**
   Whether this run-commit loses its first machine to the provider and starts again under a suffixed name, the way
   `package/mvm/cli/src/backend/run-commit/run-commit-core.ts:299` prints it; without `--again-when-taken-away` the
   loss ends the command with status 121 (`RUN_COMMIT_MACHINE_GONE_EXIT_STATUS`,
   `package/mvm/cli/src/backend/run-commit/machine-gone.ts:26`), and with it the second machine is named
   `<name>-e<hex>` with eight hexadecimal digits (`GCLOUD_MACHINE_RANDOM_HEX_DIGITS`,
   `package/mvm/cli/src/backend/run-commit/place-name-limits.ts:78`). This stand-in is a stand-in: the suffix digits
   and the seconds are made up here, and no claim about a real machine rests on them.
   */
  const takenAwayOnce = (await control({ controlName: 'run-commit-taken-away-once', },)) === 'yes';
  /**
   Whether the caller asked to start again when a machine is taken away.
   */
  const againWhenTakenAway = args.includes('--again-when-taken-away',);
  /**
   The name of the restarted machine, set only in the taken-away case this stand-in answers.
   */
  let restartedName = '';
  if (takenAwayOnce && (!againWhenTakenAway))
    process.exit(121,);
  if ((nameOptionAt !== (-1)) && ((await control({ controlName: 'run-commit-creates-machine', },)) !== 'no')) {
    /**
     The name the caller asked for.
     */
    const askedName = args[nameOptionAt + 1] ?? '';
    /**
     The machine name this run-commit records: the asked name, or the restarted name after a loss.
     */
    const madeName = takenAwayOnce ? `${askedName}-e0123abcd` : askedName;
    restartedName = madeName;
    if (takenAwayOnce)
      console.error(`mvm: the machine mvm-${askedName} on the gcloud provider was taken away after 12.3 seconds; running the command again on mvm-${madeName} on the gcloud provider`,);
    await changeStore({
      change: function addArchiveMachine(machines: readonly Machine[],) {
        /**
         The machines with the archive machine at the end.
         */
        const next = [
          ...machines
            .filter(function anotherName(machine: Machine,): boolean {
              return machine.name !== madeName;
            },),
          {
            name: madeName,
            state: 'active',
            vcpus: 2,
            memoryGiB: 8,
            endWithProcess: 0,
          },
        ];
        return {
          machines: next,
          answer: undefined,
        };
      },
    },);
  }
  /**
   Whether this run-commit writes the files its --pull words name into the caller's working folder.
   */
  if ((await control({ controlName: 'run-commit-pull', },)) === 'yes') {
    /**
     Whether the stand-in writes an empty archive, standing for a cut archive.
     */
    const emptyArchive = (await control({ controlName: 'run-commit-empty-archive', },)) === 'yes';
    /**
     Whether the stand-in leaves the archive file out, standing for a missing archive beside the other files.
     */
    const omitArchive = (await control({ controlName: 'run-commit-omit-archive', },)) === 'yes';
    /**
     A scenario's own test list JSON, empty when it uses the stand-in's default list.
     */
    const customListJson = await control({ controlName: 'run-commit-list-json', },);
    /**
     Whether this stand-in's archive machine built the stored OpenZFS module the guests may use.
     */
    const moduleOk = (await control({ controlName: 'run-commit-module-ok', },)) === 'yes';
    /**
     The kernel release the stand-in stored module info names.
     */
    const moduleKernel = (await control({ controlName: 'run-commit-module-kernel-release', },))
      || '6.8.0-147-generic';
    /**
     The OpenZFS release the stand-in stored module info names.
     */
    const moduleOpenZfs = (await control({ controlName: 'run-commit-module-openzfs-release', },))
      || '2.4.4-1';
    /**
     The BTF mode the stand-in stored module info names.
     */
    const moduleBtf = (await control({ controlName: 'run-commit-module-btf-mode', },))
      || 'real';
    /**
     Why the stand-in's archive machine could not build the stored module.
     */
    const moduleReason = (await control({ controlName: 'run-commit-module-reason', },))
      || 'the OpenZFS module build on the stand-in archive machine failed';
    /**
     The tar bytes the stand-in pulls for a successful stored module build.
     */
    const moduleTar = (await control({ controlName: 'run-commit-module-tar', },))
      || 'stand-in openzfs module tar\n';
    /**
     Every file this run-commit pulls, with the basename and bytes it writes.
     */
    const pulledFiles: readonly PulledStandInFile[] = args.flatMap(
      function pullWords(
        word: string,
        index: number,
      ): readonly PulledStandInFile[] {
        if (word !== '--pull')
          return [];
        /**
         The guest path named after --pull.
         */
        const guestPath = args[index + 1] ?? '';
        /**
         The basename mvm writes into the caller's working folder.
         */
        const pulledName = guestPath.slice(guestPath.lastIndexOf('/') + 1,);
        if ((pulledName === '') || (omitArchive && (pulledName === 'add-tests.tar.zst')))
          return [];
        /**
         The bytes the stand-in writes for that pulled file.
         */
        const content = (pulledName === 'add-tests-list.json')
          ? ((customListJson === '')
            ? '{"rust-suites":{"a::native_binary":{"testcases":{"zfs_add_guest::a_test":{}}}}}\n'
            : `${customListJson}\n`)
          : ((pulledName === 'add-tests.tar.zst')
            ? ((emptyArchive) ? '' : 'stand-in nextest archive bytes\n')
            : ((pulledName === 'zfs-add-module.info')
              ? `ok=${moduleOk ? 'yes' : 'no'}\nkernel_release=${moduleKernel}\nopenzfs_release=${moduleOpenZfs}\nbtf_mode=${moduleBtf}\nreason=${moduleOk ? '' : moduleReason}\n`
              : ((pulledName === 'zfs-add-module.tar')
                ? (moduleOk ? moduleTar : '')
                : 'stand-in\n')));
        return [
          {
            name: pulledName,
            content,
          },
        ];
      },
    );
    await Promise.all(pulledFiles.map(async function writePulledFile(file: PulledStandInFile,): Promise<void> {
      await writeFile(
        join(
          process.cwd(),
          file.name,
        ),
        file.content,
      );
    },),);
  }
  /**
   The event file this run-commit waits for before it fails, when a scenario makes another step lead it.
   */
  const runCommitFailsWhen = await control({ controlName: 'run-commit-fails-when', },);
  if (!(await waitForEventFile({ fileName: runCommitFailsWhen, },)))
    process.exit(1,);
  /**
   What this run-commit says on standard error before it answers.
   */
  const runCommitMessage = await control({ controlName: 'run-commit-message', },);
  if (runCommitMessage !== '')
    console.error(runCommitMessage,);
  /**
   Milliseconds this run-commit takes before it answers.
   */
  const runCommitMs = await controlNumber({
    controlName: 'run-commit-sleep-ms',
    fallback: 0,
  },);
  if (runCommitMs > 0)
    await wait(runCommitMs,);
  if (takenAwayOnce) {
    /**
     The machines with the restarted machine removed, as a real run-commit ends the machine it ran on.
     */
    await changeStore({
      change: function removeRestartedMachine(machines: readonly Machine[],) {
        return {
          machines: machines.filter(function anotherName(machine: Machine,): boolean {
            return machine.name !== restartedName;
          },),
          answer: undefined,
        };
      },
    },);
  }
  process.exit(await controlNumber({
    controlName: 'run-commit-exit',
    fallback: 0,
  },),);
}

if (verb === 'list') {
  await appendFile(
    LISTING_ASKERS,
    `${String(process.ppid,)}\n`,
  );
  /**
   Name of a machine a scenario makes appear after some listings.
   */
  const appearName = await control({ controlName: 'appear-name', },);
  /**
   How many listings pass before that machine appears.
   */
  const appearAfter = await controlNumber({
    controlName: 'appear-after-listings',
    fallback: 0,
  },);
  if (appearName !== '')
    await writeControl({
      controlName: 'appear-name',
      text: appearName,
    },);
  if ((appearName !== '') && (appearAfter > 0)) {
    /**
     How many listings this stand-in has answered, this one included.
     */
    const seen = (await controlNumber({
      controlName: 'appear-seen',
      fallback: 0,
    },)) + 1;
    await writeControl({
      controlName: 'appear-seen',
      text: String(seen,),
    },);
    if (seen >= appearAfter) {
      storeState.machines = await changeStore({
        change: function addAppearingMachine(machines: readonly Machine[],) {
          /**
           The machines with the appearing one at the end.
           */
          const next = [
            ...machines,
            {
              name: appearName,
              state: 'active',
              vcpus: 2,
              memoryGiB: 8,
              endWithProcess: 0,
            },
          ];
          return {
            machines: next,
            answer: next,
          };
        },
      },);
      await writeControl({
        controlName: 'appear-name',
        text: '',
      },);
    }
  }
  /**
   A failed listing before a run can claim a guest.
   */
  const refused = await control({ controlName: 'list-exit', },);
  if (refused !== '') {
    console.error('stand-in mvm: cannot list machines',);
    process.exit(Number(refused,),);
  }
  /**
   What the listing answers instead, and whether it answers it at all, once a destroy was asked for.
   */
  const failureAfterDestroy = await control({ controlName: 'list-exit-after-destroy', },);
  if (failureAfterDestroy !== '') {
    /**
     Whether a destroy was already asked for in this scenario.
     */
    const afterDestroy = await control({ controlName: 'destroy-attempted', },);
    if (afterDestroy === 'yes') {
      console.error(`stand-in mvm: this listing cannot answer (${failureAfterDestroy})`,);
      process.exit(Number(failureAfterDestroy,),);
    }
  }
  /**
   How many listings this scenario wants the machine to survive, or `0` for one that never goes.
   */
  const survives = await controlNumber({
    controlName: 'disappear-after-listings',
    fallback: 0,
  },);
  /**
   The machines this listing reports, which are none once the scenario's count is reached.
   */
  let listed = storeState.machines;
  if (survives > 0) {
    /**
     How many listings this stand-in has answered so far, this one included.
     */
    const answered = (await controlNumber({
      controlName: 'listings-seen',
      fallback: 0,
    },)) + 1;
    await writeControl({
      controlName: 'listings-seen',
      text: String(answered,),
    },);
    if (answered >= survives) {
      listed = [];
      storeState.machines = await changeStore({
        change: emptyStoreChange,
      },);
    }
  }
  if (listed.length === 0) {
    // The real `mvm` writes this to standard error and still exits 0 (`package/mvm/cli/src/cli.ts:218`).
    console.error('no VMs found',);
    process.exit(0,);
  }
  for (const machine of listed) {
    /**
     The name padded to the column the real `mvm list` pads to.
     */
    const column = machine
      .name
      .padEnd(NAME_COLUMN_WIDTH,);
    console.log(`${column} ${machine.state}  (${String(machine.vcpus,)} vCPUs, ${String(machine.memoryGiB,)} GiB)`,);
  }
  process.exit(0,);
}

if (verb === 'create') {
  // The name rule of the real one for Google Cloud (`package/mvm/cli/src/backend/gcloud`), met by the first real run of the
  // rented suite on 2027-01-01: a share named after a Rust module asked for a machine with underscores.
  if (!nameHasOnlyGoogleCharacters(name ?? '',)) {
    console.error(`mvm: invalid VM name "${name ?? ''}": only lowercase letters, digits and hyphens are allowed for Google Compute Engine machine names`,);
    process.exit(1,);
  }
  if ((await control({ controlName: 'require-archive-listed', },)) === 'yes') {
    /**
     Name of the archive machine a scenario says must stand before any guest is asked for.
     */
    const archiveName = await control({ controlName: 'archive-name', },);
    /**
     The machines the store holds now, read as this guard runs.
     */
    const listedNow = await readStore();
    if (!listedNow
      .some(function isArchive(machine: Machine,): boolean {
        return machine.name === archiveName;
      },)) {
      // The recipe keeps a create's error text in its own log file, so the check reads this from the call log.
      await record({
        callArgs: [
          'guest-asked-for-before-the-archive-machine',
          name ?? '',
        ],
      },);
      console.error(`stand-in mvm: guest ${name} asked for before the archive machine ${archiveName} was listed`);
      process.exit(1,);
    }
  }
  /**
   The state the scenario says the machine reaches once this create answers.
   */
  const reached = (await control({ controlName: 'create-state', },)) || 'active';
  /**
   Whether the provider had taken the request, which is a machine this call records before it answers.
   */
  const records = (await control({ controlName: 'create-records-machine', },)) === 'yes';
  /**
   What this create exits with, which is the status the scenario asked for.
   */
  const exitCode = await controlNumber({
    controlName: 'create-exit',
    fallback: 0,
  },);
  /**
   The machine record this create writes before it answers.
   */
  const recordedMachine: Machine = {
    name,
    state: 'building',
    vcpus: 2,
    memoryGiB: 8,
    endWithProcess: endWithProcessOf(args,),
  };
  /**
   The machine record this create writes once it reaches the state its scenario sets.
   */
  const reachedMachine: Machine = {
    ...recordedMachine,
    state: reached,
  };
  /**
   The machine name that uses the event-file controls, or empty text for every machine.
   */
  const eventMachine = await control({ controlName: 'create-event-machine', },);
  /**
   Whether this create uses the event-file controls this scenario names.
   */
  const usesEventControls = (eventMachine === '') || (eventMachine === name);
  /**
   Whether the machine appears only after this create's wait, as a provider request still in flight does.
   */
  const recordsAfterSleep = (await control({ controlName: 'create-records-after-sleep', },)) === 'yes';
  if (records && ((!recordsAfterSleep) || (!usesEventControls))) {
    await changeStore({
      change: function recordBuildingMachine(machines: readonly Machine[],) {
        return {
          machines: [
            ...machines
              .filter(function anotherName(machine: Machine,): boolean {
                return machine.name !== name;
              },),
            recordedMachine,
          ],
          answer: undefined,
        };
      },
    },);
  }
  // The two folders a real `mvm create` makes for a local machine (`package/mvm/cli/src/create.ts`, `mkdir(vmDir)` and
  // then `mkdir(sharedDir)`), made before this create answers because the real one makes them before a provider is
  // asked anything. A cloud backend keeps its instances at the provider and its own data directory holds only the
  // managed keypair (`package/mvm/cli/src/backend/ovh/ssh-key.ts`), so nothing is made for it here.
  if (backendWord === 'libvirt') {
    /**
     Every folder a local create makes for the machine, the machine's own and the one its share is mounted from.
     */
    const madeByALocalCreate: readonly string[] = [
      join(
        machineStoreUnder({ home: homedir(), },),
        name,
      ),
      join(
        machineStoreUnder({ home: homedir(), },),
        name,
        SHARE_FOLDER,
      ),
    ];
    await Promise.all(madeByALocalCreate.map(async function oneFolder(each: string,): Promise<void> {
      await mkdir(
        each,
        { recursive: true, },
      );
    },));
  }
  /**
   The event file this create announces when it is under way, when a scenario names one.
   */
  const createAnnouncesUnderWayIn = await control({ controlName: 'create-announces-under-way-in', },);
  await announceEventFile({
    fileName: ((!usesEventControls) || (createAnnouncesUnderWayIn === '')) ? '' : `${createAnnouncesUnderWayIn}-${name}`,
  },);
  /**
   The event file this create waits for before it goes on, when a scenario makes a later step release it.
   */
  const createContinuesWhen = await control({ controlName: 'create-continues-when', },);
  if (usesEventControls && (!(await waitForEventFile({ fileName: createContinuesWhen, },))))
    process.exit(1,);
  /**
   Milliseconds this create takes, which a scenario sets past the bound it is testing.
   */
  const milliseconds = await controlNumber({
    controlName: 'create-sleep-ms',
    fallback: 0,
  },);
  if (milliseconds > 0)
    await wait(milliseconds,);
  if (records) {
    await changeStore({
      change: function recordReachedMachine(machines: readonly Machine[],) {
        return {
          machines: [
            ...machines
              .filter(function anotherName(machine: Machine,): boolean {
                return machine.name !== name;
              },),
            reachedMachine,
          ],
          answer: undefined,
        };
      },
    },);
  }
  /**
   The event file this create announces after recording its machine, when a scenario names one.
   */
  const createRecordedIn = await control({ controlName: 'create-recorded-in', },);
  await announceEventFile({
    fileName: ((!usesEventControls) || (createRecordedIn === '')) ? '' : `${createRecordedIn}-${name}`,
  },);
  /**
   What this create says before it answers, which a scenario sets to show a provider's own refusal.
   */
  const createSaid = await control({ controlName: 'create-message', },);
  if (createSaid !== '')
    console.error(createSaid,);
  process.exit(exitCode,);
}

if (verb === 'destroy') {
  if (args.includes('--all',)) {
    // A real `mvm --backend <kind> destroy --all` deletes every machine that tool owns
    // (`package/mvm/cli/src/cli.ts`, the `args.all` branch). A stand-in that answered it would show the recipe wiping
    // machines it never asked for, so it refuses and the check reads the refusal as a refusal.
    console.error('stand-in mvm: this stand-in never destroys every machine',);
    process.exit(64,);
  }
  await writeControl({
    controlName: 'destroy-attempted',
    text: 'yes',
  },);
  /**
   The machines the store holds as this destroy checks its name.
   */
  const listedForDestroy = await readStore();
  if (!listedForDestroy
    .some(function sameName(machine: Machine,): boolean {
      return machine.name === name;
    },)) {
    // The cloud backend's own words for a name the project holds no machine under
    // (`package/mvm/cli/src/backend/ovh/instances.ts:141`); the local backend's are made up, because the check that
    // reads this file asks only what the recipe says beside them.
    console.error(
      (backendWord === 'ovh')
        ? `no mvm-managed OVHcloud instance named ${name}`
        : `stand-in mvm: no machine named ${name} on the ${backendWord} backend`,
    );
    process.exit(1,);
  }
  /**
   What this destroy answers instead of removing the machine, which a scenario sets to a provider's refusal.
   */
  /**
   Whether the provider already took this machine back, which a scenario sets on the first destroy only: the
   machine leaves the store here, so this destroy answers as a destroy of a name no machine stands under does
   (the stand-in's own absent-machine sentence above, not a provider's captured words).
   */
  const takenAwayOnce = await control({ controlName: 'destroy-taken-away-once', },);
  if (takenAwayOnce === 'yes') {
    await writeControl({
      controlName: 'destroy-taken-away-once',
      text: '',
    },);
    await changeStore({
      change: function removeTakenMachine(machines: readonly Machine[],) {
        return {
          machines: machines
            .filter(function anotherName(machine: Machine,): boolean {
              return machine.name !== name;
            },),
          answer: undefined,
        };
      },
    },);
    console.error(
      (backendWord === 'ovh')
        ? `no mvm-managed OVHcloud instance named ${name}`
        : `stand-in mvm: no machine named ${name} on the ${backendWord} backend`,
    );
    process.exit(1,);
  }
  /**
   What this destroy answers instead of removing the machine, which a scenario sets to a provider's refusal.
   */
  const refusal = await control({ controlName: 'destroy-refusal', },);
  if (refusal !== '') {
    // Made up: no real provider has answered this recipe's delete of a building machine, so this refusal stands for
    // one that has never been captured, and the check reads it as a stand-in rather than as provider behaviour.
    console.error(refusal,);
    process.exit(1,);
  }
  await changeStore({
    change: function removeMachine(machines: readonly Machine[],) {
      return {
        machines: machines
          .filter(function anotherName(machine: Machine,): boolean {
            return machine.name !== name;
          },),
        answer: undefined,
      };
    },
  },);
  // A real `mvm destroy` of a local machine takes the machine's whole folder with it (`package/mvm/cli/src/destroy.ts`,
  // `rm(vmDir, { recursive: true })`), so a check that reads a store sees the machine gone rather than its folders left.
  if (backendWord === 'libvirt') {
    await rm(
      join(
        machineStoreUnder({ home: homedir(), },),
        name,
      ),
      {
        force: true,
        recursive: true,
      },
    );
  }
  /**
   The file a finished destroy appends its machine name to, when a scenario asks to see every destroy finish.
   */
  const finishedMarker = await control({ controlName: 'destroy-finished-marker', },);
  if (finishedMarker !== '')
    await appendFile(
      join(
        root,
        finishedMarker,
      ),
      `${name}\n`,
    );
  console.log(`[info] destroying ${name}`,);
  console.log(`[info] VM ${name} destroyed and gone from the project's listing`,);
  process.exit(0,);
}

if (verb === 'exec') {
  /**
   What this command says before it answers, which a scenario sets to fail the folder step after a create.
   */
  const execSaid = await control({ controlName: 'exec-message', },);
  if (execSaid !== '')
    console.error(execSaid,);
  /**
   What this command prints on standard output, which a scenario sets for a step that reads a probe answer back.
   */
  const execStdout = await control({ controlName: 'exec-stdout', },);
  /**
   What this command exits with, which a scenario sets for a failing step.
   */
  const execExit = await controlNumber({
    controlName: 'exec-exit',
    fallback: 0,
  },);
  // Marker inside mvm's detached guest runner script
  // (`package/mvm/cli/src/backend/gcloud/run-commit-guest-runner.ts`), whose framed records this stand-in answers with
  // a ready and one end status instead of running the guest step.
  if (args.join(' ',)
    .includes('mvm-detached-runner',)) {
    process.stdout
      .write('MVM1 READY\n',);
    if (execStdout !== '')
      process.stdout
        .write(`MVM1 OUT ${Buffer.from(
          execStdout,
          'utf8',
        )
          .toString('base64',)}\n`,);
    process.stdout
      .write(`MVM1 END ${String(execExit,)}\n`,);
    process.exit(0,);
  }
  if (execStdout !== '')
    process.stdout
      .write(`${execStdout}\n`,);
  process.exit(execExit,);
}

console.error(`stand-in mvm: no verb among ${VERBS.join(', ',)} in: ${args.join(' ',)}`,);
process.exit(64,);

//endregion The verbs
