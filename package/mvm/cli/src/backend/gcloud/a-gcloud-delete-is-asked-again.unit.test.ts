/**
 The Compute Engine deletes and label updates mvm sends over HTTPS, against the
 package's stateful write stand-in for Google: a call that got no answer is
 asked again with the same request id, after pauses that grow, inside the named
 bound, and a delete the listing shows gone is reported done.

 Every project, account and token here is made up for the test.

 @module
 */

import type {
  IncomingMessage,
  ServerResponse,
} from 'node:http';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  deleteGcloudInstance,
  deleteGcloudRunCommitDisk,
  GCLOUD_ANSWER_PAUSE_ENV,
  GCLOUD_ANSWER_WAIT_ENV,
  markGcloudRunCommitTemplateDisk,
} from '../../../dist/final/node/index.mjs';
import { it, } from '../../fixture.test-limits.ts';
import {
  createGcloudHttpsWriteStandIn,
  prepareGcloudHttpsFixture,
  startGcloudHttpsServer,
  withGcloudHttpsEnvironment,
  type GcloudHttpsFixture,
  type GcloudHttpsWriteStandIn,
} from './fixture.gcloud-https-server.ts';

//region Constants

/**
 Zone every case uses.
 */
const ZONE = 'us-central1-a';

/**
 Project id every case uses.
 */
const PROJECT = 'blue-example-project';

/**
 Full machine name every case deletes.
 */
const FULL_NAME = 'mvm-delete-asked-again';

/**
 Disk name the disk cases delete or label.
 */
const DISK_NAME = 'mvm-delete-asked-again-disk';

/**
 Run-commit template name the label case writes.
 */
const TEMPLATE_NAME = 'wt-delete-asked-again';

/**
 Pause the growing-pause case asks for, in milliseconds.
 */
const PAUSE_MS = 60;

/**
 Bound the growing-pause case gives all tries together, in milliseconds.
 */
const WAIT_MS = 1_000;

/**
 Bound the bound-reaching cases give all tries together, in milliseconds.
 */
const SHORT_WAIT_MS = 180;

/**
 Pause the bound-reaching cases ask for, in milliseconds.
 */
const SHORT_PAUSE_MS = 30;

/**
 Allowed scheduling slack around a measured wait, in milliseconds.
 */
const SLACK_MS = 450;

/**
 Pause a case that only needs a retry asks for, in milliseconds.
 */
const FAST_PAUSE_MS = 5;

/**
 Lower share of a named pause a loaded computer must still show.
 */
const MINIMUM_SHARE = 0.75;

//endregion Constants

//region Helpers

/**
 Answers one request with the stand-in's 503 body.

 @param response - HTTP response

 @param message - provider words the body carries

 @param status - HTTP status to answer

 @example
 ```ts
 answerFailure(response, 'try later', 503);
 ```
 */
function answerFailure(
  response: ServerResponse,
  message: string,
  status = 503,
): void {
  response.writeHead(
    status,
    { 'content-type': 'application/json', },
  );
  response.end(JSON.stringify({ error: { message, }, },),);
}

/**
 A project record for direct calls.

 @param fixture - fixture whose project id is used

 @returns project record
 */
function projectOf(fixture: GcloudHttpsFixture,) {
  return {
    id: fixture.project,
    projectArgs: [],
    shortForm: `${fixture.project.slice(
      0,
      2,
    )}...`,
  } as const;
}

/**
 Puts one instance record in the stand-in so a delete has something to end.

 @param standIn - write stand-in

 @param fullName - full machine name
 */
function seedInstance(
  standIn: GcloudHttpsWriteStandIn,
  fullName: string,
): void {
  standIn.state.instances.set(
    `${ZONE}/${fullName}`,
    {
      labelFingerprint: 'fp-1',
      labels: { mvm: 'true', },
      name: fullName,
      status: 'RUNNING',
      zone: ZONE,
    },
  );
}

/**
 Puts one disk record in the stand-in so a delete or label write has something
 to act on.

 @param standIn - write stand-in

 @param name - disk name
 */
function seedDisk(
  standIn: GcloudHttpsWriteStandIn,
  name: string,
): void {
  standIn.state.disks.set(
    `${ZONE}/${name}`,
    {
      labelFingerprint: 'fp-1',
      labels: { mvm: 'true', },
      name,
      status: 'READY',
      zone: ZONE,
    },
  );
}

/**
 Request ids the server received for one method and path suffix.

 @param requests - requests the server recorded

 @param method - HTTP method

 @param pathSuffix - suffix of the API path

 @returns each request id in arrival order
 */
function requestIdsFor(
  requests: readonly {
    readonly method: string;
    readonly path: string;
    readonly query: string
  }[],
  method: string,
  pathSuffix: string,
): readonly string[] {
  return requests
    .filter(function matches(request,) {
      return (request.method === method) && request.path.endsWith(pathSuffix,);
    },)
    .map(function idOf(request,) {
      return new URLSearchParams(request.query,).get('requestId',) ?? '';
    },);
}

//endregion Helpers

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'asks an instance delete again after one 503 with the same request id and ends the machine',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn();
        seedInstance(standIn, FULL_NAME,);
        const state = { deletes: 0, };
        await using server = await startGcloudHttpsServer(function failOnce(
          request: IncomingMessage,
          response: ServerResponse,
          url: URL,
        ) {
          if ((request.method === 'DELETE') && url.pathname.includes('/instances/')) {
            state.deletes += 1;
            if (state.deletes === 1) {
              answerFailure(response, 'try later',);
              return;
            }
          }
          standIn.handler(
            request,
            response,
            url,
          );
        },);
        const answer = await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          extra: {
            [GCLOUD_ANSWER_PAUSE_ENV]: String(FAST_PAUSE_MS,),
            [GCLOUD_ANSWER_WAIT_ENV]: String(WAIT_MS,),
          },
          fixture,
          work: async () => await deleteGcloudInstance({
            fullName: FULL_NAME,
            project: projectOf(fixture,),
            zone: ZONE,
          },),
        },);
        expect(answer.status,).toBe(0,);
        expect(state.deletes,).toBe(2,);
        expect(standIn.state.instances.size,).toBe(0,);
        const ids = requestIdsFor(
          server.requests,
          'DELETE',
          `/instances/${FULL_NAME}`,
        );
        expect(ids.length,).toBe(2,);
        expect(ids[0],).toBe(ids[1],);
        expect(await fixture.calls(),).toEqual([],);
      },
    },),
    it({
      name: 'waits between two tries with a pause that doubles, and no longer than the named bound',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn();
        seedInstance(standIn, FULL_NAME,);
        const seenAt: number[] = [];
        const state = { deletes: 0, };
        await using server = await startGcloudHttpsServer(function failTwice(
          request: IncomingMessage,
          response: ServerResponse,
          url: URL,
        ) {
          if ((request.method === 'DELETE') && url.pathname.includes('/instances/')) {
            seenAt.push(Date.now(),);
            state.deletes += 1;
            if (state.deletes <= 2) {
              answerFailure(response, 'try later',);
              return;
            }
          }
          standIn.handler(
            request,
            response,
            url,
          );
        },);
        const measured = await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          extra: {
            [GCLOUD_ANSWER_PAUSE_ENV]: String(PAUSE_MS,),
            [GCLOUD_ANSWER_WAIT_ENV]: String(WAIT_MS,),
          },
          fixture,
          work: async () => {
            const started = Date.now();
            const outcome = await deleteGcloudInstance({
              fullName: FULL_NAME,
              project: projectOf(fixture,),
              zone: ZONE,
            },);
            return {
              elapsedMs: Date.now() - started,
              outcome,
            };
          },
        },);
        expect(measured.outcome.status,).toBe(0,);
        expect(seenAt.length,).toBe(3,);
        const firstGap = (seenAt[1] ?? 0) - (seenAt[0] ?? 0);
        const secondGap = (seenAt[2] ?? 0) - (seenAt[1] ?? 0);
        expect(firstGap,).toBeGreaterThanOrEqual(PAUSE_MS * MINIMUM_SHARE,);
        expect(secondGap,).toBeGreaterThanOrEqual((2 * PAUSE_MS) * MINIMUM_SHARE,);
        expect(measured.elapsedMs,).toBeLessThanOrEqual(WAIT_MS + SLACK_MS,);
        expect(standIn.state.instances.size,).toBe(0,);
      },
    },),
    it({
      name: 'stops asking at the bound and one listing read reports the machine still there',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn();
        seedInstance(standIn, FULL_NAME,);
        const state = { deletes: 0, };
        await using server = await startGcloudHttpsServer(function always503(
          request: IncomingMessage,
          response: ServerResponse,
          url: URL,
        ) {
          if ((request.method === 'DELETE') && url.pathname.includes('/instances/')) {
            state.deletes += 1;
            answerFailure(response, 'try later',);
            return;
          }
          standIn.handler(
            request,
            response,
            url,
          );
        },);
        const result = await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          extra: {
            [GCLOUD_ANSWER_PAUSE_ENV]: String(SHORT_PAUSE_MS,),
            [GCLOUD_ANSWER_WAIT_ENV]: String(SHORT_WAIT_MS,),
          },
          fixture,
          work: async () => {
            const started = Date.now();
            const answer = await deleteGcloudInstance({
              fullName: FULL_NAME,
              project: projectOf(fixture,),
              zone: ZONE,
            },);
            return {
              answer,
              elapsedMs: Date.now() - started,
            };
          },
        },);
        expect(result.answer.apiUnanswered,).toBe(true,);
        expect((result.answer.status === undefined) || (result.answer.status !== 0),).toBe(true,);
        expect(state.deletes,).toBeGreaterThanOrEqual(2,);
        expect(result.elapsedMs,).toBeGreaterThanOrEqual(SHORT_WAIT_MS - SHORT_PAUSE_MS,);
        expect(result.elapsedMs,).toBeLessThanOrEqual(SHORT_WAIT_MS + SLACK_MS,);
        expect(standIn.state.instances.size,).toBe(1,);
      },
    },),
    it({
      name: 'asks a delete again after a broken connection with the same request id and makes no second delete',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn();
        seedInstance(standIn, FULL_NAME,);
        standIn.state.dropAnswerOnce.add(
          `DELETE /projects/${PROJECT}/zones/${ZONE}/instances/${FULL_NAME}`,
        );
        await using server = await startGcloudHttpsServer(standIn.handler,);
        const answer = await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          extra: {
            [GCLOUD_ANSWER_PAUSE_ENV]: String(FAST_PAUSE_MS,),
            [GCLOUD_ANSWER_WAIT_ENV]: String(WAIT_MS,),
          },
          fixture,
          work: async () => await deleteGcloudInstance({
            fullName: FULL_NAME,
            project: projectOf(fixture,),
            zone: ZONE,
          },),
        },);
        expect(answer.status,).toBe(0,);
        expect(standIn.state.instances.size,).toBe(0,);
        const ids = requestIdsFor(
          server.requests,
          'DELETE',
          `/instances/${FULL_NAME}`,
        );
        expect(ids.length,).toBe(2,);
        expect(ids[0],).toBe(ids[1],);
      },
    },),
    it({
      name: 'treats not found on a repeat as a finished delete',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn();
        seedInstance(standIn, FULL_NAME,);
        const state = { deletes: 0, };
        await using server = await startGcloudHttpsServer(function firstThenGone(
          request: IncomingMessage,
          response: ServerResponse,
          url: URL,
        ) {
          if ((request.method === 'DELETE') && url.pathname.includes('/instances/')) {
            state.deletes += 1;
            if (state.deletes === 1) {
              standIn.state.instances.clear();
              answerFailure(response, 'try later',);
              return;
            }
          }
          standIn.handler(
            request,
            response,
            url,
          );
        },);
        const answer = await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          extra: {
            [GCLOUD_ANSWER_PAUSE_ENV]: String(FAST_PAUSE_MS,),
            [GCLOUD_ANSWER_WAIT_ENV]: String(WAIT_MS,),
          },
          fixture,
          work: async () => await deleteGcloudInstance({
            fullName: FULL_NAME,
            project: projectOf(fixture,),
            zone: ZONE,
          },),
        },);
        expect(answer.status,).toBe(0,);
        expect(state.deletes,).toBe(2,);
        expect(standIn.state.instances.size,).toBe(0,);
      },
    },),
    it({
      name: 'reports a delete done when the listing answers that the machine is gone after the bound',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn();
        seedInstance(standIn, FULL_NAME,);
        const state = { deletes: 0, };
        await using server = await startGcloudHttpsServer(function deleteUnansweredButGone(
          request: IncomingMessage,
          response: ServerResponse,
          url: URL,
        ) {
          if ((request.method === 'DELETE') && url.pathname.includes('/instances/')) {
            state.deletes += 1;
            standIn.state.instances.clear();
            answerFailure(response, 'try later',);
            return;
          }
          standIn.handler(
            request,
            response,
            url,
          );
        },);
        const answer = await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          extra: {
            [GCLOUD_ANSWER_PAUSE_ENV]: String(SHORT_PAUSE_MS,),
            [GCLOUD_ANSWER_WAIT_ENV]: String(SHORT_WAIT_MS,),
          },
          fixture,
          work: async () => await deleteGcloudInstance({
            fullName: FULL_NAME,
            project: projectOf(fixture,),
            zone: ZONE,
          },),
        },);
        expect(answer.status,).toBe(0,);
        expect(state.deletes,).toBeGreaterThanOrEqual(2,);
        const listings = standIn.state.requests.filter(function isListing(request,) {
          return (request.method === 'GET') && request.path.endsWith('/instances',);
        },);
        expect(listings.length,).toBe(1,);
      },
    },),
    it({
      name: 'ends an interrupted wait at once without asking the bound out',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn();
        seedInstance(standIn, FULL_NAME,);
        await using server = await startGcloudHttpsServer(function always503(
          request: IncomingMessage,
          response: ServerResponse,
          url: URL,
        ) {
          if ((request.method === 'DELETE') && url.pathname.includes('/instances/')) {
            answerFailure(response, 'try later',);
            return;
          }
          standIn.handler(
            request,
            response,
            url,
          );
        },);
        const cut = await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          extra: {
            [GCLOUD_ANSWER_PAUSE_ENV]: String(PAUSE_MS,),
            [GCLOUD_ANSWER_WAIT_ENV]: String(WAIT_MS,),
          },
          fixture,
          work: async () => {
            const controller = new AbortController();
            const started = Date.now();
            setTimeout(
              function abortIt() {
                controller.abort();
              },
              PAUSE_MS,
            );
            const outcome = await deleteGcloudInstance({
              fullName: FULL_NAME,
              project: projectOf(fixture,),
              signal: controller.signal,
              zone: ZONE,
            },);
            return {
              elapsedMs: Date.now() - started,
              outcome,
            };
          },
        },);
        expect(cut.outcome.apiUnanswered,).toBe(true,);
        expect(cut.elapsedMs,).toBeLessThan(WAIT_MS,);
      },
    },),
    it({
      name: 'asks a disk delete again after one 503 with the same request id and ends the disk',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn();
        seedDisk(standIn, DISK_NAME,);
        const state = { deletes: 0, };
        await using server = await startGcloudHttpsServer(function failOnce(
          request: IncomingMessage,
          response: ServerResponse,
          url: URL,
        ) {
          if ((request.method === 'DELETE') && url.pathname.includes('/disks/')) {
            state.deletes += 1;
            if (state.deletes === 1) {
              answerFailure(response, 'try later',);
              return;
            }
          }
          standIn.handler(
            request,
            response,
            url,
          );
        },);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          extra: {
            [GCLOUD_ANSWER_PAUSE_ENV]: String(FAST_PAUSE_MS,),
            [GCLOUD_ANSWER_WAIT_ENV]: String(WAIT_MS,),
          },
          fixture,
          work: async () => {
            await deleteGcloudRunCommitDisk({
              diskName: DISK_NAME,
              project: projectOf(fixture,),
              zone: ZONE,
            },);
          },
        },);
        expect(state.deletes,).toBe(2,);
        expect(standIn.state.disks.size,).toBe(0,);
        const ids = requestIdsFor(
          server.requests,
          'DELETE',
          `/disks/${DISK_NAME}`,
        );
        expect(ids.length,).toBe(2,);
        expect(ids[0],).toBe(ids[1],);
      },
    },),
    it({
      name: 'asks a disk label write again after one 503 with the same request id',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn();
        seedDisk(standIn, DISK_NAME,);
        const state = { labels: 0, };
        await using server = await startGcloudHttpsServer(function failOnce(
          request: IncomingMessage,
          response: ServerResponse,
          url: URL,
        ) {
          if ((request.method === 'POST') && url.pathname.endsWith('/setLabels',)) {
            state.labels += 1;
            if (state.labels === 1) {
              answerFailure(response, 'try later',);
              return;
            }
          }
          standIn.handler(
            request,
            response,
            url,
          );
        },);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          extra: {
            [GCLOUD_ANSWER_PAUSE_ENV]: String(FAST_PAUSE_MS,),
            [GCLOUD_ANSWER_WAIT_ENV]: String(WAIT_MS,),
          },
          fixture,
          work: async () => {
            await markGcloudRunCommitTemplateDisk({
              disk: {
                name: DISK_NAME,
                zone: ZONE,
              },
              project: projectOf(fixture,),
              templateName: TEMPLATE_NAME,
            },);
          },
        },);
        expect(state.labels,).toBe(2,);
        expect(standIn.state.disks.get(`${ZONE}/${DISK_NAME}`,)?.labels,).toEqual({
          mvm: 'true',
          'mvm-template': TEMPLATE_NAME,
        },);
        const ids = requestIdsFor(
          server.requests,
          'POST',
          '/setLabels',
        );
        expect(ids.length,).toBe(2,);
        expect(ids[0],).toBe(ids[1],);
      },
    },),
  ],
},);
