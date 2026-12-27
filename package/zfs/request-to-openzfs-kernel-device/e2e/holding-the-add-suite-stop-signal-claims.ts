// Holding the claim that SIGINT and SIGTERM destroy each remembered machine once and end the suite by that signal.
//
// What:  runs a child program that remembers two machines in a suite's list and waits, ends it with the signal, and
//        reads the stand-in `mvm`'s calls, the machines left, and the signal that ended the child.
// Why a stand-in: a real rented machine bills and takes minutes; no claim about real `mvm` rests on this file.

import {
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

import {
  environmentRecord,
} from './fixture.the-stand-in-world-of-the-suite-claims.ts';
import {
  hold,
} from './the-claims-a-check-holds.ts';

//region Constants

/** The stand-in `mvm` the child program reaches. */
const STAND_IN = join(
  import.meta.dirname,
  'fixture.stand-in-mvm.ts',
);

/** Milliseconds a probe waits for the child's ready line or its end. */
const PROBE_WAIT_MS = 10_000;

//endregion Constants

//region The waiting child

/**
 Write a child program that remembers two machines in a suite's list and waits for a signal.

 @param scriptPath - where the script is written
 */
async function writeWaitingSuiteChild(scriptPath: string,): Promise<void> {
  await writeFile(
    scriptPath,
    [
      `import { suiteMachines, keepTheSuiteEndingItsMachines } from ${JSON.stringify(join(import.meta.dirname, 'the-suite-ends-its-machines-when-stopped.ts'),)};`,
      'const machines = suiteMachines();',
      'machines.add({ name: process.argv[2], backendKind: "gcloud" });',
      'machines.add({ name: process.argv[3], backendKind: "beam" });',
      'keepTheSuiteEndingItsMachines({ machines, logDir: process.argv[4] });',
      'console.log("READY");',
      'setInterval(function () {}, 1000);',
    ].join('\n',),
    'utf8',
  );
}

/**
 Wait for the child's ready line.

 @param child - the waiting child

 @param held - holder of the child's standard output so far
 */
async function waitForReady({
  child,
  held,
}: {
  readonly child: ReturnType<typeof spawn>;
  readonly held: { output: string };
},): Promise<void> {
  await new Promise<void>(function waitReady(resolve, reject) {
    /** The timer that fails a child that never prints READY. */
    const timer = setTimeout(
      function timedOut() {
        reject(new Error(`the waiting child did not print READY: ${held.output}`,),);
      },
      PROBE_WAIT_MS,
    );
    child.stdout
      ?.on(
        'data',
        function chunk(bytes: Buffer,) {
          held.output += bytes.toString('utf8',);
          if (held.output.includes('READY',)) {
            clearTimeout(timer,);
            resolve();
          }
        },
      );
    child.once(
      'close',
      function ended(code,) {
        clearTimeout(timer,);
        if (!held.output.includes('READY',))
          reject(new Error(`the waiting child ended ${String(code,)} before READY`,),);
      },
    );
  },);
}

/**
 Read the non-empty lines of one stand-in file.

 @param path - file to read

 @returns its non-empty lines
 */
async function linesOf(path: string,): Promise<readonly string[]> {
  return (await readFile(
    path,
    'utf8',
  ))
    .split('\n',)
    .filter(function hasText(line: string,): boolean {
      return line.length > 0;
    },);
}

/**
 Run one child waiting with two machines, end it with a signal, and read what ended it and what the stand-in saw.

 @param world - folder this run works in

 @param signal - signal that ends the child

 @returns the stand-in calls, the machines left, and the signal that ended the child
 */
async function runStoppedChild({
  world,
  signal,
}: {
  readonly world: string;
  readonly signal: NodeJS.Signals;
},): Promise<{
  readonly calls: readonly string[];
  readonly machines: readonly string[];
  readonly endedBy: string;
}> {
  /** The stand-in's state folder. */
  const state = join(
    world,
    'state',
  );
  await mkdir(
    state,
    { recursive: true, },
  );
  await mkdir(
    join(
      world,
      'logs',
    ),
    { recursive: true, },
  );
  await symlink(
    STAND_IN,
    join(
      world,
      'mvm',
    ),
  );
  await writeFile(
    join(
      state,
      'machines.txt',
    ),
    'stop-gcloud active 2 8\nstop-beam active 2 8\n',
  );
  await writeFile(
    join(
      state,
      'calls.txt',
    ),
    '',
  );
  /** The child program file. */
  const scriptPath = join(
    world,
    'waiting-child.ts',
  );
  await writeWaitingSuiteChild(scriptPath,);
  /** The environment the child learns the stand-in from. */
  const childEnv = environmentRecord();
  childEnv.MVM_STAND_IN_ROOT = state;
  childEnv.PATH = world;
  delete childEnv.MVM_BACKEND;
  /** The waiting child program. */
  const child = spawn(
    process.execPath,
    [
      scriptPath,
      'stop-gcloud',
      'stop-beam',
      join(
        world,
        'logs',
      ),
    ],
    {
      env: childEnv,
      stdio: [
        'ignore',
        'pipe',
        'inherit',
      ],
    },
  );
  /** What the child has printed on standard output so far. */
  const held = { output: '', };
  await waitForReady({
    child,
    held,
  },);
  child.kill(signal,);
  /** What the child's close event carried: exit status first, signal second. */
  const closed = await Promise.race([
    once(
      child,
      'close',
    ),
    new Promise<readonly unknown[]>(function giveUp(resolve) {
      setTimeout(
        function late() {
          child.kill('SIGKILL',);
          resolve(['never closed',],);
        },
        PROBE_WAIT_MS,
      );
    },),
  ],);
  return {
    calls: await linesOf(join(
      state,
      'calls.txt',
    ),),
    machines: (await linesOf(join(
      state,
      'machines.txt',
    ),))
      .map(function nameOf(line: string,): string {
        return line.split(' ',)[0] ?? '';
      },),
    endedBy: String(closed[1] ?? ''),
  };
}

/**
 How many destroy calls in the stand-in's calls equal one expected call.

 @param calls - every call the stand-in answered

 @param expected - the one destroy call expected

 @returns the count
 */
function destroyCallCount({
  calls,
  expected,
}: {
  readonly calls: readonly string[];
  readonly expected: string;
},): number {
  return calls.filter(function isIt(call: string,): boolean {
    return call === expected;
  },).length;
}

//endregion The waiting child

//region Claims

/**
 Hold the claim that each ending signal destroys each remembered machine once and ends the child by that signal.

 @param folder - the check's own home folder, under which the stand-in worlds work

 @example
 ```ts
 await holdTheAddSuiteStopSignalClaims({ folder });
 ```
 */
export async function holdTheAddSuiteStopSignalClaims({
  folder,
}: {
  readonly folder: string;
},): Promise<void> {
  for (const signal of ['SIGTERM', 'SIGINT',] as const) {
    /** The stand-in world of this signal's run. */
    const world = join(
      folder,
      `stop-${signal.toLowerCase()}`,
    );
    await mkdir(
      world,
      { recursive: true, },
    );
    /** What this signal's world answered. */
    // oxlint-disable-next-line no-await-in-loop -- one signal's world at a time
    const answer = await runStoppedChild({
      world,
      signal,
    },);
    hold({
      claim: `${signal} ends each remembered machine once, leaves none, and the suite ends by ${signal}`,
      holds: (destroyCallCount({
        calls: answer.calls,
        expected: '--backend gcloud destroy stop-gcloud',
      },) === 1)
        && (destroyCallCount({
          calls: answer.calls,
          expected: '--backend beam destroy stop-beam',
        },) === 1)
        && (answer.machines.length === 0)
        && (answer.endedBy === signal),
    },);
  }
}

//endregion Claims
