/**
 The command a person runs for the two units: which of the three steps it takes, what it refuses, and the paths it derives from the home
 and the checkout it is given.

 Each case gives a checkout-shaped folder of its own, a home of its own, and a runner that answers instead of asking a service manager,
 so a case shows the files this command writes and the words it says without this machine's manager being asked anything.

 @module
 */

import {
  cp,
  mkdir,
  mkdtemp,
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
  mainOfThePiPluginsRebuildUnit,
} from '../dist/final/node/index.mjs';

//region Constants

/**
 The prefix of one case's fixture, so a reader of the scratch root knows what made it.
 */
const FIXTURE_PREFIX = 'pi-plugins-rebuild-unit-command-';

/**
 The two unit sources of this package, which a fixture checkout holds as the checkout it stands for would.
 */
const UNIT_SOURCE_FOLDER = new URL('../systemd/', import.meta.url,);

/**
 The interpreter a case's `which` answers, which no case runs.
 */
const NODE = '/usr/bin/node';

//endregion

//region What one case is given

/**
 A checkout-shaped folder and the account's home, with the files a command reads.
 */
type Fixture = {
  /**
   The folder that stands for the main checkout.
   */
  readonly repository: string;

  /**
   The folder that stands for the account's home.
   */
  readonly home: string;

  /**
   Every command the command ran, in the order it ran them.
   */
  readonly commands: string[];

  /**
   Every line it reported.
   */
  readonly reported: string[];

  /**
   Whether the folder stands for a linked worktree rather than the checkout itself.
   */
  worktree: boolean;

  /**
   Whether the fixture holds a commit on `main`, which is what writes its reflog.
   */
  holdsTheReflog: boolean;

  /**
   Removes the case's folder.
   */
  [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a checkout-shaped folder, a home beside it, and the unit sources and the program a command reads.

 @param holdsTheReflog - whether the fixture holds the reflog the path unit would watch

 @returns the fixture

 @example
 ```ts
 await using fixture = await makeFixture();
 ```
 */
async function makeFixture({ holdsTheReflog = true, }: { readonly holdsTheReflog?: boolean } = {},): Promise<Fixture> {
  await mkdir(scratchRoot(), { recursive: true, },);
  const folder = await mkdtemp(join(scratchRoot(), FIXTURE_PREFIX,),);
  const repository = join(folder, 'checkout',);
  const home = join(folder, 'home',);
  const packageFolder = join(repository, 'package', 'pi-shared', 'subagent-driver',);
  await mkdir(join(packageFolder, 'systemd',), { recursive: true, },);
  await mkdir(join(packageFolder, 'src',), { recursive: true, },);
  await mkdir(join(repository, '.git', 'logs', 'refs', 'heads',), { recursive: true, },);
  await mkdir(home, { recursive: true, },);
  await Promise.all([SERVICE_UNIT_NAME, PATH_UNIT_NAME,].map(async function copySource(unitName,) {
    await cp(
      new URL(unitName, UNIT_SOURCE_FOLDER,),
      join(packageFolder, 'systemd', unitName,),
    );
  },),);
  await writeFile(join(packageFolder, 'src', 'refresh-the-built-files-while-main-moves.ts',), '', 'utf8',);
  if (holdsTheReflog) {
    await writeFile(join(repository, '.git', 'logs', 'refs', 'heads', 'main',), '', 'utf8',);
  }
  return {
    repository,
    home,
    commands: [],
    reported: [],
    worktree: false,
    holdsTheReflog,
    async [Symbol.asyncDispose]() {
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

/**
 The runner one case gives the command: git's answers from the fixture, `which` answering one interpreter, and the manager answering
 that every step succeeded.

 @param fixture - the fixture the answers come from

 @returns a runner that asks this machine nothing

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
    if (request.command === 'git') {
      /**
       The Git directory this checkout's own folder holds, which a worktree's answer differs from.
       */
      const own = fixture.worktree
        ? `${fixture.repository}/.git/worktrees/one`
        : `${fixture.repository}/.git`;
      return {
        status: 0,
        stdout: request.words.includes('--absolute-git-dir',) ? `${own}\n` : `${fixture.repository}/.git\n`,
        stderr: '',
      };
    }
    if (request.command === 'which') {
      return { status: 0, stdout: `${NODE}\n`, stderr: '', };
    }
    // The manager answers every step with success and one word per question, which a case's own assertions read off the order.
    if (request.words.includes('daemon-reload',)) {
      // No step of these two units reloads this account's service manager: a reload of it once ended this workstation's graphical
      // session (`doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md`).
      throw new Error(`a step asked the account's service manager to reload: ${request.words.join(' ',)}`,);
    }
    if (request.words.includes('is-enabled',)) {
      return { status: 0, stdout: 'enabled\n', stderr: '', };
    }
    if (request.words.includes('is-active',)) {
      return { status: 0, stdout: 'active\n', stderr: '', };
    }
    if (request.words.includes('show',)) {
      return { status: 0, stdout: 'success\n', stderr: '', };
    }
    return { status: 0, stdout: '', stderr: '', };
  };
}

/**
 The words one case passes, naming the fixture's home and checkout.

 @param fixture - the fixture the words name

 @param step - the word of the three that names the step

 @returns the command line's words

 @example
 ```ts
 const words = wordsFor({ fixture, step: '--check', });
 ```
 */
function wordsFor({ fixture, step, }: { readonly fixture: Fixture; readonly step: string },): readonly string[] {
  return [step, '--home', fixture.home, '--repository', fixture.repository,];
}

//endregion

await describe({
  name: '',
  children: [
    describe({
      name: mainOfThePiPluginsRebuildUnit.name,
      children: [
        it({
          name: 'refuses a command line that names no step',
          fn: async () => {
            await using fixture = await makeFixture();
            let caught: unknown;
            try {
              await mainOfThePiPluginsRebuildUnit({
                argv: [],
                run: runnerFor({ fixture, }),
                report: function report(line,) {
                  fixture.reported.push(line,);
                },
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('--install',);
            expect((caught as Error).message,).toContain('--remove',);
            expect((caught as Error).message,).toContain('--check',);
          },
        },),
        it({
          name: 'refuses a command line that names two steps',
          fn: async () => {
            await using fixture = await makeFixture();
            let caught: unknown;
            try {
              await mainOfThePiPluginsRebuildUnit({
                argv: ['--install', '--check',],
                run: runnerFor({ fixture, }),
                report: function report(line,) {
                  fixture.reported.push(line,);
                },
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('exactly one',);
          },
        },),
        it({
          name: 'installs into the units folder the home it was given names',
          fn: async () => {
            await using fixture = await makeFixture();
            const exitCode = await mainOfThePiPluginsRebuildUnit({
              argv: wordsFor({ fixture, step: '--install', },),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(0,);
            expect(fixture.reported.at(-1,),).toContain(join(fixture.home, '.config', 'systemd', 'user',),);
            // The enable names the path unit alone, so nothing starts the service at a login, and it asks the manager to reload
            // nothing: the manager reads the file this install just wrote, because it held nothing of the unit.
            expect(fixture.commands.at(-1,),).toBe(
              `systemctl --user --no-ask-password enable --no-reload --now ${PATH_UNIT_NAME}`,
            );
            expect(fixture.commands.some(function asksForAReload(command,) {
              return command.includes('daemon-reload',);
            },),).toBe(false,);
          },
        },),
        it({
          name: 'refuses an install whose reflog is not there, and names the commit that writes it',
          fn: async () => {
            await using fixture = await makeFixture({ holdsTheReflog: false, },);
            let caught: unknown;
            try {
              await mainOfThePiPluginsRebuildUnit({
                argv: wordsFor({ fixture, step: '--install', },),
                run: runnerFor({ fixture, }),
                report: function report(line,) {
                  fixture.reported.push(line,);
                },
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('logs/refs/heads/main',);
            expect((caught as Error).message,).toContain('make a commit on main',);
            expect(fixture.commands.some(function enables(command,) {
              return command.includes('enable',);
            },),).toBe(false,);
          },
        },),
        it({
          name: 'refuses an install whose checkout is a linked worktree',
          fn: async () => {
            await using fixture = await makeFixture();
            fixture.worktree = true;
            let caught: unknown;
            try {
              await mainOfThePiPluginsRebuildUnit({
                argv: wordsFor({ fixture, step: '--install', },),
                run: runnerFor({ fixture, }),
                report: function report(line,) {
                  fixture.reported.push(line,);
                },
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('linked worktree',);
          },
        },),
        it({
          name: 'refuses an install whose checkout holds no such program',
          fn: async () => {
            await using fixture = await makeFixture();
            await rm(
              join(fixture.repository, 'package', 'pi-shared', 'subagent-driver', 'src', 'refresh-the-built-files-while-main-moves.ts',),
              { force: true, },
            );
            let caught: unknown;
            try {
              await mainOfThePiPluginsRebuildUnit({
                argv: wordsFor({ fixture, step: '--install', },),
                run: runnerFor({ fixture, }),
                report: function report(line,) {
                  fixture.reported.push(line,);
                },
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('refresh-the-built-files-while-main-moves.ts is not there',);
          },
        },),
        it({
          name: 'removes the two units without asking what the interpreter is or whether the reflog is there',
          fn: async () => {
            await using fixture = await makeFixture({ holdsTheReflog: false, },);
            const exitCode = await mainOfThePiPluginsRebuildUnit({
              argv: wordsFor({ fixture, step: '--remove', },),
              run: async function runOneCommand(request: { readonly command: string; readonly words: readonly string[] },) {
                fixture.commands.push(`${request.command} ${request.words.join(' ',)}`,);
                // `which` answers nothing and git names the shared directory, which is the state after a toolchain update.
                if (request.command === 'which') {
                  return { status: 1, stdout: '', stderr: '', };
                }
                // The manager answers every question here with one word of its own, so the removal reads what it holds as nothing.
                if (request.command === 'systemctl') {
                  return { status: 0, stdout: '', stderr: '', };
                }
                return {
                  status: 0,
                  stdout: request.words.includes('--absolute-git-dir',)
                    ? `${fixture.repository}/.git\n`
                    : `${fixture.repository}/.git\n`,
                  stderr: '',
                };
              },
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(0,);
            expect(fixture.commands.some(function asksForTheInterpreter(command,) {
              return command.startsWith('which',);
            },),).toBe(false,);
          },
        },),
        it({
          name: 'reports with --check that nothing is installed, and exits non-zero',
          fn: async () => {
            await using fixture = await makeFixture();
            const exitCode = await mainOfThePiPluginsRebuildUnit({
              argv: wordsFor({ fixture, step: '--check', },),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(1,);
            expect(fixture.reported[0],).toContain(join(fixture.home, '.config', 'systemd', 'user',),);
            expect(fixture.reported[0],).toContain('--install',);
          },
        },),
        it({
          name: 'reports with --check that every part stands after an install at the same checkout',
          fn: async () => {
            await using fixture = await makeFixture();
            const run = runnerFor({ fixture, });
            function report(line: string,): void {
              fixture.reported.push(line,);
            }
            expect(
              await mainOfThePiPluginsRebuildUnit({ argv: wordsFor({ fixture, step: '--install', },), run, report, },),
            ).toBe(0,);
            expect(
              await mainOfThePiPluginsRebuildUnit({ argv: wordsFor({ fixture, step: '--check', },), run, report, },),
            ).toBe(0,);
            expect(fixture.reported.at(-1,),).toContain('the rebuild on a move of main stands',);
          },
        },),
      ],
    },),
  ],
},);
