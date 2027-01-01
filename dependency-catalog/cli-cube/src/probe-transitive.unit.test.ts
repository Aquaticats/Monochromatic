/**
 Tests for the transitive dependency walk's network bound.

 The walk fans out over every direct dependency at a node, and each branch
 fetches a registry manifest. Every network request shares one semaphore of
 {@link PROBE_FETCH_CONCURRENCY} concurrent requests, so the fan-out cannot
 open hundreds of registry requests at once across concurrent walks.

 @module
 */

import {
  mkdtemp,
  rm,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import {
  setTimeout as delay,
} from 'node:timers/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  createCache,
  PROBE_FETCH_CONCURRENCY,
  probeTransitive,
} from '../dist/final/node/exports-for-built-artifact-tests.mjs';

//region Fixtures

/**
 Direct dependency count for each walk; greater than the fetch cap so the
 unbounded fan-out would exceed it without the shared semaphore.
 */
const DEPENDENCIES_PER_WALK = PROBE_FETCH_CONCURRENCY * 2;

/**
 Artificial delay each stubbed registry request holds its slot for, so
 concurrent requests overlap and the peak can be counted.
 */
const FETCH_DELAY_MS = 10;

/**
 Concrete version every fixture manifest declares.
 */
const FIXTURE_VERSION = '1.0.0';

/**
 Root package names for the two walks started together, proving the cap is
 shared across walks rather than per walk.
 */
const ROOT_NAMES = [
  'transitive-root-a',
  'transitive-root-b',
] as const;

/**
 Builds the registry manifest the stub returns for one package name.
 
 @param name - npm package name in the request URL
 
 @returns package manifest whose root lists {@link DEPENDENCIES_PER_WALK} direct deps
 */
function manifestFor(name: string,): {
  readonly 'dist-tags': { readonly latest: string; };
  readonly versions: Record<string, {
    readonly dependencies: Record<string, string>;
  }>;
} {
  /**
   Dependency map for a root package; empty for a leaf dependency.
   */
  const dependencies: Record<string, string> = {};
  /**
   The same list, typed so that any text can be looked up in it.
   */
  const rootNames: readonly string[] = ROOT_NAMES;
  /**
   Whether `name` is one of the two root packages the walks start from.
   */
  const isRoot = rootNames.includes(name,);
  if (isRoot) {
    for (let index = 0; index < DEPENDENCIES_PER_WALK; index += 1) {
      dependencies[`${name}-dep-${String(index,)}`] = FIXTURE_VERSION;
    }
  }
  return {
    'dist-tags': { latest: FIXTURE_VERSION, },
    versions: {
      [FIXTURE_VERSION]: { dependencies, },
    },
  };
}

/**
 Makes an isolated cache directory and hands back a disposer that removes it.
 
 @returns cache root path and the async disposer for `await using`
 */
async function isolatedDirectory(): Promise<{
  readonly rootDir: string;
  [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   Fresh directory under the shared test scratch root.
   */
  const rootDir = await mkdtemp(join(scratchRoot(), 'deps-cube-transitive-',),);
  return {
    rootDir,
    [Symbol.asyncDispose]: async function dispose(): Promise<void> {
      await rm(rootDir, { recursive: true, force: true, },);
    },
  };
}

//endregion Fixtures

await describe({
  name: probeTransitive.name,
  children: [
    it({
      name: 'bounds concurrent registry manifest fetches across walks to the shared cap',
      fn: async ({ sinon, },) => {
        /**
         Isolated cache directory for this walk, removed when the test ends.
         */
        await using isolated = await isolatedDirectory();
        /**
         Cache handle under the isolated root.
         */
        const cache = createCache({ rootDir: isolated.rootDir, },);
        /**
         Requests currently inside the stubbed fetch.
         */
        let activeRequests = 0;
        /**
         Highest simultaneous request count seen during the two walks.
         */
        let peakRequests = 0;

        sinon
          .stub(globalThis, 'fetch',)
          .callsFake(async function fakeFetch(input,) {
            if ((typeof input) !== 'string')
              throw new Error('the stub only answers string registry URLs',);
            activeRequests += 1;
            peakRequests = Math.max(peakRequests, activeRequests,);
            await using slot = {
              [Symbol.asyncDispose]: function releaseRequest(): Promise<void> {
                activeRequests -= 1;
                return Promise.resolve();
              },
            };
            await delay(FETCH_DELAY_MS,);
            /**
             Package name in the URL's last path segment.
             */
            const name = decodeURIComponent(input.slice(input.lastIndexOf('/',) + (1),),);
            return Response.json(manifestFor(name,), { status: 200, },);
          },);

        await Promise.all(ROOT_NAMES.map(async function walk(name,): Promise<number> {
          return await probeTransitive({
            name,
            version: FIXTURE_VERSION,
            cache,
            visited: new Set<string>(),
            depth: 0,
          },);
        },),);

        expect(peakRequests,).toBeGreaterThan(0,);
        expect(peakRequests,).toBeLessThanOrEqual(PROBE_FETCH_CONCURRENCY,);
      },
      timeout: 10_000,
    },),
  ],
},);
