/**
 The throwaway pnpr registry of the publish workflow's checks: the words that start it, the wait until it answers and the step
 program of a rebuild check, in every way it can end. A stand-in `docker` only records, and a server of the test's own stands
 where the registry would answer.

 @module
 */

import {
  join,
  resolve,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  disposableRegistryWords,
  startRebuildCheckRegistry,
} from '../dist/final/node/index.mjs';
import {
  recordedWords,
  runStepProgram,
  scratchFolder,
  serve,
  writeRegistryFiles,
  writeStandInDocker,
} from './pnpr-step-fixture.ts';

/**
 The repository's root, five levels above this file.
 */
const REPOSITORY = join(import.meta.dirname, '../../../..',);

/**
 An image reference as the recipe pins one, made up.
 */
const PINNED = `ghcr.io/pnpm/pnpr:0.0.0@sha256:${'a'.repeat(64,)}`;

/**
 A recipe that pins its base image by digest.
 */
const PINNED_RECIPE = `# a recipe\nFROM ${PINNED}\n`;

/**
 A short deadline for a registry that never answers, in milliseconds.
 */
const SHORT_DEADLINE_MILLISECONDS = 200;

/**
 The pause between two questions in these tests, in milliseconds.
 */
const SHORT_PAUSE_MILLISECONDS = 10;

/**
 A port nothing listens on: the discard port, which no program of this machine serves.
 */
const NOBODY = 'http://127.0.0.1:9';

/**
 Runs the rebuild check's start against a repository of the test's own.

 @param recipe - the recipe's text

 @param origin - where the registry answers

 @param dockerFails - whether Docker ends with an error

 @returns what was asked of Docker and printed, and the error the start ended with
 */
async function startedOn({
  recipe,
  origin,
  dockerFails = false,
}: {
  readonly recipe: string;
  readonly origin: string;
  readonly dockerFails?: boolean;
},): Promise<{
  readonly docker: (readonly string[])[];
  readonly lines: string[];
  readonly ended: string;
  readonly folder: string;
}> {
  await using scratch = await scratchFolder();
  await writeRegistryFiles({ folder: scratch.path, containerfile: recipe, config: 'refs/heads/main\n', },);
  const docker: (readonly string[])[] = [];
  const lines: string[] = [];
  try {
    await startRebuildCheckRegistry({
      repository: scratch.path,
      say: function keep(line: string,) {
        lines.push(line,);
      },
      runDocker: function record(words: readonly string[],) {
        docker.push(words,);
        if (dockerFails) throw new Error('docker ended with status 125',);
      },
      origin,
      deadlineMilliseconds: SHORT_DEADLINE_MILLISECONDS,
      pauseMilliseconds: SHORT_PAUSE_MILLISECONDS,
    },);
    return { docker, lines, ended: '', folder: scratch.path, };
  }
  catch (error) {
    return { docker, lines, ended: Error.isError(error,) ? error.message : String(error,), folder: scratch.path, };
  }
}

await describe({
  name: 'the disposable registry of the publish workflow',
  children: [
    it({
      name: 'is started detached, bounded and on the runner alone, with the throwaway secret and its own public address',
      fn: async () => {
        expect(disposableRegistryWords({ name: 'a-check', configFile: '/w/config.yaml', image: PINNED, },),).toStrictEqual([
          'run', '--detach', '--rm', '--init', '--name', 'a-check',
          '--cpus=2', '--memory=2g', '--pids-limit=256', '--blkio-weight=10',
          '--publish', '127.0.0.1:17677:7677',
          '--volume', '/w/config.yaml:/pnpr/config.yaml:ro',
          '--env', 'PNPR_SECRET=ci-disposable-registry-secret-not-for-production',
          '--env', 'PNPR_PUBLIC_URL=http://127.0.0.1:17677',
          PINNED,
          '--config', '/pnpr/config.yaml', '--listen', '0.0.0.0:7677', '--disable-resolver',
        ],);
      },
    },),
    it({
      name: 'starts the image the recipe pins with the deployed configuration, and returns once it says it is ready',
      fn: async () => {
        let asked = 0;
        await using registry = await serve(function readyOnTheSecondQuestion({ url, },) {
          asked += 1;
          return { status: (url === '/-/ready') && (asked > 1) ? 200 : 503, };
        },);
        const run = await startedOn({ recipe: PINNED_RECIPE, origin: registry.origin, },);
        expect(run.ended,).toBe('',);
        expect(run.docker,).toStrictEqual([disposableRegistryWords({
          name: 'pnpr-rebuild-check',
          configFile: resolve(run.folder, 'package/config/pnpr/config.yaml',),
          image: PINNED,
        },),],);
        expect(asked,).toBe(2,);
        // An answer that is not ready yet is asked again without a line.
        expect(run.lines,).toStrictEqual([],);
      },
    },),
    it({
      name: 'reads the recipe this repository ships',
      fn: async () => {
        await using registry = await serve(function ready() {
          return { status: 200, };
        },);
        const docker: (readonly string[])[] = [];
        await startRebuildCheckRegistry({
          repository: REPOSITORY,
          say: function ignore() {
            // A registry that is ready at once says nothing.
          },
          runDocker: function record(words: readonly string[],) {
            docker.push(words,);
          },
          origin: registry.origin,
        },);
        const images = (docker[0] ?? []).filter((word,) => word.startsWith('ghcr.io/pnpm/pnpr:',) && word.includes('@sha256:',));
        expect(images,).toHaveLength(1,);
      },
    },),
    it({
      name: 'gives up on a registry that never answers, saying each time why',
      fn: async () => {
        const run = await startedOn({ recipe: PINNED_RECIPE, origin: NOBODY, },);
        expect(run.ended,).toBe('The empty registry did not become ready',);
        expect(run.lines.length,).toBeGreaterThan(0,);
        expect(run.lines.every((line,) => line.startsWith('Waiting for the empty registry: ',),),).toBe(true,);
      },
    },),
    it({
      name: 'ends with what Docker said, and waits for nothing, when the container cannot be started',
      fn: async () => {
        const run = await startedOn({ recipe: PINNED_RECIPE, origin: NOBODY, dockerFails: true, },);
        expect(run.ended,).toBe('docker ended with status 125',);
        expect(run.lines,).toStrictEqual([],);
      },
    },),
    it({
      name: 'refuses a recipe whose base image no digest pins, and starts nothing',
      fn: async () => {
        const run = await startedOn({ recipe: 'FROM ghcr.io/pnpm/pnpr:latest\n', origin: NOBODY, },);
        expect(run.ended,).toBe('The pnpr Containerfile must pin its base image by digest',);
        expect(run.docker,).toStrictEqual([],);
      },
    },),
    it({
      name: 'the step program ends non-zero without Docker when the recipe is unpinned, and with Docker\'s failure when it fails',
      fn: async () => {
        await using scratch = await scratchFolder();
        await writeRegistryFiles({ folder: scratch.path, containerfile: 'FROM ghcr.io/pnpm/pnpr:latest\n', config: '', },);
        const record = await writeStandInDocker({ folder: scratch.path, status: 0, },);
        const unpinned = await runStepProgram({
          program: 'start-rebuild-check-registry.ts',
          cwd: scratch.path,
          standIns: scratch.path,
          env: {},
        },);
        expect(unpinned.status,).not.toBe(0,);
        expect(unpinned.stderr,).toContain('must pin its base image by digest',);
        expect(await recordedWords(record,),).toStrictEqual([],);
        await writeRegistryFiles({ folder: scratch.path, containerfile: PINNED_RECIPE, config: '', },);
        await writeStandInDocker({ folder: scratch.path, status: 125, },);
        const failed = await runStepProgram({
          program: 'start-rebuild-check-registry.ts',
          cwd: scratch.path,
          standIns: scratch.path,
          env: {},
        },);
        expect(failed.status,).not.toBe(0,);
        expect((await recordedWords(record,)).slice(0, 2,),).toStrictEqual(['run', '--detach',],);
      },
    },),
  ],
},);
