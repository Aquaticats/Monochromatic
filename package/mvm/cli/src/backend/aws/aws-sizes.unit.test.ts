/**
 What `mvm --backend aws sizes` prints, asks and refuses, shown against
 `fixture.aws-cli-stand-in.ts`: no account is asked anything.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  setTimeout as delay,
  setImmediate as eventLoopTurn,
} from 'node:timers/promises';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  AWS_CALL_ATTEMPTS,
  createCallLine,
  maskAwsText,
  QUOTED_END_CHARACTERS,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
  type CliResult,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import { releaseStandIns, } from '../../fixture.stand-in-hold.ts';
import {
  boundLongEnough,
  it,
  LAST_RESORT_MS,
} from '../../fixture.test-limits.ts';
import {
  awsCallRecords,
  awsCalls,
  awsEnv,
  prepareAwsWorld,
  type AwsWorld,
  type WorldRegion,
  type WorldType,
} from './fixture.aws-world.ts';

//region World

/** Deadline of the first run of the case about a call that passes it; doubled until the other calls meet it. */
const FIRST_CALL_DEADLINE_MS = 5_000;
const SPOT_CODE = 'L-34B43A08';
const ON_DEMAND_CODE = 'L-1216C47A';

/**
 Both quotas at one value.

 @param vcpus - value

 @returns the quotas
 */
function bothQuotas(vcpus: number,): Readonly<Record<string, number>> {
  return {
    [ON_DEMAND_CODE]: vcpus,
    [SPOT_CODE]: vcpus,
  };
}

const PLAIN: WorldType = { memoryMiB: 16_384, name: 'm7i.xlarge', vcpus: 4, };
const BIG: WorldType = { memoryMiB: 32_768, name: 'm7i.2xlarge', vcpus: 8, };
/** Kinds a request must not get, each cheaper than every kind it may get. */
const LEFT_OUT: readonly WorldType[] = [
  { burstable: true, memoryMiB: 16_384, name: 't3.xlarge', vcpus: 4, },
  { memoryMiB: 16_384, name: 'm7i-flex.xlarge', vcpus: 4, },
  { architectures: ['arm64',], memoryMiB: 16_384, name: 'm7g.xlarge', vcpus: 4, },
  { memoryMiB: 16_384, name: 'g6.xlarge', vcpus: 4, },
  { memoryMiB: 16_384, name: 'm1.xlarge', vcpus: 4, virtualization: ['paravirtual',], },
];

const EAST: WorldRegion = {
  onDemand: { 'm7i.2xlarge': '0.4032000000', 'm7i.xlarge': '0.2016000000', },
  quotas: bothQuotas(32,),
  spot: [
    // The older record of the zone is cheaper and no longer in effect.
    { since: '2026-12-24T01:00:00+00:00', type: 'm7i.xlarge', usd: '0.0100', zone: 'us-east-1a', },
    { since: '2026-12-25T01:00:00+00:00', type: 'm7i.xlarge', usd: '0.0900', zone: 'us-east-1a', },
    { type: 'm7i.xlarge', usd: '0.0800', zone: 'us-east-1b', },
    { type: 'm7i.2xlarge', usd: '0.1600', zone: 'us-east-1a', },
    ...LEFT_OUT.map(function cheap(type,) {
      return { type: type.name, usd: '0.0010', zone: 'us-east-1a', };
    },),
  ],
  types: [
    PLAIN,
    BIG,
    ...LEFT_OUT,
  ],
};

const WEST: WorldRegion = {
  onDemand: { 'm7i.xlarge': '0.1900000000', },
  quotas: bothQuotas(32,),
  spot: [{ type: 'm7i.xlarge', usd: '0.0700', zone: 'eu-west-1a', },],
  types: [PLAIN,],
};

const WORLD: AwsWorld = { regions: { 'eu-west-1': WEST, 'us-east-1': EAST, }, };

//endregion World

//region Helpers

/**
 One case's sandbox and state, and the way to run its `mvm`.

 @param world - scenario

 @returns the case
 */
async function awsCase(world: AwsWorld,): Promise<AsyncDisposable & {
  readonly sandbox: Sandbox;
  readonly state: string;
  readonly calls: () => Promise<readonly (readonly string[])[]>;
  readonly mvm: (args: readonly string[], env?: Readonly<Record<string, string>>,) => Promise<CliResult>;
}> {
  const sandbox = await createSandbox({},);
  const state = await prepareAwsWorld({ sandbox, world, },);
  return {
    calls: async function calls() {
      return await awsCalls({ state, },);
    },
    mvm: async function mvm(
      args,
      env = {},
    ) {
      return await runCli({
        args,
        backendWords: ['--backend', 'aws',],
        env: { ...awsEnv({ state, },), ...env, },
        sandbox,
      },);
    },
    sandbox,
    state,
    async [Symbol.asyncDispose]() {
      await sandbox[Symbol.asyncDispose]();
    },
  };
}

/**
 The rows of a listing: the lines that name a type and a market.

 @param stdout - what `sizes` printed

 @returns type, market and region of each row, in order
 */
function rowsOf(stdout: string,): readonly string[] {
  return stdout.split('\n',)
    .filter(function isRow(line,) {
      return line.startsWith('* ',) || line.startsWith('  ',);
    },)
    .map(function head(line,) {
      return line.slice(
        2,
        line.indexOf(' (',),
      );
    },);
}

/**
 The service and operation of a call, with its region.

 @param call - argument list

 @returns the words
 */
function namedCall(call: readonly string[],): string {
  return `${call[0] ?? ''} ${call[1] ?? ''} ${call[call.indexOf('--region',) + 1] ?? ''}`;
}

/**
 Standard error without the lines the logger writes about its own file.

 @param stderr - standard error

 @returns the other lines
 */
function said(stderr: string,): readonly string[] {
  return stderr.split('\n',)
    .filter(function isMvm(line,) {
      return (line !== '') && (!line.startsWith('logger ',));
    },);
}

/** Made up, in the shape of an ARN the refusals of Amazon's carry. */
const ACCOUNT = ['1234', '56789012',].join('',);
const KEY_ID = ['AKIA', 'IOSFODNN7EXAMPLE',].join('',);
const REFUSAL = `An error occurred (UnauthorizedOperation) when calling the ListServiceQuotas operation (reached max retries: 0): User: arn:aws:sts::${ACCOUNT}:assumed-role/AWSReservedSSO_mvm/someone@example.com in account ${ACCOUNT}. with key ${KEY_ID} on arn:aws:iam::${ACCOUNT}:user/a-persons-name is not authorized. Encoded authorization failure message: abcDEF123+/xyz=`;

//endregion Helpers

await describe({
  name: 'mvm --backend aws sizes',
  children: [
    //region Listing

    it({
      name: 'lists offers of every enabled region cheapest first, leaving out kinds a request may not get',
      fn: async () => {
        await using made = await awsCase(WORLD,);
        const result = await made.mvm(['sizes',],);
        expect(result.exitCode,).toBe(0,);
        expect(rowsOf(result.stdout,),).toEqual([
          'm7i.xlarge spot in eu-west-1',
          'm7i.xlarge spot in us-east-1',
          'm7i.2xlarge spot in us-east-1',
          'm7i.xlarge on-demand in eu-west-1',
        ],);
      },
    },),
    it({
      name: 'marks the cheapest row and says each price, its source, zone and day',
      fn: async () => {
        await using made = await awsCase(WORLD,);
        const result = await made.mvm(['sizes',],);
        const lines = result.stdout.split('\n',);
        expect(lines[0],).toContain('on AWS in eu-west-1, us-east-1, 6 offers fit the default\'s floors of at least 4 vCPUs and at least 8 GiB of memory',);
        const first = lines[1] ?? '';
        expect(first.startsWith('* m7i.xlarge spot in eu-west-1 (4 vCPUs, 16 GiB): 0.07 USD per hour in zone eu-west-1a, from Amazon\'s spot price history read on ',),).toBe(true,);
        expect(first.endsWith(', excluding tax, disk and public address  <- the one a create would take',),).toBe(true,);
        expect(lines[2],).toContain('0.08 USD per hour in zone us-east-1b',);
        expect(lines[4],).toContain('0.19 USD per hour, from the AWS price list read on ',);
        expect(lines[5],).toBe('Amazon\'s limit for Standard instance types is 32 vCPUs for spot and 32 for on-demand in eu-west-1, us-east-1; what already runs there is not subtracted',);
      },
    },),
    it({
      name: 'offers only Arm types to an arm64 image',
      fn: async () => {
        await using made = await awsCase(WORLD,);
        const result = await made.mvm(['sizes', '--image', 'ubuntu-2404-lts-arm64',],);
        expect(rowsOf(result.stdout,),).toEqual([
          'm7g.xlarge spot in us-east-1',
          'm7g.xlarge on-demand in us-east-1',
        ],);
        expect(result.stdout,).toContain('no on-demand price was read for it in the AWS price list read on',);
      },
    },),
    it({
      name: 'searches the regions --location names, and refuses one the account does not have',
      fn: async () => {
        await using made = await awsCase(WORLD,);
        const narrowed = await made.mvm(['sizes', '--location', 'us-east-1,us-east-1',],);
        expect(narrowed.stdout,).not.toContain('eu-west-1',);
        expect(rowsOf(narrowed.stdout,),).toEqual([
          'm7i.xlarge spot in us-east-1',
          'm7i.2xlarge spot in us-east-1',
          'm7i.xlarge on-demand in us-east-1',
          'm7i.2xlarge on-demand in us-east-1',
        ],);
        const calls = await made.calls();
        expect(calls.map(namedCall,).filter(function west(call,) {
          return call.endsWith('eu-west-1',);
        },),).toEqual([],);
        const unknown = await made.mvm(['sizes', '--location', 'mars-1',],);
        expect(unknown.exitCode,).toBe(1,);
        expect(said(unknown.stderr,),).toEqual([
          'mvm: no AWS region enabled for this account is named "mars-1"; the enabled ones are eu-west-1, us-east-1',
        ],);
      },
    },),
    it({
      name: 'takes a type named outright, flex or not, and refuses it beside a floor',
      fn: async () => {
        await using made = await awsCase(WORLD,);
        const named = await made.mvm(['sizes', '--server-type', 'm7i-flex.xlarge',],);
        expect(rowsOf(named.stdout,),).toEqual(['m7i-flex.xlarge spot in us-east-1', 'm7i-flex.xlarge on-demand in us-east-1',],);
        const byVariable = await made.mvm(['sizes',], { MVM_AWS_INSTANCE_TYPE: 'm7i.2xlarge', },);
        expect(rowsOf(byVariable.stdout,),).toEqual(['m7i.2xlarge spot in us-east-1', 'm7i.2xlarge on-demand in us-east-1',],);
        const both = await made.mvm(['sizes', '--server-type', 'm7i.xlarge', '--vcpus', '2',],);
        expect(both.exitCode,).toBe(1,);
        expect(both.stderr,).toContain('a size is named two ways at once',);
      },
    },),
    it({
      name: 'says when nothing a request may get meets it, whatever the limits',
      fn: async () => {
        await using made = await awsCase(WORLD,);
        const result = await made.mvm(['sizes', '--memory', '4096',],);
        expect(result.exitCode,).toBe(1,);
        expect(said(result.stderr,),).toEqual([
          'mvm: nothing a request may get at AWS in eu-west-1, us-east-1 meets at least 4096 GiB of memory on X86_64; name a type outright with --server-type or MVM_AWS_INSTANCE_TYPE',
        ],);
      },
    },),

    //endregion Listing

    //region Calls

    it({
      name: 'asks a fixed set of calls, and reads the types and price lists once a day',
      fn: async () => {
        await using made = await awsCase(WORLD,);
        await made.mvm(['sizes',],);
        const first = (await made.calls()).map(namedCall,);
        expect(first[0],).toBe('ec2 describe-regions us-east-1',);
        expect(first.toSorted(),).toEqual([
          'ec2 describe-instance-types us-east-1',
          'ec2 describe-regions us-east-1',
          'ec2 describe-spot-price-history eu-west-1',
          'ec2 describe-spot-price-history us-east-1',
          'pricing get-products us-east-1',
          'pricing get-products us-east-1',
          'service-quotas list-service-quotas eu-west-1',
          'service-quotas list-service-quotas eu-west-1',
          'service-quotas list-service-quotas us-east-1',
          'service-quotas list-service-quotas us-east-1',
        ],);
        await made.mvm(['sizes',],);
        const second = (await made.calls()).slice(first.length,)
          .map(namedCall,);
        expect(second.toSorted(),).toEqual(first.filter(function askedEveryTime(call,) {
          return !(call.startsWith('pricing',) || call.startsWith('ec2 describe-instance-types',));
        },)
          .toSorted(),);
      },
    },),
    it({
      name: 'asks each quota by its code, and spot prices only for the types the spot limit allows',
      fn: async () => {
        await using made = await awsCase({ regions: { 'us-east-1': { ...EAST, quotas: bothQuotas(5,), }, }, },);
        await made.mvm(['sizes',],);
        const calls = await made.calls();
        expect(calls.filter(function quota(call,) {
          return call[1] === 'list-service-quotas';
        },)
          .map(function code(call,) {
            return call[call.indexOf('--quota-code',) + 1] ?? '';
          },)
          .toSorted(),).toEqual([ON_DEMAND_CODE, SPOT_CODE,].toSorted(),);
        const spot = calls.find(function isSpot(call,) {
          return call[1] === 'describe-spot-price-history';
        },) ?? [];
        expect(spot.slice(spot.indexOf('--instance-types',) + 1, spot.indexOf('--region',),),).toEqual([PLAIN.name,],);
      },
    },),
    it({
      name: 'lists a type that only another region than the one asked for types offers',
      fn: async () => {
        const own: WorldType = { memoryMiB: 8_192, name: 'c7i.xlarge', vcpus: 4, };
        await using made = await awsCase({
          regions: {
            'eu-west-1': { ...WEST, spot: [{ type: own.name, usd: '0.0001', zone: 'eu-west-1a', },], types: [own,], },
            'us-east-1': EAST,
          },
        },);
        const result = await made.mvm(['sizes',],);
        expect(rowsOf(result.stdout,)[0],).toBe('c7i.xlarge spot in eu-west-1',);
      },
    },),
    it({
      name: 'offers no spot machine of a type the spot price history names no price for',
      fn: async () => {
        await using made = await awsCase({
          regions: {
            'eu-west-1': {
              ...WEST,
              onDemand: { 'm7i.2xlarge': '0.3800000000', 'm7i.xlarge': '0.1900000000', },
              types: [PLAIN, BIG,],
            },
          },
        },);
        const result = await made.mvm(['sizes',],);
        expect(rowsOf(result.stdout,),).toEqual([
          'm7i.xlarge spot in eu-west-1',
          'm7i.xlarge on-demand in eu-west-1',
          'm7i.2xlarge on-demand in eu-west-1',
        ],);
      },
    },),
    it({
      name: 'uses kept instance types a day old when they cannot be read anew',
      fn: async () => {
        await using made = await awsCase({ regions: { 'eu-west-1': WEST, }, typesRefuses: REFUSAL, },);
        const lists = join(made.sandbox.home, 'lists',);
        await mkdir(lists, { recursive: true, },);
        await writeFile(
          join(lists, 'aws-ec2-instance-types.json',),
          JSON.stringify({
            entries: [{
              architectures: ['x86_64',],
              burstable: false,
              memoryGiB: 16,
              name: PLAIN.name,
              usageClasses: ['on-demand', 'spot',],
              vcpus: PLAIN.vcpus,
              virtualization: ['hvm',],
            },],
            readOn: '2026-12-01',
            savedAt: '2026-12-01T00:00:00.000Z',
            source: 'aws ec2 describe-instance-types --include-unsupported-in-region',
            version: 1,
          },),
        );
        const result = await made.mvm(['sizes',], { MVM_PRICE_LISTS_DIR: lists, },);
        expect(result.exitCode,).toBe(0,);
        expect(rowsOf(result.stdout,)[0],).toBe('m7i.xlarge spot in eu-west-1',);
      },
    },),
    it({
      name: 'fails, masked, when the instance types cannot be read and none are kept',
      fn: async () => {
        await using made = await awsCase({ regions: { 'eu-west-1': WEST, }, typesRefuses: REFUSAL, },);
        const result = await made.mvm(['sizes',],);
        expect(result.exitCode,).toBe(1,);
        expect(result.stdout,).toBe('',);
        expect(result.stderr,).toContain('mvm: aws ec2 describe-instance-types in us-east-1 exited 254',);
        expect(result.stderr,).not.toContain(ACCOUNT,);
      },
    },),
    it({
      name: 'says what to type when the sign-in ends at the question for instance types',
      fn: async () => {
        await using made = await awsCase({
          regions: { 'eu-west-1': WEST, },
          typesRefuses: 'An error occurred (RequestExpired) when calling the DescribeInstanceTypes operation (reached max retries: 0): Request has expired.',
        },);
        const result = await made.mvm(['sizes',],);
        expect(result.exitCode,).toBe(1,);
        expect(said(result.stderr,),).toEqual(['mvm: the AWS sign-in has ended: type `aws sso login`',],);
      },
    },),
    it({
      name: 'keeps no instance types when none are named',
      fn: async () => {
        await using made = await awsCase({ regions: { 'eu-west-1': { ...WEST, types: [], }, }, },);
        const result = await made.mvm(['sizes',],);
        expect(said(result.stderr,),).toEqual(['mvm: aws ec2 describe-instance-types named no instance type',],);
        await made.mvm(['sizes',],);
        expect((await made.calls()).filter(function typesAsked(call,) {
          return call[1] === 'describe-instance-types';
        },).length,).toBe(2,);
      },
    },),
    it({
      name: 'names a call that passed its deadline as such, and leaves out only its region',
      fn: async () => {
        await boundLongEnough({
          firstBoundMs: FIRST_CALL_DEADLINE_MS,
          reached: async function underBound(boundMs,) {
            await using made = await awsCase({
              regions: { 'eu-west-1': WEST, 'us-east-1': { ...EAST, held: true, }, },
            },);
            const result = await made.mvm(['sizes',], { MVM_AWS_CALL_DEADLINE_MS: String(boundMs,), },);
            // A bound too short for this computer ends the calls that are answered as well.
            if (!result.stdout.includes('m7i.xlarge spot in eu-west-1',))
              return false;
            expect(result.stdout,).toContain(`left out us-east-1: aws service-quotas list-service-quotas in us-east-1 did not finish before its ${String(boundMs,)}ms deadline; set MVM_AWS_CALL_DEADLINE_MS to give it longer`,);
            return true;
          },
        },);
      },
    },),
    it({
      name: 'reads every region at once: each is asked before any has answered',
      fn: async () => {
        await using made = await awsCase({
          regions: {
            'eu-west-1': { ...WEST, held: true, },
            'us-east-1': { ...EAST, held: true, },
          },
        },);
        const running = made.mvm(['sizes',],);
        const bothAsked = [
          'service-quotas list-service-quotas eu-west-1',
          'service-quotas list-service-quotas us-east-1',
        ];
        const deadline = Date.now() + LAST_RESORT_MS;
        let asked: readonly string[] = [];
        while ((Date.now() < deadline)
          && (!bothAsked.every(function seen(call,) {
            return asked.includes(call,);
          },))) {
          // oxlint-disable-next-line no-await-in-loop -- one pause between looks
          await delay(20,);
          // oxlint-disable-next-line no-await-in-loop -- one look at a time
          asked = (await made.calls()).map(namedCall,);
        }
        await releaseStandIns(made.state,);
        for (const call of bothAsked)
          expect(asked,).toContain(call,);
        expect((await running).exitCode,).toBe(0,);
      },
    },),
    it({
      name: 'asks for the plain Linux on-demand rate of the region, and for spot prices from now on',
      fn: async () => {
        await using made = await awsCase({ regions: { 'eu-west-1': WEST, }, },);
        const before = Date.now();
        await made.mvm(['sizes',],);
        const calls = await made.calls();
        const pricing = calls.find(function isPricing(call,) {
          return call[0] === 'pricing';
        },) ?? [];
        expect(pricing.filter(function isFilter(word,) {
          return word.startsWith('Type=',);
        },),).toEqual([
          'regionCode,Value=eu-west-1',
          'operatingSystem,Value=Linux',
          'operation,Value=RunInstances',
          'tenancy,Value=Shared',
          'preInstalledSw,Value=NA',
          'capacitystatus,Value=Used',
          'marketoption,Value=OnDemand',
        ].map(function filter(tail,) {
          return `Type=TERM_MATCH,Field=${tail}`;
        },),);
        const spot = calls.find(function isSpot(call,) {
          return call[1] === 'describe-spot-price-history';
        },) ?? [];
        const start = Date.parse(spot[spot.indexOf('--start-time',) + 1] ?? '',);
        expect(start,).toBeGreaterThanOrEqual(before,);
        expect(start,).toBeLessThanOrEqual(Date.now(),);
      },
    },),
    it({
      name: 'names the profile of MVM_AWS_PROFILE on every call, and none without it',
      fn: async () => {
        await using made = await awsCase({ regions: { 'eu-west-1': WEST, }, },);
        await made.mvm(['sizes',],);
        expect((await made.calls()).filter(function profiled(call,) {
          return call.includes('--profile',);
        },),).toEqual([],);
        const before = (await made.calls()).length;
        await made.mvm(['sizes',], { MVM_AWS_PROFILE: 'mvm', },);
        const named = (await made.calls()).slice(before,);
        expect(named.every(function profiled(call,) {
          return call[call.indexOf('--profile',) + 1] === 'mvm';
        },),).toBe(true,);
        expect(named.length,).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'lets the CLI try a refused request longer than its three attempts, unless told how long',
      fn: async () => {
        await using made = await awsCase({ regions: { 'eu-west-1': WEST, }, },);
        await made.mvm(['sizes',],);
        async function given(): Promise<ReadonlySet<string>> {
          return new Set((await awsCallRecords({ state: made.state, },)).map(function attempts(call,) {
            return call.attempts;
          },),);
        }
        expect([...await given(),],).toEqual([String(AWS_CALL_ATTEMPTS,),],);
        const ownAttempts = '2';
        await made.mvm(['sizes',], { AWS_MAX_ATTEMPTS: ownAttempts, },);
        expect([...await given(),],).toEqual([String(AWS_CALL_ATTEMPTS,), ownAttempts,],);
      },
    },),
    it({
      name: 'asks the default of a quota the account\'s list does not carry',
      fn: async () => {
        await using made = await awsCase({
          regions: {
            'eu-west-1': { ...WEST, defaultQuotas: { [SPOT_CODE]: 5, }, quotas: { [ON_DEMAND_CODE]: 16, }, },
          },
        },);
        const result = await made.mvm(['sizes',],);
        expect(result.stdout,).toContain('5 vCPUs for spot and 16 for on-demand in eu-west-1',);
        const defaults = (await made.calls()).filter(function isDefault(call,) {
          return call[1] === 'get-aws-default-service-quota';
        },);
        expect(defaults.map(function code(call,) {
          return call[call.indexOf('--quota-code',) + 1];
        },),).toEqual([SPOT_CODE,],);
      },
    },),

    //endregion Calls

    //region Limits

    it({
      name: 'refuses a request above the limit with the limit Amazon named and the largest size that fits',
      fn: async () => {
        await using made = await awsCase({ regions: { 'us-east-1': { ...EAST, quotas: bothQuotas(5,), }, }, },);
        const result = await made.mvm(['sizes', '--vcpus', '8',],);
        expect(result.exitCode,).toBe(1,);
        expect(said(result.stderr,),).toEqual([
          'mvm: nothing at AWS can be made with at least 8 vCPUs: Amazon\'s limit for Standard instance types is 5 vCPUs for spot and 5 for on-demand in us-east-1; the largest size that fits is m7i.xlarge spot in us-east-1 (4 vCPUs, 16 GiB)',
        ],);
      },
    },),
    it({
      name: 'says no size fits when the limit is below every type',
      fn: async () => {
        await using made = await awsCase({ regions: { 'us-east-1': { ...EAST, quotas: bothQuotas(2,), }, }, },);
        const result = await made.mvm(['sizes',],);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('2 vCPUs for spot and 2 for on-demand in us-east-1; no size fits within those limits',);
      },
    },),
    it({
      name: 'offers a size only the way its limit allows, and asks no spot price where spot may use nothing',
      fn: async () => {
        await using made = await awsCase({
          regions: {
            'us-east-1': { ...EAST, quotas: { [ON_DEMAND_CODE]: 16, [SPOT_CODE]: 0, }, },
          },
        },);
        const result = await made.mvm(['sizes', '--vcpus', '8',],);
        expect(rowsOf(result.stdout,),).toEqual(['m7i.2xlarge on-demand in us-east-1',],);
        expect((await made.calls()).map(namedCall,),).not.toContain('ec2 describe-spot-price-history us-east-1',);
        await using spotOnly = await awsCase({
          regions: {
            'us-east-1': { ...EAST, quotas: { [ON_DEMAND_CODE]: 0, [SPOT_CODE]: 16, }, },
          },
        },);
        const spotResult = await spotOnly.mvm(['sizes', '--vcpus', '8',],);
        expect(rowsOf(spotResult.stdout,),).toEqual(['m7i.2xlarge spot in us-east-1',],);
        expect((await spotOnly.calls()).map(namedCall,),).not.toContain('pricing get-products us-east-1',);
      },
    },),
    it({
      name: 'asks nothing more of a region where the account may use nothing, and says so',
      fn: async () => {
        await using made = await awsCase({
          regions: { 'ap-south-1': { quotas: bothQuotas(0,), }, 'eu-west-1': WEST, },
        },);
        const result = await made.mvm(['sizes',],);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('0 vCPUs for spot and 0 for on-demand in ap-south-1',);
        expect((await made.calls()).map(namedCall,).filter(function there(call,) {
          return call.endsWith('ap-south-1',);
        },),).toEqual([
          'service-quotas list-service-quotas ap-south-1',
          'service-quotas list-service-quotas ap-south-1',
        ],);
      },
    },),
    it({
      name: 'refuses when the account may use nothing in any region asked',
      fn: async () => {
        await using made = await awsCase({ regions: { 'ap-south-1': { quotas: bothQuotas(0,), types: [PLAIN,], }, }, },);
        const result = await made.mvm(['sizes',],);
        expect(result.exitCode,).toBe(1,);
        expect(said(result.stderr,),).toEqual([
          'mvm: nothing may be rented at AWS in ap-south-1: Amazon\'s limit for Standard instance types is 0 vCPUs for spot and 0 for on-demand in ap-south-1',
        ],);
      },
    },),

    //endregion Limits

    //region Sign-in and refusals

    ...[
      {
        env: {},
        line: 'mvm: nobody is signed in to AWS: type `aws sso login`, or first `aws configure sso` if this computer was never set up for it',
        name: 'no sign-in at all',
        signIn: { message: 'An error occurred (NoCredentials): Unable to locate credentials. You can configure credentials by running "aws login".', status: 253, },
      },
      {
        env: { MVM_AWS_PROFILE: 'mvm', },
        line: 'mvm: nobody is signed in to AWS: type `aws sso login --profile mvm`, or first `aws configure sso --profile mvm` if this computer was never set up for it',
        name: 'a profile nobody signed in with',
        signIn: { message: 'Error loading SSO Token: Token for mvm does not exist', status: 255, },
      },
      {
        env: { MVM_AWS_PROFILE: 'mvm', },
        line: 'mvm: the AWS sign-in has ended: type `aws sso login --profile mvm`',
        name: 'a sign-in that ended',
        signIn: { message: 'Error when retrieving token from sso: Token has expired and refresh failed', status: 255, },
      },
      {
        env: {},
        line: 'mvm: the AWS sign-in has ended: type `aws sso login`',
        name: 'a token Amazon calls expired',
        signIn: { message: 'An error occurred (RequestExpired) when calling the DescribeRegions operation (reached max retries: 0): Request has expired.', status: 254, },
      },
      {
        env: { MVM_AWS_PROFILE: `AdministratorAccess-${ACCOUNT}`, },
        line: 'mvm: no AWS profile of the asked name is set up: type `aws configure sso --profile "$MVM_AWS_PROFILE"` (mvm reads the name from MVM_AWS_PROFILE)',
        name: 'a profile that is not set up, whose name holds an account number',
        signIn: { message: `The config profile (AdministratorAccess-${ACCOUNT}) could not be found`, status: 255, },
      },
      ...[
        'team profile',
        'a;b',
        '$(reboot)',
        "a'b",
        'a"b',
        'a|b&c',
      ].map(function hostileName(profile,) {
        return {
          env: { MVM_AWS_PROFILE: profile, },
          line: 'mvm: the AWS sign-in has ended: type `aws sso login --profile "$MVM_AWS_PROFILE"`',
          name: `an ended sign-in of a profile named ${JSON.stringify(profile,)}`,
          signIn: { message: 'Error when retrieving token from sso: Token has expired and refresh failed', status: 255, },
        };
      },),
    ].map(function signInCase({
      env,
      line,
      name,
      signIn,
    },) {
      return it({
        name: `says in one line what to type on ${name}`,
        fn: async () => {
          await using made = await awsCase({ regions: {}, signIn, },);
          const result = await made.mvm(['sizes',], env,);
          expect(result.exitCode,).toBe(1,);
          expect(result.stdout,).toBe('',);
          expect(said(result.stderr,),).toEqual([line,],);
          expect((await made.calls()).length,).toBe(1,);
        },
      },);
    },),
    it({
      name: 'leaves out a region Amazon refuses, naming why with every identifier masked, in the log too',
      fn: async () => {
        await using made = await awsCase({ regions: { 'eu-west-1': WEST, 'us-east-1': { refuses: REFUSAL, }, }, },);
        const result = await made.mvm(['--verbose', 'sizes',], { MVM_AWS_PROFILE: `Admin-${ACCOUNT}`, },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('left out us-east-1: aws service-quotas list-service-quotas in us-east-1 exited 254: An error occurred (UnauthorizedOperation)',);
        expect(result.stdout,).toContain('User: <masked> in account <masked>. with key <masked> on <masked> is not authorized. Encoded authorization failure message: <masked>',);
        const printed = `${result.stdout}\n${result.stderr}`;
        for (const secret of [ACCOUNT, KEY_ID, 'arn:', 'a-persons-name', 'someone@', 'abcDEF',])
          expect(printed,).not.toContain(secret,);
        expect(printed,).toContain('aws service-quotas list-service-quotas in us-east-1',);
      },
    },),
    it({
      name: 'fails, masked, when every region refuses',
      fn: async () => {
        await using made = await awsCase({ regions: { 'us-east-1': { refuses: REFUSAL, types: [PLAIN,], }, }, },);
        const result = await made.mvm(['sizes',],);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('mvm: aws service-quotas list-service-quotas in us-east-1 exited 254',);
        expect(result.stderr,).not.toContain(ACCOUNT,);
      },
    },),
    it({
      name: 'stops at a sign-in that ends while the regions are read, rather than leaving one out',
      fn: async () => {
        await using made = await awsCase({
          regions: {
            'eu-west-1': WEST,
            'us-east-1': { refuses: 'An error occurred (ExpiredTokenException) when calling the ListServiceQuotas operation (reached max retries: 0): The security token included in the request is expired', },
          },
        },);
        const result = await made.mvm(['sizes',],);
        expect(result.exitCode,).toBe(1,);
        expect(result.stdout,).toBe('',);
        expect(said(result.stderr,),).toEqual(['mvm: the AWS sign-in has ended: type `aws sso login`',],);
      },
    },),
    it({
      name: 'keeps no price list that lists nothing, and asks for it again',
      fn: async () => {
        await using made = await awsCase({ regions: { 'eu-west-1': { ...WEST, onDemand: {}, }, }, },);
        const first = await made.mvm(['sizes',],);
        expect(first.stdout,).toContain('listed no priced instance type',);
        await made.mvm(['sizes',],);
        expect((await made.calls()).filter(function priced(call,) {
          return call[0] === 'pricing';
        },).length,).toBe(2,);
      },
    },),
    it({
      name: 'takes no region name that could not be one, since the name goes into a file name',
      fn: async () => {
        await using made = await awsCase({ regions: { '../outside': WEST, 'eu-west-1': WEST, }, },);
        const result = await made.mvm(['sizes',],);
        expect(result.stdout,).not.toContain('outside',);
      },
    },),
    ...[
      {
        line: 'mvm: aws service-quotas list-service-quotas in us-east-1 printed something that is not JSON',
        name: 'an answer that is not JSON, without repeating it',
        // The parser quotes how the text begins, so it begins with what may not be shown.
        region: { prints: `arn:aws:iam::${ACCOUNT}:user/a-persons-name`, },
      },
      {
        line: 'mvm: aws service-quotas list-service-quotas answered no list named Quotas',
        name: 'an answer without the list asked for',
        region: { prints: '{}', },
      },
      {
        line: 'mvm: aws service-quotas get-aws-default-service-quota answered no value',
        name: 'a default quota without a value',
        region: {},
      },
    ].map(function unreadableCase({
      line,
      name,
      region,
    },) {
      return it({
        name: `says so on ${name}`,
        fn: async () => {
          await using made = await awsCase({ regions: { 'us-east-1': { ...region, types: [PLAIN,], }, }, },);
          const result = await made.mvm(['sizes',],);
          expect(result.exitCode,).toBe(1,);
          expect(said(result.stderr,),).toEqual([line,],);
          const verbose = await made.mvm(['--verbose', 'sizes',],);
          const printed = `${verbose.stdout}\n${verbose.stderr}`;
          expect(printed,).toContain('aws service-quotas list-service-quotas in us-east-1',);
          for (const secret of [ACCOUNT, 'arn:',])
            expect(printed,).not.toContain(secret,);
        },
      },);
    },),
    it({
      name: 'says so when Amazon names no region',
      fn: async () => {
        await using made = await awsCase({ regions: {}, },);
        const result = await made.mvm(['sizes',],);
        expect(result.exitCode,).toBe(1,);
        expect(said(result.stderr,),).toEqual(['mvm: aws ec2 describe-regions named no region',],);
      },
    },),
    it({
      name: 'keeps the spot offers when the price list cannot be read, and says why the other price is missing',
      fn: async () => {
        await using made = await awsCase({ pricingRefuses: REFUSAL, regions: { 'eu-west-1': WEST, }, },);
        const result = await made.mvm(['sizes',],);
        expect(result.exitCode,).toBe(0,);
        expect(rowsOf(result.stdout,),).toEqual(['m7i.xlarge spot in eu-west-1', 'm7i.xlarge on-demand in eu-west-1',],);
        expect(result.stdout,).toContain('no on-demand price was read for it in the AWS price list could not be read (',);
        expect(result.stdout,).not.toContain(ACCOUNT,);
      },
    },),
    it({
      name: 'uses a price list older than a day when it cannot be read anew, naming its day',
      fn: async () => {
        await using made = await awsCase({ pricingRefuses: REFUSAL, regions: { 'eu-west-1': WEST, }, },);
        const lists = join(made.sandbox.home, 'lists',);
        await mkdir(lists, { recursive: true, },);
        await writeFile(
          join(lists, 'aws-ec2-on-demand-eu-west-1.json',),
          JSON.stringify({
            entries: [{ instanceType: 'm7i.xlarge', usdPerHour: 0.18, },],
            readOn: '2026-12-01',
            savedAt: '2026-12-01T00:00:00.000Z',
            source: 'aws pricing get-products --service-code AmazonEC2',
            version: 1,
          },),
        );
        const result = await made.mvm(['sizes',], { MVM_PRICE_LISTS_DIR: lists, },);
        expect(result.stdout,).toContain('0.18 USD per hour, from the stale AWS price list dated 2026-12-01 (refresh failed:',);
      },
    },),
    it({
      name: 'says that on demand is listed only for spot types where the price list cannot be read',
      fn: async () => {
        await using made = await awsCase({
          pricingRefuses: REFUSAL,
          regions: { 'eu-west-1': { ...WEST, quotas: { [ON_DEMAND_CODE]: 16, [SPOT_CODE]: 0, }, }, },
        },);
        const result = await made.mvm(['sizes',],);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('on demand in eu-west-1, only types with a spot price can be listed: AWS price list could not be read (',);
        expect(result.stderr,).not.toContain(ACCOUNT,);
      },
    },),
    it({
      name: 'says how to get the aws command when there is none',
      fn: async () => {
        await using made = await awsCase(WORLD,);
        const result = await made.mvm(['sizes',], { MVM_AWS_COMMAND: JSON.stringify(['/nowhere/aws',],), },);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('The executable /nowhere/aws does not exist, so nothing ran.',);
        expect(result.stderr,).toContain('MVM_AWS_COMMAND',);
      },
    },),

    //endregion Sign-in and refusals

    //region Not built

    ...[
      { args: ['create', 'x',], command: 'create', },
      { args: ['create', 'x', '--from', 'y',], command: 'create --from', },
      { args: ['destroy', 'x',], command: 'destroy', },
      { args: ['destroy', '--all',], command: 'destroy --all', },
      { args: ['list',], command: 'list', },
      { args: ['leftovers',], command: 'leftovers', },
      { args: ['exec', 'x', 'true',], command: 'exec', },
      { args: ['run', '--', 'true',], command: 'run', },
      { args: ['push', 'x', 'PUSHED', '/tmp/there',], command: 'push', },
      { args: ['pull', 'x', '/tmp/there', 'PULLED',], command: 'pull', },
      { args: ['shell', 'x',], command: 'shell', },
      { args: ['update',], command: 'update', },
      { args: ['run-commit', '--', 'true',], command: 'run-commit', },
      { args: ['remove-template', 'x',], command: 'remove-template', },
      { args: ['remove-network', 'x',], command: 'remove-network', },
      { args: ['remove-image', 'x',], command: 'remove-image', },
      { args: ['screenshot', 'x', 'shot.png',], command: 'screenshot', },
    ].map(function notBuiltCase({
      args,
      command,
    },) {
      return it({
        name: `refuses ${command} as not built, asking Amazon nothing`,
        fn: async () => {
          await using made = await awsCase(WORLD,);
          const pushed = join(made.sandbox.home, 'pushed',);
          await writeFile(pushed, 'x',);
          const result = await made.mvm(args.map(function fill(word,) {
            if (word === 'PUSHED')
              return pushed;
            return (word === 'PULLED') ? join(made.sandbox.home, 'pulled',) : word;
          },),);
          expect(result.exitCode,).toBe(1,);
          expect(said(result.stderr,),).toEqual([
            `mvm: mvm ${command} is not built yet for the aws backend: so far only \`mvm --backend aws sizes\` works there`,
          ],);
          expect(result.stdout,).toBe('',);
          expect(await made.calls(),).toEqual([],);
        },
      },);
    },),

    //endregion Not built

    //region Masking

    it({
      name: 'quotes a long refusal to its two ends after masking its identifiers',
      fn: async () => {
        /**
         Refusal long enough that quoting it whole would bury a message.
         */
        const longRefusal = `User: arn:aws:iam::${ACCOUNT}:user/a-persons-name ${
          'ordinary words '.repeat(QUOTED_END_CHARACTERS,)
        }end of refusal`;
        /**
         The refusal as a message quotes it.
         */
        const quoted = maskAwsText(longRefusal,);
        expect(quoted,).toContain('characters left out',);
        expect(quoted,).toContain('end of refusal',);
        expect(quoted,).not.toContain(ACCOUNT,);
        expect(quoted,).not.toContain('arn:',);
      },
    },),

    //endregion Masking

    //region Line of calls

    it({
      name: createCallLine.name,
      fn: async () => {
        const inLine = createCallLine(2,);
        const started: number[] = [];
        const ends: (() => void)[] = [];
        const calls = [0, 1, 2, 3,].map(async function join_(index,) {
          return await inLine(async function work() {
            started.push(index,);
            await new Promise<void>(function hold(resolve,) {
              ends[index] = resolve;
            },);
            if (index === 1)
              throw new Error('failed call',);
            return index;
          },);
        },);
        const settled = Promise.allSettled(calls,);
        expect(started,).toEqual([0, 1,],);
        ends[1]?.();
        await eventLoopTurn();
        expect(started,).toEqual([0, 1, 2,],);
        ends[0]?.();
        await eventLoopTurn();
        expect(started,).toEqual([0, 1, 2, 3,],);
        ends[2]?.();
        ends[3]?.();
        expect((await settled).map(function status(outcome,) {
          return outcome.status;
        },),).toEqual(['fulfilled', 'rejected', 'fulfilled', 'fulfilled',],);
      },
    },),

    //endregion Line of calls
  ],
},);
