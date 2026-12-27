// Holding the claims that a suite spreads its shares over the backends it named and ends its machines when stopped.
//
// What:  checks which backends each share tries, that the delegated account share never takes Beam, that a quota or
//        room refusal is recognised, that every `mvm create` carries `--end-with-process`, and that a machine whose
//        asking process is gone is ended by the next command of its provider.
// Why a stand-in: a real rented machine bills and takes minutes; the stand-in models `--end-with-process` and the
//        sweep a real `mvm` runs on every non-destroy command, cited where it models them in `fixture.stand-in-mvm.ts`.

import {
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  readFile,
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
import {
  quotaOrRoomFull,
} from './create-the-machine-step.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';
import {
  holdTheAddSuiteStopSignalClaims,
} from './holding-the-add-suite-stop-signal-claims.ts';

//region Constants

/**
 The stand-in `mvm` the end-with-process world reaches.
 */
const STAND_IN = join(
  import.meta.dirname,
  'fixture.stand-in-mvm.ts',
);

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

//region End-with-process

/**
 Run the stand-in `mvm` with one environment and one call, waiting for it to end.

 @param env - environment for the stand-in

 @param args - words after the program name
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

/**
 Hold the claim that a machine whose asking process is gone is ended by the next command of its provider.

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
  await writeFile(
    join(
      state,
      'create-records-machine',
    ),
    'yes',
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

//endregion End-with-process

//region Always called

/**
 Hold the per-share backend claims, the quota-refusal claim, the stop-signal claims and the end-with-process claims.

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
  const listAccountOptions = endOfASuiteGuest({
    options: optionsForShare({
      kinds: ['beam', 'gcloud',],
      name: 'suite-account',
    },),
  },);
  /**
   Backend kind words the account share of that list may try.
   */
  const listAccountKinds = (listAccountOptions.backends ?? []).map(function kindOf(each: { readonly kind: string },): string {
    return each.kind;
  },);
  hold({
    claim: 'a list of backends spreads the shares in order and gives the delegated account share every listed backend without Beam',
    holds: (partTwo.kind === 'gcloud')
      && (listAccount.kind === 'gcloud')
      && (listAccountKinds.join(',',) === 'gcloud'),
  },);
  /**
   Refusal of a suite naming Beam alone, which the delegated account share cannot run on.
   */
  const refusal = { text: '', };
  try {
    backendForShareOf({
      options: optionsForShare({
        kinds: ['beam',],
        name: 'suite-account',
      },),
    },);
  }
  catch (caught) {
    refusal.text = String(caught,);
  }
  hold({
    claim: 'naming Beam alone is refused for the delegated account share, naming the kernel reason',
    holds: refusal.text.includes('/sys/kernel/btf/zfs',) && refusal.text.includes('Beam',),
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
  await holdTheAddSuiteStopSignalClaims({ folder, },);
  await holdEndWithProcessSweepClaims({ folder, },);
}

//endregion Always called
