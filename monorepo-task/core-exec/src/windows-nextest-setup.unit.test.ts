/**
 Cases for the step that installs cargo-nextest at the locked version on a Windows runner, run as a subprocess with a
 stand-in `curl` and `cygpath` and the real `sha256sum` and `tar` of the disposable runner.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  access,
  constants as fileConstants,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createStepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';

/**
 The step program.
 */
const PROGRAM = join(
  import.meta.dirname,
  'windows-nextest-setup.ts',
);

/**
 A version the stand-in lock records, which is no claim about which version is current.
 */
const VERSION = '1.2.3';

/**
 The archive the release publishes for the processor the tests run on, which is x64.
 */
const ARCHIVE = `cargo-nextest-${VERSION}-x86_64-pc-windows-msvc.tar.gz`;

/**
 The step run against a release whose checksum file holds some text.

 @param checksums - builds the checksum file's text from the archive's real digest

 @param lock - the tool lock the checkout holds

 @returns what the step left and whether the program was unpacked

 @example
 ```ts
 await runSetup({ checksums: (digest) => `${digest} *${ARCHIVE}` });
 ```
 */
async function runSetup({
  checksums,
  lock = { tools: { 'cargo:cargo-nextest': { version: VERSION, }, }, },
}: {
  readonly checksums: (digest: string,) => string;
  readonly lock?: unknown;
},): Promise<{
  readonly run: StepRun;
  readonly unpacked: boolean;
}> {
  await using fixture = await createStepFixture();
  await fixture.writeLock(lock,);
  /**
   The release's archive.
   */
  const archive = await fixture.makeArchive({
    name: ARCHIVE,
    top: '',
    members: { 'cargo-nextest.exe': 'binary\n', },
  },);
  /**
   Where the stand-in release serves its files.
   */
  const release = `https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-${VERSION}/`;
  await fixture.answerCurl([
    {
      urlIncludes: `${release}cargo-nextest-${VERSION}-x86_64-pc-windows-msvc.sha256`,
      status: 200,
      body: checksums(archive.sha256,),
    },
    {
      urlIncludes: `${release}${ARCHIVE}`,
      status: 200,
      bodyFile: archive.path,
    },
  ],);
  await fixture.writeProgram({
    name: 'cygpath',
    source: String.raw`process.stdout.write("C:\\runner\\nextest\n");`,
  },);
  /**
   What the step left.
   */
  const run = await fixture.run({
    command: [
      process.execPath,
      PROGRAM,
    ],
    env: {},
  },);
  return {
    run,
    unpacked: await isThere(join(
      fixture.runnerTemp,
      'nextest/cargo-nextest.exe',
    ),),
  };
}

/**
 Whether something is at a path.

 @param path - the path

 @returns whether it exists

 @example
 ```ts
 await isThere('/nowhere');
 ```
 */
async function isThere(path: string,): Promise<boolean> {
  try {
    await access(
      path,
      fileConstants.F_OK,
    );
    return true;
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code !== 'ENOENT') throw error;
    return false;
  }
}

await describe({
  name: 'windows-nextest-setup',
  children: [
    it({
      name: 'installs the locked version once the archive matches the checksum its release publishes',
      fn: async () => {
        const { run, unpacked, } = await runSetup({
          checksums: function both(digest: string,): string {
            return `${digest} *${ARCHIVE}\n${'0'.repeat(digest.length,)} *cargo-nextest-${VERSION}-x86_64-pc-windows-msvc.zip\n`;
          },
        },);
        expect([run.status, run.stderr,],).toStrictEqual([0, '',],);
        expect(run.githubPath,).toBe('C:\\runner\\nextest\n',);
        expect(unpacked,).toBe(true,);
      },
    },),
    it({
      name: 'unpacks nothing when the archive does not match, or the checksum file does not name it',
      fn: async () => {
        /**
         A digest of something else.
         */
        const other = createHash('sha256',)
          .update('another file',)
          .digest('hex',);
        const wrong = await runSetup({
          checksums: function another(): string {
            return `${other} *${ARCHIVE}\n`;
          },
        },);
        expect([wrong.run.status, wrong.run.githubPath, wrong.unpacked,],).toStrictEqual([1, '', false,],);
        const unnamed = await runSetup({
          checksums: function zipAlone(digest: string,): string {
            return `${digest} *cargo-nextest-${VERSION}-x86_64-pc-windows-msvc.zip\n`;
          },
        },);
        expect([unnamed.run.status, unnamed.unpacked,],).toStrictEqual([1, false,],);
        expect(unnamed.run.stderr,).toContain(`records no SHA-256 for ${ARCHIVE}`,);
      },
    },),
    it({
      name: 'stops when the lock records no version',
      fn: async () => {
        const { run, } = await runSetup({
          checksums: function none(): string {
            return '';
          },
          lock: { tools: {}, },
        },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('records no version of cargo-nextest',);
      },
    },),
  ],
},);
