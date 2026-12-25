/**
 Tests the campaign driver's round limit, failure stop, and round validation
 without a container.

 Each test runs `src/campaign.ts` in a child process over a small fixture in
 the shared test scratch root, so the real property files and the podman
 container are left alone and the fixture is never discovered as a test file.

 @module
 */

import {
  spawnSync,
} from 'node:child_process';
import { existsSync, } from 'node:fs';
import {
  mkdir,
  mkdtempDisposable,
  readFile,
  readdir,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, resolve, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

//region Fixtures

/**
 Package root, the tests' working directory.
 */
const PACKAGE_ROOT = resolve(
  import.meta.dirname,
  '..',
);

/**
 Campaign driver under test.
 */
const CAMPAIGN_PATH = join(
  PACKAGE_ROOT,
  'src',
  'campaign.ts',
);

/**
 Global symbol key by which a fixture without the harness reports the tests it ran.
 */
const TESTS_RUN_OUTSIDE_HARNESS =
  'number of tests a script ran with no shared harness, read as it exits';

/**
 Temporary fixture package with a `src/` folder for property files.
 */
type Fixture = AsyncDisposable & {
  readonly path: string;
};

/**
 Result of one campaign child process.
 */
type CampaignResult = {
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
};

/**
 Environment for one campaign child; keys override the defaults.

 @param fixture - Fixture directory used as the campaign's working folder.

 @param env - Extra environment values for this run.

 @returns Environment with the failure directory and a small run count set.

 @example
 ```ts
 const env = campaignEnvironment({ fixture, env: { DEEPMERGE_FUZZ_ROUNDS: '3', }, });
 ```
 */
function campaignEnvironment({
  fixture,
  env = {},
}: {
  readonly fixture: Fixture;
  readonly env?: Readonly<Record<string, string>>;
},): NodeJS.ProcessEnv {
  return {
    ...process.env,
    DEEPMERGE_FUZZ_FAILURE_DIR: join(
      fixture.path,
      'failure',
    ),
    DEEPMERGE_FUZZ_ROUND_RUNS: '2',
    ...env,
  };
}

/**
 Create a fixture directory in the shared test scratch root.

 @returns Disposable fixture directory with an empty `src/` and a link to the
   package's installed modules for the preload.

 @example
 ```ts
 await using fixture = await createFixture();
 ```
 */
async function createFixture(): Promise<Fixture> {
  /**
   New disposable fixture directory.
   */
  const fixture = await mkdtempDisposable(join(
    scratchRoot(),
    'campaign-test-',
  ),);
  await mkdir(
    join(
      fixture.path,
      'src',
    ),
    { recursive: true, },
  );
  await symlink(
    join(
      PACKAGE_ROOT,
      'node_modules',
    ),
    join(
      fixture.path,
      'node_modules',
    ),
    'dir',
  );
  return fixture;
}

/**
 Write a property file that records each run and fails past `maxRuns`.

 @param fixture - Fixture receiving `src/counting.property.unit.test.ts`.

 @param logPath - JSON-lines file where each run appends seed and run count.

 @param maxRuns - Highest number of runs the fixture lets pass.

 @example
 ```ts
 await writeCountingProperty({ fixture, logPath, maxRuns: 3, });
 ```
 */
async function writeCountingProperty({
  fixture,
  logPath,
  maxRuns,
}: {
  readonly fixture: Fixture;
  readonly logPath: string;
  readonly maxRuns: number;
},): Promise<void> {
  /**
   Property file run by the campaign.
   */
  const file = join(
    fixture.path,
    'src',
    'counting.property.unit.test.ts',
  );
  await writeFile(
    file,
    `import { appendFileSync, readFileSync, } from 'node:fs';

const log = ${JSON.stringify(logPath)};
const marker = Symbol.for(${JSON.stringify(TESTS_RUN_OUTSIDE_HARNESS,)});
let count = 0;
try {
  count = readFileSync(log, 'utf8').trim().split('\\n').filter((line) => line !== '').length;
}
catch (error) {
  count = 0;
}
appendFileSync(log, JSON.stringify({
  numRuns: process.env.DEEPMERGE_FUZZ_NUM_RUNS,
  seed: process.env.DEEPMERGE_FUZZ_SEED,
}) + '\\n');
count += 1;
if (count > ${String(maxRuns,)}) {
  console.error('unexpected property run ' + String(count,));
  process.exit(1);
}
globalThis[marker] = 1;
`,
  );
}

/**
 Write a failing property file whose output names a smallest failing input.

 @param fixture - Fixture receiving `src/a-failing.property.unit.test.ts`.

 @example
 ```ts
 await writeFailingProperty({ fixture, });
 ```
 */
async function writeFailingProperty({ fixture, }: { readonly fixture: Fixture; },): Promise<void> {
  /**
   Property file that fails every time.
   */
  const file = join(
    fixture.path,
    'src',
    'a-failing.property.unit.test.ts',
  );
  await writeFile(
    file,
    `console.error('smallest failing input: {"key":"value"}');
process.exit(1);
`,
    'utf8',
  );
}

/**
 Write a passing property file that marks a file when it runs.

 @param fixture - Fixture receiving `src/b-passing.property.unit.test.ts`.

 @param markerPath - File appended when the property runs.

 @example
 ```ts
 await writePassingMarkerProperty({ fixture, markerPath, });
 ```
 */
async function writePassingMarkerProperty({
  fixture,
  markerPath,
}: {
  readonly fixture: Fixture;
  readonly markerPath: string;
},): Promise<void> {
  /**
   Property file that passes and records its run.
   */
  const file = join(
    fixture.path,
    'src',
    'b-passing.property.unit.test.ts',
  );
  await writeFile(
    file,
    `import { appendFileSync, } from 'node:fs';

appendFileSync(${JSON.stringify(markerPath,)}, 'ran\\n');
globalThis[Symbol.for(${JSON.stringify(TESTS_RUN_OUTSIDE_HARNESS,)})] = 1;
`,
    'utf8',
  );
}

/**
 Run the campaign driver in a child process.

 @param fixture - Fixture used as the campaign's working folder.

 @param env - Extra environment values for this run.

 @returns Child exit status and both streams.

 @example
 ```ts
 const result = runCampaignProcess({ fixture, env: { DEEPMERGE_FUZZ_ROUNDS: '3', }, });
 ```
 */
function runCampaignProcess({
  fixture,
  env = {},
}: {
  readonly fixture: Fixture;
  readonly env?: Readonly<Record<string, string>>;
},): CampaignResult {
  /**
   Completed child process.
   */
  const result = spawnSync(
    process.execPath,
    [CAMPAIGN_PATH,],
    {
      cwd: fixture.path,
      encoding: 'utf8',
      env: campaignEnvironment({
        fixture,
        env,
      },),
      timeout: 30_000,
    },
  );
  if (result.error !== undefined)
    throw result.error;
  return {
    status: result.status ?? (-1),
    stdout: result.stdout,
    stderr: result.stderr,
  };
}

/**
 Read the one replay record a failed fixture campaign wrote.

 @param fixture - Fixture whose `failure/` folder holds JSON records.

 @returns Parsed record fields asserted by the caller.

 @example
 ```ts
 const record = await readFailureRecord({ fixture, });
 ```
 */
async function readFailureRecord({ fixture, }: { readonly fixture: Fixture; },): Promise<{
  readonly exit: string;
  readonly file: string;
  readonly numRuns: number;
  readonly output: string;
  readonly round: number;
  readonly seed: number;
}> {
  /**
   Replay records written by the failed campaign.
   */
  const records = (await readdir(join(
    fixture.path,
    'failure',
  ),)).filter(function isJson(name: string,): boolean {
    return name.endsWith('.json',);
  },);
  /**
   The only record path.
   */
  const [recordName, ...others] = records;
  if ((recordName === undefined) || (others.length > 0))
    throw new Error(`expected one replay record, got ${String(records.length,)}`,);
  return JSON.parse(await readFile(
    join(
      fixture.path,
      'failure',
      recordName,
    ),
    'utf8',
  ),) as {
    readonly exit: string;
    readonly file: string;
    readonly numRuns: number;
    readonly output: string;
    readonly round: number;
    readonly seed: number;
  };
}

//endregion Fixtures

await describe({
  name: 'campaign',
  children: [
    it({
      name: 'runs exactly the requested rounds and exits zero',
      fn: async () => {
        await using fixture = await createFixture();
        /**
         Per-run log written by the counting property.
         */
        const logPath = join(
          fixture.path,
          'runs.jsonl',
        );
        await writeCountingProperty({
          fixture,
          logPath,
          maxRuns: 3,
        },);
        /**
         Bounded campaign result.
         */
        const result = runCampaignProcess({
          fixture,
          env: { DEEPMERGE_FUZZ_ROUNDS: '3', },
        },);
        if (result.status !== 0)
          throw new Error(`campaign exited ${String(result.status,)}: ${result.stderr}`,);
        /**
         Recorded property runs.
         */
        const runs = (await readFile(logPath, 'utf8')).trim()
          .split('\n',)
          .map(function parseRun(line: string,) {
            return JSON.parse(line,) as { readonly numRuns: string; };
          },);
        expect(runs,).toHaveLength(3,);
        expect(runs.every(function hasSmallRunCount(run: { readonly numRuns: string; },): boolean {
          return run.numRuns === '2';
        },),).toBe(true,);
        expect(result.stdout,).toContain('Campaign ended after 3 rounds passed',);
      },
    },),
    it({
      name: 'ends at once with a failing status when a round fails and logs file, seed, and output',
      fn: async () => {
        await using fixture = await createFixture();
        /**
         Marker the later passing property would append.
         */
        const markerPath = join(
          fixture.path,
          'later-ran.log',
        );
        await writeFailingProperty({ fixture, },);
        await writePassingMarkerProperty({
          fixture,
          markerPath,
        },);
        /**
         Campaign result after the first property failed.
         */
        const result = runCampaignProcess({
          fixture,
          env: { DEEPMERGE_FUZZ_ROUNDS: '3', },
        },);
        expect(result.status,).not.toBe(0,);
        expect(existsSync(markerPath,),).toBe(false,);
        /**
         Replay record written for the failure.
         */
        const record = await readFailureRecord({ fixture, },);
        expect(record.file,).toBe('src/a-failing.property.unit.test.ts',);
        expect(record.round,).toBe(1,);
        expect(record.numRuns,).toBe(2,);
        expect(record.output,).toContain('smallest failing input: {"key":"value"}',);
        expect(result.stderr,).toContain(record.file,);
        expect(result.stderr,).toContain(`seed ${String(record.seed,)}`,);
        expect(result.stderr,).toContain('Smallest failing input and output:',);
        expect(result.stderr,).toContain('smallest failing input: {"key":"value"}',);
      },
    },),
    it({
      name: 'refuses a round count that is not a positive whole number',
      fn: async () => {
        await using fixture = await createFixture();
        /**
         Per-run log the counting property would write if a campaign started.
         */
        const logPath = join(
          fixture.path,
          'runs.jsonl',
        );
        await writeCountingProperty({
          fixture,
          logPath,
          maxRuns: 100,
        },);
        for (const raw of ['0', '-1', '1.5', 'abc', '   ',]) {
          /**
           Campaign result for one invalid round count.
           */
          const result = runCampaignProcess({
            fixture,
            env: { DEEPMERGE_FUZZ_ROUNDS: raw, },
          },);
          expect(result.status,).not.toBe(0,);
          expect(result.stderr,).toContain('DEEPMERGE_FUZZ_ROUNDS',);
          expect(result.stderr,).toContain(JSON.stringify(raw,),);
          expect(existsSync(logPath,),).toBe(false,);
        }
      },
    },),
  ],
},);
