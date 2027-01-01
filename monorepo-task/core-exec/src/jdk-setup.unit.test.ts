/**
 Exercises `jdk-setup.ts` through a subprocess with a stand-in `curl` that serves a made-up JDK archive, and the
 machine's own `sha256sum` and `tar`.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { FAKE_RECORD_DIRECTORY_VARIABLE, } from './github-actions-step-fixture-fake-tools.ts';
import {
  createStepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';

/**
 The program under test.
 */
const PROGRAM = join(import.meta.dirname, 'jdk-setup.ts',);

/**
 The JDK release of the fixture's lock.
 */
const VERSION = 'temurin-21.0.1';

/**
 The one folder a JDK archive holds everything in.
 */
const ARCHIVE_TOP = 'jdk-21';

/**
 Address of the made-up archive.
 */
const ADDRESS = 'https://example.invalid/jdk.tar.gz';

/**
 Source of the stand-in `java` the archive holds, which records how it was run.
 */
const JAVA_SOURCE = `
const fs = require('node:fs');
const path = require('node:path');
fs.writeFileSync(path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, 'java.json'), JSON.stringify(process.argv.slice(2)));
`;

/**
 Runs the step over a lock and a served archive.

 @param lock - Changes the lock from the one that describes the served archive
 @param runner - Runner operating system and architecture

 @returns What the step left, the runner folder, and how `java` was run

 @example
 ```ts
 const { run, } = await install({},);
 ```
 */
async function install(
  {
    sha256,
    version = VERSION,
    platform = 'linux-x64',
    runner = {
      RUNNER_OS: 'Linux',
      RUNNER_ARCH: 'X64',
    },
  }: {
    readonly sha256?: string;
    readonly version?: string;
    readonly platform?: string;
    readonly runner?: Readonly<Record<string, string>>;
  },
): Promise<{
  readonly run: StepRun;
  readonly runnerTemp: string;
  readonly java: string;
}> {
  await using fixture = await createStepFixture();
  const archive = await fixture.makeArchive({
    name: 'jdk.tar.gz',
    top: ARCHIVE_TOP,
    members: { 'bin/java': JAVA_SOURCE, },
  },);
  await fixture.answerCurl([{ urlIncludes: ADDRESS, status: 200, bodyFile: archive.path, },],);
  await fixture.writeLock({
    tools: {
      java: {
        version,
        artifacts: { [platform]: { url: ADDRESS, sha256: sha256 ?? archive.sha256, }, },
      },
    },
  },);
  const run = await fixture.run({ command: [process.execPath, PROGRAM,], env: runner, },);
  return {
    run,
    runnerTemp: fixture.runnerTemp,
    java: run.status === 0 ? await readFile(join(fixture.records, 'java.json',), 'utf8',) : '',
  };
}

await describe({
  name: 'jdk-setup',
  children: [
    it({
      name: 'installs the archive the lock records, hands it to the job, and asks it for its version',
      fn: async function installs() {
        const { run, runnerTemp, java, } = await install({},);
        expect(run.status,).toBe(0,);
        expect(run.githubEnv,).toBe(`JAVA_HOME=${runnerTemp}/${VERSION}\n`,);
        expect(run.githubPath,).toBe(`${runnerTemp}/${VERSION}/bin\n`,);
        expect(java,).toBe('["-version"]',);
      },
    },),
    it({
      name: 'stops on an archive whose digest is not the lock\'s, before anything reaches the job',
      fn: async function mismatch() {
        const { run, } = await install({ sha256: '0'.repeat(64,), },);
        expect(run.status,).toBe(1,);
        expect(run.stdout,).toContain('FAILED',);
        expect(run.githubEnv,).toBe('',);
        expect(run.githubPath,).toBe('',);
      },
    },),
    ...([
      ['a runner it has no archive for', { runner: { RUNNER_OS: 'macOS', RUNNER_ARCH: 'ARM64', }, }, 'unsupported runner macOS-ARM64',],
      ['a lock without a Java version', { version: '', }, '::error::No Java version in chromapm.lock.json.',],
      ['a lock without an archive for the runner', { platform: 'linux-arm64', }, '::error::chromapm.lock.json has no JDK url and sha256 for linux-x64.',],
    ] as const).map(function refusal([label, request, message,]) {
      return it({
        name: `refuses ${label}`,
        fn: async function refuses() {
          const { run, } = await install(request,);
          expect(run.status,).toBe(1,);
          expect(run.stderr,).toContain(message,);
          expect(run.githubEnv,).toBe('',);
        },
      },);
    },),
  ],
},);
