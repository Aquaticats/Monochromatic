/**
 Holds that every check of this package that reaches a stand-in `mvm` is started with a home of the run's own, and that none
 of them writes a machine under it.

 What:
  Every unit test file of `bin/` and `e2e/` whose text imports one of the package's stand-in `mvm` modules is started as
  this control's own child, each with a home the control watches (its `HOME`, `TMPDIR` and four `XDG_` folders inside it,
  and no session bus address) and a folder it is handed through `CHECK_HOME`. Each child runs once, and two things are read
  of it: that it ended 0, and that it made no machine in the store under the home it was started with.

  What that does not hold: a check whose subjects write no machine at all can lose its own hand-over of the run's folder,
  and this reading stays green because nothing of its own writes there.
  `e2e/a-check-gives-its-children-a-home.unit.test.ts` holds the hand-over for the three drivers a host-side check starts,
  and the paragraph "The home a run starts every check with" of `e2e/README.md` names what this reading covers.

 Why:
  `AGENTS.md` says a state-mutating verification uses disposable fixtures, including a temporary `HOME`, never real or
  shared state (rule `THR`), and that environment-sensitive tests inject disposable homes (rule `HOM`). A check of this
  package that reaches `mvm` reaches a program whose local `create` makes a machine's folder and the folder its share is
  mounted from under `homedir()` (`DATA_DIR` is `homedir()/.local/share/mvm` and `VMS_DIR` its `vms` folder,
  `package/mvm/cli/src/config.ts`; `mkdir(vmDir)` and `mkdir(sharedDir)`, `package/mvm/cli/src/create.ts`). That is what
  issue 6716 records: six `stand-in-…` folders under the account's real store, each holding one empty `shared` folder, and
  a round's script, which started the folder's guest drivers with the account's home, is what made them.

  The checks that reach a stand-in `mvm` were covered one by one where each hands its children a home
  (`e2e/a-check-gives-its-children-a-home.unit.test.ts` holds the three drivers a host-side check starts), but nothing
  watched every check of the package, which is the half of issue 6716 that was still open on 2026-12-06. This file is that
  watch, in the shape the ZFS recipe's own control has
  (`package/zfs/request-to-openzfs-kernel-device/e2e/the-home-a-check-writes-under.check.ts` since `308ca0c1a4`): a run
  that starts every check with a throwaway home standing in for the account's reads no machine under it, and a run that
  takes the home away from a check reads one there, named by the check that wrote it.

 Why the checks are found in the tree rather than listed here:
  a check written beside these is covered the day it lands, and no list goes stale. What the reading covers is a unit test
  file under `bin/` or `e2e/` whose text imports a module whose specifier names `stand-in-mvm`; a check that reaches `mvm`
  through some other route, or a check in a third folder of this package, is missed by it, and `e2e/README.md` says so
  where a reader meets the control.

 Why the two arms that prove the reading are here:
  a control whose reading can never see a machine would pass every tree (`AGENTS.md` rule `QPC`). The stand-in subject
  those arms start writes the two folders a local `create` makes, once with no folder handed to it, which lands under the
  home it was started with, and once with a folder handed to it, which lands there and nothing under the home it was
  started with.

 Why the run's own `CHECK_HOME` does not decide where this control watches:
  the watched home stands in for the account's own, which is this control's throwaway and never the folder a run named to
  inspect. The word reaches each check as the folder that check is handed instead, so a run that names one folder still
  reads every check's write in that folder and no check's write in the account's home.

 No guest, no machine and no provider is reached: the checks this control starts answer `mvm` from the package's stand-in
 programs, and the stand-in subject is this file's own.
 */
import { type ChildProcess, spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  chmod,
  mkdir,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  environmentACheckChildIsGiven,
} from '../bin/fixture-git-environment-for-tests.ts';
import { stopProcessGroup, } from '../bin/process-group-stop.ts';
import { sourceTreeFiles, } from '../bin/source-tree-files.ts';
import {
  THE_HOME_A_CHECK_GIVES_ITS_CHILDREN_VARIABLE,
} from '../bin/the-home-a-check-gives-its-children-for-tests.ts';

//region The checks this control starts

/**
 The folder this package keeps its TypeScript code in, which is the working folder every check of it is started in.
 */
const THE_PACKAGE_FOLDER = join(
  import.meta.dirname,
  '..',
);

/**
 The folders of this package the checks are read from, named as the walk's two roots.

 A unit test file of a third folder is not read by this control, and `e2e/README.md` says so where a reader meets it.
 */
const THE_FOLDERS_THE_CHECKS_ARE_READ_FROM: readonly string[] = [
  'bin',
  'e2e',
];

/**
 The ending every unit test file of this package has, which is what says a file the walk found could be a check here.
 */
const THE_CHECK_FILE_ENDING = '.unit.test.ts';

/**
 The import that says a check reaches one of the package's stand-in `mvm` modules: a specifier of its own file's folder
 that names `stand-in-mvm`.

 Both stand-in modules are named so (`bin/stand-in-mvm-for-tests.ts` and
 `bin/stand-in-mvm-that-runs-in-a-folder-for-tests.ts`), and a check that reaches `mvm` some other way names neither.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- one import specifier read in a file of a few hundred kilobytes at most; the pattern is two literal runs around character classes that each consume one character at a time, so the scan is linear and cannot backtrack.
const THE_IMPORT_THAT_REACHES_A_STAND_IN_MVM = /from '\.[^']*stand-in-mvm[^']*'/u;

/**
 This file, which no run of this control starts: a check of this file would start this file again.

 It imports no stand-in `mvm` and so is found by no reading here; the exclusion is what keeps that true if an edit adds one.
 */
const THIS_FILE = join(
  import.meta.dirname,
  'a-check-that-reaches-a-stand-in-mvm-writes-under-no-watched-home.unit.test.ts',
);

/**
 The folder this control works in, which holds the process's number so two runs never read each other's store.
 */
const WORK = join(
  THE_PACKAGE_FOLDER,
  'target',
  'a-check-that-reaches-a-stand-in-mvm-writes-under-no-watched-home',
  String(process.pid,),
);

/**
 Milliseconds one check this control starts may run before this control ends it and its group.

 The six checks of 2026-12-06 took 0.4 s to 2.5 s each when this control's own reading was first measured, so a minute is
 more than twenty times what one costs; a check still running then is one this control has to end rather than wait for.

 It ends a check that hangs and says nothing about a slow one: `bin/native-rented-commit-fetch.unit.test.ts` took 2 s and
 48 s alone on 2026-12-16, by how busy the computer was, and was ended at the 60 s that stood here.
 */
const ONE_CHECK_MILLISECONDS = 300_000;

/**
 One check of this package that reaches a stand-in `mvm`, as the walk found it.
 */
type ACheckThatReachesAStandInMvm = {
  /**
   The check's absolute path.
   */
  readonly file: string;
  /**
   The check's path from the package folder, which every claim about it names.
   */
  readonly named: string;
};

/**
 One unit test file the walk found, and whether its own text imports a stand-in `mvm`.
 */
type AUnitTestFileTheWalkFound = {
  /**
   The file's absolute path.
   */
  readonly file: string;
  /**
   Whether its text imports a module whose specifier names `stand-in-mvm`, which is what names it a check here.
   */
  readonly reachesAStandInMvm: boolean;
};

/**
 The name one check's folders are given, which is its path without the package's own and without a separator a file name
 could not hold.

 @param named - the check's path from the package folder

 @returns that path as one file name

 @example
 ```ts
 folderNameOf({ named: 'bin/native-rented-gate.unit.test.ts' }); // 'bin-native-rented-gate-unit-test-ts'
 ```
 */
function folderNameOf({ named, }: { readonly named: string },): string {
  return named
    .split('/',)
    .join('-',)
    .split('.',)
    .join('-',);
}

/**
 Every check of this package that reaches a stand-in `mvm`, read from the tree.

 A file is a check here where it ends {@link THE_CHECK_FILE_ENDING} and its text imports a module whose specifier names
 `stand-in-mvm`; {@link THIS_FILE} is left out whatever it holds.

 @returns every such check, in path order

 @example
 ```ts
 const checks = await everyCheckThatReachesAStandInMvm(); // ['bin/native-rented-gate.unit.test.ts', ...]
 ```
 */
async function everyCheckThatReachesAStandInMvm(): Promise<readonly ACheckThatReachesAStandInMvm[]> {
  /**
   Every file of the two folders the checks are read from, each read once and never through a link
   (`bin/source-tree-files.ts`, which is the package's own walk of a source tree).
   */
  const everyFile = (await Promise.all(THE_FOLDERS_THE_CHECKS_ARE_READ_FROM.map(async function oneFolder(folder: string,) {
    return await sourceTreeFiles({ root: join(THE_PACKAGE_FOLDER, folder,), },);
  },))).flat();
  /**
   The files that could be a check: the ones ending as a unit test file does, and not this one.
   */
  const candidates = everyFile.filter(function isACandidate(file: string,): boolean {
    return file.endsWith(THE_CHECK_FILE_ENDING,)
      && (file !== THIS_FILE);
  },);
  /**
   Each candidate, with the answer of its own text read once.
   */
  const read = await Promise.all(candidates.map(async function namedByItsImport(file: string,): Promise<AUnitTestFileTheWalkFound> {
    return {
      reachesAStandInMvm: THE_IMPORT_THAT_REACHES_A_STAND_IN_MVM.test(await readFile(
        file,
        'utf8',
      ),),
      file,
    };
  },));
  return read
    .filter(function reachesOne(candidate: AUnitTestFileTheWalkFound,): boolean {
      return candidate.reachesAStandInMvm;
    },)
    .map(function oneCheck(candidate: AUnitTestFileTheWalkFound,): ACheckThatReachesAStandInMvm {
      return {
        file: candidate.file,
        named: candidate.file.slice(THE_PACKAGE_FOLDER.length + 1,),
      };
    },)
    .toSorted(function byPath(left: ACheckThatReachesAStandInMvm, right: ACheckThatReachesAStandInMvm,): number {
      return left.named.localeCompare(right.named,);
    },);
}

//endregion The checks this control starts

//region The machine store under a home

/**
 The folder `mvm` keeps its machines in, under a home (`DATA_DIR` and `VMS_DIR` in `package/mvm/cli/src/config.ts`).
 */
const MACHINE_STORE_FROM_A_HOME: readonly string[] = [
  '.local',
  'share',
  'mvm',
  'vms',
];

/**
 The name of the machine the two arms that prove the reading make, which is made up and names no machine anywhere.
 */
const THE_MACHINE_NAME = 'zh-r1';

/**
 The two paths a local `mvm create` makes under a home's store: the machine's own folder and the folder its share is
 mounted from (`mkdir(vmDir)` and `mkdir(sharedDir)` in `package/mvm/cli/src/create.ts`).
 */
const THE_TWO_FOLDERS_A_LOCAL_CREATE_MAKES: readonly string[] = [
  THE_MACHINE_NAME,
  join(
    THE_MACHINE_NAME,
    'shared',
  ),
];

/**
 Whether a value a file system call threw says the path is not there.

 A store no subject wrote is a folder that does not exist, and that is an answer rather than a refusal: a reading that
 took it as an error could never hold that nothing was written.

 @param caught - what the call threw

 @returns whether the operating system answered that nothing holds that path
 */
function isNotThere({ caught, }: { readonly caught: unknown },): boolean {
  return (Error.isError(caught,))
    && ('code' in caught)
    && (caught.code === 'ENOENT');
}

/**
 The machine store under one home, whether or not it is there.

 @param home - the home whose store is named

 @returns the store's own path under that home

 @example
 ```ts
 machineStoreUnder({ home: '/a/home' }); // '/a/home/.local/share/mvm/vms'
 ```
 */
function machineStoreUnder({ home, }: { readonly home: string },): string {
  return join(
    home,
    ...MACHINE_STORE_FROM_A_HOME,
  );
}

/**
 Every path under a folder, itself excluded, and none when the folder is not there at all.

 @param folder - the absolute path to read

 @returns every path under it, in order, and none when it is not there

 @example
 ```ts
 pathsUnder({ folder: '/a/home/.local/share/mvm/vms' }); // ['zh-r1', 'zh-r1/shared']
 ```
 */
async function pathsUnder({ folder, }: { readonly folder: string },): Promise<readonly string[]> {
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
 pathsGained({ before: [], after: ['zh-r1',] }); // ['zh-r1']
 ```
 */
function pathsGained({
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

/**
 Every path the machine store under one home holds.

 @param home - the home whose store is read

 @returns every path under that home's store, in order, and none when the store is not there

 @example
 ```ts
 storeUnder({ home: '/a/home' }); // ['zh-r1', 'zh-r1/shared']
 ```
 */
async function storeUnder({ home, }: { readonly home: string },): Promise<readonly string[]> {
  return await pathsUnder({ folder: machineStoreUnder({ home, },), },);
}

//endregion The machine store under a home

//region The home one check is started with, and the folder it is handed

/**
 The permission bits the runtime folder is given: `XDG_RUNTIME_DIR` must belong to the account alone, or every program
 that keeps a socket there refuses it.
 */
const OWNER_ONLY_MODE = 0o700;

/**
 The folder one check is started with as its home, and the folders inside it a program keeps its state in.

 The home stands in for the account's own: it is this control's throwaway, and it is never the folder a run named, because
 what a run names is the folder a check is handed rather than the home it is watched under.
 */
type TheHomeACheckIsStartedWith = {
  /**
   The folder holding every folder below, which is the whole of what a check started here may write to.
   */
  readonly folder: string;
  /**
   The folder the check is given as `HOME`, and whose store this control reads.
   */
  readonly home: string;
  /**
   The folder the check is given as `XDG_RUNTIME_DIR`, which must belong to the account alone.
   */
  readonly runtime: string;
  /**
   The folder the check is given as `TMPDIR`.
   */
  readonly temporary: string;
};

/**
 Make the home one check is started with, under this control's own working folder.

 The folder is named for the check, so two checks of one run never read each other's store.

 @param name - what the home is for, in the words of the check that is started with it

 @returns every folder that check may write to

 @example
 ```ts
 await theHomeACheckIsStartedWith({ name: 'bin-native-rented-gate-unit-test-ts' });
 ```
 */
async function theHomeACheckIsStartedWith({ name, }: {
  readonly name: string;
},): Promise<TheHomeACheckIsStartedWith> {
  /**
   The folder holding this check's home and every XDG folder under it.
   */
  const folder = join(
    WORK,
    'started-with',
    name,
  );
  /**
   The folder the check is given as `HOME`.
   */
  const home = join(
    folder,
    'home',
  );
  /**
   The folder the check is given as `XDG_RUNTIME_DIR`.
   */
  const runtime = join(
    folder,
    'runtime',
  );
  /**
   The folder the check is given as `TMPDIR`.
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
 The folder this control hands one check, which the check names in `CHECK_HOME` for its own subjects.

 Nothing here makes it: the check makes the folders inside it from the variable, which is what its own claims read.

 @param named - the check's path from the package folder

 @returns the folder the check is handed, which no reading here has made

 @example
 ```ts
 folderHandedTo({ named: 'bin/native-rented-gate.unit.test.ts' });
 ```
 */
function folderHandedTo({ named, }: { readonly named: string },): string {
  return join(
    WORK,
    'handed-to',
    folderNameOf({ named, },),
  );
}

/**
 The environment one check is started with: a home of this control's own, and the folder that check is handed.

 The record is built by `bin/fixture-git-environment-for-tests.ts`, which is the one place that answers what a fixture's
 child is given, and the folder the check is handed is written over the word a run named, so the check hands its subjects
 this control's folder rather than the run's.

 @param folders - the home the check is started with

 @param handed - the folder the check is handed, or nothing for the arm that hands none, which Node leaves out of the
   child's environment

 @returns the variables the check is started with

 @example
 ```ts
 theEnvironmentOneCheckIsGiven({ folders, handed: '/a/folder' });
 ```
 */
function theEnvironmentOneCheckIsGiven({
  folders,
  handed,
}: {
  readonly folders: TheHomeACheckIsStartedWith;
  readonly handed?: string;
},): NodeJS.ProcessEnv {
  return {
    ...environmentACheckChildIsGiven(folders,),
    [THE_HOME_A_CHECK_GIVES_ITS_CHILDREN_VARIABLE]: handed,
  };
}

//endregion The home one check is started with, and the folder it is handed

//region Starting one child and reading how it ended

/**
 How one child this control started ended.
 */
type TheEndingOfOneChild =
  | {
    readonly kind: 'exited';
    /**
     The status it exited with, which a check this control starts must exit 0 with.
     */
    readonly status: number;
  }
    | {
    /**
     A signal ended it, which this control's own bound does by sending `SIGKILL`.
     */
      readonly kind: 'a-signal-ended-it';
    };

/**
 A child this control started, and the ending of it its group's stop belongs to.

 It is disposed with `using`, so the group is ended on every path: the package's guide says a child a test starts is the
 test's to end, on success, on failure and on a panic
 (`doc/how-to-write-this-packages-code-and-tests.md`, "Own every child, end it on every path").
 */
type AChildThisControlOwns = AsyncDisposable & {
  /**
   The started program, which leads the group its own number names because it is spawned detached.
   */
  readonly started: ChildProcess;
};

/**
 Start one program of this control as a child, with the environment given and this control's own bound.

 The child's two streams are this control's own, so a failing check shows the words it printed beside the claim that no
 longer holds.

 @param file - the program to start

 @param environment - the variables it is given

 @returns the child, whose group is ended when its scope ends

 @example
 ```ts
 await using child = await startOneChild({ file: '/a/check.unit.test.ts', environment });
 ```
 */
async function startOneChild({
  file,
  environment,
}: {
  readonly file: string;
  readonly environment: NodeJS.ProcessEnv;
},): Promise<AChildThisControlOwns> {
  /**
   The started program, in a process group of its own so everything it starts ends with it.
   */
  const started = spawn(
    process.execPath,
    [file,],
    {
      cwd: THE_PACKAGE_FOLDER,
      detached: true,
      env: environment,
      killSignal: 'SIGKILL',
      stdio: 'inherit',
      timeout: ONE_CHECK_MILLISECONDS,
    },
  );
  return {
    started,
    async [Symbol.asyncDispose](): Promise<void> {
      // Whatever this child left, on every path: the group it leads, which holds every program it started.
      stopProcessGroup({ child: started, },);
    },
  };
}

/**
 Start one program once and read how it ended.

 @param file - the program to start

 @param environment - the variables it is given

 @returns how the child ended

 @example
 ```ts
 await runOneChild({ file: '/a/check.unit.test.ts', environment });
 ```
 */
async function runOneChild({
  file,
  environment,
}: {
  readonly file: string;
  readonly environment: NodeJS.ProcessEnv;
},): Promise<TheEndingOfOneChild> {
  await using child = await startOneChild({
    file,
    environment,
  },);
  /**
   What the child's own `close` event carried: its status first, which is nothing when a signal ended it.
   */
  const closed: readonly unknown[] = await once(
    child.started,
    'close',
  );
  return ((typeof closed[0]) === 'number')
    ? { kind: 'exited', status: closed[0], }
    : { kind: 'a-signal-ended-it', };
}

//endregion Starting one child and reading how it ended

//region The arms that prove the reading can see a machine

/**
 The program the two arms start: a stand-in for a check whose subject writes a machine where its home points.

 It is a stand-in and nothing more, and no claim about a real check rests on it. It reads the folder a run named in
 `CHECK_HOME` as every check of this package does (`bin/the-home-a-check-gives-its-children-for-tests.ts`), and makes the
 machine's folder and the folder its share is mounted from under that home, which are the two folders a local `mvm create`
 makes under `homedir()` (`mkdir(vmDir)` and `mkdir(sharedDir)` in `package/mvm/cli/src/create.ts`).
 */
const theSubjectThatWritesAMachineWhereItsHomePoints = `
import { mkdirSync } from 'node:fs'
import { join } from 'node:path'

const handed = process.env.${THE_HOME_A_CHECK_GIVES_ITS_CHILDREN_VARIABLE}
const home = ((handed === undefined) || (handed === '')) ? (process.env.HOME ?? '') : join(handed, 'home')
mkdirSync(join(home, ${[...MACHINE_STORE_FROM_A_HOME, THE_MACHINE_NAME, 'shared',].map(function onePart(part: string,): string {
  return `'${part}'`;
},).join(', ')},), { recursive: true })
`;

/**
 What one arm of the reading read after its stand-in subject ended.
 */
type TheRunOfOneArm = {
  /**
   How the subject's own child ended.
   */
  readonly ending: TheEndingOfOneChild;
  /**
   Every path the store under the home the subject was started with gained while it ran.
   */
  readonly underTheHomeItWasStartedWith: readonly string[];
  /**
   Every path the store holds under the folder handed to the subject, and none when no folder was handed.
   */
  readonly underTheFolderItWasHanded: readonly string[];
};

/**
 Start the stand-in subject once, with the home and the folder one arm gives it, and read the two stores.

 @param beside - the word that names this arm's folders and its program

 @param handOverAFolder - whether this arm hands the subject a folder in `CHECK_HOME`

 @returns what the subject answered, and the two stores it could have written

 @example
 ```ts
 await runTheStandInSubject({ beside: 'started-with-a-folder-handed', handOverAFolder: true });
 ```
 */
async function runTheStandInSubject({
  beside,
  handOverAFolder,
}: {
  readonly beside: string;
  readonly handOverAFolder: boolean;
},): Promise<TheRunOfOneArm> {
  /**
   The home this arm's subject is started with, which stands in for the account's own.
   */
  const folders = await theHomeACheckIsStartedWith({ name: beside, },);
  /**
   The folder this arm hands the subject, which the subject makes the folders inside.
   */
  const handed = folderHandedTo({ named: beside, },);
  /**
   The folder this arm's program is written into, named for the arm so two arms never run one file.
   */
  const programs = join(
    WORK,
    'the-subject-that-writes-a-machine',
  );
  await mkdir(
    programs,
    { recursive: true, },
  );
  /**
   Where this arm's program is written.
   */
  const program = join(
    programs,
    `${beside}.mts`,
  );
  await writeFile(
    program,
    theSubjectThatWritesAMachineWhereItsHomePoints,
  );
  /**
   Every path the store under the home the subject is started with held before it ran, so its own write is what a later
   reading differs by.
   */
  const theStoreBefore = await storeUnder({ home: folders.home, },);
  /**
   How that subject ended.
   */
  const ending = await runOneChild({
    file: program,
    environment: handOverAFolder
      ? theEnvironmentOneCheckIsGiven({
        folders,
        handed,
      },)
      : theEnvironmentOneCheckIsGiven({ folders, },),
  },);
  return {
    ending,
    underTheHomeItWasStartedWith: pathsGained({
      before: theStoreBefore,
      after: await storeUnder({ home: folders.home, },),
    },),
    underTheFolderItWasHanded: await storeUnder({ home: join(
      handed,
      'home',
    ), },),
  };
}

/**
 The arm that hands its subject no folder, which is the reading this control makes of a check that hands its own children
 nothing: the machine lands under the home the subject was started with.

 It is the plant this control was first made red with on 2026-12-06, kept as an arm so the reading is shown able to see a
 write without any check being edited.
 */
const WITHOUT_A_FOLDER_HANDED = await runTheStandInSubject({
  beside: 'started-with-no-folder-handed',
  handOverAFolder: false,
},);

/**
 The arm that hands its subject a folder, as every check this control starts is handed one: the machine lands there, and
 nothing under the home the subject was started with.
 */
const WITH_A_FOLDER_HANDED = await runTheStandInSubject({
  beside: 'started-with-a-folder-handed',
  handOverAFolder: true,
},);

//endregion The arms that prove the reading can see a machine

//region Every check the package runs that reaches a stand-in mvm, started with a home of this control's own

/**
 What one check this control started answered and wrote.
 */
type TheRunOfOneCheck = {
  /**
   The check itself.
   */
  readonly check: ACheckThatReachesAStandInMvm;
  /**
   How the check ended, which 0 is each claim below read against.
   */
  readonly ending: TheEndingOfOneChild;
  /**
   Every machine the store under the home the check was started with gained while it ran, which must be none.
   */
  readonly machines: readonly string[];
};

/**
 Run one check with a home of this control's own and a folder of its own handed to it, and read what it wrote.

 The check is started as `test:unit` starts it, by this process's own Node with the package folder as the working folder,
 so the check's own entry point is what runs and never a copy of it.

 @param check - the check to start

 @returns what the check answered and what it wrote under the home it was started with

 @example
 ```ts
 await runOneCheck({ check: { file: '/a/check.unit.test.ts', named: 'bin/check.unit.test.ts' } });
 ```
 */
async function runOneCheck({ check, }: { readonly check: ACheckThatReachesAStandInMvm },): Promise<TheRunOfOneCheck> {
  /**
   The home this check is started with, which stands in for the account's own.
   */
  const folders = await theHomeACheckIsStartedWith({ name: folderNameOf({ named: check.named, },), },);
  /**
   Every path the store under that home held before the check ran, so the check's own write is what a later reading
   differs by.
   */
  const theStoreBefore = await storeUnder({ home: folders.home, },);
  /**
   How that check ended.
   */
  const ending = await runOneChild({
    file: check.file,
    environment: theEnvironmentOneCheckIsGiven({
      folders,
      handed: folderHandedTo({ named: check.named, },),
    },),
  },);
  return {
    check,
    ending,
    machines: pathsGained({
      before: theStoreBefore,
      after: await storeUnder({ home: folders.home, },),
    },),
  };
}

/**
 Every check this control found, started once each.

 They run beside each other, which is what `test:unit` does with these files too, and each has a store and a handed folder
 of its own, so a reading of one check's store belongs to that check alone.
 */
const THE_CHECKS_ANSWERED: readonly TheRunOfOneCheck[] = await Promise.all(
  (await everyCheckThatReachesAStandInMvm()).map(async function oneRun(check: ACheckThatReachesAStandInMvm,) {
    return await runOneCheck({ check, },);
  },),
);

//endregion Every check the package runs that reaches a stand-in mvm, started with a home of this control's own

await describe({
  name: '',
  children: [
    //region The folders the reading covers

    describe({
      name: 'the checks this control reads the tree for',
      children: [
        ...THE_FOLDERS_THE_CHECKS_ARE_READ_FROM.map(function readsOneFolder(folder: string,) {
          return it({
            name: `finds a check that reaches a stand-in mvm under ${folder}/`,
            fn: async () => {
              expect(THE_CHECKS_ANSWERED.some(function isUnderIt(answered: TheRunOfOneCheck,): boolean {
                return answered.check.named.startsWith(`${folder}/`,);
              },),).toBe(true,);
            },
          },);
        },),
        it({
          name: 'starts no run of this file, whatever an edit adds to the stand-in `mvm` imports',
          fn: async () => {
            expect(THE_CHECKS_ANSWERED.map(function theFile(answered: TheRunOfOneCheck,): string {
              return answered.check.file;
            },),).not.toContain(THIS_FILE,);
          },
        },),
      ],
    },),

    //endregion The folders the reading covers

    //region The arms that prove the reading can see a machine

    describe({
      name: 'a subject started with a home of this control\'s own',
      children: [
        it({
          name: 'makes the machine under that home when no folder is handed to it, so a reading of no machine means one',
          fn: async () => {
            expect(WITHOUT_A_FOLDER_HANDED.ending,).toEqual({
              kind: 'exited',
              status: 0,
            },);
            expect(WITHOUT_A_FOLDER_HANDED.underTheHomeItWasStartedWith,).toEqual(THE_TWO_FOLDERS_A_LOCAL_CREATE_MAKES,);
          },
        },),
        it({
          name: 'makes it under the folder it is handed, and none under the home it was started with, when a folder is named',
          fn: async () => {
            expect(WITH_A_FOLDER_HANDED.ending,).toEqual({
              kind: 'exited',
              status: 0,
            },);
            expect(WITH_A_FOLDER_HANDED.underTheHomeItWasStartedWith,).toEqual([],);
            expect(WITH_A_FOLDER_HANDED.underTheFolderItWasHanded,).toEqual(THE_TWO_FOLDERS_A_LOCAL_CREATE_MAKES,);
          },
        },),
      ],
    },),

    //endregion The arms that prove the reading can see a machine

    //region Every check that reaches a stand-in mvm

    describe({
      name: 'every check that reaches a stand-in mvm',
      children: THE_CHECKS_ANSWERED.flatMap(function theTwoClaims(answered: TheRunOfOneCheck,) {
        return [
          it({
            name: `${answered.check.named} ends 0 with a home of this control's own and a folder handed to it`,
            fn: async () => {
              expect(answered.ending,).toEqual({
                kind: 'exited',
                status: 0,
              },);
            },
          },),
          it({
            name: `${answered.check.named} makes no machine under the home it was started with`,
            fn: async () => {
              expect(answered.machines,).toEqual([],);
            },
          },),
        ];
      },),
    },),

    //endregion Every check that reaches a stand-in mvm
  ],
},);
