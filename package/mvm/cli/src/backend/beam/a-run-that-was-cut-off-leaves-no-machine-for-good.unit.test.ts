/**
 Controls for the machine a run made for itself: a run writes down that it owns
 the machine before making it, a run killed during its destroy leaves the record
 standing, and the next command for that provider ends the machine, says so in
 one line and removes the record. A record whose process still runs, a record of
 a machine a person created and a machine with no record are left alone, and a
 process number another program now holds does not count as the old owner.

 Every case runs the built `mvm` against the Beam stand-in in a disposable home.
 No provider is reached and no machine exists anywhere.

 @module
 */

import {
  execFileSync,
  spawn as startProcess,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  access,
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import {
  computerMark,
  createProviderRecordStore,
  PROVIDER_RECORD_VERSION,
} from '../../../dist/final/node/index.mjs';
import {
  checkedSandboxEnvironment,
  CLI_PATH,
  createSandbox,
  runCli,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import {
  beamCalls,
  beamEnv,
  prepareBeamWorld,
  readBeamWorld,
  standInMachine,
} from './fixture.beam-world.ts';
import {
  it,
  LAST_RESORT_MS,
} from '../../fixture.test-limits.ts';
import { releaseStandIns, } from '../../fixture.stand-in-hold.ts';

//region Constants

/**
 Directory holding the host's plain `git`.
 */
const GIT_DIRECTORY = '/usr/bin';

/**
 Delay between two checks of a stand-in's state.
 */
const POLL_MS = 20;

/**
 The machine name the cut-off run creates under.
 */
const CUT_OFF_PREFIX = 'cf';

/**
 The machine a person creates, which no run owns.
 */
const CREATED_MACHINE = 'made-by-person';

/**
 The machine a live record names.
 */
const LIVE_MACHINE = 'live-owner';

/**
 The machine a reused process number names.
 */
const REUSED_PROCESS_MACHINE = 'reused-process';

/**
 The machine no record names.
 */
const UNRECORDED_MACHINE = 'no-record';

//endregion Constants

//region Helpers

/**
 One fixture checkout whose one commit is pushed to a bare remote.

 @param sandbox - sandbox holding the checkout

 @returns the checkout folder

 @example
 ```ts
 const work = await gitFixture(sandbox);
 ```
 */
async function gitFixture(sandbox: Sandbox,): Promise<string> {
  /**
   Folder holding the checkout and its remote.
   */
  const root = join(
    sandbox.home,
    'fixture',
  );
  /**
   Bare remote path.
   */
  const bare = join(
    root,
    'bare.git',
  );
  /**
   Checkout path.
   */
  const work = join(
    root,
    'work',
  );
  /**
   HTTPS-shaped remote rewritten locally.
   */
  const remote = 'https://example.invalid/owner/repo.git';
  /**
   Environment isolating Git from the host.
   */
  const env = {
    ...fixtureGitEnvironment(),
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    HOME: sandbox.home,
  };
  await mkdir(
    root,
    { recursive: true, },
  );
  /**
   Runs one Git command in the fixture.

   @param args - words after `git`
   */
  function git(args: readonly string[],): void {
    execFileSync(
      standingGitProgram,
      args,
      { env, },
    );
  }
  git([
    'init',
    '--bare',
    '--quiet',
    bare,
  ],);
  git([
    'init',
    '--quiet',
    '--initial-branch=main',
    work,
  ],);
  git([
    '-C',
    work,
    'config',
    'user.email',
    'test@example.invalid',
  ],);
  git([
    '-C',
    work,
    'config',
    'user.name',
    'Test',
  ],);
  git([
    '-C',
    work,
    'remote',
    'add',
    'origin',
    remote,
  ],);
  git([
    '-C',
    work,
    'config',
    `url.${bare}.insteadOf`,
    remote,
  ],);
  await writeFile(
    join(
      work,
      'file.txt',
    ),
    'one\n',
  );
  git([
    '-C',
    work,
    'add',
    'file.txt',
  ],);
  git([
    '-C',
    work,
    'commit',
    '--quiet',
    '--message',
    'first',
  ],);
  git([
    '-C',
    work,
    'push',
    '--quiet',
    'origin',
    'main',
  ],);
  return work;
}

/**
 The environment a child CLI needs for the beam stand-in and its fixture.

 @param sandbox - sandbox supplying the home

 @param state - Beam stand-in state directory

 @returns environment variables

 @example
 ```ts
 const env = cliEnv({ sandbox, state });
 ```
 */
function cliEnv({
  sandbox,
  state,
}: {
  readonly sandbox: Sandbox;
  readonly state: string;
},): Record<string, string> {
  return {
    ...beamEnv({ state, }),
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    PATH: `${sandbox.bin}:${GIT_DIRECTORY}`,
  };
}

/**
 Waits until a condition holds, under a deadline.

 @param holds - whether it holds now

 @param what - what was waited for

 @example
 ```ts
 await until({ holds: isDone, what: 'the end' });
 ```
 */
async function until({
  holds,
  what,
}: {
  readonly holds: () => boolean | Promise<boolean>;
  readonly what: string;
},): Promise<void> {
  /**
   When the wait gives up.
   */
  const deadline = Date.now() + LAST_RESORT_MS;
  while (Date.now() < deadline) {
    // oxlint-disable-next-line no-await-in-loop -- one read per poll
    if (await holds())
      return;
    // oxlint-disable-next-line no-await-in-loop -- the poll interval
    await delay(POLL_MS,);
  }
  throw new Error(`never seen: ${what}`,);
}

/**
 Whether a record file stands.

 @param dir - record folder

 @param name - machine name without mvm's prefix

 @returns whether the file exists
 */
async function recordStands({
  dir,
  name,
}: {
  readonly dir: string;
  readonly name: string;
},): Promise<boolean> {
  try {
    await access(join(
      dir,
      `${name}.json`,
    ),);
    return true;
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

/**
 Plants a provider record file.

 @param input - folder, name and owner; absent owner means a person's create

 @example
 ```ts
 await plantRecord({ dir, name: 'dev-01', owner: 'run' });
 ```
 */
async function plantRecord({
  createdAt = '2026-12-25T02:07:02-05:00',
  dir,
  name,
  owner,
  pid,
  processStart,
  state = 'ready',
}: {
  readonly createdAt?: string;
  readonly dir: string;
  readonly name: string;
  readonly owner?: 'run';
  readonly pid: number;
  readonly processStart: string;
  readonly state?: 'creating' | 'ready';
},): Promise<void> {
  await mkdir(
    dir,
    { recursive: true, },
  );
  await writeFile(
    join(
      dir,
      `${name}.json`,
    ),
    `${JSON.stringify({
      attempt: 'planted',
      computer: await computerMark(),
      createdAt,
      name,
      pid,
      processStart,
      provider: 'beam',
      providerName: `mvm-${name}`,
      state,
      version: PROVIDER_RECORD_VERSION,
      ...(owner === undefined ? {} : { owner, }),
    }, null, 2,)}\n`,
  );
}

/**
 Whether text has the shape of a run-commit machine name with the cut-off prefix.

 @param name - full machine name the listing gave

 @returns whether it is `mvm-cf-e` and eight lowercase hexadecimal digits
 */
function isCutOffMachineName(name: string,): boolean {
  /**
   Head of a cut-off machine name.
   */
  const head = 'mvm-cf-e';
  /**
   Number of hexadecimal digits after the head.
   */
  const hexDigits = 8;
  if ((!name.startsWith(head,)) || (name.length !== (head.length + hexDigits)))
    return false;
  for (const char of name.slice(head.length,)) {
    if (!'0123456789abcdef'.includes(char,))
      return false;
  }
  return true;
}

/**
 Whether one file exists.

 @param path - file path to check

 @returns whether it exists
 */
async function fileExists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

/**
 Starts one `run-commit` in a process group of its own.

 @param input - sandbox, stand-in state and fixture worktree

 @returns the child, its ending and what it wrote

 @example
 ```ts
 const child = startRunCommit({ sandbox, state, work });
 ```
 */
function startRunCommit({
  sandbox,
  state,
  work,
}: {
  readonly sandbox: Sandbox;
  readonly state: string;
  readonly work: string;
},): {
  readonly child: ReturnType<typeof startProcess>;
  readonly ended: Promise<{
    readonly code: number;
    readonly stderr: string;
    readonly stdout: string;
  }>;
} {
  /**
   The child process running the built CLI.
   */
  const child = startProcess(
    process.execPath,
    [
      CLI_PATH,
      '--backend',
      'beam',
      'run-commit',
      '--prefix',
      CUT_OFF_PREFIX,
      '--',
      'true',
    ],
    {
      cwd: work,
      detached: true,
      env: checkedSandboxEnvironment({
        env: cliEnv({
          sandbox,
          state,
        },),
        home: sandbox.home,
      },),
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Both streams collected while the child runs.
   */
  const output = { stderr: '', stdout: '', };
  child.stdout?.on(
    'data',
    function keepOut(chunk: Buffer,): void {
      output.stdout += chunk.toString('utf8',);
    },
  );
  child.stderr?.on(
    'data',
    function keepErr(chunk: Buffer,): void {
      output.stderr += chunk.toString('utf8',);
    },
  );
  /**
   Waits for the child to close.
   */
  const ended = (async function waitForClose(): Promise<{
    readonly code: number;
    readonly stderr: string;
    readonly stdout: string;
  }> {
    /**
     Close arguments.
     */
    const closed = await once(
      child,
      'close',
    );
    return {
      code: ((typeof closed[0]) === 'number') ? closed[0] : 1,
      ...output,
    };
  })();
  return {
    child,
    ended,
  };
}

//endregion Helpers

await describe({
  name: 'a run cut off during its destroy leaves no machine for good',
  concurrency: 1,
  children: [
    it({
      name: 'a run killed while its destroy is held leaves a record and the next command ends its machine and says so',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Stand-in state holding the held remove.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
          scenario: { rmHeld: true, },
        },);
        /**
         Fixture worktree the run starts in.
         */
        const work = await gitFixture(sandbox,);
        /**
         Record folder this case's home uses.
         */
        const recordsDir = join(
          sandbox.home,
          '.local',
          'share',
          'mvm',
          'provider-records',
        );
        const started = startRunCommit({
          sandbox,
          state,
          work,
        },);
        await until({
          holds: async function removeStarted(): Promise<boolean> {
            /**
             Calls the stand-in recorded.
             */
            const calls = await beamCalls({ state, },);
            return calls.some(function isRemove(call,) {
              /**
               Where `vm` stands.
               */
              const at = call.indexOf('vm',);
              return call[at + 1] === 'rm';
            },);
          },
          what: 'the run to reach its destroy',
        },);
        /**
         Process group the child leads.
         */
        const { pid, } = started.child;
        if (pid === undefined)
          throw new Error('the run never started',);
        process.kill(
          -pid,
          'SIGKILL',
        );
        await started.ended;
        await releaseStandIns(state,);
        /**
         World before the next command.
         */
        const before = await readBeamWorld({ state, },);
        /**
         Machine name the run made.
         */
        const machineFullName = Object.keys(before.machines,)[0] ?? '';
        expect(isCutOffMachineName(machineFullName),).toBe(true,);
        /**
         Machine name without mvm's prefix.
         */
        const machineName = machineFullName.slice('mvm-'.length,);
        expect(await recordStands({
          dir: recordsDir,
          name: machineName,
        },),).toBe(true,);
        /**
         Next command for the provider, which leaves the ending to a worker.
         */
        const next = await runCli({
          args: ['list',],
          backendWords: ['--backend', 'beam',],
          env: cliEnv({
            sandbox,
            state,
          },),
          sandbox: { ...sandbox, },
        },);
        expect(next.exitCode,).toBe(0,);
        await until({
          holds: async function ended(): Promise<boolean> {
            /**
             World after the worker runs.
             */
            const now = await readBeamWorld({ state, },);
            return (!(machineFullName in now.machines))
              && (!(await recordStands({
                dir: recordsDir,
                name: machineName,
              },)));
          },
          what: 'the detached sweep to end the machine',
        },);
        /**
         Command that prints the line the worker left on standard error.
         */
        const printed = await runCli({
          args: ['list',],
          backendWords: ['--backend', 'beam',],
          env: cliEnv({
            sandbox,
            state,
          },),
          sandbox: { ...sandbox, },
        },);
        expect(printed.exitCode,).toBe(0,);
        expect(printed.stderr,).toContain(`ended mvm-${machineName}`,);
        expect(printed.stdout,).not.toContain(`ended mvm-${machineName}`,);
        /**
         Command after the line was printed once.
         */
        const later = await runCli({
          args: ['list',],
          backendWords: ['--backend', 'beam',],
          env: cliEnv({
            sandbox,
            state,
          },),
          sandbox: { ...sandbox, },
        },);
        expect(later.stderr,).not.toContain('ended mvm-cf-',);
        const after = await readBeamWorld({ state, },);
        expect(Object.keys(after.machines,),).not.toContain(machineFullName,);
        expect(await recordStands({
          dir: recordsDir,
          name: machineName,
        },),).toBe(false,);
      },
    },),
    it({
      name: 'leaves a live owner, a person-created machine and an unrecorded machine alone',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareBeamWorld({
          machines: {
            [`mvm-${LIVE_MACHINE}`]: standInMachine({
              memoryGiB: 4,
              name: `mvm-${LIVE_MACHINE}`,
              tier: 'spot',
              vcpus: 2,
            },),
            [`mvm-${CREATED_MACHINE}`]: standInMachine({
              memoryGiB: 4,
              name: `mvm-${CREATED_MACHINE}`,
              tier: 'spot',
              vcpus: 2,
            },),
            [`mvm-${UNRECORDED_MACHINE}`]: standInMachine({
              memoryGiB: 4,
              name: `mvm-${UNRECORDED_MACHINE}`,
              tier: 'spot',
              vcpus: 2,
            },),
          },
          sandbox,
        },);
        const work = await gitFixture(sandbox,);
        const recordsDir = join(
          sandbox.home,
          '.local',
          'share',
          'mvm',
          'provider-records',
        );
        const store = createProviderRecordStore({ dir: recordsDir, },);
        const identity = await store.identity();
        await plantRecord({
          dir: recordsDir,
          name: LIVE_MACHINE,
          owner: 'run',
          pid: identity.pid,
          processStart: identity.processStart,
        },);
        await plantRecord({
          dir: recordsDir,
          name: CREATED_MACHINE,
          pid: identity.pid,
          processStart: identity.processStart,
        },);
        const result = await runCli({
          args: ['list',],
          backendWords: ['--backend', 'beam',],
          env: cliEnv({
            sandbox,
            state,
          },),
          sandbox: { ...sandbox, },
          cwd: work,
        },);
        expect(result.exitCode,).toBe(0,);
        /**
         Calls the stand-in recorded.
         */
        const calls = await beamCalls({ state, },);
        expect(calls.filter(function isListCall(call,) {
          const at = call.indexOf('vm',);
          return call[at + 1] === 'list';
        },).length,).toBe(1,);
        const after = await readBeamWorld({ state, },);
        expect(Object.keys(after.machines,),).toContain(`mvm-${LIVE_MACHINE}`,);
        expect(Object.keys(after.machines,),).toContain(`mvm-${CREATED_MACHINE}`,);
        expect(Object.keys(after.machines,),).toContain(`mvm-${UNRECORDED_MACHINE}`,);
        expect(await recordStands({
          dir: recordsDir,
          name: LIVE_MACHINE,
        },),).toBe(true,);
      },
    },),
    it({
      name: 'ends the machine of a record whose process number another program now holds',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareBeamWorld({
          machines: {
            [`mvm-${REUSED_PROCESS_MACHINE}`]: standInMachine({
              memoryGiB: 4,
              name: `mvm-${REUSED_PROCESS_MACHINE}`,
              tier: 'spot',
              vcpus: 2,
            },),
          },
          sandbox,
        },);
        const work = await gitFixture(sandbox,);
        const recordsDir = join(
          sandbox.home,
          '.local',
          'share',
          'mvm',
          'provider-records',
        );
        const store = createProviderRecordStore({ dir: recordsDir, },);
        const identity = await store.identity();
        await plantRecord({
          dir: recordsDir,
          name: REUSED_PROCESS_MACHINE,
          owner: 'run',
          pid: identity.pid,
          processStart: 'a-soft-process-number-reused',
        },);
        const result = await runCli({
          args: ['list',],
          backendWords: ['--backend', 'beam',],
          env: cliEnv({
            sandbox,
            state,
          },),
          sandbox: { ...sandbox, },
          cwd: work,
        },);
        expect(result.exitCode,).toBe(0,);
        await until({
          holds: async function ended(): Promise<boolean> {
            /**
             World after the worker runs.
             */
            const now = await readBeamWorld({ state, },);
            return (!(`mvm-${REUSED_PROCESS_MACHINE}` in now.machines))
              && (!(await recordStands({
                dir: recordsDir,
                name: REUSED_PROCESS_MACHINE,
              },)));
          },
          what: 'the detached sweep to end the reused-process machine',
        },);
        /**
         Command that prints the worker's line.
         */
        const printed = await runCli({
          args: ['list',],
          backendWords: ['--backend', 'beam',],
          env: cliEnv({
            sandbox,
            state,
          },),
          sandbox: { ...sandbox, },
          cwd: work,
        },);
        expect(printed.stderr,).toContain(`ended mvm-${REUSED_PROCESS_MACHINE}`,);
      },
    },),
    it({
      name: 'keeps a creating record whose machine appears later, then ends it and prints the line',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
        },);
        const work = await gitFixture(sandbox,);
        const recordsDir = join(
          sandbox.home,
          '.local',
          'share',
          'mvm',
          'provider-records',
        );
        const store = createProviderRecordStore({ dir: recordsDir, },);
        const identity = await store.identity();
        /**
         Machine the provider makes after the first look.
         */
        const lateName = 'late-machine';
        await plantRecord({
          dir: recordsDir,
          name: lateName,
          owner: 'run',
          pid: identity.pid,
          processStart: 'a-soft-process-number-reused',
          createdAt: new Date().toISOString(),
          state: 'creating',
        },);
        /**
         First command, whose worker sees no machine yet.
         */
        const first = await runCli({
          args: ['list',],
          backendWords: ['--backend', 'beam',],
          env: cliEnv({
            sandbox,
            state,
          },),
          sandbox: { ...sandbox, },
          cwd: work,
        },);
        expect(first.exitCode,).toBe(0,);
        await until({
          holds: async function looked(): Promise<boolean> {
            /**
             Calls the stand-in recorded.
             */
            const calls = await beamCalls({ state, },);
            return calls.filter(function isListCall(call,) {
              const at = call.indexOf('vm',);
              return call[at + 1] === 'list';
            },).length >= 2;
          },
          what: 'the worker to look at the listing',
        },);
        expect(await recordStands({
          dir: recordsDir,
          name: lateName,
        },),).toBe(true,);
        await until({
          holds: async function workerDone(): Promise<boolean> {
            return !(await fileExists(join(
              recordsDir,
              'run-sweep-locks',
              'sweep-beam.lock',
            ),));
          },
          what: 'the first worker to finish',
        },);
        /**
         World after the machine appears, once the first worker has looked and
         finished without one.
         */
        const before = await readBeamWorld({ state, },);
        await writeFile(
          join(
            state,
            'world.json',
          ),
          `${JSON.stringify({
            ...before,
            machines: {
              ...before.machines,
              [`mvm-${lateName}`]: standInMachine({
                memoryGiB: 4,
                name: `mvm-${lateName}`,
                tier: 'spot',
                vcpus: 2,
              },),
            },
          }, null, 2,)}
`,
        );
        /**
         Command whose worker sees the machine.
         */
        const second = await runCli({
          args: ['list',],
          backendWords: ['--backend', 'beam',],
          env: cliEnv({
            sandbox,
            state,
          },),
          sandbox: { ...sandbox, },
          cwd: work,
        },);
        expect(second.exitCode,).toBe(0,);
        await until({
          holds: async function ended(): Promise<boolean> {
            /**
             World after the second worker runs.
             */
            const now = await readBeamWorld({ state, },);
            return (!(`mvm-${lateName}` in now.machines))
              && (!(await recordStands({
                dir: recordsDir,
                name: lateName,
              },)));
          },
          what: 'the second worker to end the late machine',
        },);
        /**
         Command that prints the line once.
         */
        const printed = await runCli({
          args: ['list',],
          backendWords: ['--backend', 'beam',],
          env: cliEnv({
            sandbox,
            state,
          },),
          sandbox: { ...sandbox, },
          cwd: work,
        },);
        expect(printed.stderr,).toContain(`ended mvm-${lateName}`,);
      },
    },),
    it({
      name: 'the typed command ends while the detached destroy is held',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const state = await prepareBeamWorld({
          machines: {
            [`mvm-${LIVE_MACHINE}`]: standInMachine({
              memoryGiB: 4,
              name: `mvm-${LIVE_MACHINE}`,
              tier: 'spot',
              vcpus: 2,
            },),
          },
          sandbox,
          scenario: { rmHeld: true, },
        },);
        const work = await gitFixture(sandbox,);
        const recordsDir = join(
          sandbox.home,
          '.local',
          'share',
          'mvm',
          'provider-records',
        );
        const store = createProviderRecordStore({ dir: recordsDir, },);
        const identity = await store.identity();
        /**
         Machine whose destroy is held in the background.
         */
        const heldName = 'held-destroy';
        await plantRecord({
          dir: recordsDir,
          name: heldName,
          owner: 'run',
          pid: identity.pid,
          processStart: 'a-soft-process-number-reused',
        },);
        // A machine the record names must exist in the stand-in world.
        /**
         World before the command.
         */
        const before = await readBeamWorld({ state, },);
        await writeFile(
          join(
            state,
            'world.json',
          ),
          `${JSON.stringify({
            ...before,
            machines: {
              ...before.machines,
              [`mvm-${heldName}`]: standInMachine({
                memoryGiB: 4,
                name: `mvm-${heldName}`,
                tier: 'spot',
                vcpus: 2,
              },),
            },
          }, null, 2,)}
`,
        );
        /**
         Command that must return while the destroy is held.
         */
        const first = await runCli({
          args: ['list',],
          backendWords: ['--backend', 'beam',],
          env: cliEnv({
            sandbox,
            state,
          },),
          sandbox: { ...sandbox, },
          cwd: work,
        },);
        expect(first.exitCode,).toBe(0,);
        await until({
          holds: async function destroyStarted(): Promise<boolean> {
            /**
             Calls the stand-in recorded.
             */
            const calls = await beamCalls({ state, },);
            return calls.some(function isRemove(call,) {
              /**
               Where `vm` stands.
               */
              const at = call.indexOf('vm',);
              return call[at + 1] === 'rm';
            },);
          },
          what: 'the worker to reach its held destroy',
        },);
        expect(Object.keys((await readBeamWorld({ state, },)).machines,),).toContain(`mvm-${heldName}`,);
        await releaseStandIns(state,);
        await until({
          holds: async function ended(): Promise<boolean> {
            /**
             World after the release.
             */
            const now = await readBeamWorld({ state, },);
            return !(`mvm-${heldName}` in now.machines);
          },
          what: 'the worker to finish its destroy',
        },);
      },
    },),
  ],
},);
