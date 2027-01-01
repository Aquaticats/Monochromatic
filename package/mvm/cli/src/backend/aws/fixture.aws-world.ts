/**
 Test helpers for the AWS backend's stand-in: the world it answers from and the
 calls it recorded.

 @module
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import type { Sandbox, } from '../../fixture.cli-harness.ts';
import { standInPauseEnvironment, } from '../../fixture.stand-in-pause.ts';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';

/**
 One instance type a region offers.
 */
export type WorldType = {
  readonly name: string;
  readonly vcpus: number;
  readonly memoryMiB: number;
  readonly burstable?: boolean;
  readonly architectures?: readonly string[];
  readonly usageClasses?: readonly string[];
  readonly virtualization?: readonly string[];
};

/**
 What one region answers.
 */
export type WorldRegion = {
  /**
   Applied quota values by code.
   */
  readonly quotas?: Readonly<Record<string, number>>;
  /**
   Default quota values by code, for codes `quotas` does not hold.
   */
  readonly defaultQuotas?: Readonly<Record<string, number>>;
  readonly types?: readonly WorldType[];
  readonly spot?: readonly {
    readonly type: string;
    readonly zone: string;
    readonly usd: string;
    readonly since?: string;
  }[];
  readonly onDemand?: Readonly<Record<string, string>>;
  /**
   Error words every call about this region ends with.
   */
  readonly refuses?: string;
  /**
   Text every call about this region prints instead of its answer, ending well.
   */
  readonly prints?: string;
  /**
   Whether calls about this region are kept back until the case releases them.
   */
  readonly held?: boolean;
};

/**
 What goes on with machines and what stands for them.
 */
export type MachineWorld = {
  /**
   Code Amazon refuses a fleet request with, by `<region> <market>`.
   */
  readonly fleet?: Readonly<Record<string, string>>;
  /**
   How many first fleet requests refuse the instance profile as unknown.
   */
  readonly profileUnknownTimes?: number;
  /**
   Failure of an operation, such as `scheduler create-schedule`, at every call
   or at the first `times`.
   */
  readonly fails?: Readonly<Record<string, {
    readonly message: string;
    readonly status?: number;
    readonly times?: number;
  }>>;
  /**
   How many `ec2 describe-instances` calls Amazon fails after the guest
   connection breaks, before answering again.
   */
  readonly describeFailsAfterCommand?: number;
  /**
   Operation whose answer is cut off after it acted.
   */
  readonly loses?: string;
  /**
   Operation whose answer is kept back, after it acted, until the case releases it.
   */
  readonly held?: string;
  /**
   Whether a region has no default network until one is made.
   */
  readonly noDefaultNetwork?: boolean;
  /**
   Whether the account lacks the boundary policy.
   */
  readonly noBoundary?: boolean;
  /**
   Whether Amazon never says a terminated machine is terminated.
   */
  readonly neverTerminates?: boolean;
  /**
   What goes wrong inside a machine: it never answers, its end timer does not
   run, its connection breaks while it still runs, or Amazon takes a spot
   machine back while its command runs.
   */
  readonly guest?:
    | 'held-by-a-firewall'
      | 'connection-breaks'
      | 'ended-by-timer'
      | 'never-answers'
      | 'no-end-timer'
      | 'spot-taken-back'
      | 'spot-taken-back-after-command';
  /**
   Whether `ssh` leaves a process behind that holds its error stream, as the
   Session Manager plugin can.
   */
  readonly leavesProcess?: boolean;
  /**
   Whether `ssh` leaves a stand-in plugin that never ends by itself, standing
   for the Session Manager plugin a firewall holds.
   */
  readonly pluginNeverEnds?: boolean;
  /**
   Whether a `describe-images --image-ids` call is kept back until the case
   releases it, after `create-image` made its record.
   */
  readonly imageWaitHeld?: boolean;
};

/**
 The scenario a case writes.
 */
export type AwsWorld = {
  /**
   Folder standing for an AWS guest's files, for the cases that run commands
   in a pretend guest (`../gcloud/fixture.gcloud-guest-files.ts`); absent runs
   them on this computer as the stand-in always did.
   */
  readonly guestFolder?: string;
  readonly regions: Readonly<Record<string, WorldRegion>>;
  /**
   How every call fails when the sign-in is missing or has ended.
   */
  readonly signIn?: {
    readonly message: string;
    readonly status: number;
  };
  readonly pricingRefuses?: string;
  /**
   Error words the question for every region's instance types ends with.
   */
  readonly typesRefuses?: string;
  readonly machines?: MachineWorld;
};

/**
 Writes the world for one case.

 @param sandbox - sandbox whose state directory holds it

 @param world - the case's world

 @returns the state directory

 @example
 ```ts
 const state = await prepareAwsWorld({ sandbox, world: { regions: {} } });
 ```
 */
export async function prepareAwsWorld({
  sandbox,
  world,
}: {
  readonly sandbox: Sandbox;
  readonly world: AwsWorld;
},): Promise<string> {
  /**
   State directory of this case.
   */
  const state = join(
    sandbox.state,
    'aws',
  );
  await mkdir(
    state,
    { recursive: true, },
  );
  await writeFile(
    join(
      state,
      'world.json',
    ),
    JSON.stringify(world,),
  );
  return state;
}

/**
 The environment a case's `mvm` needs to reach the stand-in.

 @param state - state directory

 @returns the variables

 @example
 ```ts
 const env = awsEnv({ state });
 ```
 */
export function awsEnv({ state, }: { readonly state: string; },): Readonly<Record<string, string>> {
  return {
    MVM_AWS_COMMAND: JSON.stringify([
      STAND_IN_RUNTIME,
      join(
        import.meta.dirname,
        'fixture.aws-cli-stand-in.ts',
      ),
    ],),
    MVM_FAKE_AWS_DIR: state,
    ...standInPauseEnvironment(),
  };
}

/**
 What the stand-in recorded of one call.
 */
export type RecordedCall = {
  readonly args: readonly string[];
  /**
   Value of `AWS_MAX_ATTEMPTS` the call was given, empty when none.
   */
  readonly attempts: string;
};

/**
 Whether a parsed value is a recorded call.

 @param value - parsed JSON value

 @returns whether it holds the words and the attempts
 */
function isRecordedCall(value: unknown,): value is RecordedCall {
  return isRecord(value,) && Array.isArray(value.args,)
    && ((typeof value.attempts) === 'string');
}

/**
 Every call the stand-in recorded, oldest first.

 @param state - state directory

 @returns each call

 @example
 ```ts
 const records = await awsCallRecords({ state });
 ```
 */
export async function awsCallRecords({ state, }: { readonly state: string; },): Promise<readonly RecordedCall[]> {
  try {
    return (await readFile(
      join(
        state,
        'calls.jsonl',
      ),
      'utf8',
    )).split('\n',)
      .filter(function notEmpty(line,) {
        return line !== '';
      },)
      .map(function parseCall(line,) {
        /**
         Parsed call record.
         */
        const parsed: unknown = JSON.parse(line,);
        if (!isRecordedCall(parsed,))
          throw new Error(`the stand-in wrote a call record this helper cannot read: ${line}`,);
        return parsed;
      },);
  }
  catch (error) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return [];
    throw error;
  }
}

/**
 The words of every call the stand-in recorded, oldest first.

 @param state - state directory

 @returns one argument list per call

 @example
 ```ts
 const calls = await awsCalls({ state });
 ```
 */
export async function awsCalls({ state, }: { readonly state: string; },): Promise<readonly (readonly string[])[]> {
  return (await awsCallRecords({ state, },)).map(function wordsOf(call,) {
    return call.args;
  },);
}
