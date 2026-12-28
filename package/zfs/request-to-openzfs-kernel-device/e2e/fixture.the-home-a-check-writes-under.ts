// The home a check of this folder hands the subject it starts, and the reads of what a subject wrote under one.
//
// What:  makes a folder of the check's own under this package's `target/` (or adopts the folder a run names in
//        `CHECK_HOME`), points this process's `HOME`, its four `XDG_` folders and its `TMPDIR` at folders inside it, takes
//        this machine's session bus address out of the environment, and reads the machine store `mvm` keeps under a home.
// Why:   `AGENTS.md` says a state-mutating verification uses disposable fixtures, including a temporary `HOME`, never
//        real or shared state, and that environment-sensitive tests inject disposable homes (rules `THR` and `HOM`). A
//        check's subject here is `mvm`, whose data directory is `homedir()/.local/share/mvm` (`DATA_DIR` in
//        `package/mvm/cli/src/config.ts`) and whose images are under `$XDG_CACHE_HOME/mvm/images` since 2026-11-30, and
//        `mvm` writes into both: `create` makes a machine's folder and the folder its
//        virtiofs share is mounted from (`create.ts`, `mkdir(vmDir)` and `mkdir(sharedDir)`), `push` makes that share
//        folder too (`file-transfer.ts`, `mkdir(sharedDir)`), and a cloud backend makes its own managed keypair under the
//        same data directory (`backend/ovh/ssh-key.ts`, `mkdir(ovhDataDir())`). A subject that inherits the account's
//        home makes those folders in it, which is what issue 6716 records: six `stand-in-…` folders under the account's
//        real store, each holding one empty `shared` folder.
// Why the bus address goes too: a fixture's own `HOME` and `XDG_RUNTIME_DIR` do not keep a program off this machine's
//        session bus, because `DBUS_SESSION_BUS_ADDRESS` is inherited from the run's environment and still names it
//        (`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`; a measurement script that set the two
//        directories and left the address had this machine's user manager start two units for throwaway repositories).
// Why the process's own environment: the recipe's steps reach their subject through `spawnSync` with no `env` of its own
//        (`host` and `hostCapture` in `host-commands.ts`), so the subject inherits this process's environment, and this
//        module is where a check changes it.

import type { Dirent, } from 'node:fs';
import {
  chmod,
  lstat,
  mkdir,
  readdir,
  rm,
  rmdir,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

//region The folder a check's subject is given

/**
 The variable a run uses to name the folder a check's subject is given as its home, so a run that starts a check can
 point every home at one folder it then inspects.

 A check that is given none makes one of its own under this package's `target/`.
 */
export const THE_HOME_A_CHECK_WRITES_UNDER_VARIABLE = 'CHECK_HOME';

/**
 The permission bits the runtime folder is given: `XDG_RUNTIME_DIR` must belong to the account alone, or every program
 that keeps a socket there refuses it.
 */
const OWNER_ONLY_MODE = 0o700;

/**
 The words that stand for an environment variable a run named with no value, which `process.env` reports as empty text.
 */
const NO_VALUE = '';

/**
 The home this process was started with, read once when this module loads, before any check points it elsewhere.

 A check that holds "the subject wrote nothing under the home the check was started with" compares the subject's writes
 against this folder rather than against `homedir()`, which every check here changes on purpose.
 */
const THE_HOME_THIS_PROCESS_WAS_STARTED_WITH: string = process.env
  .HOME
  ?? homedir();

/**
 The folders a check's subject is given, and the reads of what it wrote under them.
 */
export type TheHomeACheckWritesUnder = {
  /**
   The folder holding every folder below, which is the whole of what a subject may write to.
   */
  readonly folder: string;
  /**
   The folder the subject is given as `HOME`.
   */
  readonly home: string;
  /**
   The folder the subject is given as `XDG_RUNTIME_DIR`, which holds its sockets.
   */
  readonly runtime: string;
  /**
   The folder the subject is given as `TMPDIR`, so its scratch files land inside the check's own folder.
   */
  readonly temporary: string;
};

/**
 The home this process was started with.

 @returns the `HOME` the check was begun with, before {@link useTheHomeACheckWritesUnder} changed it

 @example
 ```ts
 machineNamesUnder({ home: theHomeTheCheckWasStartedWith() }); // every machine the account's own store holds
 ```
 */
export function theHomeTheCheckWasStartedWith(): string {
  return THE_HOME_THIS_PROCESS_WAS_STARTED_WITH;
}

/**
 Whether a value a file system call threw says the path is not there.

 @param caught - what the call threw

 @returns whether the operating system answered that nothing holds that path
 */
function isNotThere({ caught, }: { readonly caught: unknown },): boolean {
  return (Error.isError(caught,))
    && ('code' in caught)
    && (caught.code === 'ENOENT');
}

//region The folder a check makes for itself

/**
 The place under this package's `target/` that holds the homes of the checks of this folder.
 */
const CHECK_FOLDERS_PLACE = 'check-homes';

/**
 The age after which a folder of a process that is gone is old enough to remove at the start of a later check.
 */
const ONE_DAY_MILLISECONDS = 24
  * 60
  * 60
  * 1_000;

/**
 The owner's read, write and search bits, given back to a folder before its tree is removed.
 */
const OWNER_FOLDER_MODE = 0o700;

/**
 The absence of a process number in a folder's name.
 */
const NO_PROCESS_NUMBER: unique symbol = Symbol('Process number absent from folder name.');

/**
 Whether one character may stand in the check-name part of a folder's name.

 @param character - the character to classify

 @returns whether it is a lowercase letter, a digit or a hyphen
 */
function isCheckNameCharacter(character: string,): boolean {
  return ((character >= 'a') && (character <= 'z'))
    || ((character >= '0') && (character <= '9'))
    || (character === '-');
}

/**
 The process number a folder name written by this fixture ends with, or the absent marker for another name.

 A name this fixture writes is a check's name of lowercase letters, digits and single hyphens, one dash, and a
 positive whole number of digits.

 @param name - the entry name to read

 @returns the process number, or {@link NO_PROCESS_NUMBER} for another name

 @example
 ```ts
 processNumberInCheckFolderName('probe-1234'); // 1234
 ```
 */
function processNumberInCheckFolderName(name: string,): number | typeof NO_PROCESS_NUMBER {
  /**
   The last dash in the name, which separates its check name from its process number.
   */
  const dash = name.lastIndexOf('-',);
  if (dash <= 0)
    return NO_PROCESS_NUMBER;
  /**
   The check-name part before the last dash.
   */
  const checkName = name.slice(
    0,
    dash,
  );
  /**
   The digits after the last dash.
   */
  const digits = name.slice(dash + 1,);
  if (digits.length === 0)
    return NO_PROCESS_NUMBER;
  if (checkName.startsWith('-',)
    || checkName.endsWith('-',)
    || checkName.includes('--',))
    return NO_PROCESS_NUMBER;
  for (const character of checkName) {
    if (!isCheckNameCharacter(character,))
      return NO_PROCESS_NUMBER;
  }
  for (const character of digits) {
    if ((character < '0') || (character > '9'))
      return NO_PROCESS_NUMBER;
  }
  /**
   The process number the digits spell.
   */
  const pid = Number(digits,);
  if ((!Number.isSafeInteger(pid,)) || (pid <= 0))
    return NO_PROCESS_NUMBER;
  return pid;
}

/**
 Print one line naming a folder that could not be removed and why, never throwing.

 @param folder - the folder a removal was asked to take

 @param caught - what the removal threw
 */
function printOneRemovalFailure({
  folder,
  caught,
}: {
  readonly folder: string;
  readonly caught: unknown;
},): void {
  console.error(`could not remove ${folder}: ${String(caught,)}`,);
}

/**
 Whether a process number no longer names a running process.

 @param pid - the process number a folder's name holds

 @returns whether the operating system answered that no such process exists

 @example
 ```ts
 aProcessIsGone(process.pid); // false
 ```
 */
function aProcessIsGone(pid: number,): boolean {
  try {
    process.kill(
      pid,
      0,
    );
    return false;
  }
  catch (caught) {
    return Error.isError(caught,)
      && ('code' in caught)
      && (caught.code === 'ESRCH');
  }
}

/**
 Give a folder and every folder in its tree back their owner's read, write and search permission.

 Folders beside each other are opened at the same time. An entry is told by its own kind, so a symbolic link is never
 followed.

 @param folder - a real folder, never a link

 @throws What the file system answers when a folder cannot be changed or read.
 */
async function openTheTreeForItsOwner({ folder, }: { readonly folder: string },): Promise<void> {
  /**
   The permission bits the folder has now.
   */
  const { mode, } = await lstat(folder,);
  await chmod(
    folder,
    (mode & 0o7777) | OWNER_FOLDER_MODE,
  );
  /**
   What the folder holds, with the kind of each entry.
   */
  const entries = await readdir(
    folder,
    { withFileTypes: true, },
  );
  await Promise.all(
    entries.filter(function isAFolder(entry: Readonly<Dirent>,): boolean {
      return entry.isDirectory();
    },)
      .map(async function openOne(entry: Readonly<Dirent>,): Promise<void> {
        await openTheTreeForItsOwner({
          folder: join(
            folder,
            entry.name,
          ),
        },);
      },),
  );
}

/**
 Remove one folder and its tree, giving the folders of that tree back their owner's write permission first.

 Symbolic links are never followed: only a real folder is opened, and `rm` removes a link itself rather than anything it
 names. A removal that fails prints one line and returns.

 @param folder - the folder to remove, which may hold folders without write permission

 @example
 ```ts
 await removeACheckFolder({ folder: '/a/check/folder' });
 ```
 */
export async function removeACheckFolder({ folder, }: { readonly folder: string },): Promise<void> {
  try {
    /**
     The folder's own entry, read without following a link.
     */
    const root = await lstat(folder,);
    if (!root.isDirectory())
      return;
    await openTheTreeForItsOwner({ folder, },);
    await rm(
      folder,
      {
        recursive: true,
        force: true,
      },
    );
  }
  catch (caught) {
    if (isNotThere({ caught, },))
      return;
    printOneRemovalFailure({
      folder,
      caught,
    },);
  }
}

/**
 Remove a place when this fixture left it empty.

 @param parent - the place holding the check folders
 */
async function removeThePlaceIfEmpty({ parent, }: { readonly parent: string },): Promise<void> {
  try {
    await rmdir(parent,);
  }
  catch (caught) {
    if (isNotThere({ caught, },)
      || (Error.isError(caught,)
        && ('code' in caught)
        && (caught.code === 'ENOTEMPTY')))
      return;
    printOneRemovalFailure({
      folder: parent,
      caught,
    },);
  }
}

/**
 The entries of a place, or none when the place is not there yet or cannot be read.

 @param parent - the place holding the folders of earlier runs

 @returns the entries with their kinds
 */
async function entriesOfThePlace({ parent, }: { readonly parent: string },): Promise<readonly Dirent[]> {
  try {
    return await readdir(
      parent,
      { withFileTypes: true, },
    );
  }
  catch (caught) {
    if (!isNotThere({ caught, },))
      printOneRemovalFailure({
        folder: parent,
        caught,
      },);
    return [];
  }
}

/**
 Remove one entry of a check-folder place when it is a folder of an earlier run whose process is gone and which is older
 than one day.

 @param parent - the place holding the entry

 @param entry - the entry with its kind

 @param now - the current time in milliseconds
 */
async function removeOneStaleCheckFolder({
  parent,
  entry,
  now,
}: {
  readonly parent: string;
  readonly entry: Readonly<Dirent>;
  readonly now: number;
},): Promise<void> {
  if (!entry.isDirectory())
    return;
  /**
   The process number the folder's name ends with, or the absent marker for another name.
   */
  const pid = processNumberInCheckFolderName(entry.name,);
  if (pid === NO_PROCESS_NUMBER)
    return;
  /**
   The folder the entry names.
   */
  const folder = join(
    parent,
    entry.name,
  );
  try {
    /**
     The entry's own stat, read without following a link.
     */
    const stat = await lstat(folder,);
    if ((!stat.isDirectory())
      || ((now - stat.mtimeMs) <= ONE_DAY_MILLISECONDS)
      || (!aProcessIsGone(pid,)))
      return;
    await removeACheckFolder({ folder, },);
  }
  catch (caught) {
    if (!isNotThere({ caught, },))
      printOneRemovalFailure({
        folder,
        caught,
      },);
  }
}

/**
 Remove the folders of earlier runs in one check-folder place whose process is gone and which are older than one day.

 Only a real folder whose name is one this fixture writes (`<name>-<number>`) is considered, never a link and never
 another name. Each removal is its own attempt, so one failure prints one line and leaves the rest to run.

 @param parent - the place holding the folders of earlier runs

 @param now - the current time in milliseconds, from the check that asks

 @example
 ```ts
 await removeStaleCheckFolders({ parent: '/a/target/check-homes' });
 ```
 */
export async function removeStaleCheckFolders({
  parent,
  now = Date.now(),
}: {
  readonly parent: string;
  readonly now?: number;
},): Promise<void> {
  /**
   The entries of the place, none when it is not there yet.
   */
  const entries = await entriesOfThePlace({ parent, },);
  await Promise.all(entries.map(async function removeOne(entry: Readonly<Dirent>,): Promise<void> {
    await removeOneStaleCheckFolder({
      parent,
      entry,
      now,
    },);
  },),);
}

/**
 Remove the folder of a green run and then its place when that left it empty; neither step throws.

 @param folder - the folder the run owned

 @param parent - the place holding it
 */
async function removeTheFolderAndItsEmptyPlace({
  folder,
  parent,
}: {
  readonly folder: string;
  readonly parent: string;
},): Promise<void> {
  await removeACheckFolder({ folder, },);
  await removeThePlaceIfEmpty({ parent, },);
}

/**
 Make a folder of a check's own under a place in this package's `target/`, sweep the old folders of that place, and
 remove this folder when the process ends with status 0.

 The folder is named `<name>-<number>` with this process's number, so an earlier run's folder whose process is gone
 and which is older than one day can be told apart from a live or young one. A red run keeps its folder for a reader;
 a removal that fails prints one line and never changes the check's status. The removal runs at Node's `beforeExit`,
 which can still wait for it and which neither a crash nor `process.exit` reaches, so both keep the folder.

 @param name - what the folder is for, in the words of the check that asks for it

 @param place - the folder under `target/` that holds this check's place

 @param targetFolder - the package's `target/` when absent

 @returns the folder this check owns

 @example
 ```ts
 const work = await useACheckFolder({ name: 'create-the-machine-step-check', place: 'create-the-machine-step-check' });
 ```
 */
export async function useACheckFolder({
  name,
  place,
  targetFolder = join(
    import.meta.dirname,
    '..',
    'target',
  ),
}: {
  readonly name: string;
  readonly place: string;
  readonly targetFolder?: string;
},): Promise<string> {
  /**
   The place holding the folders of earlier runs.
   */
  const parent = join(
    targetFolder,
    place,
  );
  await removeStaleCheckFolders({ parent, },);
  /**
   The folder this check owns, which holds the process's number so two runs never share it.
   */
  const folder = join(
    parent,
    `${name}-${String(process.pid,)}`,
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  process.once(
    'beforeExit',
    function removeTheFolderOfAGreenRun(code: number,): void {
      if (code === 0)
        void removeTheFolderAndItsEmptyPlace({
          folder,
          parent,
        },);
    },
  );
  return folder;
}

//endregion The folder a check makes for itself

/**
 Make the folders a check's subject is given, or adopt the folder a run named in
 {@link THE_HOME_A_CHECK_WRITES_UNDER_VARIABLE}.

 @param name - what the folder is for, in the words of the check that asks for it; a folder a run named wins over it

 @param targetFolder - the package's `target/` when absent, which a check's temporary target names in a control

 @returns every folder the subject may write to

 @example
 ```ts
 theHomeACheckWritesUnder({ name: 'create-the-machine-step' });
 ```
 */
export async function theHomeACheckWritesUnder({
  name,
  targetFolder,
}: {
  readonly name: string;
  readonly targetFolder?: string;
},): Promise<TheHomeACheckWritesUnder> {
  /**
   The folder the run named, or empty text when it named none.
   */
  const named: string = process.env[THE_HOME_A_CHECK_WRITES_UNDER_VARIABLE] ?? NO_VALUE;
  /**
   The folder this check's subject is given, which a folder named by the run wins over and which otherwise holds the
   process's number so two runs of one check never share a store.
   */
  const folder = (named === NO_VALUE)
    ? await useACheckFolder({
      name,
      place: CHECK_FOLDERS_PLACE,
      ...((targetFolder === undefined) ? {} : { targetFolder, }),
    },)
    : named;
  /**
   The folder the subject is given as `HOME`.
   */
  const home = join(
    folder,
    'home',
  );
  /**
   The folder the subject is given as `XDG_RUNTIME_DIR`, which a program that keeps a socket needs to own.
   */
  const runtime = join(
    folder,
    'runtime',
  );
  /**
   The folder the subject is given as `TMPDIR`.
   */
  const temporary = join(
    folder,
    'tmp',
  );
  await Promise.all([
    home,
    runtime,
    temporary,
    join(
      folder,
      'cache',
    ),
    join(
      folder,
      'config',
    ),
    join(
      folder,
      'data',
    ),
    join(
      folder,
      'state',
    ),
  ].map(async function oneFolder(each: string,): Promise<void> {
    await mkdir(
      each,
      { recursive: true, },
    );
  },));
  await chmod(
    runtime,
    OWNER_ONLY_MODE,
  );
  return {
    folder,
    home,
    runtime,
    temporary,
  };
}

/**
 The environment a check's subject is given: its home, its four `XDG_` folders and its `TMPDIR`, and no session bus
 address.

 Two ways of handing it over are here because the checks start their subject two ways: the recipe's steps reach `mvm`
 through `spawnSync` with no `env` of its own (`host` and `hostCapture` in `host-commands.ts`), so
 {@link pointTheSubjectAtIt} gives it to this process, and the module-step checks hand their `sh` a record of their own,
 so they spread this one into it.

 @param folders - the folders {@link theHomeACheckWritesUnder} made or adopted

 @returns the variables a subject may write under, and nothing of this machine's session bus

 @example
 ```ts
 theEnvironmentTheSubjectIsGiven({ folders: theHomeACheckWritesUnder({ name: 'a-check' }) });
 ```
 */
export function theEnvironmentTheSubjectIsGiven({
  folders,
}: {
  readonly folders: TheHomeACheckWritesUnder;
},): Readonly<Record<string, string>> {
  return {
    HOME: folders.home,
    TMPDIR: folders.temporary,
    TMP: folders.temporary,
    XDG_CACHE_HOME: join(
      folders.folder,
      'cache',
    ),
    XDG_CONFIG_HOME: join(
      folders.folder,
      'config',
    ),
    XDG_DATA_HOME: join(
      folders.folder,
      'data',
    ),
    XDG_RUNTIME_DIR: folders.runtime,
    XDG_STATE_HOME: join(
      folders.folder,
      'state',
    ),
  };
}

/**
 Point this process's environment at the folders a check's subject is given: its home, its four `XDG_` folders, its
 `TMPDIR`, and no session bus address.

 Every subject the recipe's steps start inherits this process's environment (`host` and `hostCapture` in
 `host-commands.ts` pass no `env` of their own), so this is where a check's subject stops reaching the account's home.

 @param folders - the folders {@link theHomeACheckWritesUnder} made or adopted

 @example
 ```ts
 pointTheSubjectAtIt({ folders: theHomeACheckWritesUnder({ name: 'a-check' }) });
 ```
 */
export function pointTheSubjectAtIt({
  folders,
}: {
  readonly folders: TheHomeACheckWritesUnder;
},): void {
  for (const [variable, value,] of Object.entries(theEnvironmentTheSubjectIsGiven({ folders, },)))
    process.env[variable] = value;
  // The address is the run's, not the fixture's: a subject that kept it would ask this machine's user manager for a
  // unit, in the account's own session, whatever its `HOME` and `XDG_RUNTIME_DIR` said.
  delete process.env
    .DBUS_SESSION_BUS_ADDRESS;
}

/**
 The one call a check of this folder makes: make (or adopt) the folders its subject is given, and point the process's
 environment at them.

 @param name - what the folder is for, in the words of the check that asks for it

 @param targetFolder - the package's `target/` when absent, which a check's temporary target names in a control

 @returns every folder the check's subject may write to

 @example
 ```ts
 const folders = useTheHomeACheckWritesUnder({ name: 'create-the-machine-step' });
 ```
 */
export async function useTheHomeACheckWritesUnder({
  name,
  targetFolder,
}: {
  readonly name: string;
  readonly targetFolder?: string;
},): Promise<TheHomeACheckWritesUnder> {
  /**
   The folders this check's subject is given, made or adopted before anything is pointed at them.
   */
  const folders = await theHomeACheckWritesUnder({
    name,
    ...((targetFolder === undefined) ? {} : { targetFolder, }),
  },);
  pointTheSubjectAtIt({ folders, },);
  return folders;
}

//endregion The folder a check's subject is given

//region Reading what a subject wrote under a home

/**
 The folder `mvm` keeps its machines in, under a home (`DATA_DIR` and `VMS_DIR` in `package/mvm/cli/src/config.ts`).

 @param home - the home a subject was given

 @returns the machine store's own path, whether or not it is there

 @example
 ```ts
 machineStoreUnder({ home: '~' }); // '~/.local/share/mvm/vms'
 ```
 */
export function machineStoreUnder({ home, }: { readonly home: string },): string {
  return join(
    home,
    '.local',
    'share',
    'mvm',
    'vms',
  );
}

/**
 Every machine `mvm` holds under a home, one name per folder of its store.

 @param home - the home whose store is read

 @returns the machine names the store holds, in order, and none when the store is not there at all

 @example
 ```ts
 machineNamesUnder({ home: '~' }); // ['guest-a']
 ```
 */
export async function machineNamesUnder({ home, }: {
  readonly home: string;
},): Promise<readonly string[]> {
  try {
    return (await readdir(machineStoreUnder({ home, },),)).toSorted();
  }
  catch (caught) {
    if (isNotThere({ caught, },))
      return [];
    throw caught;
  }
}

/**
 Every path a folder holds, itself excluded, read once.

 @param folder - the folder to read

 @returns every path under it, in order, and none when the folder is not there at all

 @example
 ```ts
 pathsUnder({ folder: '~/.local/share/mvm/vms' }); // ['guest-a', 'guest-a/shared']
 ```
 */
export async function pathsUnder({ folder, }: {
  readonly folder: string;
},): Promise<readonly string[]> {
  try {
    return (await readdir(
      folder,
      {
        encoding: 'utf8',
        recursive: true,
      },
    )).toSorted();
  }
  catch (caught) {
    if (isNotThere({ caught, },))
      return [];
    throw caught;
  }
}

/**
 The paths a folder gained between two readings of it.

 @param before - every path the folder held earlier

 @param after - every path the folder holds now

 @returns the paths the later reading holds and the earlier one did not

 @example
 ```ts
 pathsGained({ before: [], after: ['guest-a',] }); // ['guest-a']
 ```
 */
export function pathsGained({
  before,
  after,
}: {
  readonly before: readonly string[];
  readonly after: readonly string[];
},): readonly string[] {
  /**
   Every path the earlier reading held, so one lookup answers for each path the later reading holds.
   */
  const earlier = new Set(before,);
  return after.filter(function isNew(path: string,): boolean {
    return !earlier.has(path,);
  },);
}

//endregion Reading what a subject wrote under a home
