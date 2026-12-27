// Holding the claims that a suite spreads its shares over the backends it named and ends its machines when stopped.
//
// What:  checks which backend each share of a suite is given, runs a child program that leaves a suite note and waits,
//        ends it with SIGTERM and with SIGKILL, and reads the stand-in `mvm`'s calls, machine store and record folder.
// Why a stand-in: a real rented machine bills and takes minutes; the stand-in models the sweep a real `mvm` runs on
//        every non-destroy command of a provider, cited in `fixture.stand-in-mvm.ts`, and the claims here rest on
//        the recipe's own calls and record writes.

import {
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  readdir,
  readFile,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  backendForShareOf,
  endOfASuiteGuest,
} from './the-add-suite-guest-share-helpers.ts';
import {
  GUEST_BACKENDS,
} from './guest-backend.ts';
import {
  hold,
} from './the-claims-a-check-holds.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';
import {
  PROVIDER_RECORDS_DIR_ENV,
} from './the-note-a-suite-leaves-about-its-machine.ts';

//region Constants

/**
 The stand-in `mvm` the child program reaches.
 */
const STAND_IN = join(
  import.meta.dirname,
  'fixture.stand-in-mvm.ts',
);

/**
 How long a probe waits for the child to print its ready line, in milliseconds.
 */
const READY_WAIT_MS = 10_000;

/**
 Milliseconds a destroyed machine has of grace before the check reads the store.
 */
const CLOSE_WAIT_MS = 10_000;

//endregion Constants

//region Backend per share

/**
 Builds the part of options a backend choice reads.

 @param kinds - backend kinds the run named

 @param name - share name

 @returns options carrying the named backends and share name
 */
function optionsForShare({
  kinds,
  name,
}: {
  readonly kinds: readonly (keyof typeof GUEST_BACKENDS)[];
  readonly name: string;
},): Pick<Options, 'backend' | 'backends' | 'deleteAfter' | 'name'> {
  /**
   The resolved backends the run named.
   */
  const backends = kinds.map(function resolved(kind: keyof typeof GUEST_BACKENDS) {
    return GUEST_BACKENDS[kind];
  },);
  /**
   The first named backend.
   */
  const backend = backends[0] ?? GUEST_BACKENDS.gcloud;
  return {
    backend,
    backends,
    name,
  };
}

//endregion Backend per share

//region The stop claims

/**
 Hold the per-share backend claims and the stop-signal claims.

 @param folder - the check's own home folder, under which the stand-in worlds work

 * @example
 ```ts
 await holdTheAddSuiteStopAndBackendClaims({ folder });
 ```
 */
export async function holdTheAddSuiteStopAndBackendClaims({
  folder,
}: {
  readonly folder: string;
},): Promise<void> {
  /**
   The share backend of an `auto` run's first part.
   */
  const autoPart = backendForShareOf({
    options: optionsForShare({
      kinds: ['auto',],
      name: 'suite-part-1',
    },),
  },);
  /**
   The share backend of an `auto` run's account share.
   */
  const autoAccount = backendForShareOf({
    options: optionsForShare({
      kinds: ['auto',],
      name: 'suite-account',
    },),
  },);
  /**
   The end the account share of an `auto` run is given: Google Cloud's own end.
   */
  const autoAccountEnd = endOfASuiteGuest({
    options: optionsForShare({
      kinds: ['auto',],
      name: 'suite-account',
    },),
  },);
  hold({
    claim: 'with --backend auto a suite part keeps mvm auto and the delegated account share goes to Google Cloud with an end',
    holds: (autoPart.kind === 'auto',)
      && (autoAccount.kind === 'gcloud',)
      && (autoAccountEnd.deleteAfter !== undefined),
  },);
  /**
   A suite spread over two clouds named in a list.
   */
  const partOne = backendForShareOf({
    options: optionsForShare({
      kinds: ['beam', 'gcloud',],
      name: 'suite-part-1',
    },),
  },);
  /**
   The second part of the same list.
   */
  const partTwo = backendForShareOf({
    options: optionsForShare({
      kinds: ['beam', 'gcloud',],
      name: 'suite-part-2',
    },),
  },);
  /**
   The account share of the same list, which never lands on Beam.
   */
  const listAccount = backendForShareOf({
    options: optionsForShare({
      kinds: ['beam', 'gcloud',],
      name: 'suite-account',
    },),
  },);
  hold({
    claim: 'a list of backends spreads the shares in order and gives the delegated account share a cloud that is not Beam',
    holds: (partOne.kind === 'beam',) && (partTwo.kind === 'gcloud',) && (listAccount.kind === 'gcloud',),
  },);
  /**
   Whether naming Beam alone for a suite is refused for the delegated account share.
   */
  let beamOnlyRefusal = '';
  try {
    backendForShareOf({
      options: optionsForShare({
        kinds: ['beam',],
        name: 'suite-account',
      },),
    },);
  }
  catch (caught) {
    beamOnlyRefusal = String(caught,);
  }
  hold({
    claim: 'naming Beam alone is refused for the delegated account share, naming the kernel reason',
    holds: beamOnlyRefusal.includes('/sys/kernel/btf/zfs',) && beamOnlyRefusal.includes('Beam',),
  },);
  await holdStopClaims({ folder, },);
}

//endregion The stop claims

//region Stop signal claims

/**
 Write a child program that adds one machine to a suite's list, writes its note and waits for a signal.

 @param scriptPath - where the script is written

 @returns nothing
 */
async function writeWaitingSuiteChild(scriptPath: string,): Promise<void> {
  await writeFile(
    scriptPath,
    [
      `import { suiteMachines, keepTheSuiteEndingItsMachines } from ${JSON.stringify(join(import.meta.dirname, 'the-suite-ends-its-machines-when-stopped.ts'),)};`,
      `import { writeCreatingRunOwnedNote, ownerIdentity } from ${JSON.stringify(join(import.meta.dirname, 'the-note-a-suite-leaves-about-its-machine.ts'),)};`,
      'const machines = suiteMachines();',
      'const machine = { name: process.argv[2], backendKind: "gcloud" };',
      'machines.add(machine);',
      'await writeCreatingRunOwnedNote({ name: machine.name, owner: await ownerIdentity(), provider: "gcloud" });',
      'using _stopping = keepTheSuiteEndingItsMachines({ machines, logDir: process.argv[3] });',
      'console.log("READY");',
      'setInterval(function () {}, 1000);',
    ].join('\n',),
    'utf8',
  );
}

/**
 Run a waiting child, end it with one signal, and read what the stand-in saw.

 @param input - folder, machine name, signal and whether the child must wait for its ready line

 @returns the stand-in calls, the machines left and the record files left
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
  readonly records: readonly string[];
}> {
  /**
   The stand-in's state folder.
   */
  const state = join(
    world,
    'state',
  );
  /**
   The folder the child's notes go into.
   */
  const records = join(
    world,
    'provider-records',
  );
  /**
   The folder the child writes its stop logs into.
   */
  const logs = join(
    world,
    'logs',
  );
  await mkdir(
    state,
    { recursive: true, },
  );
  await mkdir(
    records,
    { recursive: true, },
  );
  await mkdir(
    logs,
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
   The environment with the stand-in first on the path and its own record folder.
   */
  const childEnv: Record<string, string> = {
    ...Object.fromEntries(Object.entries(process.env,)
      .filter(function hasValue(entry: readonly [string, string | undefined]): entry is [string, string] {
        return entry[1] !== undefined;
      },)),
    [PROVIDER_RECORDS_DIR_ENV]: records,
    MVM_STAND_IN_ROOT: state,
    PATH: `${world}:${process.env.PATH ?? ''}`,
  };
  delete childEnv.MVM_BACKEND;
  /**
   The waiting child.
   */
  const child = spawn(
    process.execPath,
    [
      scriptPath,
      machineName,
      logs,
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
   The child's standard output read to its end, waiting for its ready line here.
   */
  let stdout = '';
  await new Promise<void>(function waitReady(resolve, reject) {
    const timer = setTimeout(
      function timedOut() {
        reject(new Error(`the waiting child did not print READY: ${stdout}`,),);
      },
      READY_WAIT_MS,
    );
    child.stdout
      .on(
        'data',
        function chunk(bytes: Buffer,) {
          stdout += bytes.toString('utf8',);
          if (stdout.includes('READY',)) {
            clearTimeout(timer,);
            resolve();
          }
        },
      );
    child.once(
      'close',
      function ended(code,) {
        clearTimeout(timer,);
        if (!stdout.includes('READY',))
          reject(new Error(`the waiting child ended ${String(code,)} before READY`,),);
      },
    );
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
        CLOSE_WAIT_MS,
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
   Every machine the stand-in still holds.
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
  /**
   Every record file the record folder holds.
   */
  const recordFiles = await readdir(records,);
  return {
    calls,
    machines,
    records: recordFiles,
  };
}

/**
 Hold the claims of a suite stopped by SIGTERM, SIGINT and SIGKILL.

 @param folder - the check's own home folder

 @returns nothing
 */
async function holdStopClaims({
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
     The stand-in answer after the child was ended by this signal.
     */
    // oxlint-disable-next-line no-await-in-loop -- one signal's world at a time
    const answer = await runStoppedChild({
      world,
      machineName: `stop-${signal.toLowerCase()}`,
      signal,
    },);
    hold({
      claim: `${signal} ends the suite's machine before it goes and removes its note`,
      holds: answer.calls.includes(`--backend gcloud destroy stop-${signal.toLowerCase()}`,)
        && (!answer.machines.includes(`stop-${signal.toLowerCase()}`,))
        && (answer.records.length === 0),
    },);
  }
  /**
   The stand-in world of the SIGKILL run.
   */
  const killedWorld = join(
    folder,
    'stop-sigkill',
  );
  await mkdir(
    killedWorld,
    { recursive: true, },
  );
  /**
   The stand-in answer after the child was killed without notice.
   */
  const killed = await runStoppedChild({
    world: killedWorld,
    machineName: 'stop-sigkill',
    signal: 'SIGKILL',
  },);
  hold({
    claim: 'a SIGKILL leaves the suite note for mvm\'s sweep of dead owners',
    holds: killed.records.includes('stop-sigkill.json',),
  },);
  /**
   The state folder of the killed world.
   */
  const state = join(
    killedWorld,
    'state',
  );
  /**
   The sweep a next command of this provider runs: the stand-in models it on `list`.
   */
  await runMvmAgainst({
    world: killedWorld,
    args: [
      '--backend',
      'gcloud',
      'list',
    ],
  },);
  /**
   Every machine left in the stand-in store after the sweep.
   */
  const afterSweep = (await readFile(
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
  /**
   Every record file left after the sweep.
   */
  const recordsAfterSweep = await readdir(join(
    killedWorld,
    'provider-records',
  ),);
  hold({
    claim: 'the next command of the provider ends the machine a killed suite left and removes its note',
    holds: (!afterSweep.includes('stop-sigkill',)) && (recordsAfterSweep.length === 0),
  },);
}

/**
 Run the stand-in `mvm` as that world's path and home name it.

 @param input - world folder and mvm arguments

 @returns nothing
 */
async function runMvmAgainst({
  world,
  args,
}: {
  readonly world: string;
  readonly args: readonly string[];
},): Promise<void> {
  /**
   The world's state folder.
   */
  const state = join(
    world,
    'state',
  );
  /**
   The stand-in process.
   */
  const child = spawn(
    process.execPath,
    [
      STAND_IN,
      ...args,
    ],
    {
      env: {
        ...Object.fromEntries(Object.entries(process.env,)
          .filter(function hasValue(entry: readonly [string, string | undefined]): entry is [string, string] {
            return entry[1] !== undefined;
          },)),
        [PROVIDER_RECORDS_DIR_ENV]: join(
          world,
          'provider-records',
        ),
        MVM_STAND_IN_ROOT: state,
      },
      stdio: 'ignore',
    },
  );
  await once(
    child,
    'close',
  );
}

//endregion Stop signal claims
