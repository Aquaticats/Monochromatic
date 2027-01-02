/**
 The three steps a person takes with the units of the hooks service: installing and starting the socket, removing them, and
 checking that the installed files are what the checkout renders and that the service answers a question.

 Each case gives a runner that answers instead of asking a service manager, a question answerer that answers instead of reaching
 the network, and a folder of its own under the account's scratch, so a step is shown writing and reading real files without
 this machine's manager or its `~/.config` being asked anything. The runner refuses a reload the way this package's other unit
 installer does, so a case that reaches one fails.

 @module
 */

import {
  cp,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  stat,
  utimes,
  writeFile,
} from 'node:fs/promises';
import {
  createServer,
} from 'node:http';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  ALERT_UNIT_NAME,
  CLAUDE_CODE_HOOK_TIMEOUT_SECONDS,
  CLAUDE_CODE_SETTINGS_LINES,
  INSTALL_COMMAND,
  QUESTION_ANSWER_BOUND_MS,
  SERVICE_BASE_URL,
  SERVICE_PORT,
  SERVICE_UNIT_NAME,
  SOCKET_UNIT_NAME,
  askTheHooksService,
  checkTheUnits,
  installTheUnits,
  mainOfInstallTheHooksService,
  renderedUnitsOf,
  uninstallTheUnits,
  valuesOf,
} from '../dist/final/node/index.mjs';

//region Constants

/**
 The prefix of one case's fixture folder, so a reader of the scratch root knows what made it.
 */
const FOLDER_PREFIX = 'hooks-service-units-';

/**
 The interpreter a case's `which` answers, which no case runs.
 */
const NODE = '/usr/bin/node';

/**
 The text one case stands in for a rendered service, which no case reads as a real unit.
 */
const SERVICE_TEXT = '[Service]\nExecStart=/usr/bin/node /repo/bundle.mjs\n';

/**
 The text one case stands in for a rendered socket.
 */
const SOCKET_TEXT = '[Socket]\nListenStream=127.0.0.1:27411\n';

/**
 The text one case stands in for a rendered alert template.
 */
const ALERT_TEXT = '[Service]\nExecStart=/usr/bin/node /repo/notify.ts %i\n';

/**
 The record of what a reload of this workstation's user manager did, which every sentence that offers a person the reload cites.
 */
const RELOAD_RECORD_PATH
  = 'doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md';

/**
 What one unit the manager holds looks like in `systemctl list-units`, copied from the model's container probe of 2026-11-30.
 */
const HELD_SOCKET_LINE = `${SOCKET_UNIT_NAME} loaded active running Socket for the standing service that answers Claude Code's`
  + ' hook questions';

/**
 The same for the service, as a manager that has run it lists it.
 */
const HELD_SERVICE_LINE = `${SERVICE_UNIT_NAME} loaded active running Standing service that answers Claude Code's guardrail and`
  + ' Bash output filter hooks';

/**
 What this workstation's login manager answered about this account, captured from `loginctl show-user <account>
 --property=Linger` on 2026-12-08: the account lingers, so its manager survives a logout and a login reads no unit file again.
 */
const LINGER_YES = 'Linger=yes';

//endregion

//region What one case is given

/**
 One answer a case's scripted manager gives.
 */
type Answer = {
  readonly status: number;
  readonly stdout: string;
  readonly stderr?: string;
};

/**
 What one case records and answers.
 */
type Fixture = {
  /**
   The home the units are written into, which is removed when the case's scope ends.
   */
  readonly home: string;

  /**
   The checkout the units name.
   */
  readonly repository: string;

  /**
   A linked worktree of that checkout, marked with the two files Git writes into one.
   */
  readonly worktree: string;

  /**
   The folder the units are written into.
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
   What the manager answers, by the word of the command line that decides which answer this question gets, one answer per
   asking and the last one for every asking after them.
   */
  readonly answers: Record<string, Answer[]>;

  /**
   Removes the case's folder.
   */
  [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 The words that decide which answer a command line gets, the longest first so `list-units` is read before `units`.
 */
const QUESTION_WORDS: readonly string[] = [
  'list-units',
  'show-user',
  'reset-failed',
  'daemon-reload',
  'is-enabled',
  'is-active',
  'disable',
  'enable',
  'verify',
  'stop',
  'start',
];

/**
 Makes a folder with a home, a checkout-shaped repository holding the package's unit templates and a stub bundle, and a record
 of the commands and lines one step will make.

 @param answerOverrides - the manager's answers that differ from the ones a standing install gives

 @returns the fixture

 @example
 ```ts
 await using fixture = await makeFixture();
 ```
 */
async function makeFixture(
  answerOverrides: Record<string, Answer[]> = {},
): Promise<Fixture> {
  await mkdir(scratchRoot(), { recursive: true, },);
  /**
   The case's own folder.
   */
  const folder = await mkdtemp(join(scratchRoot(), FOLDER_PREFIX,),);
  /**
   The home whose `~/.config/systemd/user` the units land in.
   */
  const home = join(folder, 'home',);
  /**
   The checkout the units name.
   */
  const repository = join(folder, 'checkout',);
  /**
   A linked worktree of the fake checkout.
   */
  const worktree = join(folder, 'worktree-one',);
  /**
   The package folder inside the fake checkout.
   */
  const packageFolder = join(repository, 'package', 'claude-code-plugin', 'hooks-answered-by-one-service',);
  await mkdir(home, { recursive: true, },);
  await mkdir(join(repository, '.git', 'worktrees', 'one',), { recursive: true, },);
  await mkdir(worktree, { recursive: true, },);
  await writeFile(join(worktree, '.git',), `gitdir: ${join(repository, '.git', 'worktrees', 'one',)}\n`, 'utf8',);
  await writeFile(join(repository, '.git', 'worktrees', 'one', 'commondir',), '../..\n', 'utf8',);
  await mkdir(join(packageFolder, 'systemd',), { recursive: true, },);
  await mkdir(join(packageFolder, 'bundle', 'node',), { recursive: true, },);
  await mkdir(join(repository, 'package', 'desktop-notification', 'core', 'src', 'bin',), { recursive: true, },);
  await Promise.all([SOCKET_UNIT_NAME, SERVICE_UNIT_NAME, ALERT_UNIT_NAME,].map(async function copySource(unitName,) {
    await cp(
      new URL(`../systemd/${unitName}`, import.meta.url,),
      join(packageFolder, 'systemd', unitName,),
    );
  },),);
  await writeFile(join(packageFolder, 'bundle', 'node', 'index.mjs',), '', 'utf8',);
  await writeFile(
    join(repository, 'package', 'desktop-notification', 'core', 'src', 'bin', 'post-notification.ts',),
    '',
    'utf8',
  );
  return {
    home,
    repository,
    worktree,
    unitDirectory: join(home, '.config', 'systemd', 'user',),
    commands: [],
    reported: [],
    answers: {
      // A standing install: the manager holds nothing of the units, every command succeeds, and every question gets the one word
      // the part needs.
      'list-units': [{ status: 0, stdout: '', },],
      'is-enabled': [{ status: 0, stdout: 'enabled\n', },],
      'is-active': [{ status: 0, stdout: 'active\n', },],
      'enable': [{ status: 0, stdout: '', },],
      'disable': [{ status: 0, stdout: '', },],
      'stop': [{ status: 0, stdout: '', },],
      'start': [{ status: 0, stdout: '', },],
      'reset-failed': [{ status: 0, stdout: '', },],
      'verify': [{ status: 0, stdout: '', },],
      'daemon-reload': [{ status: 0, stdout: '', },],
      'show-user': [{ status: 0, stdout: `${LINGER_YES}\n`, },],
      ...answerOverrides,
    },
    async [Symbol.asyncDispose]() {
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

/**
 The runner one case gives a step, which records each command and answers from the fixture.

 A command that asks the manager to reload is refused rather than answered: no step of these units reloads this account's service
 manager, and a case that reaches one is a case that fails.

 @param fixture - the fixture holding the answers and the record

 @returns a runner that asks no service manager anything

 @throws Error when a step asks the manager to reload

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
    if (request.words.includes('daemon-reload',)) {
      throw new Error(
        `a step asked the account's service manager to reload: ${request.command} ${request.words.join(' ',)}. A reload of that`
          + ` manager once took 139770 ms and ended the graphical session (${RELOAD_RECORD_PATH}), so no step asks for one.`,
      );
    }
    if (request.command === 'git') {
      if (request.words.includes('--absolute-git-dir',)) {
        return { status: 0, stdout: `${fixture.repository}/.git\n`, stderr: '', };
      }
      return { status: 0, stdout: '.git\n', stderr: '', };
    }
    if (request.command === 'which') {
      return { status: 0, stdout: `${NODE}\n`, stderr: '', };
    }
    /**
     The word of the command line that decides which answer this question gets.
     */
    const question = QUESTION_WORDS.find(function isAQuestion(word,) {
      return request.words.includes(word,);
    },) ?? request.words.at(-1,) ?? '';
    /**
     The answers this question has left, the last one repeating for every asking after it.
     */
    const queue = fixture.answers[question] ?? [{ status: 0, stdout: '', },];
    const answered = (queue.length > 1 ? queue.shift() : queue[0]) ?? { status: 0, stdout: '', };
    return { status: answered.status, stdout: answered.stdout, stderr: answered.stderr ?? '', };
  };
}

/**
 Says which files a folder holds, sorted.

 @param folder - the folder to list

 @returns the names it holds
 */
async function namesIn(folder: string,): Promise<readonly string[]> {
  const { readdir, } = await import('node:fs/promises');
  return (await readdir(folder,)).toSorted();
}

/**
 Runs one action that must refuse, and answers the error it threw so a case can read its message.

 @param action - the action that must throw

 @returns the thrown error, or an error saying the action did not throw

 @example
 ```ts
 const caught = await caughtErrorOf(async () => await main({ argv: [], },));
 ```
 */
async function caughtErrorOf(action: () => Promise<unknown>,): Promise<Error> {
  try {
    await action();
    return new Error('the action returned without an error',);
  }
  catch (error) {
    return Error.isError(error,) ? error : new Error(String(error,),);
  }
}

/**
 The three units one step is given.

 @returns each unit's name and text
 */
function unitsFor(): ReadonlyMap<string, string> {
  return new Map([
    [SOCKET_UNIT_NAME, SOCKET_TEXT,],
    [SERVICE_UNIT_NAME, SERVICE_TEXT,],
    [ALERT_UNIT_NAME, ALERT_TEXT,],
  ],);
}

/**
 Writes the three unit files a check reads.

 @param fixture - the case the files are written into
 */
async function standingUnits(fixture: Fixture,): Promise<void> {
  await mkdir(fixture.unitDirectory, { recursive: true, },);
  await Promise.all([...unitsFor(),].map(async function writeOne([unitName, text,]: readonly [string, string],) {
    await writeFile(join(fixture.unitDirectory, unitName,), text, 'utf8',);
  },),);
}

//endregion

await describe({
  name: 'the units of the hooks service',
  children: [
    describe({
      name: renderedUnitsOf.name,
      children: [
        it({
          name: 'renders the socket, service and alert with the port, limits and programs, and no placeholder left',
          fn: async () => {
            await using fixture = await makeFixture();
            const units = await renderedUnitsOf({
              repository: fixture.repository,
              values: valuesOf({ repository: fixture.repository, node: NODE, },),
            },);
            expect([...units.keys(),],).toEqual([SOCKET_UNIT_NAME, SERVICE_UNIT_NAME, ALERT_UNIT_NAME,],);
            const socket = units.get(SOCKET_UNIT_NAME,) ?? '';
            expect(socket,).toContain(`ListenStream=127.0.0.1:${String(SERVICE_PORT,)}`,);
            expect(socket,).toContain('WantedBy=sockets.target',);
            expect(socket,).toContain('OnFailure=claude-code-hooks-alert@%n.service',);
            expect(socket,).toContain('StartLimitIntervalSec=0',);
            const service = units.get(SERVICE_UNIT_NAME,) ?? '';
            expect(service,).toContain('StartLimitIntervalSec=0',);
            expect(service,).toContain('OnFailure=claude-code-hooks-alert@%n.service',);
            expect(service,).toContain(`ExecStart=${NODE} `,);
            expect(service,).toContain(join(fixture.repository, 'package', 'claude-code-plugin', 'hooks-answered-by-one-service', 'bundle', 'node', 'index.mjs',),);
            expect(service,).toContain('Environment=UV_THREADPOOL_SIZE=9',);
            expect(service,).toContain('LimitNOFILE=65536',);
            expect(service,).toContain('MemoryMax=640M',);
            expect(service,).toContain('MemorySwapMax=640M',);
            expect(service,).toContain('TasksMax=128',);
            expect(service.split('\n',).some(function isInstallSection(line,) {
              return line.trim() === '[Install]';
            },),).toBe(false,);
            const alert = units.get(ALERT_UNIT_NAME,) ?? '';
            expect(alert,).toContain('journalctl --user --unit %i --lines 50',);
            expect(alert,).toContain('commands of Claude Code are not checked and their output is not shortened until the hooks service runs again',);
            expect(alert,).toContain('StartLimitIntervalSec=1h',);
            expect(alert,).toContain('StartLimitBurst=1',);
            for (const [, text,] of units) {
              expect(text,).not.toContain('@REPOSITORY@',);
              expect(text,).not.toContain('@NODE@',);
              expect(text,).not.toContain('@PORT@',);
              expect(text,).not.toContain('@ALERT_ON_FAILURE@',);
              expect(text,).not.toContain('@BUNDLE@',);
              expect(text,).not.toContain('@POST_NOTIFICATION_PROGRAM@',);
              expect(text,).not.toContain('@UV_THREADPOOL_SIZE@',);
              expect(text,).not.toContain('@NOFILE_LIMIT@',);
            }
          },
        },),
        it({
          name: 'answers a question before the timeout the printed settings give Claude Code',
          fn: async () => {
            /**
             Parsed printed settings object.
             */
            const settings: unknown = JSON.parse(CLAUDE_CODE_SETTINGS_LINES,);
            expect(settings,).toHaveProperty('timeout', CLAUDE_CODE_HOOK_TIMEOUT_SECONDS,);
            expect(QUESTION_ANSWER_BOUND_MS,).toBeLessThan(CLAUDE_CODE_HOOK_TIMEOUT_SECONDS * 1_000,);
          },
        },),
      ],
    },),
    describe({
      name: installTheUnits.name,
      children: [
        it({
          name: 'writes the three units, verifies them, and enables and starts the socket without a reload',
          fn: async () => {
            await using fixture = await makeFixture();
            const exitCode = await installTheUnits({
              unitDirectory: fixture.unitDirectory,
              repository: fixture.repository,
              units: unitsFor(),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(0,);
            expect(await namesIn(fixture.unitDirectory,),).toEqual([SOCKET_UNIT_NAME, SERVICE_UNIT_NAME, ALERT_UNIT_NAME,].toSorted(),);
            expect(await readFile(join(fixture.unitDirectory, SERVICE_UNIT_NAME,), 'utf8',),).toBe(SERVICE_TEXT,);
            expect(fixture.commands[0],).toContain('systemd-analyze --user verify',);
            expect(fixture.commands,).toContain(
              `systemctl --user --no-ask-password list-units --all --no-pager --no-legend --plain ${SOCKET_UNIT_NAME} ${SERVICE_UNIT_NAME}`,
            );
            expect(fixture.commands.some(function stops(command,) {
              return command.includes('stop',);
            },),).toBe(false,);
            expect(fixture.commands.at(-1,),).toBe(
              `systemctl --user --no-ask-password enable --no-reload --now ${SOCKET_UNIT_NAME}`,
            );
            expect(fixture.reported.join('\n',),).toContain(CLAUDE_CODE_SETTINGS_LINES,);
            expect(fixture.reported.join('\n',),).toContain(`${SERVICE_BASE_URL}/guardrail`,);
          },
        },),
        it({
          name: 'replaces a unit file only when its text differs',
          fn: async () => {
            await using fixture = await makeFixture();
            await mkdir(fixture.unitDirectory, { recursive: true, },);
            await writeFile(join(fixture.unitDirectory, SERVICE_UNIT_NAME,), SERVICE_TEXT, 'utf8',);
            /**
             A time long before this case runs, which an unchanged write must keep.
             */
            const old = new Date(1_700_000_000_000,);
            await utimes(join(fixture.unitDirectory, SERVICE_UNIT_NAME,), old, old,);
            const exitCode = await installTheUnits({
              unitDirectory: fixture.unitDirectory,
              repository: fixture.repository,
              units: unitsFor(),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(0,);
            expect((await stat(join(fixture.unitDirectory, SERVICE_UNIT_NAME,),)).mtimeMs,).toBe(old.getTime(),);
          },
        },),
        it({
          name: 'makes the manager let go of a copy it holds before it enables the socket',
          fn: async () => {
            await using fixture = await makeFixture({
              'list-units': [
                { status: 0, stdout: `${HELD_SOCKET_LINE}\n${HELD_SERVICE_LINE}\n`, },
                { status: 0, stdout: '', },
              ],
            },);
            const exitCode = await installTheUnits({
              unitDirectory: fixture.unitDirectory,
              repository: fixture.repository,
              units: unitsFor(),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(0,);
            expect(fixture.commands,).toContain(`systemctl --user --no-ask-password reset-failed ${SERVICE_UNIT_NAME}`,);
            expect(fixture.commands,).toContain(`systemctl --user --no-ask-password reset-failed ${SOCKET_UNIT_NAME}`,);
            expect(fixture.commands,).toContain(`systemctl --user --no-ask-password stop ${SERVICE_UNIT_NAME}`,);
            expect(fixture.commands,).toContain(`systemctl --user --no-ask-password stop ${SOCKET_UNIT_NAME}`,);
            expect(fixture.commands.at(-1,),).toBe(
              `systemctl --user --no-ask-password enable --no-reload --now ${SOCKET_UNIT_NAME}`,
            );
          },
        },),
        it({
          name: 'starts the socket again on the words the manager holds when it will not let go, and says when the file is read',
          fn: async () => {
            await using fixture = await makeFixture({
              'list-units': [{ status: 0, stdout: `${HELD_SOCKET_LINE}\n${HELD_SERVICE_LINE}\n`, },],
            },);
            const exitCode = await installTheUnits({
              unitDirectory: fixture.unitDirectory,
              repository: fixture.repository,
              units: unitsFor(),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(1,);
            expect(fixture.commands.at(-1,),).toBe(`systemctl --user --no-ask-password start ${SOCKET_UNIT_NAME}`,);
            expect(fixture.reported.at(-1,),).toContain('the socket runs again, with the OLDER words the manager holds',);
            expect(fixture.reported.at(-1,),).toContain('systemctl --user daemon-reload',);
            expect(fixture.reported.at(-1,),).toContain(RELOAD_RECORD_PATH,);
            expect(fixture.commands.some(function enables(command,) {
              return command.includes('enable',);
            },),).toBe(false,);
          },
        },),
        it({
          name: 'keeps the files and enables nothing when the manager refuses the units',
          fn: async () => {
            await using fixture = await makeFixture({ verify: [{ status: 1, stdout: '', },], },);
            const exitCode = await installTheUnits({
              unitDirectory: fixture.unitDirectory,
              repository: fixture.repository,
              units: unitsFor(),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(1,);
            expect(await namesIn(fixture.unitDirectory,),).toHaveLength(3,);
            expect(fixture.reported[0],).toContain('the unit verification failed',);
            expect(fixture.commands.some(function enables(command,) {
              return command.includes('enable',);
            },),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: uninstallTheUnits.name,
      children: [
        it({
          name: 'disables the socket, stops the service, removes the three files, and says what stands',
          fn: async () => {
            await using fixture = await makeFixture();
            await standingUnits(fixture,);
            const exitCode = await uninstallTheUnits({
              unitDirectory: fixture.unitDirectory,
              unitNames: [SOCKET_UNIT_NAME, SERVICE_UNIT_NAME, ALERT_UNIT_NAME,],
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(0,);
            expect(await namesIn(fixture.unitDirectory,),).toEqual([],);
            expect(fixture.commands[0],).toBe(`systemctl --user --no-ask-password is-enabled ${SOCKET_UNIT_NAME}`,);
            expect(fixture.commands,).toContain(`systemctl --user --no-ask-password disable --no-reload --now ${SOCKET_UNIT_NAME}`,);
            expect(fixture.commands,).toContain(`systemctl --user --no-ask-password stop ${SERVICE_UNIT_NAME}`,);
            expect(fixture.reported.at(-1,),).toContain('until --install is run again',);
          },
        },),
        it({
          name: 'removes nothing from a manager that never heard of the units, and says so',
          fn: async () => {
            await using fixture = await makeFixture({
              'is-enabled': [{ status: 4, stdout: 'not-found\n', },],
              'stop': [{ status: 5, stdout: '', stderr: `Failed to stop ${SERVICE_UNIT_NAME}: Unit ${SERVICE_UNIT_NAME} not loaded.\n`, },],
            },);
            await standingUnits(fixture,);
            const exitCode = await uninstallTheUnits({
              unitDirectory: fixture.unitDirectory,
              unitNames: [SOCKET_UNIT_NAME, SERVICE_UNIT_NAME, ALERT_UNIT_NAME,],
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(0,);
            expect(await namesIn(fixture.unitDirectory,),).toEqual([],);
            expect(fixture.commands.some(function disables(command,) {
              return command.includes('disable',);
            },),).toBe(false,);
          },
        },),
        it({
          name: 'removes the files even when the manager refuses the disable, and says so',
          fn: async () => {
            await using fixture = await makeFixture({
              'disable': [{ status: 5, stdout: '', stderr: 'Failed to stop: Access denied\n', },],
            },);
            await standingUnits(fixture,);
            const exitCode = await uninstallTheUnits({
              unitDirectory: fixture.unitDirectory,
              unitNames: [SOCKET_UNIT_NAME, SERVICE_UNIT_NAME, ALERT_UNIT_NAME,],
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(1,);
            expect(await namesIn(fixture.unitDirectory,),).toEqual([],);
            expect(fixture.reported[0],).toContain('the units are still in place',);
            expect(fixture.reported[0],).toContain('Access denied',);
          },
        },),
      ],
    },),
    describe({
      name: checkTheUnits.name,
      children: [
        it({
          name: 'says every part stands when the files match, the socket is active and the service answers',
          fn: async () => {
            await using fixture = await makeFixture();
            await standingUnits(fixture,);
            const exitCode = await checkTheUnits({
              unitDirectory: fixture.unitDirectory,
              repository: fixture.repository,
              units: unitsFor(),
              run: runnerFor({ fixture, }),
              ask: async function ask() {
                return { status: 200, body: '{}', };
              },
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(0,);
            expect(fixture.reported).toHaveLength(1,);
            expect(fixture.reported[0],).toContain('the hooks service stands',);
            expect(fixture.reported[0],).toContain(`${SERVICE_BASE_URL}/guardrail`,);
          },
        },),
        it({
          name: 'says a unit is missing and names the command that installs it',
          fn: async () => {
            await using fixture = await makeFixture();
            const exitCode = await checkTheUnits({
              unitDirectory: fixture.unitDirectory,
              repository: fixture.repository,
              units: unitsFor(),
              run: runnerFor({ fixture, }),
              ask: async function ask() {
                return { status: 200, body: '{}', };
              },
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(1,);
            expect(fixture.reported.join('\n',),).toContain('is not there',);
            expect(fixture.reported.join('\n',),).toContain(INSTALL_COMMAND,);
          },
        },),
        it({
          name: 'says a unit file is not what this checkout renders now',
          fn: async () => {
            await using fixture = await makeFixture();
            await standingUnits(fixture,);
            await writeFile(join(fixture.unitDirectory, SERVICE_UNIT_NAME,), '[Service]\nExecStart=/old\n', 'utf8',);
            const exitCode = await checkTheUnits({
              unitDirectory: fixture.unitDirectory,
              repository: fixture.repository,
              units: unitsFor(),
              run: runnerFor({ fixture, }),
              ask: async function ask() {
                return { status: 200, body: '{}', };
              },
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(1,);
            expect(fixture.reported.join('\n',),).toContain('is not what this checkout renders now',);
          },
        },),
        it({
          name: 'says the service did not answer a question and names the journal command',
          fn: async () => {
            await using fixture = await makeFixture();
            await standingUnits(fixture,);
            const exitCode = await checkTheUnits({
              unitDirectory: fixture.unitDirectory,
              repository: fixture.repository,
              units: unitsFor(),
              run: runnerFor({ fixture, }),
              ask: async function ask() {
                throw new Error('connect ECONNREFUSED 127.0.0.1:27411',);
              },
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(1,);
            expect(fixture.reported.join('\n',),).toContain('did not answer a question',);
            expect(fixture.reported.join('\n',),).toContain(`journalctl --user --unit ${SERVICE_UNIT_NAME} --lines 50`,);
          },
        },),
      ],
    },),
    describe({
      name: mainOfInstallTheHooksService.name,
      children: [
        it({
          name: 'installs into the named home below .config/systemd/user only',
          fn: async () => {
            await using fixture = await makeFixture();
            const exitCode = await mainOfInstallTheHooksService({
              argv: [
                '--install',
                '--home',
                fixture.home,
                '--repository',
                fixture.repository,
              ],
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(0,);
            expect(await namesIn(fixture.unitDirectory,),).toEqual([SOCKET_UNIT_NAME, SERVICE_UNIT_NAME, ALERT_UNIT_NAME,].toSorted(),);
            expect(await namesIn(fixture.home,),).toEqual(['.config',],);
          },
        },),
        it({
          name: 'refuses a checkout that is a linked worktree',
          fn: async () => {
            await using fixture = await makeFixture();
            const caught = await caughtErrorOf(async function installFromWorktree() {
              await mainOfInstallTheHooksService({
                argv: [
                  '--install',
                  '--home',
                  fixture.home,
                  '--repository',
                  fixture.worktree,
                ],
                run: runnerFor({ fixture, }),
                report: function report(line,) {
                  fixture.reported.push(line,);
                },
              },);
            },);
            expect(caught.message,).toContain('linked worktree',);
          },
        },),
        it({
          name: 'refuses words that name no step or two steps',
          fn: async () => {
            await using fixture = await makeFixture();
            const caught = await caughtErrorOf(async function installAndCheck() {
              await mainOfInstallTheHooksService({
                argv: ['--install', '--check',],
                run: runnerFor({ fixture, }),
                report: function report(line,) {
                  fixture.reported.push(line,);
                },
              },);
            },);
            expect(caught.message,).toContain('exactly one of',);
          },
        },),
      ],
    },),
    describe({
      name: askTheHooksService.name,
      children: [
        it({
          name: 'asks POST /guardrail with a JSON Host and no Origin, and answers the status and body',
          fn: async function testAsking(): Promise<void> {
            const seen: Record<string, string> = {
              method: '',
              url: '',
              host: '',
              origin: '',
              type: '',
              body: '',
            };
            const server = createServer(function answer(request, response) {
              seen.method = request.method ?? '';
              seen.url = request.url ?? '';
              seen.host = request.headers.host ?? '';
              seen.origin = request.headers.origin ?? '';
              seen.type = request.headers['content-type'] ?? '';
              const received = { body: '', };
              request.on('data', function chunk(part: Buffer) {
                received.body += part.toString('utf8',);
              },);
              request.on('end', function done() {
                seen.body = received.body;
                response.writeHead(200, { 'content-type': 'application/json', },);
                response.end('{}',);
              },);
            },);
            await new Promise<void>(function listen(resolve) {
              server.listen(0, '127.0.0.1', resolve,);
            },);
            await using _server = {
              async [Symbol.asyncDispose]() {
                await new Promise<void>(function close(resolve) {
                  server.close(function closed() {
                    resolve();
                  },);
                },);
              },
            };
            const address = server.address();
            expect((address !== null) && ((typeof address) === 'object'),).toBe(true,);
            const port = ((typeof address) === 'object') && (address !== null) ? address.port : 0;
            const answer = await askTheHooksService({ port, },);
            expect(answer.status,).toBe(200,);
            expect(answer.body,).toBe('{}',);
            expect(seen.method,).toBe('POST',);
            expect(seen.url,).toBe('/guardrail',);
            expect(seen.host,).toBe(`127.0.0.1:${String(port,)}`,);
            expect(seen.origin,).toBe('',);
            expect(seen.type,).toBe('application/json',);
            expect(seen.body,).toContain('PreToolUse',);
          },
          timeout: 20_000,
        },),
      ],
    },),
  ],
},);
