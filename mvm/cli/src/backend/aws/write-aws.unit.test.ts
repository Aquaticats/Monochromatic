/**
 Controls that one change reaches either the direct HTTPS path or the `aws`
 program, never both, when its answer is uncertain, unreadable or cut off.

 Every answer comes from the local Amazon server or the stand-in `aws` program;
 no account is asked anything.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  ensureAwsRoles,
  writeAws,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  type Sandbox,
  writeExecutable,
} from '../../fixture.cli-harness.ts';
import { it, } from '../../fixture.test-limits.ts';
import {
  MADE_UP_ACCESS_KEY,
  MADE_UP_SECRET_KEY,
  MADE_UP_SESSION_TOKEN,
} from './fixture.aws-direct-answers.ts';
import {
  NO_ANSWER_OVERRIDE,
  startAwsDirectServer,
  type DirectServer,
  type DirectServerOverride,
} from './fixture.aws-direct-server.ts';
import { awsWorldOf, } from './fixture.aws-run-commit.ts';
import {
  prepareAwsWorld,
  type AwsWorld,
} from './fixture.aws-world.ts';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';

//region Helpers

/**
 Sentinel returned by {@link thrownBy} when the work threw nothing.
 */
const NO_ERROR: unique symbol = Symbol('work returned without throwing an error');

/**
 Command words asking for one spot fleet of one machine.

 @param templateId - launch template named

 @returns words after `mvm`'s own
 */
function createFleetArgs(templateId: string,): readonly string[] {
  return [
    'ec2',
    'create-fleet',
    '--type',
    'instant',
    '--target-capacity-specification',
    JSON.stringify({
      DefaultTargetCapacityType: 'spot',
      TotalTargetCapacity: 1,
    },),
    '--spot-options',
    JSON.stringify({ AllocationStrategy: 'price-capacity-optimized', },),
    '--launch-template-configs',
    JSON.stringify([{
      LaunchTemplateSpecification: {
        LaunchTemplateId: templateId,
        Version: '1',
      },
      Overrides: [{ InstanceType: 'm7i.large', },],
    },],),
  ];
}

/**
 Command words asking for one image from one machine.

 @returns words after `mvm`'s own
 */
function createImageArgs(): readonly string[] {
  return [
    'ec2',
    'create-image',
    '--instance-id',
    'i-1',
    '--name',
    'mvm-test-image',
    '--description',
    'made by one test',
    '--no-reboot',
    '--tag-specifications',
    JSON.stringify([
      {
        ResourceType: 'image',
        Tags: [{ Key: 'mvm', Value: 'true', },],
      },
      {
        ResourceType: 'snapshot',
        Tags: [{ Key: 'mvm', Value: 'true', },],
      },
    ],),
  ];
}

/**
 Runs work and answers the error it threw, or {@link NO_ERROR}.

 @param run - work that may throw

 @returns its value ignored, with the thrown error or {@link NO_ERROR}
 */
async function thrownBy(run: () => Promise<unknown>,): Promise<unknown> {
  try {
    await run();
  }
  catch (error: unknown) {
    return error;
  }
  return NO_ERROR;
}

/**
 Sets environment variables for one scope, restoring every previous value on
 exit and deleting the names asked absent.

 @param changes - variables to set

 @param unset - variables to delete

 @returns a disposable that restores the environment
 */
function scopedEnvironment({
  changes,
  unset = [],
}: {
  readonly changes: Readonly<Record<string, string>>;
  readonly unset?: readonly string[];
},): Disposable {
  /**
   Present values before the change.
   */
  const savedPresent = new Map<string, string>();
  /**
   Names absent before the change.
   */
  const savedAbsent = new Set<string>();
  for (const name of [
    ...Object.keys(changes,),
    ...unset,
  ]) {
    const current = process.env[name];
    if (current === undefined)
      savedAbsent.add(name,);
    else
      savedPresent.set(
        name,
        current,
      );
  }
  for (const [name, value] of Object.entries(changes,))
    process.env[name] = value;
  for (const name of unset)
    Reflect.deleteProperty(
      process.env,
      name,
    );
  return {
    [Symbol.dispose]() {
      for (const [name, value] of savedPresent)
        process.env[name] = value;
      for (const name of savedAbsent)
        Reflect.deleteProperty(
          process.env,
          name,
        );
    },
  };
}

/**
 Replaces the global `fetch` for one scope.

 @param replacement - function standing in for `fetch`

 @returns a disposable that restores the real `fetch`
 */
function patchedFetch(replacement: typeof fetch,): Disposable {
  /**
   Real fetch function.
   */
  const original = globalThis.fetch;
  globalThis.fetch = replacement;
  return {
    [Symbol.dispose]() {
      globalThis.fetch = original;
    },
  };
}

/**
 Writes a stand-in `aws` program recording every call, answering the credential
 call with credentials that expire inside the provider's renewal window so each
 request asks again, and delegating every other call to the machine stand-in.

 @param credentialMode - `second-fails` fails the second credential call

 @param sandbox - sandbox whose bin folder receives the program

 @param state - stand-in state folder

 @returns reads every call recorded, oldest first
 */
async function writeStandInAws({
  credentialMode,
  sandbox,
  state,
}: {
  readonly credentialMode: 'refresh' | 'second-fails';
  readonly sandbox: Sandbox;
  readonly state: string;
},): Promise<() => Promise<readonly (readonly string[])[]>> {
  /**
   File every call is appended to.
   */
  const programsFile = join(
    state,
    'aws-programs.jsonl',
  );
  /**
   File counting the credential calls.
   */
  const credentialCountFile = join(
    state,
    'aws-credential-count',
  );
  /**
   Stand-in answering every call but the credential one.
   */
  const standIn = join(
    import.meta.dirname,
    'fixture.aws-cli-stand-in.ts',
  );
  /**
   Executable's body.
   */
  const body = [
    `const { appendFileSync, existsSync, readFileSync, writeFileSync } = require('node:fs');`,
    `const { spawnSync } = require('node:child_process');`,
    `const args = process.argv.slice(2);`,
    `appendFileSync(${JSON.stringify(programsFile,)}, JSON.stringify(args) + '\\n');`,
    `if (args[0] === 'configure' && args[1] === 'export-credentials') {`,
    `  const countFile = ${JSON.stringify(credentialCountFile,)};`,
    `  const count = existsSync(countFile) ? Number(readFileSync(countFile, 'utf8')) : 0;`,
    `  writeFileSync(countFile, String(count + 1));`,
    `  if (${JSON.stringify(credentialMode === 'second-fails',)} && count >= 1) {`,
    `    process.stderr.write('aws: [ERROR]: credentials could not be refreshed\\n');`,
    `    process.exitCode = 255;`,
    `  } else {`,
    `    process.stdout.write(JSON.stringify({`,
    `      AccessKeyId: ${JSON.stringify(MADE_UP_ACCESS_KEY,)},`,
    `      Expiration: new Date(Date.now() + 240_000).toISOString(),`,
    `      SecretAccessKey: ${JSON.stringify(MADE_UP_SECRET_KEY,)},`,
    `      SessionToken: ${JSON.stringify(MADE_UP_SESSION_TOKEN,)},`,
    `      Version: 1,`,
    `    }));`,
    `  }`,
    `} else {`,
    `  const run = spawnSync(${JSON.stringify(STAND_IN_RUNTIME)}, [${JSON.stringify(standIn,)}, ...args], { stdio: 'inherit' });`,
    `  process.exitCode = run.status ?? 1;`,
    `}`,
  ].join('\n',);
  await writeExecutable({
    body,
    name: 'aws',
    sandbox,
  },);
  return async function programs(): Promise<readonly (readonly string[])[]> {
    /**
     Recorded text, empty when no program ran.
     */
    const printed = await readPrograms(programsFile,);
    return printed.split('\n',)
      .filter(function notEmpty(line,) {
        return line !== '';
      },)
      .map(function parse(line,) {
        /**
         Parsed call words.
         */
        const parsed: unknown = JSON.parse(line,);
        return Array.isArray(parsed,)
          ? parsed.filter(function isWord(word: unknown,): word is string {
            return (typeof word) === 'string';
          },)
          : [];
      },);
  };
}

/**
 Reads the program record, empty text when the stand-in never ran.

 @param path - file the stand-in appends to

 @returns its contents, or empty text
 */
async function readPrograms(path: string,): Promise<string> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error) && (error.code === 'ENOENT')) {
      return '';
    }
    throw error;
  }
}

/**
 The operation word the `aws` program uses for one EC2 action.

 @param action - EC2 action name such as `CreateFleet`

 @returns CLI word such as `create-fleet`
 */
function operationWord(action: string,): string {
  return Array.from(action,)
    .map(function part(char, index,) {
      const lowered = char.toLowerCase();
      if ((index === 0) || (lowered === char))
        return lowered;
      return `-${lowered}`;
    },)
    .join('',);
}

/**
 Counts the distinct creates that reached the local server or the stand-in
 `aws` program: a token-bearing action counts once per client token, a tokenless
 one once per request, and each `aws` program of the same operation counts one
 more.

 @param action - EC2 action name

 @param programs - every `aws` program recorded

 @param server - local server holding its requests

 @returns number of changes made
 */
function changesOf({
  action,
  programs,
  server,
}: {
  readonly action: string;
  readonly programs: readonly (readonly string[])[];
  readonly server: DirectServer;
},): number {
  /**
   Tokens the local server has already counted.
   */
  const seenTokens = new Set<string>();
  /**
   Changes received by the local server.
   */
  const received = server.requests
    .filter(function isAction(request,) {
      return request.action === action;
    },)
    .reduce(function countRequest(total, request,) {
      /**
       Client token of this request, empty when it has none.
       */
      const token = new URLSearchParams(request.body,)
        .get('ClientToken',) ?? '';
      if (token === '')
        return total + 1;
      if (seenTokens.has(token))
        return total;
      seenTokens.add(token,);
      return total + 1;
    }, 0,);
  /**
   Operation word of the same action in the `aws` program.
   */
  const operation = operationWord(action,);
  return received + programs.filter(function isCreate(args,) {
    return (args[0] === 'ec2') && (args[1] === operation);
  },).length;
}

/**
 Runs one case against a local Amazon server and a stand-in `aws` program with
 the variables both need.

 @param credentialMode - how the credential stand-in behaves

 @param override - optional per-request answer

 @param run - work with the server and program recorder

 @param world - scenario of the stand-ins
 */
async function withDirectCase({
  credentialMode = 'refresh',
  override,
  run,
  world = awsWorldOf(),
}: {
  readonly credentialMode?: 'refresh' | 'second-fails';
  readonly override?: DirectServerOverride;
  readonly run: (made: {
    readonly programs: () => Promise<readonly (readonly string[])[]>;
    readonly server: DirectServer;
    readonly state: string;
  },) => Promise<void>;
  readonly world?: AwsWorld;
},): Promise<void> {
  await using sandbox = await createSandbox({},);
  /**
   State folder of the stand-ins.
   */
  const state = await prepareAwsWorld({
    sandbox,
    world,
  },);
  await using server = await startAwsDirectServer({
    ...((override === undefined) ? {} : { override, }),
    state,
    world,
  },);
  /**
   Recorded `aws` programs of this case.
   */
  const programs = await writeStandInAws({
    credentialMode,
    sandbox,
    state,
  },);
  using environment = scopedEnvironment({
    changes: {
      HOME: sandbox.home,
      MVM_AWS_API_URL: server.apiUrl,
      MVM_AWS_RETRY_MS: '0',
      MVM_FAKE_AWS_DIR: state,
      PATH: sandbox.bin,
    },
    unset: ['MVM_AWS_COMMAND',],
  },);
  await run({
    programs,
    server,
    state,
  },);
}

//endregion Helpers

await describe({
  name: 'the direct Amazon change path never sends one change twice',
  concurrency: 1,
  children: [
    it({
      name: 'a change whose caller has already stopped it reaches neither Amazon nor the aws program',
      fn: async () => {
        await withDirectCase({
          run: async function run({ programs, server, },) {
            /**
             Caller that stopped before the change was sent, as Ctrl-C does.
             */
            const stopped = new AbortController();
            stopped.abort();
            const caught = await thrownBy(async function createFleet() {
              await writeAws({
                args: createFleetArgs('lt-1',),
                region: 'us-east-1',
                signal: stopped.signal,
              },);
            },);
            expect(changesOf({
              action: 'CreateFleet',
              programs: await programs(),
              server,
            },),).toBe(0,);
            expect(Error.isError(caught,) ? caught.name : '',).toBe('AwsUncertainError',);
          },
        },);
      },
    },),
    it({
      name: 'a fleet create refused with a 5xx and no code is not handed to the aws program',
      fn: async () => {
        await withDirectCase({
          override: function answer(request,) {
            return (request.action === 'CreateFleet')
              ? {
                body: '<Response><Errors/></Response>',
                headers: { 'content-type': 'text/xml', },
                status: 500,
              }
              : NO_ANSWER_OVERRIDE;
          },
          run: async function run({ programs, server, },) {
            const caught = await thrownBy(async function createFleet() {
              await writeAws({
                args: createFleetArgs('lt-1',),
                region: 'us-east-1',
              },);
            },);
            expect(changesOf({
              action: 'CreateFleet',
              programs: await programs(),
              server,
            },),).toBe(1,);
            expect(Error.isError(caught,) ? caught.name : '',).toBe('AwsUncertainError',);
          },
        },);
      },
    },),
    it({
      name: 'a lost first answer then a failed credential refresh makes no second fleet create',
      fn: async () => {
        await withDirectCase({
          credentialMode: 'second-fails',
          run: async function run({ programs, server, },) {
            /**
             Real fetch that reaches Amazon's stand-in.
             */
            const realFetch = globalThis.fetch;
            /**
             Whether the first request has been cut.
             */
            const cut = { done: false, };
            /**
             Fetch cutting the connection after Amazon's stand-in answered once.

             @param input - fetch input

             @param init - fetch options

             @returns Amazon's own answer after the first request
             */
            async function cutAfterAmazon(
              input: Parameters<typeof fetch>[0],
              init?: Parameters<typeof fetch>[1],
            ): Promise<Response> {
              /**
               Answer Amazon's stand-in gave.
               */
              const response = await realFetch(input, init,);
              if (cut.done)
                return response;
              cut.done = true;
              await response.text();
              throw new TypeError('the connection was cut before the answer arrived',);
            }
            const cutFetch: typeof fetch = cutAfterAmazon;
            using patched = patchedFetch(cutFetch,);
            const caught = await thrownBy(async function createFleet() {
              await writeAws({
                args: createFleetArgs('lt-1',),
                region: 'us-east-1',
              },);
            },);
            expect(changesOf({
              action: 'CreateFleet',
              programs: await programs(),
              server,
            },),).toBe(1,);
            expect(Error.isError(caught,),).toBe(true,);
          },
        },);
      },
    },),
    it({
      name: 'a failed look after an uncertain image create makes no second image create',
      fn: async () => {
        await withDirectCase({
          override: function answer(request,) {
            if (request.action === 'CreateImage') {
              return {
                body: '<NotAnImageAnswer/>',
                headers: { 'content-type': 'text/xml', },
                status: 200,
              };
            }
            if (request.action === 'DescribeImages') {
              return {
                body: '<Response><Errors><Error><Message>look failed</Message></Error></Errors></Response>',
                headers: { 'content-type': 'text/xml', },
                status: 400,
              };
            }
            return NO_ANSWER_OVERRIDE;
          },
          run: async function run({ programs, server, },) {
            const caught = await thrownBy(async function createImage() {
              await writeAws({
                args: createImageArgs(),
                region: 'us-east-1',
              },);
            },);
            expect(changesOf({
              action: 'CreateImage',
              programs: await programs(),
              server,
            },),).toBe(1,);
            expect(Error.isError(caught,) ? caught.name : '',).toBe('AwsUncertainError',);
          },
        },);
      },
    },),
    it({
      name: 'an unexpected error after Amazon accepted a fleet create makes no second fleet create',
      fn: async () => {
        await withDirectCase({
          run: async function run({ programs, server, },) {
            /**
             Real fetch that reaches Amazon's stand-in.
             */
            const realFetch = globalThis.fetch;
            /**
             Fetch returning an answer whose header read throws after Amazon answered.

             @param input - fetch input

             @param init - fetch options

             @returns an answer object whose header read throws
             */
            async function breakAnswer(
              input: Parameters<typeof fetch>[0],
              init?: Parameters<typeof fetch>[1],
            ): Promise<Response> {
              /**
               Answer Amazon's stand-in gave.
               */
              const response = await realFetch(input, init,);
              await response.text();
              const answer = {
                headers: {
                  get: function get() {
                    throw new TypeError('the converter blew up',);
                  },
                },
                ok: false,
                status: 500,
                text: async function read() {
                  return '';
                },
              };
              // Only the fields the request reader touches; an assertion names
              // the stand-in answer object this control deliberately breaks.
              return answer as unknown as Response;
            }
            const brokenFetch: typeof fetch = breakAnswer;
            using patched = patchedFetch(brokenFetch,);
            const caught = await thrownBy(async function createFleet() {
              await writeAws({
                args: createFleetArgs('lt-1',),
                region: 'us-east-1',
              },);
            },);
            expect(changesOf({
              action: 'CreateFleet',
              programs: await programs(),
              server,
            },),).toBe(1,);
            expect(Error.isError(caught,) ? caught.name : '',).toBe('TypeError',);
          },
        },);
      },
    },),
    it({
      name: 'a lost answer to an IAM create-role makes no second role and the look finds the one Amazon made',
      fn: async () => {
        await withDirectCase({
          world: awsWorldOf({ machines: { loses: 'iam create-role', }, },),
          run: async function run({ programs, server, },) {
            const roles = await ensureAwsRoles();
            expect(roles.made,).toBe(true,);
            expect(roles.schedulerRoleArn.endsWith(':role/mvm-scheduler',),).toBe(true,);
            expect(server.requests.filter(function isCreate(request,) {
              return (request.service === 'iam') && (request.action === 'CreateRole');
            },).length,).toBe(2,);
            expect(server.requests.filter(function isLook(request,) {
              return (request.service === 'iam') && (request.action === 'GetRole');
            },).length,).toBe(2,);
            expect((await programs()).filter(function isIamOrSts(args,) {
              return (args[0] === 'iam') || (args[0] === 'sts');
            },),).toEqual([],);
          },
        },);
      },
    },),
  ],
},);
