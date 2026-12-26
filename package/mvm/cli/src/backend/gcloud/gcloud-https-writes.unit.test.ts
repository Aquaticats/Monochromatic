/**
 The Compute Engine writes mvm sends over HTTPS, against the extended stand-in
 of Google's answers and a disposable gcloud configuration folder.

 No real project, account or token is used, and no provider is contacted.
 The gcloud error shapes used by the failure cases are the stand-in's own
 answer bodies, built the way the Compute Engine API builds them; no claim
 about a real refusal rests on them.

 @module
 */

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  isNameTakenRefusal,
  isQuotaExceededRefusal,
  isZoneCapacityRefusal,
  NO_OPTION_QUOTA_REFUSAL,
  optionQuotaRefusalOf,
  runGcloud,
} from '../../../dist/final/node/index.mjs';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import { it, } from '../../fixture.test-limits.ts';
import {
  createGcloudHttpsWriteStandIn,
  prepareGcloudHttpsFixture,
  startGcloudHttpsServer,
  withGcloudHttpsEnvironment,
} from './fixture.gcloud-https-server.ts';

/**
 Zone every case uses.
 */
const ZONE = 'us-central1-a';

/**
 Project id every case uses.
 */
const PROJECT = 'blue-example-project';

/**
 Arguments of one disk create in this zone.

 @param name - disk name

 @returns gcloud words after the executable
 */
function diskCreateArgs(name: string,): readonly string[] {
  return [
    'compute',
    'disks',
    'create',
    name,
    `--zone=${ZONE}`,
    '--image-family=ubuntu-2404-lts-amd64',
    '--image-project=ubuntu-os-cloud',
    '--size=50GB',
    '--type=pd-balanced',
    '--labels=mvm=true',
  ];
}

/**
 Arguments of one run-commit instance create in this zone.

 @param name - instance name

 @param diskName - disk attached as boot

 @returns gcloud words after the executable
 */
function instanceCreateArgs(name: string, diskName: string,): readonly string[] {
  return [
    'compute',
    'instances',
    'create',
    name,
    '--machine-type=n4-highcpu-4',
    `--disk=name=${diskName},boot=yes,auto-delete=no`,
    '--no-service-account',
    '--no-scopes',
    '--network=default',
    '--subnet=default',
    '--no-address',
    '--tags=mvm-ssh',
    '--labels=mvm=true',
    '--metadata=ssh-keys=ubuntu:ssh-ed25519 AAAA test',
    '--provisioning-model=SPOT',
    '--instance-termination-action=DELETE',
    '--max-run-duration=24h',
    `--zone=${ZONE}`,
  ];
}

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'creates a disk and an instance over HTTPS, waits each operation by its name and starts no gcloud',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn({ waitPolls: 1, },);
        await using server = await startGcloudHttpsServer(standIn.handler,);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => {
            const disk = await runGcloud({ args: diskCreateArgs('mvm-wt-a',), },);
            expect(disk.status,).toBe(0,);
            const instance = await runGcloud({
              args: instanceCreateArgs('mvm-wt-b', 'mvm-wt-a',),
            },);
            expect(instance.status,).toBe(0,);
            // The create answer carries the instance record gcloud's create prints.
            expect(JSON.parse(instance.stdout,),).toMatchObject({
              labels: { mvm: 'true', },
              name: 'mvm-wt-b',
              status: 'RUNNING',
            },);
            expect(standIn.state.instances.size,).toBe(1,);
            const waitCalls = standIn.state.requests.filter(function isWait(request,) {
              return (request.method === 'POST') && request.path.endsWith('/wait',);
            },);
            expect(waitCalls.length,).toBeGreaterThanOrEqual(2,);
            expect(waitCalls.every(function namesOperation(request,) {
              return request.path.includes('/operations/operation-')
                && request.path.endsWith('/wait',);
            },),).toBe(true,);
            const mutations = standIn.state.requests.filter(function isMutation(request,) {
              return (request.method === 'POST') && (!request.path.endsWith('/wait',));
            },);
            expect(mutations.length,).toBe(2,);
            expect(mutations.every(function carriesRequestId(request,) {
              const id = new URLSearchParams(request.query,).get('requestId',) ?? '';
              return (id.length === 36) && (id !== '00000000-0000-0000-0000-000000000000');
            },),).toBe(true,);
          },
        },);
        expect(await fixture.calls(),).toEqual([],);
      },
    },),
    it({
      name: 'classifies a capacity refusal from the operation error fields, not its prose',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn();
        standIn.state.failFor = function refuseCapacity() {
          return {
            error: {
              code: 400,
              errors: [{
                code: 'ZONE_RESOURCE_POOL_EXHAUSTED',
                message: 'words that mention nothing familiar',
                reason: 'ZONE_RESOURCE_POOL_EXHAUSTED',
              },],
              message: 'words that mention nothing familiar',
            },
            kind: 'operation',
          };
        };
        await using server = await startGcloudHttpsServer(standIn.handler,);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => {
            const answer = await runGcloud({
              args: diskCreateArgs('mvm-wt-a',),
            },);
            expect(answer.status,).not.toBe(0,);
            expect(isZoneCapacityRefusal(answer,),).toBe(true,);
            expect(isQuotaExceededRefusal(answer,),).toBe(false,);
          },
        },);
        expect(await fixture.calls(),).toEqual([],);
      },
    },),
    it({
      name: 'classifies a quota refusal from the reason and metric fields, naming the family quota',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn();
        standIn.state.failFor = function refuseQuota() {
          return {
            kind: 'http',
            status: 403,
            body: {
              error: {
                code: 403,
                errors: [{
                  code: 'QUOTA_EXCEEDED',
                  message: "Quota 'C3_CPUS' exceeded. Limit: 24.0 in region us-central1.",
                  reason: 'QUOTA_EXCEEDED',
                },],
                message: "Quota 'C3_CPUS' exceeded. Limit: 24.0 in region us-central1.",
              },
            },
          };
        };
        await using server = await startGcloudHttpsServer(standIn.handler,);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => {
            const answer = await runGcloud({
              args: diskCreateArgs('mvm-wt-a',),
            },);
            expect(isQuotaExceededRefusal(answer,),).toBe(true,);
            expect(optionQuotaRefusalOf(answer,),).toEqual({
              metric: 'C3_CPUS',
              region: 'us-central1',
            },);
            expect(optionQuotaRefusalOf(answer,) === NO_OPTION_QUOTA_REFUSAL,).toBe(false,);
          },
        },);
        expect(await fixture.calls(),).toEqual([],);
      },
    },),
    it({
      name: 'classifies an already-there refusal from the reason field, not its prose',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn();
        await using server = await startGcloudHttpsServer(standIn.handler,);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => {
            const first = await runGcloud({ args: diskCreateArgs('mvm-wt-a',), },);
            expect(first.status,).toBe(0,);
            standIn.state.failFor = function refuseConflict() {
              return {
                kind: 'http',
                status: 409,
                body: {
                  error: {
                    code: 409,
                    errors: [{
                      code: 'alreadyExists',
                      message: 'opaque wording',
                      reason: 'alreadyExists',
                    },],
                    message: 'opaque wording',
                  },
                },
              };
            };
            const second = await runGcloud({ args: diskCreateArgs('mvm-wt-a',), },);
            expect(isNameTakenRefusal(second,),).toBe(true,);
            expect(isQuotaExceededRefusal(second,),).toBe(false,);
            expect(standIn.state.disks.size,).toBe(1,);
          },
        },);
        expect(await fixture.calls(),).toEqual([],);
      },
    },),
    it({
      name: 'classifies a gone resource from the 404 notFound field',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn();
        await using server = await startGcloudHttpsServer(standIn.handler,);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => {
            const answer = await runGcloud({
              args: [
                'compute',
                'disks',
                'delete',
                'mvm-wt-gone',
                `--zone=${ZONE}`,
                '--quiet',
              ],
            },);
            expect(answer.status === 0,).toBe(false,);
            expect(answer.stderr.includes('notFound',),).toBe(true,);
            expect(standIn.state.disks.size,).toBe(0,);
          },
        },);
        expect(await fixture.calls(),).toEqual([],);
      },
    },),
    it({
      name: 'tells a no-answer refusal apart and leaves it to the caller retry',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn();
        standIn.state.failFor = function refuseUnavailable() {
          return {
            kind: 'http',
            status: 503,
            body: { error: { message: 'try later', }, },
          };
        };
        await using server = await startGcloudHttpsServer(standIn.handler,);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => {
            const answer = await runGcloud({
              args: diskCreateArgs('mvm-wt-a',),
            },);
            expect(answer.apiUnanswered,).toBe(true,);
            expect(answer.timedOut,).toBe(false,);
            expect(standIn.state.disks.size,).toBe(0,);
          },
        },);
        expect(await fixture.calls(),).toEqual([],);
      },
    },),
    it({
      name: 'makes one machine when the answer is lost after it was made and the request is sent again',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn({ waitPolls: 1, },);
        await using server = await startGcloudHttpsServer(standIn.handler,);
        const args = instanceCreateArgs('mvm-wt-lost', 'mvm-wt-disk',);
        const requestId = '11111111-2222-4333-8444-555555555555';
        standIn.state.dropAnswerOnce.add(`POST /projects/${PROJECT}/zones/${ZONE}/instances`,);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => {
            const first = await runGcloud({ args, requestId, },);
            expect(first.apiUnanswered,).toBe(true,);
            expect(standIn.state.instances.size,).toBe(1,);
            const second = await runGcloud({ args, requestId, },);
            expect(second.status,).toBe(0,);
            expect(standIn.state.instances.size,).toBe(1,);
            const creates = standIn.state.requests.filter(function isCreate(request,) {
              return (request.method === 'POST') && request.path.endsWith('/instances',);
            },);
            expect(creates.length,).toBe(2,);
            expect(new URLSearchParams(creates[0]?.query ?? '',).get('requestId',),)
              .toBe(new URLSearchParams(creates[1]?.query ?? '',).get('requestId',),);
          },
        },);
        expect(await fixture.calls(),).toEqual([],);
      },
    },),
    it({
      name: 'creates two disks at once and waits both operations',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn({ waitPolls: 1, },);
        await using server = await startGcloudHttpsServer(standIn.handler,);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => {
            const answers = await Promise.all([
              runGcloud({ args: diskCreateArgs('mvm-wt-one',), },),
              runGcloud({ args: diskCreateArgs('mvm-wt-two',), },),
            ],);
            expect(answers.map(function status(answer,) {
              return answer.status;
            },),).toEqual([
              0,
              0,
            ],);
            expect(standIn.state.disks.size,).toBe(2,);
          },
        },);
        expect(await fixture.calls(),).toEqual([],);
      },
    },),
    it({
      name: 'updates a disk label over HTTPS after reading the disk',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn();
        await using server = await startGcloudHttpsServer(standIn.handler,);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => {
            expect((await runGcloud({ args: diskCreateArgs('mvm-wt-a',), },)).status,).toBe(0,);
            const labeled = await runGcloud({
              args: [
                'compute',
                'disks',
                'update',
                'mvm-wt-a',
                `--zone=${ZONE}`,
                '--update-labels=mvm-run-commit=wt-a',
              ],
            },);
            expect(labeled.status,).toBe(0,);
            expect(standIn.state.disks.get(`${ZONE}/mvm-wt-a`,)?.labels,).toEqual({
              mvm: 'true',
              'mvm-run-commit': 'wt-a',
            },);
          },
        },);
        expect(await fixture.calls(),).toEqual([],);
      },
    },),
    it({
      name: 'deletes an instance and the disks it carried when asked',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn();
        await using server = await startGcloudHttpsServer(standIn.handler,);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => {
            expect((await runGcloud({ args: diskCreateArgs('mvm-wt-a',), },)).status,).toBe(0,);
            expect((await runGcloud({
              args: instanceCreateArgs('mvm-wt-b', 'mvm-wt-a',),
            },)).status,).toBe(0,);
            const deleted = await runGcloud({
              args: [
                'compute',
                'instances',
                'delete',
                'mvm-wt-b',
                `--zone=${ZONE}`,
                '--quiet',
                '--delete-disks=all',
              ],
            },);
            expect(deleted.status,).toBe(0,);
            expect(standIn.state.instances.size,).toBe(0,);
            expect(standIn.state.disks.size,).toBe(0,);
          },
        },);
        expect(await fixture.calls(),).toEqual([],);
      },
    },),
    it({
      name: 'falls back to gcloud with one line for a write flag the HTTPS path does not translate',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn();
        await using server = await startGcloudHttpsServer(standIn.handler,);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          extra: { MVM_TEST_GCLOUD_ANSWER: '[]', },
          fixture,
          work: async () => {
            const answer = await runGcloud({
              args: [
                'compute',
                'disks',
                'create',
                'mvm-wt-a',
                `--zone=${ZONE}`,
                '--size=50GB',
                '--type=pd-balanced',
                '--unknown-flag=yes',
              ],
            },);
            expect(answer.status,).toBe(0,);
          },
        },);
        expect(await fixture.calls(),).toEqual([
          'compute disks create mvm-wt-a --zone=us-central1-a --size=50GB --type=pd-balanced --unknown-flag=yes --format=json',
        ],);
        expect(standIn.state.requests,).toHaveLength(0,);
      },
    },),
    it({
      name: 'refuses at the stand-in what Google refuses: non-UUID id, unknown query, unexpected body, unknown field',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn();
        await using server = await startGcloudHttpsServer(standIn.handler,);
        const base = `${server.apiUrl}/projects/${PROJECT}/zones/${ZONE}/disks`;
        async function post({ body, path, }: {
          readonly body: unknown;
          readonly path: string;
        },): Promise<Response> {
          return await fetch(path, {
            body: JSON.stringify(body,),
            headers: { 'content-type': 'application/json', },
            method: 'POST',
          },);
        }
        const badId = await post({ body: { name: 'd', sizeGb: '10', type: 't', }, path: `${base}?requestId=not-a-uuid`, },);
        expect(badId.status,).toBe(400,);
        const zeroId = await post({ body: { name: 'd', sizeGb: '10', type: 't', }, path: `${base}?requestId=00000000-0000-0000-0000-000000000000`, },);
        expect(zeroId.status,).toBe(400,);
        const unknownQuery = await post({ body: { name: 'd', sizeGb: '10', type: 't', }, path: `${base}?maxPollSeconds=5`, },);
        expect(unknownQuery.status,).toBe(400,);
        const unknownField = await post({ body: { name: 'd', sizeGb: '10', type: 't', zzz: 1, }, path: `${base}?requestId=11111111-2222-4333-8444-555555555555`, },);
        expect(unknownField.status,).toBe(400,);
        const bodyOnWait = await fetch(`${server.apiUrl}/projects/${PROJECT}/zones/${ZONE}/operations/operation-1/wait?requestId=11111111-2222-4333-8444-555555555555`, {
          body: '{}',
          method: 'POST',
        },);
        expect(bodyOnWait.status,).toBe(400,);
      },
    },),
    it({
      name: 'answers a repeated request id with the first operation, so a second create makes no second disk',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn();
        await using server = await startGcloudHttpsServer(standIn.handler,);
        const requestId = '21111111-2222-4333-8444-555555555555';
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => {
            const first = await runGcloud({
              args: diskCreateArgs('mvm-wt-a',),
              requestId,
            },);
            expect(first.status,).toBe(0,);
            const second = await runGcloud({
              args: diskCreateArgs('mvm-wt-a',),
              requestId,
            },);
            expect(second.status,).toBe(0,);
            expect(standIn.state.disks.size,).toBe(1,);
            const creates = standIn.state.requests.filter(function isCreate(request,) {
              return (request.method === 'POST') && request.path.endsWith('/disks',);
            },);
            expect(creates.length,).toBe(2,);
            expect(creates[0]?.query,).toBe(creates[1]?.query,);
          },
        },);
        expect(await fixture.calls(),).toEqual([],);
      },
    },),
    it({
      name: 'makes, deletes and makes the same disk name again with a new id and a new disk',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn();
        await using server = await startGcloudHttpsServer(standIn.handler,);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => {
            expect((await runGcloud({ args: diskCreateArgs('mvm-wt-a',), },)).status,).toBe(0,);
            const deleted = await runGcloud({
              args: ['compute', 'disks', 'delete', 'mvm-wt-a', `--zone=${ZONE}`, '--quiet',],
            },);
            expect(deleted.status,).toBe(0,);
            expect((await runGcloud({ args: diskCreateArgs('mvm-wt-a',), },)).status,).toBe(0,);
            expect(standIn.state.disks.size,).toBe(1,);
            const creates = standIn.state.requests.filter(function isCreate(request,) {
              return (request.method === 'POST') && request.path.endsWith('/disks',);
            },);
            expect(creates.length,).toBe(2,);
            expect(creates[0]?.query,).not.toBe(creates[1]?.query,);
          },
        },);
        expect(await fixture.calls(),).toEqual([],);
      },
    },),
    it({
      name: 'starts no gcloud for a run-commit write sequence, where the stand-in path starts one per write',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn();
        await using server = await startGcloudHttpsServer(standIn.handler,);
        async function runSequence(): Promise<void> {
          await runGcloud({ args: diskCreateArgs('mvm-wt-a',), },);
          await runGcloud({ args: instanceCreateArgs('mvm-wt-b', 'mvm-wt-a',), },);
          await runGcloud({
            args: ['compute', 'disks', 'update', 'mvm-wt-a', `--zone=${ZONE}`, '--update-labels=mvm-run-commit=wt-a',],
          },);
          await runGcloud({
            args: ['compute', 'instances', 'delete', 'mvm-wt-b', `--zone=${ZONE}`, '--quiet', '--delete-disks=all',],
          },);
        }
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          extra: { MVM_GCLOUD_COMMAND: JSON.stringify([join(fixture.bin, 'gcloud'),],), MVM_TEST_GCLOUD_ANSWER: '[]', },
          fixture,
          work: runSequence,
        },);
        const before = (await fixture.calls()).length;
        expect(before,).toBe(4,);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => {
            await runSequence();
          },
        },);
        const after = (await fixture.calls()).length;
        expect(after,).toBe(before,);
        expect(standIn.state.requests.length,).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'an interrupt while a create is under way answers no whole answer and a delete leaves nothing behind',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn();
        /**
         Settles once the server has read the create's body and holds its answer back.
         */
        const createHeld = Promise.withResolvers<undefined>();
        await using server = await startGcloudHttpsServer(async function delayed(
          request,
          response,
          url,
        ) {
          if ((request.method === 'POST') && url.pathname.endsWith('/instances',)) {
            createHeld.resolve(undefined,);
            await delay(100,);
            standIn.handler(
              request,
              response,
              url,
            );
            return;
          }
          standIn.handler(
            request,
            response,
            url,
          );
        },);
        const args = instanceCreateArgs('mvm-wt-cut', 'mvm-wt-disk',);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => {
            const controller = new AbortController();
            await runGcloud({
              args: ['compute', 'disks', 'create', 'mvm-wt-disk', `--zone=${ZONE}`, '--size=50GB', '--type=pd-balanced', '--image-family=ubuntu-2404-lts-amd64', '--image-project=ubuntu-os-cloud', '--labels=mvm=true',],
            },);
            const cutRunning = runGcloud({
              args,
              signal: controller.signal,
            },);
            await createHeld.promise;
            controller.abort();
            const cut = await cutRunning;
            expect(cut.timedOut || (cut.apiUnanswered === true),).toBe(true,);
            await delay(200,);
            const deleted = await runGcloud({
              args: ['compute', 'instances', 'delete', 'mvm-wt-cut', `--zone=${ZONE}`, '--quiet', '--delete-disks=all',],
            },);
            expect(deleted.status,).toBe(0,);
            expect(standIn.state.instances.size,).toBe(0,);
            expect(standIn.state.disks.size,).toBe(0,);
          },
        },);
      },
    },),
    it({
      name: 'prints the HTTPS write line for the first try and stays quiet on a retry of a wait',
      fn: async (ctx,) => {
        await using fixture = await prepareGcloudHttpsFixture({ project: PROJECT, },);
        const standIn = createGcloudHttpsWriteStandIn({ waitPolls: 1, },);
        await using server = await startGcloudHttpsServer(standIn.handler,);
        /**
         Lines the logger printed.
         */
        const printed: string[] = [];
        ctx.sinon.stub(console, 'info',).callsFake(function capture(word: unknown,): void {
          printed.push(String(word,),);
        },);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => {
            const first = await runGcloud({ args: diskCreateArgs('mvm-wt-a',), },);
            expect(first.status,).toBe(0,);
            const retry = await runGcloud({
              args: diskCreateArgs('mvm-wt-b',),
              quiet: true,
            },);
            expect(retry.status,).toBe(0,);
          },
        },);
        /**
         Lines saying a write went over HTTPS.
         */
        const httpsLines = printed.filter(function isHttps(line,) {
          return line.includes('went over HTTPS',);
        },);
        expect(httpsLines,).toHaveLength(1,);
        expect(await fixture.calls(),).toEqual([],);
      },
    },),
  ],
},);
