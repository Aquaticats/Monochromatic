/**
 One case's sandbox, stand-in world, local Amazon server and stand-in `aws`, for
 the tests of how a read goes.

 @module
 */

import {
  mkdir,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  createSandbox,
  runCli,
  type CliResult,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import {
  startAwsDirectServer,
  writeAwsDirectCommand,
  type DirectServer,
  type DirectServerOverride,
} from './fixture.aws-direct-server.ts';
import {
  awsCalls,
  prepareAwsWorld,
  type AwsWorld,
} from './fixture.aws-world.ts';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';

//region World

/**
 Both quota codes at one value.

 @param vcpus - value

 @returns the quotas

 @example
 ```ts
 bothQuotas(32); // { 'L-1216C47A': 32, 'L-34B43A08': 32 }
 ```
 */
export function bothQuotas(vcpus: number,): Readonly<Record<string, number>> {
  return {
    'L-1216C47A': vcpus,
    'L-34B43A08': vcpus,
  };
}

/**
 One region with a type, both limits, a spot price and an on-demand price.
 */
export const WORLD: AwsWorld = {
  regions: {
    'us-east-1': {
      onDemand: {
        'm7i.xlarge': '0.2016000000',
      },
      quotas: bothQuotas(32,),
      spot: [{
        type: 'm7i.xlarge',
        usd: '0.0800',
        zone: 'us-east-1a',
      },],
      types: [{
        memoryMiB: 16_384,
        name: 'm7i.xlarge',
        vcpus: 4,
      },],
    },
  },
};

/**
 The one call `aws` is started for when every read goes over HTTPS: the keys.
 */
export const CREDENTIAL_CALL: readonly string[] = [
  'configure',
  'export-credentials',
  '--profile',
  'mvm',
];

//endregion World

//region Case

/**
 One case's sandbox, world state, local server and stand-in `aws`.

 @param options - failure of the credential call, an answer override, and whether
 the stand-in `aws` is replaced by `MVM_AWS_COMMAND`

 @returns the case

 @example
 ```ts
 await using testCase = await directCase();
 ```
 */
export async function directCase(options: {
  readonly answerOverride?: DirectServerOverride;
  readonly commandIsStandIn?: boolean;
  readonly credentialsFailure?: {
    readonly said: string;
    readonly status: number;
  };
} = {},): Promise<AsyncDisposable & {
  readonly dataDir: string;
  readonly mvm: (
    args: readonly string[],
    env?: Readonly<Record<string, string>>,
  ) => Promise<CliResult>;
  readonly programs: () => Promise<readonly (readonly string[])[]>;
  readonly sandbox: Sandbox;
  readonly server: DirectServer;
  readonly state: string;
}> {
  /**
   Disposable home and stand-ins.
   */
  const sandbox = await createSandbox({},);
  /**
   State directory of the stand-in world and program record.
   */
  const state = await prepareAwsWorld({
    sandbox,
    world: WORLD,
  },);
  /**
   Local Amazon server.
   */
  const server = await startAwsDirectServer({
    ...((options.answerOverride === undefined) ? {} : { override: options.answerOverride, }),
    state,
    world: WORLD,
  },);
  /**
   Folder of the kept answers.
   */
  const dataDir = join(
    sandbox.home,
    'aws-data',
  );
  await mkdir(
    dataDir,
    { recursive: true, },
  );
  /**
   Recorded programs of the stand-in `aws`, oldest first.
   */
  const programs: () => Promise<readonly (readonly string[])[]> = options.commandIsStandIn === true
    ? async function recordedByStandIn(): Promise<readonly (readonly string[])[]> {
      return await awsCalls({ state, },);
    }
    : await writeAwsDirectCommand({
      ...((options.credentialsFailure === undefined) ? {} : { credentialsFailure: options.credentialsFailure, }),
      sandbox,
      state,
    },);
  return {
    dataDir,
    mvm: async function mvm(
      args,
      env = {},
    ): Promise<CliResult> {
      return await runCli({
        args,
        backendWords: [
          '--backend',
          'aws',
        ],
        env: {
          ...((options.commandIsStandIn === true)
            ? {
              MVM_AWS_COMMAND: JSON.stringify([
                STAND_IN_RUNTIME,
                join(
                  import.meta.dirname,
                  'fixture.aws-cli-stand-in.ts',
                ),
              ],),
            }
            : {}),
          MVM_AWS_API_URL: server.apiUrl,
          MVM_AWS_DATA_DIR: dataDir,
          MVM_FAKE_AWS_DIR: state,
          ...env,
        },
        sandbox,
      },);
    },
    programs,
    sandbox,
    server,
    state,
    async [Symbol.asyncDispose](): Promise<void> {
      await server[Symbol.asyncDispose]();
      await sandbox[Symbol.asyncDispose]();
    },
  };
}

//endregion Case
