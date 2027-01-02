/**
 The gone-machine reason asked over the Compute Engine HTTPS readers against a
 small HTTP server on 127.0.0.1, with no real project, account or token.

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
  gcloudMachineGoneReasonOf,
  MACHINE_STILL_STANDS,
} from '../../../dist/final/node/index.mjs';
import { it, } from '../../fixture.test-limits.ts';
import {
  prepareGcloudHttpsFixture,
  startGcloudHttpsServer,
  withGcloudHttpsEnvironment,
  type GcloudHttpsFixture,
} from './fixture.gcloud-https-server.ts';

/**
 Zone every case asks.
 */
const ZONE = 'us-central1-a';

/**
 Machine name without mvm's prefix every case asks about.
 */
const NAME = 'gone-01';

/**
 Full machine name Google Cloud knows.
 */
const FULL_NAME = `mvm-${NAME}`;

/**
 Longest measured time from the command stream breaking to the operations
 listing showing the preempted record, in milliseconds: on 2027-01-02 the
 listing query that first showed it ended 12.56 to 14.15 s after the stream
 broke on machines le-gone2603 to le-gone2608, with insertTime 9.75 to 11.83 s
 after the break.
 */
const RECORD_VISIBLE_AFTER_LOSS_MS = 15_000;

/**
 Answers one request with JSON.

 @param response - HTTP response

 @param status - HTTP status

 @param body - JSON body
 */
function answerJson(
  response: ServerResponse,
  status: number,
  body: unknown,
): void {
  response.writeHead(
    status,
    { 'content-type': 'application/json', },
  );
  response.end(JSON.stringify(body,),);
}

/**
 The target link of one machine's operation.

 @param project - project id

 @param fullName - full machine name

 @returns the targetLink text
 */
function targetLinkOf(
  project: string,
  fullName: string,
): string {
  return `https://www.googleapis.com/compute/v1/projects/${project}/zones/${ZONE}/instances/${fullName}`;
}

/**
 Asks one gone-machine reason with the HTTPS environment around the local server.

 @param serverAnswer - what the server answers for operations list

 @param fixture - prepared HTTPS fixture

 @param extra - extra environment variables

 @returns the answer and every request the server received
 */
async function reasonAgainst({
  extra = {},
  fixture,
  serverAnswer,
}: {
  readonly extra?: Readonly<Record<string, string>>;
  readonly fixture: GcloudHttpsFixture;
  readonly serverAnswer: (
    response: ServerResponse,
    url: URL,
  ) => void;
},) {
  await using server = await startGcloudHttpsServer(function handle(
    _request: IncomingMessage,
    response: ServerResponse,
    url: URL,
  ) {
    if (url.pathname.endsWith('/instances',)) {
      answerJson(
        response,
        200,
        { items: [], },
      );
      return;
    }
    if (url.pathname.endsWith('/operations',)) {
      serverAnswer(
        response,
        url,
      );
      return;
    }
    if (url.pathname.endsWith('/zones',)) {
      answerJson(
        response,
        200,
        { items: [{ name: ZONE, region: 'https://example/regions/us-central1', status: 'UP', },], },
      );
      return;
    }
    answerJson(
      response,
      404,
      { error: { code: 404, message: 'not found', status: 'NOT_FOUND', }, },
    );
  },);
  /**
   Reason the ask answered.
   */
  const reason = await withGcloudHttpsEnvironment({
    apiUrl: server.apiUrl,
    extra: {
      MVM_GCLOUD_ZONES: ZONE,
      ...extra,
    },
    fixture,
    work: async () => await gcloudMachineGoneReasonOf({
      name: NAME,
      zone: ZONE,
    },),
  },);
  return {
    reason,
    requests: server.requests,
  };
}

await describe({
  name: gcloudMachineGoneReasonOf.name,
  concurrency: 1,
  children: [
    it({
      name: 'asks operations of the one gone machine over HTTPS and reads preempted as taken back by Google',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        const asked = await reasonAgainst({
          fixture,
          serverAnswer: function preempted(response, url,) {
            expect(url.pathname,).toBe(`/compute/v1/projects/${fixture.project}/zones/${ZONE}/operations`,);
            expect(url.searchParams.get('filter',),).toBe(`targetLink:*/instances/${FULL_NAME}`,);
            answerJson(
              response,
              200,
              { items: [{ operationType: 'compute.instances.preempted', targetLink: targetLinkOf(fixture.project, FULL_NAME), },], },
            );
          },
        },);
        expect(asked.reason,).toEqual({ kind: 'spot-taken-back', },);
        expect(await fixture.calls(),).toEqual([],);
      },
    },),
    it({
      name: 'reads delete as a deletion by somebody and ignores another machine operation in the answer',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        const asked = await reasonAgainst({
          fixture,
          serverAnswer: function deleted(response,) {
            answerJson(
              response,
              200,
              {
                items: [
                  { operationType: 'compute.instances.preempted', targetLink: targetLinkOf(fixture.project, 'mvm-other',), },
                  { operationType: 'delete', targetLink: targetLinkOf(fixture.project, FULL_NAME), },
                ],
              },
            );
          },
        },);
        expect(asked.reason,).toEqual({
          kind: 'because',
          words: 'Google recorded that the machine was deleted',
        },);
        expect(await fixture.calls(),).toEqual([],);
      },
    },),
    it({
      name: 'leaves the reason unknown when every operations question fails inside the bound, and says the first failure at info once',
      fn: async (ctx,) => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        /**
         Lines the logger printed.
         */
        const printed: string[] = [];
        ctx.sinon.stub(console, 'info',).callsFake(function capture(word: unknown,): void {
          printed.push(String(word,),);
        },);
        const asked = await reasonAgainst({
          extra: {
            MVM_GCLOUD_ANSWER_PAUSE_MS: '1',
            MVM_GCLOUD_GONE_OPERATION_WAIT_MS: '100',
          },
          fixture,
          serverAnswer: function failed(response,) {
            answerJson(
              response,
              500,
              { error: { message: 'unavailable', }, },
            );
          },
        },);
        expect(asked.reason,).toEqual({ kind: 'unknown', },);
        /**
         Lines about a failed operations question.
         */
        const failures = printed.filter(function aboutFailedQuestion(line,) {
          return line.includes('could not ask Google Cloud\'s operations why the machine is gone',);
        },);
        expect(failures,).toHaveLength(1,);
        expect(failures[0],).toContain('HTTP 500',);
        expect(await fixture.calls(),).toEqual([],);
      },
    },),
    it({
      name: 'keeps asking after a question fails and names the reason when the record shows at the measured time',
      fn: async (ctx,) => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        /**
         Lines the logger printed.
         */
        const printed: string[] = [];
        ctx.sinon.stub(console, 'info',).callsFake(function capture(word: unknown,): void {
          printed.push(String(word,),);
        },);
        /**
         Number of operations requests answered so far.
         */
        let seen = 0;
        /**
         Moment the ask started, before the first question.
         */
        const startedAt = Date.now();
        const asked = await reasonAgainst({
          fixture,
          serverAnswer: function lateAfterFailure(response,) {
            seen += 1;
            if (seen === 1) {
              answerJson(
                response,
                500,
                { error: { message: 'unavailable', }, },
              );
              return;
            }
            if ((Date.now() - startedAt) < RECORD_VISIBLE_AFTER_LOSS_MS) {
              answerJson(response, 200, { items: [], },);
              return;
            }
            answerJson(
              response,
              200,
              { items: [{ operationType: 'compute.instances.preempted', targetLink: targetLinkOf(fixture.project, FULL_NAME), },], },
            );
          },
        },);
        expect(asked.reason,).toEqual({ kind: 'spot-taken-back', },);
        /**
         Lines about a failed operations question.
         */
        const failures = printed.filter(function aboutFailedQuestion(line,) {
          return line.includes('could not ask Google Cloud\'s operations why the machine is gone',);
        },);
        expect(failures,).toHaveLength(1,);
        expect(failures[0],).toContain('HTTP 500',);
        expect(seen,).toBeGreaterThan(1,);
        expect(await fixture.calls(),).toEqual([],);
      },
    },),
    it({
      name: 'waits for an operation that comes after an empty listing inside the bound',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        /**
         Number of operations requests answered so far.
         */
        let seen = 0;
        const asked = await reasonAgainst({
          extra: {
            MVM_GCLOUD_ANSWER_PAUSE_MS: '1',
            MVM_GCLOUD_GONE_OPERATION_WAIT_MS: '3000',
          },
          fixture,
          serverAnswer: function late(response,) {
            seen += 1;
            answerJson(
              response,
              200,
              (seen === 1)
                ? { items: [], }
                : { items: [{ operationType: 'compute.instances.preempted', targetLink: targetLinkOf(fixture.project, FULL_NAME), },], },
            );
          },
        },);
        expect(asked.reason,).toEqual({ kind: 'spot-taken-back', },);
        expect(seen,).toBeGreaterThanOrEqual(2,);
        expect(await fixture.calls(),).toEqual([],);
      },
    },),
    it({
      name: 'asks no operations while the machine still stands',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        await using server = await startGcloudHttpsServer(function handle(
          _request: IncomingMessage,
          response: ServerResponse,
          url: URL,
        ) {
          if (url.pathname.endsWith('/instances',)) {
            answerJson(
              response,
              200,
              {
                items: [{
                  name: FULL_NAME,
                  status: 'RUNNING',
                  zone: `https://www.googleapis.com/compute/v1/projects/${fixture.project}/zones/${ZONE}`,
                },],
              },
            );
            return;
          }
          if (url.pathname.endsWith('/zones',)) {
            answerJson(
              response,
              200,
              { items: [{ name: ZONE, region: 'https://example/regions/us-central1', status: 'UP', },], },
            );
            return;
          }
          answerJson(response, 404, { error: { message: 'unexpected', }, },);
        },);
        /**
         What the ask answered while the machine stood.
         */
        const reason = await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          extra: { MVM_GCLOUD_ZONES: ZONE, },
          fixture,
          work: async () => await gcloudMachineGoneReasonOf({
            name: NAME,
            zone: ZONE,
          },),
        },);
        expect(reason,).toBe(MACHINE_STILL_STANDS,);
        expect(server.requests.some(function isOperations(request,) {
          return request.path.endsWith('/operations',);
        },),).toBe(false,);
        expect(await fixture.calls(),).toEqual([],);
      },
    },),
  ],
},);
