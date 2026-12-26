/**
 How a read goes: over HTTPS when the direct path serves it, through the `aws`
 program with one line saying why when it cannot, and never through the program
 after a refusal of Amazon's. The kept files keep their form across the change.

 Everything runs through the built `mvm` against the local Amazon server and the
 stand-in `aws`; no account is asked anything.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  AWS_OWN_PROFILE,
  keptOffersPath,
  readKeptOffers,
} from '../../../dist/final/node/index.mjs';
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
  type DirectServerRequest,
} from './fixture.aws-direct-server.ts';
import {
  awsCalls,
  prepareAwsWorld,
  type AwsWorld,
} from './fixture.aws-world.ts';
import { it, } from '../../fixture.test-limits.ts';

//region World

/**
 Both quota codes at one value.

 @param vcpus - value

 @returns the quotas
 */
function bothQuotas(vcpus: number,): Readonly<Record<string, number>> {
  return {
    'L-1216C47A': vcpus,
    'L-34B43A08': vcpus,
  };
}

/**
 One region with a type, both limits, a spot price and an on-demand price.
 */
const WORLD: AwsWorld = {
  regions: {
    'us-east-1': {
      onDemand: { 'm7i.xlarge': '0.2016000000', },
      quotas: bothQuotas(32,),
      spot: [{ type: 'm7i.xlarge', usd: '0.0800', zone: 'us-east-1a', },],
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
const CREDENTIAL_CALL: readonly string[] = [
  'configure',
  'export-credentials',
  '--profile',
  'mvm',
];

//endregion World

//region Helpers

/**
 One case's sandbox, world state, local server and stand-in `aws`.

 @param options - failure of the credential call, an answer override, and whether
 the stand-in `aws` is replaced by `MVM_AWS_COMMAND`

 @returns the case
 */
async function directCase(options: {
  readonly answerOverride?: (request: DirectServerRequest,) => {
    readonly body: string;
    readonly headers?: Readonly<Record<string, string>>;
    readonly status?: number;
  } | undefined;
  readonly commandIsStandIn?: boolean;
  readonly credentialsFailure?: {
    readonly said: string;
    readonly status: number;
  };
} = {},): Promise<AsyncDisposable & {
  readonly dataDir: string;
  readonly mvm: (args: readonly string[], env?: Readonly<Record<string, string>>,) => Promise<CliResult>;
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
    ) {
      return await runCli({
        args,
        backendWords: ['--backend', 'aws',],
        env: {
          ...((options.commandIsStandIn === true)
            ? { MVM_AWS_COMMAND: JSON.stringify([process.execPath, join(import.meta.dirname, 'fixture.aws-cli-stand-in.ts',),]), }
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

//endregion Helpers

await describe({
  name: 'how an Amazon read goes',
  concurrency: 1,
  children: [
    //region Falling back to the program

    it({
      name: 'a call the direct path does not know falls back to aws with one line saying why',
      fn: async () => {
        await using testCase = await directCase();
        /**
         What `leftovers` answered.
         */
        const result = await testCase.mvm(['leftovers',],);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toContain('the Amazon read ec2 describe-security-groups in us-east-1 cannot go over HTTPS (the direct Amazon path does not know this call), so aws runs it',);
        expect(result.stderr,).toContain('the Amazon read ec2 describe-images in us-east-1 cannot go over HTTPS (the direct Amazon path does not know this call), so aws runs it',);
        expect((await testCase.programs()).some(function isCall(args,) {
          return (args[0] === 'ec2') && (args[1] === 'describe-security-groups');
        },),).toBe(true,);
        expect(testCase.server.requests.some(function isCall(request,) {
          return request.action === 'DescribeSecurityGroups';
        },),).toBe(false,);
      },
    },),

    it({
      name: 'an answer the direct path cannot read falls back to aws with one line saying why',
      fn: async () => {
        await using testCase = await directCase({
          answerOverride: function unreadable(request,) {
            return (request.action === 'DescribeRegions')
              ? {
                body: 'not an XML answer',
                headers: { 'content-type': 'text/xml', },
              }
              : undefined;
          },
        },);
        /**
         What `list` answered.
         */
        const result = await testCase.mvm(['list',],);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toContain('the Amazon read ec2 describe-regions in us-east-1 cannot go over HTTPS (aws ec2 describe-regions in us-east-1 printed something that is not XML), so aws runs it',);
        /**
         Programs started.
         */
        const programs = await testCase.programs();
        expect(programs,).toHaveLength(2,);
        expect(programs[0],).toEqual(CREDENTIAL_CALL,);
        expect(programs[1]?.slice(
          0,
          2,
        ),).toEqual(['ec2', 'describe-regions',],);
      },
    },),

    it({
      name: 'no keys from the direct way fall back to aws with one line saying why',
      fn: async () => {
        await using testCase = await directCase({
          credentialsFailure: {
            said: 'some credential failure',
            status: 255,
          },
        },);
        /**
         What `list` answered.
         */
        const result = await testCase.mvm(['list',],);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toContain('the Amazon read ec2 describe-regions in us-east-1 cannot go over HTTPS (aws configure export-credentials exited 255: some credential failure',);
        /**
         Programs started.
         */
        const programs = await testCase.programs();
        expect(programs[0],).toEqual(CREDENTIAL_CALL,);
        expect(programs[1]?.slice(
          0,
          2,
        ),).toEqual(['ec2', 'describe-regions',],);
      },
    },),

    //endregion Falling back to the program

    //region A refusal is the answer

    it({
      name: 'a refusal of Amazon\'s is thrown as today and not asked again through aws',
      fn: async () => {
        await using testCase = await directCase({
          answerOverride: function refused(request,) {
            return (request.action === 'DescribeRegions')
              ? {
                body: '<?xml version="1.0" encoding="UTF-8"?><Response><Errors><Error><Code>InvalidGroup.Duplicate</Code><Message>already there</Message></Error></Errors></Response>',
                headers: { 'content-type': 'text/xml', },
                status: 403,
              }
              : undefined;
          },
        },);
        /**
         What `list` ended with.
         */
        const result = await testCase.mvm(['list',],);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('(InvalidGroup.Duplicate)',);
        expect(result.stderr,).not.toContain('cannot go over HTTPS',);
        expect(await testCase.programs(),).toEqual([CREDENTIAL_CALL,],);
      },
    },),

    it({
      name: 'a sign-in that ended reads as today and is not asked again through aws',
      fn: async () => {
        await using testCase = await directCase({
          answerOverride: function ended(request,) {
            return (request.action === 'DescribeRegions')
              ? {
                body: '<?xml version="1.0" encoding="UTF-8"?><Response><Errors><Error><Code>InvalidClientTokenId</Code><Message>the token is no good</Message></Error></Errors></Response>',
                headers: { 'content-type': 'text/xml', },
                status: 403,
              }
              : undefined;
          },
        },);
        /**
         What `list` ended with.
         */
        const result = await testCase.mvm(['list',],);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('the AWS sign-in has ended: type `aws sso login --profile mvm`',);
        expect(result.stderr,).not.toContain('cannot go over HTTPS',);
        expect(await testCase.programs(),).toEqual([CREDENTIAL_CALL,],);
      },
    },),

    //endregion A refusal is the answer

    //region MVM_AWS_COMMAND

    it({
      name: 'with MVM_AWS_COMMAND set every read goes through that command and nothing is asked over HTTPS',
      fn: async () => {
        await using testCase = await directCase({ commandIsStandIn: true, },);
        /**
         What `list` answered.
         */
        const result = await testCase.mvm(['list',],);
        expect(result.exitCode,).toBe(0,);
        expect(testCase.server.requests,).toEqual([],);
        /**
         Calls the command answered.
         */
        const calls = await testCase.programs();
        expect(calls.some(function isRegions(args,) {
          return (args[0] === 'ec2') && (args[1] === 'describe-regions');
        },),).toBe(true,);
        expect(calls.some(function isInstances(args,) {
          return (args[0] === 'ec2') && (args[1] === 'describe-instances');
        },),).toBe(true,);
        expect(calls.some(function isCredentials(args,) {
          return (args[0] === 'configure') && (args[1] === 'export-credentials');
        },),).toBe(false,);
      },
    },),

    //endregion MVM_AWS_COMMAND

    //region The kept files keep their form

    it({
      name: 'a kept file written before this change is read, and the file this change writes keeps the old form',
      fn: async () => {
        await using testCase = await directCase();
        /**
         Moment the kept answers name.
         */
        const readAt = new Date()
          .toISOString();
        /**
         Kept file in the shape and spelling written before this change.
         */
        const oldForm = {
          instanceTypes: {
            readAt,
            types: [{
              architectures: ['x86_64',],
              burstable: false,
              memoryGiB: 16,
              name: 'm7i.xlarge',
              usageClasses: ['on-demand', 'spot',],
              vcpus: 4,
              virtualization: ['hvm',],
            },],
          },
          onDemandPrices: {
            'us-east-1': {
              prices: [{ instanceType: 'm7i.xlarge', usdPerHour: 0.2016, },],
              readAt,
            },
          },
          quotas: {
            'us-east-1': {
              onDemand: 32,
              readAt,
              spot: 32,
            },
          },
          spotPrices: {
            'us-east-1': {
              asked: ['m7i.xlarge',],
              prices: [{
                instanceType: 'm7i.xlarge',
                since: '2026-12-25T05:00:00+00:00',
                usdPerHour: 0.08,
                zone: 'us-east-1a',
              },],
              readAt,
            },
          },
        };
        /**
         Path of the kept file.
         */
        const path = keptOffersPath({
          dir: testCase.dataDir,
          profile: AWS_OWN_PROFILE,
        },);
        await writeFile(
          path,
          JSON.stringify(oldForm,),
          'utf8',
        );
        /**
         What `sizes` answered from the old kept file.
         */
        const fromKept = await testCase.mvm(['sizes',],);
        expect(fromKept.exitCode,).toBe(0,);
        expect(fromKept.stdout,).toContain('m7i.xlarge',);
        expect(testCase.server.requests.map(function actionOf(request,) {
          return request.action;
        },),).toEqual(['DescribeRegions',],);
        // A kept spot price whose time used the direct XML spelling is read too.
        /**
         Old kept file with the other time spelling.
         */
        const otherSpelling = {
          ...oldForm,
          spotPrices: {
            'us-east-1': {
              asked: ['m7i.xlarge',],
              prices: [{
                instanceType: 'm7i.xlarge',
                since: '2026-12-25T05:00:00.000Z',
                usdPerHour: 0.08,
                zone: 'us-east-1a',
              },],
              readAt,
            },
          },
        };
        await writeFile(
          path,
          JSON.stringify(otherSpelling,),
          'utf8',
        );
        /**
         What the reader makes of the file holding the direct spelling.
         */
        const keptWithOtherSpelling = await readKeptOffers(path,);
        expect(keptWithOtherSpelling.spotPrices?.['us-east-1']?.prices[0]?.since,).toBe('2026-12-25T05:00:00.000Z',);
        // A cold listing writes the kept file in the form the old code reads.
        /**
         Fresh folder for cold kept files.
         */
        const coldDir = join(
          testCase.sandbox.home,
          'aws-cold-data',
        );
        await mkdir(
          coldDir,
          { recursive: true, },
        );
        /**
         What a cold `sizes` answered.
         */
        const cold = await testCase.mvm(
          ['sizes',],
          { MVM_AWS_DATA_DIR: coldDir, },
        );
        expect(cold.exitCode,).toBe(0,);
        /**
         Kept file the cold listing wrote.
         */
        const written = await readKeptOffers(keptOffersPath({
          dir: coldDir,
          profile: AWS_OWN_PROFILE,
        },),);
        expect(written.instanceTypes?.types[0]?.name,).toBe('m7i.xlarge',);
        expect(written.quotas?.['us-east-1']?.spot,).toBe(32,);
        expect(written.spotPrices?.['us-east-1']?.prices[0]?.since.endsWith('+00:00',),).toBe(true,);
        expect(written.onDemandPrices?.['us-east-1']?.prices[0]?.instanceType,).toBe('m7i.xlarge',);
      },
    },),

    //endregion The kept files keep their form
  ],
},);
