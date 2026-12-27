/**
 Regression coverage for issue 2632: `RSS_PORT` and `RSS_FETCH_INTERVAL_MS`
 accepted empty strings, fractional values, and out-of-range numbers, so an
 empty port bound an ephemeral port and a zero interval froze the fetch cache
 salt at "Infinity". Port zero is now an accepted port that asks the operating
 system to choose a free one.
 */

import { execFile, } from 'node:child_process';
import { promisify, } from 'node:util';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  FETCH_INTERVAL_MS,
  PORT,
} from '../dist/final/node/testing.mjs';

/**
 Built test entry the child process imports under the controlled environment.
 */
const TESTING_MODULE_URL = new URL('../dist/final/node/testing.mjs', import.meta.url).href;

/**
 `execFile` with a promise result, typed through Node's own adapter contract.

 The generic `promisify(execFile)` form trips `strict-void-return`
 (`doc/troubleshooting/oxlint-promisify-void-return.md`).
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs one environment case in a child process and waits for its end.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 Milliseconds one child process may take: far above a Node start on a loaded
 host, so a slow start is reported as a slow start and never waits forever.
 */
const CHILD_DEADLINE_MS = 30_000;

/**
 Lowest valid TCP port number, zero asking the operating system to choose one.
 */
const LOWEST_PORT = 0;

/**
 Highest valid TCP port number.
 */
const HIGHEST_PORT = 65_535;

/**
 Lowest valid fetch interval in milliseconds.
 */
const LOWEST_INTERVAL_MS = 1;

/**
 One accepted interval value distinct from the default.
 */
const SAMPLE_INTERVAL_MS = 5_000;

/**
 Valid port and interval values a server may start with.
 */
const VALID_ENV_CASES: readonly {
  readonly variable: 'RSS_PORT' | 'RSS_FETCH_INTERVAL_MS';
  readonly value: string;
  readonly expectedFragment: string;
}[] = [
  {
    variable: 'RSS_PORT',
    value: String(LOWEST_PORT,),
    expectedFragment: `"PORT":${String(LOWEST_PORT,)}`,
  },
  {
    variable: 'RSS_PORT',
    value: '1',
    expectedFragment: '"PORT":1',
  },
  {
    variable: 'RSS_PORT',
    value: String(HIGHEST_PORT,),
    expectedFragment: `"PORT":${String(HIGHEST_PORT,)}`,
  },
  {
    variable: 'RSS_FETCH_INTERVAL_MS',
    value: String(LOWEST_INTERVAL_MS,),
    expectedFragment: `"FETCH_INTERVAL_MS":${String(LOWEST_INTERVAL_MS,)}`,
  },
  {
    variable: 'RSS_FETCH_INTERVAL_MS',
    value: String(SAMPLE_INTERVAL_MS,),
    expectedFragment: `"FETCH_INTERVAL_MS":${String(SAMPLE_INTERVAL_MS,)}`,
  },
];

/**
 Environment values a port or interval parser must reject.
 */
const INVALID_ENV_CASES: readonly {
  readonly variable: 'RSS_PORT' | 'RSS_FETCH_INTERVAL_MS';
  readonly value: string;
  readonly reason: string;
}[] = [
  {
    variable: 'RSS_PORT',
    value: '',
    reason: 'empty string',
  },
  {
    variable: 'RSS_PORT',
    value: '65536',
    reason: 'above the highest port',
  },
  {
    variable: 'RSS_PORT',
    value: '99999',
    reason: 'far above the highest port',
  },
  {
    variable: 'RSS_PORT',
    value: '4112.5',
    reason: 'fractional port',
  },
  {
    variable: 'RSS_PORT',
    value: 'abc',
    reason: 'non-numeric text',
  },
  {
    variable: 'RSS_PORT',
    value: '-1',
    reason: 'negative port',
  },
  {
    variable: 'RSS_PORT',
    value: ' 4112',
    reason: 'leading whitespace',
  },
  {
    variable: 'RSS_FETCH_INTERVAL_MS',
    value: '',
    reason: 'empty string',
  },
  {
    variable: 'RSS_FETCH_INTERVAL_MS',
    value: '0',
    reason: 'zero interval',
  },
  {
    variable: 'RSS_FETCH_INTERVAL_MS',
    value: '-5',
    reason: 'negative interval',
  },
  {
    variable: 'RSS_FETCH_INTERVAL_MS',
    value: '1.5',
    reason: 'fractional interval',
  },
  {
    variable: 'RSS_FETCH_INTERVAL_MS',
    value: 'abc',
    reason: 'non-numeric text',
  },
  {
    variable: 'RSS_FETCH_INTERVAL_MS',
    value: '9007199254740992',
    reason: 'above the largest safe integer',
  },
  {
    variable: 'RSS_FETCH_INTERVAL_MS',
    value: ' 5000',
    reason: 'leading whitespace',
  },
];

/**
 Runs the built entry in a child process with one environment variable set, so
 module-load parsing sees that exact value without touching this process.
 
 @param options - variable name and value to place in the child environment
 
 @returns whether the module loaded and the child's reported values line
 */
async function runEnvCase({
  variable,
  value,
}: {
  readonly variable: 'RSS_PORT' | 'RSS_FETCH_INTERVAL_MS';
  readonly value: string;
}): Promise<{
  readonly accepted: boolean;
  readonly line: string;
}> {
  const script = `try {
  const m = await import(${JSON.stringify(TESTING_MODULE_URL)});
  process.stdout.write("OK " + JSON.stringify({ PORT: m.PORT, FETCH_INTERVAL_MS: m.FETCH_INTERVAL_MS, salt: m.getFetchSalt() }));
} catch (error) {
  process.stdout.write("ERROR " + (error && error.name ? error.name : "Error"));
}`;
  const environment: NodeJS.ProcessEnv = {
    ...process.env,
    [variable]: value,
  };
  const done = await execFileAsync(
    process.execPath,
    [
      '--input-type=module',
      '--eval',
      script,
    ],
    {
      encoding: 'utf8',
      timeout: CHILD_DEADLINE_MS,
      killSignal: 'SIGKILL',
      env: environment,
    },
  );
  const line = done.stdout.trim();
  return {
    accepted: line.startsWith('OK ',),
    line,
  };
}

await describe({
  name: 'environment number parsing',
  concurrency: 4,
  children: [
    it({
      name: 'keeps the documented defaults when neither variable is set',
      fn: async () => {
        const script = `const m = await import(${JSON.stringify(TESTING_MODULE_URL)});
process.stdout.write("OK " + JSON.stringify({ PORT: m.PORT, FETCH_INTERVAL_MS: m.FETCH_INTERVAL_MS }));`;
        const environment: NodeJS.ProcessEnv = { ...process.env, };
        delete environment.RSS_PORT;
        delete environment.RSS_FETCH_INTERVAL_MS;
        const done = await execFileAsync(
          process.execPath,
          [
            '--input-type=module',
            '--eval',
            script,
          ],
          {
            encoding: 'utf8',
            timeout: CHILD_DEADLINE_MS,
            killSignal: 'SIGKILL',
            env: environment,
          },
        );
        const line = done.stdout.trim();

        expect(line,).toContain(`"PORT":${String(PORT,)}`,);
        expect(line,).toContain(`"FETCH_INTERVAL_MS":${String(FETCH_INTERVAL_MS,)}`,);
      },
    },),
    ...VALID_ENV_CASES.map(function validEnvCase(testCase,) {
      return it({
        name: `accepts ${testCase.variable}=${JSON.stringify(testCase.value)}`,
        fn: async () => {
          const result = await runEnvCase(testCase,);

          expect(result.accepted,).toBe(true,);
          expect(result.line,).toContain(testCase.expectedFragment,);
        },
      },);
    },),
    ...INVALID_ENV_CASES.map(function invalidEnvCase(testCase,) {
      return it({
        name: `rejects ${testCase.variable}=${JSON.stringify(testCase.value)} (${testCase.reason})`,
        fn: async () => {
          const result = await runEnvCase(testCase,);

          expect(result.accepted,).toBe(false,);
        },
      },);
    },),
  ],
},);
