/**
 A pnpr registry that lives for one check of `.github/workflows/pnpr-publish.yml`, in a Docker container of the runner: the words
 that start it and the wait until it answers. The rebuild check of the plan job and the image check both use it, each on a runner
 of its own.

 Imports only `node:` modules, because the image check runs before any dependency is installed.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { readFile, } from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';

//region The container

/**
 Where the registry answers on the runner, which its own public URL names too.
 */
export const DISPOSABLE_REGISTRY_ORIGIN: string = 'http://127.0.0.1:17677';

/**
 The signing secret of a registry that is thrown away with its runner, which no other registry holds.
 */
export const DISPOSABLE_REGISTRY_SECRET: string = 'ci-disposable-registry-secret-not-for-production';

/**
 How long a started registry may take to answer that it is ready.
 */
export const READY_DEADLINE_MILLISECONDS: number = 60_000;

/**
 How long the wait pauses between two questions.
 */
export const READY_PAUSE_MILLISECONDS: number = 1_000;

/**
 The words of `docker run` that start one disposable registry. The bounds are those of a verification container, matching the
 local image task.

 @param name - the container's name, which the workflow's stop step removes

 @param configFile - the configuration the registry reads, mounted read-only

 @param image - the pnpr image, pinned by digest

 @returns the words after `docker`

 @example
 ```ts
 disposableRegistryWords({ name: 'pnpr-image-check', configFile: '/w/config.yaml', image: 'ghcr.io/pnpm/pnpr@sha256:…', },);
 ```
 */
export function disposableRegistryWords({
  name,
  configFile,
  image,
}: {
  readonly name: string;
  readonly configFile: string;
  readonly image: string;
},): readonly string[] {
  return [
    'run',
    '--detach',
    '--rm',
    '--init',
    '--name',
    name,
    '--cpus=2',
    '--memory=2g',
    '--pids-limit=256',
    '--blkio-weight=10',
    '--publish',
    '127.0.0.1:17677:7677',
    '--volume',
    `${configFile}:/pnpr/config.yaml:ro`,
    '--env',
    `PNPR_SECRET=${DISPOSABLE_REGISTRY_SECRET}`,
    '--env',
    `PNPR_PUBLIC_URL=${DISPOSABLE_REGISTRY_ORIGIN}`,
    image,
    '--config',
    '/pnpr/config.yaml',
    '--listen',
    '0.0.0.0:7677',
    '--disable-resolver',
  ];
}

/**
 Runs Docker with these words, its output going where the step's does.

 @param words - the words after `docker`

 @throws Error when Docker ends with another status than 0 or cannot be started

 @example
 ```ts
 await runDockerFromPath(['version',],);
 ```
 */
export async function runDockerFromPath(words: readonly string[],): Promise<void> {
  /**
   Docker as it runs.
   */
  const docker = spawn(
    'docker',
    [...words,],
    { stdio: 'inherit', },
  );
  /**
   What Docker ended with, its status first; a Docker that cannot be started rejects instead.
   */
  const ended: readonly unknown[] = await once(
    docker,
    'exit',
  );
  if (ended[0] !== 0) throw new Error(`docker ended with status ${String(ended[0],)}`,);
}

//endregion The container

//region The wait

/**
 Asks the registry whether it is ready until it says so.

 @param origin - where the registry answers

 @param deadlineMilliseconds - how long it may take

 @param pauseMilliseconds - the pause between two questions

 @param refused - called with the HTTP status of an answer that is not ready

 @param unreachable - called with why a question got no answer

 @param timedOut - what the error says when the deadline passed

 @throws Error with `timedOut` when the registry never said it was ready in time

 @example
 ```ts
 await waitUntilRegistryAnswers({ origin, deadlineMilliseconds: 60_000, pauseMilliseconds: 1_000, refused, unreachable, timedOut: 'late', },);
 ```
 */
export async function waitUntilRegistryAnswers({
  origin,
  deadlineMilliseconds,
  pauseMilliseconds,
  refused,
  unreachable,
  timedOut,
}: {
  readonly origin: string;
  readonly deadlineMilliseconds: number;
  readonly pauseMilliseconds: number;
  readonly refused: (status: number,) => void;
  readonly unreachable: (why: string,) => void;
  readonly timedOut: string;
},): Promise<void> {
  /**
   When the wait gives up.
   */
  const deadline = Date.now() + deadlineMilliseconds;
  /* oxlint-disable eslint/no-await-in-loop -- one question, its answer, then the next one. */
  for (;;) {
    try {
      /**
       What the registry answered.
       */
      const health = await fetch(`${origin}/-/ready`,);
      if (health.ok) return;
      refused(health.status,);
    }
    catch (error) {
      // oxlint-disable-next-line no-restricted-syntax/prefer-caught-value-text -- the image check job installs no dependency, so this module imports Node's own modules only.
      unreachable(Error.isError(error,) ? error.message : String(error,),);
    }
    if (Date.now() >= deadline) throw new Error(timedOut,);
    await wait(pauseMilliseconds,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

//endregion The wait

//region The rebuild check's registry

/**
 An answer that is not ready yet is asked again without a line.
 */
function sayNothingOfARefusal(): void {
  // The wait itself says why a question got no answer; a status it got one with is no news.
}

/**
 Starts the empty registry a rebuild check publishes nothing to, from the image the registry's own `Containerfile` pins, and
 waits until it is ready.

 @param repository - the checkout's root

 @param runDocker - how Docker is run

 @param origin - where the started registry answers

 @param deadlineMilliseconds - how long it may take to be ready

 @param pauseMilliseconds - the pause between two questions

 @param say - where a line of the wait is printed

 @throws Error when the `Containerfile` pins no image by digest, Docker fails, or the registry is not ready in time

 @example
 ```ts
 await startRebuildCheckRegistry({ repository: process.cwd(), say: console.log, },);
 ```
 */
export async function startRebuildCheckRegistry({
  repository,
  say,
  runDocker = runDockerFromPath,
  origin = DISPOSABLE_REGISTRY_ORIGIN,
  deadlineMilliseconds = READY_DEADLINE_MILLISECONDS,
  pauseMilliseconds = READY_PAUSE_MILLISECONDS,
}: {
  readonly repository: string;
  readonly say: (line: string,) => void;
  readonly runDocker?: (words: readonly string[],) => Promise<void>;
  readonly origin?: string;
  readonly deadlineMilliseconds?: number;
  readonly pauseMilliseconds?: number;
},): Promise<void> {
  /**
   The registry's own image recipe.
   */
  const containerfile = await readFile(
    join(
      repository,
      'package/config/pnpr/Containerfile',
    ),
    'utf8',
  );
  /**
   The image it builds from, when a digest pins it.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- one fixed pattern, linear in the recipe's length: a FROM line whose image a sha256 digest pins.
  const image = /^FROM (?<pinned>\S+@sha256:[a-f0-9]{64})$/mu.exec(containerfile,)
    ?.groups
    ?.pinned;
  if (image === undefined) throw new Error('The pnpr Containerfile must pin its base image by digest',);
  /**
   The deployed configuration, which the registry mounts.
   */
  const configFile = resolve(
    repository,
    'package/config/pnpr/config.yaml',
  );
  await runDocker(disposableRegistryWords({
    name: 'pnpr-rebuild-check',
    configFile,
    image,
  },),);
  await waitUntilRegistryAnswers({
    origin,
    deadlineMilliseconds,
    pauseMilliseconds,
    refused: sayNothingOfARefusal,
    unreachable: function sayWhy(why,) {
      say(`Waiting for the empty registry: ${why}`,);
    },
    timedOut: 'The empty registry did not become ready',
  },);
}

//endregion The rebuild check's registry
