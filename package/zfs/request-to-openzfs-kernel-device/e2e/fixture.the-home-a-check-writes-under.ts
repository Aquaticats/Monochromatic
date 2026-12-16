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

import {
  chmod,
  mkdir,
  readdir,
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

/**
 Make the folders a check's subject is given, or adopt the folder a run named in
 {@link THE_HOME_A_CHECK_WRITES_UNDER_VARIABLE}.

 @param name - what the folder is for, in the words of the check that asks for it; a folder a run named wins over it

 @returns every folder the subject may write to

 @example
 ```ts
 theHomeACheckWritesUnder({ name: 'create-the-machine-step' });
 ```
 */
export async function theHomeACheckWritesUnder({ name, }: {
  readonly name: string;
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
    ? join(
      import.meta.dirname,
      '..',
      'target',
      'check-homes',
      `${name}-${String(process.pid,)}`,
    )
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

 @returns every folder the check's subject may write to

 @example
 ```ts
 const folders = useTheHomeACheckWritesUnder({ name: 'create-the-machine-step' });
 ```
 */
export async function useTheHomeACheckWritesUnder({ name, }: {
  readonly name: string;
},): Promise<TheHomeACheckWritesUnder> {
  /**
   The folders this check's subject is given, made or adopted before anything is pointed at them.
   */
  const folders = await theHomeACheckWritesUnder({ name, },);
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
 machineStoreUnder({ home: '/a/home' }); // '/a/home/.local/share/mvm/vms'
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
 machineNamesUnder({ home: '/a/home' }); // ['guest-a']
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
 pathsUnder({ folder: '/a/home/.local/share/mvm/vms' }); // ['guest-a', 'guest-a/shared']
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
