/**
 An ordinary Google Cloud read over HTTPS against the local stand-in server is
 faster than starting the stand-in gcloud program for the same answer, timed
 in turns on this computer.

 Both sides answer the same empty disk listing. The subject reads gcloud's
 configuration and cached token and sends one HTTP request; the control starts
 a Node program standing in for gcloud. The bound is generous because host load
 moves both sides together, and the comparison is in turns.

 @module
 */

import { join, } from 'node:path';

import spawn from 'nano-spawn';

import {
  describe,
  expect,
  expectWithinTimesOfControl,
} from '@monochromatic-dev/test-harness-core/ts';

import { listGcloudDisks, } from '../../../dist/final/node/index.mjs';
import { it, } from '../../fixture.test-limits.ts';
import {
  prepareGcloudHttpsFixture,
  startGcloudHttpsServer,
  withGcloudHttpsEnvironment,
} from './fixture.gcloud-https-server.ts';

/**
 Zone the listing searches.
 */
const ZONE = 'us-central1-a';

/**
 Most the HTTPS read may take as a multiple of starting the stand-in gcloud.
 */
const MOST_TIMES_STARTING_GCLOUD = 2.5;

await describe({
  name: 'speed of the Google Cloud HTTPS read',
  concurrency: 1,
  children: [
    it({
      name: `answers a disk listing within ${String(MOST_TIMES_STARTING_GCLOUD,)} times starting gcloud`,
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        await using server = await startGcloudHttpsServer(function handle(_request, response,) {
          response.writeHead(
            200,
            { 'content-type': 'application/json', },
          );
          response.end('{"items":[]}',);
        },);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => {
            /**
             Project record of the listing.
             */
            const project = {
              id: fixture.project,
              projectArgs: [],
              shortForm: `${fixture.project.slice(
                0,
                2,
              )}...`,
            } as const;
            // A read that kept a good answer proves the subject did the job.
            const warm = await listGcloudDisks({
              project,
              zones: [ZONE,],
            },);
            if (warm.length > 0)
              throw new Error('the speed case expected an empty disk listing',);
            await expectWithinTimesOfControl({
              what: 'the Google Cloud HTTPS disk read',
              mostTimes: MOST_TIMES_STARTING_GCLOUD,
              subject: async function readOverHttps() {
                /**
                 Start of one turn.
                 */
                const started = performance.now();
                await listGcloudDisks({
                  project,
                  zones: [ZONE,],
                },);
                return performance.now() - started;
              },
              control: async function startGcloud() {
                /**
                 Start of one turn.
                 */
                const started = performance.now();
                await spawn(
                  join(
                    fixture.bin,
                    'gcloud',
                  ),
                  [
                    'compute',
                    'disks',
                    'list',
                  ],
                  { env: { ...process.env, MVM_TEST_GCLOUD_CALLS: join(fixture.dir, 'control-calls.txt'), }, },
                );
                return performance.now() - started;
              },
            },);
            expect(await fixture.calls(),).toEqual([],);
          },
        },);
      },
      timeout: 120_000,
    },),
  ],
},);
