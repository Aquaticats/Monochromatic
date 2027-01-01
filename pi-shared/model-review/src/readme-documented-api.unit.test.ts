/**
 Guards the README against the package's exports and the orchestration owner.
 
 The README must name only functions and types the package exports, and must
 name the consumer modules that run a complete attempt and the fallback race.
 
 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  expectTypeOf,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import * as modelReview from '../dist/final/node/index.mjs';
import type {
  StructuredReviewJsonRequest,
  StructuredReviewToolRequest,
} from '../dist/final/node/index.mjs';

//region Fixture paths and names

/**
 Package README guarded by this test.
 */
const README_FILE = join(import.meta.dirname, '..', 'README.md',);

/**
 Source folder of the consumer of this package. The two modules read from it are declared as this package's test inputs
 in the root `BUILD` and in this package's `test.unit` target, so a change to either starts this test.
 */
const CONSUMER_SOURCE_FOLDER = join(
  import.meta.dirname,
  '..',
  '..',
  '..',
  'pi-plugin',
  'goal',
  'src',
);

/**
 Consumer module that owns a complete attempt.
 */
const CONSUMER_ATTEMPTS_FILE = join(CONSUMER_SOURCE_FOLDER, 'review-attempts.ts',);

/**
 Consumer module that owns the fallback race.
 */
const CONSUMER_RUNNER_FILE = join(CONSUMER_SOURCE_FOLDER, 'review-runner.ts',);

/**
 Function names the README must no longer present as this package's API.
 */
const REMOVED_API_NAMES = [
  'runStructuredReviewAttempt',
  'runReviewWithFallback',
  'StructuredReviewContract',
];

//endregion Fixture paths and names

await describe({
  name: 'README documented API',
  children: [
    it({
      name: 'names exported transport functions and types instead of removed orchestration APIs',
      fn: async () => {
        /**
         Package README text.
         */
        const readme = await readFile(README_FILE, 'utf8',);
        for (const removed of REMOVED_API_NAMES)
          expect(readme,).not.toContain(removed,);
        expect(typeof modelReview.runStructuredToolRequest,).toBe('function',);
        expect(typeof modelReview.runStructuredJsonRetries,).toBe('function',);
        expect(typeof modelReview.structuredReviewSignal,).toBe('function',);
        expect(typeof modelReview.extractStructuredJson,).toBe('function',);
        expect(typeof modelReview.ReviewUnavailableError,).toBe('function',);
        expect(typeof modelReview.StructuredReviewProviderError,).toBe('function',);
        expect(readme,).toContain('runStructuredToolRequest()',);
        expect(readme,).toContain('runStructuredJsonRetries()',);
        expect(readme,).toContain('structuredReviewSignal()',);
        expect(readme,).toContain('extractStructuredJson()',);
        expect(readme,).toContain('StructuredReviewToolRequest',);
        expect(readme,).toContain('StructuredReviewJsonRequest',);
        expectTypeOf<StructuredReviewToolRequest>().not.toBeNever();
        expectTypeOf<StructuredReviewJsonRequest>().not.toBeNever();
      },
    },),
    it({
      name: 'names the goal consumer modules that own attempt and fallback orchestration',
      fn: async () => {
        /**
         Package README text.
         */
        const readme = await readFile(README_FILE, 'utf8',);
        expect(readme,).toContain('package/pi-plugin/goal/src/review-attempts.ts',);
        expect(readme,).toContain('package/pi-plugin/goal/src/review-runner.ts',);
        expect(readme,).toContain('`runGoalReviewerAttempt()`',);
        expect(readme,).toContain('`runGoalReviewerPool()`',);
        /**
         Consumer modules named by the README.
         */
        const [attempts, runner,] = await Promise.all([
          readFile(CONSUMER_ATTEMPTS_FILE, 'utf8',),
          readFile(CONSUMER_RUNNER_FILE, 'utf8',),
        ],);
        expect(attempts,).toContain('function runGoalReviewerAttempt(',);
        expect(runner,).toContain('function runGoalReviewerPool(',);
      },
    },),
  ],
},);
