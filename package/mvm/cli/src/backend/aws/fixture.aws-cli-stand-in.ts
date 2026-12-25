/**
 Stand-in for the `aws` command, for the AWS backend's unit tests.

 It answers from the world a case writes into the directory named by
 `MVM_FAKE_AWS_DIR` and reaches nothing. The JSON shapes of `ec2`,
 `service-quotas` and `pricing` answers, and the error lines and exit statuses,
 are those AWS CLI 2.37.9 printed on 2026-12-25 when its own requests were
 answered by a server on the same computer; the price list product inside
 `PriceList` takes its field names from Amazon's public price file for
 `AmazonEC2` read the same day. Every value (regions' contents, prices, limits)
 is made up, so no claim about what Amazon answers rests on them.

 @module
 */

import {
  appendFile,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import { heldUntilReleased, } from '../../fixture.stand-in-hold.ts';
import { pauseStandIn, } from '../../fixture.stand-in-pause.ts';
import {
  answerMachineCall,
  standInMachines,
  type StandInAnswer,
} from './fixture.aws-machines-stand-in.ts';
import type {
  AwsWorld,
  WorldRegion,
  WorldType,
} from './fixture.aws-world.ts';

/**
 Directory holding this stand-in's state.
 */
const stateDirectory = process.env
  .MVM_FAKE_AWS_DIR
  ?? '';

/**
 Words this call was made with.
 */
const argv: readonly string[] = process.argv
  .slice(2,);

/**
 Exit status the command gives a refusal of Amazon's.
 */
const REFUSED_STATUS = 254;

/**
 The word after an option.

 @param option - option such as `--region`

 @returns the word, or empty text
 */
function wordAfter(option: string,): string {
  /**
   Where the option stands.
   */
  const index = argv.indexOf(option,);
  return (index === (-1)) ? '' : argv[index + 1] ?? '';
}

/**
 The words after an option, up to the next option.

 @param option - option such as `--instance-types`

 @returns the words, none when the option is not there
 */
function wordsAfter(option: string,): readonly string[] {
  /**
   Where the option stands.
   */
  const index = argv.indexOf(option,);
  if (index === (-1))
    return [];
  /**
   Everything after it.
   */
  const rest = argv.slice(index + 1,);
  /**
   Where the next option stands in that.
   */
  const end = rest.findIndex(function isOption(word,) {
    return word.startsWith('--',);
  },);
  return rest.slice(
    0,
    (end === (-1)) ? rest.length : end,
  );
}

/**
 Prints an error the way the command does and sets its exit status.

 @param message - words after the command's own prefix

 @param status - exit status
 */
function fail({
  message,
  status,
}: {
  readonly message: string;
  readonly status: number;
},): void {
  process.stderr
    .write(`\naws: [ERROR]: ${message}\n`,);
  process.exitCode = status;
}

/**
 Prints a JSON answer.

 @param value - answer
 */
function answer(value: unknown,): void {
  process.stdout
    .write(`${JSON.stringify(
      value,
      null,
      4,
    )}\n`,);
}

/**
 Prints instance types as `ec2 describe-instance-types` does.

 @param types - types of the case
 */
function answerTypes(types: readonly WorldType[],): void {
  answer({
    InstanceTypes: types.map(function record(type,) {
      return {
        BurstablePerformanceSupported: type.burstable ?? false,
        InstanceType: type.name,
        MemoryInfo: { SizeInMiB: type.memoryMiB, },
        ProcessorInfo: { SupportedArchitectures: type.architectures ?? ['x86_64',], },
        SupportedUsageClasses: type.usageClasses ?? [
          'on-demand',
          'spot',
        ],
        SupportedVirtualizationTypes: type.virtualization ?? ['hvm',],
        VCpuInfo: { DefaultVCpus: type.vcpus, },
      };
    },),
  },);
}

/**
 Answers the question for every region's instance types at once with each type
 any region of the world has, once.

 @param world - the case's world
 */
function everyRegionsTypes(world: AwsWorld,): void {
  if (world.typesRefuses !== undefined) {
    fail({
      message: world.typesRefuses,
      status: REFUSED_STATUS,
    },);
    return;
  }
  /**
   Each type by its name.
   */
  const byName = new Map(Object.values(world.regions,)
    .flatMap(function typesOf(region,) {
      return region.types ?? [];
    },)
    .map(function entry(type,) {
      return [
        type.name,
        type,
      ] as const;
    },),);
  /**
   The types, each once.
   */
  const every = Array.from(byName.values(),);
  answerTypes(every,);
}

/**
 Answers one call about one region.

 @param operation - service and operation

 @param region - region of the call

 @param world - the case's world
 */
async function answerRegion({
  operation,
  region,
  world,
}: {
  readonly operation: string;
  readonly region: string;
  readonly world: AwsWorld;
},): Promise<void> {
  /**
   What the case says of this region.
   */
  const said: WorldRegion = world.regions[region] ?? {};
  if (said.held === true)
    await heldUntilReleased(stateDirectory,);
  if (said.prints !== undefined) {
    process.stdout
      .write(said.prints,);
    return;
  }
  if (said.refuses !== undefined) {
    fail({
      message: said.refuses,
      status: REFUSED_STATUS,
    },);
    return;
  }
  if (operation === 'service-quotas list-service-quotas') {
    /**
     The one quota asked for, or empty text for all.
     */
    const asked = wordAfter('--quota-code',);
    answer({
      Quotas: Object.entries(said.quotas ?? {},)
        .filter(function isAsked([code,]: readonly [
          string,
          number,
        ],) {
          return (asked === '') || (code === asked);
        },)
        .map(function quota([
          code,
          value,
        ]: readonly [
          string,
          number,
        ],) {
          return {
            QuotaCode: code,
            Value: value,
          };
        },),
    },);
    return;
  }
  if (operation === 'service-quotas get-aws-default-service-quota') {
    /**
     Code asked about.
     */
    const code = wordAfter('--quota-code',);
    answer({
      Quota: {
        QuotaCode: code,
        Value: said.defaultQuotas?.[code],
      },
    },);
    return;
  }
  if (operation === 'ec2 describe-instance-types') {
    answerTypes(said.types ?? [],);
    return;
  }
  if (operation === 'ec2 describe-spot-price-history') {
    /**
     Types asked about, none for every type.
     */
    const asked = wordsAfter('--instance-types',);
    /**
     The case's prices of those types.
     */
    const prices = (said.spot ?? []).filter(function isAsked(price,) {
      return (asked.length === 0) || asked.includes(price.type,);
    },);
    answer({
      SpotPriceHistory: prices.map(function record(price,) {
        return {
          AvailabilityZone: price.zone,
          InstanceType: price.type,
          ProductDescription: 'Linux/UNIX',
          SpotPrice: price.usd,
          Timestamp: price.since ?? '2026-12-25T05:00:00+00:00',
        };
      },),
    },);
    return;
  }
  print(await answerMachineCall({
    argv,
    operation,
    region,
    stateDirectory,
    world: world.machines ?? {},
  },),);
}

/**
 Prints what the machine part of the stand-in answered.

 @param answered - its answer
 */
function print(answered: StandInAnswer,): void {
  if (answered.failure !== undefined) {
    fail(answered.failure,);
    return;
  }
  if (answered.text !== undefined) {
    process.stdout
      .write(answered.text,);
    return;
  }
  if (answered.json !== undefined)
    answer(answered.json,);
}

/**
 Answers `ssm start-session`, which `ssh` starts as its proxy command: it ends
 well for a running machine and as Amazon refuses a machine it cannot reach.
 */
async function startSession(): Promise<void> {
  /**
   The machine named.
   */
  const target = wordAfter('--target',);
  if ((await standInMachines(stateDirectory,)).some(function running(machine,) {
    return (machine.id === target) && (machine.state === 'running')
      && (machine.region === wordAfter('--region',));
  },))
    return;
  fail({
    message: `An error occurred (TargetNotConnected) when calling the StartSession operation: ${target} is not connected.`,
    status: REFUSED_STATUS,
  },);
}

/**
 Answers `pricing get-products` from the region its filters name.

 @param world - the case's world
 */
function getProducts(world: AwsWorld,): void {
  if (world.pricingRefuses !== undefined) {
    fail({
      message: world.pricingRefuses,
      status: REFUSED_STATUS,
    },);
    return;
  }
  /**
   Filter naming the region.
   */
  const filter = argv.find(function isRegionFilter(word,) {
    return word.startsWith('Type=TERM_MATCH,Field=regionCode,Value=',);
  },) ?? '';
  /**
   The region priced.
   */
  const region = filter.slice(filter.lastIndexOf('=',) + 1,);
  /**
   On-demand prices the case gives the region.
   */
  const listed = world.regions[region]
    ?.onDemand
    ?? {};
  answer({
    FormatVersion: 'aws_v1',
    PriceList: Object.entries(listed,)
      .map(function product([
        instanceType,
        usd,
      ]: readonly [
        string,
        string,
      ],) {
        return JSON.stringify({
          product: { attributes: { instanceType, }, },
          serviceCode: 'AmazonEC2',
          terms: {
            OnDemand: {
              'SKU.TERM': {
                priceDimensions: {
                  'SKU.TERM.RATE': {
                    pricePerUnit: { USD: usd, },
                    unit: 'Hrs',
                  },
                },
              },
            },
          },
        },);
      },),
  },);
}

/**
 Whether a parsed value is a case's world.

 @param value - parsed JSON value

 @returns whether it names regions
 */
function isAwsWorld(value: unknown,): value is AwsWorld {
  return isRecord(value,) && isRecord(value.regions,);
}

await pauseStandIn();
await appendFile(
  join(
    stateDirectory,
    'calls.jsonl',
  ),
  `${JSON.stringify({
    args: argv,
    attempts: process.env
      .AWS_MAX_ATTEMPTS
      ?? '',
  },)}\n`,
);
/**
 The case's world.
 */
const world: unknown = JSON.parse(await readFile(
  join(
    stateDirectory,
    'world.json',
  ),
  'utf8',
),);
if (!isAwsWorld(world,))
  throw new Error('the stand-in world file holds no world',);
/**
 Service and operation of this call.
 */
const operation = argv.slice(
  0,
  2,
)
  .join(' ',);
/**
 Operations about the account as a whole, whose region says nothing.
 */
const ACCOUNT_WIDE: readonly string[] = [
  'iam',
  'sts',
];
if (operation === 'ssm start-session')
  await startSession();
else if ((wordAfter('--output',) !== 'json')
  || (wordAfter('--region',) === '')
  || (!argv.includes('--no-cli-pager',))) {
  fail({
    message: 'the stand-in wants --region, --output json and --no-cli-pager',
    status: REFUSED_STATUS,
  },);
}
else if (world.signIn !== undefined) {
  fail(world.signIn,);
}
else if (operation === 'ec2 describe-regions') {
  answer({
    Regions: Object.keys(world.regions,)
      .map(function record(RegionName,) {
        return {
          OptInStatus: 'opt-in-not-required',
          RegionName,
        };
      },),
  },);
}
else if (operation === 'pricing get-products')
  getProducts(world,);
else if ((operation === 'ec2 describe-instance-types') && argv.includes('--include-unsupported-in-region',))
  everyRegionsTypes(world,);
else if (ACCOUNT_WIDE.includes(argv[0] ?? '',)) {
  print(await answerMachineCall({
    argv,
    operation,
    region: wordAfter('--region',),
    stateDirectory,
    world: world.machines ?? {},
  },),);
}
else {
  await answerRegion({
    operation,
    region: wordAfter('--region',),
    world,
  },);
}
