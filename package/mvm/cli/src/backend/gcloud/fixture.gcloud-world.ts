/**
 Test helpers for the Google Cloud backend's stand-in: the state directory, the
 world it answers from, and the calls it recorded.

 The stand-in is `fixture.gcloud-cli-stand-in.ts`, run as the
 `MVM_GCLOUD_COMMAND` JSON array. Each case gets its own sandbox and state
 directory, so cases touch neither the real `gcloud` command nor one another.

 @module
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import type { Sandbox, } from '../../fixture.cli-harness.ts';
import {
  changeJsonStateFile,
  writeJsonStateFile,
} from '../../fixture.json-state-file.ts';
import { standInPauseEnvironment, } from '../../fixture.stand-in-pause.ts';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';

/**
 Absolute path of the stand-in command.
 */
export const GCLOUD_STAND_IN_PATH: string = join(
  import.meta.dirname,
  'fixture.gcloud-cli-stand-in.ts',
);

/**
 One machine the stand-in's world holds.
 */
export type WorldInstance = {
  readonly name: string;
  readonly id?: string;
  readonly zone: string;
  readonly status?: string;
  readonly machineType?: string;
  readonly labels?: Readonly<Record<string, string>>;
  readonly disks?: readonly string[];
  readonly autoDeleteDisks?: readonly string[];
  readonly image?: string;
  readonly terminationTimestamp?: string;
  readonly halted?: boolean;
  readonly accelerators?: readonly {
    readonly acceleratorType: string;
    readonly acceleratorCount?: number;
  }[];
};

/**
 One image the stand-in's world holds.
 */
export type WorldImage = {
  readonly name: string;
  readonly labels?: Readonly<Record<string, string>>;
  readonly diskSizeGb?: number | string;
  readonly architecture?: string;
  readonly status?: string;
};

/**
 One disk the stand-in's world holds.
 */
export type WorldDisk = {
  readonly name: string;
  readonly zone: string;
  readonly status?: string;
  readonly type?: string;
  readonly sizeGb?: number | string;
  readonly labels?: Readonly<Record<string, string>>;
  readonly creationTimestamp?: string;
  readonly lastDetachTimestamp?: string;
};

/**
 One machine type the stand-in's world holds.
 */
export type WorldMachineType = {
  readonly name: string;
  readonly zone: string;
  readonly guestCpus: number;
  readonly memoryMb: number;
  readonly architecture?: string;
  /**
   Graphics cards built into the type, as Google Cloud's record names them.
   */
  readonly accelerators?: readonly {
    readonly guestAcceleratorType: string;
    readonly guestAcceleratorCount: number
  }[];
};

/**
 One zone the stand-in's world holds.
 */
export type WorldZone = {
  readonly name: string;
  readonly region: string;
  readonly status?: string;
};

/**
 One NAT record the stand-in's world holds, shaped like the fields
 `gcloud compute routers list --format=json` prints under a router's `nats`.
 */
export type WorldNat = {
  readonly name: string;
  readonly type?: string;
  readonly natIpAllocateOption?: string;
  readonly sourceSubnetworkIpRangesToNat?: string;
  readonly autoNetworkTier?: string;
  readonly enableEndpointIndependentMapping?: boolean;
  readonly endpointTypes?: readonly string[];
};

/**
 One router record the stand-in's world holds.
 */
export type WorldRouter = {
  readonly name: string;
  readonly region: string;
  readonly network?: string;
  readonly nats?: readonly WorldNat[];
};

/**
 One family-and-region quota the stand-in refuses, with an optional refusal
 count so a case can clear it after a stated number of tries.
 */
export type WorldFamilyQuotaRefusal = {
  readonly metric: string;
  readonly region: string;
  readonly limit?: number;
  readonly times?: number;
};

/**
 How one listing's text arrives: whole in small pieces over a while, or half of
 it and then the end of the command by a signal, by exit status 0, or never.
 */
export type WorldListArrival = 'cut' | 'hangs' | 'killed' | 'pieces';

/**
 The scenario and records a case writes for the stand-in.
 */
export type GcloudWorld = {
  readonly project?: string;
  readonly instances?: readonly WorldInstance[];
  /**
   Machines whose create operation Google accepted and whose instance is not listed yet; listing operations answers an insert operation for each and makes them listed.
   */
  readonly pendingCreates?: readonly WorldInstance[];
  /**
   How many more operation listings answer before a pending create's machine is listed; none when left out.
   */
  readonly operationListsBeforeListed?: number;
  /**
   Whether the operation of a pending create has ended by the time the operation listing that lists its machine answers.
   */
  readonly pendingCreatesEndUnseen?: boolean;
  readonly rawInstances?: readonly unknown[];
  readonly disks?: readonly WorldDisk[];
  readonly images?: readonly WorldImage[];
  readonly imagesFails?: string;
  readonly imageCreateFails?: string;
  readonly imageDeleteFails?: string;
  readonly refuseImages?: readonly string[];
  readonly serialPortFails?: string;
  readonly serialReadsBeforeHalted?: number;
  readonly guestNeverHalts?: boolean;
  readonly haltSshExitCode?: number;
  readonly clearingConnectionFails?: string;
  readonly deleteFailsTimes?: number;
  readonly sshCommandFails?: string;
  readonly sshCommandHeldContains?: string;
  readonly machineTypes?: readonly WorldMachineType[];
  readonly zones?: readonly WorldZone[];
  readonly routers?: readonly WorldRouter[];
  readonly routerQuotaLimit?: number;
  readonly routerCreateAlreadyExists?: boolean;
  readonly natCreateAlreadyExists?: boolean;
  readonly routerCreateFails?: string;
  readonly natCreateFails?: string;
  readonly configGetProjectFails?: boolean;
  readonly configGetProjectUnset?: boolean;
  readonly zonesFails?: string;
  readonly unknownTypes?: readonly string[];
  readonly zoneFailures?: Readonly<Record<string, string>>;
  readonly configGetProjectAwaits?: string;
  readonly machineTypesAwaits?: string;
  readonly listFails?: string;
  /**
   How many of the next `compute instances list` calls hang until their deadline ends them, then answers.
   */
  readonly instanceListHangsTimes?: number;
  /**
   Whether every `compute instances list` call hangs until its deadline ends it.
   */
  readonly instanceListNeverAnswers?: boolean;
  /**
   Whether answering a readiness probe removes the machine from the world, as a machine reclaimed right after it booted.
   */
  readonly machineVanishesAfterReadinessProbe?: boolean;
  readonly disksFails?: string;
  readonly machineTypesFails?: string;
  /**
   How the list of each next `compute machine-types list` arrives, one word used up by each call, then whole.
   */
  readonly machineTypesArrivals?: readonly WorldListArrival[];
  /**
   Characters of a `description` each listed machine type carries, so a list can have the size of a real one.
   */
  readonly machineTypeDescriptionCharacters?: number;
  readonly deleteFails?: string;
  readonly deleteLeaves?: boolean;
  readonly deleteLeavesDisk?: boolean;
  readonly disksDeleteFails?: string;
  readonly diskCreateFails?: string;
  readonly diskCapacityZones?: readonly string[];
  readonly diskQuotaRegions?: readonly string[];
  /**
   How many disk creates each region refuses for its full disk quota before it
   accepts one; a region absent here never refuses.
   */
  readonly diskQuotaRefusalsLeft?: Readonly<Record<string, number>>;
  /**
   Per-region disk quota usage and limit the stand-in answers for
   `gcloud compute regions describe`, in gibibytes, keyed by quota metric.
   */
  readonly regionDiskQuotas?: Readonly<Record<string, Readonly<Record<string, {
    readonly usage: number;
    readonly limit: number
  }>>>>;
  readonly diskUpdateFails?: string;
  readonly holdAfter?: string;
  readonly holdBefore?: string;
  readonly lostAnswerAfterOnce?: string;
  readonly signalledOnce?: string;
  readonly attachedDiskNames?: readonly string[];
  readonly acceleratorTypes?: readonly string[];
  readonly graphicsCardQuotas?: readonly {
    readonly acceleratorType: string;
    readonly limit: number;
    readonly region: string;
  }[];
  readonly snapshotDeleteFails?: string;
  readonly snapshotDeleteNotFoundWhenAbsent?: boolean;
  readonly snapshotFails?: string;
  readonly snapshots?: readonly { readonly name: string }[];
  readonly spotCapacityZones?: readonly string[];
  readonly standardCapacityZones?: readonly string[];
  readonly createQuotaRefusals?: number;
  /**
   Refusal words of a create that quota refuses, when a case wants text
   carrying a project path, address or account that the wait must mask.
   */
  readonly createQuotaRefusalText?: string;
  readonly familyQuotaRefusals?: readonly WorldFamilyQuotaRefusal[];
  readonly createFails?: string;
  readonly createLeavesInstanceOnFailure?: boolean;
  readonly createUnreadable?: boolean;
  readonly createErrorState?: boolean;
  readonly quotaDescribeFails?: string;
  readonly quotaInfo?: Readonly<Record<string, unknown>>;
  readonly imageName?: string;
  readonly imageDescribeFails?: string;
  readonly sshStdout?: string;
  readonly sshStderr?: string;
  readonly sshExitCode?: number;
  readonly sshFails?: string;
  readonly sshContainsReplies?: readonly {
    readonly contains: string;
    readonly exit_code: number;
    readonly stdout: string;
    readonly stderr: string;
  }[];
  readonly diskListsBeforeGone?: number;
  readonly maxSessions?: number;
  readonly sshBindFails?: boolean;
  readonly closeAfterTrue?: boolean;
  readonly tunnelRefusals?: number;
  /**
   Characters a refused tunnel writes on standard error before its sentence, and as many after it.
   */
  readonly tunnelRefusalNoiseCharacters?: number;
  readonly tunnelDelayMs?: number;
  readonly tunnelOutlivesMachine?: boolean;
  readonly controlHeld?: boolean;
  readonly sshHeld?: boolean;
  readonly sshTransientFailures?: number;
  /**
   Characters a transient failure writes on standard error before its sentence, and as many after it.
   */
  readonly sshTransientNoiseCharacters?: number;
  readonly scpFails?: string;
  readonly pullContents?: string;
  /**
   Folder of a pretend guest (`./fixture.gcloud-guest-files.ts`), whose command
   lines and copies are then really carried out.
   */
  readonly guestFolder?: string;
  readonly guestVanishesWithTheCommand?: boolean;
  /**
   Whether the command phase removes the machine from the world just after
   the pretend guest answers it, once, as Google taking it back before a pull.
   */
  readonly guestVanishesAfterCommand?: boolean;
  /**
   Operations the stand-in answers for `compute operations list`, in its own shape.
   */
  readonly operations?: readonly {
    readonly operationType: string;
    readonly targetLink: string;
    readonly status?: string;
    readonly zone?: string;
  }[];
  /**
   Failure words the stand-in answers for `compute operations list`, absent when it answers.
   */
  readonly operationsFails?: string;
  /**
   How many of the next `compute operations list` calls hang until their deadline ends them, then answers.
   */
  readonly operationsListHangsTimes?: number;
  /**
   How many operation listings answer empty before the world's operations appear.
   */
  readonly operationListingsBeforeGoneOperation?: number;
  /**
   Which operation a vanished machine leaves: preempted by Google, delete by somebody, or none.
   */
  readonly vanishOperationType?: 'preempted' | 'delete' | 'none';
};

/**
 Writes the world for one case and answers the directory its state lives in.

 @param world - scenario and records of the case

 @param sandbox - sandbox whose state directory holds the world

 @returns the state directory

 @example
 ```ts
 const state = await prepareGcloudWorld({ sandbox, world: { instances: [] } });
 ```
 */
export async function prepareGcloudWorld({
  sandbox,
  world,
}: {
  readonly sandbox: Sandbox;
  readonly world: GcloudWorld;
},): Promise<string> {
  /**
   State directory this case's stand-in reads and writes.
   */
  const state = join(
    sandbox.state,
    'gcloud',
  );
  await mkdir(
    state,
    { recursive: true, },
  );
  await writeJsonStateFile({
    path: join(
      state,
      'world.json',
    ),
    value: world,
  },);
  return state;
}

/**
 A stand-in public key line, shaped like `ssh-keygen`'s output and marked as a
 stand-in: no `ssh` reads it in these cases.
 */
const GCLOUD_STAND_IN_PUBLIC_KEY = 'ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMVMstandinkey mvm-stand-in';

/**
 Writes a disposable Google Cloud host keypair under the sandbox and answers the
 environment variable naming its folder.

 @param sandbox - sandbox whose state holds the keypair

 @returns `MVM_GCLOUD_DATA_DIR` for the child

 @example
 ```ts
 const environment = { ...gcloudEnv({ state }), ...await gcloudHostKeyEnv({ sandbox }) };
 ```
 */
export async function gcloudHostKeyEnv({ sandbox, }: { readonly sandbox: Sandbox; },): Promise<Readonly<Record<string, string>>> {
  /**
   Folder the backend keeps its host keypair in.
   */
  const dir = join(
    sandbox.state,
    'gcloud-host',
  );
  await mkdir(
    dir,
    { recursive: true, },
  );
  await writeFile(
    join(
      dir,
      'id_ed25519',
    ),
    'stand-in private key; no ssh reads it in this case\n',
    { mode: 0o600, },
  );
  await writeFile(
    join(
      dir,
      'id_ed25519.pub',
    ),
    `${GCLOUD_STAND_IN_PUBLIC_KEY}\n`,
  );
  return { MVM_GCLOUD_DATA_DIR: dir, };
}

/**
 The environment a case's `mvm` needs to reach the stand-in.

 @param state - state directory the case wrote its world in

 @returns variables naming the stand-in and its state

 @example
 ```ts
 const env = gcloudEnv({ state });
 ```
 */
export function gcloudEnv({ state, }: { readonly state: string; },): {
  readonly MVM_FAKE_GCLOUD_DIR: string;
  readonly MVM_GCLOUD_COMMAND: string;
  readonly MVM_GCLOUD_DESTROY_POLL_MS: string;
  readonly MVM_GCLOUD_QUOTA_RETRY_MS: string;
  readonly MVM_GCLOUD_SSH_READY_POLL_MS: string;
  readonly XDG_RUNTIME_DIR: string;
} {
  return {
    MVM_FAKE_GCLOUD_DIR: state,
    MVM_GCLOUD_COMMAND: JSON.stringify([
      STAND_IN_RUNTIME,
      GCLOUD_STAND_IN_PATH,
    ],),
    MVM_GCLOUD_DESTROY_POLL_MS: '1',
    MVM_GCLOUD_QUOTA_RETRY_MS: '1',
    MVM_GCLOUD_SSH_READY_POLL_MS: '1',
    // No runtime folder, so no connection is kept and none is made in the
    // account's own.
    XDG_RUNTIME_DIR: '',
    ...standInPauseEnvironment(),
  };
}

/**
 Whether a parsed value carries the world's arrays.

 @param value - parsed JSON value

 @returns whether the value has an object shape
 */
function isGcloudWorld(value: unknown,): value is GcloudWorld {
  if ((typeof value) !== 'object')
    return false;
  if (value === null)
    return false;
  return !Array.isArray(value,);
}

/**
 Reads the world the stand-in has written.

 @param state - state directory of the case

 @returns the world as it stands now

 @example
 ```ts
 const world = await readGcloudWorld({ state });
 ```
 */
export async function readGcloudWorld({ state, }: { readonly state: string; },): Promise<GcloudWorld> {
  /**
   Parsed value of the world file, before its shape is checked.
   */
  const parsed: unknown = JSON.parse(await readFile(
    join(
      state,
      'world.json',
    ),
    'utf8',
  ),);
  if (!isGcloudWorld(parsed,))
    throw new Error('the stand-in world file holds no object',);
  return parsed;
}

/**
 Applies one change to the world a case's stand-in holds, under its lock.

 @param state - state directory of the case

 @param change - the world the change leaves

 @example
 ```ts
 await updateGcloudWorld({ state, change: world => ({ ...world, disks: [] }) });
 ```
 */
export async function updateGcloudWorld({
  state,
  change,
}: {
  readonly state: string;
  readonly change: (current: GcloudWorld,) => GcloudWorld;
},): Promise<void> {
  await changeJsonStateFile({
    change: function applyChange(current,) {
      return [
        change(current,),
        undefined,
      ] as const;
    },
    path: join(
      state,
      'world.json',
    ),
    read: async function readWorld(): Promise<GcloudWorld> {
      return await readGcloudWorld({ state, },);
    },
  },);
}

/**
 Replaces the world a case's stand-in holds, under its lock.

 @param state - state directory of the case

 @param world - world the case writes

 @example
 ```ts
 await writeGcloudWorld({ state, world: { instances: [] } });
 ```
 */
export async function writeGcloudWorld({
  state,
  world,
}: {
  readonly state: string;
  readonly world: GcloudWorld;
},): Promise<void> {
  await writeJsonStateFile({
    path: join(
      state,
      'world.json',
    ),
    value: world,
  },);
}

/**
 Every invocation the stand-in recorded, oldest first.

 @param state - state directory of the case

 @returns one argument vector per invocation

 @example
 ```ts
 const calls = await gcloudCalls({ state });
 ```
 */
export async function gcloudCalls({ state, }: { readonly state: string; },): Promise<readonly (readonly string[])[]> {
  try {
    /**
     The log as it stands, whose last line a stand-in may still be writing.
     */
    const written = await readFile(
      join(
        state,
        'calls.jsonl',
      ),
      'utf8',
    );
    return written.slice(
      0,
      written.lastIndexOf('\n',) + 1,
    )
      .split('\n',)
      .filter(function notEmpty(line,) {
        return line !== '';
      },)
      .map(function parseCall(line,) {
        /**
         Parsed call record.
         */
        const parsed: unknown = JSON.parse(line,);
        if (((typeof parsed) === 'object') && (parsed !== null)
          && ('args' in parsed)
          && Array.isArray(parsed.args,)) {
          return parsed.args
            .filter(function isText(word: unknown,): word is string {
              return (typeof word) === 'string';
            },);
        }
        throw new Error(`the stand-in wrote a call record this helper cannot read: ${line}`,);
      },);
  }
  catch (error) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return [];
    throw error;
  }
}
