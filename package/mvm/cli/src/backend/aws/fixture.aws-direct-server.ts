/**
 A local HTTP server standing in for Amazon's EC2 Query, Service Quotas and
 Price List roots, and an `aws` executable on the sandbox's path that counts
 every program started and answers the credential call.

 Every value comes from the case's world (`fixture.aws-world.ts`) or is made up;
 no account is asked anything. The XML and JSON shapes are those the direct
 readers' installed model and recorded answers use
 (`fixture.aws-direct-answers.ts`).

 @module
 */

import { readFile, } from 'node:fs/promises';
import {
  createServer,
  type IncomingMessage,
  type ServerResponse,
} from 'node:http';
import { join, } from 'node:path';

import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import {
  MADE_UP_ACCESS_KEY,
  MADE_UP_SECRET_KEY,
  MADE_UP_SESSION_TOKEN,
} from './fixture.aws-direct-answers.ts';
import type {
  AwsWorld,
  WorldRegion,
  WorldType,
} from './fixture.aws-world.ts';
import {
  writeExecutable,
  type Sandbox,
} from '../../fixture.cli-harness.ts';

//region Types

/**
 One request the local server received.
 */
export type DirectServerRequest = {
  readonly action: string;
  readonly body: string;
  readonly region: string;
  readonly service: string;
  readonly target: string;
};

/**
 What the local server answers one request.
 */
export type DirectServerAnswer = {
  readonly body: string;
  readonly headers?: Readonly<Record<string, string>>;
  readonly status?: number;
};

/**
 Sentinel an override returns for a request the world answers.
 */
export const NO_ANSWER_OVERRIDE: unique symbol = Symbol('the world answers this request');

/**
 Sentinel a parsed price list filter returns when the entry is not a filter.
 */
const NO_PRODUCT_FILTER: unique symbol = Symbol('the entry is not a price list filter');

/**
 A per-request answer for the server, or the sentinel to let the world answer.
 */
export type DirectServerOverride = (
  request: DirectServerRequest,
) => DirectServerAnswer | typeof NO_ANSWER_OVERRIDE;

/**
 A running local Amazon server.
 */
export type DirectServer = AsyncDisposable & {
  readonly apiUrl: string;
  readonly requests: readonly DirectServerRequest[];
};

/**
 The program's failure text and status when the credential call must fail.
 */
export type CredentialsFailure = {
  readonly said: string;
  readonly status: number;
};

//endregion Types

//region Answers

/**
 Instance types of the whole world, each once, as the stand-in `aws` answers
 them.

 @param world - the case's world

 @returns the types
 */
function everyTypeOf(world: AwsWorld,): readonly WorldType[] {
  /**
   Types by name, first one kept.
   */
  const byName = new Map<string, WorldType>();
  for (const region of Object.values(world.regions,)) {
    for (const type of region.types ?? []) {
      if (!byName.has(type.name,))
        byName.set(
          type.name,
          type,
        );
    }
  }
  return Array.from(byName.values(),);
}

/**
 XML of `ec2 describe-regions`.

 @param world - the case's world

 @returns the answer body
 */
function regionsXml(world: AwsWorld,): string {
  /**
   One item per enabled region.
   */
  const items = Object.keys(world.regions,)
    .map(function item(region,) {
      return `<item><regionName>${region}</regionName><optInStatus>opt-in-not-required</optInStatus></item>`;
    },)
    .join('',);
  return `<?xml version="1.0" encoding="UTF-8"?><DescribeRegionsResponse xmlns="http://ec2.amazonaws.com/doc/2016-11-15/"><regionInfo>${items}</regionInfo></DescribeRegionsResponse>`;
}

/**
 XML of `ec2 describe-instance-types`.

 @param world - the case's world

 @returns the answer body
 */
function instanceTypesXml(world: AwsWorld,): string {
  /**
   One item per type.
   */
  const items = everyTypeOf(world,)
    .map(function item(type,) {
      /**
       Supported architectures of this type.
       */
      const architectures = (type.architectures ?? ['x86_64',])
        .map(function architecture(name,) {
          return `<item>${name}</item>`;
        },)
        .join('',);
      /**
       Supported usage classes of this type.
       */
      const usageClasses = (type.usageClasses ?? [
        'on-demand',
        'spot',
      ]).map(function usageClass(name,) {
        return `<item>${name}</item>`;
      },)
        .join('',);
      /**
       Supported virtualization types of this type.
       */
      const virtualization = (type.virtualization ?? ['hvm',])
        .map(function kind(name,) {
          return `<item>${name}</item>`;
        },)
        .join('',);
      return `<item><instanceType>${type.name}</instanceType><burstablePerformanceSupported>${String(type.burstable === true,)}</burstablePerformanceSupported><supportedUsageClasses>${usageClasses}</supportedUsageClasses><supportedVirtualizationTypes>${virtualization}</supportedVirtualizationTypes><processorInfo><supportedArchitectures>${architectures}</supportedArchitectures></processorInfo><vCpuInfo><defaultVCpus>${String(type.vcpus,)}</defaultVCpus></vCpuInfo><memoryInfo><sizeInMiB>${String(type.memoryMiB,)}</sizeInMiB></memoryInfo></item>`;
    },)
    .join('',);
  return `<?xml version="1.0" encoding="UTF-8"?><DescribeInstanceTypesResponse xmlns="http://ec2.amazonaws.com/doc/2016-11-15/"><instanceTypeSet>${items}</instanceTypeSet></DescribeInstanceTypesResponse>`;
}

/**
 XML of `ec2 describe-spot-price-history` for the types asked.

 @param asked - instance types the request names

 @param said - what the case says of that region

 @returns the answer body
 */
function spotPricesXml({
  asked,
  said,
}: {
  readonly asked: readonly string[];
  readonly said: WorldRegion;
},): string {
  /**
   One item per price of a type asked.
   */
  const items = (said.spot ?? []).filter(function isAsked(price,) {
    return (asked.length === 0) || asked.includes(price.type,);
  },)
    .map(function item(price,) {
      return `<item><availabilityZone>${price.zone}</availabilityZone><instanceType>${price.type}</instanceType><productDescription>Linux/UNIX</productDescription><spotPrice>${price.usd}</spotPrice><timestamp>${price.since ?? '2026-12-25T05:00:00+00:00'}</timestamp></item>`;
    },)
    .join('',);
  return `<?xml version="1.0" encoding="UTF-8"?><DescribeSpotPriceHistoryResponse xmlns="http://ec2.amazonaws.com/doc/2016-11-15/"><spotPriceHistorySet>${items}</spotPriceHistorySet></DescribeSpotPriceHistoryResponse>`;
}

/**
 One filter of a `pricing get-products` request body, when it is one.

 @param value - parsed entry of the body's `Filters` list

 @returns the field and value, or `undefined` when the entry is not a filter
 */
function productFilterOf(value: unknown,): {
  readonly field: string;
  readonly value: string;
} | typeof NO_PRODUCT_FILTER {
  if (!isRecord(value,))
    return NO_PRODUCT_FILTER;
  if (((typeof value.Field) !== 'string') || ((typeof value.Value) !== 'string'))
    return NO_PRODUCT_FILTER;
  return {
    field: value.Field,
    value: value.Value,
  };
}

/**
 JSON of `pricing get-products` for the region its filters name.

 @param body - parsed request body

 @param world - the case's world

 @returns the answer
 */
function productsAnswer({
  body,
  world,
}: {
  readonly body: unknown;
  readonly world: AwsWorld;
},): DirectServerAnswer {
  /**
   Filters the body names, when it names any.
   */
  const rawFilters = (isRecord(body,) && Array.isArray(body.Filters,)) ? body.Filters : [];
  /**
   Filter naming the region.
   */
  const regionFilter = rawFilters.map(productFilterOf,)
    .find(function isRegion(filter,) {
      return (filter !== NO_PRODUCT_FILTER) && (filter.field === 'regionCode');
    },);
  /**
   Region priced.
   */
  const region = ((regionFilter === undefined) || (regionFilter === NO_PRODUCT_FILTER))
    ? ''
    : regionFilter.value;
  /**
   On-demand prices the case gives the region.
   */
  const priced = world.regions[region];
  /**
   On-demand prices of the region.
   */
  const listed = priced?.onDemand ?? {};
  return {
    body: JSON.stringify({
      FormatVersion: 'aws_v1',
      PriceList: Object.entries(listed,)
        .map(function product([instanceType, usd,]: readonly [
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
    },),
    headers: { 'content-type': 'application/x-amz-json-1.1', },
  };
}

/**
 Answers one request from the case's world.

 @param request - the recorded request

 @param world - the case's world

 @returns the answer
 */
function worldAnswer({
  request,
  world,
}: {
  readonly request: DirectServerRequest;
  readonly world: AwsWorld;
},): DirectServerAnswer {
  /**
   What the case says of this region.
   */
  const said: WorldRegion = world.regions[request.region] ?? {};
  if (request.service === 'ec2') {
    /**
     Form body of the query request.
     */
    const form = new URLSearchParams(request.body,);
    if (request.action === 'DescribeRegions') {
      return {
        body: regionsXml(world,),
        headers: { 'content-type': 'text/xml', },
      };
    }
    if (request.action === 'DescribeInstanceTypes') {
      return {
        body: instanceTypesXml(world,),
        headers: { 'content-type': 'text/xml', },
      };
    }
    if (request.action === 'DescribeSpotPriceHistory') {
      /**
       Types named by the request.
       */
      const asked: string[] = [];
      for (let index = 1; ; index += 1) {
        /**
         Instance type at this one-based position.
         */
        const type = form.get(`InstanceType.${String(index,)}`,);
        if (type === null)
          break;
        asked.push(type,);
      }
      return {
        body: spotPricesXml({
          asked,
          said,
        },),
        headers: { 'content-type': 'text/xml', },
      };
    }
    return {
      body: '<?xml version="1.0" encoding="UTF-8"?><DescribeInstancesResponse xmlns="http://ec2.amazonaws.com/doc/2016-11-15/"><reservationSet/></DescribeInstancesResponse>',
      headers: { 'content-type': 'text/xml', },
    };
  }
  /**
   Parsed JSON body of the request.
   */
  const parsed: unknown = JSON.parse(request.body,);
  /**
   Quota code asked.
   */
  const code = (isRecord(parsed,) && ((typeof parsed.QuotaCode) === 'string'))
    ? parsed.QuotaCode
    : undefined;
  if (request.action === 'ListServiceQuotas') {
    /**
     Value the case gives the code, when it gives one.
     */
    const value = (code === undefined) ? undefined : said.quotas?.[code];
    return {
      body: JSON.stringify({ Quotas: (value === undefined)
        ? []
        : [{
          QuotaCode: code,
          Value: value,
        },], },),
      headers: { 'content-type': 'application/x-amz-json-1.1', },
    };
  }
  if (request.action === 'GetAWSDefaultServiceQuota') {
    return {
      body: JSON.stringify({ Quota: {
        QuotaCode: code,
        Value: (code === undefined) ? undefined : said.defaultQuotas?.[code],
      }, },),
      headers: { 'content-type': 'application/x-amz-json-1.1', },
    };
  }
  return productsAnswer({
    body: parsed,
    world,
  },);
}

//endregion Answers

//region Server

/**
 Records one request and writes its answer.

 @param request - incoming request

 @param response - outgoing response

 @param options - the recorded list, the world and the optional override
 */
async function serve({
  options,
  request,
  response,
}: {
  readonly options: {
    readonly override?: DirectServerOverride;
    readonly requests: DirectServerRequest[];
    readonly world: AwsWorld;
  };
  readonly request: IncomingMessage;
  readonly response: ServerResponse;
},): Promise<void> {
  /**
   Chunks of the body.
   */
  const chunks: Buffer[] = [];
  for await (const chunk of request) {
    chunks.push(Buffer.isBuffer(chunk,)
      ? chunk
      : Buffer.from(String(chunk,),),);
  }
  /**
   Body text.
   */
  const body = Buffer.concat(chunks,)
    .toString('utf8',);
  /**
   Path parts: service and region.
   */
  const parts = (request.url ?? '/').split('/',)
    .filter(function notEmpty(part,) {
      return part !== '';
    },);
  /**
   Target header of a JSON protocol call.
   */
  const target = String(request.headers['x-amz-target'] ?? '',);
  /**
   Recorded request.
   */
  const recorded: DirectServerRequest = {
    action: (target === '')
      ? new URLSearchParams(body,).get('Action',) ?? ''
      : target.slice(target.lastIndexOf('.',) + 1,),
    body,
    region: parts[1] ?? '',
    service: parts[0] ?? '',
    target,
  };
  options.requests
    .push(recorded,);
  /**
   Answer the override chose, when it chose one.
   */
  const chosen = (options.override === undefined)
    ? NO_ANSWER_OVERRIDE
    : options.override(recorded,);
  /**
   Answer of this request.
   */
  const answer = (chosen === NO_ANSWER_OVERRIDE)
    ? worldAnswer({
      request: recorded,
      world: options.world,
    },)
    : chosen;
  response.writeHead(
    answer.status ?? 200,
    answer.headers ?? { 'content-type': 'text/plain', },
  );
  response.end(answer.body,);
}

/**
 Starts a local HTTP server answering one world.

 @param override - optional per-request answer; absent answers from the world

 @param world - the case's world

 @returns the server, its address and recorded requests

 @example
 ```ts
 await using server = await startAwsDirectServer({ world });
 ```
 */
export async function startAwsDirectServer({
  override,
  world,
}: {
  readonly override?: DirectServerOverride;
  readonly world: AwsWorld;
},): Promise<DirectServer> {
  /**
   Requests received so far.
   */
  const requests: DirectServerRequest[] = [];
  /**
   Options every served request shares.
   */
  const options = {
    ...((override === undefined) ? {} : { override, }),
    requests,
    world,
  };
  /**
   HTTP server under test.
   */
  const server = createServer(function serveRequest(
    request: IncomingMessage,
    response: ServerResponse,
  ) {
    void (async function answerRequest(): Promise<void> {
      try {
        await serve({
          options,
          request,
          response,
        },);
      }
      catch (error: unknown) {
        response.destroy();
        throw error;
      }
    })();
  },);
  // oxlint-disable-next-line promise/avoid-new -- server.listen reports readiness through a callback
  await new Promise<void>(function listen(resolve,) {
    server.listen(
      0,
      '127.0.0.1',
      resolve,
    );
  },);
  /**
   Address the server bound.
   */
  const address = server.address();
  if ((address === null) || ((typeof address) === 'string'))
    throw new Error('the local server has no address',);
  return {
    apiUrl: `http://127.0.0.1:${String(address.port,)}`,
    requests,
    async [Symbol.asyncDispose](): Promise<void> {
      // oxlint-disable-next-line promise/avoid-new -- server.close reports its end through a callback
      await new Promise<void>(function end(resolve,) {
        server.close(function closed() {
          resolve();
        },);
      },);
    },
  };
}

//endregion Server

//region The aws program

/**
 Milliseconds the made-up credentials stay valid: one hour.
 */
const CREDENTIALS_LIFETIME_MS = 3_600_000;

/**
 Writes an `aws` executable in the sandbox's bin folder that records every
 program it stands in for: it answers `configure export-credentials` from made-up
 values (or fails as the case says), and answers every other call through
 `fixture.aws-cli-stand-in.ts`.

 @param credentialsFailure - failure of the credential call, when it must fail

 @param sandbox - the case's sandbox

 @param state - the stand-in state folder

 @returns the recorded programs, oldest first

 @example
 ```ts
 const programs = await writeAwsDirectCommand({ sandbox, state });
 ```
 */
export async function writeAwsDirectCommand({
  credentialsFailure,
  sandbox,
  state,
}: {
  readonly credentialsFailure?: CredentialsFailure;
  readonly sandbox: Sandbox;
  readonly state: string;
},): Promise<() => Promise<readonly (readonly string[])[]>> {
  /**
   File the executable appends one call line to.
   */
  const programsFile = join(
    state,
    'aws-programs.jsonl',
  );
  /**
   Stand-in answering all calls but the credential one.
   */
  const standIn = join(
    import.meta.dirname,
    'fixture.aws-cli-stand-in.ts',
  );
  /**
   Words the credential answer prints.
   */
  const credentials = JSON.stringify({
    AccessKeyId: MADE_UP_ACCESS_KEY,
    Expiration: new Date(Date.now() + CREDENTIALS_LIFETIME_MS,)
      .toISOString(),
    SecretAccessKey: MADE_UP_SECRET_KEY,
    SessionToken: MADE_UP_SESSION_TOKEN,
    Version: 1,
  },);
  /**
   What the credential branch does.
   */
  const credentialWords = (credentialsFailure === undefined)
    ? `  process.stdout.write(${JSON.stringify(credentials,)});`
    : `  process.stderr.write(${JSON.stringify(`${credentialsFailure.said}\n`,)}); process.exitCode = ${String(credentialsFailure.status,)};`;
  /**
   The executable's body: record, answer the credential call or delegate.
   */
  const body = [
    `const { appendFileSync } = require('node:fs');`,
    `const { spawnSync } = require('node:child_process');`,
    `const args = process.argv.slice(2);`,
    `appendFileSync(${JSON.stringify(programsFile,)}, JSON.stringify(args) + '\\n');`,
    `if (args[0] === 'configure' && args[1] === 'export-credentials') {`,
    credentialWords,
    `} else {`,
    `  const run = spawnSync(process.execPath, [${JSON.stringify(standIn,)}, ...args], { stdio: 'inherit' });`,
    `  process.exitCode = run.status ?? 1;`,
    `}`,
  ].join('\n');
  await writeExecutable({
    body,
    name: 'aws',
    sandbox,
  },);
  return async function programs(): Promise<readonly (readonly string[])[]> {
    try {
      /**
       Text of the call record.
       */
      const printed = await readFile(
        programsFile,
        'utf8',
      );
      return printed.split('\n',)
        .filter(function notEmpty(line,) {
          return line !== '';
        },)
        .map(function parse(line,) {
          /**
           Parsed call words.
           */
          const parsed: unknown = JSON.parse(line,);
          if (!Array.isArray(parsed,))
            throw new Error('the stand-in wrote a call record that is not an array',);
          return parsed.filter(function isWord(word: unknown,): word is string {
            return (typeof word) === 'string';
          },);
        },);
    }
    catch (error: unknown) {
      if (Error.isError(error,) && ('code' in error)
        && (error.code === 'ENOENT'))
        return [];
      throw error;
    }
  };
}

//endregion The aws program
