/**
 The three steps a person takes with the two units: installing them and starting the path unit, removing them, and saying whether every
 part stands.

 Each case gives a runner that answers instead of asking a service manager, and a folder of its own under the account's scratch, so a
 step is shown writing and removing real files without a manager of this machine being asked anything.

 The runner holds one rule for every case: a command whose words ask the manager to reload is the command this round took out of the
 steps, so the runner refuses it instead of answering, and every case that reaches one fails. The measurements behind that rule, and the
 record of what a reload did on this workstation, are in
 `doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`.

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

/**
 The command one case reads as the install a person types, which the check names as the step that mends a stopped watch.
 */
const INSTALL_COMMAND = 'pants --no-pantsd run //:node -- package/pi-shared/subagent-driver/src/install-the-pi-plugins-rebuild-unit.ts --install';

/**
 The record of what a reload of this workstation's user manager did, which every sentence that offers a person the reload cites.
 */
const RELOAD_RECORD_PATH
  = 'doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md';

/**
 What one unit the manager holds looks like in `systemctl list-units`, copied from the container probe of 2026-11-30: the unit name,
 the load, active and sub states, the words `start`, and the description.
 */
const HELD_PATH_LINE = `${PATH_UNIT_NAME} loaded active waiting Start the rebuild of Pi's built plugin files when main of /repo moves`;

/**
 The same for the service, as a manager that has run it lists it.
 */
const HELD_SERVICE_LINE = `${SERVICE_UNIT_NAME} loaded active start start Rebuild the built files Pi loads, for the commit main of`
  + ' /repo stands at';

/**
 The record of a user manager reading a unit file only when it first loads that unit, which the check cites when the manager holds older
 words than the file.
 */
const READS_THE_FILE_RECORD_PATH
  = 'doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md';

/**
 What this workstation's login manager answered about this account, captured from `loginctl show-user <account> --property=Linger` on
 2026-12-08: the account lingers, so its manager is spawned at boot and kept around after logouts, and a login reads no unit file again.
 */
const LINGER_YES = 'Linger=yes';

/**
 What the same question answers about an account that does not linger: its manager ends with its last session, so the next login after
 every session has ended starts one that reads the files.
 */
const LINGER_NO = 'Linger=no';

/**
 The two units a check reads where every setting their files make is one the manager also answers, so that a case can compare the copy
 the manager holds with the file on disk, written as this package renders them.
 */
const SERVICE_WITH_SETTINGS_TEXT = `[Unit]
Description=Rebuild the built files Pi loads, for the commit main of /repo stands at

[Service]
WorkingDirectory=/repo
ExecStart=/usr/bin/node /repo/refresh.ts --repository /repo
TimeoutStartSec=360s
CPUQuota=400%
MemoryMax=3G
MemorySwapMax=3G
TasksMax=1024
OOMPolicy=continue
`;

/**
 The path unit beside it, with the description, the file it watches and the service it starts.
 */
const PATH_WITH_SETTINGS_TEXT = `[Unit]
Description=Start the rebuild of Pi's built plugin files when main of /repo moves

[Path]
PathChanged=/repo/.git/logs/refs/heads/main
Unit=pi-plugins-refresh.service

[Install]
WantedBy=paths.target
`;

/**
 What the manager answers about the path unit's copy when that copy is the file above, copied from the container's own answer of
 2026-12-08 with this fixture's words in it.
 */
const THE_FILES_WORDS_OF_THE_PATH = 'Description=Start the rebuild of Pi\'s built plugin files when main of /repo moves\n'
  + 'Paths=/repo/.git/logs/refs/heads/main (PathChanged)\n'
  + 'Unit=pi-plugins-refresh.service\n';

/**
 What the manager answers about the service's copy when that copy is the file above: the `ExecStart` struct is the container's own
 answer of 2026-12-08 with this fixture's words in it, and the sizes are the bytes the manager writes for the file's suffixes.
 */
const THE_FILES_WORDS_OF_THE_SERVICE = 'Description=Rebuild the built files Pi loads, for the commit main of /repo stands at\n'
  + 'ExecStart={ path=/usr/bin/node ; argv[]=/usr/bin/node /repo/refresh.ts --repository /repo ; ignore_errors=no ;'
  + ' start_time=[n/a] ; stop_time=[n/a] ; pid=0 ; code=(null) ; status=0/0 }\n'
  + 'MemoryMax=3221225472\n'
  + 'MemorySwapMax=3221225472\n'
  + 'OOMPolicy=continue\n'
  + 'TasksMax=1024\n';

/**
 The same answer about a copy the manager read before the file changed: the description is the file's, which is what the incident met,
 and the program, the swap cap, the task cap and the OOM policy are the ones the older copy holds.
 */
const THE_OLDER_WORDS_OF_THE_SERVICE = 'Description=Rebuild the built files Pi loads, for the commit main of /repo stands at\n'
  + 'ExecStart={ path=/usr/bin/node ; argv[]=/usr/bin/node /repo/refresh-now.ts --repository /repo ; ignore_errors=no ;'
  + ' start_time=[n/a] ; stop_time=[n/a] ; pid=0 ; code=(null) ; status=0/0 }\n'
  + 'MemoryMax=3221225472\n'
  + 'MemorySwapMax=2147483648\n'
  + 'OOMPolicy=stop\n'
  + 'TasksMax=512\n';

//endregion

//region What one case is given

/**
 One answer a case's scripted manager gives, which a question can be given a queue of.
 */
type Answer = {
  readonly status: number;
  readonly stdout: string;
  readonly stderr?: string;
};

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
   What the manager answers, by the word of the command line that decides which answer this question gets, one answer per asking and the
   last one for every asking after them.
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
  // The two questions about the words the manager holds come first, and each is keyed by a property only its own unit answers, so
  // that the broader `show` below does not answer them.
  '--property=Paths',
  '--property=ExecStart',
  'list-units',
  // The login manager's answer about the account, which is the question the sentences that say when a file counts are built from.
  'show-user',
  'reset-failed',
  'daemon-reload',
  'is-enabled',
  'is-active',
  'disable',
  'enable',
  'verify',
  'show',
  'start',
  'stop',
];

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
  answerOverrides: Record<string, Answer[]> = {},
): Promise<Fixture> {
  await mkdir(scratchRoot(), { recursive: true, },);
  const folder = await mkdtemp(join(scratchRoot(), FOLDER_PREFIX,),);
  return {
    unitDirectory: folder,
    commands: [],
    reported: [],
    answers: {
      // A standing install: the manager holds nothing of the units, every command it is given succeeds, and every question gets the
      // one word the part needs.
      'list-units': [{ status: 0, stdout: '', },],
      'is-enabled': [{ status: 0, stdout: 'enabled\n', },],
      'is-active': [{ status: 0, stdout: 'active\n', },],
      'show': [{ status: 0, stdout: 'success\n', },],
      // The manager holds the two files' own words for every setting the check compares with the files the cases write.
      '--property=Paths': [{ status: 0, stdout: 'Paths=/repo/.git/logs/refs/heads/main (PathChanged)\n', },],
      '--property=ExecStart': [
        {
          status: 0,
          stdout: 'ExecStart={ path=/usr/bin/node ; argv[]=/usr/bin/node /repo/refresh.ts ; ignore_errors=no ;'
            + ' start_time=[n/a] ; stop_time=[n/a] ; pid=0 ; code=(null) ; status=0/0 }\n',
        },
      ],
      'enable': [{ status: 0, stdout: '', },],
      'disable': [{ status: 0, stdout: '', },],
      'stop': [{ status: 0, stdout: '', },],
      'reset-failed': [{ status: 0, stdout: '', },],
      'verify': [{ status: 0, stdout: '', },],
      'daemon-reload': [{ status: 0, stdout: '', },],
      // This workstation's own answer to `loginctl show-user <account> --property=Linger`, which a case that says when a file counts
      // names again when it wants another answer.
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

 A command that asks the manager to reload is refused rather than answered: no step of these two units reloads this account's service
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

/**
 Writes both units a check reads, and the reflog it is told about.

 @param fixture - the case the files are written into

 @returns the reflog's path, which is there

 @example
 ```ts
 const reflog = await standingUnits(fixture,);
 ```
 */
async function standingUnits(fixture: Fixture,): Promise<string> {
  await Promise.all([...unitsFor(),].map(async function writeOne([unitName, text,]: readonly [string, string],) {
    await writeFile(join(fixture.unitDirectory, unitName,), text, 'utf8',);
  },),);
  /**
   The reflog the check is told about, written so it is there.
   */
  const reflog = join(fixture.unitDirectory, 'main',);
  await writeFile(reflog, '', 'utf8',);
  return reflog;
}

/**
 Writes the two unit files a case gives a check, both at once, so that a case which changes what the files set says so in its own words.

 @param fixture - the case the files are written into

 @param units - each unit's name and the text the case gives it

 @example
 ```ts
 await writtenUnits({ fixture, units, },);
 ```
 */
async function writtenUnits({
  fixture,
  units,
}: {
  readonly fixture: Fixture;
  readonly units: ReadonlyMap<string, string>;
},): Promise<void> {
  await Promise.all([...units,].map(async function writeOne([unitName, text,]: readonly [string, string],) {
    await writeFile(join(fixture.unitDirectory, unitName,), text, 'utf8',);
  },),);
}

//endregion

await describe({
  name: '',
  children: [
    describe({
      name: installTheUnits.name,
      children: [
        it({
          name: 'writes both units, asks what the manager holds, and starts the path unit without a reload',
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
            // The verification reads the two files that were just written.
            expect(fixture.commands[0],).toContain('systemd-analyze --user verify',);
            expect(fixture.commands[0],).toContain(join(fixture.unitDirectory, SERVICE_UNIT_NAME,),);
            // The question that names the units the manager holds comes before anything is started, and it names both units exactly,
            // because it is a question that does not load them.
            expect(fixture.commands,).toContain(
              `systemctl --user --no-ask-password list-units --all --no-pager --no-legend --plain ${SERVICE_UNIT_NAME} ${PATH_UNIT_NAME}`,
            );
            // A manager that holds nothing of the units is asked to stop nothing and to clear nothing.
            expect(fixture.commands.some(function stops(command,) {
              return command.includes('stop',);
            },),).toBe(false,);
            expect(fixture.commands.some(function clears(command,) {
              return command.includes('reset-failed',);
            },),).toBe(false,);
            // The enable is the last thing asked for, and it asks for no reload.
            expect(fixture.commands.at(-1,),).toBe(
              `systemctl --user --no-ask-password enable --no-reload --now ${PATH_UNIT_NAME}`,
            );
            expect(fixture.reported.at(-1,),).toContain('enabled and started',);
          },
        },),
        it({
          name: 'makes the manager let go of a copy it holds before it starts the path unit',
          fn: async () => {
            await using fixture = await makeFixture({
              // The first question finds both units held; the question after the stop finds the manager has let go.
              'list-units': [
                { status: 0, stdout: `${HELD_PATH_LINE}\n${HELD_SERVICE_LINE}\n`, },
                { status: 0, stdout: '', },
              ],
            },);
            const exitCode = await installTheUnits({
              unitDirectory: fixture.unitDirectory,
              units: unitsFor(),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(0,);
            expect(fixture.commands,).toContain(`systemctl --user --no-ask-password reset-failed ${SERVICE_UNIT_NAME}`,);
            expect(fixture.commands,).toContain(`systemctl --user --no-ask-password stop ${PATH_UNIT_NAME}`,);
            // The stop comes after the question and before the enable, which is what makes the enable read the files again.
            expect(fixture.commands.indexOf(`systemctl --user --no-ask-password stop ${PATH_UNIT_NAME}`,),)
              .toBeLessThan(fixture.commands.length - 1,);
            expect(fixture.commands.at(-1,),).toBe(
              `systemctl --user --no-ask-password enable --no-reload --now ${PATH_UNIT_NAME}`,
            );
            expect(fixture.reported.at(-1,),).toContain('enabled and started',);
          },
        },),
        it({
          name: 'starts the watch again on the words the manager holds when it will not let go, and says when the file is read',
          fn: async () => {
            await using fixture = await makeFixture({
              // Every question answers the same, which is the manager keeping the copies it read: another loaded unit references them.
              'list-units': [{ status: 0, stdout: `${HELD_PATH_LINE}\n${HELD_SERVICE_LINE}\n`, },],
            },);
            const exitCode = await installTheUnits({
              unitDirectory: fixture.unitDirectory,
              units: unitsFor(),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(1,);
            // The watch the install stopped is started again, and that start is the last thing asked for: the machine is never left
            // worse than the install found it.
            expect(fixture.commands,).toContain(`systemctl --user --no-ask-password stop ${PATH_UNIT_NAME}`,);
            expect(fixture.commands.at(-1,),).toBe(`systemctl --user --no-ask-password start ${PATH_UNIT_NAME}`,);
            // One sentence says which words run, which are not the file's, and when the file counts: this account lingers, so a boot
            // or a reload a person runs is what reads the file, and a login reads nothing.
            expect(fixture.reported.at(-1,),).toContain('the watch runs again, with the OLDER words the manager holds',);
            expect(fixture.reported.at(-1,),).toContain(HELD_SERVICE_LINE,);
            expect(fixture.reported.at(-1,),).toContain('which is the next boot, or after a reload a person runs with',);
            expect(fixture.reported.at(-1,),).not.toContain('login',);
            expect(fixture.reported.at(-1,),).not.toContain('would not say whether it does',);
            expect(fixture.reported.at(-1,),).toContain('systemctl --user daemon-reload',);
            expect(fixture.reported.at(-1,),).toContain(RELOAD_RECORD_PATH,);
            // Nothing was enabled on words the manager holds instead of the files'.
            expect(fixture.commands.some(function enables(command,) {
              return command.includes('enable',);
            },),).toBe(false,);
            expect(await namesIn(fixture.unitDirectory,),).toEqual([PATH_UNIT_NAME, SERVICE_UNIT_NAME,].toSorted(),);
          },
        },),
        it({
          name: 'says a login reads the file again when the account does not linger',
          fn: async () => {
            await using fixture = await makeFixture({
              'list-units': [{ status: 0, stdout: `${HELD_PATH_LINE}\n${HELD_SERVICE_LINE}\n`, },],
              'show-user': [{ status: 0, stdout: `${LINGER_NO}\n`, },],
            },);
            const exitCode = await installTheUnits({
              unitDirectory: fixture.unitDirectory,
              units: unitsFor(),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(1,);
            // The account's manager ends with its last session, so the login after that one reads the file, and the sentence says so
            // with the boot beside it.
            expect(fixture.reported.at(-1,),).toContain(
              'which is the next login after every session of this account has ended, or the next boot, or after a reload a person runs',
            );
            expect(fixture.reported.at(-1,),).not.toContain('would not say whether it does',);
          },
        },),
        it({
          name: 'says both cases when the machine will not say whether the account lingers',
          fn: async () => {
            await using fixture = await makeFixture({
              'list-units': [{ status: 0, stdout: `${HELD_PATH_LINE}\n${HELD_SERVICE_LINE}\n`, },],
              // The login manager refuses the question, which is the answer a sentence that says when a file counts must not guess over.
              'show-user': [
                { status: 1, stdout: '', stderr: 'Failed to connect to bus: No such file or directory\n', },
              ],
            },);
            const exitCode = await installTheUnits({
              unitDirectory: fixture.unitDirectory,
              units: unitsFor(),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(1,);
            // Neither case is dropped: the sentence names the boot, the login an account that does not linger still gets, and says
            // that the machine did not answer.
            expect(fixture.reported.at(-1,),).toContain(
              'which is the next boot, or the next login after every session of this account has ended if this account does not linger'
                + ' (this machine would not say whether it does), or after a reload a person runs',
            );
          },
        },),
        it({
          name: 'says the watch does not run when the manager refuses to start it again',
          fn: async () => {
            await using fixture = await makeFixture({
              'list-units': [{ status: 0, stdout: `${HELD_PATH_LINE}\n${HELD_SERVICE_LINE}\n`, },],
              'start': [{ status: 1, stdout: '', stderr: 'Failed to start pi-plugins-refresh.path: Unit is masked.\n', },],
            },);
            const exitCode = await installTheUnits({
              unitDirectory: fixture.unitDirectory,
              units: unitsFor(),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(1,);
            // The one line says what a start that failed leaves standing, which is the state a person has to mend by hand.
            expect(fixture.reported.at(-1,),).toContain(`the start of ${PATH_UNIT_NAME} with the words the manager holds failed`,);
            expect(fixture.reported.at(-1,),).toContain('the watch is stopped',);
            expect(fixture.reported.at(-1,),).toContain('no move of main starts a rebuild',);
            expect(fixture.reported.at(-1,),).toContain('Unit is masked',);
            // A machine whose watch could not be started again gets no sentence about running.
            expect(fixture.reported.some(function saysItRuns(line,) {
              return line.includes('the watch runs again',);
            },),).toBe(false,);
          },
        },),
        it({
          name: 'keeps the files and says what an install left when the manager refuses the units',
          fn: async () => {
            await using fixture = await makeFixture({ verify: [{ status: 1, stdout: '', },], },);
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
            // Nothing was asked of the manager before the verification, so the sentence says the watch is the one it found rather than
            // claiming an enablement an earlier install could have made.
            expect(fixture.reported[0],).toContain('no unit was started or stopped',);
            // An install that cannot be verified never asks the manager to enable it.
            expect(fixture.commands.some(function enables(command,) {
              return command.includes('enable',);
            },),).toBe(false,);
          },
        },),
        it({
          name: 'stops before the enable when the manager will not answer which units it holds',
          fn: async () => {
            await using fixture = await makeFixture({
              'list-units': [{ status: 1, stdout: '', stderr: 'Failed to connect to bus: No such file or directory\n', },],
            },);
            const exitCode = await installTheUnits({
              unitDirectory: fixture.unitDirectory,
              units: unitsFor(),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(1,);
            expect(fixture.reported.at(-1,),).toContain('the question which units the manager holds failed',);
            expect(fixture.reported.at(-1,),).toContain('Failed to connect to bus',);
            expect(fixture.commands.some(function enables(command,) {
              return command.includes('enable',);
            },),).toBe(false,);
          },
        },),
        it({
          name: 'says the watch is stopped, and the one command that starts it, when the enable is refused after the manager let go',
          fn: async () => {
            await using fixture = await makeFixture({
              // The manager held both units and let go of them at the question after the stop, and then refused the enable: the state a
              // person meets when the enablement symlink cannot be written on a machine whose watch this install already stopped.
              'list-units': [
                { status: 0, stdout: `${HELD_PATH_LINE}\n${HELD_SERVICE_LINE}\n`, },
                { status: 0, stdout: '', },
              ],
              'enable': [{ status: 1, stdout: '', stderr: 'Unit is masked\n', },],
            },);
            const exitCode = await installTheUnits({
              unitDirectory: fixture.unitDirectory,
              units: unitsFor(),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(1,);
            // The stop came first, so the line has to say the watch is stopped: it is what this install left, whatever the enable
            // answered.
            expect(fixture.commands,).toContain(`systemctl --user --no-ask-password stop ${PATH_UNIT_NAME}`,);
            expect(fixture.commands.some(function enables(command,) {
              return command.includes('enable',);
            },),).toBe(true,);
            expect(fixture.reported.at(-1,),).toContain(`the enable of ${PATH_UNIT_NAME} failed`,);
            expect(fixture.reported.at(-1,),).toContain(`${PATH_UNIT_NAME} is stopped`,);
            expect(fixture.reported.at(-1,),).toContain('no move of main starts a rebuild until you start it with',);
            expect(fixture.reported.at(-1,),).toContain(`systemctl --user start ${PATH_UNIT_NAME}`,);
            // A machine whose watch this install stopped and could not start again gets no sentence about running.
            expect(fixture.reported.some(function saysItRuns(line,) {
              return line.includes('the watch runs again',);
            },),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: removeTheUnits.name,
      children: [
        it({
          name: 'stops the watch with a disable that asks for no reload, removes both files, and says what stands',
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
            // The enablement is read before anything is undone, so a unit that was never installed is never disabled.
            expect(fixture.commands[0],).toBe(`systemctl --user --no-ask-password is-enabled ${PATH_UNIT_NAME}`,);
            expect(fixture.commands,).toContain(`systemctl --user --no-ask-password disable --no-reload --now ${PATH_UNIT_NAME}`,);
            expect(fixture.commands,).toContain(`systemctl --user --no-ask-password reset-failed ${SERVICE_UNIT_NAME}`,);
            // The last question is about what the manager still holds, which is what a person meets after a removal.
            expect(fixture.commands.at(-1,),).toContain('list-units',);
            expect(fixture.reported.at(-1,),).toContain('starts no rebuild there until --install is run again',);
          },
        },),
        it({
          name: 'removes nothing from a manager that never heard of the units, and says so',
          fn: async () => {
            await using fixture = await makeFixture({
              // A unit file that is not there answers `not-found`, which systemctl reports with status 4.
              'is-enabled': [{ status: 4, stdout: 'not-found\n', },],
            },);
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
            // Nothing is asked of a manager that holds no such unit: it would refuse with `does not exist`.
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
            expect(fixture.reported[0],).toContain('Access denied',);
          },
        },),
        it({
          name: 'names the copy the manager still holds after the removal',
          fn: async () => {
            await using fixture = await makeFixture({
              'list-units': [{ status: 0, stdout: `${HELD_SERVICE_LINE}\n`, },],
            },);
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
            expect(fixture.reported.at(-1,),).toContain(HELD_SERVICE_LINE,);
            expect(fixture.reported.at(-1,),).toContain('systemctl --user daemon-reload',);
            expect(fixture.reported.at(-1,),).toContain(RELOAD_RECORD_PATH,);
          },
        },),
        it({
          name: 'succeeds when the files are already gone',
          fn: async () => {
            await using fixture = await makeFixture({ 'is-enabled': [{ status: 4, stdout: 'not-found\n', },], },);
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
            expect(fixture.reported.at(-1,),).toContain('starts no rebuild there until --install is run again',);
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
            await using fixture = await makeFixture({ 'list-units': [{ status: 0, stdout: '', },], },);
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
            expect(fixture.reported[0],).toContain(INSTALL_COMMAND,);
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
            const reflog = await standingUnits(fixture,);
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
          name: 'says the watch runs with the OLDER words the manager holds, naming the setting that differs',
          fn: async () => {
            await using fixture = await makeFixture({
              '--property=Paths': [{ status: 0, stdout: THE_FILES_WORDS_OF_THE_PATH, },],
              // The manager read this unit before the file changed: its description is the file's and its program, swap cap, task cap
              // and OOM policy are the older copy's, which is the state a merge that changes those settings leaves.
              '--property=ExecStart': [{ status: 0, stdout: THE_OLDER_WORDS_OF_THE_SERVICE, },],
            },);
            const units = new Map([
              [SERVICE_UNIT_NAME, SERVICE_WITH_SETTINGS_TEXT,],
              [PATH_UNIT_NAME, PATH_WITH_SETTINGS_TEXT,],
            ],);
            // Each unit file is written beside the other, because neither write reads what the other wrote.
            await Promise.all([...units,].map(async function writeTheUnit([unitName, unitText,]: readonly [
              string,
              string
            ],) {
              await writeFile(join(fixture.unitDirectory, unitName,), unitText, 'utf8',);
            },),);
            const reflog = join(fixture.unitDirectory, 'main',);
            await writeFile(reflog, '', 'utf8',);
            const exitCode = await checkTheUnits({
              unitDirectory: fixture.unitDirectory,
              units,
              reflog,
              program: await writtenProgram(fixture),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(1,);
            expect(fixture.reported,).toHaveLength(1,);
            expect(fixture.reported[0],).toContain(`${PATH_UNIT_NAME} runs with OLDER words`,);
            // The setting that differs is named with both sides, and the description, which the file kept, is not one of them.
            expect(fixture.reported[0],).toContain('MemorySwapMax is 2147483648 as the manager holds it',);
            expect(fixture.reported[0],).toContain('sets 3G',);
            expect(fixture.reported[0],).toContain('OOMPolicy is stop as the manager holds it',);
            expect(fixture.reported[0],).toContain('TasksMax is 512 as the manager holds it',);
            expect(fixture.reported[0],).not.toContain('Description is',);
            // It says when the file counts, and which step does not make the manager read it: this account lingers, so a boot or a
            // reload a person runs is what reads the file, and a login reads nothing.
            expect(fixture.reported[0],).toContain('which is the next boot, or after a reload you run with',);
            expect(fixture.reported[0],).not.toContain('login',);
            expect(fixture.reported[0],).toContain('systemctl --user daemon-reload',);
            expect(fixture.reported[0],).toContain(READS_THE_FILE_RECORD_PATH,);
            expect(fixture.reported[0],).toContain(INSTALL_COMMAND,);
          },
        },),
        it({
          name: 'says a login reads the file again when the account does not linger',
          fn: async () => {
            await using fixture = await makeFixture({
              '--property=Paths': [{ status: 0, stdout: THE_FILES_WORDS_OF_THE_PATH, },],
              '--property=ExecStart': [{ status: 0, stdout: THE_OLDER_WORDS_OF_THE_SERVICE, },],
              'show-user': [{ status: 0, stdout: `${LINGER_NO}\n`, },],
            },);
            const units = new Map([
              [SERVICE_UNIT_NAME, SERVICE_WITH_SETTINGS_TEXT,],
              [PATH_UNIT_NAME, PATH_WITH_SETTINGS_TEXT,],
            ],);
            await writtenUnits({
              fixture,
              units,
            },);
            const reflog = join(fixture.unitDirectory, 'main',);
            await writeFile(reflog, '', 'utf8',);
            const exitCode = await checkTheUnits({
              unitDirectory: fixture.unitDirectory,
              units,
              reflog,
              program: await writtenProgram(fixture),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(1,);
            expect(fixture.reported,).toHaveLength(1,);
            expect(fixture.reported[0],).toContain(
              'which is the next login after every session of this account has ended, or the next boot, or after a reload you run with',
            );
            expect(fixture.reported[0],).not.toContain('would not say whether it does',);
          },
        },),
        it({
          name: 'says both cases when the machine will not say whether the account lingers',
          fn: async () => {
            await using fixture = await makeFixture({
              '--property=Paths': [{ status: 0, stdout: THE_FILES_WORDS_OF_THE_PATH, },],
              '--property=ExecStart': [{ status: 0, stdout: THE_OLDER_WORDS_OF_THE_SERVICE, },],
              // An answer that holds no property at all is what a login manager gives when it is not there to ask.
              'show-user': [{ status: 0, stdout: '', },],
            },);
            const units = new Map([
              [SERVICE_UNIT_NAME, SERVICE_WITH_SETTINGS_TEXT,],
              [PATH_UNIT_NAME, PATH_WITH_SETTINGS_TEXT,],
            ],);
            await writtenUnits({
              fixture,
              units,
            },);
            const reflog = join(fixture.unitDirectory, 'main',);
            await writeFile(reflog, '', 'utf8',);
            const exitCode = await checkTheUnits({
              unitDirectory: fixture.unitDirectory,
              units,
              reflog,
              program: await writtenProgram(fixture),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(1,);
            expect(fixture.reported,).toHaveLength(1,);
            expect(fixture.reported[0],).toContain(
              'which is the next boot, or the next login after every session of this account has ended if this account does not linger'
                + ' (this machine would not say whether it does), or after a reload you run with',
            );
          },
        },),
        it({
          name: 'never calls the words of a watch that does not run older words, whatever the manager holds',
          fn: async () => {
            await using fixture = await makeFixture({
              // The watch is stopped, and the manager's copy of the service holds settings the file no longer sets: the state where a
              // sentence about running words would be false.
              'is-active': [{ status: 3, stdout: 'inactive\n', },],
              '--property=Paths': [{ status: 0, stdout: THE_FILES_WORDS_OF_THE_PATH, },],
              '--property=ExecStart': [{ status: 0, stdout: THE_OLDER_WORDS_OF_THE_SERVICE, },],
            },);
            const units = new Map([
              [SERVICE_UNIT_NAME, SERVICE_WITH_SETTINGS_TEXT,],
              [PATH_UNIT_NAME, PATH_WITH_SETTINGS_TEXT,],
            ],);
            await writtenUnits({
              fixture,
              units,
            },);
            const reflog = join(fixture.unitDirectory, 'main',);
            await writeFile(reflog, '', 'utf8',);
            const exitCode = await checkTheUnits({
              unitDirectory: fixture.unitDirectory,
              units,
              reflog,
              program: await writtenProgram(fixture),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(1,);
            // One line, and it is the stopped watch's: a watch that does not run runs no words at all.
            expect(fixture.reported,).toHaveLength(1,);
            expect(fixture.reported[0],).toContain(`${PATH_UNIT_NAME} is not active`,);
            expect(fixture.reported[0],).not.toContain('OLDER words',);
          },
        },),
        it({
          name: 'says the words the manager holds are the file\'s, naming every setting it compared',
          fn: async () => {
            await using fixture = await makeFixture({
              '--property=Paths': [{ status: 0, stdout: THE_FILES_WORDS_OF_THE_PATH, },],
              '--property=ExecStart': [{ status: 0, stdout: THE_FILES_WORDS_OF_THE_SERVICE, },],
            },);
            const units = new Map([
              [SERVICE_UNIT_NAME, SERVICE_WITH_SETTINGS_TEXT,],
              [PATH_UNIT_NAME, PATH_WITH_SETTINGS_TEXT,],
            ],);
            // Each unit file is written beside the other, because neither write reads what the other wrote.
            await Promise.all([...units,].map(async function writeTheUnit([unitName, unitText,]: readonly [
              string,
              string
            ],) {
              await writeFile(join(fixture.unitDirectory, unitName,), unitText, 'utf8',);
            },),);
            const reflog = join(fixture.unitDirectory, 'main',);
            await writeFile(reflog, '', 'utf8',);
            const exitCode = await checkTheUnits({
              unitDirectory: fixture.unitDirectory,
              units,
              reflog,
              program: await writtenProgram(fixture),
              run: runnerFor({ fixture, }),
              report: function report(line,) {
                fixture.reported.push(line,);
              },
            },);
            expect(exitCode,).toBe(0,);
            expect(fixture.reported,).toHaveLength(1,);
            expect(fixture.reported[0],).toContain('the words the manager holds are the file\'s',);
            // The settings compared are named, so a reader knows what the sentence covers and what it does not.
            for (const setting of [ 'Description', 'ExecStart', 'MemoryMax', 'MemorySwapMax', 'OOMPolicy', 'PathChanged',
              'TasksMax', 'Unit', ]) {
              expect(fixture.reported[0],).toContain(setting,);
            }
            // The sizes are compared as bytes, so `3G` in the file and the manager's count are one value.
            expect(fixture.reported.some(function callsItOlder(line,) {
              return line.includes('OLDER words',);
            },),).toBe(false,);
          },
        },),
        it({
          name: 'names the journal of a run that did not succeed',
          fn: async () => {
            await using fixture = await makeFixture({ show: [{ status: 0, stdout: 'exit-code\n', },], },);
            const reflog = await standingUnits(fixture,);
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
          name: 'names the install as the step that mends a path unit that is not enabled',
          fn: async () => {
            await using fixture = await makeFixture({ 'is-enabled': [{ status: 1, stdout: 'disabled\n', },], },);
            const reflog = await standingUnits(fixture,);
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
            expect(fixture.reported[0],).toContain(INSTALL_COMMAND,);
            // The step it names reaches a working unit without asking the manager to reload, and the check itself asks for none.
            expect(fixture.reported[0],).not.toContain('daemon-reload',);
          },
        },),
        it({
          name: 'names the install as the step that mends a path unit that is not active',
          fn: async () => {
            await using fixture = await makeFixture({ 'is-active': [{ status: 3, stdout: 'inactive\n', },], },);
            const reflog = await standingUnits(fixture,);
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
            expect(fixture.reported[0],).toContain('is not active',);
            expect(fixture.reported[0],).toContain(INSTALL_COMMAND,);
            expect(fixture.reported[0],).not.toContain('daemon-reload',);
          },
        },),
        it({
          name: 'names no step that asks the manager to reload, whatever it finds',
          fn: async () => {
            await using fixture = await makeFixture({
              'is-enabled': [{ status: 1, stdout: 'disabled\n', },],
              'is-active': [{ status: 3, stdout: 'inactive\n', },],
              'show': [{ status: 0, stdout: 'exit-code\n', },],
            },);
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
            expect(fixture.reported.length,).toBeGreaterThan(2,);
            expect(fixture.reported.some(function asksForAReload(line,) {
              return line.includes('daemon-reload',);
            },),).toBe(false,);
            // Every manager question the check asks comes through the runner, which refuses a reload.
            expect(fixture.commands.some(function asksForAReload(command,) {
              return command.includes('daemon-reload',);
            },),).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
