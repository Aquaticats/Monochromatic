/**
 The three steps a person takes with the two units: installing them and starting the path unit, removing them, and saying whether every
 part stands.

 Each case gives a runner that answers instead of asking a service manager, and a folder of its own under the account's scratch, so a
 step is shown writing and removing real files without a manager of this machine being asked anything.

 @module
 */

import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  PATH_UNIT_NAME,
  SERVICE_UNIT_NAME,
  checkTheUnits,
  installTheUnits,
  removeTheUnits,
} from '../dist/final/node/index.mjs';

//region Constants

/**
 The prefix of one case's unit folder, so a reader of the scratch root knows what made it.
 */
const FOLDER_PREFIX = 'pi-plugins-rebuild-unit-';

/**
 The text one case stands in for a rendered service, which no case reads as a real unit.
 */
const SERVICE_TEXT = '[Service]\nExecStart=/usr/bin/node /repo/refresh.ts\n';

/**
 The text one case stands in for a rendered path unit.
 */
const PATH_TEXT = '[Path]\nPathChanged=/repo/.git/logs/refs/heads/main\n';

/**
 The reflog one case says is there.
 */
const REFLOG = '/repo/.git/logs/refs/heads/main';

//endregion

//region What one case is given

/**
 What a case records and answers.
 */
type Fixture = {
  /**
   The folder the units are written into, which is removed when the case's scope ends.
   */
  readonly unitDirectory: string;

  /**
   Every command the step ran, in the order it ran them, one line each.
   */
  readonly commands: string[];

  /**
   Every line the step reported.
   */
  readonly reported: string[];

  /**
   What the manager answers for the questions a check asks, by the first word of the command line.
   */
  readonly answers: Record<string, { readonly status: number; readonly stdout: string }>;

  /**
   Removes the case's folder.
   */
  [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a folder and a record of the commands and lines one step will make.

 @param answerOverrides - the manager's answers that differ from the ones a standing install gives

 @returns the fixture

 @example
 ```ts
 await using fixture = await makeFixture();
 ```
 */
async function makeFixture(
  answerOverrides: Record<string, { readonly status: number; readonly stdout: string }> = {},
): Promise<Fixture> {
  await mkdir(scratchRoot(), { recursive: true, },);
  const folder = await mkdtemp(join(scratchRoot(), FOLDER_PREFIX,),);
  return {
    unitDirectory: folder,
    commands: [],
    reported: [],
    answers: {
      'is-enabled': { status: 0, stdout: 'enabled\n', },
      'is-active': { status: 0, stdout: 'active\n', },
      'show': { status: 0, stdout: 'success\n', },
      'enable': { status: 0, stdout: '', },
      'disable': { status: 0, stdout: '', },
      'daemon-reload': { status: 0, stdout: '', },
      'verify': { status: 0, stdout: '', },
      ...answerOverrides,
    },
    async [Symbol.asyncDispose]() {
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

/**
 The runner one case gives a step, which records each command and answers from the fixture.

 @param fixture - the fixture holding the answers and the record

 @returns a runner that asks no service manager anything

 @example
 ```ts
 const run = runnerFor({ fixture, });
 ```
 */
function runnerFor({ fixture, }: { readonly fixture: Fixture },) {
  return async function runOneCommand(request: {
    readonly command: string;
    readonly words: readonly string[];
  },) {
    fixture.commands.push(`${request.command} ${request.words.join(' ',)}`,);
    /**
     The word of the command line that decides which answer this question gets.
     */
    const question = request.words.find(function isAQuestion(word,) {
      return ['is-enabled', 'is-active', 'show', 'enable', 'disable', 'daemon-reload', 'verify',].includes(word,);
    },) ?? request.words.at(-1,) ?? '';
    /**
     The answer this question gets.
     */
    const answered = fixture.answers[question] ?? { status: 0, stdout: '', };
    return { status: answered.status, stdout: answered.stdout, stderr: '', };
  };
}

/**
 Says which files a folder holds.

 @param folder - the folder to list

 @returns the names it holds, sorted
 */
async function namesIn(folder: string,): Promise<readonly string[]> {
  const { readdir, } = await import('node:fs/promises');
  return (await readdir(folder,)).toSorted();
}

/**
 Writes the program file a check is told about, and answers its path.

 @param fixture - the case the file is written into

 @returns the file's path

 @example
 ```ts
 const program = await writtenProgram(fixture,);
 ```
 */
async function writtenProgram(fixture: Fixture,): Promise<string> {
  /**
   The program's path, in the case's own folder.
   */
  const program = join(fixture.unitDirectory, 'refresh-the-built-files-while-main-moves.ts',);
  await writeFile(program, '', 'utf8',);
  return program;
}

/**
 The two units one step is given.

 @returns each unit's name and text
 */
function unitsFor(): ReadonlyMap<string, string> {
  return new Map([
    [SERVICE_UNIT_NAME, SERVICE_TEXT,],
    [PATH_UNIT_NAME, PATH_TEXT,],
  ],);
}

//endregion

await describe({
  name: '',
  children: [
    describe({
      name: installTheUnits.name,
      children: [
        it({
          name: 'writes both units and starts the path unit after verifying them',
          fn: async () => {
            await using fixture = await makeFixture();
            const exitCode = await installTheUnits({
              unitDirectory: fixture.unitDirectory,
              units: unitsFor(),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(0,);
            expect(await namesIn(fixture.unitDirectory,),).toEqual([PATH_UNIT_NAME, SERVICE_UNIT_NAME,].toSorted(),);
            expect(await readFile(join(fixture.unitDirectory, SERVICE_UNIT_NAME,), 'utf8',),).toBe(SERVICE_TEXT,);
            // The verification reads the two files that were just written, and the enable is the last thing asked for.
            expect(fixture.commands[0],).toContain('systemd-analyze --user verify',);
            expect(fixture.commands[0],).toContain(join(fixture.unitDirectory, SERVICE_UNIT_NAME,),);
            expect(fixture.commands.at(-1,),).toBe(`systemctl --user --no-ask-password enable --now ${PATH_UNIT_NAME}`,);
            // What the service last did before this install is cleared, so the next check speaks about these units.
            expect(fixture.commands,).toContain(`systemctl --user --no-ask-password reset-failed ${SERVICE_UNIT_NAME}`,);
            expect(fixture.reported.at(-1,),).toContain('enabled and started',);
          },
        },),
        it({
          name: 'keeps the files and says what an install left when the manager refuses the units',
          fn: async () => {
            await using fixture = await makeFixture({ verify: { status: 1, stdout: '', }, },);
            const exitCode = await installTheUnits({
              unitDirectory: fixture.unitDirectory,
              units: unitsFor(),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(1,);
            expect(await namesIn(fixture.unitDirectory,),).toHaveLength(2,);
            expect(fixture.reported[0],).toContain('the unit verification failed',);
            expect(fixture.reported[0],).toContain('the units are written in',);
            expect(fixture.reported[0],).toContain('is not enabled',);
            // An install that cannot be verified never asks the manager to enable it.
            expect(fixture.commands.some(function enables(command,) {
              return command.includes('enable',);
            },),).toBe(false,);
          },
        },),
        it({
          name: 'stops before the enable when the reload fails, and says what stands',
          fn: async () => {
            await using fixture = await makeFixture({ 'daemon-reload': { status: 1, stdout: '', }, },);
            const exitCode = await installTheUnits({
              unitDirectory: fixture.unitDirectory,
              units: unitsFor(),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(1,);
            expect(fixture.reported[0],).toContain('the reload of the unit files failed',);
            expect(fixture.commands.at(-1,),).not.toContain('enable',);
          },
        },),
      ],
    },),
    describe({
      name: removeTheUnits.name,
      children: [
        it({
          name: 'disables the path unit, removes both files and reloads the manager',
          fn: async () => {
            await using fixture = await makeFixture();
            await writeFile(join(fixture.unitDirectory, SERVICE_UNIT_NAME,), SERVICE_TEXT, 'utf8',);
            await writeFile(join(fixture.unitDirectory, PATH_UNIT_NAME,), PATH_TEXT, 'utf8',);
            const exitCode = await removeTheUnits({
              unitDirectory: fixture.unitDirectory,
              unitNames: [SERVICE_UNIT_NAME, PATH_UNIT_NAME,],
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(0,);
            expect(await namesIn(fixture.unitDirectory,),).toEqual([],);
            expect(fixture.commands[0],).toBe(`systemctl --user --no-ask-password disable --now ${PATH_UNIT_NAME}`,);
            expect(fixture.reported.at(-1,),).toContain('starts no rebuild there until --install is run again',);
          },
        },),
        it({
          name: 'removes the files even when the manager refuses the disable, and says so',
          fn: async () => {
            await using fixture = await makeFixture({ disable: { status: 5, stdout: '', }, },);
            await writeFile(join(fixture.unitDirectory, SERVICE_UNIT_NAME,), SERVICE_TEXT, 'utf8',);
            await writeFile(join(fixture.unitDirectory, PATH_UNIT_NAME,), PATH_TEXT, 'utf8',);
            const exitCode = await removeTheUnits({
              unitDirectory: fixture.unitDirectory,
              unitNames: [SERVICE_UNIT_NAME, PATH_UNIT_NAME,],
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(1,);
            expect(await namesIn(fixture.unitDirectory,),).toEqual([],);
            expect(fixture.reported[0],).toContain('the units are still in place',);
          },
        },),
        it({
          name: 'succeeds when the files are already gone',
          fn: async () => {
            await using fixture = await makeFixture();
            const exitCode = await removeTheUnits({
              unitDirectory: fixture.unitDirectory,
              unitNames: [SERVICE_UNIT_NAME, PATH_UNIT_NAME,],
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(0,);
            expect(await namesIn(fixture.unitDirectory,),).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: checkTheUnits.name,
      children: [
        it({
          name: 'says both units are missing, and names the command that installs them',
          fn: async () => {
            await using fixture = await makeFixture();
            const exitCode = await checkTheUnits({
              unitDirectory: fixture.unitDirectory,
              units: unitsFor(),
              reflog: REFLOG,
              program: await writtenProgram(fixture),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(1,);
            expect(fixture.reported,).toHaveLength(3,);
            expect(fixture.reported[0],).toContain('is not installed',);
            expect(fixture.reported[0],).toContain('--install',);
            expect(fixture.reported[2],).toContain(`${REFLOG} is not there`,);
          },
        },),
        it({
          name: 'says a unit is not what this checkout renders now',
          fn: async () => {
            await using fixture = await makeFixture();
            await writeFile(join(fixture.unitDirectory, SERVICE_UNIT_NAME,), '[Service]\nExecStart=/old\n', 'utf8',);
            await writeFile(join(fixture.unitDirectory, PATH_UNIT_NAME,), PATH_TEXT, 'utf8',);
            await mkdir(join(fixture.unitDirectory, 'logs',), { recursive: true, },);
            const exitCode = await checkTheUnits({
              unitDirectory: fixture.unitDirectory,
              units: unitsFor(),
              reflog: join(fixture.unitDirectory, 'logs', 'main',),
              program: await writtenProgram(fixture),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(1,);
            expect(fixture.reported[0],).toContain('is not what this checkout renders now',);
          },
        },),
        it({
          name: 'says every part stands when it does',
          fn: async () => {
            await using fixture = await makeFixture();
            await Promise.all([...unitsFor(),].map(async function writeOne([unitName, text,]: readonly [string, string],) {
              await writeFile(join(fixture.unitDirectory, unitName,), text, 'utf8',);
            },),);
            /**
             The reflog the check is told about, written so it is there.
             */
            const reflog = join(fixture.unitDirectory, 'main',);
            await writeFile(reflog, '', 'utf8',);
            const exitCode = await checkTheUnits({
              unitDirectory: fixture.unitDirectory,
              units: unitsFor(),
              reflog,
              program: await writtenProgram(fixture),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(0,);
            expect(fixture.reported,).toHaveLength(1,);
            expect(fixture.reported[0],).toContain('the rebuild on a move of main stands',);
          },
        },),
        it({
          name: 'names the journal of a run that did not succeed',
          fn: async () => {
            await using fixture = await makeFixture({ show: { status: 0, stdout: 'exit-code\n', }, },);
            await Promise.all([...unitsFor(),].map(async function writeOne([unitName, text,]: readonly [string, string],) {
              await writeFile(join(fixture.unitDirectory, unitName,), text, 'utf8',);
            },),);
            const reflog = join(fixture.unitDirectory, 'main',);
            await writeFile(reflog, '', 'utf8',);
            const exitCode = await checkTheUnits({
              unitDirectory: fixture.unitDirectory,
              units: unitsFor(),
              reflog,
              program: await writtenProgram(fixture),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(1,);
            expect(fixture.reported[0],).toContain('did not succeed',);
            expect(fixture.reported[0],).toContain(`journalctl --user --unit ${SERVICE_UNIT_NAME}`,);
          },
        },),
        it({
          name: 'says a path unit that is not enabled, and how to enable it',
          fn: async () => {
            await using fixture = await makeFixture({ 'is-enabled': { status: 1, stdout: 'disabled\n', }, },);
            await Promise.all([...unitsFor(),].map(async function writeOne([unitName, text,]: readonly [string, string],) {
              await writeFile(join(fixture.unitDirectory, unitName,), text, 'utf8',);
            },),);
            const reflog = join(fixture.unitDirectory, 'main',);
            await writeFile(reflog, '', 'utf8',);
            const exitCode = await checkTheUnits({
              unitDirectory: fixture.unitDirectory,
              units: unitsFor(),
              reflog,
              program: await writtenProgram(fixture),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(1,);
            expect(fixture.reported[0],).toContain('is not enabled',);
            expect(fixture.reported[0],).toContain(`systemctl --user enable --now ${PATH_UNIT_NAME}`,);
          },
        },),
      ],
    },),
  ],
},);
