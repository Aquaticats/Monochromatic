/**
 Controls for `mvm run-commit --write-machine-name`: the file's folder is checked
 and an older file removed before a machine is rented, the file holds only the
 machine's name for `exec` as soon as the machine is reachable, it follows a
 replacement machine, and it is removed when the machine is destroyed or kept
 when the machine stays.

 The built program runs against the Google Cloud and Beam stand-ins, and the
 replacement and kept-machine cases run the shared core against a stand-in port.

 @module
 */

import {
  spawn as startProcess,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  chmod,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { existsSync, } from 'node:fs';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createProviderRecordStore,
  GCLOUD_GONE_RUN_SWEEP_STAMP_FILE,
  GCLOUD_PROJECT_ENV,
  GCLOUD_ZONES_ENV,
  RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
  runCommitWithPorts,
  SPOT_MACHINE_LOG_DIR_ENV,
  type CreatedMachine,
  type RunCommitPort,
} from '../dist/final/node/index.mjs';
import {
  checkedSandboxEnvironment,
  createSandbox,
  MVM_UNDER_TEST,
  runCli,
  type Sandbox,
} from './fixture.cli-harness.ts';
import { copyGitRepository, } from './fixture.git-repository.ts';
import {
  beamCalls,
  beamEnv,
  prepareBeamWorld,
  readBeamWorld,
} from './backend/beam/fixture.beam-world.ts';
import {
  gcloudEnv,
  gcloudHostKeyEnv,
  prepareGcloudWorld,
  readGcloudWorld,
} from './backend/gcloud/fixture.gcloud-world.ts';
import { it, } from './fixture.test-limits.ts';
import { releaseStandIns, } from './fixture.stand-in-hold.ts';
import { endAtTheLastResort, } from './fixture.wait-with-an-end.ts';

/**
 Directory of the host's plain `git`.
 */
const GIT_DIRECTORY = '/usr/bin';

/**
 Guest command marker the held command phase contains.
 */
const HELD_MARKER = 'mvm-machine-name-file-held-marker';

/**
 Guest command the concurrent `exec` runs.
 */
const EXEC_MARKER = 'mvm-machine-name-file-exec-marker';

/**
 The one zone the Google Cloud stand-in offers.
 */
const ZONE = 'northamerica-northeast1-a';

/**
 Milliseconds between two looks at a stand-in's state.
 */
const LOOK_MS = 20;

/**
 Milliseconds before a case gives up waiting for an event that never comes.
 */
const WAIT_LIMIT_MS = 60_000;

/**
 The two names a replacement run uses, first then second.
 */
const FIRST_MACHINE = 'first-e01234567';
const SECOND_MACHINE = 'second-e89abcdef';

/**
 Waits until one condition holds.

 @param what - name of the event, said when the limit passes

 @param condition - whether the event has happened
 */
async function waitUntil({
  what,
  condition,
}: {
  readonly what: string;
  readonly condition: () => boolean | Promise<boolean>;
},): Promise<void> {
  /**
   When this wait gives up.
   */
  const deadline = Date.now() + WAIT_LIMIT_MS;
  while (Date.now() < deadline) {
    // oxlint-disable-next-line no-await-in-loop -- one look at a time
    if (await condition())
      return;
    // oxlint-disable-next-line no-await-in-loop -- one pause between looks
    await delay(LOOK_MS,);
  }
  throw new Error(`timed out waiting for ${what}`,);
}

/**
 Releases a held stand-in when its scope ends, and answers the child's ending.

 @param state - stand-in state folder

 @param ended - promise of the child's ending
 */
function holdRelease({
  state,
  ended,
}: {
  readonly state: string;
  readonly ended: Promise<unknown>;
},) {
  const released = { flag: false, };
  async function release(): Promise<void> {
    if (released.flag)
      return;
    released.flag = true;
    await releaseStandIns(state,);
  }
  return {
    release,
    async [Symbol.asyncDispose](): Promise<void> {
      await release();
      await ended;
    },
  };
}

/**
 Environment a run-commit or exec child needs to reach a stand-in and the host's
 Git.

 @param sandbox - disposable sandbox

 @param base - stand-in environment
 */
function childEnvironment({
  sandbox,
  base,
}: {
  readonly sandbox: Sandbox;
  readonly base: Record<string, string>;
},): Record<string, string> {
  return {
    ...base,
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    PATH: `${sandbox.bin}:${GIT_DIRECTORY}`,
  };
}

/**
 Google Cloud stand-in environment for one case.

 @param sandbox - disposable sandbox

 @param state - Google Cloud stand-in state folder
 */
async function googleEnvironment({
  sandbox,
  state,
}: {
  readonly sandbox: Sandbox;
  readonly state: string;
},): Promise<Record<string, string>> {
  /**
   Folder holding the provider records and the sweep stamp.
   */
  const records = join(
    sandbox.home,
    'provider-records',
  );
  await mkdir(records, { recursive: true, },);
  await writeFile(
    join(records, GCLOUD_GONE_RUN_SWEEP_STAMP_FILE,),
    '',
  );
  return childEnvironment({
    base: {
      ...gcloudEnv({ state, },),
      ...await gcloudHostKeyEnv({ sandbox, },),
      [GCLOUD_PROJECT_ENV]: 'stand-in-project',
      [GCLOUD_ZONES_ENV]: ZONE,
      MVM_PROVIDER_RECORDS_DIR: records,
    },
    sandbox,
  },);
}

/**
 Starts one built `mvm` child and collects its streams.

 @param args - words after the backend words

 @param backendWords - backend selection words

 @param env - child environment

 @param work - working folder

 @param sandbox - disposable sandbox
 */
function startCli({
  args,
  backendWords,
  env,
  work,
  sandbox,
}: {
  readonly args: readonly string[];
  readonly backendWords: readonly string[];
  readonly env: Readonly<Record<string, string>>;
  readonly work: string;
  readonly sandbox: Sandbox;
},) {
  const child = startProcess(
    MVM_UNDER_TEST.program,
    [
      ...MVM_UNDER_TEST.words,
      ...backendWords,
      ...args,
    ],
    {
      cwd: work,
      env: checkedSandboxEnvironment({
        env: { ...env, },
        home: sandbox.home,
      },),
      stdio: ['ignore', 'pipe', 'pipe',],
    },
  );
  /**
   Ends the child should it never close.
   */
  const bound = endAtTheLastResort({ child, },);
  const stdout: Buffer[] = [];
  const stderr: Buffer[] = [];
  child.stdout?.on('data', (chunk: Buffer,) => {
    stdout.push(chunk,);
  },);
  child.stderr?.on('data', (chunk: Buffer,) => {
    stderr.push(chunk,);
  },);
  const closed = once(child, 'close',);
  const ended = (async function waitForClose() {
    const result: readonly unknown[] = await closed;
    bound.throwIfEnded();
    return {
      code: ((typeof result[0]) === 'number') ? result[0] : 1,
      stderr: Buffer.concat(stderr,).toString('utf8',),
      stdout: Buffer.concat(stdout,).toString('utf8',),
    };
  })();
  return { child, ended, };
}

/**
 One Google Cloud machine type and zone the standard stand-in world offers.
 */
function googleWorld() {
  return {
    machineTypes: [{
      guestCpus: 4,
      memoryMb: 8_192,
      name: 'n4-highcpu-4',
      zone: ZONE,
    },],
    zones: [{
      name: ZONE,
      region: 'northamerica-northeast1',
    },],
  } as const;
}

/**
 A machine name without mvm's prefix.

 @param fullName - provider's full machine name

 @returns the name `mvm exec` takes
 */
function execNameOf(fullName: string,): string {
  return fullName.startsWith('mvm-',) ? fullName.slice('mvm-'.length,) : fullName;
}

/**
 A made-up outcome of one stand-in command stream.
 */
type MadeUpOutcome =
  | {
    readonly code: number;
    readonly kind: 'exited';
  }
    | {
      readonly code: number;
      readonly detail: string;
      readonly goneReason: { readonly kind: 'spot-taken-back' };
      readonly kind: 'connection-lost';
    };

/**
 A stand-in port for the replacement and kept-machine cases.

 @param outcomes - command-phase answers in order

 @param keepMachine - whether destroy fails and leaves the machine standing
 */
function standInPort({
  outcomes,
  keepMachine = false,
}: {
  readonly outcomes: readonly MadeUpOutcome[];
  readonly keepMachine?: boolean;
},): RunCommitPort {
  /**
   Outcomes not yet answered.
   */
  const queue = [...outcomes,];
  return {
    claimsGuestPhaseStart: false,
    createMachine: async function createMachine(request,): Promise<CreatedMachine> {
      return {
        provider: 'beam',
        providerName: `mvm-${request.name}`,
        rental: 'spot',
        sizeLine: 'beam size',
      };
    },
    createTemplate: async function createTemplate(): Promise<void> {},
    destroyMachine: async function destroyMachine(): Promise<void> {
      if (keepMachine)
        throw new Error('the stand-in kept the machine',);
    },
    fullNameOf: (name) => `mvm-${name}`,
    isRecoverableCreateFailure: () => false,
    kind: 'beam',
    listTemplates: async () => [],
    mayStillStandSentence: (name) => `may still stand: ${name}`,
    pullFile: async function pullFile() {
      return Buffer.from('',);
    },
    recordsOwnMachine: true,
    removeTemplate: async function removeTemplate(): Promise<void> {},
    streamCommand: async () => 0,
    streamCommandOutcome: async function streamCommandOutcome({ phase, },) {
      if (phase === 'setup') {
        return {
          code: 0,
          kind: 'exited' as const,
        };
      }
      /**
       Next scripted outcome, or a clean exit once the list is spent.
       */
      const next = queue.shift()
        ?? {
          code: 0,
          kind: 'exited' as const,
        };
      return next;
    },
    templateBeforeCommand: true,
    validateName: () => {},
  };
}

/**
 Sets the spot log folder for one case and restores the previous one on scope exit.

 @param sandbox - disposable sandbox

 @returns the restore guard
 */
function spotLogIn(sandbox: Sandbox,) {
  const previous = process.env[SPOT_MACHINE_LOG_DIR_ENV];
  const logDir = join(sandbox.home, 'spot-log',);
  return (async function prepareLog(): Promise<Disposable> {
    await mkdir(logDir, { recursive: true, },);
    process.env[SPOT_MACHINE_LOG_DIR_ENV] = logDir;
    return {
      [Symbol.dispose](): void {
        if (previous === undefined)
          Reflect.deleteProperty(process.env, SPOT_MACHINE_LOG_DIR_ENV,);
        else
          process.env[SPOT_MACHINE_LOG_DIR_ENV] = previous;
      },
    };
  })();
}

await describe({
  name: 'run-commit --write-machine-name',
  concurrency: 1,
  children: [
    it({
      name: 'on Google Cloud writes only the exec name while the command is held, lets exec reach it and removes the file with the machine',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await copyGitRepository({ root: join(sandbox.home, 'git-fixture',), },);
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            ...googleWorld(),
            sshCommandHeldContains: HELD_MARKER,
          },
        },);
        const env = await googleEnvironment({ sandbox, state, },);
        const file = join(fixture.work, 'machine-name.txt',);
        const { child, ended, } = startCli({
          args: [
            'run-commit',
            '--write-machine-name',
            'machine-name.txt',
            '--',
            `echo ${HELD_MARKER}`,
          ],
          backendWords: ['--backend', 'gcloud',],
          env,
          sandbox,
          work: fixture.work,
        },);
        await using holds = holdRelease({ ended, state, },);
        await waitUntil({
          condition: () => (existsSync(file,)) || (child.exitCode !== null),
          what: 'the machine-name file to appear',
        },);
        const world = await readGcloudWorld({ state, },);
        expect(world.instances,).toHaveLength(1,);
        const fullName = world.instances?.[0]?.name ?? '';
        const execName = execNameOf(fullName,);
        expect(await readFile(file, 'utf8',),).toBe(execName,);
        const reached = await runCli({
          args: ['exec', execName, '--', `echo ${EXEC_MARKER}`,],
          backendWords: ['--backend', 'gcloud',],
          env,
          sandbox,
          cwd: fixture.work,
        },);
        expect(reached.exitCode === 0 ? '' : reached.stderr,).toBe('',);
        expect(reached.exitCode,).toBe(0,);
        await holds.release();
        const ending = await ended;
        expect(ending.code,).toBe(0,);
        expect(existsSync(file,),).toBe(false,);
        const after = await readGcloudWorld({ state, },);
        expect(after.instances ?? [],).toEqual([],);
      },
    },),
    it({
      name: 'on Beam writes only the exec name while the command is held, lets exec reach it and removes the file with the machine',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await copyGitRepository({ root: join(sandbox.home, 'git-fixture',), },);
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {
            execBytes: {
              contains: HELD_MARKER,
              exit_code: 0,
              holdAfterFirstStdoutLine: true,
              stderrBase64: '',
              stdoutBase64: Buffer.from('held\n',)
                .toString('base64',),
            },
          },
        },);
        const env = childEnvironment({
          base: { ...beamEnv({ state, },), },
          sandbox,
        },);
        const file = join(fixture.work, 'machine-name.txt',);
        const { child, ended, } = startCli({
          args: [
            'run-commit',
            '--write-machine-name',
            file,
            '--',
            `echo ${HELD_MARKER}`,
          ],
          backendWords: ['--backend', 'beam',],
          env,
          sandbox,
          work: fixture.work,
        },);
        await using holds = holdRelease({ ended, state, },);
        await waitUntil({
          condition: () => (existsSync(file,)) || (child.exitCode !== null),
          what: 'the machine-name file to appear',
        },);
        const calls = await beamCalls({ state, },);
        const fullName = calls
          .find(function isNew(call,) {
            return call.includes('vm',) && call.includes('new',);
          },)
          ?.at(-1,)
          ?? '';
        expect(fullName.startsWith('mvm-',),).toBe(true,);
        const execName = execNameOf(fullName,);
        expect(await readFile(file, 'utf8',),).toBe(execName,);
        const reached = await runCli({
          args: ['exec', execName, '--', `echo ${EXEC_MARKER}`,],
          backendWords: ['--backend', 'beam',],
          env,
          sandbox,
          cwd: fixture.work,
        },);
        expect(reached.exitCode === 0 ? '' : reached.stderr,).toBe('',);
        expect(reached.exitCode,).toBe(0,);
        await holds.release();
        const ending = await ended;
        expect(ending.code,).toBe(0,);
        expect(existsSync(file,),).toBe(false,);
        const world = await readBeamWorld({ state, },);
        expect(Object.keys(world.machines,),).toEqual([],);
      },
    },),
    it({
      name: 'refuses a folder that does not exist or may not be written before renting, and removes an older file before a refused run',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await copyGitRepository({ root: join(sandbox.home, 'git-fixture',), },);
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: {},
        },);
        const env = childEnvironment({
          base: { ...beamEnv({ state, },), },
          sandbox,
        },);
        const missing = join(fixture.work, 'no-such-folder', 'machine-name.txt',);
        const refusedMissing = await runCli({
          args: ['run-commit', '--write-machine-name', missing, '--', 'true',],
          backendWords: ['--backend', 'beam',],
          env,
          sandbox,
          cwd: fixture.work,
        },);
        expect(refusedMissing.exitCode,).toBe(1,);
        expect(refusedMissing.stderr,).toContain('--write-machine-name needs a folder that exists',);
        const closed = join(fixture.work, 'closed-folder',);
        await mkdir(closed,);
        await chmod(closed, 0o500,);
        await using _openClosed = {
          async [Symbol.asyncDispose](): Promise<void> {
            await chmod(closed, 0o700,);
          },
        };
        const refusedClosed = await runCli({
          args: ['run-commit', '--write-machine-name', 'closed-folder/machine-name.txt', '--', 'true',],
          backendWords: ['--backend', 'beam',],
          env,
          sandbox,
          cwd: fixture.work,
        },);
        expect(refusedClosed.exitCode,).toBe(1,);
        expect(refusedClosed.stderr,).toContain('--write-machine-name needs a folder it may write',);
        const stale = join(fixture.work, 'stale-machine-name.txt',);
        await writeFile(stale, 'mvm-old-name\n',);
        const refusedStale = await runCli({
          args: ['run-commit', '--write-machine-name', stale, '--prefix', '!!', '--', 'true',],
          backendWords: ['--backend', 'beam',],
          env,
          sandbox,
          cwd: fixture.work,
        },);
        expect(refusedStale.exitCode,).toBe(1,);
        expect(existsSync(stale,),).toBe(false,);
        const calls = (await beamCalls({ state, },)).map(function lineOf(call,) {
          return call.join(' ',);
        },);
        expect(calls.some(function makesMachine(call,) {
          return call.includes('vm new',);
        },),).toBe(false,);
      },
    },),
    it({
      name: 'replaces the file with the replacement machine name after a machine is taken away and removes it at the end',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await copyGitRepository({ root: join(sandbox.home, 'git-fixture',), },);
        const file = join(fixture.work, 'machine-name.txt',);
        const seenByCommand: string[] = [];
        /**
         Outcomes of each machine's command phase, in order.
         */
        const outcomes: MadeUpOutcome[] = [{
          code: RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
          detail: 'the spot machine was taken away',
          goneReason: { kind: 'spot-taken-back', },
          kind: 'connection-lost',
        }, {
          code: 0,
          kind: 'exited',
        }];
        /**
         Port whose command reads the host file when each machine runs.
         */
        const port: RunCommitPort = {
          ...standInPort({ outcomes, },),
          async streamCommandOutcome({ phase, },) {
            if (phase === 'setup') {
              return {
                code: 0,
                kind: 'exited' as const,
              };
            }
            seenByCommand.push(await readFile(file, 'utf8',),);
            return outcomes.shift()
              ?? {
                code: 0,
                kind: 'exited' as const,
              };
          },
        };
        using _spotLog = await spotLogIn(sandbox,);
        const names = [FIRST_MACHINE, SECOND_MACHINE,];
        const outcome = await runCommitWithPorts({
          args: {
            againWhenTakenAway: true,
            quietReport: true,
            words: ['true',],
            writeMachineName: file,
          },
          attemptsFor: () => [{
            create: {},
            machineName: names.shift() ?? SECOND_MACHINE,
            port,
            provider: 'beam',
          },],
          records: createProviderRecordStore({ dir: join(sandbox.home, 'records',), },),
          root: fixture.work,
          validateName: () => {},
        },);
        expect(outcome.exitCode,).toBe(0,);
        expect(seenByCommand,).toEqual([FIRST_MACHINE, SECOND_MACHINE,],);
        expect(existsSync(file,),).toBe(false,);
      },
    },),
    it({
      name: 'leaves the file naming the machine when the machine is kept',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const fixture = await copyGitRepository({ root: join(sandbox.home, 'git-fixture',), },);
        const file = join(fixture.work, 'machine-name.txt',);
        const port = standInPort({
          keepMachine: true,
          outcomes: [],
        },);
        using _spotLog = await spotLogIn(sandbox,);
        /**
         Outcome of the run whose destroy fails.
         */
        const outcome = await runCommitWithPorts({
          args: {
            quietReport: true,
            words: ['true',],
            writeMachineName: file,
          },
          attemptsFor: () => [{
            create: {},
            machineName: FIRST_MACHINE,
            port,
            provider: 'beam',
          },],
          records: createProviderRecordStore({ dir: join(sandbox.home, 'records',), },),
          root: fixture.work,
          validateName: () => {},
        },);
        expect(outcome.exitCode,).toBe(0,);
        expect(outcome.machineGone,).toBe(false,);
        expect(await readFile(file, 'utf8',),).toBe(FIRST_MACHINE,);
      },
    },),
  ],
},);
