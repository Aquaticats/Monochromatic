/**
 Regression coverage for issue 2641: the file-URL branch checked a protocol
 substring and returned an always-true length test whenever `.env` was
 discoverable, accepting non-file schemes, empty file URLs, and host-authority
 URLs that the reader then misparsed as relative paths.
 */

import { execFile, } from 'node:child_process';
import {
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { promisify, } from 'node:util';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Built test entry the child process imports under the controlled working directory.
 */
const TESTING_MODULE_URL = new URL('../dist/final/node/testing.mjs', import.meta.url).href;

/**
 Name of the marker file that enables relative file URLs.
 */
const DOT_ENV_NAME = '.env';

/**
 `execFile` with a promise result, typed through Node's own adapter contract.

 The generic `promisify(execFile)` form trips `strict-void-return`
 (`doc/troubleshooting/oxlint-promisify-void-return.md`).
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs one child process and waits for its end.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 Milliseconds one child process may take: far above a Node start on a loaded
 host, so a slow start is reported as a slow start and never waits forever.
 */
const CHILD_DEADLINE_MS = 30_000;

/**
 One OPML source URL candidate and whether the schema must accept it.
 */
type UrlCase = {
  readonly candidate: string;
  readonly accepted: boolean;
};

/**
 Source URLs every environment must handle the same way.
 */
const COMMON_URL_CASES: readonly UrlCase[] = [
  {
    candidate: 'https://example.com/list.opml',
    accepted: true,
  },
  {
    candidate: 'http://example.com/list.opml',
    accepted: true,
  },
  {
    candidate: 'file:///absolute/list.opml',
    accepted: true,
  },
  {
    candidate: 'ftp://example.com/list.opml',
    accepted: false,
  },
  {
    candidate: 'filefoo:///non-file-scheme',
    accepted: false,
  },
  {
    candidate: 'file:/single-slash.list',
    accepted: false,
  },
  {
    candidate: 'file://',
    accepted: false,
  },
  {
    candidate: 'file:///',
    accepted: false,
  },
];

/**
 Source URLs tested when no `.env` file is discoverable.
 */
const WITHOUT_DOT_ENV_CASES: readonly UrlCase[] = [
  ...COMMON_URL_CASES,
  {
    candidate: 'file://./relative/list.opml',
    accepted: false,
  },
  {
    candidate: 'file://../parent/list.opml',
    accepted: false,
  },
  {
    candidate: 'file://example.com/list.opml',
    accepted: false,
  },
];

/**
 Source URLs tested when a `.env` file is discoverable.
 */
const WITH_DOT_ENV_CASES: readonly UrlCase[] = [
  ...COMMON_URL_CASES,
  {
    candidate: 'file://./relative/list.opml',
    accepted: true,
  },
  {
    candidate: 'file://../parent/list.opml',
    accepted: true,
  },
  {
    candidate: 'file://example.com/list.opml',
    accepted: false,
  },
  {
    candidate: 'file://localhost/absolute/list.opml',
    accepted: false,
  },
  {
    candidate: 'file://package/rss/app/src/monitor.opml',
    accepted: false,
  },
];

/**
 Runs the built entry in a child process from a disposable working directory,
 with or without a `.env` marker, and parses each candidate through the
 exported `getOpmls` function.
 
 @param options - whether the working directory holds `.env`, the candidate
 cases, and whether `.env` is expected to be discovered
 
 @returns one boolean per candidate, true when the schema accepted it
 */
async function runUrlCases({
  withDotEnv,
  cases,
  expectDotEnvPresent,
}: {
  readonly withDotEnv: boolean;
  readonly cases: readonly UrlCase[];
  readonly expectDotEnvPresent: boolean;
}): Promise<readonly boolean[]> {
  await using directory = await mkdtempDisposable(
    join(scratchRoot(), 'rss-opmls-',),
  );
  if (withDotEnv) {
    await writeFile(
      join(
        directory.path,
        DOT_ENV_NAME,
      ),
      '',
      'utf8',
    );
  }
  const candidates = cases.map(function caseCandidate(urlCase,) {
    return urlCase.candidate;
  },);
  const script = `const m = await import(${JSON.stringify(TESTING_MODULE_URL)});
console.log(m.DOT_ENV_PATH === m.DOT_ENV_ABSENT ? "ENV ABSENT" : "ENV PRESENT");
const candidates = ${JSON.stringify(candidates)};
for (const [index, candidate] of candidates.entries()) {
  process.env.OPMLS = candidate;
  try {
    m.getOpmls();
    console.log("RESULT " + index + " ACCEPT");
  } catch (error) {
    console.log("RESULT " + index + " REJECT");
  }
}`;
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
      cwd: directory.path,
    },
  );
  const lines = done.stdout.trim().split('\n',);
  expect(lines[0],).toBe(expectDotEnvPresent ? 'ENV PRESENT' : 'ENV ABSENT',);
  return cases.map(function resultForCase(_urlCase, index,) {
    return (lines[index + 1] ?? '').endsWith(' ACCEPT',);
  },);
}

await describe({
  name: 'OPMLS_SCHEMA file URLs',
  concurrency: 1,
  children: [
    it({
      name: 'rejects relative and host-authority file URLs and non-file schemes without a discoverable .env',
      fn: async () => {
        const outcomes = await runUrlCases({
          withDotEnv: false,
          cases: WITHOUT_DOT_ENV_CASES,
          expectDotEnvPresent: false,
        },);

        expect(outcomes,).toEqual(WITHOUT_DOT_ENV_CASES.map(function expected(urlCase,) {
          return urlCase.accepted;
        },),);
      },
    },),
    it({
      name: 'accepts explicit relative file URLs and rejects host-authority file URLs when .env exists',
      fn: async () => {
        const outcomes = await runUrlCases({
          withDotEnv: true,
          cases: WITH_DOT_ENV_CASES,
          expectDotEnvPresent: true,
        },);

        expect(outcomes,).toEqual(WITH_DOT_ENV_CASES.map(function expected(urlCase,) {
          return urlCase.accepted;
        },),);
      },
    },),
  ],
},);
