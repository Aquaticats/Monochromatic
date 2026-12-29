// The waiting child the stop-signal claims end, and the reads of what the stand-in saw.
//
// What:  writes a child program that remembers two machines in a suite's list and waits for a signal, starts it in a
//        stand-in `mvm` world, ends it with one signal, and reads the stand-in's calls, machines and the signal.
// Why apart: the claims file stays short, and the stand-in setup is one helper both checks can read.

import {
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  readFile,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  environmentRecord,
} from './fixture.the-stand-in-world-of-the-suite-claims.ts';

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

//region The waiting child

/**
 Write a child program that remembers two machines in a suite's list and waits for a signal.

 @param scriptPath - where the script is written
 */
async function writeWaitingSuiteChild(scriptPath: string,): Promise<void> {
  await writeFile(
    scriptPath,
    [
      `import { host } from ${JSON.stringify(join(
        import.meta.dirname,
        'host-commands.ts'
      ),)};`,
      `import { answerToAGuestCommand } from ${JSON.stringify(join(
        import.meta.dirname,
        'running-a-command-on-the-guest.ts'
      ),)};`,
      `import { suiteMachines, keepTheSuiteEndingItsMachines } from ${JSON.stringify(join(
        import.meta.dirname,
        'the-suite-ends-its-machines-when-stopped.ts'
      ),)};`,
      'const machines = suiteMachines();',
      'machines.add({ name: process.argv[2], backendKind: "gcloud" });',
      'machines.add({ name: process.argv[3], backendKind: "beam" });',
      'const logDir = process.argv[4];',
      'keepTheSuiteEndingItsMachines({ machines, logDir });',
      'void (async function main(): Promise<void> {',
      '  try {',
      '    await host({ options: { logDir }, command: process.execPath, args: ["-e", "setInterval(function () {}, 1000);"], log: "main-child.log" });',
      '  } catch {',
      '    await host({ options: { logDir }, command: "mvm", args: ["--backend", "gcloud", "create", "--name", "after-stop"], log: "main-create.log" });',
      '    process.exit(0);',
      '  }',
      '})();',
      '// The stand-in programs come first, and the shell of a guest command is the one of this machine.',
      'process.env.PATH += ":/bin";',
      'void (async function guestFlow(): Promise<void> {',
      '  await answerToAGuestCommand({ options: { logDir, name: "here", backend: { local: true } }, command: "exec sleep 60", timeout: 60_000 });',
      '  process.exit(0);',
      '})();',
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
  // oxlint-disable-next-line promise/avoid-new -- bridges a child process event without a promise API
  await new Promise<void>(function waitReady(
    resolve,
    reject
  ) {
    /**
     The timer that fails a child that never prints READY.
     */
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
        if (held.output
          .includes('READY',)) {
          clearTimeout(timer,);
          resolve();
        }
      },
      );
    child.once(
      'close',
      function ended(code,) {
        clearTimeout(timer,);
        if (!held.output
          .includes('READY',))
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
  try {
    return (await readFile(
      path,
      'utf8',
    ))
      .split('\n',)
      .filter(function hasText(line: string,): boolean {
        return line.length > 0;
      },);
  }
  catch (caught: unknown) {
    if (Error.isError(caught,) && ('code' in caught)
      && (caught.code === 'ENOENT'))
      return [];
    throw caught;
  }
}

/**
 Run one child waiting with two machines, end it with a signal, and read what ended it and what the stand-in saw.

 @param world - folder this run works in

 @param signal - signal that ends the child

 @returns the stand-in calls, the machines left, and the signal that ended the child

 @example
 ```ts
 await runStoppedChild({ world, signal: 'SIGTERM' });
 ```
 */
export async function runStoppedChild({
  world,
  signal,
}: {
  readonly world: string;
  readonly signal: NodeJS.Signals;
},): Promise<{
  readonly calls: readonly string[];
  readonly machines: readonly string[];
  readonly destroyFinished: readonly string[];
  readonly endedBy: string;
}> {
  /**
   The stand-in's state folder, after clearing what an earlier run of this world left on a kept disk.
   */
  const state = join(
    world,
    'state',
  );
  await rm(
    world,
    {
      recursive: true,
      force: true,
    },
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
  await symlink(
    process.execPath,
    join(
      world,
      'node',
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
  await writeFile(
    join(
      state,
      'destroy-finished-marker',
    ),
    'destroy-finished.txt',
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
  childEnv.PATH = world;
  delete childEnv.MVM_BACKEND;
  /**
   The waiting child program.
   */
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
  /**
   What the child has printed on standard output so far.
   */
  const held = { output: '', };
  await waitForReady({
    child,
    held,
  },);
  child.kill(signal,);
  /**
   What the child's close event carried: exit status first, signal second.
   */
  const closed = await Promise.race([
    once(
      child,
      'close',
    ),
    // oxlint-disable-next-line promise/avoid-new -- bridges a timer without a promise API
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
    destroyFinished: await linesOf(join(
      state,
      'destroy-finished.txt',
    ),),
    endedBy: String(closed[1] ?? ''),
  };
}

//endregion The waiting child
