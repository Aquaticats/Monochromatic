/**
 Exercises `upload-kotlin-linter-to-maven-central.ts`, the step of `.github/workflows/kotlin-linter-publish.yml` that
 publishes, as the workflow runs it.

 Nothing is uploaded: a preloaded module replaces `fetch` with a stand-in that records each request and answers from a
 scenario, and in most cases replaces the timer too, so half an hour of waiting takes no time. The answers are
 stand-ins written after Sonatype's state names as the program reads them; no claim about what Sonatype answers rests on
 them. Only a real release shows that Sonatype accepts the request.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  bundlePathOf,
  MAXIMUM_STATUS_ATTEMPTS,
  STATUS_INTERVAL_MILLISECONDS,
} from '../dist/final/node/testing-publish-and-cache-steps.mjs';
import { createStepFixture, } from './github-actions-step-fixture.ts';
import { readIfPresent, } from './github-actions-step-fixture-process.ts';
import type { StepRun, } from './github-actions-step-fixture-types.ts';
import { runStepProgram, } from './recording-stand-in-programs-fixture.ts';

//region The stand-in Sonatype

/**
 One answer of the stand-in.
 */
type Answer = {
  readonly status: number;
  readonly body: string;
};

/**
 What the stand-in answers: the upload once, then each status in turn, the last one for every later request.
 */
type Scenario = {
  readonly upload?: Answer;
  readonly statuses?: readonly Answer[];
  readonly realWait?: boolean;
};

/**
 The preloaded module.
 */
const PRELOAD = `
import fs from 'node:fs';
import { syncBuiltinESMExports } from 'node:module';
import timers from 'node:timers/promises';
const scenario = JSON.parse(fs.readFileSync(process.env.FAKE_CENTRAL_SCENARIO, 'utf8'));
const record = (line) => fs.appendFileSync(process.env.FAKE_CENTRAL_CALLS, JSON.stringify(line) + '\\n');
let asked = 0;
globalThis.fetch = async (url, init) => {
  const address = new URL(url);
  const form = init.body === undefined ? [] : [...init.body.entries()].map(([field, value]) => ({
    field, fileName: value.name, type: value.type, size: value.size,
  }));
  record({ method: init.method, url: address.href, authorization: init.headers.Authorization, form });
  if (address.pathname.endsWith('/upload')) return new Response(scenario.upload.body, { status: scenario.upload.status });
  const answer = scenario.statuses[Math.min(asked, scenario.statuses.length - 1)];
  asked += 1;
  return new Response(answer.body, { status: answer.status });
};
if (!scenario.realWait) {
  timers.setTimeout = async (milliseconds) => { record({ waited: milliseconds }); };
  syncBuiltinESMExports();
}
`;

/**
 A status answer for a state.
 */
function state(name: string,): Answer {
  return {
    status: 200,
    body: JSON.stringify({ deploymentState: name, },),
  };
}

const ACCEPTED: Answer = {
  status: 201,
  body: 'deployment-1\n',
};

//endregion The stand-in Sonatype

//region Running the step

/**
 One recorded line: a request or a wait.
 */
type Recorded = {
  readonly method?: string;
  readonly url?: string;
  readonly authorization?: string;
  readonly form?: readonly {
    readonly field: string;
    readonly fileName: string;
    readonly type: string;
    readonly size: number;
  }[];
  readonly waited?: number;
};

const VERSION = '1.2.3';

const BUNDLE_BYTES = 'stand-in bundle';

/**
 Runs the step against the stand-in.

 @param scenario - What Sonatype answers

 @param env - Variables that differ

 @param bundle - Whether the bundle file is there

 @returns What the step left and what was recorded

 @example
 ```ts
 const run = await publish({ scenario: { upload: ACCEPTED, statuses: [state('PUBLISHED',),], }, },);
 ```
 */
async function publish(
  {
    scenario,
    env = {},
    bundle = true,
  }: {
    readonly scenario: Scenario;
    readonly env?: Readonly<Record<string, string>>;
    readonly bundle?: boolean;
  },
): Promise<StepRun & { readonly recorded: readonly Recorded[]; }> {
  await using fixture = await createStepFixture();
  const preload = join(
    fixture.root,
    'central.mjs',
  );
  const scenarioPath = join(
    fixture.root,
    'central-scenario.json',
  );
  const calls = join(
    fixture.root,
    'central-calls.jsonl',
  );
  await writeFile(
    preload,
    PRELOAD,
  );
  await writeFile(
    scenarioPath,
    JSON.stringify(scenario,),
  );
  if (bundle) {
    const path = join(
      fixture.checkout,
      bundlePathOf(VERSION,),
    );
    await mkdir(
      dirname(path,),
      { recursive: true, },
    );
    await writeFile(
      path,
      BUNDLE_BYTES,
    );
  }
  const run = await runStepProgram({
    fixture,
    program: 'upload-kotlin-linter-to-maven-central.ts',
    env: {
      NODE_OPTIONS: `--import=${preload}`,
      FAKE_CENTRAL_SCENARIO: scenarioPath,
      FAKE_CENTRAL_CALLS: calls,
      MAVEN_CENTRAL_USERNAME: 'made-up-user',
      MAVEN_CENTRAL_PASSWORD: 'made-up-password',
      VERSION,
      ...env,
    },
  },);
  return {
    ...run,
    recorded: (await readIfPresent(calls,))
      .split('\n',)
      .filter((line,) => line !== '')
      .map((line,) => JSON.parse(line,) as Recorded),
  };
}

/**
 The requests of a run, without the waits.
 */
function requests(recorded: readonly Recorded[],): readonly Recorded[] {
  return recorded.filter((line,) => line.method !== undefined);
}

/**
 The waits of a run.
 */
function waits(recorded: readonly Recorded[],): readonly number[] {
  return recorded.flatMap((line,) => line.waited === undefined ? [] : [line.waited,]);
}

//endregion Running the step

await describe({
  name: 'upload-kotlin-linter-to-maven-central.ts',
  concurrency: 4,
  children: [
    it({
      name: 'uploads the bundle for automatic publication and waits until Sonatype has published it',
      fn: async () => {
        const run = await publish({
          scenario: {
            upload: ACCEPTED,
            statuses: [state('PENDING',), state('PENDING',), state('PUBLISHED',),],
          },
        },);
        expect(run.status,).toBe(0,);
        const [upload, ...statuses] = requests(run.recorded,);
        expect(upload?.url,).toBe(
          `https://central.sonatype.com/api/v1/publisher/upload?name=cat.aquati.monochromatic%3Adetekt-rules%3A${VERSION}&publishingType=AUTOMATIC`,
        );
        expect(upload?.method,).toBe('POST',);
        expect(upload?.authorization,).toBe(`Bearer ${Buffer.from('made-up-user:made-up-password',).toString('base64',)}`,);
        expect(upload?.form,).toEqual([{
          field: 'bundle',
          fileName: `detekt-rules-${VERSION}-central-bundle.zip`,
          type: 'application/octet-stream',
          size: BUNDLE_BYTES.length,
        },],);
        expect(statuses.map((one,) => one.url),).toEqual(statuses.map(() =>
          'https://central.sonatype.com/api/v1/publisher/status?id=deployment-1'
        ),);
        expect(statuses,).toHaveLength(3,);
        expect(waits(run.recorded,),).toEqual([STATUS_INTERVAL_MILLISECONDS, STATUS_INTERVAL_MILLISECONDS,],);
        expect(run.stdout,).toBe(
          'Uploaded deployment deployment-1\nDeployment deployment-1: PENDING\nDeployment deployment-1: PUBLISHED\n',
        );
        expect(run.githubSummary,).toBe(
          `Published cat.aquati.monochromatic:detekt-rules:${VERSION} as deployment deployment-1.\n`,
        );
      },
    },),
    it({
      name: 'gives up after its last status request when nothing publishes',
      fn: async () => {
        const run = await publish({ scenario: { upload: ACCEPTED, statuses: [state('PENDING',),], }, },);
        expect(run.status,).toBe(1,);
        expect(requests(run.recorded,),).toHaveLength(1 + MAXIMUM_STATUS_ATTEMPTS,);
        expect(run.stderr,).toContain('did not publish before the workflow deadline',);
        expect(run.githubSummary,).toBe('',);
      },
    },),
    ...([
      ['Sonatype says the deployment failed', { upload: ACCEPTED, statuses: [{ status: 200, body: '{"deploymentState":"FAILED","errors":{"pom":["no"]}}', },], }, 'Sonatype deployment failed: {"pom":["no"]}',],
      ['the upload is refused', { upload: { status: 401, body: 'who are you', }, }, 'Sonatype upload failed (401): who are you',],
      ['the upload answers no deployment id', { upload: { status: 201, body: ' \n', }, }, 'empty deployment ID',],
      ['a status request is refused', { upload: ACCEPTED, statuses: [{ status: 503, body: 'later', },], }, 'Sonatype status request failed (503): later',],
      ['a status answer is no JSON', { upload: ACCEPTED, statuses: [{ status: 200, body: '<html>', },], }, 'SyntaxError',],
    ] as const).map(function refuses([reason, scenario, words,],) {
      return it({
        name: `fails when ${reason}`,
        fn: async () => {
          const run = await publish({ scenario, },);
          expect(run.status,).toBe(1,);
          expect(run.stderr,).toContain(words,);
          expect(run.githubSummary,).toBe('',);
        },
      },);
    },),
    ...[
      'MAVEN_CENTRAL_USERNAME',
      'MAVEN_CENTRAL_PASSWORD',
      'VERSION',
    ].map(function needs(variable,) {
      return it({
        name: `sends nothing when ${variable} is empty`,
        fn: async () => {
          const run = await publish({
            scenario: { upload: ACCEPTED, statuses: [state('PUBLISHED',),], },
            env: { [variable]: '', },
          },);
          expect(run.status,).toBe(1,);
          expect(run.stderr,).toContain(`${variable} is not set`,);
          expect(run.recorded,).toEqual([],);
        },
      },);
    },),
    it({
      name: 'sends nothing when there is no bundle',
      fn: async () => {
        const run = await publish({
          scenario: { upload: ACCEPTED, statuses: [state('PUBLISHED',),], },
          bundle: false,
        },);
        expect(run.status,).toBe(1,);
        expect(run.recorded,).toEqual([],);
      },
    },),
    it({
      name: 'lets the whole interval pass before it asks again',
      timeout: 60_000,
      fn: async () => {
        const start = performance.now();
        const run = await publish({
          scenario: {
            upload: ACCEPTED,
            statuses: [state('PENDING',), state('PUBLISHED',),],
            realWait: true,
          },
        },);
        expect(run.status,).toBe(0,);
        expect(performance.now() - start,).toBeGreaterThanOrEqual(STATUS_INTERVAL_MILLISECONDS,);
      },
    },),
  ],
},);
