/**
 Starts the `task-daily-update-status` command as a session or a person does, and reads what it prints.

 The only programs on its `PATH` are stand-ins for `systemctl` and `systemd-analyze`, which answer with the captures in
 `daily-update-state-captures/`, and the standing Git, so the account's service manager is never asked. The history it
 reads is that of a disposable repository.

 @module
 */

import {
  execFile,
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  readFile,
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
  SERVICE_PROPERTIES,
  SERVICE_UNIT,
  TIMER_PROPERTIES,
  TIMER_UNIT,
  TOOLCHAIN_LOCK_FILE,
  TOOLCHAIN_UPDATE_SUBJECT,
} from '../dist/final/node/testing.mjs';

//region Constants

/**
 Command file the package's manifest names.
 */
const COMMAND_PATH = fileURLToPath(new URL('daily-update-status.ts', import.meta.url,),);

/**
 Folder of the captured answers.
 */
const CAPTURES = join(import.meta.dirname, 'daily-update-state-captures',);

/**
 The timer enabled and active, with a random delay of two hours.
 */
const TIMER_ENABLED = 'systemctl-show-timer-enabled-2026-11-28T17-35-00-05-00.txt';

/**
 A disabled timer, with no random delay.
 */
const TIMER_DISABLED = 'systemctl-show-timer-disabled-2026-11-28T17-35-00-05-00.txt';

/**
 A service whose last run succeeded.
 */
const SERVICE_SUCCEEDED = 'systemctl-show-service-last-run-succeeded-2026-11-28T18-46-00-05-00.txt';

/**
 A service whose last run failed with status 1.
 */
const SERVICE_FAILED = 'systemctl-show-service-last-run-failed-2026-11-28T18-46-00-05-00.txt';

/**
 What `systemctl --user` wrote to standard error when it could not reach a manager.
 */
const MANAGER_UNREACHABLE = 'systemctl-show-manager-unreachable-2026-11-28T17-36-00-05-00.txt';

/**
 What `systemd-analyze timespan` printed for each delay the two timers above hold.
 */
const TIMESPAN_CAPTURES = {
  '0': 'systemd-analyze-timespan-0-2026-11-28T17-35-00-05-00.txt',
  '2h': 'systemd-analyze-timespan-2h-2026-11-28T17-35-00-05-00.txt',
} as const;

/**
 Characters of a commit name the printed sentence shows.
 */
const SHOWN_COMMIT_LENGTH = 10;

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
 Run Git in the fixture, with no setting and no session place of this account.

 @param folder - folder Git works in

 @param args - Git arguments

 @returns standard output

 @example
 ```ts
 await fixtureGit({ folder: '/a/repository', args: ['init'] });
 ```
 */
async function fixtureGit({
  folder,
  args,
}: {
  readonly folder: string;
  readonly args: readonly string[];
},): Promise<string> {
  return (await execFileAsync(
    standingGitProgram,
    [
      '-C',
      folder,
      '-c',
      'user.name=fixture',
      '-c',
      'user.email=fixture@example.invalid',
      ...args,
    ],
    { env: fixtureGitEnvironment(), },
  )).stdout;
}

/**
 Make a main checkout whose history holds one daily update of the lock, and a linked worktree on a branch without it.

 @param folder - disposable folder

 @returns both checkouts and the update commit's name and time as Git prints them

 @example
 ```ts
 await makeCheckouts('/a/disposable/folder');
 ```
 */
async function makeCheckouts(folder: string,): Promise<{
  readonly main: string;
  readonly linked: string;
  readonly commit: string;
  readonly committedAt: string;
}> {
  /**
   The checkout a daily update commits in.
   */
  const main = join(folder, 'main-checkout',);
  /**
   The linked worktree of it.
   */
  const linked = join(folder, 'linked-worktree',);
  await mkdir(main,);
  await fixtureGit({ folder: main, args: ['init', '--quiet', '--initial-branch=main',], },);
  await writeFile(join(main, TOOLCHAIN_LOCK_FILE,), '{}\n', 'utf8',);
  await fixtureGit({ folder: main, args: ['add', TOOLCHAIN_LOCK_FILE,], },);
  await fixtureGit({ folder: main, args: ['commit', '--quiet', '--message=first lock', '--', TOOLCHAIN_LOCK_FILE,], },);
  await fixtureGit({ folder: main, args: ['branch', 'before-the-update',], },);
  await writeFile(join(main, TOOLCHAIN_LOCK_FILE,), '{ "moved": true }\n', 'utf8',);
  await fixtureGit({
    folder: main,
    args: ['commit', '--quiet', `--message=${TOOLCHAIN_UPDATE_SUBJECT}`, '--', TOOLCHAIN_LOCK_FILE,],
  },);
  await fixtureGit({ folder: main, args: ['worktree', 'add', '--quiet', linked, 'before-the-update',], },);
  /**
   Name and time of the update commit.
   */
  const [commit = '', committedAt = '',] = (await fixtureGit({
    folder: main,
    args: ['log', '--max-count=1', '--format=%H %cI',],
  },)).trim()
    .split(' ',);
  return {
    main,
    linked,
    commit,
    committedAt,
  };
}

/**
 The line the command prints for the fixture's lock, moved moments ago.

 @param commit - update commit

 @param committedAt - its time as Git printed it

 @returns the line without its newline

 @example
 ```ts
 lastMoveLine({ commit: 'abc', committedAt: '2026-01-01T00:00:00+00:00' });
 ```
 */
function lastMoveLine({
  commit,
  committedAt,
}: {
  readonly commit: string;
  readonly committedAt: string;
},): string {
  return `The toolchain lock last moved less than a minute ago (commit ${commit.slice(0, SHOWN_COMMIT_LENGTH,)}, `
    + `${new Date(committedAt,).toISOString()}).`;
}

/**
 Stand-in `systemctl` that records its arguments and answers `show` for the two units, refusing every other verb.

 @param askedPath - file receiving one JSON line of the program's name and arguments per start

 @param timer - capture answering for the timer, or nothing when the manager cannot be reached

 @param service - capture answering for the service

 @returns program body

 @example
 ```ts
 standInSystemctl({ askedPath: '/a/asked.jsonl', timer: TIMER_ENABLED, service: SERVICE_SUCCEEDED });
 ```
 */
function standInSystemctl({
  askedPath,
  timer,
  service,
}: {
  readonly askedPath: string;
  readonly timer: string;
  readonly service: string;
},): string {
  /**
   Captured answer per unit, empty when the manager cannot be reached.
   */
  const answers = timer === ''
    ? {}
    : {
      [TIMER_UNIT]: join(CAPTURES, timer,),
      [SERVICE_UNIT]: join(CAPTURES, service,),
    };
  return `const { appendFileSync, readFileSync } = require('node:fs')
const args = process.argv.slice(2)
appendFileSync(${JSON.stringify(askedPath,)}, \`\${JSON.stringify(['systemctl', ...args])}\\n\`)
const answer = ${JSON.stringify(answers,)}[args[2]]
if (args[1] === 'show' && answer !== undefined) process.stdout.write(readFileSync(answer))
else {
  process.stderr.write(readFileSync(${JSON.stringify(join(CAPTURES, MANAGER_UNREACHABLE,),)}))
  process.exitCode = 1
}
`;
}

/**
 Stand-in `systemd-analyze` that records its arguments and answers `timespan` for the captured delays.

 @param askedPath - file receiving one JSON line per start

 @returns program body

 @example
 ```ts
 standInSystemdAnalyze('/a/asked.jsonl');
 ```
 */
function standInSystemdAnalyze(askedPath: string,): string {
  /**
   Captured answer per delay.
   */
  const answers = Object.fromEntries(Object.entries(TIMESPAN_CAPTURES,)
    .map(function inCaptures([delay, capture,],): [string, string,] {
      return [delay, join(CAPTURES, capture,),];
    },),);
  return `const { appendFileSync, readFileSync } = require('node:fs')
const args = process.argv.slice(2)
appendFileSync(${JSON.stringify(askedPath,)}, \`\${JSON.stringify(['systemd-analyze', ...args])}\\n\`)
const answer = ${JSON.stringify(answers,)}[args[1]]
if (args[0] === 'timespan' && answer !== undefined) process.stdout.write(readFileSync(answer))
else process.exitCode = 1
`;
}

/**
 Start the command with the stand-ins and the standing Git alone on its `PATH`.

 @param folder - disposable folder, the command's home

 @param cwd - folder the command is started in

 @param args - command-line arguments

 @param timer - capture answering for the timer, or nothing when the manager cannot be reached

 @param service - capture answering for the service

 @returns exit status, both streams and every program start the stand-ins saw

 @example
 ```ts
 await startCommand({ folder, cwd, args: [], timer: TIMER_ENABLED, service: SERVICE_SUCCEEDED });
 ```
 */
async function startCommand({
  folder,
  cwd,
  args,
  timer,
  service,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly args: readonly string[];
  readonly timer: string;
  readonly service: string;
},): Promise<{
  readonly status: unknown;
  readonly stdout: string;
  readonly stderr: string;
  readonly asked: readonly (readonly string[])[];
}> {
  /**
   Folder holding the stand-ins and the link to Git, the whole of the command's `PATH`.
   */
  const programs = join(folder, 'programs',);
  /**
   Record of the stand-ins' starts.
   */
  const askedPath = join(folder, 'manager-programs-asked.jsonl',);
  await writeStandInNodePrograms({
    folder: programs,
    programs: {
      systemctl: standInSystemctl({ askedPath, timer, service, },),
      'systemd-analyze': standInSystemdAnalyze(askedPath,),
    },
  },);
  await symlink(standingGitProgram, join(programs, 'git',),);
  /**
   The started command.
   */
  const child = spawn(process.execPath, [COMMAND_PATH, ...args,], {
    cwd,
    env: {
      GIT_CONFIG_GLOBAL: '/dev/null',
      GIT_CONFIG_NOSYSTEM: '1',
      HOME: folder,
      PATH: programs,
      TMPDIR: folder,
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
  /**
   One line per start of a stand-in.
   */
  const askedLines = (await readFile(askedPath, 'utf8',)).split('\n',)
    .filter(function holdsAStart(line,): boolean {
      return line !== '';
    },);
  return {
    status,
    stdout,
    stderr,
    asked: askedLines.map(function parsed(line,): readonly string[] {
      return JSON.parse(line,) as readonly string[];
    },),
  };
}

/**
 What the command may ask of the manager: the two `show` requests and the delay's conversion, and no verb that changes
 a unit.

 @param delay - delay the timer's answer holds

 @returns the program starts in order

 @example
 ```ts
 readingRequests('2h');
 ```
 */
function readingRequests(delay: keyof typeof TIMESPAN_CAPTURES,): readonly (readonly string[])[] {
  return [
    ...[
      [TIMER_UNIT, TIMER_PROPERTIES,] as const,
      [SERVICE_UNIT, SERVICE_PROPERTIES,] as const,
    ].map(function show([unit, properties,],): readonly string[] {
      return [
        'systemctl',
        '--user',
        'show',
        unit,
        ...properties.map(function propertyArgument(name,): string {
          return `--property=${name}`;
        },),
        '--no-ask-password',
      ];
    },),
    ['systemd-analyze', 'timespan', delay,],
  ];
}

//endregion Fixture

await describe({
  name: 'the started task-daily-update-status command',
  children: [
    it({
      name: 'prints nothing when the timer runs, the last run succeeded and the lock moved just now',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'daily-update-status-started-', },);
        const { main, } = await makeCheckouts(folder.path,);
        const { status, stdout, stderr, asked, } = await startCommand({
          folder: folder.path,
          cwd: main,
          args: [],
          timer: TIMER_ENABLED,
          service: SERVICE_SUCCEEDED,
        },);
        expect(stderr,).toBe('',);
        expect(stdout,).toBe('',);
        expect(status,).toBe(0,);
        expect(asked,).toEqual(readingRequests('2h',),);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
    it({
      name: 'says a disabled timer is off, names the commit that last moved the lock and the command that restores it',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'daily-update-status-started-', },);
        const checkouts = await makeCheckouts(folder.path,);
        const { status, stdout, asked, } = await startCommand({
          folder: folder.path,
          cwd: folder.path,
          args: ['--repository', checkouts.main,],
          timer: TIMER_DISABLED,
          service: SERVICE_SUCCEEDED,
        },);
        expect(stdout,).toBe(
          [
            'The daily update timer is off: the service manager reports the timer unit disabled, so nothing has updated '
              + 'the toolchain, the machine-global tools or the dependency locks.',
            lastMoveLine(checkouts,),
            `Restore it with: \`systemctl --user enable --no-reload --now ${TIMER_UNIT}\``,
            '',
          ].join('\n',),
        );
        expect(status,).toBe(0,);
        expect(asked,).toEqual(readingRequests('0',),);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
    it({
      name: 'says the last run failed and how to read why, while the timer runs',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'daily-update-status-started-', },);
        const { main, } = await makeCheckouts(folder.path,);
        const { status, stdout, } = await startCommand({
          folder: folder.path,
          cwd: main,
          args: [],
          timer: TIMER_ENABLED,
          service: SERVICE_FAILED,
        },);
        expect(stdout,).toBe(
          [
            "The daily update's last run failed: the service manager reports result exit-code with main process status "
              + '1, and that run ended Sat 2026-11-28 18:02:22 EST.',
            `Read why with: \`journalctl --user --unit ${SERVICE_UNIT} --invocation=50ebf7304ee743409a4f43d9a56cd821\``,
            '',
          ].join('\n',),
        );
        expect(status,).toBe(0,);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
    it({
      name: "reads the main checkout's history when started in a linked worktree whose branch has no daily update",
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'daily-update-status-started-', },);
        const { linked, } = await makeCheckouts(folder.path,);
        const { status, stdout, } = await startCommand({
          folder: folder.path,
          cwd: linked,
          args: [],
          timer: TIMER_ENABLED,
          service: SERVICE_SUCCEEDED,
        },);
        expect(stdout,).toBe('',);
        expect(status,).toBe(0,);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
    it({
      name: 'says the timer could not be read, and calls it no fault, when no service manager answers',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'daily-update-status-started-', },);
        const checkouts = await makeCheckouts(folder.path,);
        const { status, stdout, } = await startCommand({
          folder: folder.path,
          cwd: checkouts.main,
          args: [],
          timer: '',
          service: '',
        },);
        expect(stdout,).toBe(
          [
            'The daily update timer could not be read: Failed to connect to user scope bus via local transport: '
              + 'Argument list too long. Nothing is known about it here, and that is not counted as a fault.',
            lastMoveLine(checkouts,),
            '',
          ].join('\n',),
        );
        expect(status,).toBe(0,);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
  ],
},);
