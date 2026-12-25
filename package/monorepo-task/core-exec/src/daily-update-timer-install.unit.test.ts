/**
 What `pants --no-pantsd run //:chromapm.timer.install` leaves behind when one of its systemd commands fails:
 the units are written and
 the timer is not enabled, and the install has to say so and name the one command that finishes the job.

 The defect these controls hold: the units are rendered and written before the verification, the reload and the enable, so
 a failure at any of those three leaves the files in place and the timer off. On 2026-11-17 exactly that happened on this
 machine, and the failure was a bare rejection from the spawn that said neither where the units were written nor that the
 timer was never enabled (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`).

 No control runs a real service manager: `main` takes the runner and the report sink, and a disposable git repository
 stands in for the main checkout the units name.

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
 A scripted runner that records each command and fails the one whose program and first argument it is told to.

 @param input - the commands to fail, and the record of what ran

 @returns the runner
 */
function scriptedRunner({ failing, ran, }: {
  /** `program arg` pairs that fail, as the script spells them. */
  readonly failing: readonly string[];
  /** Collects each invocation as `program arg1 arg2`. */
  readonly ran: string[];
},): InstallCommandRunner {
  return async function runCommand({ program, args, },): Promise<void> {
    /**
     The invocation as the record spells it.
     */
    const invocation = `${program} ${args.join(' ',)}`;
    ran.push(invocation,);
    if (failing.some(function isFailing(candidate,) {
      return invocation.startsWith(candidate,);
    },))
      throw new Error(`Command failed: ${invocation}`,);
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
          name: 'names the unit folder, the failed step, the timer that is off, and the command that finishes',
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
              .toContain('the timer is not enabled',);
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
          name: 'writes the units, says the timer is off, and fails when the verification fails',
          fn: async () => {
            await using fixture = await makeInstallFixture();
            /**
             The commands the install ran.
             */
            const ran: string[] = [];
            /**
             The reports the install wrote.
             */
            const reports: string[] = [];
            /**
             The failure the install ended with, which must be the verification's own.
             */
            let failure: unknown;
            try {
              await main({
                argv: [
                  '--unit-directory',
                  fixture.unitDirectory,
                  '--repository',
                  fixture.repository,
                ],
                run: scriptedRunner({
                  failing: ['systemd-analyze --user verify',],
                  ran,
                },),
                report: collectingReport(reports,),
              },);
            }
            catch (error) {
              failure = error;
            }
            expect(failure,)
              .toBeInstanceOf(Error,);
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
              .toContain('the timer is not enabled',);
            expect(reports.join('\n',),)
              .toContain(TIMER_ENABLE_COMMAND,);
            // The reload and the enable never ran, so nothing could have turned the timer on.
            expect(ran,)
              .toHaveLength(1,);
            expect(ran[0],)
              .toContain('systemd-analyze --user verify',);
          },
        },),
        it({
          name: 'enables the timer after the verification and the reload, and says nothing',
          fn: async () => {
            await using fixture = await makeInstallFixture();
            /**
             The commands the install ran.
             */
            const ran: string[] = [];
            /**
             The reports the install wrote, which must be none.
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
              run: scriptedRunner({
                failing: [],
                ran,
              },),
              report: collectingReport(reports,),
              threads: machineThreads,
            },);
            expect(code,)
              .toBe(0,);
            expect(reports,)
              .toEqual([],);
            expect(ran,)
              .toEqual([
                `systemd-analyze --user verify ${join(fixture.unitDirectory, SERVICE_UNIT_NAME,)} ${
                  join(fixture.unitDirectory, TIMER_UNIT_NAME,)
                }`,
                'systemctl --user daemon-reload',
                `systemctl --user enable --now ${TIMER_UNIT_NAME}`,
              ],);
            /**
             Service unit the install wrote.
             */
            const service = await readFile(join(fixture.unitDirectory, SERVICE_UNIT_NAME,), 'utf8',);
            expect(service,).not.toContain('@MISE@',);
            expect(service,).not.toContain('@',);
            expect(service,).toContain('/package/environment/launcher/bundle/node/bin.mjs exec -- node',);
            expect(service,).toContain('/package/monorepo-task/core-exec/src/daily-update.ts',);
            expect(service,).toContain(
              `\nCPUQuota=${String(grantedThreads * CPU_QUOTA_PERCENT_PER_THREAD,)}%\n`,
            );
          },
        },),
        it({
          name: 'says the timer is off on purpose with --no-enable, and names the command that changes that',
          fn: async () => {
            await using fixture = await makeInstallFixture();
            /**
             The commands the install ran.
             */
            const ran: string[] = [];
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
              run: scriptedRunner({
                failing: [],
                ran,
              },),
              report: collectingReport(reports,),
            },);
            expect(code,)
              .toBe(0,);
            expect(reports.join('\n',),)
              .toContain('the timer is not enabled (--no-enable)',);
            expect(reports.join('\n',),)
              .toContain(TIMER_ENABLE_COMMAND,);
            expect(ran,)
              .not.toContain(`systemctl --user enable --now ${TIMER_UNIT_NAME}`,);
          },
        },),
      ],
    },),

    //endregion
  ],
},);
