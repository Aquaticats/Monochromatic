/**
 Controls for a Compute Engine delete given `answerWhenAccepted`: Google answers
 the delete request with an operation at once, and the caller is answered then
 without waiting for that operation to finish, while a refused or unanswered
 delete request still says the machine may stand.

 The Google stand-in is the package's stateful HTTPS write stand-in, and the
 working machine is seeded into it; no provider is contacted.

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
  destroyGcloudRunCommitMachine,
  GCLOUD_ANSWER_PAUSE_ENV,
  GCLOUD_ANSWER_WAIT_ENV,
  GCLOUD_RUN_COMMIT_DISK_SIZE_GB,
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
 Region of {@link ZONE}.
 */
const REGION = 'us-central1';

/**
 Project id every case uses.
 */
const PROJECT = 'blue-example-project';

/**
 Machine name without mvm's prefix every case deletes.
 */
const NAME = 'delete-answered-when-accepted';

/**
 Full machine name every case deletes.
 */
const FULL_NAME = `mvm-${NAME}`;

/**
 Worktree template name the destroy cases keep.
 */
const TEMPLATE_NAME = 'wt-delete-answered';

/**
 Name of the disk the template keeps, which a kept template leaves in place.
 */
const TEMPLATE_DISK_NAME = `mvm-${TEMPLATE_NAME}`;

/**
 How many wait polls the stand-in keeps the delete operation running for: with
 the source's half-second operation poll, an awaited operation would take
 {@link DELETE_OPERATION_POLLS} times that.
 */
const DELETE_OPERATION_POLLS = 10;

/**
 Pause the unanswered cases ask for, in milliseconds.
 */
const SHORT_PAUSE_MS = 30;

/**
 Bound the unanswered cases give all tries together, in milliseconds.
 */
const SHORT_WAIT_MS = 180;

//endregion Constants

//region Helpers

/**
 Answers one request with a refusal body.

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
 Puts the kept template disk in the stand-in so a destroy can be seen leaving
 it in place.

 @param standIn - write stand-in
 */
function seedTemplateDisk(standIn: GcloudHttpsWriteStandIn,): void {
  standIn.state.disks.set(
    `${ZONE}/${TEMPLATE_DISK_NAME}`,
    {
      labelFingerprint: 'fp-1',
      labels: { mvm: 'true', 'mvm-template': TEMPLATE_NAME, },
      name: TEMPLATE_DISK_NAME,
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

/**
 Whether the server received an operation wait call.

 @param requests - requests the server recorded

 @returns whether a wait call was made
 */
function waitedForAnOperation(
  requests: readonly {
    readonly method: string;
    readonly path: string
  }[],
): boolean {
  return requests.some(function isWait(request,) {
    return (request.method === 'POST') && request.path.endsWith('/wait',);
  },);
}

/**
 Recorded state of one run-commit machine that keeps its template disk.

 @param fixture - fixture whose project the state names

 @returns map of the one machine's state, by its name
 */
function machineStateOf(fixture: GcloudHttpsFixture,) {
  return new Map([[
    NAME,
    {
      bootDiskType: 'hyperdisk-balanced',
      diskName: TEMPLATE_DISK_NAME,
      diskSizeGb: GCLOUD_RUN_COMMIT_DISK_SIZE_GB,
      diskWasCreatedThisRun: true,
      fullName: FULL_NAME,
      hostMark: '0123456789abcdef',
      name: NAME,
      project: projectOf(fixture,),
      region: REGION,
      templateName: TEMPLATE_NAME,
      templateSaved: true,
      zone: ZONE,
      zones: [ZONE,],
    },
  ],],);
}

//endregion Helpers

await describe({
  name: 'a gcloud delete answered when accepted',
  concurrency: 1,
  children: [
    it({
      name: 'answers as soon as Google returned the delete operation, without waiting for it to finish',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn({ waitPolls: DELETE_OPERATION_POLLS, },);
        seedInstance(standIn, FULL_NAME,);
        await using server = await startGcloudHttpsServer(standIn.handler,);
        const answer = await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => await deleteGcloudInstance({
            answerWhenAccepted: true,
            fullName: FULL_NAME,
            project: projectOf(fixture,),
            zone: ZONE,
          },),
        },);
        expect(answer.status,).toBe(0,);
        expect(standIn.state.instances.size,).toBe(0,);
        expect(waitedForAnOperation(server.requests,),).toBe(false,);
        expect([...standIn.state.operations.values()].map(function statusOf(operation,) {
          return operation.status;
        },),).toEqual(['RUNNING',],);
      },
    },),
    it({
      name: 'answers from the retry with the same request id when the delete answer was lost after Google applied it, without waiting',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn({ waitPolls: DELETE_OPERATION_POLLS, },);
        seedInstance(standIn, FULL_NAME,);
        standIn.state.dropAnswerOnce.add(
          `DELETE /projects/${PROJECT}/zones/${ZONE}/instances/${FULL_NAME}`,
        );
        await using server = await startGcloudHttpsServer(standIn.handler,);
        const answer = await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => await deleteGcloudInstance({
            answerWhenAccepted: true,
            fullName: FULL_NAME,
            project: projectOf(fixture,),
            zone: ZONE,
          },),
        },);
        expect(answer.status,).toBe(0,);
        expect(standIn.state.instances.size,).toBe(0,);
        expect(waitedForAnOperation(server.requests,),).toBe(false,);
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
      name: 'reports a delete Google refused as not accepted and waits for no operation',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn();
        seedInstance(standIn, FULL_NAME,);
        await using server = await startGcloudHttpsServer(function refuseDelete(
          request: IncomingMessage,
          response: ServerResponse,
          url: URL,
        ) {
          if ((request.method === 'DELETE') && url.pathname.includes('/instances/')) {
            answerFailure(
              response,
              'permission denied',
              403,
            );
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
          fixture,
          work: async () => await deleteGcloudInstance({
            answerWhenAccepted: true,
            fullName: FULL_NAME,
            project: projectOf(fixture,),
            zone: ZONE,
          },),
        },);
        expect(answer.status,).not.toBe(0,);
        expect(answer.apiUnanswered,).not.toBe(true,);
        expect(standIn.state.instances.size,).toBe(1,);
        expect(waitedForAnOperation(server.requests,),).toBe(false,);
      },
    },),
    it({
      name: 'reports a delete whose answer never came as unanswered, with the machine still standing',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn();
        seedInstance(standIn, FULL_NAME,);
        await using server = await startGcloudHttpsServer(function loseDelete(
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
        const answer = await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          extra: {
            [GCLOUD_ANSWER_PAUSE_ENV]: String(SHORT_PAUSE_MS,),
            [GCLOUD_ANSWER_WAIT_ENV]: String(SHORT_WAIT_MS,),
          },
          fixture,
          work: async () => await deleteGcloudInstance({
            answerWhenAccepted: true,
            fullName: FULL_NAME,
            project: projectOf(fixture,),
            zone: ZONE,
          },),
        },);
        expect(answer.apiUnanswered,).toBe(true,);
        expect(answer.status,).not.toBe(0,);
        expect(standIn.state.instances.size,).toBe(1,);
        const ids = requestIdsFor(
          server.requests,
          'DELETE',
          `/instances/${FULL_NAME}`,
        );
        expect(ids.length,).toBeGreaterThanOrEqual(2,);
        expect(new Set(ids,).size,).toBe(1,);
        expect(waitedForAnOperation(server.requests,),).toBe(false,);
      },
    },),
    it({
      name: 'reports a delete operation that carries an error as not accepted',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn();
        seedInstance(standIn, FULL_NAME,);
        standIn.state.failFor = function refuseDeleteOperation() {
          return {
            error: {
              code: 403,
              errors: [{
                code: 'forbidden',
                message: 'permission denied',
                reason: 'forbidden',
              },],
              message: 'permission denied',
            },
            kind: 'operation',
          };
        };
        await using server = await startGcloudHttpsServer(standIn.handler,);
        const answer = await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => await deleteGcloudInstance({
            answerWhenAccepted: true,
            fullName: FULL_NAME,
            project: projectOf(fixture,),
            zone: ZONE,
          },),
        },);
        expect(answer.status,).not.toBe(0,);
        expect(standIn.state.instances.size,).toBe(1,);
        expect(waitedForAnOperation(server.requests,),).toBe(false,);
      },
    },),
    it({
      name: 'destroying a run-commit machine completes without waiting for the delete operation and leaves the template disk',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn({ waitPolls: DELETE_OPERATION_POLLS, },);
        seedInstance(standIn, FULL_NAME,);
        seedTemplateDisk(standIn,);
        await using server = await startGcloudHttpsServer(standIn.handler,);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          extra: { MVM_GCLOUD_DESTROY_POLL_MS: '1', },
          fixture,
          work: async () => {
            await destroyGcloudRunCommitMachine({
              machines: machineStateOf(fixture,),
              name: NAME,
              rl: {
                debug() {
                  // The destroy logs no debug line this case checks.
                },
                info() {
                  // The destroy logs no info line this case checks.
                },
              },
              templateSaved: true,
            },);
          },
        },);
        expect(standIn.state.instances.size,).toBe(0,);
        expect(standIn.state.disks.has(`${ZONE}/${TEMPLATE_DISK_NAME}`,),).toBe(true,);
        expect(waitedForAnOperation(server.requests,),).toBe(false,);
        expect([...standIn.state.operations.values()].map(function statusOf(operation,) {
          return operation.status;
        },),).toEqual(['RUNNING',],);
      },
    },),
    it({
      name: 'destroying a run-commit machine says the machine may still stand when Google refused the delete',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn();
        seedInstance(standIn, FULL_NAME,);
        seedTemplateDisk(standIn,);
        await using server = await startGcloudHttpsServer(function refuseDelete(
          request: IncomingMessage,
          response: ServerResponse,
          url: URL,
        ) {
          if ((request.method === 'DELETE') && url.pathname.includes('/instances/')) {
            answerFailure(
              response,
              'permission denied',
              403,
            );
            return;
          }
          standIn.handler(
            request,
            response,
            url,
          );
        },);
        let caught: unknown;
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => {
            try {
              await destroyGcloudRunCommitMachine({
                machines: machineStateOf(fixture,),
                name: NAME,
                rl: {
                  debug() {
                    // The destroy logs no debug line this case checks.
                  },
                  info() {
                    // The destroy logs no info line this case checks.
                  },
                },
                templateSaved: true,
              },);
            }
            catch (error: unknown) {
              caught = error;
            }
          },
        },);
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('did not confirm it gone',);
        expect((caught as Error).message,).toContain(`mvm --backend gcloud destroy ${NAME}`,);
        expect(standIn.state.instances.size,).toBe(1,);
        expect(standIn.state.disks.has(`${ZONE}/${TEMPLATE_DISK_NAME}`,),).toBe(true,);
      },
    },),
  ],
},);
