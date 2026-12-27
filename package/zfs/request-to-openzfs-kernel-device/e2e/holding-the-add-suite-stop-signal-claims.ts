// Holding the claims that SIGTERM and SIGINT end a suite's machines before the suite goes.
//
// What:  runs a child program that remembers one machine in a suite's list and waits, ends it with each signal, and
//        reads the stand-in `mvm`'s calls and machine store.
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
  hold,
} from './the-claims-a-check-holds.ts';

//region Constants

/**
 The stand-in `mvm` the child program reaches.
 */
const STAND_IN = join(
  import.meta.dirname,
  'fixture.stand-in-mvm.ts',
);

/**
 Milliseconds a probe waits for the child's ready line or its end.
 */
const PROBE_WAIT_MS = 10_000;

//endregion Constants

//region Environment and output

/**
 Copies the string-valued variables of this process's environment into a plain record.

 @returns the record to start a child with
 */
function environmentRecord(): Record<string, string> {
  /**
   The variables collected so far.
   */
  const record: Record<string, string> = {};
  for (const [name, value,] of Object.entries(process.env,)) {
    if ((typeof value) === 'string')
      record[name] = value;
  }
  return record;
}

/**
 Write a child program that remembers one machine in a suite's list and waits for a signal.

 @param scriptPath - where the script is written
 */
async function writeWaitingSuiteChild(scriptPath: string,): Promise<void> {
  await writeFile(
    scriptPath,
    [
      `import { suiteMachines, keepTheSuiteEndingItsMachines } from ${JSON.stringify(join(import.meta.dirname, 'the-suite-ends-its-machines-when-stopped.ts'),)};`,
      'const machines = suiteMachines();',
      'machines.add({ name: process.argv[2], backendKind: "gcloud" });',
      'using _stopping = keepTheSuiteEndingItsMachines({ machines, logDir: process.argv[3] });',
      'console.log("READY");',
      'setInterval(function () {}, 1000);',
    ].join('\n',),
    'utf8',
  );
}

/**
 Wait for the child's ready line, then end it with one signal.

 @param child - the waiting child

 @param state - shared holder of the child's standard output so far
 */
async function readyThenKill({
  child,
  state,
}: {
  readonly child: ReturnType<typeof spawn>;
  readonly state: { output: string };
},): Promise<void> {
  await new Promise<void>(function waitReady(resolve, reject) {
    /**
     The timer that fails a child that never prints READY.
     */
    const timer = setTimeout(
      function timedOut() {
        reject(new Error(`the waiting child did not print READY: ${state.output}`,),);
      },
      PROBE_WAIT_MS,
    );
    child.stdout
      ?.on(
        'data',
        function chunk(bytes: Buffer,) {
          state.output += bytes.toString('utf8',);
          if (state.output.includes('READY',)) {
            clearTimeout(timer,);
            resolve();
          }
        },
      );
    child.once(
      'close',
      function ended(code,) {
        clearTimeout(timer,);
        if (!state.output.includes('READY',))
          reject(new Error(`the waiting child ended ${String(code,)} before READY`,),);
      },
    );
  },);
}

/**
 Run one child waiting with a machine, end it with a signal, and read the stand-in's calls and machines.

 @param world - folder this run works in

 @param machineName - machine this run remembers

 @param signal - signal that ends the child

 @returns the stand-in calls and the machine names left
 */
async function runStoppedChild({
  world,
  machineName,
  signal,
}: {
  readonly world: string;
  readonly machineName: string;
  readonly signal: NodeJS.Signals;
},): Promise<{
  readonly calls: readonly string[];
  readonly machines: readonly string[];
}> {
  /**
   The stand-in's state folder.
   */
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
    `${machineName} active 2 8\n`,
  );
  await writeFile(
    join(
      state,
      'calls.txt',
    ),
    '',
  );
  /**
   The child program file.
   */
  const scriptPath = join(
    world,
    'waiting-child.ts',
  );
  await writeWaitingSuiteChild(scriptPath,);
  /**
   The environment the child learns the stand-in from.
   */
  const childEnv = environmentRecord();
  childEnv.MVM_STAND_IN_ROOT = state;
  childEnv.PATH = `${world}:${process.env.PATH ?? ''}`;
  delete childEnv.MVM_BACKEND;
  /**
   The waiting child program.
   */
  const child = spawn(
    process.execPath,
    [
      scriptPath,
      machineName,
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
  /**
   What the child has printed on standard output so far.
   */
  const output = { output: '', };
  await readyThenKill({
    child,
    state: output,
  },);
  child.kill(signal,);
  await Promise.race([
    once(
      child,
      'close',
    ),
    new Promise<void>(function giveUp(resolve) {
      setTimeout(
        function late() {
          child.kill('SIGKILL',);
          resolve();
        },
        PROBE_WAIT_MS,
      );
    },),
  ],);
  /**
   Every call the stand-in answered.
   */
  const calls = (await readFile(
    join(
      state,
      'calls.txt',
    ),
    'utf8',
  ))
    .split('\n',)
    .filter(function hasText(line: string,): boolean {
      return line.length > 0;
    },);
  /**
   Every machine name the stand-in still holds.
   */
  const machines = (await readFile(
    join(
      state,
      'machines.txt',
    ),
    'utf8',
  ))
    .split('\n',)
    .filter(function hasText(line: string,): boolean {
      return line.length > 0;
    },)
    .map(function nameOf(line: string,): string {
      return line.split(' ',)[0] ?? '';
    },);
  return {
    calls,
    machines,
  };
}

//endregion Environment and output

//region Claims

/**
 Hold the claims that each ending signal destroys the remembered machine before the child goes.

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
    /**
     The stand-in world of this signal's run.
     */
    const world = join(
      folder,
      `stop-${signal.toLowerCase()}`,
    );
    await mkdir(
      world,
      { recursive: true, },
    );
    /**
     The machine name this signal's run remembers.
     */
    const machineName = `stop-${signal.toLowerCase()}`;
    // oxlint-disable-next-line no-await-in-loop -- one signal's world at a time
    const answer = await runStoppedChild({
      world,
      machineName,
      signal,
    },);
    hold({
      claim: `${signal} ends the suite's machine before it goes`,
      holds: answer.calls.includes(`--backend gcloud destroy ${machineName}`,)
        && (!answer.machines.includes(machineName,)),
    },);
  }
}

//endregion Claims
