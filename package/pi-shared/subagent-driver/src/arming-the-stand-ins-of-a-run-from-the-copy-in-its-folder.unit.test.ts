/**
 Arming the system-manager guard of one run: the folder of links it makes first on the run's `PATH`, the shell those links point at,
 this run's own copy of the guard that shell asks, the record of which commit that copy was made from, the real tools' paths it reads,
 the file a refused call is noted in, and the run it refuses to arm for when a real tool is nowhere to be found.

 The folder the guard is read from here is a fixture: a copy of the guard's own files under the harness's scratch root, with the one
 package they import found through a link this test writes. That is what makes the two controls below possible, and they are why the
 copy exists: a run's stand-ins must answer the same way after the folder they were copied from is changed and then deleted, and the
 run's folder must say which commit its copy was made from.

 Every "real tool" is a file this test writes, so no test asks any service manager for anything.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  chmod,
  cp,
  mkdir,
  mkdtemp,
  readFile,
  readlink,
  rm,
  stat,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import {
  ARMED_FROM_FILE_NAME,
  type ArmingOfTheStandIns,
  armingOfTheStandIns,
  CALLS_REFUSED_FILE_NAME,
  CALLS_REFUSED_VARIABLE,
  FILES_THE_GUARDS_COPY_HOLDS,
  GUARD_ENTRY_FILE_NAME,
  type PiRecord,
  REAL_SYSTEMCTL_VARIABLE,
  REAL_SYSTEMD_RUN_VARIABLE,
  PASSES_THE_CALL_ON_SCRIPT_NAME,
  realToolPathOf,
  STAND_IN_FOLDER_NAME,
  THE_GUARDS_SOURCE_FOLDER_NAME,
} from '../dist/final/node/index.mjs';

/**
 How many hexadecimal characters a SHA-256 digest and a Git commit id are written with.
 */
const SHA256_HEX_LENGTH = 64;
const GIT_COMMIT_HEX_LENGTH = 40;

/**
 Says whether a text is exactly that many lowercase hexadecimal characters, which is the shape both of those ids have.

 @param text - the text to read

 @param length - how many characters it has to be

 @returns whether it is an id of that length

 @example
 ```ts
 const shaped = isHexOfLength({ text: '0123456789abcdef', length: 16 });
 ```
 */
function isHexOfLength({ text, length, }: {
  readonly text: string;
  readonly length: number;
},): boolean {
  if ((text.length !== length)) {
    return false;
  }
  return text.split('',).every(function aHexDigit(character,) {
    return '0123456789abcdef'.includes(character,);
  },);
}

/**
 The package the guard's files import, which a fixture's own `node_modules` has to answer: a copy of a run's guard carries it, and a
 fixture that is not a copy finds it through a link.

 The path is taken from the resolver rather than written, so a fixture follows the workspace wherever it stands.
 */
const THE_PACKAGE_THE_GUARD_IMPORTS = join(
  dirname(
    fileURLToPath(import.meta.resolve('@monochromatic-dev/caught-value-core/ts',),),
  ),
  '..',
);

/**
 The words one allowed call is given: a read of the run's own manager, which the guard lets through untouched.
 */
const AN_ALLOWED_CALL = ['--user', 'is-active', 'an-ordinary-unit.service',];

/**
 The words one refused call is given: a verb that would change a unit of the system manager.
 */
const A_REFUSED_CALL = ['kill', 'an-ordinary-unit.service',];

/**
 A folder of one test's own: a run folder, the fixture the guard is read from, and the folders a shell would find the tools in are not
 used, so the test names a `PATH` holding only what it wrote.
 */
type TestFolders = {
  /**
   The folder this test owns.
   */
  readonly folder: string;

  /**
   The run folder the guard is armed inside.
   */
  readonly runFolder: string;

  /**
   The folder the guard's own files are read from, which is a fixture rather than this package's source.
   */
  readonly guardSourceFolder: string;

  /**
   The folder the "real tools" are written into.
   */
  readonly tools: string;

  /**
   The file the "real tools" record their own words into.
   */
  readonly record: string;

  /**
   What the arming noted in the run's feed.
   */
  readonly noted: readonly PiRecord[];

  /**
   Removes the folder however the test ends.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a run folder, a fixture holding the guard's own files, and one runnable stand-in for each tool in a folder of its own.

 @param name - the folder's own name, so a reader of the scratch root knows which test left it

 @returns the folders, and where the arming's feed lines are read from

 @example
 ```ts
 await using folders = await makeTestFolders('arms-the-guard');
 ```
 */
async function makeTestFolders(name: string,): Promise<TestFolders> {
  /**
   The folder this test owns.
   */
  const folder = await mkdtemp(join(scratchRoot(), `arming-copy-${name}-`,),);
  /**
   The run folder the guard is armed inside.
   */
  const runFolder = join(folder, 'run',);
  /**
   The checkout the fixture stands in, which is the folder its commit is read from.
   */
  const checkoutFolder = join(folder, 'a-checkout',);
  /**
   The fixture the guard's own files are read from, which is a package folder inside that checkout.
   */
  const guardSourceFolder = join(
    checkoutFolder,
    'package',
    'pi-shared',
    'subagent-driver',
    'src',
  );
  /**
   The folder the "real tools" are written into.
   */
  const tools = join(folder, 'tools',);
  /**
   The file those tools record their own words into, which a call this test makes writes.
   */
  const record = join(folder, 'the-words-a-real-tool-was-handed',);
  await Promise.all([runFolder, guardSourceFolder, tools,].map(async function makeOne(directory,) {
    await mkdir(directory, { recursive: true, },);
  },));
  await Promise.all(FILES_THE_GUARDS_COPY_HOLDS.map(async function copyOne(file,) {
    await cp(
      join(import.meta.dirname, file,),
      join(guardSourceFolder, file,),
    );
  },));
  // The fixture's entry is a program, the way this package's own entry is: the shell starts it.
  await chmod(join(guardSourceFolder, GUARD_ENTRY_FILE_NAME,), 0o700,);
  /**
   The package the copied files import, which a fixture that is not a copy of a run's guard has to reach itself.
   */
  const packageFolder = join(guardSourceFolder, 'node_modules', '@monochromatic-dev',);
  await mkdir(packageFolder, { recursive: true, },);
  await symlink(
    THE_PACKAGE_THE_GUARD_IMPORTS,
    join(packageFolder, 'caught-value-core',),
  );
  // A commit can only be read from a repository, so the fixture is one: two commands and no history.
  /**
   The path of one of the guard's files relative to the fixture's checkout, which is the folder git is asked from.
   */
  function insideTheCheckout(file: string,): string {
    return join(
      'package',
      'pi-shared',
      'subagent-driver',
      'src',
      file,
    );
  }
  for (const words of [
    ['init', '--quiet',],
    ['add', '--', ...FILES_THE_GUARDS_COPY_HOLDS.map(insideTheCheckout,)],
    [
      '-c',
      'user.name=a fixture',
      '-c',
      'user.email=fixture@example.invalid',
      'commit',
      '--quiet',
      '--no-gpg-sign',
      '--no-verify',
      '--message=the guard a fixture holds',
      '--',
      ...FILES_THE_GUARDS_COPY_HOLDS.map(insideTheCheckout,),
    ],
  ]) {
    const git = spawnSync(
      standingGitProgram,
      words,
      {
        cwd: checkoutFolder,
        env: fixtureGitEnvironment(),
        encoding: 'utf8',
      },
    );
    if (git.status !== 0) {
      throw new Error(`the fixture's own repository could not be made: git ${words.join(' ',)} answered ${String(git.status,)}: ${git.stderr}`,);
    }
  }
  await Promise.all(['systemctl', 'systemd-run',].map(async function writeOneTool(program,) {
    /**
     One real tool, which records the words it was handed and ends with the status this test named.
     */
    const tool = join(tools, program,);
    await writeFile(tool, '#!/bin/sh\nprintf \'%s\\n\' "$@" > "$MONOCHROMATIC_TEST_RECORD"\nexit 0\n',);
    await chmod(tool, 0o700,);
  },));
  return {
    folder,
    runFolder,
    guardSourceFolder,
    tools,
    record,
    noted: [],
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

/**
 Arms the guard over one run folder.

 @param folders - the folders of this test, which the feed lines are recorded into

 @returns the arming

 @example
 ```ts
 const armed = await armOver({ folders });
 ```
 */
async function armOver({ folders, foldersAShellLooksIn = [], }: {
  readonly folders: TestFolders;
  readonly foldersAShellLooksIn?: readonly string[];
},): Promise<ArmingOfTheStandIns> {
  return armingOfTheStandIns({
    runFolder: folders.runFolder,
    folder: import.meta.dirname,
    guardSourceFolder: folders.guardSourceFolder,
    pathOfTheRun: folders.tools,
    foldersAShellLooksIn,
    note: function note(entry: PiRecord,) {
      (folders.noted as PiRecord[]).push(entry,);
    },
  },);
}

/**
 Runs one call the way a run's own command would: the link's path first on this test's `PATH`, and the variables the driver wrote.

 @param request - the folders, the program, and the words

 @returns what the call printed on each stream and the status it ended with

 @example
 ```ts
 const run = await answerOf({ folders, program: 'systemctl', words: AN_ALLOWED_CALL });
 ```
 */
async function answerOf({ folders, program, words, }: {
  readonly folders: TestFolders;
  readonly program: string;
  readonly words: readonly string[];
},): Promise<{ readonly printed: string; readonly status: number; readonly recorded: string }> {
  /**
   What the call printed, the status it ended with, and the words the real tool was handed.
   */
  const run = spawnSync(
    join(folders.runFolder, STAND_IN_FOLDER_NAME, program,),
    words,
    {
      encoding: 'utf8',
      env: {
        // The guard's folder first, then the real tools, then the folders `env` and `sh` are found in, as a run's own PATH has.
        PATH: `${join(folders.runFolder, STAND_IN_FOLDER_NAME,)}:${folders.tools}:/usr/bin:/bin`,
        [REAL_SYSTEMCTL_VARIABLE]: join(folders.tools, 'systemctl',),
        [REAL_SYSTEMD_RUN_VARIABLE]: join(folders.tools, 'systemd-run',),
        [CALLS_REFUSED_VARIABLE]: join(folders.runFolder, CALLS_REFUSED_FILE_NAME,),
        MONOCHROMATIC_TEST_RECORD: folders.record,
      },
    },
  );
  /**
   What the tool recorded, or why nothing of it was there.
   */
  const recorded = await whatTheToolRecorded({ folder: folders.record, },);
  await rm(folders.record, { force: true, },);
  return {
    printed: `${run.stdout}${run.stderr}`,
    status: run.status ?? Number.NaN,
    recorded,
  };
}

/**
 Reads what a real tool recorded, or says why nothing of it was there.

 @param folder - the file the real tool writes its own words into

 @returns the words, or a sentence saying the tool was not reached

 @example
 ```ts
 const recorded = await whatTheToolRecorded({ folder: '/runs/copy-route-4/the-words' });
 ```
 */
async function whatTheToolRecorded({ folder, }: { readonly folder: string },): Promise<string> {
  try {
    return await readFile(folder, 'utf8',);
  }
  catch (error) {
    // A record that is not there is what a refused call leaves behind, which is this test's answer.
    return `the tool was not reached: ${caughtValueText(error,)}`;
  }
}

/**
 The answers of one allowed call and one refused call, which is what a run's guard must not change after it is armed.
 */
type Answers = {
  readonly allowed: Awaited<ReturnType<typeof answerOf>>;
  readonly refused: Awaited<ReturnType<typeof answerOf>>;
};

/**
 Reads both answers through the links of one armed run folder, in the order a run would meet them.

 @param folders - the folders of this test

 @returns what the two calls printed and ended with

 @example
 ```ts
 const answers = await answersThroughTheLinks({ folders });
 ```
 */
async function answersThroughTheLinks({ folders, }: { readonly folders: TestFolders },): Promise<Answers> {
  return {
    allowed: await answerOf({
      folders,
      program: 'systemctl',
      words: AN_ALLOWED_CALL,
    },),
    refused: await answerOf({
      folders,
      program: 'systemctl',
      words: A_REFUSED_CALL,
    },),
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: armingOfTheStandIns.name,
      children: [
        //region The links and the shell they point at

        it({
          name: 'makes a link for each tool, pointing at the shell that becomes the real tool',
          fn: async () => {
            await using folders = await makeTestFolders('makes-the-links',);
            /**
             What the arming produced.
             */
            const armed = await armOver({ folders, },);
            expect(armed.links,).toStrictEqual([
              'systemctl',
              'systemd-run',
              'halt',
              'poweroff',
              'reboot',
              'shutdown',
            ],);
            /**
             What each link points at, and whether that shell is a program the kernel may run.
             */
            const links = await Promise.all(armed.links.map(async function readOneLink(program,) {
              /**
               What the link points at.
               */
              const target = await readlink(join(armed.folder, program,),);
              return {
                target,
                runs: ((await stat(target,)).mode & 0o100) !== 0,
              };
            },),);
            for (const link of links) {
              // The shell is this run's own, inside the folder the links are in, and never a file of a checkout.
              expect(link.target,).toBe(join(armed.folder, 'passes-the-call-on-unchanged.sh',),);
              expect(link.runs,).toBe(true,);
            }
            expect(armed.folder,).toBe(join(folders.runFolder, STAND_IN_FOLDER_NAME,),);
          },
        },),
        it({
          name: 'makes its folder readable by this account only',
          fn: async () => {
            await using folders = await makeTestFolders('keeps-its-folder-private',);
            /**
             What the arming produced.
             */
            const armed = await armOver({ folders, },);
            expect((await stat(armed.folder,)).mode & 0o777,).toBe(0o700,);
          },
        },),
        it({
          name: 'leaves the links and the shell as they are when it arms the same run folder twice',
          fn: async () => {
            await using folders = await makeTestFolders('arms-twice',);
            /**
             The first arming.
             */
            const first = await armOver({ folders, },);
            /**
             The second arming of the same run folder.
             */
            const second = await armOver({ folders, },);
            expect(second.folder,).toBe(first.folder,);
            expect(
              await readlink(join(second.folder, 'systemctl',),),
            ).toBe(
              await readlink(join(first.folder, 'systemctl',),),
            );
            expect(second.copy.entry,).toBe(first.copy.entry,);
          },
        },),

        //endregion The links and the shell they point at

        //region This run's own copy of the guard

        it({
          name: 'copies the guard into the run\'s own folder, and the shell it makes asks that copy',
          fn: async () => {
            await using folders = await makeTestFolders('copies-the-guard',);
            /**
             What the arming produced.
             */
            const armed = await armOver({ folders, },);
            expect(armed.copy.folder,).toBe(
              join(
                folders.runFolder,
                STAND_IN_FOLDER_NAME,
                THE_GUARDS_SOURCE_FOLDER_NAME,
              ),
            );
            expect(armed.copy.entry,).toBe(join(armed.copy.folder, GUARD_ENTRY_FILE_NAME,),);
            /**
             What the shell names as the entry it asks.
             */
            const script = await readFile(join(armed.folder, 'passes-the-call-on-unchanged.sh',), 'utf8',);
            expect(script,).toContain(`'${armed.copy.entry}'`,);
            // The copy is a program, because the shell starts it.
            expect((await stat(armed.copy.entry,)).mode & 0o100,).not.toBe(0,);
            /**
             Every file the copy holds, which is every file the entry reaches.
             */
            const copied = await Promise.all(FILES_THE_GUARDS_COPY_HOLDS.map(async function readOne(name,) {
              return await readFile(join(armed.copy.folder, name,), 'utf8',);
            },),);
            const sources = await Promise.all(FILES_THE_GUARDS_COPY_HOLDS.map(async function readOne(name,) {
              return await readFile(join(folders.guardSourceFolder, name,), 'utf8',);
            },),);
            // Byte for byte, so what a run executes is what the checkout held when it started.
            expect(copied,).toStrictEqual(sources,);
            expect(isHexOfLength({
              text: armed.copy.digest,
              length: SHA256_HEX_LENGTH,
            },),).toBe(true,);
          },
        },),
        it({
          name: 'records the commit the copy was made from, beside a digest of its own bytes',
          fn: async () => {
            await using folders = await makeTestFolders('records-the-commit',);
            /**
             What the arming produced.
             */
            const armed = await armOver({ folders, },);
            /**
             The record the copy carries.
             */
            const record = JSON.parse(await readFile(join(armed.copy.folder, ARMED_FROM_FILE_NAME,), 'utf8',)) as {
              readonly madeFrom: { readonly commit?: string; readonly unknown?: string };
              readonly digest: string;
              readonly files: readonly { readonly name: string; readonly sha256: string }[];
            };
            expect(isHexOfLength({
              text: record.madeFrom.commit ?? '',
              length: GIT_COMMIT_HEX_LENGTH,
            },),).toBe(true,);
            expect(record.madeFrom.unknown,).toBeUndefined();
            expect(record.digest,).toBe(armed.copy.digest,);
            expect(record.files.map(function nameOf(one,) {
              return one.name;
            },),).toStrictEqual(FILES_THE_GUARDS_COPY_HOLDS,);
          },
        },),
        it({
          name: 'answers every call as it did before, after the folder the copy was made from is changed and then deleted',
          fn: async () => {
            await using folders = await makeTestFolders('keeps-answering',);
            /**
             What the arming produced.
             */
            const armed = await armOver({ folders, },);
            /**
             What the two calls are answered with, before the folder they were copied from is touched.
             */
            const before = await answersThroughTheLinks({ folders, },);
            expect(before.allowed.recorded,).toBe(`${AN_ALLOWED_CALL.join('\n',)}\n`,);
            expect(before.refused.status,).toBe(77,);
            // The entry a run now executes is this run's own, and the fixture is only its source.
            expect(armed.copy.folder,).not.toBe(folders.guardSourceFolder,);
            /**
             The same fixture, with its entry changed to one that answers nothing a guard would, and then deleted.
             */
            await writeFile(join(folders.guardSourceFolder, GUARD_ENTRY_FILE_NAME,), '#!/bin/sh\nexit 3\n',);
            await rm(folders.guardSourceFolder, { recursive: true, force: true, },);
            /**
             What the same two calls are answered with, once the source is changed and gone.
             */
            const after = await answersThroughTheLinks({ folders, },);
            expect(after,).toStrictEqual(before,);
            // The copy the shell names is a file of this run's own folder, and it is what answered both calls.
            expect(armed.copy.entry.startsWith(armed.folder,),).toBe(true,);
          },
        },),
        it({
          name: 'arms a later run from the code as it is then, and leaves the earlier run\'s answers as they were',
          fn: async () => {
            await using folders = await makeTestFolders('a-later-run-reads-the-later-code',);
            /**
             The first run, armed from the fixture as it stands.
             */
            const first = await armOver({ folders, },);
            /**
             What that run is answered with.
             */
            const before = await answersThroughTheLinks({ folders, },);
            // The fixture's refusal names the call, so a sentence of its own is a sentence a later copy would answer with.
            await writeFile(
              join(folders.guardSourceFolder, 'refusal-of-a-call-to-the-system-manager.ts',),
              `export const SYSTEM_MANAGER_REFUSAL_EXIT_STATUS = 78;\n`,
            );
            /**
             A second run folder, which is what a resumed run gets: a new run folder, armed anew.
             */
            await using resumed = await makeTestFolders('a-later-run-resumed',);
            await Promise.all(FILES_THE_GUARDS_COPY_HOLDS.map(async function copyOne(file,) {
              await cp(
                join(folders.guardSourceFolder, file,),
                join(resumed.guardSourceFolder, file,),
                { force: true, },
              );
            },),);
            /**
             What the second run was armed from.
             */
            const second = await armOver({ folders: resumed, },);
            expect(second.copy.digest,).not.toBe(first.copy.digest,);
            expect(await readFile(join(second.copy.folder, 'refusal-of-a-call-to-the-system-manager.ts',), 'utf8',),).toBe(
              `export const SYSTEM_MANAGER_REFUSAL_EXIT_STATUS = 78;\n`,
            );
            // The first run's own copy still holds the code it was armed with, and its answers did not move.
            expect(await readFile(join(first.copy.folder, 'refusal-of-a-call-to-the-system-manager.ts',), 'utf8',),).toContain(
              'SYSTEM_MANAGER_REFUSAL_EXIT_STATUS = 77',
            );
            expect(await answersThroughTheLinks({ folders, },),).toStrictEqual(before,);
          },
        },),

        //endregion This run's own copy of the guard

        //region What the arming hands Pi

        it({
          name: 'puts its folder in front of the run\'s own PATH, and nothing else of it changes',
          fn: async () => {
            await using folders = await makeTestFolders('puts-its-folder-first',);
            /**
             What the arming produced.
             */
            const armed = await armOver({ folders, },);
            expect(armed.environment.PATH,).toBe(`${armed.folder}:${folders.tools}`,);
          },
        },),
        it({
          name: 'names both real tools, so a stand-in never searches a PATH it is first on',
          fn: async () => {
            await using folders = await makeTestFolders('names-the-real-tools',);
            /**
             What the arming produced.
             */
            const armed = await armOver({ folders, },);
            expect(armed.environment[REAL_SYSTEMCTL_VARIABLE],).toBe(join(folders.tools, 'systemctl',),);
            expect(armed.environment[REAL_SYSTEMD_RUN_VARIABLE],).toBe(join(folders.tools, 'systemd-run',),);
          },
        },),
        it({
          name: 'names the file a refused call is noted in, inside the run folder',
          fn: async () => {
            await using folders = await makeTestFolders('names-the-refusals-file',);
            /**
             What the arming produced.
             */
            const armed = await armOver({ folders, },);
            expect(armed.refusalsFile,).toBe(join(folders.runFolder, CALLS_REFUSED_FILE_NAME,),);
            expect(armed.environment[CALLS_REFUSED_VARIABLE],).toBe(armed.refusalsFile,);
          },
        },),
        it({
          name: 'says in the run\'s feed which folder the links are in, which tools they hand calls to, and what the copy was made from',
          fn: async () => {
            await using folders = await makeTestFolders('says-it-in-the-feed',);
            /**
             What the arming produced.
             */
            const armed = await armOver({ folders, },);
            expect(folders.noted.length,).toBe(1,);
            expect(folders.noted[0],).toMatchObject({
              kind: 'system-manager-guard',
              folder: armed.folder,
              links: [
                'systemctl',
                'systemd-run',
                'halt',
                'poweroff',
                'reboot',
                'shutdown',
              ],
              refusalsFile: armed.refusalsFile,
              guardsSource: armed.copy.folder,
              digest: armed.copy.digest,
              armedFrom: armed.madeFrom,
            },);
          },
        },),

        //endregion What the arming hands Pi

        //region A run it refuses to arm

        it({
          name: 'refuses to arm a run whose real tool is nowhere to be found, naming the PATH it looked along',
          fn: async () => {
            await using folders = await makeTestFolders('finds-no-real-tool',);
            await rm(join(folders.tools, 'systemd-run',),);
            /**
             What arming was refused with, or the word that says it was not refused at all.
             */
            let refusal = 'armed';
            try {
              await armOver({ folders, },);
            }
            catch (error) {
              refusal = caughtValueText(error,);
            }
            expect(refusal,).toContain('cannot be armed',);
            expect(refusal,).toContain('systemd-run',);
            expect(refusal,).toContain(folders.tools,);
          },
        },),
        it({
          name: 'noted nothing in the feed for a run it refused to arm',
          fn: async () => {
            await using folders = await makeTestFolders('notes-nothing-when-refused',);
            await rm(join(folders.tools, 'systemctl',),);
            try {
              await armOver({ folders, },);
            }
            catch (error) {
              // The refusal itself is the test beside this one; what this test reads is the feed.
              expect(caughtValueText(error,),).toContain('cannot be armed',);
            }
            expect(folders.noted,).toStrictEqual([],);
          },
        },),
        it({
          name: 'refuses to arm a run whose guard source holds no entry, naming the folders it looked in',
          fn: async () => {
            await using folders = await makeTestFolders('finds-no-guard',);
            await rm(join(folders.guardSourceFolder, GUARD_ENTRY_FILE_NAME,),);
            /**
             What arming was refused with, or the word that says it was not refused at all.
             */
            let refusal = 'armed';
            try {
              await armingOfTheStandIns({
                // A folder that is neither this package's source nor a build's place for it, so the guard is looked for and not found.
                runFolder: folders.runFolder,
                folder: join(folders.folder, 'a-build-with-no-sources-beside-it',),
                pathOfTheRun: folders.tools,
                foldersAShellLooksIn: [],
                note: function note() {
                  // This test reads the refusal, not the feed.
                },
              },);
            }
            catch (error) {
              refusal = caughtValueText(error,);
            }
            expect(refusal,).toContain('cannot be armed',);
            expect(refusal,).toContain(GUARD_ENTRY_FILE_NAME,);
            expect(refusal,).toContain(folders.folder,);
          },
        },),

        //endregion A run it refuses to arm
      ],
    },),
    describe({
      name: realToolPathOf.name,
      children: [
        it({
          name: 'takes the first folder of the PATH that holds the tool, and never the guard\'s own folder',
          fn: async () => {
            await using folders = await makeTestFolders('takes-the-first-folder',);
            /**
             The tool as the search finds it.
             */
            const found = await realToolPathOf({
              program: 'systemctl',
              pathOfTheRun: `${join(folders.runFolder, STAND_IN_FOLDER_NAME,)}:${folders.tools}`,
              guardFolder: join(folders.runFolder, STAND_IN_FOLDER_NAME,),
            },);
            expect(found,).toStrictEqual({ path: join(folders.tools, 'systemctl',), },);
          },
        },),
        it({
          name: 'takes another run\'s guard for no tool, and goes on to the real one behind it',
          fn: async () => {
            await using folders = await makeTestFolders('skips-another-runs-guard',);
            /**
             A guard as another run holds one: a folder of links whose `systemctl` is a link to the shell that guard runs.
             */
            const theirGuard = join(
              folders.folder,
              'another-run',
              STAND_IN_FOLDER_NAME,
            );
            const theirSource = join(theirGuard, THE_GUARDS_SOURCE_FOLDER_NAME,);
            await mkdir(theirSource, { recursive: true, },);
            await writeFile(
              join(theirSource, PASSES_THE_CALL_ON_SCRIPT_NAME,),
              '#!/bin/sh\nexit 0\n',
              { mode: 0o700, },
            );
            await symlink(
              join(theirSource, PASSES_THE_CALL_ON_SCRIPT_NAME,),
              join(theirGuard, 'systemctl',),
            );
            /**
             The tool as the search finds it, with a run armed inside that other one's environment first on the PATH.
             */
            const found = await realToolPathOf({
              program: 'systemctl',
              pathOfTheRun: `${theirGuard}:${folders.tools}`,
              guardFolder: join(folders.runFolder, STAND_IN_FOLDER_NAME,),
              foldersAShellLooksIn: [],
            },);
            expect(found,).toStrictEqual({ path: join(folders.tools, 'systemctl',), },);
          },
        },),
        it({
          name: 'falls back to a folder a shell looks in when the PATH names none',
          fn: async () => {
            await using folders = await makeTestFolders('falls-back-to-a-shell-folder',);
            /**
             What the search found for a tool no PATH folder holds, with the folders a shell looks in named by this test so that
             nothing here depends on the machine having systemd.
             */
            const found = await realToolPathOf({
              program: 'systemd-run',
              pathOfTheRun: '',
              guardFolder: folders.runFolder,
              foldersAShellLooksIn: [folders.tools,],
            },);
            expect(found,).toStrictEqual({ path: join(folders.tools, 'systemd-run',), },);
          },
        },),
      ],
    },),
  ],
},);
