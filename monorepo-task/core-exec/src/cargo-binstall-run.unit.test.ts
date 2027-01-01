/**
 Exercises the shared `cargo-binstall` runner: a failed transfer is asked again under the shared download retry policy,
 while a missing version, a wrong checksum and a refused signature end at once with the installer's own status and words.

 The stand-in `cargo-binstall` writes its words to standard error and exits with a status. The transfer words and status
 94 are copied from GitHub run 52552162905, job 162597758316 (`rl-red.log`, read only), and from cargo-binstall 1.31.0
 `crates/binstalk/src/errors.rs:248` (`Exit::NoFallbackToCargoInstall = 94`). The missing-version words are built the way
 cargo-binstall 1.31.0 builds them (`crates/binstalk-registry/src/common.rs:308`, wrapped by
 `crates/binstalk/src/ops/resolve.rs:562` with `Exit::Registry = 76` at `crates/binstalk/src/errors.rs:129`). The wrong
 checksum words come from `crates/binstalk-registry/src/common.rs:73` and the refused signature words from
 `crates/binstalk-fetchers/src/lib.rs:76` and `crates/binstalk-fetchers/src/signing/openpgp.rs:604`.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  DOWNLOAD_RETRY_COUNT,
  DOWNLOAD_RETRY_DELAY_SECONDS,
} from '@monochromatic-dev/download-retry-core/ts';
import {
  chmod,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { runCargoBinstall, } from '../dist/final/node/testing.mjs';

//region Fixtures

/**
 Milliseconds in one second, to compare the recorded pause with the shared policy's seconds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Pause factor of `retryWithGrowingWaits`'s default doubling schedule.
 */
const GROWTH_FACTOR = 2;

/**
 Permission bits of a stand-in program: readable and executable by everyone, writable by its owner.
 */
const EXECUTABLE_MODE = 0o755;

/**
 The transfer warning and fatal report a broken GitHub download printed in run 52552162905, job 162597758316, with exit
 status 94 from cargo-binstall 1.31.0 `crates/binstalk/src/errors.rs:248`.
 */
const TRANSFER_FAILURE_STDERR = [
  'cargo-binstall:  WARN resolve: Error while downloading and extracting from fetcher github.com: could not GET ',
  'https://github.com/EmbarkStudios/cargo-about/releases/download/0.9.3/',
  'cargo-about-0.9.3-x86_64-unknown-linux-musl.tar.gz: error sending request for url ',
  '(https://github.com/EmbarkStudios/cargo-about/releases/download/0.9.3/',
  'cargo-about-0.9.3-x86_64-unknown-linux-musl.tar.gz): client error (SendRequest): http2 error: stream error received: ',
  'refused stream before processing any application logic\n',
  'cargo-binstall: ERROR Fatal error:\n',
  '  \u00D7 For crate cargo-about\n',
  '  \u2570\u2500\u25B6 binstall::no_fallback_to_cargo_install\n',
  '      \n',
  '        \u00D7 Fallback to cargo-install is disabled\n',
  '      \n',
].join('');

/**
 The fatal report for a crate version the registry has no matching version for, built from cargo-binstall 1.31.0
 `crates/binstalk-registry/src/common.rs:308` and wrapped with `Exit::Registry = 76`
 (`crates/binstalk/src/ops/resolve.rs:562`, `crates/binstalk/src/errors.rs:129`).
 */
const MISSING_VERSION_STDERR = [
  "cargo-binstall:  INFO resolve: Resolving package: 'cargo-about@=0.9.3'\n",
  'cargo-binstall: ERROR Fatal error:\n',
  '  \u00D7 For crate cargo-about\n',
  '  \u2570\u2500\u25B6 binstall::cargo_registry\n',
  '      \n',
  '        \u00D7 Failed to fetch crate from registry\n',
  "        \u2570\u2500\u25B6 no version matching requirement '=0.9.3'\n",
  '      \n',
].join('');

/**
 The fatal report for a downloaded crate whose SHA-256 differs from the registry checksum, built from cargo-binstall
 1.31.0 `crates/binstalk-registry/src/common.rs:73` and wrapped with `Exit::Registry = 76`
 (`crates/binstalk/src/ops/resolve.rs:580`, `crates/binstalk/src/errors.rs:129`).
 */
const WRONG_CHECKSUM_STDERR = [
  'cargo-binstall: ERROR Fatal error:\n',
  '  \u00D7 For crate cargo-about\n',
  '  \u2570\u2500\u25B6 binstall::cargo_registry\n',
  '      \n',
  '        \u00D7 Failed to fetch crate from registry\n',
  '        \u2570\u2500\u25B6 Expected checksum `',
  '0'.repeat(64,),
  '`, actual checksum `',
  '1'.repeat(64,),
  '`\n',
  '      \n',
].join('');

/**
 The download warning and fatal report for a package whose signature does not verify, built from cargo-binstall 1.31.0
 `crates/binstalk-fetchers/src/lib.rs:76`, `crates/binstalk-fetchers/src/signing/openpgp.rs:604`,
 `crates/binstalk/src/ops/resolve.rs:229` and `crates/binstalk/src/errors.rs:248` (exit status 94).
 */
const REFUSED_SIGNATURE_STDERR = [
  'cargo-binstall:  WARN resolve: Error while downloading and extracting from fetcher github.com: ',
  'Failed to verify signature: OpenPGP signature does not match the package\n',
  'cargo-binstall: ERROR Fatal error:\n',
  '  \u00D7 For crate cargo-about\n',
  '  \u2570\u2500\u25B6 binstall::no_fallback_to_cargo_install\n',
  '      \n',
  '        \u00D7 Fallback to cargo-install is disabled\n',
  '      \n',
].join('');

/**
 Source of the stand-in `cargo-binstall`: it records how many times it was asked, prints the scenario's installer words
 and exits with its status, or installs a marker. src/github-actions-step-fixture-fake-tools.ts builds the repository's
 other stand-in the same way.
 */
const STAND_IN_SOURCE = `
const fs = require('node:fs');
const callsFile = process.env.FAKE_BINSTALL_CALLS;
const calls = fs.existsSync(callsFile) ? Number(fs.readFileSync(callsFile, 'utf8')) : 0;
const attempt = calls + 1;
fs.writeFileSync(callsFile, String(attempt));
const failFirst = process.env.FAKE_BINSTALL_FAIL_FIRST === 'true';
const alwaysFail = process.env.FAKE_BINSTALL_ALWAYS_FAIL === 'true';
if (alwaysFail || (failFirst && attempt === 1)) {
  process.stderr.write(process.env.FAKE_BINSTALL_STDERR ?? '');
  process.exit(Number(process.env.FAKE_BINSTALL_EXIT ?? '1'));
}
fs.writeFileSync(process.env.FAKE_BINSTALL_INSTALLED, 'installed\\n');
process.stdout.write('cargo-binstall:  INFO Installing binaries...\\n');
`;

/**
 One stand-in install scenario.

 @param mode - Installer words and status the stand-in reports

 @param failFirst - Whether only the first attempt fails, or every attempt does
 */
type StandInScenario = {
  readonly stderr: string;
  readonly exit: string;
  readonly failFirst: boolean;
};

//endregion Fixtures

//region Helpers

/**
 Writes one stand-in `cargo-binstall` into a scratch folder and answers the environment that selects its scenario.

 @param directory - Scratch folder of the case

 @param scenario - Installer words, status and which attempts fail

 @returns Paths of the stand-in, its call record and the marker it installs
 */
async function prepareStandIn(
  {
    directory,
    scenario,
  }: {
    readonly directory: string;
    readonly scenario: StandInScenario;
  },
): Promise<{
  readonly program: string;
  readonly calls: string;
  readonly installed: string;
  readonly env: Readonly<Record<string, string>>;
}> {
  /**
   Path of the stand-in program.
   */
  const program = join(
    directory,
    'cargo-binstall',
  );
  /**
   File that counts the stand-in's calls.
   */
  const calls = join(
    directory,
    'calls',
  );
  /**
   File the stand-in writes when it installs.
   */
  const installed = join(
    directory,
    'installed',
  );
  await writeFile(
    program,
    `#!${process.execPath}\n${STAND_IN_SOURCE}`,
  );
  await chmod(
    program,
    EXECUTABLE_MODE,
  );
  return {
    program,
    calls,
    installed,
    env: {
      FAKE_BINSTALL_CALLS: calls,
      FAKE_BINSTALL_INSTALLED: installed,
      FAKE_BINSTALL_STDERR: scenario.stderr,
      FAKE_BINSTALL_EXIT: scenario.exit,
      FAKE_BINSTALL_FAIL_FIRST: String(scenario.failFirst,),
      FAKE_BINSTALL_ALWAYS_FAIL: String(!scenario.failFirst,),
    },
  };
}

/**
 Counts the attempts the stand-in recorded.

 @param calls - Record file the stand-in writes

 @returns Number of times the stand-in ran
 */
async function recordedCalls(calls: string,): Promise<number> {
  return Number(await readFile(
    calls,
    'utf8',
  ),);
}

/**
 Collects the text written to a spy over `process.stderr.write`.

 @param spy - Sinon spy of that writer

 @returns Every chunk joined
 */
function writtenStandardError(
  spy: {
    readonly args: readonly (readonly unknown[])[];
  },
): string {
  return spy.args
    .map(function chunkText(args: readonly unknown[],): string {
      const [chunk,] = args;
      return (typeof chunk) === 'string' ? chunk : '';
    },)
    .join('');
}

/**
 Collects the error a failing runner throws.

 @param work - Work that is expected to throw

 @returns The thrown value, or undefined when the work returned
 */
async function caughtFrom(work: () => Promise<void>,): Promise<unknown> {
  try {
    await work();
    return undefined;
  }
  catch (error) {
    return error;
  }
}

/**
 The pauses a growing-wait schedule of the shared policy takes for this many retries.

 @returns Pause lengths in milliseconds
 */
function expectedWaits(): readonly number[] {
  /**
   First pause in milliseconds, from the shared policy's seconds.
   */
  const firstWaitMilliseconds = DOWNLOAD_RETRY_DELAY_SECONDS * MILLISECONDS_PER_SECOND;
  return Array.from(
    { length: DOWNLOAD_RETRY_COUNT, },
    function pauseAt(_value: unknown, index: number,): number {
      return firstWaitMilliseconds * (GROWTH_FACTOR ** index);
    },
  );
}

//endregion Helpers

await describe({
  name: 'cargo-binstall retry runner',
  concurrency: 1,
  children: [
    it({
      name: 'asks again when a transfer fails once and returns after the installer succeeds on the next attempt',
      fn: async function retriesOnce(ctx,) {
        await using scratch = await usingTempDirectory({ prefix: 'cargo-binstall-retry-once-', },);
        const standIn = await prepareStandIn({
          directory: scratch.path,
          scenario: {
            stderr: TRANSFER_FAILURE_STDERR,
            exit: '94',
            failFirst: true,
          },
        },);
        /**
         Pauses the runner handed to the retry policy.
         */
        const waits: number[] = [];
        /**
         Standard error the runner wrote.
         */
        const standardError = ctx.sinon.spy(process.stderr, 'write',);
        await runCargoBinstall({
          file: standIn.program,
          args: ['--no-confirm', '--version', '0.9.3', '--root', scratch.path, 'cargo-about',],
          cwd: scratch.path,
          env: standIn.env,
          wait: async function recordWait(milliseconds: number,): Promise<void> {
            waits.push(milliseconds,);
          },
        },);
        expect(await recordedCalls(standIn.calls,),).toBe(2,);
        expect(await readFile(standIn.installed, 'utf8',),).toBe('installed\n',);
        expect(waits,).toEqual([expectedWaits()[0],],);
        const stderrText = writtenStandardError(standardError,);
        expect(stderrText,).toContain('error sending request for url',);
        expect(stderrText,).toContain('asking again',);
        expect(stderrText.toLowerCase(),).toContain('failed transfer',);
      },
    },),
    it({
      name: 'ends bounded with the installer words and status when the transfer always fails',
      fn: async function alwaysFails(ctx,) {
        await using scratch = await usingTempDirectory({ prefix: 'cargo-binstall-retry-always-', },);
        const standIn = await prepareStandIn({
          directory: scratch.path,
          scenario: {
            stderr: TRANSFER_FAILURE_STDERR,
            exit: '94',
            failFirst: false,
          },
        },);
        /**
         Pauses the runner handed to the retry policy.
         */
        const waits: number[] = [];
        /**
         Standard error the runner wrote.
         */
        const standardError = ctx.sinon.spy(process.stderr, 'write',);
        const caught = await caughtFrom(async function run() {
          await runCargoBinstall({
            file: standIn.program,
            args: ['--no-confirm', '--version', '0.9.3', '--root', scratch.path, 'cargo-about',],
            cwd: scratch.path,
            env: standIn.env,
            wait: async function recordWait(milliseconds: number,): Promise<void> {
              waits.push(milliseconds,);
            },
          },);
        },);
        expect(caught,).toHaveProperty('status', 94,);
        expect(await recordedCalls(standIn.calls,),).toBe(DOWNLOAD_RETRY_COUNT + 1,);
        expect(waits,).toEqual(expectedWaits(),);
        const stderrText = writtenStandardError(standardError,);
        expect(stderrText,).toContain('error sending request for url',);
        expect(stderrText,).toContain('Fallback to cargo-install is disabled',);
        expect(stderrText.split('asking again',),).toHaveLength(DOWNLOAD_RETRY_COUNT + 1,);
      },
    },),
    it({
      name: 'asks once when the crate version does not exist',
      fn: async function missingVersion(ctx,) {
        await using scratch = await usingTempDirectory({ prefix: 'cargo-binstall-retry-missing-', },);
        const standIn = await prepareStandIn({
          directory: scratch.path,
          scenario: {
            stderr: MISSING_VERSION_STDERR,
            exit: '76',
            failFirst: false,
          },
        },);
        /**
         Pauses the runner handed to the retry policy.
         */
        const waits: number[] = [];
        /**
         Standard error the runner wrote.
         */
        const standardError = ctx.sinon.spy(process.stderr, 'write',);
        const caught = await caughtFrom(async function run() {
          await runCargoBinstall({
            file: standIn.program,
            args: ['--no-confirm', '--version', '0.9.3', '--root', scratch.path, 'cargo-about',],
            cwd: scratch.path,
            env: standIn.env,
            wait: async function recordWait(milliseconds: number,): Promise<void> {
              waits.push(milliseconds,);
            },
          },);
        },);
        expect(caught,).toHaveProperty('status', 76,);
        expect(await recordedCalls(standIn.calls,),).toBe(1,);
        expect(waits,).toEqual([],);
        expect(writtenStandardError(standardError,),).toContain("no version matching requirement '=0.9.3'",);
      },
    },),
    it({
      name: 'asks once when the checksum is wrong',
      fn: async function wrongChecksum(ctx,) {
        await using scratch = await usingTempDirectory({ prefix: 'cargo-binstall-retry-checksum-', },);
        const standIn = await prepareStandIn({
          directory: scratch.path,
          scenario: {
            stderr: WRONG_CHECKSUM_STDERR,
            exit: '76',
            failFirst: false,
          },
        },);
        /**
         Pauses the runner handed to the retry policy.
         */
        const waits: number[] = [];
        /**
         Standard error the runner wrote.
         */
        const standardError = ctx.sinon.spy(process.stderr, 'write',);
        const caught = await caughtFrom(async function run() {
          await runCargoBinstall({
            file: standIn.program,
            args: ['--no-confirm', '--version', '0.9.3', '--root', scratch.path, 'cargo-about',],
            cwd: scratch.path,
            env: standIn.env,
            wait: async function recordWait(milliseconds: number,): Promise<void> {
              waits.push(milliseconds,);
            },
          },);
        },);
        expect(caught,).toHaveProperty('status', 76,);
        expect(await recordedCalls(standIn.calls,),).toBe(1,);
        expect(waits,).toEqual([],);
        expect(writtenStandardError(standardError,),).toContain('Expected checksum `',);
      },
    },),
    it({
      name: 'asks once when the package signature is refused',
      fn: async function refusedSignature(ctx,) {
        await using scratch = await usingTempDirectory({ prefix: 'cargo-binstall-retry-signature-', },);
        const standIn = await prepareStandIn({
          directory: scratch.path,
          scenario: {
            stderr: REFUSED_SIGNATURE_STDERR,
            exit: '94',
            failFirst: false,
          },
        },);
        /**
         Pauses the runner handed to the retry policy.
         */
        const waits: number[] = [];
        /**
         Standard error the runner wrote.
         */
        const standardError = ctx.sinon.spy(process.stderr, 'write',);
        const caught = await caughtFrom(async function run() {
          await runCargoBinstall({
            file: standIn.program,
            args: ['--no-confirm', '--version', '0.9.3', '--root', scratch.path, 'cargo-about',],
            cwd: scratch.path,
            env: standIn.env,
            wait: async function recordWait(milliseconds: number,): Promise<void> {
              waits.push(milliseconds,);
            },
          },);
        },);
        expect(caught,).toHaveProperty('status', 94,);
        expect(await recordedCalls(standIn.calls,),).toBe(1,);
        expect(waits,).toEqual([],);
        expect(writtenStandardError(standardError,),).toContain('Failed to verify signature:',);
      },
    },),
  ],
},);
