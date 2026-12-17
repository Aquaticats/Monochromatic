/** Exercise the root `watch:test:unit` task through its real mise process boundary. @module */

import { spawn, type ChildProcess, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  mkdtempDisposable,
  readFile,
  realpath,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  fixtureEnvironment,
  resolveMise,
} from './build-and-test-fixture.ts';
import {
  configurationSpan,
  oneLineVariable,
  variableSection,
} from './build-and-test-fixture-config.ts';

/**
 The root configuration slice the disposable project runs: the shared vars and the real watch task.
 */
const fixtureConfiguration = `monorepo_root = true
[monorepo]
config_roots = ["package/*/*"]
[settings]
experimental = true
task.disable_spec_from_run_scripts = true
[vars]
${oneLineVariable('forwarded_arguments_marker',)}
${variableSection('parse_usage_args',)}
${variableSection('is_inactive_test',)}
${variableSection('processor_allowance',)}
${variableSection('run_test_files',)}
${configurationSpan({
  start: '[tasks."watch:test:unit"]\n',
  end: '\n[tasks.',
},)}
`;

/**
 How long one watch scenario may take before its assertions fail.
 */
const SCENARIO_TIMEOUT_MS = 30_000;

/**
 How long the coordinator gets to close before the fixture sends its process group a hard stop.
 */
const KILL_GRACE_MS = 5_000;

/**
 How often the fixture reads the event trace while waiting for a run.
 */
const POLL_MS = 50;

/**
 Active test files the default discovery must select.
 */
const ACTIVE_EVENT_NAMES = [
  'fail',
  'pass-a',
  'pass-b',
] as const;

/**
 Files the default discovery must leave alone until its opt-in flag asks.
 */
const OPT_IN_EVENT_NAMES = [
  'expensive',
  'paused',
] as const;

/**
 One line's parsed fields: the fixture test's name, shared text and process id.
 */
type RecordedEvent = {
  readonly name: string;
  readonly shared: string;
  readonly pid: number;
};

/**
 Parses one event-trace line.

 @param line - one non-empty trace line

 @returns its test name, shared-file snapshot and process id

 @example
 ```ts
 parseEvent('pass-a:first:123');
 ```
 */
function parseEvent(line: string,): RecordedEvent {
  const [name, shared, pid,] = line.split(':',);
  if ((name === undefined) || (shared === undefined) || (pid === undefined))
    throw new Error(`malformed watch fixture event: ${line}`,);
  return {
    name,
    shared,
    pid: Number(pid,),
  };
}

/**
 Builds one fixture unit test that records its name, the shared file's text and its own process id.

 @param name - fixture test identity written to the event trace

 @param fails - whether the test throws after recording

 @returns TypeScript source for one fixture unit test

 @example
 ```ts
 recordingTest({ fails: false, name: 'pass-a', });
 ```
 */
function recordingTest({
  name,
  fails,
}: {
  readonly name: string;
  readonly fails: boolean;
},): string {
  return `import { appendFileSync, readFileSync } from 'node:fs';
const shared = readFileSync(new URL('./shared.txt', import.meta.url), 'utf8').trim();
appendFileSync(process.env.FIXTURE_EVENTS, ${JSON.stringify(`${name}:`,)} + shared + ':' + process.pid + '\\n');
${fails ? "throw new Error('fixture failure');" : ''}
`;
}

/**
 One running watch fixture and what its scenario may read and do.
 */
type WatchFixture = {
  readonly root: string;
  readonly eventsPath: string;
  readonly output: () => string;
  readonly waitForCount: (count: number) => Promise<readonly RecordedEvent[]>;
  readonly stop: () => Promise<void>;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Whether a caught error is the kernel's report of a process that is already gone.

 @param error - value caught from a failed signal or kill probe

 @returns true only for `ESRCH`

 @example
 ```ts
 isEsrch(Object.assign(new Error('gone'), { code: 'ESRCH' }));
 ```
 */
function isEsrch(error: unknown,): boolean {
  return Error.isError(error,)
    && ('code' in error)
    && (error.code === 'ESRCH');
}

/**
 Reads all non-empty event-trace lines as parsed records.

 @param eventsPath - path of the fixture event trace

 @returns parsed events in append order

 @example
 ```ts
 await readEvents(eventsPath);
 ```
 */
async function readEvents(eventsPath: string,): Promise<readonly RecordedEvent[]> {
  const text = await readFile(
    eventsPath,
    'utf8',
  );
  return text.split('\n',)
    .filter((line) => line !== '',)
    .map(parseEvent,);
}

/**
 Waits until the event trace holds at least the wanted number of records, bounded by the scenario deadline.

 @param options - event path and wanted count

 @returns the parsed events once they reached the count

 @throws Error when the deadline passes first

 @example
 ```ts
 await waitForEvents({ count: 3, eventsPath, });
 ```
 */
async function waitForEvents({
  eventsPath,
  count,
}: {
  readonly eventsPath: string;
  readonly count: number;
},): Promise<readonly RecordedEvent[]> {
  const deadline = Date.now() + SCENARIO_TIMEOUT_MS;
  /* oxlint-disable eslint/no-await-in-loop -- the trace file is polled until the watcher's asynchronous run appends the wanted count, so each read must follow the previous one. */
  while (Date.now() < deadline) {
    const events = await readEvents(eventsPath,);
    if (events.length >= count)
      return events;
    await delay(POLL_MS,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  const current = await readEvents(eventsPath,);
  throw new Error(`watch fixture saw ${String(current.length,)} event(s), expected ${String(count,)}: ${JSON.stringify(current,)}`,);
}

/**
 Waits until the watcher has printed a line, bounded by the scenario deadline.
 The trace says that a test file started, and the watcher prints that it failed only after its process ended, so an
 event in the trace is no proof that the line is there.

 @param options - reader of everything printed so far, and the text to wait for

 @throws Error when the deadline passes first

 @example
 ```ts
 await waitForOutput({ output: fixture.output, text: 'fail.unit.test.ts failed', });
 ```
 */
async function waitForOutput({
  output,
  text,
}: {
  readonly output: () => string;
  readonly text: string;
},): Promise<void> {
  const deadline = Date.now() + SCENARIO_TIMEOUT_MS;
  /* oxlint-disable eslint/no-await-in-loop -- the watcher prints the line when the child's process has ended, so each look must wait for the one before it */
  while (Date.now() < deadline) {
    if (output().includes(text,))
      return;
    await delay(POLL_MS,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  throw new Error(`watch fixture never printed ${JSON.stringify(text,)}: ${output()}`,);
}

/**
 Waits until every process id the trace recorded has exited.

 @param pids - process ids the fixture test files reported

@throws Error when a process stays alive past the deadline

 @example
 ```ts
 await waitForPidsGone([1234,]);
 ```
 */
async function waitForPidsGone(pids: readonly number[],): Promise<void> {
  const deadline = Date.now() + SCENARIO_TIMEOUT_MS;
  /* oxlint-disable eslint/no-await-in-loop -- each child ends only after the coordinator's shutdown, so the check repeats until the kernel reports every pid gone. */
  while (Date.now() < deadline) {
    const alive = pids.filter(function stillRunning(pid,): boolean {
      try {
        process.kill(
          pid,
          0,
        );
        return true;
      }
      catch (error) {
        if (isEsrch(error,))
          return false;
        throw error;
      }
    },);
    if (alive.length === 0)
      return;
    await delay(POLL_MS,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  throw new Error(`watch fixture left child processes alive: ${pids.join(', ',)}`,);
}

/**
 Creates one disposable repository, writes the fixture tests, starts the real watch task and returns its controls.

 @param options - forwarded watch task arguments and whether to create archived/expensive files

 @returns controls for reading events, output, and stopping the coordinator

 @throws Error when the child has no pid

 @example
 ```ts
 const fixture = await startWatchFixture({ args: [], });
 ```
 */
async function startWatchFixture({
  args,
}: {
  readonly args: readonly string[];
},): Promise<WatchFixture> {
  const directory = await mkdtempDisposable(join(
    scratchRoot(),
    'mise-watch-test-unit-',
  ),);
  const root = await realpath(directory.path,);
  const mise = await resolveMise();
  const eventsPath = join(
    root,
    'events',
  );
  await writeFile(
    eventsPath,
    '',
  );
  await writeFile(
    join(
      root,
      'mise.toml',
    ),
    fixtureConfiguration,
  );
  const packageRoot = join(
    root,
    'package',
    'fixture',
    'active',
  );
  const pausedRoot = join(
    root,
    'package-paused',
    'fixture',
    'paused',
  );
  await Promise.all([
    mkdir(
      packageRoot,
      { recursive: true, },
    ),
    mkdir(
      pausedRoot,
      { recursive: true, },
    ),
  ],);
  await Promise.all([
    writeFile(
      join(
        packageRoot,
        'shared.txt',
      ),
      'first',
    ),
    writeFile(
      join(
        packageRoot,
        'pass-a.unit.test.ts',
      ),
      recordingTest({
        fails: false,
        name: 'pass-a',
      },),
    ),
    writeFile(
      join(
        packageRoot,
        'pass-b.unit.test.ts',
      ),
      recordingTest({
        fails: false,
        name: 'pass-b',
      },),
    ),
    writeFile(
      join(
        packageRoot,
        'fail.unit.test.ts',
      ),
      recordingTest({
        fails: true,
        name: 'fail',
      },),
    ),
    writeFile(
      join(
        packageRoot,
        'sample.expensive.unit.test.ts',
      ),
      recordingTest({
        fails: false,
        name: 'expensive',
      },),
    ),
    writeFile(
      join(
        pausedRoot,
        'shared.txt',
      ),
      'first',
    ),
    writeFile(
      join(
        pausedRoot,
        'paused.unit.test.ts',
      ),
      recordingTest({
        fails: false,
        name: 'paused',
      },),
    ),
  ],);
  /**
   All output the watch task wrote while the scenario ran.
   */
  const outputState = { text: '', };
  const child: ChildProcess = spawn(
    mise,
    [
      'run',
      '//:watch:test:unit',
      ...(args.length === 0 ? [] : ['--', ...args,]),
    ],
    {
      cwd: root,
      detached: true,
      env: fixtureEnvironment({
        root,
        mise,
      },),
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  child.stdout?.setEncoding('utf8',);
  child.stderr?.setEncoding('utf8',);
  child.stdout?.on(
    'data',
    function collectStdout(chunk: string,): void {
      outputState.text += chunk;
    },
  );
  child.stderr?.on(
    'data',
    function collectStderr(chunk: string,): void {
      outputState.text += chunk;
    },
  );
  const closeState = { closed: false, };
  child.once(
    'close',
    function noteClose(): void {
      closeState.closed = true;
    },
  );
  /**
   The process id of the mise process group the scenario signals.
   */
  const { pid, } = child;
  if (pid === undefined)
    throw new Error('watch fixture child has no pid',);
  const stopState = { stopped: false, };
  const stop = async (): Promise<void> => {
    if (stopState.stopped)
      return;
    stopState.stopped = true;
    try {
      process.kill(
        -pid,
        'SIGTERM',
      );
    }
    catch (error) {
      if (!isEsrch(error,))
        throw error;
    }
    const closed = closeState.closed ? Promise.resolve() : once(
      child,
      'close',
    );
    const grace = delay(
      KILL_GRACE_MS,
    ).then(function timedOut(): never {
      try {
        process.kill(
          -pid,
          'SIGKILL',
        );
      }
      catch (error) {
        if (!isEsrch(error,))
          throw error;
      }
      throw new Error(`watch fixture child did not close; output: ${outputState.text}`,);
    },);
    await Promise.race([closed, grace,],);
  };
  return {
    root,
    eventsPath,
    output: () => outputState.text,
    waitForCount: async (count: number,): Promise<readonly RecordedEvent[]> => await waitForEvents({
      eventsPath,
      count,
    },),
    stop,
    [Symbol.asyncDispose]: async function dispose(): Promise<void> {
      await stop();
      await directory[Symbol.asyncDispose]();
    },
  };
}

await describe({
  name: 'root watch:test:unit task',
  concurrency: 1,
  timeout: 180_000,
  children: [
    it({
      name: 'selects active non-expensive files, reruns on a shared-file change, names the failing file and stops its children on a signal',
      fn: async (): Promise<void> => {
        /**
         The running watch fixture for this case.
         */
        await using fixture = await startWatchFixture({ args: [], },);
        /**
         The initial run's events, with one entry per selected file.
         */
        const initial = await fixture.waitForCount(ACTIVE_EVENT_NAMES.length,);
        expect(initial.map((event) => event.name,).toSorted(),).toEqual([...ACTIVE_EVENT_NAMES,].toSorted(),);
        expect(initial.map((event) => event.name,),).not.toContain('expensive',);
        expect(initial.map((event) => event.name,),).not.toContain('paused',);
        expect(initial.every((event) => event.shared === 'first',),).toBe(true,);
        await waitForOutput({
          output: fixture.output,
          text: 'fail.unit.test.ts failed',
        },);
        await writeFile(
          join(
            fixture.root,
            'package',
            'fixture',
            'active',
            'shared.txt',
          ),
          'second',
        );
        /**
         The rerun's events, which must cover every selected file again.
         */
        const rerun = await fixture.waitForCount(ACTIVE_EVENT_NAMES.length * 2,);
        expect(rerun.slice(ACTIVE_EVENT_NAMES.length,)
          .every((event) => event.shared === 'second',),).toBe(true,);
        await fixture.stop();
        await waitForPidsGone(rerun.map((event) => event.pid,),);
      },
    },),
    it({
      name: 'includes expensive and archived files for the documented opt-in flags',
      fn: async (): Promise<void> => {
        /**
         The running watch fixture with both opt-in flags.
         */
        await using fixture = await startWatchFixture({
          args: ['--all', '--archived',],
        },);
        /**
         The initial run's events, which must include every fixture file.
         */
        const initial = await fixture.waitForCount(
          ACTIVE_EVENT_NAMES.length + OPT_IN_EVENT_NAMES.length,
        );
        expect(initial.map((event) => event.name,).toSorted(),).toEqual([
          'expensive',
          'fail',
          'pass-a',
          'pass-b',
          'paused',
        ],);
        await fixture.stop();
        await waitForPidsGone(initial.map((event) => event.pid,),);
      },
    },),
  ],
},);
