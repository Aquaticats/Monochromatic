/**
 The session daemon leaving between two steps of a run of the built `mvm`: its
 socket and its unit are gone while the run still takes them to stand.

 Every case runs against the stand-ins of `fixture.leaving-daemon.ts`; no test
 talks to, stops or starts the real daemon.

 @module
 */

import { existsSync, } from 'node:fs';
import {
  mkdir,
  readdir,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createSandbox,
  fakeVirshEnv,
  installFakeSystemdRun,
  runCli,
  systemdRunCalls,
} from './fixture.cli-harness.ts';
import {
  type LeavingManner,
  type LeavingStep,
  leavingDaemon,
} from './fixture.leaving-daemon.ts';
import {
  virshOperations,
  writeQemuImg,
  writeTemplate,
} from './fixture.local-create.ts';
import { it, } from './fixture.test-limits.ts';

//region Fixtures

/**
 Checks of the listener one launch makes before it is refused, as the refusal
 and `session-daemon-placement.ts` state it.
 */
const CHECKS = 3;

/**
 More departures than any run makes checks, so the daemon never stays.
 */
const EVERY_TIME = CHECKS * CHECKS;

/**
 The host's `python3`, which answers the peer question for the listener in this process.
 */
const PYTHON3: string = (process.env.PATH ?? '')
  .split(delimiter,)
  .map(function inFolder(folder,) {
    return join(
      folder,
      'python3',
    );
  },)
  .find(function present(candidate,) {
    return existsSync(candidate,);
  },) ?? 'python3';

/**
 Runs `create` while the daemon leaves as the case says.

 @param env - variables of the case

 @param leaves - how many times the daemon leaves

 @param manner - whether its socket file goes with it

 @param step - where in the run it leaves

 @returns what the run answered and what it asked of the stand-ins
 */
async function createWhileLeaving({
  env = {},
  leaves,
  manner,
  step,
}: {
  readonly env?: Readonly<Record<string, string>>;
  readonly leaves?: number;
  readonly manner?: LeavingManner;
  readonly step?: LeavingStep;
},) {
  await using sandbox = await createSandbox({ sessionDaemon: 'absent', },);
  await writeTemplate(sandbox,);
  await writeQemuImg(sandbox,);
  await using daemon = await leavingDaemon({
    ...((leaves === undefined) ? {} : { leaves, }),
    ...((manner === undefined) ? {} : { manner, }),
    python3: PYTHON3,
    sandbox,
    ...((step === undefined) ? {} : { step, }),
  },);
  /**
   What the create answered.
   */
  const result = await runCli({
    args: [
      'create',
      'leaving',
    ],
    env: {
      ...daemon.env,
      ...env,
    },
    sandbox,
  },);
  return {
    machines: await readdir(sandbox.vms,),
    operations: await virshOperations(sandbox,),
    result,
    starts: (await systemdRunCalls(sandbox,)).length,
  };
}

//endregion Fixtures

await describe({
  name: 'mvm and a session daemon that leaves during a run',
  children: [
    //region A launch starts it again

    ...([
      {
        name: 'its socket is gone before mvm pins it',
        step: 'after-the-question',
      },
      {
        manner: 'killed',
        name: 'it was killed and left its socket file before mvm pins it',
        step: 'after-the-question',
      },
      {
        name: 'it leaves between the pin and the listing of its listener',
        step: 'before-ss',
      },
      {
        name: 'it and its unit leave between the listing of its listener and the question to the unit',
        step: 'after-ss',
      },
      {
        env: { MVM_FIXTURE_NO_OWNER: '1', MVM_FIXTURE_UNIT_PID: String(process.pid,), },
        name: 'it leaves before the kernel is asked for the peer process',
        step: 'before-peer',
      },
      {
        name: 'it leaves after mvm proved its listener, before the define connects',
        step: 'at-define',
      },
    ] as const).map(function startsAgain(row,) {
      return it({
        name: `creates the machine when ${row.name}`,
        fn: async () => {
          const run = await createWhileLeaving(row,);
          expect(run.result.stderr,).not.toContain('Cannot safely start',);
          expect(run.result.exitCode,).toBe(0,);
          expect(run.operations,).toContain('start',);
          expect(run.starts,).toBe(1,);
        },
      },);
    },),

    //endregion A launch starts it again

    //region What is still refused

    it({
      name: 'gives up after its named number of checks when the daemon never stays',
      fn: async () => {
        const run = await createWhileLeaving({
          leaves: EVERY_TIME,
          step: 'before-ss',
        },);
        expect(run.result.exitCode,).toBe(1,);
        expect(run.result.stderr,).toContain(`gone in each of ${String(CHECKS,)} checks`,);
        expect(run.result.stderr,).toContain('started mvm-libvirt-session.service again',);
        expect(run.result.stderr,).toContain('journalctl --user-unit=mvm-libvirt-session.service',);
        expect(run.starts,).toBe(CHECKS - 1,);
        expect(run.operations,).not.toContain('define',);
        expect(run.machines,).toStrictEqual([],);
      },
    },),

    it({
      name: 'refuses the listener that came back in another unit',
      fn: async () => {
        const run = await createWhileLeaving({
          env: { MVM_FIXTURE_PLACEMENT: 'another-scope', },
          step: 'after-the-question',
        },);
        expect(run.result.exitCode,).toBe(1,);
        expect(run.result.stderr,).toContain('/other.service',);
        expect(run.starts,).toBe(1,);
        expect(run.operations,).not.toContain('define',);
      },
    },),

    it({
      name: 'refuses a listener that stays and is in another unit at once, starting nothing',
      fn: async () => {
        const run = await createWhileLeaving({
          env: { MVM_FIXTURE_PLACEMENT: 'another-scope', },
        },);
        expect(run.result.exitCode,).toBe(1,);
        expect(run.result.stderr,).toContain('/other.service',);
        // Refused at the first check: a retried one would end in the message that gives up.
        expect(run.result.stderr,).not.toContain('did not stay to be checked',);
        expect(run.starts,).toBe(0,);
        expect(run.operations,).not.toContain('define',);
      },
    },),

    ...([
      {
        message: 'is not a Unix socket',
        name: 'a plain file',
        put: async (path: string,) => {
          await writeFile(
            path,
            '',
          );
        },
      },
      {
        message: 'Could not verify',
        name: 'a folder, which cannot be pinned',
        put: async (path: string,) => {
          await mkdir(path,);
        },
      },
    ] as const).map(function refusesWhatIsThere(row,) {
      return it({
        name: `refuses ${row.name} at the socket path at once, starting nothing`,
        fn: async () => {
          await using sandbox = await createSandbox({},);
          await writeTemplate(sandbox,);
          await installFakeSystemdRun({ sandbox, },);
          /**
           Socket libvirt normally opens, replaced by what the row puts there.
           */
          const path = join(
            sandbox.home,
            'libvirt',
            'virtqemud-sock',
          );
          await rm(path,);
          await row.put(path,);
          const result = await runCli({
            args: [
              'create',
              'not-a-socket',
            ],
            env: fakeVirshEnv(sandbox,),
            sandbox,
          },);
          await rm(
            path,
            { recursive: true, },
          );
          expect(result.exitCode,).toBe(1,);
          expect(result.stderr,).toContain(row.message,);
          expect(result.stderr,).not.toContain('did not stay to be checked',);
          expect(await systemdRunCalls(sandbox,),).toHaveLength(0,);
          expect(await virshOperations(sandbox,),).not.toContain('define',);
        },
      },);
    },),

    //endregion What is still refused

    //region Commands that launch nothing

    ...([
      ['list',],
      [
        'exec',
        'dev',
        'true',
      ],
      [
        'destroy',
        'dev',
      ],
    ] as const).map(function goesOn(args,) {
      return it({
        name: `runs ${args[0]} when the daemon leaves between mvm's question and its call`,
        fn: async () => {
          await using sandbox = await createSandbox({
            domains: [{ name: 'mvm-dev', state: 'running', },],
            sessionDaemon: 'absent',
          },);
          await using daemon = await leavingDaemon({
            python3: PYTHON3,
            sandbox,
            step: 'after-the-question',
          },);
          const result = await runCli({
            args,
            env: daemon.env,
            sandbox,
          },);
          expect(result.exitCode,).toBe(0,);
          expect((await systemdRunCalls(sandbox,)).length,).toBe(1,);
        },
      },);
    },),

    //endregion Commands that launch nothing
  ],
},);
