/**
 Hook runtime protocol-channel tests: the writer's bytes are the only stdout
 the host sees, even when the handler logs.

 Codex parses hook stdout strictly, so a trailing log line fails every event
 as `hook returned invalid post-tool-use JSON output`; these cases pin the
 routing the runtime installs.

 @module
 */

import {
  spawnSync,
} from 'node:child_process';
import {
  mkdtempDisposable,
  readdir,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  fileURLToPath,
} from 'node:url';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  makeHookInputParser,
  makeJsonWriter,
  makeOwnedFileParser,
} from './handler-runtime.ts';

/**
 Shape one factory case parses, standing in for a hook event.
 */
type ProbeEvent = {
  readonly hook_event_name: 'Probe';
  readonly payload: number;
};

/**
 Shape one factory case writes, standing in for a handler response.
 */
type ProbeResponse = {
  readonly decision: 'allow';
};

/**
 Shape whose every field is optional, as a pass-through hook response is.
 */
type ProbeOptionalResponse = {
  readonly decision?: 'allow';
};

/**
 Absolute path of the runtime under test, resolved from this file so the child
 imports the same source regardless of the harness working directory.
 */
const RUNTIME_PATH = fileURLToPath(new URL('handler-runtime.ts', import.meta.url,),);

/**
 Directory whose `node_modules` resolves `@monochromatic-dev/logger-core` for
 the child script.
 */
const PACKAGE_ROOT = fileURLToPath(new URL('../..', import.meta.url,),);

/**
 Milliseconds the deadline control gives its hanging handler before the runtime
 must stop it.
 */
const HANGING_HANDLER_DEADLINE_MS = 150;

/**
 Child script: one handler that logs a diagnostic and returns empty output,
 run through `runHookPlugin` exactly as a plugin entry would.
 */
const CHILD_SCRIPT = [
  `import { runHookPlugin } from ${JSON.stringify(RUNTIME_PATH,)};`,
  `import { tagged, } from '@monochromatic-dev/logger-core/ts';`,
  `const logger = tagged({ tag: 'handler-runtime-probe', },);`,
  `await runHookPlugin({`,
  `  parser: function parse(raw,) { return JSON.parse(raw,); },`,
  `  handler: async function handle() {`,
  `    logger.info('diagnostic line',);`,
  `    return {};`,
  `  },`,
  `  writer: function write(output,) { return JSON.stringify(output,); },`,
  `});`,
].join('\n',);

/**
 Child script: one handler that never settles, run through `runHookPlugin` with
 a short deadline so the bound must replace its output and let the host go on.
 */
const HANGING_CHILD_SCRIPT = [
  `import { runHookPlugin } from ${JSON.stringify(RUNTIME_PATH,)};`,
  `await runHookPlugin({`,
  `  name: 'probe',`,
  `  deadlineMs: ${String(HANGING_HANDLER_DEADLINE_MS,)},`,
  `  parser: function parse(raw,) { return JSON.parse(raw,); },`,
  `  handler: function handle() { return new Promise(function neverResolve() {}); },`,
  `  writer: function write(output,) { return JSON.stringify(output,); },`,
  `});`,
].join('\n',);

/**
 Child script: a deciding entry whose handler answers the claim it can read for
 its own process, so the control sees the claim exists while the run works.
 */
const DECIDING_CLAIM_CHILD_SCRIPT = [
  `import { readFile } from 'node:fs/promises';`,
  `import { join } from 'node:path';`,
  `import { runHookPlugin } from ${JSON.stringify(RUNTIME_PATH,)};`,
  `await runHookPlugin({`,
  `  name: 'deciding-probe',`,
  `  deadlineMs: 5000,`,
  `  deadlineAnswer: function deadlineAnswer() { return { denied: true }; },`,
  `  parser: function parse(raw,) { return JSON.parse(raw,); },`,
  `  handler: async function handle() {`,
  `    const path = join(process.env.MONOCHROMATIC_HOOK_RUN_CLAIMS_DIR, String(process.pid) + '.json');`,
  `    for (;;) {`,
  `      try {`,
  `        return { claim: JSON.parse(await readFile(path, 'utf8')) };`,
  `      } catch {`,
  `        await new Promise(function resume(resolve) { setImmediate(resolve); });`,
  `      }`,
  `    }`,
  `  },`,
  `  writer: function write(output,) { return JSON.stringify(output,); },`,
  `});`,
].join('\n',);

/**
 Child script: a deciding entry whose handler never settles, so the deadline
 answer is written and the process exits while its claim must still be removed.
 */
const DECIDING_HANGING_CHILD_SCRIPT = [
  `import { runHookPlugin } from ${JSON.stringify(RUNTIME_PATH,)};`,
  `await runHookPlugin({`,
  `  name: 'deciding-hanging-probe',`,
  `  deadlineMs: ${String(HANGING_HANDLER_DEADLINE_MS,)},`,
  `  deadlineAnswer: function deadlineAnswer() { return { denied: true }; },`,
  `  parser: function parse(raw,) { return JSON.parse(raw,); },`,
  `  handler: function handle() { return new Promise(function neverResolve() {}); },`,
  `  writer: function write(output,) { return JSON.stringify(output,); },`,
  `});`,
].join('\n',);

/**
 Child script: a non-deciding entry whose handler answers whether its claim
 file exists, which a run that decides nothing must not write.
 */
const NON_DECIDING_CLAIM_CHILD_SCRIPT = [
  `import { access } from 'node:fs/promises';`,
  `import { join } from 'node:path';`,
  `import { runHookPlugin } from ${JSON.stringify(RUNTIME_PATH,)};`,
  `await runHookPlugin({`,
  `  name: 'non-deciding-probe',`,
  `  parser: function parse(raw,) { return JSON.parse(raw,); },`,
  `  handler: async function handle() {`,
  `    let exists = true;`,
  `    try {`,
  `      await access(join(process.env.MONOCHROMATIC_HOOK_RUN_CLAIMS_DIR, String(process.pid) + '.json'));`,
  `    } catch {`,
  `      exists = false;`,
  `    }`,
  `    return { claimExists: exists };`,
  `  },`,
  `  writer: function write(output,) { return JSON.stringify(output,); },`,
  `});`,
].join('\n',);

/**
 Runs {@link CALL_SCRIPT} in a child process with one hook event on its stdin.

 @param options - script to run and extra environment for the child

 @returns Captured stdout, stderr, and exit status.
 */
function runScript(
  {
    script,
    environment,
  }: {
    readonly script: string;
    readonly environment: Readonly<Record<string, string>>;
  },
): {
  readonly status: number;
  readonly stderr: string;
  readonly stdout: string;
} {
  /**
   Child run with a bounded timeout so a hung import cannot stall the suite.
   */
  const result = spawnSync(
    'node',
    [
      '--input-type=module-typescript',
      '-e',
      script,
    ],
    {
      cwd: PACKAGE_ROOT,
      encoding: 'utf8',
      env: {
        ...process.env,
        ...environment,
      },
      input: '{"probe":true}',
      timeout: 30_000,
    },
  );
  return {
    status: result.status ?? (-1),
    stderr: result.stderr,
    stdout: result.stdout,
  };
}

/**
 Runs {@link CHILD_SCRIPT} in a child process with one hook event on its stdin.

 @param environment - Extra environment for the child on top of the parent's.

 @returns Captured stdout, stderr, and exit status.
 */
function runChild(
  {
    environment,
  }: {
    readonly environment: Readonly<Record<string, string>>;
  },
): {
  readonly stderr: string;
  readonly stdout: string;
} {
  /**
   Child run with a bounded timeout so a hung import cannot stall the suite.
   */
  const result = spawnSync(
    'node',
    [
      '--input-type=module-typescript',
      '-e',
      CHILD_SCRIPT,
    ],
    {
      cwd: PACKAGE_ROOT,
      encoding: 'utf8',
      env: {
        ...process.env,
        ...environment,
      },
      input: '{"probe":true}',
      timeout: 30_000,
    },
  );
  return {
    stderr: result.stderr,
    stdout: result.stdout,
  };
}

await describe({
  name: 'hook runtime stdout protocol channel',
  children: [
    it({
      name: 'stdout carries exactly the writer bytes while the handler logs',
      fn: async () => {
        /**
         Child run with no routing override, so the runtime installs its own.
         */
        const run = runChild({ environment: {}, },);
        expect(run.stdout,)
          .toBe('{}',);
        expect(run.stderr,)
          .toContain('diagnostic line',);
      },
    },),

    it({
      name: 'a handler that meets the deadline exits zero and says so in one JSON line',
      fn: async () => {
        /**
         Child run whose handler never settles, so only the runtime deadline can end it.
         */
        const run = runScript({
          script: HANGING_CHILD_SCRIPT,
          environment: {},
        },);
        expect(run.status,)
          .toBe(0,);
        /**
         Parsed universal hook output the host receives instead of the hung handler.
         */
        const output = JSON.parse(run.stdout,) as { readonly systemMessage?: string, };
        expect(output.systemMessage,)
          .toContain(`probe met its ${String(HANGING_HANDLER_DEADLINE_MS,)} ms bound`,);
        expect(output.systemMessage,)
          .toContain('the session continues',);
        expect(run.stdout.includes('\n',),)
          .toBe(false,);
      },
    },),

    it({
      name: 'a deciding entry writes its claim while its handler runs and removes it when it finishes',
      fn: async () => {
        await using claims = await mkdtempDisposable(join(
          scratchRoot(),
          'hook-run-claim-runtime-',
        ),);
        /**
         Child run whose deciding handler answers the claim it read for itself.
         */
        const run = runScript({
          script: DECIDING_CLAIM_CHILD_SCRIPT,
          environment: { MONOCHROMATIC_HOOK_RUN_CLAIMS_DIR: claims.path, },
        },);
        expect(run.status,)
          .toBe(0,);
        /**
         The handler's output, holding the claim the runtime wrote.
         */
        const output = JSON.parse(run.stdout,) as {
          readonly claim: {
            readonly pid: number;
            readonly startTicks: number;
            readonly deadlineMs: number;
          };
        };
        expect(Number.isSafeInteger(output.claim.pid,),)
          .toBe(true,);
        expect(output.claim.pid,)
          .toBeGreaterThan(0,);
        expect(Number.isSafeInteger(output.claim.startTicks,),)
          .toBe(true,);
        expect(output.claim.deadlineMs,)
          .toBe(5_000,);
        expect(await readdir(claims.path,),)
          .toEqual([],);
      },
    },),
    it({
      name: 'a deciding entry that meets its deadline writes its refusal and leaves no claim behind',
      fn: async () => {
        await using claims = await mkdtempDisposable(join(
          scratchRoot(),
          'hook-run-claim-deadline-',
        ),);
        /**
         Child run whose deciding handler never settles.
         */
        const run = runScript({
          script: DECIDING_HANGING_CHILD_SCRIPT,
          environment: { MONOCHROMATIC_HOOK_RUN_CLAIMS_DIR: claims.path, },
        },);
        expect(run.status,)
          .toBe(0,);
        expect(run.stdout,)
          .toBe('{"denied":true}',);
        expect(await readdir(claims.path,),)
          .toEqual([],);
      },
    },),
    it({
      name: 'an entry that decides nothing writes no claim',
      fn: async () => {
        await using claims = await mkdtempDisposable(join(
          scratchRoot(),
          'hook-run-claim-non-deciding-',
        ),);
        /**
         Child run whose non-deciding handler answers whether a claim exists.
         */
        const run = runScript({
          script: NON_DECIDING_CLAIM_CHILD_SCRIPT,
          environment: { MONOCHROMATIC_HOOK_RUN_CLAIMS_DIR: claims.path, },
        },);
        expect(run.status,)
          .toBe(0,);
        /**
         The handler's answer about its own claim file.
         */
        const output = JSON.parse(run.stdout,) as { readonly claimExists: boolean, };
        expect(output.claimExists,)
          .toBe(false,);
      },
    },),

    it({
      name: 'an explicit MONOCHROMATIC_LOG_CONSOLE=off wins over the runtime default',
      fn: async () => {
        /**
         Child run with console-sink records dropped entirely.
         */
        const run = runChild({
          environment: {
            MONOCHROMATIC_LOG_CONSOLE: 'off',
          },
        },);
        expect(run.stdout,)
          .toBe('{}',);
        expect(run.stderr,)
          .not
          .toContain('diagnostic line',);
      },
    },),

    describe({
      name: makeHookInputParser.name,
      children: [
        it({
          name: 'parses a hook payload into the asserted shape',
          fn: async () => {
            /**
             Parser under test, typed for {@link ProbeEvent}.
             */
            const parse = makeHookInputParser<ProbeEvent>();
            expect(parse('{"hook_event_name":"Probe","payload":7}',),)
              .toEqual({
                hook_event_name: 'Probe',
                payload: 7,
              },);
          },
        },),
        it({
          name: 'throws when the payload is not JSON',
          fn: async () => {
            /**
             Parser under test, typed for {@link ProbeEvent}.
             */
            const parse = makeHookInputParser<ProbeEvent>();
            expect(function parseTruncated() {
              parse('{"hook_event_name":"Probe"',);
            },)
              .toThrow();
          },
        },),
      ],
    },),

    describe({
      name: makeOwnedFileParser.name,
      children: [
        it({
          name: 'parses a record this package wrote into the asserted shape',
          fn: async () => {
            /**
             Parser under test, typed for {@link ProbeEvent}.
             */
            const parse = makeOwnedFileParser<ProbeEvent>();
            expect(parse('{"hook_event_name":"Probe","payload":3}',),)
              .toEqual({
                hook_event_name: 'Probe',
                payload: 3,
              },);
          },
        },),
        it({
          name: 'throws when the record is truncated',
          fn: async () => {
            /**
             Parser under test, typed for {@link ProbeEvent}.
             */
            const parse = makeOwnedFileParser<ProbeEvent>();
            expect(function parseTruncated() {
              parse('{"hook_event_name":"Pro',);
            },)
              .toThrow();
          },
        },),
      ],
    },),

    describe({
      name: makeJsonWriter.name,
      children: [
        it({
          name: 'serializes a response with no trailing newline',
          fn: async () => {
            /**
             Writer under test, typed for {@link ProbeResponse}.
             */
            const write = makeJsonWriter<ProbeResponse>();
            expect(write({ decision: 'allow', },),)
              .toBe('{"decision":"allow"}',);
          },
        },),
        it({
          name: 'serializes a response whose every property is optional as an empty object',
          fn: async () => {
            /**
             Writer under test, over a hook response that carries no fields.
             */
            const write = makeJsonWriter<ProbeOptionalResponse>();
            expect(write({},),)
              .toBe('{}',);
          },
        },),
      ],
    },),
  ],
},);
