/**
 The direct Amazon reads' tests without a network: the credential provider
 against a stand-in `aws`, and the signed request and seven readers against a
 small HTTP server on 127.0.0.1 with recorded answers whose identifiers are
 made up.

 @module
 */

import {
  createServer,
  type IncomingMessage,
  type ServerResponse,
} from 'node:http';
import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import {
  amazonCodeOf,
  AWS_API_URL_ENV,
  awsRetryPauseMs,
  createAwsCredentialsProvider,
  describeAwsInstances,
  describeAwsInstanceTypes,
  describeAwsRegions,
  describeAwsSpotPriceHistory,
  getAwsDefaultServiceQuota,
  getAwsProducts,
  listAwsServiceQuotas,
  parseEc2Answer,
  refusalWords,
  sendAwsRequest,
  type AwsCredentialsProvider,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import { it, } from '../../fixture.test-limits.ts';
import {
  CUT_OFF_REGIONS_XML,
  DEFAULT_QUOTA_JSON,
  EMPTY_INSTANCES_XML,
  EMPTY_REGIONS_XML,
  ENTITY_REGIONS_XML,
  EXTERNAL_ENTITY_XML,
  INSTANCES_XML,
  INSTANCE_TYPES_PAGE_ONE_XML,
  INSTANCE_TYPES_PAGE_TWO_XML,
  MADE_UP_ACCESS_KEY,
  MADE_UP_ACCOUNT,
  MADE_UP_SECRET_KEY,
  MADE_UP_SESSION_TOKEN,
  PRODUCTS_PAGE_ONE_JSON,
  PRODUCTS_PAGE_TWO_JSON,
  QUOTAS_PAGE_ONE_JSON,
  QUOTAS_PAGE_TWO_JSON,
  REFUSAL_JSON,
  REFUSAL_XML,
  REGIONS_XML,
  SPOT_PRICES_XML,
  THROTTLING_JSON,
} from './fixture.aws-direct-answers.ts';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';

//region Helpers

/**
 Fixed credentials handed to reader tests, so no provider or `aws` runs.
 */
const TEST_CREDENTIALS: AwsCredentialsProvider = {
  get: async function get() {
    return {
      accessKeyId: MADE_UP_ACCESS_KEY,
      expiresAtMs: Date.now() + 3_600_000,
      secretAccessKey: MADE_UP_SECRET_KEY,
      sessionToken: MADE_UP_SESSION_TOKEN,
    };
  },
};

/**
 One request the local server received.
 */
type ServerRequest = {
  readonly body: string;
  readonly headers: IncomingMessage['headers'];
  readonly method: string;
  readonly url: string;
};

/**
 What the local server answers.
 */
type ServerAnswer = {
  readonly body: string;
  /**
   Whether the connection drops instead of answering.
   */
  readonly drop?: boolean;
  readonly headers?: Readonly<Record<string, string>>;
  readonly status?: number;
};

/**
 A local HTTP server on 127.0.0.1 that records requests and answers by handler.
 */
type LocalServer = AsyncDisposable & {
  readonly requests: ServerRequest[];
  readonly url: string;
};

/**
 One recorded request at the given index.

 @param index - zero-based index in the server's records

 @param server - local server

 @returns the recorded request

 @throws when the server recorded no request at that index
 */
function requestAt({
  index,
  server,
}: {
  readonly index: number;
  readonly server: LocalServer;
},): ServerRequest {
  const request = server.requests.at(index,);
  if (request === undefined) {
    throw new Error('the local server recorded no request at that index',);
  }
  return request;
}

/**
 Starts a local server answering each request from one function.

 @param answer - function giving the answer of the nth request

 @returns the server, its URL and recorded requests
 */
async function startLocalServer(answer: (request: ServerRequest, index: number,) => ServerAnswer | Promise<ServerAnswer>,): Promise<LocalServer> {
  /**
   Requests received so far.
   */
  const requests: ServerRequest[] = [];
  /**
   Serves one recorded request and writes its answer.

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
     Recorded request.
     */
    const recorded: ServerRequest = {
      body: Buffer.concat(chunks,)
        .toString('utf8',),
      headers: request.headers,
      method: request.method ?? '',
      url: request.url ?? '',
    };
    requests.push(recorded,);
    /**
     Answer of the handler.
     */
    const reply = await answer(
      recorded,
      requests.length - 1,
    );
    if (reply.drop === true) {
      request.socket.destroy();
      return;
    }
    response.writeHead(
      reply.status ?? 200,
      reply.headers ?? { 'content-type': 'text/plain', },
    );
    response.end(reply.body,);
  }
  /**
   HTTP server.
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
    [Symbol.asyncDispose]: async function close() {
      await new Promise<void>(function end(resolve,) {
        server.close(function closed() {
          resolve();
        },);
      },);
    },
    requests,
    url: `http://127.0.0.1:${String(address.port,)}`,
  };
}

/**
 Sentinel recording that a variable was absent before the case.
 */
const ABSENT_ENV: unique symbol = Symbol('environment variable absent before the case');

/**
 Sentinel asking one case to remove a variable.
 */
const REMOVE_ENV: unique symbol = Symbol('remove environment variable for the case');

/**
 Sets or removes environment variables for one case and restores them.

 @param values - variables to set, or {@link REMOVE_ENV} to remove

 @param work - the case

 @returns what the case returned
 */
async function withEnv<const Result,>(
  values: Readonly<Record<string, string | typeof REMOVE_ENV>>,
  work: () => Promise<Result>,
): Promise<Result> {
  /**
   Values before the case.
   */
  const saved = new Map<string, string | typeof ABSENT_ENV>();
  for (const [
    key,
    value,
  ] of Object.entries(values,)) {
    saved.set(
      key,
      process.env[key] ?? ABSENT_ENV,
    );
    if (value === REMOVE_ENV) {
      Reflect.deleteProperty(
        process.env,
        key,
      );
    }
    else {
      process.env[key] = value;
    }
  }
  /**
   Restores every variable the case changed.

   @returns nothing
   */
  function restore(): void {
    for (const [
      key,
      value,
    ] of saved) {
      if (value === ABSENT_ENV) {
        Reflect.deleteProperty(
          process.env,
          key,
        );
      }
      else {
        process.env[key] = value;
      }
    }
  }
  try {
    const result = await work();
    restore();
    return result;
  }
  catch (error: unknown) {
    restore();
    throw error;
  }
}

/**
 The stand-in command environment for the credentials provider.

 @param sandbox - temporary folder

 @param options - what the stand-in prints and counts

 @returns the variables

 @example
 ```ts
 const env = await credStandInEnv({ sandbox, ... });
 ```
 */
async function credStandInEnv({
  failText,
  outputText,
  sandbox,
}: {
  readonly failText?: string;
  readonly outputText?: string;
  readonly sandbox: Sandbox;
},): Promise<Record<string, string>> {
  /**
   Folder holding this case's stand-in files.
   */
  const dir = join(
    sandbox.home,
    'credentials-stand-in',
  );
  await mkdir(
    dir,
    { recursive: true, },
  );
  /**
   File the stand-in appends one line to per call.
   */
  const countFile = join(
    dir,
    'calls.txt',
  );
  /**
   Variables the stand-in reads.
   */
  const env: Record<string, string> = {
    MVM_AWS_COMMAND: JSON.stringify([
      STAND_IN_RUNTIME,
      join(
        import.meta.dirname,
        'fixture.aws-credentials-stand-in.ts',
      ),
    ],),
    MVM_FAKE_CRED_COUNT: countFile,
  };
  if (outputText !== undefined) {
    /**
     File holding the stand-in's standard output.
     */
    const outputFile = join(
      dir,
      'stdout.json',
    );
    await writeFile(
      outputFile,
      outputText,
    );
    env.MVM_FAKE_CRED_OUTPUT_FILE = outputFile;
  }
  if (failText !== undefined) {
    /**
     File holding the stand-in's standard error.
     */
    const failFile = join(
      dir,
      'stderr.txt',
    );
    await writeFile(
      failFile,
      failText,
    );
    env.MVM_FAKE_CRED_FAIL_FILE = failFile;
    env.MVM_FAKE_CRED_FAIL_STATUS = '255';
  }
  return env;
}

/**
 Credentials JSON as `aws configure export-credentials` prints it.

 @param expiresAtMs - moment the credentials stop working

 @returns printed JSON

 @example
 ```ts
 credsJson(Date.now() + 600_000);
 ```
 */
function credsJson(expiresAtMs: number,): string {
  return JSON.stringify({
    AccessKeyId: MADE_UP_ACCESS_KEY,
    Expiration: new Date(expiresAtMs,)
      .toISOString(),
    SecretAccessKey: MADE_UP_SECRET_KEY,
    SessionToken: MADE_UP_SESSION_TOKEN,
    Version: 1,
  },);
}

/**
 Whether a value is an array of unknown entries.

 @param value - value to check

 @returns whether it is an array
 */
function isUnknownArray(value: unknown,): value is readonly unknown[] {
  return Array.isArray(value,);
}

/**
 Parses one JSON fixture object.

 @param text - JSON text

 @returns its parsed object
 */
function parseJsonObject(text: string,): Record<string, unknown> {
  const parsed: unknown = JSON.parse(text,);
  if (!isRecord(parsed,)) {
    throw new Error('fixture is not a JSON object',);
  }
  return parsed;
}

/**
 Reads one array property of a JSON fixture object.

 @param text - JSON text

 @param key - property name holding the array

 @returns the array
 */
function jsonListProperty({
  key,
  text,
}: {
  readonly key: string;
  readonly text: string;
},): readonly unknown[] {
  const value = parseJsonObject(text,)[key];
  if (!isUnknownArray(value,)) {
    throw new Error('fixture property is not an array',);
  }
  return value;
}

/**
 Count of lines the stand-in wrote.

 @param sandbox - temporary folder

 @returns number of calls recorded
 */
async function standInCalls(sandbox: Sandbox,): Promise<number> {
  try {
    /**
     Text of the call record.
     */
    const text = await readFile(
      join(
        sandbox.home,
        'credentials-stand-in',
        'calls.txt',
      ),
      'utf8',
    );
    return text.trim()
      .split('\n',)
      .length;
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error) && (error.code === 'ENOENT'))
      return 0;
    throw error;
  }
}

//endregion Helpers

//region Credentials tests

/**
 What the installed CLI prints when an SSO session has ended, as its source
 forms it.
 */
const EXPIRED_SESSION_STDERR = `Unable to retrieve credentials: The SSO session associated with this profile has expired or is otherwise invalid. To refresh this SSO session run aws sso login with the corresponding profile.`;

/**
 What the installed CLI prints when its SSO token expired and refresh failed.
 */
const EXPIRED_TOKEN_STDERR = `Unable to retrieve credentials: Error when retrieving token from sso: Token has expired and refresh failed`;

/**
 What the installed CLI prints when no SSO token was found.
 */
const NO_TOKEN_STDERR = `Unable to retrieve credentials: Error loading SSO Token: The SSO session token associated with profile=mvm was not found or is invalid.`;

/**
 What the installed CLI prints when the profile is not configured.
 */
const MISSING_PROFILE_STDERR = `Unable to retrieve credentials: The config profile (mvm) could not be found`;

const SIGNED_OUT_MESSAGE = 'nobody is signed in to AWS: type `aws sso login --profile mvm`, or first `aws configure sso --profile mvm` if this computer was never set up for it';
const ENDED_MESSAGE = 'the AWS sign-in has ended: type `aws sso login --profile mvm`';
const PROFILE_MESSAGE = 'no AWS profile of the asked name is set up: type `aws configure sso --profile mvm` (mvm uses mvm unless MVM_AWS_PROFILE names another)';

await describe({
  name: 'aws credentials and direct requests',
  concurrency: 1,
  children: [
    //region Credential provider

    it({
      name: 'asks once for many concurrent callers and keeps the answer until shortly before Expiration',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Expiration ten minutes away: outside the five-minute renewal window.
         */
        const expiresAtMs = Date.now() + 600_000;
        /**
         Stand-in environment.
         */
        const env = await credStandInEnv({
          outputText: credsJson(expiresAtMs,),
          sandbox,
        },);
        await withEnv({
          ...env,
          MVM_AWS_CALL_DEADLINE_MS: REMOVE_ENV,
          MVM_AWS_PROFILE: REMOVE_ENV,
          MVM_FAKE_CRED_DELAY_MS: '100',
        }, async () => {
          /**
           Provider built for this case, with its own memory.
           */
          const provider = createAwsCredentialsProvider();
          /**
           Answers of five callers that start together.
           */
          const answers = await Promise.all([
            provider.get(),
            provider.get(),
            provider.get(),
            provider.get(),
            provider.get(),
          ],);
          for (const answer of answers) {
            expect(answer.accessKeyId,).toBe(MADE_UP_ACCESS_KEY,);
            expect(answer.secretAccessKey,).toBe(MADE_UP_SECRET_KEY,);
            expect(answer.sessionToken,).toBe(MADE_UP_SESSION_TOKEN,);
            expect(answer.expiresAtMs,).toBe(expiresAtMs,);
          }
          await provider.get();
          expect(await standInCalls(sandbox,),).toBe(1,);
        },);
      },
    },),

    it({
      name: 'asks again when the held credentials are within five minutes of Expiration',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Expiration four minutes away: inside the five-minute renewal window.
         */
        const expiresAtMs = Date.now() + 240_000;
        /**
         Stand-in environment.
         */
        const env = await credStandInEnv({
          outputText: credsJson(expiresAtMs,),
          sandbox,
        },);
        await withEnv(env, async () => {
          /**
           Provider built for this case.
           */
          const provider = createAwsCredentialsProvider();
          await provider.get();
          await provider.get();
          expect(await standInCalls(sandbox,),).toBe(2,);
        },);
      },
    },),

    ...([
      {
        expected: ENDED_MESSAGE,
        name: 'expired SSO session gives today\'s ended message',
        text: EXPIRED_SESSION_STDERR,
      },
      {
        expected: ENDED_MESSAGE,
        name: 'expired token and failed refresh give today\'s ended message',
        text: EXPIRED_TOKEN_STDERR,
      },
      {
        expected: SIGNED_OUT_MESSAGE,
        name: 'missing SSO token gives today\'s nobody-signed-in message',
        text: NO_TOKEN_STDERR,
      },
      {
        expected: PROFILE_MESSAGE,
        name: 'missing profile gives today\'s no-profile message',
        text: MISSING_PROFILE_STDERR,
      },
    ] as const).map(function mapFailureCase(testCase,) {
      return it({
        name: testCase.name,
        fn: async () => {
          await using sandbox = await createSandbox({},);
          /**
           Stand-in environment printing the CLI's stderr.
           */
          const env = await credStandInEnv({
            failText: testCase.text,
            sandbox,
          },);
          await withEnv(env, async () => {
            /**
             Error the provider threw, when it threw.
             */
            let caught: unknown;
            try {
              await createAwsCredentialsProvider()
                .get();
            }
            catch (error: unknown) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).name,).toBe('AwsSignInError',);
            expect((caught as Error).message,).toBe(testCase.expected,);
          },);
        },
      },);
    },),

    it({
      name: 'refuses JSON that is not usable credentials without repeating it',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Stand-in output holding a secret value in an unusable shape.
         */
        const printed = JSON.stringify({
          AccessKeyId: MADE_UP_ACCESS_KEY,
          SecretAccessKey: MADE_UP_SECRET_KEY,
          SessionToken: MADE_UP_SESSION_TOKEN,
        },);
        /**
         Stand-in environment.
         */
        const env = await credStandInEnv({
          outputText: printed,
          sandbox,
        },);
        await withEnv(env, async () => {
          /**
           Error thrown by the provider.
           */
          let caught: unknown;
          try {
            await createAwsCredentialsProvider()
              .get();
          }
          catch (error: unknown) {
            caught = error;
          }
          expect((caught as Error).name,).toBe('AwsCallError',);
          expect((caught as Error).message,).toBe('aws configure export-credentials printed something that is not usable credentials',);
          expect((caught as Error).message,).not.toContain(MADE_UP_SECRET_KEY,);
        },);
      },
    },),

    it({
      name: 'reports the credential command deadline with the CLI call\'s words',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Stand-in environment with a delay past a 30 ms deadline.
         */
        const env = await credStandInEnv({
          outputText: credsJson(Date.now() + 600_000,),
          sandbox,
        },);
        await withEnv({
          ...env,
          MVM_AWS_CALL_DEADLINE_MS: '30',
          MVM_FAKE_CRED_DELAY_MS: '1000',
        }, async () => {
          /**
           Error thrown by the provider.
           */
          let caught: unknown;
          try {
            await createAwsCredentialsProvider()
              .get();
          }
          catch (error: unknown) {
            caught = error;
          }
          expect((caught as Error).name,).toBe('AwsCallError',);
          expect((caught as Error).message,).toBe('aws configure export-credentials did not finish before its 30ms deadline; set MVM_AWS_CALL_DEADLINE_MS to give it longer',);
        },);
      },
    },),

    //endregion Credential provider

    //region Signed request

    it({
      name: 'signs a POST with aws4fetch headers and returns its body',
      fn: async () => {
        await using server = await startLocalServer(function answer() {
          return {
            body: '{"ok":true}',
            headers: { 'content-type': 'application/json', },
          };
        },);
        await withEnv({ [AWS_API_URL_ENV]: server.url, }, async () => {
          /**
           Answer of one signed request.
           */
          const answer = await sendAwsRequest({
            body: '{"ServiceCode":"ec2"}',
            credentials: TEST_CREDENTIALS,
            operation: 'GetAWSDefaultServiceQuota',
            protocol: 'json',
            read: true,
            region: 'us-east-1',
            service: 'servicequotas',
            target: 'ServiceQuotasV20190624.GetAWSDefaultServiceQuota',
            what: 'service-quotas get-aws-default-service-quota in us-east-1',
          },);
          expect(answer.status,).toBe(200,);
          expect(answer.text,).toBe('{"ok":true}',);
        },);
        expect(server.requests,).toHaveLength(1,);
        /**
         Recorded request.
         */
        const request = requestAt({ index: 0, server, },);
        expect(request.method,).toBe('POST',);
        expect(request.url,).toBe('/servicequotas/us-east-1',);
        expect(request.body,).toBe('{"ServiceCode":"ec2"}',);
        expect(request.headers['content-type'],).toBe('application/x-amz-json-1.1',);
        expect(request.headers['x-amz-target'],).toBe('ServiceQuotasV20190624.GetAWSDefaultServiceQuota',);
        // oxlint-disable-next-line no-restricted-syntax/no-regex -- one anchored AWS signature header with fixed fields and no nested quantifier
        expect(String(request.headers.authorization,)).toMatch(/^AWS4-HMAC-SHA256 Credential=made-up-access-key-id\/\d{8}\/us-east-1\/servicequotas\/aws4_request, SignedHeaders=[^,]+, Signature=[0-9a-f]{64}$/u,);
        expect(request.headers['x-amz-security-token'],).toBe(MADE_UP_SESSION_TOKEN,);
      },
    },),

    it({
      name: 'ends a request at its deadline with the CLI call\'s words',
      fn: async () => {
        await using server = await startLocalServer(async function answer() {
          await new Promise(function hold(resolve,) {
            setTimeout(
              resolve,
              500,
            );
          },);
          return { body: '{}', };
        },);
        await withEnv({
          [AWS_API_URL_ENV]: server.url,
          MVM_AWS_CALL_DEADLINE_MS: '40',
        }, async () => {
          /**
           Error thrown by the request.
           */
          let caught: unknown;
          try {
            await sendAwsRequest({
              body: '{}',
              credentials: TEST_CREDENTIALS,
              operation: 'ListServiceQuotas',
              protocol: 'json',
              read: true,
              region: 'us-east-1',
              service: 'servicequotas',
              target: 'ServiceQuotasV20190624.ListServiceQuotas',
              what: 'service-quotas list-service-quotas in us-east-1',
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect((caught as Error).name,).toBe('AwsUncertainError',);
          expect((caught as Error).message,).toBe('aws service-quotas list-service-quotas in us-east-1 did not finish before its 40ms deadline; set MVM_AWS_CALL_DEADLINE_MS to give it longer',);
        },);
      },
    },),

    it({
      name: 'ends a request when the caller\'s signal aborts',
      fn: async () => {
        await using server = await startLocalServer(async function answer() {
          await new Promise(function hold(resolve,) {
            setTimeout(
              resolve,
              500,
            );
          },);
          return { body: '{}', };
        },);
        await withEnv({ [AWS_API_URL_ENV]: server.url, }, async () => {
          /**
           Controller that aborts the request.
           */
          const controller = new AbortController();
          controller.abort();
          /**
           Error thrown by the request.
           */
          let caught: unknown;
          try {
            await sendAwsRequest({
              body: '{}',
              credentials: TEST_CREDENTIALS,
              operation: 'ListServiceQuotas',
              protocol: 'json',
              read: true,
              region: 'us-east-1',
              service: 'servicequotas',
              signal: controller.signal,
              target: 'ServiceQuotasV20190624.ListServiceQuotas',
              what: 'service-quotas list-service-quotas in us-east-1',
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect((caught as Error).name,).toBe('AwsUncertainError',);
          expect((caught as Error).message,).toContain('did not finish before its',);
        },);
      },
    },),

    it({
      name: 'asks a read again after a 5xx with the growing pause, and a write never',
      fn: async () => {
        await using server = await startLocalServer(function answer(request, index,) {
          if ((request.body.includes('DescribeRegions',)) || (index < 1))
            return {
              body: index < 1 ? '<Response><Errors><Error><Code>InternalError</Code><Message>try later</Message></Error></Errors></Response>' : '{}',
              status: index < 1 ? 500 : 200,
            };
          return { body: '{}', };
        },);
        /**
         Pauses the request recorded.
         */
        const pauses: number[] = [];
        await withEnv({ [AWS_API_URL_ENV]: server.url, }, async () => {
          /**
           Answer after one retry.
           */
          const answer = await sendAwsRequest({
            body: 'Action=DescribeRegions&Version=2016-11-15',
            credentials: TEST_CREDENTIALS,
            operation: 'DescribeRegions',
            pause: async function record(milliseconds,) {
              pauses.push(milliseconds,);
            },
            protocol: 'query',
            read: true,
            region: 'us-east-1',
            service: 'ec2',
            what: 'ec2 describe-regions in us-east-1',
          },);
          expect(answer.status,).toBe(200,);
        },);
        expect(server.requests,).toHaveLength(2,);
        expect(pauses,).toEqual([1_000,],);
      },
    },),

    it({
      name: 'asks a read again after its connection dropped, and a write never',
      fn: async () => {
        await using server = await startLocalServer(function answer(request, index,) {
          return {
            body: '{}',
            drop: (index < 1) || request.body.includes('RunInstances',),
          };
        },);
        /**
         Pauses the requests recorded.
         */
        const pauses: number[] = [];
        /**
         What both requests share.
         */
        const shared = {
          credentials: TEST_CREDENTIALS,
          pause: async function record(milliseconds: number,) {
            pauses.push(milliseconds,);
          },
          protocol: 'query',
          region: 'us-east-1',
          service: 'ec2',
        } as const;
        await withEnv({ [AWS_API_URL_ENV]: server.url, }, async () => {
          /**
           Answer after one dropped connection.
           */
          const answer = await sendAwsRequest({
            ...shared,
            body: 'Action=DescribeRegions&Version=2016-11-15',
            operation: 'DescribeRegions',
            read: true,
            what: 'ec2 describe-regions in us-east-1',
          },);
          expect(answer.status,).toBe(200,);
          expect(server.requests,).toHaveLength(2,);
          expect(pauses,).toEqual([1_000,],);
          /**
           What the write ended with.
           */
          let refused: unknown;
          try {
            await sendAwsRequest({
              ...shared,
              body: 'Action=RunInstances&Version=2016-11-15',
              operation: 'RunInstances',
              read: false,
              what: 'ec2 run-instances in us-east-1',
            },);
          }
          catch (error: unknown) {
            refused = error;
          }
          expect(String(refused,),).toContain('got no answer',);
          expect(server.requests,).toHaveLength(3,);
          expect(pauses,).toHaveLength(1,);
        },);
      },
    },),

    it({
      name: 'grows the pause on repeated throttling and stops asking a write',
      fn: async () => {
        await using server = await startLocalServer(function answer() {
          return {
            body: THROTTLING_JSON,
            headers: { 'content-type': 'application/x-amz-json-1.1', },
            status: 400,
          };
        },);
        /**
         Pauses the read recorded.
         */
        const pauses: number[] = [];
        await withEnv({ [AWS_API_URL_ENV]: server.url, }, async () => {
          /**
           Error thrown after all attempts.
           */
          let caught: unknown;
          try {
            await sendAwsRequest({
              body: '{}',
              credentials: TEST_CREDENTIALS,
              operation: 'GetProducts',
              pause: async function record(milliseconds,) {
                pauses.push(milliseconds,);
              },
              protocol: 'json',
              read: true,
              region: 'us-east-1',
              service: 'pricing',
              target: 'AWSPriceListService.GetProducts',
              what: 'pricing get-products in us-east-1',
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect((caught as Error).message,).toContain('(ThrottlingException)',);
        },);
        expect(server.requests,).toHaveLength(10,);
        expect(pauses,).toEqual([
          1_000,
          2_000,
          4_000,
          8_000,
          16_000,
          20_000,
          20_000,
          20_000,
          20_000,
        ],);
        /**
         Requests before the write case.
         */
        const beforeWrite = server.requests.length;
        await withEnv({ [AWS_API_URL_ENV]: server.url, }, async () => {
          /**
           Error thrown by the write.
           */
          let caught: unknown;
          try {
            await sendAwsRequest({
              body: '{}',
              credentials: TEST_CREDENTIALS,
              operation: 'GetProducts',
              pause: async function fail() {
                throw new Error('a write must not pause',);
              },
              protocol: 'json',
              read: false,
              region: 'us-east-1',
              service: 'pricing',
              target: 'AWSPriceListService.GetProducts',
              what: 'pricing get-products in us-east-1',
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect((caught as Error).message,).toContain('(ThrottlingException)',);
        },);
        expect(server.requests.length - beforeWrite,).toBe(1,);
        expect(awsRetryPauseMs(1,),).toBe(1_000,);
        expect(awsRetryPauseMs(2,),).toBe(2_000,);
        expect(awsRetryPauseMs(20,),).toBe(20_000,);
      },
    },),

    it({
      name: 'makes the first retry pause real, not only recorded',
      fn: async () => {
        await using server = await startLocalServer(function answer(_request, index,) {
          return (index === 0)
            ? {
              body: '<Response><Errors><Error><Code>ServiceUnavailable</Code><Message>busy</Message></Error></Errors></Response>',
              status: 503,
            }
            : {
              body: '{}',
              headers: { 'content-type': 'application/json', },
            };
        },);
        await withEnv({ [AWS_API_URL_ENV]: server.url, }, async () => {
          /**
           Moment the request started.
           */
          const startedAt = performance.now();
          await sendAwsRequest({
            body: '{}',
            credentials: TEST_CREDENTIALS,
            operation: 'ListServiceQuotas',
            protocol: 'json',
            read: true,
            region: 'us-east-1',
            service: 'servicequotas',
            target: 'ServiceQuotasV20190624.ListServiceQuotas',
            what: 'service-quotas list-service-quotas in us-east-1',
          },);
          expect(performance.now() - startedAt,).toBeGreaterThanOrEqual(900,);
        },);
        expect(server.requests,).toHaveLength(2,);
      },
    },),

    it({
      name: 'turns an XML refusal into today\'s masked call error and a JSON auth code into the sign-in error',
      fn: async () => {
        await using xmlServer = await startLocalServer(function answer() {
          return {
            body: REFUSAL_XML,
            status: 400,
          };
        },);
        await withEnv({ [AWS_API_URL_ENV]: xmlServer.url, }, async () => {
          /**
           Error thrown by the XML refusal.
           */
          let caught: unknown;
          try {
            await sendAwsRequest({
              body: 'Action=DescribeRegions&Version=2016-11-15',
              credentials: TEST_CREDENTIALS,
              operation: 'DescribeRegions',
              protocol: 'query',
              read: true,
              region: 'us-east-1',
              service: 'ec2',
              what: 'ec2 describe-regions in us-east-1',
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect((caught as Error).name,).toBe('AwsCallError',);
          expect((caught as Error).message,).toContain('(InvalidGroup.Duplicate)',);
          expect((caught as Error).message,).toContain('The group for <masked> with <masked> already exists',);
          expect((caught as Error).message,).not.toContain(MADE_UP_ACCOUNT,);
          expect((caught as Error).message,).not.toContain('arn:aws',);
          expect(amazonCodeOf((caught as Error).message,),).toBe('InvalidGroup.Duplicate',);
        },);
        await using jsonServer = await startLocalServer(function answer() {
          return {
            body: REFUSAL_JSON,
            headers: { 'content-type': 'application/x-amz-json-1.1', },
            status: 400,
          };
        },);
        await withEnv({ [AWS_API_URL_ENV]: jsonServer.url, }, async () => {
          /**
           Error thrown by the JSON refusal.
           */
          let caught: unknown;
          try {
            await sendAwsRequest({
              body: '{}',
              credentials: TEST_CREDENTIALS,
              operation: 'ListServiceQuotas',
              protocol: 'json',
              read: true,
              region: 'us-east-1',
              service: 'servicequotas',
              target: 'ServiceQuotasV20190624.ListServiceQuotas',
              what: 'service-quotas list-service-quotas in us-east-1',
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect((caught as Error).name,).toBe('AwsSignInError',);
          expect((caught as Error).message,).toBe(ENDED_MESSAGE,);
        },);
        expect(refusalWords({
          body: '{"__type":"com.amazonaws.pricing#ValidationException:http","message":"bad"}',
          protocol: 'json',
          status: 400,
        },),).toEqual({
          code: 'ValidationException',
          message: 'bad',
        },);
        expect(refusalWords({
          body: '{"message":"bad"}',
          protocol: 'json',
          status: 400,
        },).code,).toBe('400',);
      },
    },),

    //endregion Signed request

    //region Readers

    it({
      name: 'reads regions through the signed query protocol with the CLI shape',
      fn: async () => {
        await using server = await startLocalServer(function answer() {
          return {
            body: REGIONS_XML,
            headers: { 'content-type': 'text/xml', },
          };
        },);
        await withEnv({ [AWS_API_URL_ENV]: server.url, }, async () => {
          /**
           Regions answer.
           */
          const answer = await describeAwsRegions({
            credentials: TEST_CREDENTIALS,
            region: 'us-east-1',
          },);
          expect(answer,).toEqual({
            Regions: [
              {
                Endpoint: 'ec2.us-east-1.amazonaws.com',
                Geography: [{ Name: 'United States', },],
                OptInStatus: 'opt-in-not-required',
                RegionName: 'us-east-1',
              },
              {
                Endpoint: 'ec2.eu-west-1.amazonaws.com',
                Geography: [{ Name: 'Europe', },],
                OptInStatus: 'opt-in-not-required',
                RegionName: 'eu-west-1',
              },
            ],
          },);
        },);
        expect(requestAt({ index: 0, server, },).body,).toBe('Action=DescribeRegions&Version=2016-11-15',);
      },
    },),

    it({
      name: 'follows pages on instance types, keeps list order and converts numbers and booleans',
      fn: async () => {
        await using server = await startLocalServer(function answer(_request, index,) {
          return {
            body: (index === 0) ? INSTANCE_TYPES_PAGE_ONE_XML : INSTANCE_TYPES_PAGE_TWO_XML,
            headers: { 'content-type': 'text/xml', },
          };
        },);
        await withEnv({ [AWS_API_URL_ENV]: server.url, }, async () => {
          /**
           Instance types answer.
           */
          const answer = await describeAwsInstanceTypes({
            credentials: TEST_CREDENTIALS,
            includeUnsupportedInRegion: true,
            region: 'us-east-1',
          },);
          expect(answer,).toEqual({
            InstanceTypes: [
              {
                BareMetal: false,
                BurstablePerformanceSupported: false,
                CurrentGeneration: true,
                FreeTierEligible: false,
                Hypervisor: 'nitro',
                InstanceType: 'm7i.large',
                MemoryInfo: { SizeInMiB: 8_192, },
                ProcessorInfo: {
                  SupportedArchitectures: ['x86_64',],
                  SustainedClockSpeedInGhz: 2.7,
                },
                SupportedBootModes: [],
                SupportedRootDeviceTypes: ['ebs',],
                SupportedUsageClasses: ['on-demand', 'spot',],
                SupportedVirtualizationTypes: ['hvm',],
                VCpuInfo: {
                  DefaultCores: 1,
                  DefaultThreadsPerCore: 2,
                  DefaultVCpus: 2,
                },
              },
              {
                BurstablePerformanceSupported: true,
                InstanceType: 't4g.nano',
                MemoryInfo: { SizeInMiB: 512, },
                ProcessorInfo: { SupportedArchitectures: ['arm64',], },
                SupportedUsageClasses: ['on-demand', 'spot',],
                SupportedVirtualizationTypes: ['hvm',],
                VCpuInfo: { DefaultVCpus: 2, },
              },
            ],
          },);
          /**
           Answer as a record, for the absent next token check.
           */
          const record = answer as Record<string, unknown>;
          expect(record.NextToken,).toBeUndefined();
        },);
        expect(server.requests,).toHaveLength(2,);
        expect(requestAt({ index: 0, server, },).body,).toContain('IncludeUnsupportedInRegion=true',);
        expect(requestAt({ index: 1, server, },).body,).toContain('NextToken=page-2',);
      },
    },),

    it({
      name: 'reads spot prices with since in the form mvm keeps today',
      fn: async () => {
        await using server = await startLocalServer(function answer() {
          return {
            body: SPOT_PRICES_XML,
            headers: { 'content-type': 'text/xml', },
          };
        },);
        await withEnv({ [AWS_API_URL_ENV]: server.url, }, async () => {
          /**
           Spot price answer.
           */
          const answer = await describeAwsSpotPriceHistory({
            credentials: TEST_CREDENTIALS,
            instanceTypes: ['m7i.large',],
            region: 'us-east-1',
            startTime: '2026-12-26T12:00:00.000Z',
          },);
          expect(answer,).toEqual({
            SpotPriceHistory: [
              {
                AvailabilityZone: 'us-east-1a',
                InstanceType: 'm7i.large',
                ProductDescription: 'Linux/UNIX',
                SpotPrice: '0.042400',
                Timestamp: '2026-12-26T12:00:00+00:00',
              },
              {
                AvailabilityZone: 'us-east-1b',
                InstanceType: 'm7i.large',
                ProductDescription: 'Linux/UNIX',
                SpotPrice: '0.043100',
                Timestamp: '2026-12-26T12:30:00.500000+00:00',
              },
            ],
          },);
        },);
        expect(requestAt({ index: 0, server, },).body,).toBe('Action=DescribeSpotPriceHistory&Version=2016-11-15&StartTime=2026-12-26T12%3A00%3A00.000Z&ProductDescription.1=Linux%2FUNIX&InstanceType.1=m7i.large',);
      },
    },),

    it({
      name: 'reads instances with their filters, keeping a tag value "true" as text',
      fn: async () => {
        await using server = await startLocalServer(function answer() {
          return {
            body: INSTANCES_XML,
            headers: { 'content-type': 'text/xml', },
          };
        },);
        await withEnv({ [AWS_API_URL_ENV]: server.url, }, async () => {
          /**
           Instances answer.
           */
          const answer = await describeAwsInstances({
            credentials: TEST_CREDENTIALS,
            filters: [
              {
                name: 'tag:mvm',
                values: ['true',],
              },
              {
                name: 'instance-state-name',
                values: ['pending', 'running',],
              },
            ],
            region: 'us-east-1',
          },);
          /**
           Answer as a record.
           */
          const record = answer as {
            Reservations: {
              Instances: {
                CpuOptions: { CoreCount: number; ThreadsPerCore: number };
                LaunchTime: string;
                Tags: { Key: string; Value: unknown }[];
              }[];
            }[];
          };
          expect(record.Reservations,).toHaveLength(1,);
          /**
           The one machine.
           */
          const reservation = record.Reservations.at(0,);
          if (reservation === undefined) {
            throw new Error('answer held no reservation',);
          }
          const machine = reservation.Instances.at(0,);
          if (machine === undefined) {
            throw new Error('reservation held no instance',);
          }
          expect(machine.CpuOptions,).toEqual({
            CoreCount: 1,
            ThreadsPerCore: 2,
          },);
          expect(machine.LaunchTime,).toBe('2026-12-26T10:00:00+00:00',);
          const narrowTag = machine.Tags.find(function named(tag,) {
            return tag.Key === 'mvm:narrow';
          },);
          if (narrowTag === undefined) {
            throw new Error('machine held no narrow tag',);
          }
          expect(narrowTag.Value,).toBe('true',);
          expect(machine.Tags,).toHaveLength(2,);
        },);
        /**
         First recorded request.
         */
        const request = requestAt({ index: 0, server, },);
        expect(request.body,).toContain('Filter.1.Name=tag%3Amvm',);
        expect(request.body,).toContain('Filter.1.Value.1=true',);
        expect(request.body,).toContain('Filter.2.Value.2=running',);
      },
    },),

    it({
      name: 'decodes a standard entity and refuses an external entity, empty list, empty instances, single item list and cut-off XML',
      fn: async () => {
        expect(parseEc2Answer({
          operation: 'DescribeRegions',
          text: ENTITY_REGIONS_XML,
          what: 'ec2 describe-regions in us-east-1',
        },),).toEqual({
          Regions: [{ RegionName: 'us-east-1 & eu-west-1 <x>', },],
        },);
        expect(parseEc2Answer({
          operation: 'DescribeRegions',
          text: EMPTY_REGIONS_XML,
          what: 'ec2 describe-regions in us-east-1',
        },),).toEqual({ Regions: [], },);
        expect(parseEc2Answer({
          operation: 'DescribeInstances',
          text: EMPTY_INSTANCES_XML,
          what: 'ec2 describe-instances in us-east-1',
        },),).toEqual({ Reservations: [], },);
        for (const text of [
          EXTERNAL_ENTITY_XML,
          CUT_OFF_REGIONS_XML,
        ]) {
          /**
           Error thrown for the hostile XML.
           */
          let caught: unknown;
          try {
            parseEc2Answer({
              operation: 'DescribeRegions',
              text,
              what: 'ec2 describe-regions in us-east-1',
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect((caught as Error).name,).toBe('AwsCallError',);
          expect((caught as Error).message,).toBe('aws ec2 describe-regions in us-east-1 printed something that is not XML',);
          expect((caught as Error).message,).not.toContain('root:',);
        }
      },
    },),

    it({
      name: 'reads JSON services, merges their pages and refuses a cut-off JSON body',
      fn: async () => {
        await using server = await startLocalServer(function answer(request,) {
          if (request.headers['x-amz-target'] === 'ServiceQuotasV20190624.ListServiceQuotas')
            return {
              body: request.body.includes('quota-page-2') ? QUOTAS_PAGE_TWO_JSON : QUOTAS_PAGE_ONE_JSON,
              headers: { 'content-type': 'application/x-amz-json-1.1', },
            };
          if (request.headers['x-amz-target'] === 'ServiceQuotasV20190624.GetAWSDefaultServiceQuota')
            return {
              body: DEFAULT_QUOTA_JSON,
              headers: { 'content-type': 'application/x-amz-json-1.1', },
            };
          return {
            body: request.body.includes('product-page-2') ? PRODUCTS_PAGE_TWO_JSON : PRODUCTS_PAGE_ONE_JSON,
            headers: { 'content-type': 'application/x-amz-json-1.1', },
          };
        },);
        await withEnv({ [AWS_API_URL_ENV]: server.url, }, async () => {
          /**
           Quotas answer.
           */
          const quotas = await listAwsServiceQuotas({
            credentials: TEST_CREDENTIALS,
            quotaCode: 'L-1216C47A',
            region: 'us-east-1',
          },);
          expect(quotas,).toEqual({ Quotas: [
            ...jsonListProperty({ key: 'Quotas', text: QUOTAS_PAGE_ONE_JSON, }),
            ...jsonListProperty({ key: 'Quotas', text: QUOTAS_PAGE_TWO_JSON, }),
          ], },);
          /**
           Default quota answer.
           */
          const defaultQuota = await getAwsDefaultServiceQuota({
            credentials: TEST_CREDENTIALS,
            quotaCode: 'L-1216C47A',
            region: 'us-east-1',
          },);
          expect(defaultQuota,).toEqual(parseJsonObject(DEFAULT_QUOTA_JSON,),);
          /**
           Products answer.
           */
          const products = await getAwsProducts({
            credentials: TEST_CREDENTIALS,
            filters: [{ field: 'regionCode', value: 'us-east-1', },],
            region: 'us-east-1',
          },);
          expect(products,).toEqual({
            FormatVersion: 'aws_v1',
            PriceList: [
              ...jsonListProperty({ key: 'PriceList', text: PRODUCTS_PAGE_ONE_JSON, }),
              ...jsonListProperty({ key: 'PriceList', text: PRODUCTS_PAGE_TWO_JSON, }),
            ],
          },);
        },);
        expect(server.requests,).toHaveLength(5,);
        expect(String(requestAt({ index: 0, server, },).headers['x-amz-target'],),).toBe('ServiceQuotasV20190624.ListServiceQuotas',);
        expect(requestAt({ index: 1, server, },).body,).toContain('"NextToken":"quota-page-2"',);
        /**
         Pricing request.
         */
        const pricing = requestAt({ index: 3, server, },);
        expect(String(pricing.headers['x-amz-target'],),).toBe('AWSPriceListService.GetProducts',);
        expect(pricing.body,).toBe('{"Filters":[{"Field":"regionCode","Type":"TERM_MATCH","Value":"us-east-1"}],"ServiceCode":"AmazonEC2"}',);
        await using cutServer = await startLocalServer(function answer() {
          return {
            body: '{"Quotas":[',
            headers: { 'content-type': 'application/x-amz-json-1.1', },
          };
        },);
        await withEnv({ [AWS_API_URL_ENV]: cutServer.url, }, async () => {
          /**
           Error thrown for the cut-off JSON.
           */
          let caught: unknown;
          try {
            await listAwsServiceQuotas({
              credentials: TEST_CREDENTIALS,
              quotaCode: 'L-1216C47A',
              region: 'us-east-1',
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect((caught as Error).name,).toBe('AwsCallError',);
          expect((caught as Error).message,).toBe('aws service-quotas list-service-quotas in us-east-1 printed something that is not JSON',);
        },);
      },
    },),

    it({
      name: 'refuses a local API URL that is not loopback',
      fn: async () => {
        await withEnv({ [AWS_API_URL_ENV]: 'https://example.invalid', }, async () => {
          /**
           Error thrown for the bad URL.
           */
          let caught: unknown;
          try {
            await describeAwsRegions({ credentials: TEST_CREDENTIALS, },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect((caught as Error).name,).toBe('AwsCallError',);
          expect((caught as Error).message,).toBe('MVM_AWS_API_URL may name only http://127.0.0.1:<port> or http://localhost:<port>',);
        },);
      },
    },),

    //endregion Readers
  ],
},);
