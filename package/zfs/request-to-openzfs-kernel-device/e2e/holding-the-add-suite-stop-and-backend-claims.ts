// Holding the claims that a suite spreads its shares over the backends it named and ends its machines when stopped.
//
// What:  checks which backends each share tries, runs a child program that waits with a suite machine, ends it with
//        SIGTERM and with SIGINT, and reads the stand-in `mvm`'s calls and machine store; checks that `mvm create`
//        carries `--end-with-process` and that a machine whose asking process is gone is ended by the next command.
// Why a stand-in: a real rented machine bills and takes minutes; the stand-in models `--end-with-process` and the
//        sweep a real `mvm` runs on every non-destroy command, cited where it models them in `fixture.stand-in-mvm.ts`.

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
  backendForShareOf,
  endOfASuiteGuest,
} from './the-add-suite-guest-share-helpers.ts';
import {
  GUEST_BACKENDS,
} from './guest-backend.ts';
import {
  hold,
} from './the-claims-a-check-holds.ts';
import {
  runTheCreateStep,
} from './running-the-create-step.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';
import {
  quotaOrRoomFull,
} from './create-the-machine-step.ts';

//region Constants

/**
 The stand-in `mvm` the child program reaches.
 */
const STAND_IN = join(
  import.meta.dirname,
  'fixture.stand-in-mvm.ts',
);

/**
 Milliseconds a probe waits for a child or command to end.
 */
const PROBE_WAIT_MS = 10_000;

//endregion Constants

//region Backend per share

/**
 Builds the options part one share's backend choice reads.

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
  const backends = kinds.map(function resolved(kind: keyof typeof GUEST_BACKENDS,) {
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

//region Waiting child

/**
 Write a child program that adds one machine to a suite's list and waits for a signal.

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
 Run one child waiting with a machine, end it with a signal, and read the stand-in's calls and machines.

 @param input - world folder, machine name and signal

 @returns the stand-in calls and the machines left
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
   The environment with the stand-in first on the path.
   */
  const childEnv: Record<string, string> = {
    ...Object.fromEntries(Object.entries(process.env,)
      .filter(function hasValue(entry: readonly [string, string | undefined]): entry is [string, string] {
        return entry[1] !== undefined;
      },)),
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
   The child's standard output so far.
   */
  let stdout = '';
  await new Promise<void>(function waitReady(resolve, reject) {
    const timer = setTimeout(
      function timedOut() {
        reject(new Error(`the waiting child did not print READY: ${stdout}`,),);
      },
      PROBE_WAIT_MS,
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

//endregion Waiting child

//region Always called

/**
 Hold the per-share backend claims, the quota-refusal claims and the stop-signal claims.

 @param folder - the check's own home folder, under which the stand-in worlds work

 @example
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
   The options given the account share of an `auto` run.
   */
  const autoAccountEnd = endOfASuiteGuest({
    options: optionsForShare({
      kinds: ['auto',],
      name: 'suite-account',
    },),
  },);
  hold({
    claim: 'with --backend auto a suite part keeps mvm auto and the delegated account share goes to Google Cloud with an end',
    holds: (autoPart.kind === 'auto')
      && (autoAccount.kind === 'gcloud')
      && (autoAccountEnd.deleteAfter !== undefined),
  },);
  /**
   The second part of a suite spread over two clouds named in a list.
   */
  const partTwo = backendForShareOf({
    options: optionsForShare({
      kinds: ['beam', 'gcloud',],
      name: 'suite-part-2',
    },),
  },);
  /**
   The delegated account share of the same list, which never lands on Beam.
   */
  const listAccount = backendForShareOf({
    options: optionsForShare({
      kinds: ['beam', 'gcloud',],
      name: 'suite-account',
    },),
  },);
  /**
   Every backend the delegated account share of that list may try.
   */
  const listAccountBackends = endOfASuiteGuest({
    options: optionsForShare({
      kinds: ['beam', 'gcloud',],
      name: 'suite-account',
    },),
  },).backends?.map(function kindOf(each: { readonly kind: string },): string {
    return each.kind;
  },);
  hold({
    claim: 'a list of backends spreads the shares in order and gives the delegated account share every listed backend without Beam',
    holds: (partTwo.kind === 'gcloud')
      && (listAccount.kind === 'gcloud')
      && ((listAccountBackends ?? []).join(',',) === 'gcloud'),
  },);
  /**
   Refusal of a suite naming Beam alone, which the delegated account share cannot run on.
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
  hold({
    claim: 'a quota or room refusal is told from another create failure',
    holds: quotaOrRoomFull("Quota 'CPUS_ALL_REGIONS' is full",)
      && quotaOrRoomFull('ZONE_RESOURCE_POOL_EXHAUSTED',)
      && (!quotaOrRoomFull('permission denied',)),
  },);
  /**
   What a create through the recipe asks the stand-in for, to read `--end-with-process`.
   */
  const createRun = await runTheCreateStep({
    scenario: {
      name: 'a create that names the process its machine ends with',
      backend: 'gcloud',
      bounds: {
        createMs: 20_000,
        listingMs: 100,
        pollMs: 10,
        removalMs: 20_000,
      },
      controls: {
        'create-records-machine': 'yes',
      },
      machineName: 'end-with-process-guest',
    },
  },);
  hold({
    claim: 'every mvm create asks mvm to end the machine with the process that asked for it',
    holds: createRun.calls.some(function namesAnOwner(call: string,): boolean {
      return call.includes('--end-with-process ',);
    },),
  },);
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
  await holdEndWithProcessSweepClaims({ folder, },);
}

/**
 Hold the claims that a machine whose asking process is gone is ended by the next command.

 @param folder - the check's own home folder

 @returns nothing
 */
async function holdEndWithProcessSweepClaims({
  folder,
}: {
  readonly folder: string;
},): Promise<void> {
  /**
   The stand-in world of the killed owner's machine.
   */
  const world = join(
    folder,
    'end-with-process-sweep',
  );
  /**
   The stand-in state folder.
   */
  const state = join(
    world,
    'state',
  );
  await mkdir(
    state,
    { recursive: true, },
  );
  await writeFile(
    join(
      state,
      'machines.txt',
    ),
    '',
  );
  await writeFile(
    join(
      state,
      'calls.txt',
    ),
    '',
  );
  await Promise.all(
    ['create-exit', 'create-message', 'create-records-machine', 'create-sleep-ms', 'create-state', 'destroy-attempted',
      'destroy-refusal', 'disappear-after-listings', 'exec-exit', 'exec-message', 'exec-stdout', 'list-exit',
      'list-exit-after-destroy', 'listings-seen',]
      .map(async function controlFile(name: string,): Promise<void> {
        await writeFile(
          join(
            state,
            name,
          ),
          (name === 'create-records-machine') ? 'yes' : '',
        );
      },),
  );
  /**
   An owner process that has already ended.
   */
  const owner = spawn(
    process.execPath,
    ['-e', '',],
  );
  await once(
    owner,
    'close',
  );
  /**
   The ended process number its machine now names.
   */
  const deadPid = String(owner.pid ?? 0,);
  /**
   The environment the stand-in runs with.
   */
  const env = {
    ...process.env,
    MVM_STAND_IN_ROOT: state,
  };
  await runStandIn({
    env,
    args: [
      '--backend',
      'gcloud',
      'create',
      '--end-with-process',
      deadPid,
      'killed-owner-machine',
    ],
  },);
  await runStandIn({
    env,
    args: [
      '--backend',
      'gcloud',
      'list',
    ],
  },);
  /**
   Every machine left after the next command of the provider.
   */
  const left = (await readFile(
    join(
      state,
      'machines.txt',
    ),
    'utf8',
  ))
    .split('\n',)
    .filter(function hasText(line: string,): boolean {
      return line.length > 0;
    },);
  hold({
    claim: 'the next command of the provider ends a machine whose --end-with-process owner is gone',
    holds: left.length === 0,
  },);
}

/**
 Run the stand-in `mvm` with one environment and one call, waiting for it to end.

 @param input - environment and words after the program name
 */
async function runStandIn({
  env,
  args,
}: {
  readonly env: Readonly<Record<string, string>>;
  readonly args: readonly string[];
},): Promise<void> {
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
      env,
      stdio: 'ignore',
    },
  );
  await once(
    child,
    'close',
  );
}

//endregion Always called
