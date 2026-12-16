/**
 Bringing this package's own built files up to the commit a checkout stands at, against a checkout made for one case and a command
 runner that answers instead of asking the machine.

 Every case here is a state a batch start meets: no record of any build, a record naming the commit and every built file, a commit that
 touched no bundle, a build that failed, a build that left no file, a checkout that holds no such package, a commit no reader could read,
 a working tree holding this package's own changes, a working tree no reader could read, an install that was not made from the lock file,
 another start's claim, a claim whose holder has gone, a record no reader can read, and a manifest no reader can read.

 None of these commands is run, and no claim about a real git, mise or rolldown rests on what they answer.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  chmod,
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  type CommandOutput,
  type DriversBuiltFiles,
  type RunCommand,
  bringTheDriversBuiltFilesUpToDate,
  claimFileOfHeldFile,
  holderOfThisProcess,
} from '../dist/final/node/index.mjs';

//region Constants

/**
 The folder every fixture checkout is made under, which is this account's own scratch and not the system's temporary folder.
 */
const SCRATCH_ROOT = join(
  homedir(),
  'temp',
  'agent',
);

/**
 The prefix of one fixture checkout's folder, so a reader of the scratch root knows what made it.
 */
const CHECKOUT_FOLDER_PREFIX = 'the-drivers-built-files-';

/**
 The folder this package sits in below the checkout.
 */
const DRIVER_FOLDER = join(
  'package',
  'pi-shared',
  'subagent-driver',
);

/**
 The folder a build of this package writes its files into.
 */
const BUILT_FOLDER = join(
  DRIVER_FOLDER,
  'dist',
  'final',
  'node',
);

/**
 The name of a launcher the package's build writes, which is one built file the record keeps a fingerprint of.
 */
const BUILT_LAUNCHER_NAME = 'start-batches-in-turn-and-say-which-rounds-did-not-start.mjs';

/**
 The name of the package's own library entry among the built files.
 */
const BUILT_ENTRY_NAME = 'index.mjs';

/**
 The text a fixture's built files hold before a build of them.
 */
const BUILT_TEXT = 'stand-in-build: the commit before the merge\n';

/**
 The text the stand-in bundler writes, which is the build a merge owes.
 */
const BUILT_TEXT_REBUILT = 'stand-in-build: the merge\n';

/**
 The commit the fixture's checkout stands at, which is the commit a merge landed.
 */
const HEAD = 'd'.repeat(40,);

/**
 The commit a fixture's record names when a case wants one older than the checkout.
 */
const EARLIER_HEAD = 'e'.repeat(40,);

/**
 The file the record of the last build is kept in, under the checkout's `.cache` folder.
 */
const RECORD_FILE_NAME = 'pi-shared-subagent-driver-built-files.json';

/**
 The name one build of the driver's files is claimed under, under the checkout's `.cache` folder.
 */
const CLAIM_FILE_NAME = 'pi-shared-subagent-driver-built-files';

/**
 The process number a fixture's claim names when no process of that number is there: above the largest number the kernel hands out by
 default, which is a stand-in this file writes by hand and no real process of this machine.
 */
const A_PROCESS_THAT_IS_GONE = 4_194_305;

/**
 The words of a bundler's command line, which is what tells the stand-in runner it is being asked for a build.
 */
const BUNDLER_WORD = '--config';

/**
 What a stand-in bundler says when it fails to bundle, copied from what rolldown printed for a package whose config could not be read
 (`./bringing-the-built-files-of-the-pi-plugins-up-to-date.unit.test.ts`, the same capture).
 */
const BUILD_COMPLAINT = 'ERROR Build failed with 1 error:\n[TSCONFIG_ERROR] Failed to load tsconfig\n';

/**
 What git says for a working tree whose index a reader cannot use, copied from what git printed for such a repository.
 */
const UNREADABLE_TREE_COMPLAINT = 'fatal: index file smaller than expected\n';

//endregion Constants

//region The fixture

/**
 What one case's stand-in commands answer, and every command they were asked, in order.
 */
type Fixture = {
  /**
   The checkout the start reads and builds in.
   */
  readonly checkout: string;

  /**
   The commit `git rev-parse HEAD` answers, which an empty text is a git that names none.
   */
  head: string;

  /**
   The paths `git diff --name-only` answers.
   */
  changed: readonly string[];

  /**
   The paths `git status --porcelain` answers.
   */
  changedInTheWorkingTree: readonly string[];

  /**
   Whether `git status --porcelain` refuses, which is a working tree no reader could read.
   */
  workingTreeIsUnreadable: boolean;

  /**
   Whether the stand-in build fails instead of writing the file.
   */
  buildFails: boolean;

  /**
   Whether the stand-in build answers 0 and leaves no file, which is a build that did nothing.
   */
  buildLeavesNoFile: boolean;

  /**
   Every command the start ran, in the order it ran them, which is how a case says what it did not do.
   */
  readonly commands: string[];
};

/**
 Makes a fixture checkout holding one built driver package, and no record of any build.

 @param builtFolderIsMade - whether the folder a build writes is there, which a checkout that has never built the package does not hold

 @param manifestIsAFolder - whether the package's manifest is a folder, which is a manifest no reader can read as one

 @returns the fixture, whose folder is removed when the case's scope ends

 @example
 ```ts
 await using fixture = await makeFixture();
 ```
 */
async function makeFixture({
  builtFolderIsMade = true,
  manifestIsAFolder = false,
}: {
  readonly builtFolderIsMade?: boolean
  readonly manifestIsAFolder?: boolean
} = {},): Promise<Fixture & AsyncDisposable> {
  await mkdir(SCRATCH_ROOT, { recursive: true, },);
  /**
   The checkout this case reads and writes, made fresh so no earlier case's record or claim reaches it.
   */
  const made = await mkdtempDisposable(join(SCRATCH_ROOT, CHECKOUT_FOLDER_PREFIX,),);
  /**
   The folder this package sits in.
   */
  const driverFolder = join(
    made.path,
    DRIVER_FOLDER,
  );
  await mkdir(driverFolder, { recursive: true, },);
  // A manifest that is a folder is a manifest no reader can read as one, which is the state one case needs.
  await ((manifestIsAFolder)
    ? mkdir(
      join(
        driverFolder,
        'package.json',
      ),
      { recursive: true, },
    )
    : writeFile(
      join(driverFolder, 'package.json',),
      JSON.stringify({ name: '@monochromatic-dev/pi-shared-subagent-driver', },),
      'utf8',
    ));
  await writeFile(
    join(driverFolder, 'mise.toml',),
    '[tasks.build]\nextends = "build"\n',
    'utf8',
  );
  if (builtFolderIsMade) {
    /**
     The folder a build writes into.
     */
    const builtFolder = join(
      made.path,
      BUILT_FOLDER,
    );
    await mkdir(builtFolder, { recursive: true, },);
    await writeFile(
      join(builtFolder, BUILT_ENTRY_NAME,),
      BUILT_TEXT,
      'utf8',
    );
    await writeFile(
      join(builtFolder, BUILT_LAUNCHER_NAME,),
      BUILT_TEXT,
      'utf8',
    );
  }
  return {
    checkout: made.path,
    head: HEAD,
    changed: ['package/pi-shared/subagent-driver/src/index.ts',],
    changedInTheWorkingTree: [],
    workingTreeIsUnreadable: false,
    buildFails: false,
    buildLeavesNoFile: false,
    commands: [],
    [Symbol.asyncDispose]: async function removeTheFixture(): Promise<void> {
      await made[Symbol.asyncDispose]();
    },
  };
}

/**
 The folder this package's built files live in, inside one fixture checkout.

 @param fixture - the checkout

 @returns the built folder's path

 @example
 ```ts
 const builtFolder = builtFolderOf({ fixture, });
 ```
 */
function builtFolderOf({ fixture, }: { readonly fixture: Fixture },): string {
  return join(
    fixture.checkout,
    BUILT_FOLDER,
  );
}

/**
 The file the fixture's record of the last build is kept in.

 @param fixture - the checkout

 @returns the record's path

 @example
 ```ts
 const path = recordFileOf({ fixture, });
 ```
 */
function recordFileOf({ fixture, }: { readonly fixture: Fixture },): string {
  return join(
    fixture.checkout,
    '.cache',
    RECORD_FILE_NAME,
  );
}

/**
 The claim file one build of the fixture's driver is taken under.

 @param fixture - the checkout

 @returns the claim's path

 @example
 ```ts
 const path = claimFileOf({ fixture, });
 ```
 */
function claimFileOf({ fixture, }: { readonly fixture: Fixture },): string {
  return claimFileOfHeldFile({
    folder: join(
      fixture.checkout,
      '.cache',
    ),
    file: CLAIM_FILE_NAME,
  },);
}

/**
 Makes the checkout's `.cache` folder, which a record and a claim are written into.

 @param fixture - the checkout

 @example
 ```ts
 await cacheFolderOf({ fixture, });
 ```
 */
async function makeCacheFolder({ fixture, }: { readonly fixture: Fixture },): Promise<void> {
  await mkdir(
    join(
      fixture.checkout,
      '.cache',
    ),
    { recursive: true, },
  );
}

/**
 Writes a record naming one commit and nothing else, which is the shape a record of a by-hand build has for this module.

 @param fixture - the checkout

 @param head - the commit the record is to name

 @param files - the fingerprints the record is to name

 @example
 ```ts
 await writeRecord({ fixture, head: EARLIER_HEAD, files: {}, });
 ```
 */
async function writeRecord({
  fixture,
  head,
  files,
}: {
  readonly fixture: Fixture
  readonly head: string
  readonly files: Readonly<Record<string, string>>
},): Promise<void> {
  await makeCacheFolder({ fixture, },);
  await writeFile(
    recordFileOf({ fixture, },),
    `${JSON.stringify({
      head,
      refreshedAt: '2026-12-06T05:30:29-05:00',
      files,
    },)}\n`,
    'utf8',
  );
}

/**
 The fingerprints of the built files a fixture holds now, as the record keeps them.

 @param fixture - the checkout

 @returns each built file's path below the package, against the hash of what it holds

 @example
 ```ts
 const files = printsOfTheBuiltFiles({ fixture, });
 ```
 */
async function printsOfTheBuiltFiles({ fixture, }: { readonly fixture: Fixture },): Promise<Record<string, string>> {
  /**
   What each of the two built files a fixture holds, keyed as the record keeps it.
   */
  const files: Record<string, string> = {};
  const names = [BUILT_ENTRY_NAME, BUILT_LAUNCHER_NAME,];
  for (const name of names) {
    // One file after another, which is two reads of a folder a fixture made and no measurement of anything.
    // oxlint-disable-next-line eslint/no-await-in-loop -- see the line above; see doc/lint/sequential-awaits.md
    const bytes = await readFile(join(builtFolderOf({ fixture, },), name,),);
    files[`dist/final/node/${name}`] = createHash('sha256',)
      .update(bytes,)
      .digest('hex',);
  }
  return files;
}

/**
 The command runner a case gives the start: git's three questions answered from the fixture, mise's task listing answered with no
 declared step, and the bundler writing the fixture's built files.

 @param fixture - the checkout the answers come from

 @returns a runner that asks the machine nothing

 @example
 ```ts
 const run = runnerFor({ fixture, });
 ```
 */
function runnerFor({ fixture, }: { readonly fixture: Fixture },): RunCommand {
  return async function runOneCommand(request,): Promise<CommandOutput> {
    fixture.commands.push(`${request.command} ${request.words.join(' ',)}`,);
    if ((request.command === 'git') && (request.words.at(0,) === 'rev-parse')) {
      return {
        status: (fixture.head === '') ? 128 : 0,
        stdout: (fixture.head === '') ? '' : `${fixture.head}\n`,
        stderr: (fixture.head === '') ? 'fatal: not a git repository\n' : '',
      };
    }
    if ((request.command === 'git') && (request.words.at(0,) === 'diff')) {
      return {
        status: 0,
        stdout: `${fixture.changed.join('\n',)}${fixture.changed.length === 0 ? '' : '\n'}`,
        stderr: '',
      };
    }
    if ((request.command === 'git') && (request.words.at(0,) === 'status')) {
      return fixture.workingTreeIsUnreadable
        ? {
          status: 1,
          stdout: '',
          stderr: UNREADABLE_TREE_COMPLAINT,
        }
        : {
          status: 0,
          stdout: `${fixture.changedInTheWorkingTree.join('\n',)}${
            fixture.changedInTheWorkingTree.length === 0 ? '' : '\n'
          }`,
          stderr: '',
        };
    }
    if ((request.command === 'mise') && (request.words.at(0,) === 'tasks')) {
      // The package declares no step before its bundle, which is the listing mise answers for it.
      return {
        status: 0,
        stdout: '[]',
        stderr: '',
      };
    }
    if (request.words.some(function isTheBundlersWord(word: string,): boolean {
      return word === BUNDLER_WORD;
    },)) {
      if (fixture.buildFails) {
        return {
          status: 1,
          stdout: '',
          stderr: BUILD_COMPLAINT,
        };
      }
      if (fixture.buildLeavesNoFile) {
        return {
          status: 0,
          stdout: '',
          stderr: '',
        };
      }
      /**
       The folder the stand-in bundler writes into.
       */
      const builtFolder = builtFolderOf({ fixture, },);
      await mkdir(builtFolder, { recursive: true, },);
      await writeFile(
        join(builtFolder, BUILT_ENTRY_NAME,),
        BUILT_TEXT_REBUILT,
        'utf8',
      );
      await writeFile(
        join(builtFolder, BUILT_LAUNCHER_NAME,),
        BUILT_TEXT_REBUILT,
        'utf8',
      );
      return {
        status: 0,
        stdout: '',
        stderr: '',
      };
    }
    throw new Error(`the start asked for a command this fixture does not answer: ${request.command} ${request.words.join(' ',)}`,);
  };
}

/**
 How many commands a fixture's runner was asked to run that were builds.

 @param fixture - the checkout whose commands are counted

 @returns the number of builds

 @example
 ```ts
 const builds = buildCountOf({ fixture, });
 ```
 */
function buildCountOf({ fixture, }: { readonly fixture: Fixture },): number {
  return fixture.commands.filter(function isABuild(command: string,): boolean {
    return command.includes(BUNDLER_WORD,);
  },).length;
}

/**
 Reads one text of a file, answering what the reader said when the file is not there, which a case asks about a record and a claim a
 start writes and gives back.

 @param path - the file to read

 @returns the file's text, or the answer a file that is not there gives

 @example
 ```ts
 const answer = await textOrAbsent({ path: recordFileOf({ fixture }), });
 ```
 */
async function textOrAbsent({ path, }: { readonly path: string },): Promise<string> {
  try {
    return await readFile(path, 'utf8',);
  }
  catch (error) {
    return caughtValueText(error,);
  }
}

/**
 The lines one answer printed, as one text a case reads a phrase out of.

 @param built - what the start answered

 @returns every line, one per line

 @example
 ```ts
 const said = linesOf({ built, });
 ```
 */
function linesOf({ built, }: { readonly built: DriversBuiltFiles },): string {
  return built.lines.join('\n',);
}

/**
 Gives one answer's claim back, which a case that starts twice does between the two.

 @param built - what the start answered

 @example
 ```ts
 await gaveBack({ built, });
 ```
 */
async function gaveBack({ built, }: { readonly built: DriversBuiltFiles },): Promise<void> {
  await built[Symbol.asyncDispose]();
}

/**
 One start against a fixture, waited for with the bound a case names.

 @param fixture - the checkout the start reads and builds in

 @param claimWaitMilliseconds - how long the start waits for another start's build

 @param waitBetweenLooks - how the wait between two looks is made, which a case uses to change the record under the start

 @returns what the start answered

 @example
 ```ts
 const built = await started({ fixture, claimWaitMilliseconds: 0, },);
 ```
 */
async function started({
  fixture,
  claimWaitMilliseconds = 0,
  waitBetweenLooks,
}: {
  readonly fixture: Fixture
  readonly claimWaitMilliseconds?: number
  readonly waitBetweenLooks?: () => Promise<void>
}): Promise<DriversBuiltFiles> {
  return await bringTheDriversBuiltFilesUpToDate({
    checkoutFolder: fixture.checkout,
    run: runnerFor({ fixture, },),
    claimWaitMilliseconds,
    ...((waitBetweenLooks === undefined) ? {} : { waitBetweenLooks, }),
  },);
}

//endregion The fixture

await describe({
  name: bringTheDriversBuiltFilesUpToDate.name,
  children: [
    it({
      name: 'builds the driver when the checkout holds no record of a build',
      fn: async function buildsWhenNoRecord(): Promise<void> {
        await using fixture = await makeFixture();
        await using built = await started({ fixture, },);
        expect(buildCountOf({ fixture, },),).toBe(1,);
        expect(built.current,).toBe(true,);
        expect(built.stop,).toBeUndefined();
        expect(linesOf({ built, },),).toContain('were rebuilt',);
        /**
         What the checkout's record says now.
         */
        const record = JSON.parse(await readFile(recordFileOf({ fixture, },), 'utf8',),) as {
          readonly head?: string;
          readonly files?: Readonly<Record<string, string>>;
        };
        expect(record.head,).toBe(HEAD,);
        expect(Object.keys(record.files ?? {}),).toStrictEqual([
          `dist/final/node/${BUILT_ENTRY_NAME}`,
          `dist/final/node/${BUILT_LAUNCHER_NAME}`,
        ],);
      },
    },),
    it({
      name: 'builds nothing and says nothing when the record names the commit and every built file',
      fn: async function nothingOwed(): Promise<void> {
        await using fixture = await makeFixture();
        /**
         The first start, which builds the files and records them.
         */
        const first = await started({ fixture, },);
        await gaveBack({ built: first, },);
        /**
         The commands the first start ran, which the second one is counted from.
         */
        const before = fixture.commands.length;
        await using second = await started({ fixture, },);
        expect(buildCountOf({ fixture, },),).toBe(1,);
        expect(fixture.commands.slice(before,),).toStrictEqual([
          'git rev-parse HEAD',
        ],);
        expect(second.current,).toBe(true,);
        expect(second.lines,).toStrictEqual([],);
      },
    },),
    it({
      name: 'records a commit that touched no bundle without building',
      fn: async function nothingMoved(): Promise<void> {
        await using fixture = await makeFixture();
        // The record names an older commit and the bytes on disk, which is what a by-hand build of the same files leaves.
        await writeRecord({
          fixture,
          head: EARLIER_HEAD,
          files: await printsOfTheBuiltFiles({ fixture, },),
        },);
        fixture.head = EARLIER_HEAD;
        fixture.changed = [];
        await using built = await started({ fixture, },);
        expect(buildCountOf({ fixture, },),).toBe(0,);
        expect(built.current,).toBe(true,);
        expect(built.lines,).toStrictEqual([],);
        /**
         What the record says after this case's start, which the next start reads instead of building.
         */
        const after = JSON.parse(await readFile(recordFileOf({ fixture, },), 'utf8',),) as { readonly head?: string };
        expect(after.head,).toBe(EARLIER_HEAD,);
      },
    },),
    it({
      name: 'stops the start, naming the build, when the build failed',
      fn: async function theBuildFailed(): Promise<void> {
        await using fixture = await makeFixture();
        fixture.buildFails = true;
        await using built = await started({ fixture, },);
        expect(built.stop,).toBeDefined();
        expect(built.stop ?? '',).toContain('failed',);
        expect(built.stop ?? '',).toContain('mise run //package/pi-shared/subagent-driver:build',);
        expect(built.current,).toBe(false,);
        // No record is written for a build that failed, so the start after this one builds again.
        /**
         What the record's file says when it is asked for, which is the reader's own answer when it is not there.
         */
        const written = await textOrAbsent({ path: recordFileOf({ fixture, },), },);
        expect(written,).toContain('ENOENT',);
      },
    },),
    it({
      name: 'stops the start when the build exited 0 and left no file',
      fn: async function theBuildLeftNoFile(): Promise<void> {
        // The checkout has never built the package, so a bundler that answers 0 and writes nothing leaves the entry a launcher is
        // started from missing, which is a build that did nothing.
        await using fixture = await makeFixture({ builtFolderIsMade: false, },);
        fixture.buildLeavesNoFile = true;
        await using built = await started({ fixture, },);
        expect(built.stop ?? '',).toContain('left no file',);
        expect(built.current,).toBe(false,);
      },
    },),
    it({
      name: 'answers nothing for a checkout that has never built this package',
      fn: async function aCheckoutOfAnotherShape(): Promise<void> {
        await using fixture = await makeFixture({ builtFolderIsMade: false, },);
        await using built = await started({ fixture, },);
        expect(built.stop,).toBeUndefined();
        expect(buildCountOf({ fixture, },),).toBe(1,);
        expect(built.current,).toBe(true,);
      },
    },),
    it({
      name: 'answers nothing for a checkout that holds no such package',
      fn: async function thePackageIsNotThere(): Promise<void> {
        await using fixture = await makeFixture();
        /**
         A checkout of another shape, which holds no folder of packages at all.
         */
        const elsewhere = join(fixture.checkout, 'a-checkout-of-another-shape',);
        await mkdir(elsewhere, { recursive: true, },);
        /**
         What this start answers for a checkout that holds this package nowhere.
         */
        const built = await bringTheDriversBuiltFilesUpToDate({
          checkoutFolder: elsewhere,
          run: runnerFor({ fixture, },),
          claimWaitMilliseconds: 0,
        },);
        await using given = built;
        expect(given.lines,).toStrictEqual([],);
        expect(given.stop,).toBeUndefined();
        expect(buildCountOf({ fixture, },),).toBe(0,);
      },
    },),
    it({
      name: 'says the commit could not be read and builds nothing',
      fn: async function theCommitIsUnreadable(): Promise<void> {
        await using fixture = await makeFixture();
        fixture.head = '';
        await using built = await started({ fixture, },);
        expect(linesOf({ built, },),).toContain('could not read the commit',);
        expect(buildCountOf({ fixture, },),).toBe(0,);
        expect(built.stop,).toBeUndefined();
      },
    },),
    it({
      name: 'builds nothing while this package\'s own folder holds changes no commit covers',
      fn: async function aWorkingTreeWithChanges(): Promise<void> {
        await using fixture = await makeFixture();
        fixture.changedInTheWorkingTree = [' M package/pi-shared/subagent-driver/src/index.ts',];
        await using built = await started({ fixture, },);
        expect(linesOf({ built, },),).toContain('changed path(s)',);
        expect(linesOf({ built, },),).toContain('commit or discard those changes',);
        expect(buildCountOf({ fixture, },),).toBe(0,);
      },
    },),
    it({
      name: 'builds nothing when the working tree cannot be read',
      fn: async function theWorkingTreeIsUnreadable(): Promise<void> {
        await using fixture = await makeFixture();
        fixture.workingTreeIsUnreadable = true;
        await using built = await started({ fixture, },);
        expect(linesOf({ built, },),).toContain('could not read whether the working tree',);
        expect(linesOf({ built, },),).toContain('index file smaller than expected',);
        expect(buildCountOf({ fixture, },),).toBe(0,);
      },
    },),
    it({
      name: 'builds nothing when the install was not made from the checkout\'s lock file',
      fn: async function anInstallThatDiffers(): Promise<void> {
        await using fixture = await makeFixture();
        await writeFile(
          join(fixture.checkout, 'pnpm-lock.yaml',),
          'lockfileVersion: 9.0\n',
          'utf8',
        );
        await mkdir(
          join(
            fixture.checkout,
            'node_modules',
            '.pnpm',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            fixture.checkout,
            'node_modules',
            '.pnpm',
            'lock.yaml',
          ),
          'lockfileVersion: 9.0\n# installed from an older lock\n',
          'utf8',
        );
        await using built = await started({ fixture, },);
        expect(linesOf({ built, },),).toContain('were not installed from',);
        expect(buildCountOf({ fixture, },),).toBe(0,);
      },
    },),
    it({
      name: 'says the claim cannot be read and builds nothing',
      fn: async function theClaimIsUnreadable(): Promise<void> {
        await using fixture = await makeFixture();
        await makeCacheFolder({ fixture, },);
        await writeFile(claimFileOf({ fixture, },), 'not a claim\n', 'utf8',);
        await using built = await started({ fixture, },);
        expect(linesOf({ built, },),).toContain('cannot be read',);
        expect(buildCountOf({ fixture, },),).toBe(0,);
      },
    },),
    it({
      name: 'goes ahead on the files that are there while another start is building',
      fn: async function anotherStartHoldsTheClaim(): Promise<void> {
        await using fixture = await makeFixture();
        await makeCacheFolder({ fixture, },);
        /**
         This test as a live claim's holder, which the claim file names.
         */
        const holder = await holderOfThisProcess();
        await writeFile(
          claimFileOf({ fixture, },),
          `${String(holder.pid,)} ${String(holder.started,)}\n`,
          'utf8',
        );
        await using built = await started({ fixture, },);
        expect(linesOf({ built, },),).toContain('another start, process',);
        expect(buildCountOf({ fixture, },),).toBe(0,);
        expect(built.current,).toBe(false,);
      },
    },),
    it({
      name: 'goes ahead on the files the other start left once its record names them',
      fn: async function theOtherStartFinished(): Promise<void> {
        await using fixture = await makeFixture();
        await makeCacheFolder({ fixture, },);
        /**
         This test as a live claim's holder, which finishes its build while this start waits for it.
         */
        const holder = await holderOfThisProcess();
        await writeFile(
          claimFileOf({ fixture, },),
          `${String(holder.pid,)} ${String(holder.started,)}\n`,
          'utf8',
        );
        await using built = await started({
          fixture,
          claimWaitMilliseconds: 1_000,
          waitBetweenLooks: async function theHolderFinishes(): Promise<void> {
            await writeRecord({
              fixture,
              head: HEAD,
              files: await printsOfTheBuiltFiles({ fixture, },),
            },);
          },
        },);
        expect(buildCountOf({ fixture, },),).toBe(0,);
        expect(built.current,).toBe(true,);
        expect(built.lines,).toStrictEqual([],);
      },
    },),
    it({
      name: 'takes the claim of a holder that has gone, and builds',
      fn: async function theHolderHasGone(): Promise<void> {
        await using fixture = await makeFixture();
        await makeCacheFolder({ fixture, },);
        await writeFile(
          claimFileOf({ fixture, },),
          `${String(A_PROCESS_THAT_IS_GONE,)} 1\n`,
          'utf8',
        );
        await using built = await started({ fixture, },);
        expect(linesOf({ built, },),).toContain('which has gone',);
        expect(buildCountOf({ fixture, },),).toBe(1,);
        expect(built.current,).toBe(true,);
      },
    },),
    it({
      name: 'gives its claim back, so the start after it builds rather than waits',
      fn: async function theClaimIsGivenBack(): Promise<void> {
        await using fixture = await makeFixture();
        /**
         The start that builds, whose claim the case gives back the way a caller does after its launcher returned.
         */
        const built = await started({ fixture, },);
        await gaveBack({ built, },);
        /**
         What the claim's file says when it is asked for, which is the reader's own answer when it is not there.
         */
        const left = await textOrAbsent({ path: claimFileOf({ fixture, },), },);
        expect(left,).toContain('ENOENT',);
      },
    },),
    it({
      name: 'builds again when the record cannot be read',
      fn: async function theRecordIsUnreadable(): Promise<void> {
        await using fixture = await makeFixture();
        await makeCacheFolder({ fixture, },);
        await writeFile(recordFileOf({ fixture, },), `{"head": "${EARLIER_HEAD}"}\n`, 'utf8',);
        // A record this account may not read is a record there and unreadable, which is the state a record whose reader answered
        // something other than text leaves.
        await chmod(recordFileOf({ fixture, },), 0o000,);
        await using built = await started({ fixture, },);
        expect(linesOf({ built, },),).toContain('cannot be read',);
        expect(buildCountOf({ fixture, },),).toBe(1,);
      },
    },),
    it({
      name: 'stops the start when the package\'s manifest cannot be read',
      fn: async function theManifestCannotBeRead(): Promise<void> {
        await using fixture = await makeFixture({ manifestIsAFolder: true, },);
        await using built = await started({ fixture, },);
        expect(built.stop,).toBeDefined();
        expect(built.stop ?? '',).toContain('stopped (',);
        expect(built.current,).toBe(false,);
      },
    },),
  ],
},);
