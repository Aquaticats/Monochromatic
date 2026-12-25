/**
 Exercises the "Start the image" step of the Playwright image workflow (`playwright-image-start-check.ts`) through a
 subprocess, as `.github/workflows/playwright-image.yml` starts it: the source file is run, because the workflow runs it
 with no installed dependencies. `curl` and `podman` are stand-ins and `tar` is the real one, so the download is a real
 archive with a real digest; no registry is reached and no container is started. What runs inside the container has its
 own test file.

 @module
 */

import { containerLimitArguments, } from '@monochromatic-dev/container-limit-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { createHash, } from 'node:crypto';
import { existsSync, } from 'node:fs';
import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  createStepFixture,
  type StepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';

//region Fixtures: the pins, the release archive and the step

/**
 Folder of the step under test.
 */
const SOURCE_FOLDER = import.meta.dirname;

/**
 Name of the program the step mounts into the container.
 */
const INSIDE_PROGRAM = 'playwright-image-start-check-inside-the-image.ts';

/**
 Image the workflow publishes.
 */
const IMAGE = 'ghcr.io/aquaticats/monochromatic-playwright';

/**
 Tag under test.
 */
const TAG = '0123456789abcdef';

/**
 A made-up bun version, so that a run can only have read it from the made-up Dockerfile.
 */
const BUN_VERSION = '9.8.7';

/**
 A made-up Playwright version, for the same reason.
 */
const PLAYWRIGHT_VERSION = '7.6.5';

/**
 Name of the release archive of the made-up version.
 */
const ARCHIVE_NAME = `playwright-core-${PLAYWRIGHT_VERSION}.tgz`;

/**
 Where the registry serves that archive.
 */
const ARCHIVE_ADDRESS = `https://registry.npmjs.org/playwright-core/-/${ARCHIVE_NAME}`;

/**
 A digest in the lock's form of some text.

 @param bytes - What to hash

 @returns `sha512-` and the base64 digest

 @example
 ```ts
 const integrity = integrityOf(Buffer.from('a',),);
 ```
 */
function integrityOf(bytes: Uint8Array,): string {
  return `sha512-${createHash('sha512',)
    .update(bytes,)
    .digest('base64',)}`;
}

/**
 A lock that resolves the made-up Playwright version, with the lines `pnpm-lock.yaml` of this repository has for the
 test runner's snapshot key and for the library's `packages` entry.

 @param integrity - Digest recorded for the library

 @returns The lock's text

 @example
 ```ts
 const lock = lockWith(integrity,);
 ```
 */
function lockWith(integrity: string,): string {
  return [
    'snapshots:',
    '',
    `  '@playwright/test@${PLAYWRIGHT_VERSION}':`,
    '',
    'packages:',
    '',
    `  playwright-core@${PLAYWRIGHT_VERSION}:`,
    `    resolution: {integrity: ${integrity}, tarball: ${ARCHIVE_ADDRESS}}`,
    `    engines: {node: '>=20'}`,
    '',
  ].join('\n',);
}

/**
 Puts into the checkout a Dockerfile and a lock, and has the stand-in `curl` serve the release archive.

 @param fixture - Runner to prepare

 @param dockerfile - Text of `playwright.Dockerfile`

 @param lock - Text of `pnpm-lock.yaml`, made from the archive's digest; the matching one when left out

 @example
 ```ts
 await prepare({ fixture, },);
 ```
 */
async function prepare(
  {
    fixture,
    dockerfile = `FROM scratch\nARG BUN_VERSION=${BUN_VERSION}\n`,
    lock,
  }: {
    readonly fixture: StepFixture;
    readonly dockerfile?: string;
    readonly lock?: string;
  },
): Promise<void> {
  /**
   A release archive in npm's layout, every file under `package/`.
   */
  const archive = await fixture.makeArchive({
    name: ARCHIVE_NAME,
    top: 'package',
    members: { 'index.mjs': 'export {};\n', },
  },);
  /**
   Bytes of the archive, whose digest the matching lock records.
   */
  const bytes = await readFile(archive.path,);
  /**
   Text of the lock.
   */
  const lockText = lock ?? lockWith(integrityOf(bytes,),);
  await Promise.all([
    writeFile(
      join(
        fixture.checkout,
        'playwright.Dockerfile',
      ),
      dockerfile,
    ),
    writeFile(
      join(
        fixture.checkout,
        'pnpm-lock.yaml',
      ),
      lockText,
    ),
    fixture.answerCurl([
      {
        urlIncludes: ARCHIVE_ADDRESS,
        status: 200,
        bodyFile: archive.path,
      },
    ],),
  ],);
}

/**
 Runs the step with the workflow's environment.

 @param fixture - Runner to run in

 @param extra - More environment variables

 @returns What the step left behind

 @example
 ```ts
 const run = await startStep({ fixture, },);
 ```
 */
async function startStep(
  {
    fixture,
    extra = {},
  }: {
    readonly fixture: StepFixture;
    readonly extra?: Readonly<Record<string, string>>;
  },
): Promise<StepRun> {
  return await fixture.run({
    command: [
      process.execPath,
      join(
        SOURCE_FOLDER,
        'playwright-image-start-check.ts',
      ),
    ],
    env: {
      IMAGE,
      TAG,
      CONTAINER_LIMIT_DISK_WEIGHT: 'off',
      ...extra,
    },
  },);
}

/**
 Whether the stand-in `podman` or `curl` was run at all.

 @param fixture - Runner whose records to look for

 @param name - Record file name

 @returns True when the stand-in left a record

 @example
 ```ts
 const ran = wasRun({ fixture, name: 'podman-calls.jsonl', },);
 ```
 */
function wasRun(
  {
    fixture,
    name,
  }: {
    readonly fixture: StepFixture;
    readonly name: string;
  },
): boolean {
  return existsSync(join(
    fixture.records,
    name,
  ),);
}

//endregion Fixtures: the pins, the release archive and the step

await describe({
  name: 'the step that starts the Playwright image',
  children: [
    it({
      name: 'starts the built image, never a pulled one, with the locked library, the suites\' bound, no network and nothing writable',
      fn: async function startsImage() {
        await using fixture = await createStepFixture();
        await prepare({ fixture, },);
        const run = await startStep({ fixture, },);
        expect(run.stderr,).toBe('',);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toBe(`starting ${IMAGE}:${TAG}\nfake container output\n`,);
        /**
         Where the step unpacked the library.
         */
        const library = join(
          fixture.runnerTemp,
          'playwright-image-start-check',
          'package',
        );
        expect(
          existsSync(join(
            library,
            'index.mjs',
          ),),
        ).toBe(true,);
        /**
         Where the stand-in podman recorded its calls.
         */
        const record = join(
          fixture.records,
          'podman-calls.jsonl',
        );
        /**
         What it recorded, one line per call.
         */
        const recorded = await readFile(
          record,
          'utf8',
        );
        /**
         The calls.
         */
        const calls = recorded
          .trim()
          .split('\n',)
          .map(function parse(line: string,) {
            return JSON.parse(line,) as unknown;
          },);
        expect(calls,).toEqual([
          [
            'run',
            '--rm',
            '--pull=never',
            '--network=none',
            // The bound the browser suites run under, `playwrightBound` in the root `BUILD`.
            ...containerLimitArguments({
              memory: '5g',
              cpus: 4,
              pidsLimit: 2_048,
              environment: { CONTAINER_LIMIT_DISK_WEIGHT: 'off', },
            },),
            '--security-opt',
            'label=disable',
            '--volume',
            `${SOURCE_FOLDER}:/work/start-check:ro`,
            '--volume',
            `${library}:/work/playwright-core:ro`,
            '--workdir',
            '/work',
            `${IMAGE}:${TAG}`,
            'node',
            `/work/start-check/${INSIDE_PROGRAM}`,
            '/work/playwright-core',
            BUN_VERSION,
          ],
        ],);
      },
    },),
    it({
      name: 'ends with the status of the check inside the container, so that the push step does not run',
      fn: async function containerFails() {
        await using fixture = await createStepFixture();
        await prepare({ fixture, },);
        const run = await startStep({ fixture, extra: { FAKE_PODMAN_RUN_EXIT: '1', }, },);
        expect(run.status,).toBe(1,);
      },
    },),
    it({
      name: 'refuses a download that does not hash to what the lock records, and starts nothing',
      fn: async function wrongDigest() {
        await using fixture = await createStepFixture();
        /**
         Bytes that are not the archive's.
         */
        const otherBytes = Buffer.from('other bytes',);
        await prepare({
          fixture,
          lock: lockWith(integrityOf(otherBytes,),),
        },);
        const run = await startStep({ fixture, },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain(`::error title=Unexpected download::${ARCHIVE_NAME} hashes to sha512-`,);
        expect(wasRun({ fixture, name: 'podman-calls.jsonl', },),).toBe(false,);
        /**
         Where the archive would have been unpacked.
         */
        const library = join(
          fixture.runnerTemp,
          'playwright-image-start-check',
          'package',
        );
        expect(existsSync(library,),).toBe(false,);
      },
    },),
    it({
      name: 'ends with the status of curl when the download fails, and starts nothing',
      fn: async function downloadFails() {
        await using fixture = await createStepFixture();
        await prepare({ fixture, },);
        await fixture.answerCurl([{ urlIncludes: ARCHIVE_ADDRESS, status: 404, },],);
        const run = await startStep({ fixture, },);
        // 22 is what curl ends with for an HTTP error under --fail.
        expect(run.status,).toBe(22,);
        expect(wasRun({ fixture, name: 'podman-calls.jsonl', },),).toBe(false,);
      },
    },),
    ...[
      {
        name: 'has no bun version line',
        dockerfile: 'FROM scratch\n',
      },
      {
        name: 'has a bun version line without a value',
        dockerfile: 'ARG BUN_VERSION=\n',
      },
    ].map(function noPinCase({ name, dockerfile, }: { readonly name: string; readonly dockerfile: string; },) {
      return it({
        name: `fails before any download when the Dockerfile ${name}`,
        fn: async function noBunPin() {
          await using fixture = await createStepFixture();
          await prepare({ fixture, dockerfile, },);
          const run = await startStep({ fixture, },);
          expect(run.status,).toBe(1,);
          expect(run.stderr,).toContain("::error::playwright.Dockerfile has no 'ARG BUN_VERSION=<version>' line",);
          expect(wasRun({ fixture, name: 'curl-calls.jsonl', },),).toBe(false,);
        },
      },);
    },),
    ...[
      {
        name: 'has no entry for the library',
        lock: `  '@playwright/test@${PLAYWRIGHT_VERSION}':\n`,
      },
      {
        name: 'records no sha512 digest for it',
        lock: lockWith('sha1-AAAA',),
      },
    ].map(function noDigestCase({ name, lock, }: { readonly name: string; readonly lock: string; },) {
      return it({
        name: `fails before any download when the lock ${name}`,
        fn: async function noDigest() {
          await using fixture = await createStepFixture();
          await prepare({ fixture, lock, },);
          const run = await startStep({ fixture, },);
          expect(run.status,).toBe(1,);
          expect(run.stderr,).toContain(
            `::error::pnpm-lock.yaml records no sha512- digest for playwright-core@${PLAYWRIGHT_VERSION}`,
          );
          expect(wasRun({ fixture, name: 'curl-calls.jsonl', },),).toBe(false,);
        },
      },);
    },),
    it({
      name: 'fails naming the lock when it resolves no Playwright at all',
      fn: async function noPlaywright() {
        await using fixture = await createStepFixture();
        await prepare({ fixture, lock: 'packages:\n', },);
        const run = await startStep({ fixture, },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain("pnpm-lock.yaml holds no resolved '@playwright/test@<version>' entry",);
        expect(wasRun({ fixture, name: 'curl-calls.jsonl', },),).toBe(false,);
      },
    },),
  ],
},);
