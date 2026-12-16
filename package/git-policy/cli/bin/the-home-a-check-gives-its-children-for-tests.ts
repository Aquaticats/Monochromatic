/**
 The home a check of this package's `e2e/` gives the children it starts, and the home a guest driver reads the host's own
 side of a guest's share under.

 What:  makes a folder of the check's own (or adopts the folder a run names in `CHECK_HOME`), answers the environment a
        child of the check is given from it, answers the environment a guest driver's own children are given, and answers
        the home a guest driver reads a guest's shared folder under.
 Why:   `AGENTS.md` says a state-mutating verification uses disposable fixtures, including a temporary `HOME`, never real
        or shared state (rule `THR`), and that environment-sensitive tests inject disposable homes (rule `HOM`). What a
        check of this folder starts is a guest driver, and a driver starts `mvm`, whose local `create` makes a machine's
        folder and the folder its share is mounted from under `homedir()`
        (`package/mvm/cli/src/create.ts:170`, `mkdir(vmDir)`, and `:257`, `mkdir(sharedDir)`; `VMS_DIR` is under
        `DATA_DIR`, `homedir()/.local/share/mvm`, in `package/mvm/cli/src/config.ts`). That is what issue 6716 records:
        six `stand-in-…` folders in the account's real store, each holding one empty `shared` folder.
 Why the home travels as a value: a check changes neither this process's environment nor anything else process-wide
        (`doc/how-to-write-this-packages-code-and-tests.md`, "Nothing a test changes may be process-wide"), so the
        folders are made once, the environment is built from them as a record, and the record is handed to each child
        where that child is started (`bin/mvm-guest-step-command.ts`, `bin/mvm-guest-detached-script.ts`).
 Why `CHECK_HOME` is the recipe's own name: every check of the ZFS recipe's folder is handed its home through it
        (`package/zfs/request-to-openzfs-kernel-device/e2e/fixture.the-home-a-check-writes-under.ts`,
        `THE_HOME_A_CHECK_WRITES_UNDER_VARIABLE`), so a run that inspects one home inspects a check of either folder the
        same way.
 A run that names no folder is a real run: a guest driver reads the account's own home, as it always has, and its
        children are given this process's own environment unchanged.

 @example
 ```ts
 const house = await theHomeACheckGivesItsChildren({ name: 'guest-drivers-ask-whether-their-guest-is-listed' });
 await runGateCommand({ program: process.execPath, args: [driver,], environment: theEnvironmentItsChildrenAreGiven({ folders: house }) });
 ```
 */
import {
  chmod,
  mkdir,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  environmentACheckChildIsGiven,
  environmentAFixtureChildMayInherit,
} from './fixture-git-environment-for-tests.ts';

/**
 The variable a run uses to name the folder a check's children are given as their home, which is the variable the ZFS
 recipe's own checks read.

 A check that is given none makes one of its own under this package's `target/check-homes/`.
 */
export const THE_HOME_A_CHECK_GIVES_ITS_CHILDREN_VARIABLE = 'CHECK_HOME';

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
 The folders a check's children are given, and the reads of what they wrote under them.
 */
export type TheHomeACheckGivesItsChildren = {
  /**
   The folder holding every folder below, which is the whole of what a child may write to.
   */
  readonly folder: string;
  /**
   The folder a child is given as `HOME`.
   */
  readonly home: string;
  /**
   The folder a child is given as `XDG_RUNTIME_DIR`, which holds its sockets.
   */
  readonly runtime: string;
  /**
   The folder a child is given as `TMPDIR`, so its scratch files land inside the check's own folder.
   */
  readonly temporary: string;
};

/**
 What this process's own environment says about the folder a run named for the children of a check: the folder itself, or
 the word that says the run is a real one and named none.
 */
export type TheFolderARunNamedForTheChildrenOfACheck =
  | {
    readonly kind: 'this-run-named-a-folder';
    readonly folder: string;
  }
    | { readonly kind: 'this-run-named-none' };

/**
 What a run named for the children of a check.

 @returns the folder the run named, or the word that says it named none, which is a real run

 @example
 ```ts
 theFolderTheRunNamedForTheChildrenOfACheck(); // { kind: 'this-run-named-a-folder', folder: '/a/folder' }
 ```
 */
export function theFolderTheRunNamedForTheChildrenOfACheck(): TheFolderARunNamedForTheChildrenOfACheck {
  /**
   The folder this process's own environment names, which is the run's word rather than a check's.
   */
  const named = process.env[THE_HOME_A_CHECK_GIVES_ITS_CHILDREN_VARIABLE];
  if ((named === undefined) || (named === NO_VALUE))
    return { kind: 'this-run-named-none', };
  return {
    kind: 'this-run-named-a-folder',
    folder: named,
  };
}

/**
 Make the folders a check's children are given, or adopt the folder a run named in
 {@link THE_HOME_A_CHECK_GIVES_ITS_CHILDREN_VARIABLE}.

 @param name - what the folder is for, in the words of the check that asks for it; a folder a run named wins over it

 @returns every folder a child of that check may write to

 @example
 ```ts
 theHomeACheckGivesItsChildren({ name: 'guest-drivers-ask-whether-their-guest-is-listed' });
 ```
 */
export async function theHomeACheckGivesItsChildren({
  name,
}: {
  readonly name: string;
},): Promise<TheHomeACheckGivesItsChildren> {
  /**
   What the run named, which is this check's own answer when it named nothing.
   */
  const named = theFolderTheRunNamedForTheChildrenOfACheck();
  /**
   The folder this check's children are given, which a folder named by the run wins over and which otherwise holds the
   process's number so two runs of one check never share a store.
   */
  const folder = (named.kind === 'this-run-named-a-folder')
    ? named.folder
    : join(
      import.meta.dirname,
      '..',
      'target',
      'check-homes',
      `${name}-${String(process.pid,)}`,
    );
  /**
   The folder a child is given as `HOME`.
   */
  const home = join(
    folder,
    'home',
  );
  /**
   The folder a child is given as `XDG_RUNTIME_DIR`, which a program that keeps a socket needs to own.
   */
  const runtime = join(
    folder,
    'runtime',
  );
  /**
   The folder a child is given as `TMPDIR`.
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
 The environment a check's children are given: the home, the four `XDG_` folders and the `TMPDIR` of the check's own, the
 folder the run named, and no session bus address.

 The folder the run named is handed on as well as the home, because a guest driver reads its own host's side of a share
 under the same word (`bin/the-home-a-check-gives-its-children-for-tests.ts`) and hands it to its children in turn.

 @param folders - the folders {@link theHomeACheckGivesItsChildren} made or adopted

 @returns the variables a child may write under, and nothing of this machine's session bus

 @example
 ```ts
 theEnvironmentItsChildrenAreGiven({ folders: await theHomeACheckGivesItsChildren({ name: 'a-check' }) });
 ```
 */
export function theEnvironmentItsChildrenAreGiven({
  folders,
}: {
  readonly folders: TheHomeACheckGivesItsChildren;
},): NodeJS.ProcessEnv {
  return {
    ...environmentACheckChildIsGiven(folders,),
    [THE_HOME_A_CHECK_GIVES_ITS_CHILDREN_VARIABLE]: folders.folder,
  };
}

/**
 What a guest driver's own children are given: the environment of the home a run named, or the word that says the run is a
 real one and leaves this process's own environment standing.
 */
export type TheEnvironmentAGuestDriversChildIsGiven =
  | {
    readonly kind: 'this-run-named-a-home';
    readonly variables: Readonly<NodeJS.ProcessEnv>;
  }
    | { readonly kind: 'this-run-named-none' };

/**
 What a guest driver gives each child it starts: the environment of the home a run named, or the word that says the run
 named none and the child inherits this process's own.

 A driver's children are `mvm` and the recipe's own step, both started with no environment of their own
 (`bin/mvm-guest-step-command.ts`), so a check that hands the driver a home would otherwise still leave them the
 driver's: this is what gives them the check's. A driver a person runs names no folder, so its children are given this
 process's own environment and no behaviour of a real run changes.

 @returns the variables a child of the driver may write under, or the word that says it is given this process's own

 @example
 ```ts
 const given = await environmentAGuestDriversChildIsGiven();
 spawn('mvm', ['list',], { env: (given.kind === 'this-run-named-a-home') ? given.variables : undefined });
 ```
 */
export async function environmentAGuestDriversChildIsGiven(): Promise<TheEnvironmentAGuestDriversChildIsGiven> {
  /**
   What the run named, which is nothing at all for a real one.
   */
  const named = theFolderTheRunNamedForTheChildrenOfACheck();
  if (named.kind === 'this-run-named-none')
    return { kind: 'this-run-named-none', };
  /**
   The folders the run named, which a check's own children are given as well.
   */
  const folders = await theHomeACheckGivesItsChildren({ name: 'a-guest-driver-starts-its-children', },);
  return {
    kind: 'this-run-named-a-home',
    variables: {
      ...environmentAFixtureChildMayInherit(),
      ...theEnvironmentItsChildrenAreGiven({ folders, },),
    },
  };
}

/**
 The home a guest driver reads the host's own side of a guest's share under: the one the run named, or the account's own
 when it named none.

 The host's side of a guest's shared folder is `~/.local/share/mvm/vms/<guest>/shared/` for a real run, and the check's
 own home for a run a check started, which is the same folder a subject handed that home makes.

 @returns the home that guest's store stands under

 @example
 ```ts
 const home = await theHomeAGuestDriverReadsTheShareUnder(); // '/home/somebody' for a real run
 ```
 */
export async function theHomeAGuestDriverReadsTheShareUnder(): Promise<string> {
  /**
   What the run named, which is nothing at all for a real one.
   */
  const named = theFolderTheRunNamedForTheChildrenOfACheck();
  if (named.kind === 'this-run-named-none')
    return homedir();
  return (await theHomeACheckGivesItsChildren({ name: 'a-guest-driver-starts-its-children', },)).home;
}
