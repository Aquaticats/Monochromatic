/**
 What `pants --no-pantsd run //:chromapm.timer.install` writes, asks and says without ever reloading the user manager, and what it leaves
 standing when a step fails or the manager keeps an older copy of the units.

 No control runs a real service manager: `main` takes the runner and the report sink, and a disposable git repository stands in for the main
 checkout the units name. The runner refuses a reload, so a step that asks for one fails here.

 @module
 */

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
import { execFile, } from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  mkdtempDisposable,
  readFile,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import { availableParallelism, } from 'node:os';
import { join, } from 'node:path';
import { promisify, } from 'node:util';

import {
  CPU_QUOTA_PERCENT_PER_THREAD,
  CPU_QUOTA_SPARE_THREADS,
  cpuQuota,
  type InstallCommandRunner,
  type InstallReport,
  installFailureReport,
  main,
  MINIMUM_CPU_QUOTA_THREADS,
  SERVICE_UNIT_NAME,
  TIMER_ENABLE_COMMAND,
  TIMER_UNIT_NAME,
  UNIT_SOURCE_DIRECTORY,
} from '../dist/final/node/testing.mjs';

//region Constants

/**
 One line the manager lists for the daily update timer when it is active, in the `systemctl list-units` shape.
 */
const HELD_TIMER_LINE = `${TIMER_UNIT_NAME} loaded active waiting Daily update of the toolchain locks and the dependency locks`;

/**
 One line the manager lists for the service during a pass, in the `systemctl list-units` shape.
 */
const HELD_SERVICE_LINE = `${SERVICE_UNIT_NAME} loaded active start Update the toolchain locks and the dependency locks`;

/**
 The record of what a reload of this workstation's user manager did, which every sentence that offers a person the reload cites.
 */
const RELOAD_RECORD_PATH
  = 'doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md';

//endregion

//region The runner and the sink a control scripts

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 The generic `promisify(execFile)` form trips `strict-void-return`;
 see `doc/troubleshooting/oxlint-promisify-void-return.md`.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program and waits for it, for the one real program a control needs.
 */
const execFileAsync = promisifyExecFile(execFile,);

/**
 An install fixture that removes itself at the end of an `await using` scope.
 */
type InstallFixture = {
  /** Absolute path of the disposable main checkout. */
  readonly repository: string;
  /** Absolute path of the folder the units are written to. */
  readonly unitDirectory: string;
  /** Removes the fixture. */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Creates a disposable main checkout that holds the unit sources, plus an empty unit folder.

 @returns the fixture

 @throws Error when the unit sources cannot be copied or the repository cannot be made
 */
async function makeInstallFixture(): Promise<InstallFixture> {
  /**
   The fixture's own folder under the harness scratch root.
   */
  const root = await mkdtemp(join(scratchRoot(), 'timer-install-',),);
  /**
   The disposable main checkout: the installer refuses a linked worktree, so it must be a repository of its own.
   */
  const repository = join(root, 'repository',);
  /**
   The folder the rendered units go to.
   */
  const unitDirectory = join(root, 'units',);
  await mkdir(
    join(
      repository,
      UNIT_SOURCE_DIRECTORY,
    ),
    { recursive: true, },
  );
  await mkdir(unitDirectory, { recursive: true, },);
  // The unit sources this package ships are copied beside the disposable checkout, read from beside the test.
  await Promise.all([SERVICE_UNIT_NAME, TIMER_UNIT_NAME,].map(async function copyUnit(unitName,) {
    /**
     The unit source the installer will render.
     */
    const source = await readFile(
      join(
        import.meta.dirname,
        '..',
        'systemd',
        unitName,
      ),
      'utf8',
    );
    await writeFile(
      join(
        repository,
        UNIT_SOURCE_DIRECTORY,
        unitName,
      ),
      source,
    );
  },),);
  await execFileAsync(
    standingGitProgram,
    [
      'init',
      '--quiet',
      repository,
    ],
    { env: fixtureGitEnvironment(), },
  );
  return {
    repository,
    unitDirectory,
    [Symbol.asyncDispose]: async function removeFixture() {
      await rm(
        root,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

/**
 One answer a case's scripted manager gives, which a question can be given a queue of.
 */
type Answer = {
  readonly status: number;
  readonly stdout?: string;
  readonly stderr?: string;
};

/**
 What a case records and answers.
 */
type Script = {
  /** Collects each invocation as `program arg1 arg2`. */
  readonly ran: string[];
  /** Answers by question word, one answer per asking and the last one for every asking after them. */
  readonly answers: Record<string, Answer[]>;
};

/**
 The words that decide which answer a command line gets, the longest first so a broader word does not answer a narrower question.
 */
const QUESTION_WORDS: readonly string[] = [
  'list-units',
  'show-user',
  'reset-failed',
  'verify',
  'start',
  'stop',
  'enable',
];

/**
 A scripted runner that records each command, refuses a reload, and answers from the case's script.

 @param script - the record and the answers of the case

 @returns the runner

 @throws Error when a step asks the manager to reload
 */
function scriptedRunner({ script, }: { readonly script: Script },): InstallCommandRunner {
  return async function runCommand({ command, words, },) {
    /**
     The invocation as the record spells it.
     */
    const invocation = `${command} ${words.join(' ',)}`;
    script.ran.push(invocation,);
    if (words.includes('daemon-reload',)) {
      throw new Error(`a step asked the user manager to reload: ${invocation} (${RELOAD_RECORD_PATH})`,);
    }
    /**
     The word of the command line that decides which answer this question gets.
     */
    const question = QUESTION_WORDS.find(function isAQuestion(word,) {
      return words.includes(word,);
    },) ?? '';
    /**
     The answers this question has left, the last one repeating for every asking after it.
     */
    const queue = script.answers[question] ?? [{ status: 0, stdout: '', },];
    const answered = (queue.length > 1 ? queue.shift() : queue[0]) ?? { status: 0, stdout: '', };
    return {
      status: answered.status,
      stdout: answered.stdout ?? '',
      stderr: answered.stderr ?? '',
    };
  };
}

/**
 A report sink that collects each report.

 @param lines - the collector the reports are pushed into

 @returns the sink
 */
function collectingReport(lines: string[],): InstallReport {
  return function collect(text: string,): void {
    lines.push(text,);
  };
}

//endregion

await describe({
  name: '',
  children: [
    //region The report a failed install writes

    describe({
      name: installFailureReport.name,
      children: [
        it({
          name: 'names the unit folder, the failed step, the timer as it was found, and the command that enables it',
          fn: async () => {
            await using homeDirectory = await mkdtempDisposable(join(scratchRoot(), 'daily-update-timer-report-home-',),);
            const unitDirectory = join(homeDirectory.path, '.config/systemd/user',);
            /**
             The report for a verification that failed.
             */
            const report = installFailureReport({
              unitDirectory,
              step: 'the unit verification',
              failure: 'systemd-analyze: exited 1',
            },);
            expect(report,)
              .toContain(unitDirectory,);
            expect(report,)
              .toContain('the unit verification',);
            expect(report,)
              .toContain('no unit was started or stopped, so the timer is as it was found',);
            expect(report,)
              .toContain(TIMER_ENABLE_COMMAND,);
            expect(report,)
              .toContain('systemd-analyze: exited 1',);
          },
        },),
      ],
    },),

    //endregion

    //region The CPU quota follows the machine

    describe({
      name: cpuQuota.name,
      children: [
        it({
          name: 'renders one hundred percent for each thread above the spare count',
          fn: async () => {
            /**
             Threads above the spare count the quota must grant.
             */
            const grantedThreads = 3;
            /**
             Threads the machine offers.
             */
            const threads = CPU_QUOTA_SPARE_THREADS + grantedThreads;
            expect(cpuQuota({ threads, },),)
              .toBe(`${String(grantedThreads * CPU_QUOTA_PERCENT_PER_THREAD,)}%`,);
          },
        },),
        it({
          name: 'never drops below the minimum threads a CPU quota can grant',
          fn: async () => {
            expect(cpuQuota({ threads: CPU_QUOTA_SPARE_THREADS, },),)
              .toBe(`${String(MINIMUM_CPU_QUOTA_THREADS * CPU_QUOTA_PERCENT_PER_THREAD,)}%`,);
          },
        },),
        it({
          name: 'uses the machine thread count by default',
          fn: async () => {
            /**
             Threads the quota grants on this machine.
             */
            const grantedThreads = Math.max(
              MINIMUM_CPU_QUOTA_THREADS,
              availableParallelism() - CPU_QUOTA_SPARE_THREADS,
            );
            expect(cpuQuota(),)
              .toBe(`${String(grantedThreads * CPU_QUOTA_PERCENT_PER_THREAD,)}%`,);
          },
        },),
      ],
    },),

    //endregion

    //region What main leaves behind

    describe({
      name: main.name,
      children: [
        it({
          name: 'writes the units, leaves the timer as it was found, and returns one when the verification fails',
          fn: async () => {
            await using fixture = await makeInstallFixture();
            const script: Script = {
              ran: [],
              answers: {
                verify: [{ status: 1, stderr: 'systemd-analyze: bad unit', },],
              },
            };
            /**
             The reports the install wrote.
             */
            const reports: string[] = [];
            /**
             The process exit code the install answered with.
             */
            const code = await main({
              argv: [
                '--unit-directory',
                fixture.unitDirectory,
                '--repository',
                fixture.repository,
              ],
              run: scriptedRunner({ script, },),
              report: collectingReport(reports,),
            },);
            expect(code,)
              .toBe(1,);
            // The units are on disk even though the install failed, which is why the report has to say so.
            expect(await stat(join(fixture.unitDirectory, TIMER_UNIT_NAME,)).then(function present() {
              return true;
            },),)
              .toBe(true,);
            expect(await stat(join(fixture.unitDirectory, SERVICE_UNIT_NAME,)).then(function present() {
              return true;
            },),)
              .toBe(true,);
            expect(reports.join('\n',),)
              .toContain(fixture.unitDirectory,);
            expect(reports.join('\n',),)
              .toContain('the unit verification failed',);
            expect(reports.join('\n',),)
              .toContain('no unit was started or stopped, so the timer is as it was found',);
            expect(reports.join('\n',),)
              .toContain(TIMER_ENABLE_COMMAND,);
            expect(reports.join('\n',),)
              .toContain('systemd-analyze: bad unit',);
            // Nothing else ran, so no manager command could have turned the timer off or on.
            expect(script.ran,)
              .toHaveLength(1,);
            expect(script.ran[0],)
              .toContain('systemd-analyze --user verify',);
          },
        },),
        it({
          name: 'writes the units and enables the timer with no reload when the manager holds neither',
          fn: async () => {
            await using fixture = await makeInstallFixture();
            const script: Script = {
              ran: [],
              answers: {},
            };
            /**
             The reports the install wrote.
             */
            const reports: string[] = [];
            /**
             Threads the install is told the machine has, above the spare count so the quota grants a known number.
             */
            const grantedThreads = 5;
            /**
             The machine's thread count the install is given.
             */
            const machineThreads = CPU_QUOTA_SPARE_THREADS + grantedThreads;
            /**
             The process exit code the install answered with.
             */
            const code = await main({
              argv: [
                '--unit-directory',
                fixture.unitDirectory,
                '--repository',
                fixture.repository,
              ],
              run: scriptedRunner({ script, },),
              report: collectingReport(reports,),
              threads: machineThreads,
            },);
            expect(code,)
              .toBe(0,);
            expect(script.ran,)
              .toEqual([
                `systemd-analyze --user verify ${join(fixture.unitDirectory, SERVICE_UNIT_NAME,)} ${
                  join(fixture.unitDirectory, TIMER_UNIT_NAME,)
                }`,
                `systemctl --user --no-ask-password list-units --all --no-pager --no-legend --plain ${SERVICE_UNIT_NAME} ${
                  TIMER_UNIT_NAME
                }`,
                `systemctl --user --no-ask-password enable --no-reload --now ${TIMER_UNIT_NAME}`,
              ],);
            expect(script.ran.some(function reloads(command,) {
              return command.includes('daemon-reload',);
            },),).toBe(false,);
            expect(reports.at(-1,),)
              .toContain('enabled and started');
            expect(reports.at(-1,),)
              .toContain('the manager holds the files this install wrote',);
            /**
             Service unit the install wrote.
             */
            const service = await readFile(join(fixture.unitDirectory, SERVICE_UNIT_NAME,), 'utf8',);
            expect(service,).not.toContain('@MISE@',);
            expect(service,).not.toContain('@',);
            expect(service,).toContain('\nExecStart=',);
            expect(service,).toContain('/package/monorepo-task/core-exec/src/daily-update.ts\n',);
            expect(service,).toContain(
              `\nCPUQuota=${String(grantedThreads * CPU_QUOTA_PERCENT_PER_THREAD,)}%\n`,
            );
          },
        },),
        it({
          name: 'makes the manager let go of a held copy by clearing the service and stopping only the timer, then enables',
          fn: async () => {
            await using fixture = await makeInstallFixture();
            const script: Script = {
              ran: [],
              answers: {
                'list-units': [
                  { status: 0, stdout: `${HELD_TIMER_LINE}\n${HELD_SERVICE_LINE}\n`, },
                  { status: 0, stdout: '', },
                ],
              },
            };
            /**
             The reports the install wrote.
             */
            const reports: string[] = [];
            /**
             The process exit code the install answered with.
             */
            const code = await main({
              argv: [
                '--unit-directory',
                fixture.unitDirectory,
                '--repository',
                fixture.repository,
              ],
              run: scriptedRunner({ script, },),
              report: collectingReport(reports,),
            },);
            expect(code,)
              .toBe(0,);
            expect(script.ran,)
              .toContain(`systemctl --user --no-ask-password reset-failed ${SERVICE_UNIT_NAME}`,);
            expect(script.ran,)
              .toContain(`systemctl --user --no-ask-password stop ${TIMER_UNIT_NAME}`,);
            // A pass that is running is never stopped or cut: only the timer is stopped.
            expect(script.ran.some(function stopsTheService(command,) {
              return command.includes(`stop ${SERVICE_UNIT_NAME}`,);
            },),).toBe(false,);
            expect(script.ran.at(-1,),)
              .toBe(`systemctl --user --no-ask-password enable --no-reload --now ${TIMER_UNIT_NAME}`,);
            expect(reports.at(-1,),)
              .toContain('enabled and started');
          },
        },),
        it({
          name: 'starts the active timer again on the words the manager holds when it will not let go, says so, and returns one',
          fn: async () => {
            await using fixture = await makeInstallFixture();
            const script: Script = {
              ran: [],
              answers: {
                'list-units': [
                  { status: 0, stdout: `${HELD_TIMER_LINE}\n${HELD_SERVICE_LINE}\n`, },
                ],
                'show-user': [{ status: 0, stdout: 'Linger=yes\n', },],
              },
            };
            /**
             The reports the install wrote.
             */
            const reports: string[] = [];
            /**
             The process exit code the install answered with.
             */
            const code = await main({
              argv: [
                '--unit-directory',
                fixture.unitDirectory,
                '--repository',
                fixture.repository,
              ],
              run: scriptedRunner({ script, },),
              report: collectingReport(reports,),
            },);
            expect(code,)
              .toBe(1,);
            expect(script.ran,)
              .toContain(`systemctl --user --no-ask-password reset-failed ${SERVICE_UNIT_NAME}`,);
            expect(script.ran,)
              .toContain(`systemctl --user --no-ask-password stop ${TIMER_UNIT_NAME}`,);
            expect(script.ran.some(function stopsTheService(command,) {
              return command.includes(`stop ${SERVICE_UNIT_NAME}`,);
            },),).toBe(false,);
            expect(script.ran.at(-1,),)
              .toBe(`systemctl --user --no-ask-password start ${TIMER_UNIT_NAME}`,);
            expect(script.ran.some(function enables(command,) {
              return command.includes(' enable ',);
            },),).toBe(false,);
            const sentence = reports.at(-1,) ?? '';
            expect(sentence,)
              .toContain('the timer runs again, with the OLDER words the manager holds as it read them',);
            expect(sentence,)
              .toContain(HELD_TIMER_LINE,);
            expect(sentence,)
              .toContain('the old timer goes on working and a pass still runs each day under those words until then',);
            expect(sentence,)
              .toContain('which is the next boot, or after a reload a person runs with',);
            expect(sentence,)
              .not.toContain('login',);
            expect(sentence,)
              .toContain('systemctl --user daemon-reload',);
            expect(sentence,)
              .toContain(RELOAD_RECORD_PATH,);
          },
        },),
        it({
          name: 'says the new units count from the next login when the account does not linger and the old timer kept running',
          fn: async () => {
            await using fixture = await makeInstallFixture();
            const script: Script = {
              ran: [],
              answers: {
                'list-units': [
                  { status: 0, stdout: `${HELD_TIMER_LINE}\n`, },
                ],
                'show-user': [{ status: 0, stdout: 'Linger=no\n', },],
              },
            };
            /**
             The reports the install wrote.
             */
            const reports: string[] = [];
            /**
             The process exit code the install answered with.
             */
            const code = await main({
              argv: [
                '--unit-directory',
                fixture.unitDirectory,
                '--repository',
                fixture.repository,
              ],
              run: scriptedRunner({ script, },),
              report: collectingReport(reports,),
            },);
            expect(code,)
              .toBe(1,);
            const sentence = reports.at(-1,) ?? '';
            expect(sentence,)
              .toContain('the files this install wrote are read when the manager next reads its unit files',);
            expect(sentence,)
              .toContain('the next login after every session of this account has ended, or the next boot',);
          },
        },),
        it({
          name: 'does not enable a timer that was not running when the manager will not let go, says so, and returns one',
          fn: async () => {
            await using fixture = await makeInstallFixture();
            const script: Script = {
              ran: [],
              answers: {
                'list-units': [
                  { status: 0, stdout: `${HELD_SERVICE_LINE}\n`, },
                ],
                'show-user': [{ status: 0, stdout: 'Linger=no\n', },],
              },
            };
            /**
             The reports the install wrote.
             */
            const reports: string[] = [];
            /**
             The process exit code the install answered with.
             */
            const code = await main({
              argv: [
                '--unit-directory',
                fixture.unitDirectory,
                '--repository',
                fixture.repository,
              ],
              run: scriptedRunner({ script, },),
              report: collectingReport(reports,),
            },);
            expect(code,)
              .toBe(1,);
            expect(script.ran,)
              .toContain(`systemctl --user --no-ask-password stop ${TIMER_UNIT_NAME}`,);
            expect(script.ran.some(function startsAnything(command,) {
              return command.includes(' start ',);
            },),).toBe(false,);
            expect(script.ran.some(function enables(command,) {
              return command.includes(' enable ',);
            },),).toBe(false,);
            expect(reports.at(-1,),)
              .toContain('the timer was not running before, so this command did not enable it',);
            expect(reports.at(-1,),)
              .toContain('no pass runs by timer until you run this command again',);
          },
        },),
        it({
          name: 'starts the timer again after the enable fails, when it was running before',
          fn: async () => {
            await using fixture = await makeInstallFixture();
            const script: Script = {
              ran: [],
              answers: {
                'list-units': [
                  { status: 0, stdout: `${HELD_TIMER_LINE}\n`, },
                  { status: 0, stdout: '', },
                ],
                enable: [{ status: 1, stderr: 'Unit is masked', },],
              },
            };
            /**
             The reports the install wrote.
             */
            const reports: string[] = [];
            /**
             The process exit code the install answered with.
             */
            const code = await main({
              argv: [
                '--unit-directory',
                fixture.unitDirectory,
                '--repository',
                fixture.repository,
              ],
              run: scriptedRunner({ script, },),
              report: collectingReport(reports,),
            },);
            expect(code,)
              .toBe(1,);
            expect(script.ran,)
              .toContain(`systemctl --user --no-ask-password enable --no-reload --now ${TIMER_UNIT_NAME}`,);
            expect(script.ran.at(-1,),)
              .toBe(`systemctl --user --no-ask-password start ${TIMER_UNIT_NAME}`,);
            expect(reports.at(-1,),)
              .toContain(`the enable of ${TIMER_UNIT_NAME} failed`);
            expect(reports.at(-1,),)
              .toContain('was started again and keeps running');
            expect(reports.at(-1,),)
              .toContain('Unit is masked',);
          },
        },),
        it({
          name: 'starts the timer again when the manager stops answering the question whether it let go',
          fn: async () => {
            await using fixture = await makeInstallFixture();
            const script: Script = {
              ran: [],
              answers: {
                'list-units': [
                  { status: 0, stdout: `${HELD_TIMER_LINE}\n`, },
                  { status: 1, stderr: 'Failed to connect to bus', },
                ],
              },
            };
            /**
             The reports the install wrote.
             */
            const reports: string[] = [];
            /**
             The process exit code the install answered with.
             */
            const code = await main({
              argv: [
                '--unit-directory',
                fixture.unitDirectory,
                '--repository',
                fixture.repository,
              ],
              run: scriptedRunner({ script, },),
              report: collectingReport(reports,),
            },);
            expect(code,)
              .toBe(1,);
            expect(script.ran.at(-1,),)
              .toBe(`systemctl --user --no-ask-password start ${TIMER_UNIT_NAME}`,);
            expect(reports.join('\n',),)
              .toContain('the question which units the manager holds failed while waiting for it to let go',);
            expect(reports.join('\n',),)
              .toContain(`and ${TIMER_UNIT_NAME} was started again`,);
          },
        },),
        it({
          name: 'says the timer is off on purpose with --no-enable, and names the command that changes that',
          fn: async () => {
            await using fixture = await makeInstallFixture();
            const script: Script = {
              ran: [],
              answers: {},
            };
            /**
             The reports the install wrote.
             */
            const reports: string[] = [];
            /**
             The process exit code the install answered with.
             */
            const code = await main({
              argv: [
                '--no-enable',
                '--unit-directory',
                fixture.unitDirectory,
                '--repository',
                fixture.repository,
              ],
              run: scriptedRunner({ script, },),
              report: collectingReport(reports,),
            },);
            expect(code,)
              .toBe(0,);
            expect(reports.join('\n',),)
              .toContain('the timer is not enabled (--no-enable)',);
            expect(reports.join('\n',),)
              .toContain(TIMER_ENABLE_COMMAND,);
            expect(script.ran,)
              .toEqual([
                `systemd-analyze --user verify ${join(fixture.unitDirectory, SERVICE_UNIT_NAME,)} ${
                  join(fixture.unitDirectory, TIMER_UNIT_NAME,)
                }`,
              ],);
            expect(script.ran.some(function enables(command,) {
              return command.includes(' enable ',);
            },),).toBe(false,);
          },
        },),
      ],
    },),

    //endregion
  ],
},);
