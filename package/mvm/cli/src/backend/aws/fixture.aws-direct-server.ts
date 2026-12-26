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
 A running local Amazon server.
 */
export type DirectServer = AsyncDisposable & {
  readonly apiUrl: string;
  readonly requests: readonly DirectServerRequest[];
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
      return '<item>' + `<regionName>${region}</regionName>`
        + `<optInStatus>opt-in-not-required</optInStatus>` + '</item>';
    },)
    .join('',);
  return '<?xml version="1.0" encoding="UTF-8"?>'
    + '<DescribeRegionsResponse xmlns="http://ec2.amazonaws.com/doc/2016-11-15/">'
    + `<regionInfo>${items}</regionInfo>`
    + '</DescribeRegionsResponse>';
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
      return '<item>'
        + `<instanceType>${type.name}</instanceType>`
        + `<burstablePerformanceSupported>${String(type.burstable === true,)}</burstablePerformanceSupported>`
        + `<supportedUsageClasses>${usageClasses}</supportedUsageClasses>`
        + `<supportedVirtualizationTypes>${virtualization}</supportedVirtualizationTypes>`
        + `<processorInfo><supportedArchitectures>${architectures}</supportedArchitectures></processorInfo>`
        + `<vCpuInfo><defaultVCpus>${String(type.vcpus,)}</defaultVCpus></vCpuInfo>`
        + `<memoryInfo><sizeInMiB>${String(type.memoryMiB,)}</sizeInMiB></memoryInfo>`
        + '</item>';
    },)
    .join('',);
  return '<?xml version="1.0" encoding="UTF-8"?>'
    + '<DescribeInstanceTypesResponse xmlns="http://ec2.amazonaws.com/doc/2016-11-15/">'
    + `<instanceTypeSet>${items}</instanceTypeSet>`
    + '</DescribeInstanceTypesResponse>';
}

/**
 XML of `ec2 describe-spot-price-history` for the types asked.

 @param region - region asked

 @param said - what the case says of that region

 @param asked - instance types the request names

 @returns the answer body
 */
function spotPricesXml({
  asked,
  region,
  said,
}: {
  readonly asked: readonly string[];
  readonly region: string;
  readonly said: WorldRegion;
},): string {
  /**
   One item per price of a type asked.
   */
  const items = (said.spot ?? []).filter(function isAsked(price,) {
    return (asked.length === 0) || asked.includes(price.type,);
  },)
    .map(function item(price,) {
      return '<item>'
        + `<availabilityZone>${price.zone}</availabilityZone>`
        + `<instanceType>${price.type}</instanceType>`
        + '<productDescription>Linux/UNIX</productDescription>'
        + `<spotPrice>${price.usd}</spotPrice>`
        + `<timestamp>${price.since ?? '2026-12-25T05:00:00+00:00'}</timestamp>`
        + '</item>';
    },)
    .join('',);
  return '<?xml version="1.0" encoding="UTF-8"?>'
    + `<DescribeSpotPriceHistoryResponse xmlns="http://ec2.amazonaws.com/doc/2016-11-15/" data-region="${region}">`
    + `<spotPriceHistorySet>${items}</spotPriceHistorySet>`
    + '</DescribeSpotPriceHistoryResponse>';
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
   Region filter of the request.
   */
  const filters = ((typeof body) === 'object') && (body !== null) && Array.isArray((body as {
    readonly Filters?: unknown;
  }).Filters,)
    ? ((body as {
      readonly Filters: readonly {
        readonly Field?: unknown;
        readonly Value?: unknown;
      }[];
    }).Filters)
    : [];
  /**
   Filter naming the region.
   */
  const regionFilter = filters.find(function isRegion(filter,) {
    return filter.Field === 'regionCode';
  },);
  /**
   Region priced.
   */
  const region = ((typeof regionFilter?.Value) === 'string') ? regionFilter.Value : '';
  /**
   On-demand prices the case gives the region.
   */
  const listed = world.regions[region]?.onDemand ?? {};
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
          region: request.region,
          said,
        },),
        headers: { 'content-type': 'text/xml', },
      };
    }
    return {
      body: '<?xml version="1.0" encoding="UTF-8"?>'
        + '<DescribeInstancesResponse xmlns="http://ec2.amazonaws.com/doc/2016-11-15/">'
        + '<reservationSet/>'
        + '</DescribeInstancesResponse>',
      headers: { 'content-type': 'text/xml', },
    };
  }
  /**
   Parsed JSON body of the request.
   */
  const parsed: unknown = JSON.parse(request.body,);
  if (request.action === 'ListServiceQuotas') {
    /**
     Quota code asked.
     */
    const code = ((typeof parsed) === 'object') && (parsed !== null)
      ? (parsed as { readonly QuotaCode?: unknown }).QuotaCode
      : undefined;
    /**
     Value the case gives the code, when it gives one.
     */
    const value = ((typeof code) === 'string') ? said.quotas?.[code] : undefined;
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
    /**
     Quota code asked.
     */
    const code = ((typeof parsed) === 'object') && (parsed !== null)
      ? (parsed as { readonly QuotaCode?: unknown }).QuotaCode
      : undefined;
    return {
      body: JSON.stringify({ Quota: {
        QuotaCode: code,
        Value: ((typeof code) === 'string') ? said.defaultQuotas?.[code] : undefined,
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
 Starts a local HTTP server answering one world.

 @param options - the case's world and an optional per-request override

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
  readonly override?: (request: DirectServerRequest,) => DirectServerAnswer | undefined;
  readonly world: AwsWorld;
},): Promise<DirectServer> {
  /**
   Requests received so far.
   */
  const requests: DirectServerRequest[] = [];
  /**
   Serves one request and writes its answer.

   @param request - incoming request

   @param response - outgoing response

   @returns nothing once the answer is written
   */
  async function serve(
    request: IncomingMessage,
    response: ServerResponse,
  ): Promise<void> {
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
     Action asked: the Query action or the JSON target's operation.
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
    requests.push(recorded,);
    /**
     Answer of this request.
     */
    const answer = override?.(recorded,)
      ?? worldAnswer({
        request: recorded,
        world,
      },);
    response.writeHead(
      answer.status ?? 200,
      answer.headers ?? { 'content-type': 'text/plain', },
    );
    response.end(answer.body,);
  }
  /**
   HTTP server under test.
   */
  const server = createServer(function serveRequest(
    request: IncomingMessage,
    response: ServerResponse,
  ) {
    void (async function answerRequest(): Promise<void> {
      try {
        await serve(
          request,
          response,
        );
      }
      catch (error: unknown) {
        response.destroy();
        throw error;
      }
    })();
  },);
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
 The program's failure text and status when the credential call must fail.
 */
export type CredentialsFailure = {
  readonly said: string;
  readonly status: number;
};

/**
 Writes an `aws` executable in the sandbox's bin folder that records every
 program it stands in for: it answers `configure export-credentials` from made-up
 values (or fails as the case says), and answers every other call through
 `fixture.aws-cli-stand-in.ts`.

 @param options - the sandbox, the stand-in state folder and an optional failure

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
   The executable's body: record, answer the credential call or delegate.
   */
  const body = [
    `const { appendFileSync } = require('node:fs');`,
    `const { spawnSync } = require('node:child_process');`,
    `const args = process.argv.slice(2);`,
    `appendFileSync(${JSON.stringify(programsFile,)}, JSON.stringify(args) + '\\n');`,
    `if (args[0] === 'configure' && args[1] === 'export-credentials') {`,
    (credentialsFailure === undefined)
      ? `  process.stdout.write(${JSON.stringify(credentials,)});`
      : `  process.stderr.write(${JSON.stringify(`${credentialsFailure.said}\n`,)}); process.exitCode = ${String(credentialsFailure.status,)};`,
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
      return (await readFile(
        programsFile,
        'utf8',
      )).split('\n',)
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
      if (Error.isError(error,) && ('code' in error) && (error.code === 'ENOENT'))
        return [];
      throw error;
    }
  };
}

//endregion The aws program
