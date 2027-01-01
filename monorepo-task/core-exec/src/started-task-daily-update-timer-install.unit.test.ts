/**
 Starts the `task-daily-update-timer-install` command as a person does, and reads the unit files it wrote.

 Its `PATH` holds stand-ins for `systemctl` and `systemd-analyze`, which only record what they were asked, beside the
 standing Git, `which` and Node. Its home and its configuration folder are disposable, so no unit of this account is
 written, verified, reloaded or enabled.

 @module
 */

import {
  execFile,
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  readdir,
  readFile,
  realpath,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';
import { fileURLToPath, } from 'node:url';
import { promisify, } from 'node:util';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  writeStandInNodePrograms,
} from '@monochromatic-dev/test-harness-core/ts/stand-in-node-program-files-for-tests.ts';

import {
  cpuQuota,
  SERVICE_UNIT_NAME,
  TIMER_UNIT_NAME,
  UNIT_SOURCE_DIRECTORY,
} from '../dist/final/node/testing.mjs';

//region Constants

/**
 Command file the package's manifest names.
 */
const COMMAND_PATH = fileURLToPath(new URL('daily-update-timer-install.ts', import.meta.url,),);

/**
 Folder of the unit sources this package ships.
 */
const UNIT_SOURCES = fileURLToPath(new URL('../systemd/', import.meta.url,),);

/**
 Program that finds another on `PATH`, linked into the command's own.
 */
const WHICH_PROGRAM = '/usr/bin/which';

/**
 Bound of one command run.
 */
const COMMAND_DEADLINE_MS = 60_000;

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 The generic `promisify(execFile)` form trips `strict-void-return`;
 see `doc/troubleshooting/oxlint-promisify-void-return.md`.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program and waits for it.
 */
const execFileAsync = promisifyExecFile(execFile,);

//endregion Constants

//region Fixture

/**
 Disposable checkouts and `PATH` of one run.
 */
type InstallFixture = {
  /** Home of the command, and the folder holding everything else. */
  readonly home: string;
  /** Main checkout holding the unit sources. */
  readonly main: string;
  /** Linked worktree of it. */
  readonly linked: string;
  /** Folder that is the command's whole `PATH`. */
  readonly programs: string;
  /** File the stand-ins record their starts in. */
  readonly askedPath: string;
};

/**
 Stand-in for one of the two systemd programs: it records its arguments, and fails the one verb it is told to.

 @param name - program it stands for

 @param askedPath - file receiving one line per start

 @param refused - argument that makes it fail, or nothing

 @returns program body

 @example
 ```ts
 standIn({ name: 'systemctl', askedPath: '/a/asked.jsonl', refused: 'daemon-reload' });
 ```
 */
function standIn({
  name,
  askedPath,
  refused,
}: {
  readonly name: string;
  readonly askedPath: string;
  readonly refused: string;
},): string {
  return `const { appendFileSync } = require('node:fs')
const args = process.argv.slice(2)
appendFileSync(${JSON.stringify(askedPath,)}, \`\${[${JSON.stringify(name,)}, ...args].join(' ')}\\n\`)
if (args.includes(${JSON.stringify(refused,)})) {
  process.stderr.write('stand-in: refused\\n')
  process.exitCode = 1
}
`;
}

/**
 Make a main checkout holding the unit sources, a linked worktree of it, and the command's `PATH`.

 @param home - disposable folder

 @param refused - argument the stand-in `systemctl` fails on, or nothing

 @returns the fixture

 @example
 ```ts
 await makeFixture({ home: '/a/disposable/folder', refused: '' });
 ```
 */
async function makeFixture({
  home,
  refused,
}: {
  readonly home: string;
  readonly refused: string;
},): Promise<InstallFixture> {
  /**
   The main checkout, by the spelling the command resolves it to.
   */
  const main = join(await realpath(home,), 'main-checkout',);
  /**
   The linked worktree.
   */
  const linked = join(home, 'linked-worktree',);
  /**
   The command's `PATH`.
   */
  const programs = join(home, 'programs',);
  /**
   Record of the stand-ins' starts.
   */
  const askedPath = join(home, 'systemd-programs-asked.log',);
  await mkdir(join(main, UNIT_SOURCE_DIRECTORY,), { recursive: true, },);
  await Promise.all([SERVICE_UNIT_NAME, TIMER_UNIT_NAME,].map(async function copyUnit(unitName,) {
    await writeFile(
      join(main, UNIT_SOURCE_DIRECTORY, unitName,),
      await readFile(join(UNIT_SOURCES, unitName,), 'utf8',),
    );
  },),);
  await writeFile(askedPath, '', 'utf8',);
  await writeStandInNodePrograms({
    folder: programs,
    programs: {
      systemctl: standIn({ name: 'systemctl', askedPath, refused, },),
      'systemd-analyze': standIn({ name: 'systemd-analyze', askedPath, refused, },),
    },
  },);
  await Promise.all([
    symlink(standingGitProgram, join(programs, 'git',),),
    symlink(WHICH_PROGRAM, join(programs, 'which',),),
    symlink(process.execPath, join(programs, 'node',),),
  ],);
  await [
    ['init', '--quiet', '--initial-branch=main',],
    ['add', UNIT_SOURCE_DIRECTORY,],
    ['commit', '--quiet', '--message=unit sources',],
    ['worktree', 'add', '--quiet', '-b', 'linked', linked,],
  ].reduce(
    async function inOrder(before: Promise<unknown>, args,): Promise<unknown> {
      await before;
      return await execFileAsync(
        standingGitProgram,
        // A committer of the fixture's own, so Git never asks the resolver for this machine's name to make one up.
        ['-C', main, '-c', 'user.name=fixture', '-c', 'user.email=fixture@example.invalid', ...args,],
        { env: fixtureGitEnvironment(), },
      );
    },
    Promise.resolve(),
  );
  return {
    home,
    main,
    linked,
    programs,
    askedPath,
  };
}

/**
 Start the command with the fixture's `PATH` and home.

 @param fixture - checkouts and programs

 @param cwd - folder the command is started in

 @param args - command-line arguments

 @returns exit status, both streams and every start the stand-ins saw

 @example
 ```ts
 await startCommand({ fixture, cwd: fixture.main, args: [] });
 ```
 */
async function startCommand({
  fixture,
  cwd,
  args,
}: {
  readonly fixture: InstallFixture;
  readonly cwd: string;
  readonly args: readonly string[];
},): Promise<{
  readonly status: unknown;
  readonly stdout: string;
  readonly stderr: string;
  readonly asked: readonly string[];
}> {
  /**
   The started command.
   */
  const child = spawn(process.execPath, [COMMAND_PATH, ...args,], {
    cwd,
    env: {
      GIT_CONFIG_GLOBAL: '/dev/null',
      GIT_CONFIG_NOSYSTEM: '1',
      HOME: fixture.home,
      PATH: fixture.programs,
      TMPDIR: fixture.home,
    },
    stdio: ['ignore', 'pipe', 'pipe',],
    timeout: COMMAND_DEADLINE_MS,
  },);
  /**
   Arguments of the close event, of which the first is the exit status.
   */
  const closed: Promise<readonly unknown[]> = once(child, 'close',);
  /**
   What it printed and how it ended, read together so a full pipe never holds it.
   */
  const [stdout, stderr, [status,],] = await Promise.all([
    text(child.stdout,),
    text(child.stderr,),
    closed,
  ],);
  return {
    status,
    stdout,
    stderr,
    asked: (await readFile(fixture.askedPath, 'utf8',)).split('\n',)
      .filter(function holdsAStart(line,): boolean {
        return line !== '';
      },),
  };
}

/**
 A unit source with its placeholders replaced by what the run gave.

 @param unitName - unit

 @param fixture - checkouts and programs of the run

 @returns the text the command has to write

 @example
 ```ts
 await expectedUnit({ unitName: TIMER_UNIT_NAME, fixture });
 ```
 */
async function expectedUnit({
  unitName,
  fixture,
}: {
  readonly unitName: string;
  readonly fixture: InstallFixture;
},): Promise<string> {
  return (await readFile(join(UNIT_SOURCES, unitName,), 'utf8',))
    .replaceAll('@REPOSITORY@', fixture.main,)
    .replaceAll('@HOME@', fixture.home,)
    .replaceAll('@NODE@', join(fixture.programs, 'node',),)
    .replaceAll('@CPU_QUOTA@', cpuQuota(),)
    .replaceAll('@MEMORY_MAX@', '8G',)
    .replaceAll('@TASKS_MAX@', '2048',)
    .replaceAll('@TIMEOUT_START@', '4h',);
}

/**
 What the command asks of systemd before it decides about the timer.

 @param unitDirectory - folder the units are written in

 @returns the verification and the question which units the manager holds

 @example
 ```ts
 verifyAndListHeld('/a/units');
 ```
 */
function verifyAndListHeld(unitDirectory: string,): readonly string[] {
  return [
    `systemd-analyze --user verify ${join(unitDirectory, SERVICE_UNIT_NAME,)} ${join(unitDirectory, TIMER_UNIT_NAME,)}`,
    `systemctl --user --no-ask-password list-units --all --no-pager --no-legend --plain ${SERVICE_UNIT_NAME} ${TIMER_UNIT_NAME}`,
  ];
}

//endregion Fixture

await describe({
  name: 'the started task-daily-update-timer-install command',
  children: [
    it({
      name: "writes both units under the home's configuration folder, verifies them, asks what the manager holds and enables the timer without a reload",
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'timer-install-started-', },);
        const fixture = await makeFixture({ home: folder.path, refused: '', },);
        /**
         Where a command given no unit folder and no `XDG_CONFIG_HOME` writes.
         */
        const unitDirectory = join(folder.path, '.config', 'systemd', 'user',);
        const { status, stdout, stderr, asked, } = await startCommand({ fixture, cwd: fixture.main, args: [], },);
        expect(stdout,).toBe('',);
        expect(stderr,).toBe(
          `installed ${SERVICE_UNIT_NAME} and ${TIMER_UNIT_NAME} in ${unitDirectory}, and enabled and started ${TIMER_UNIT_NAME}`
            + ' without a reload: the manager holds the files this install wrote, and the timer starts a pass each day\n',
        );
        expect(status,).toBe(0,);
        expect((await readdir(unitDirectory,)).toSorted(),).toEqual([SERVICE_UNIT_NAME, TIMER_UNIT_NAME,],);
        expect(await readFile(join(unitDirectory, SERVICE_UNIT_NAME,), 'utf8',),).toBe(
          await expectedUnit({ unitName: SERVICE_UNIT_NAME, fixture, },),
        );
        expect(await readFile(join(unitDirectory, TIMER_UNIT_NAME,), 'utf8',),).toBe(
          await expectedUnit({ unitName: TIMER_UNIT_NAME, fixture, },),
        );
        expect(asked,).toEqual([
          ...verifyAndListHeld(unitDirectory,),
          `systemctl --user --no-ask-password enable --no-reload --now ${TIMER_UNIT_NAME}`,
        ],);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
    it({
      name: 'leaves the timer disabled and says how to enable it, given --no-enable and the folders by option',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'timer-install-started-', },);
        const fixture = await makeFixture({ home: folder.path, refused: '', },);
        /**
         Unit folder named on the command line.
         */
        const unitDirectory = join(folder.path, 'units',);
        const { status, stderr, asked, } = await startCommand({
          fixture,
          cwd: folder.path,
          args: ['--no-enable', '--repository', fixture.main, '--unit-directory', unitDirectory,],
        },);
        expect(stderr,).toBe(
          `installed the units in ${unitDirectory}; the timer is not enabled (--no-enable). Enable it with: `
            + `systemctl --user enable --no-reload --now ${TIMER_UNIT_NAME}\n`,
        );
        expect(status,).toBe(0,);
        expect(await readFile(join(unitDirectory, SERVICE_UNIT_NAME,), 'utf8',),).toBe(
          await expectedUnit({ unitName: SERVICE_UNIT_NAME, fixture, },),
        );
        expect(asked,).toEqual([
          `systemd-analyze --user verify ${join(unitDirectory, SERVICE_UNIT_NAME,)} ${join(unitDirectory, TIMER_UNIT_NAME,)}`,
        ],);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
    it({
      name: 'fails saying the units are written and the timer is as it was found, when the verification is refused',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'timer-install-started-', },);
        const fixture = await makeFixture({ home: folder.path, refused: 'verify', },);
        /**
         Unit folder named on the command line.
         */
        const unitDirectory = join(folder.path, 'units',);
        const { status, stderr, asked, } = await startCommand({
          fixture,
          cwd: fixture.main,
          args: ['--unit-directory', unitDirectory,],
        },);
        expect(stderr,).toContain(
          `The daily update's units are written in ${unitDirectory}, and no unit was started or stopped, so the timer is as it was found,`
            + ' because the unit verification failed.\nstand-in: refused\n',
        );
        expect(stderr,).toContain(
          `To install and enable the timer when it is off: systemctl --user enable --no-reload --now ${TIMER_UNIT_NAME}\n`,
        );
        expect(status,).toBe(1,);
        expect(asked,).toEqual([
          `systemd-analyze --user verify ${join(unitDirectory, SERVICE_UNIT_NAME,)} ${join(unitDirectory, TIMER_UNIT_NAME,)}`,
        ],);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
    it({
      name: 'refuses a linked worktree, writing no unit and asking systemd nothing',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'timer-install-started-', },);
        const fixture = await makeFixture({ home: folder.path, refused: '', },);
        /**
         Unit folder named on the command line.
         */
        const unitDirectory = join(folder.path, 'units',);
        await mkdir(unitDirectory,);
        const { status, stderr, asked, } = await startCommand({
          fixture,
          cwd: fixture.linked,
          args: ['--unit-directory', unitDirectory,],
        },);
        expect(stderr,).toContain(' is a linked worktree; run this from the main checkout, which the units will name',);
        expect(status,).toBe(1,);
        expect(await readdir(unitDirectory,),).toEqual([],);
        expect(asked,).toEqual([],);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
    it({
      name: 'removes the manager copy it held by stopping only the timer and clearing the service, then enables without a reload',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'timer-install-started-', },);
        const fixture = await makeFixture({ home: folder.path, refused: '', },);
        /**
         Unit folder named on the command line.
         */
        const unitDirectory = join(folder.path, 'units',);
        /**
         Marker file the stand-in leaves after it answered the first question with both units held.
         */
        const answeredHeldPath = join(folder.path, 'held-answered',);
        await writeFile(answeredHeldPath, '', 'utf8',);
        /**
         Stand-in for `systemctl` that holds both units on its first `list-units` question and nothing on the next.
         */
        const holdingStandIn = `const { appendFileSync, existsSync, unlinkSync } = require('node:fs')
const args = process.argv.slice(2)
appendFileSync(${JSON.stringify(fixture.askedPath,)}, \`\${['systemctl', ...args].join(' ')}\n\`)
if (args.includes('list-units') && existsSync(${JSON.stringify(answeredHeldPath,)})) {
  unlinkSync(${JSON.stringify(answeredHeldPath,)})
  process.stdout.write(${JSON.stringify(`${TIMER_UNIT_NAME} loaded active waiting Daily update\n${SERVICE_UNIT_NAME} loaded active start Update\n`,)})
}
`;
        await writeStandInNodePrograms({
          folder: fixture.programs,
          programs: { systemctl: holdingStandIn, },
        },);
        await writeFile(fixture.askedPath, '', 'utf8',);
        const { status, stderr, asked, } = await startCommand({
          fixture,
          cwd: fixture.main,
          args: ['--unit-directory', unitDirectory,],
        },);
        expect(status,).toBe(0,);
        expect(stderr,).toContain('enabled and started');
        expect(asked,).toContain(`systemctl --user --no-ask-password reset-failed ${SERVICE_UNIT_NAME}`,);
        expect(asked,).toContain(`systemctl --user --no-ask-password stop ${TIMER_UNIT_NAME}`,);
        expect(asked.some(function stopsTheService(command,) {
          return command.includes(`stop ${SERVICE_UNIT_NAME}`,);
        },),).toBe(false,);
        expect(asked.at(-1,),)
          .toBe(`systemctl --user --no-ask-password enable --no-reload --now ${TIMER_UNIT_NAME}`,);
        expect(asked.some(function reloads(command,) {
          return command.includes('daemon-reload',);
        },),).toBe(false,);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
  ],
},);
