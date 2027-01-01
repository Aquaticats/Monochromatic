/**
 The Compute Engine reads mvm sends over HTTPS, against a small HTTP server on
 127.0.0.1 and a disposable gcloud configuration folder.

 No real project, account or token is used, and no provider is contacted.

 @module
 */

import { writeFile, } from 'node:fs/promises';
import type {
  IncomingMessage,
  ServerResponse,
} from 'node:http';
import { join, } from 'node:path';
import { DatabaseSync, } from 'node:sqlite';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  GcloudAnswerNotWholeError,
  GCLOUD_LOCAL_TEST_TOKEN,
  listGcloudDisks,
  listGcloudMachines,
  listGcloudRouters,
  listGcloudZones,
  parseGcloudJson,
  readGcloudCoreConfiguration,
  resolveGcloudProject,
  runGcloud,
} from '../../../dist/final/node/index.mjs';
import { it, } from '../../fixture.test-limits.ts';
import {
  prepareGcloudHttpsFixture,
  startGcloudHttpsServer,
  withGcloudHttpsEnvironment,
  type GcloudHttpsFixture,
} from './fixture.gcloud-https-server.ts';

//region Helpers

/**
 Zone every case uses.
 */
const ZONE = 'us-central1-a';

/**
 Deadline given to a request that never answers, in milliseconds.
 */
const HANGING_DEADLINE_MS = 50;

/**
 Answers one request with JSON.
 
 @param response - HTTP response

 @param status - HTTP status

 @param body - JSON body

 @returns nothing once sent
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
 A project record for direct helpers.
 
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

//endregion Helpers

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'reads the project and account from gcloud\'s active configuration without starting gcloud',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        await withGcloudHttpsEnvironment({
          apiUrl: 'http://127.0.0.1:1/compute/v1',
          fixture,
          work: async () => {
            const configured = await readGcloudCoreConfiguration();
            expect(configured.project,).toBe(fixture.project,);
            expect(configured.account,).toBe(fixture.account,);
            const project = await resolveGcloudProject();
            expect(project.id,).toBe(fixture.project,);
            expect(project.shortForm,).toBe(`${fixture.project.slice(
              0,
              2,
            )}...`,);
          },
        },);
        expect(await fixture.calls(),).toEqual([],);
      },
    },),
    it({
      name: 'reads every page of zones, instances, disks, machine types, images, regions and one instance over HTTPS, starting no gcloud',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        await using server = await startGcloudHttpsServer(function handle(_request, response, url,) {
          if (url.pathname.endsWith('/zones',)) {
            if (url.searchParams.get('pageToken',) === 'zones-2') {
              answerJson(
                response,
                200,
                { items: [{ name: 'us-central1-b', region: 'https://example/regions/us-central1', status: 'UP', },], },
              );
              return;
            }
            answerJson(
              response,
              200,
              {
                items: [{ name: ZONE, region: 'https://example/regions/us-central1', status: 'UP', },],
                nextPageToken: 'zones-2',
              },
            );
            return;
          }
          if (url.pathname.endsWith('/instances',)) {
            if (url.searchParams.get('pageToken',) === 'instances-2') {
              answerJson(
                response,
                200,
                { items: [{ name: 'mvm-other', zone: `https://example/zones/${ZONE}`, status: 'RUNNING', },], },
              );
              return;
            }
            answerJson(
              response,
              200,
              {
                items: [{ name: 'mvm-dev', zone: `https://example/zones/${ZONE}`, status: 'RUNNING', },],
                nextPageToken: 'instances-2',
              },
            );
            return;
          }
          if (url.pathname.endsWith('/disks',)) {
            answerJson(
              response,
              200,
              {
                items: [{ name: 'mvm-dev', zone: `https://example/zones/${ZONE}`, status: 'READY', type: 'hyperdisk-balanced', },],
              },
            );
            return;
          }
          if (url.pathname.endsWith('/machineTypes',)) {
            answerJson(
              response,
              200,
              {
                items: [
                  { name: 'n4-highcpu-4', zone: ZONE, guestCpus: 4, memoryMb: 8_192, architecture: 'X86_64', description: 'not asked for', },
                  { name: 'e2-medium', zone: ZONE, guestCpus: 2, memoryMb: 4_096, },
                ],
              },
            );
            return;
          }
          if (url.pathname.endsWith('/global/images',)) {
            answerJson(
              response,
              200,
              {
                items: [
                  { name: 'mvm-image', labels: { mvm: 'true', }, status: 'READY', diskSizeGb: '20', },
                  { name: 'other-image', labels: { mvm: 'false', }, status: 'READY', diskSizeGb: '20', },
                ],
              },
            );
            return;
          }
          if (url.pathname.includes('/global/images/family/',)) {
            answerJson(
              response,
              200,
              { name: 'ubuntu-test-image', status: 'READY', },
            );
            return;
          }
          if (url.pathname.includes('/regions/',)) {
            answerJson(
              response,
              200,
              { name: 'us-central1', quotas: [], },
            );
            return;
          }
          if (url.pathname.includes('/instances/mvm-dev',)) {
            answerJson(
              response,
              200,
              { name: 'mvm-dev', status: 'RUNNING', zone: ZONE, },
            );
            return;
          }
          answerJson(
            response,
            404,
            { error: { code: 404, message: 'not found', status: 'NOT_FOUND', }, },
          );
        },);
        // Each read is asked here in one block so every path is covered.
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => {
            /**
             Zones from both pages.
             */
            const zones = parseGcloudJson({
              answer: await runGcloud({ args: ['compute', 'zones', 'list',], },),
              what: 'zones list',
            },);
            expect(zones,).toHaveLength(2,);
            /**
             Instances from the zone listing.
             */
            const instances = parseGcloudJson({
              answer: await runGcloud({ args: ['compute', 'instances', 'list', `--zones=${ZONE}`,], },),
              what: 'instances list',
            },);
            expect(instances,).toHaveLength(2,);
            /**
             Disks from the zone listing.
             */
            const disks = parseGcloudJson({
              answer: await runGcloud({ args: ['compute', 'disks', 'list', `--zones=${ZONE}`,], },),
              what: 'disks list',
            },);
            expect(disks,).toHaveLength(1,);
            /**
             Machine types narrowed by name and fields.
             */
            const types = parseGcloudJson({
              answer: await runGcloud({
                args: [
                  'compute',
                  'machine-types',
                  'list',
                  `--zones=${ZONE}`,
                  '--filter=name=(n4-highcpu-4)',
                  '--format=json(name,zone,guestCpus,memoryMb,architecture)',
                ],
              },),
              what: 'machine-types list',
            },);
            expect(types,).toEqual([{ name: 'n4-highcpu-4', zone: ZONE, guestCpus: 4, memoryMb: 8_192, architecture: 'X86_64', },],);
            /**
             Images matching mvm's label filter.
             */
            const images = parseGcloudJson({
              answer: await runGcloud({
                args: [
                  'compute',
                  'images',
                  'list',
                  '--no-standard-images',
                  '--filter=labels.mvm=true OR labels.mvm=cachyos-plain',
                ],
              },),
              what: 'images list',
            },);
            expect(images,).toEqual([{ name: 'mvm-image', labels: { mvm: 'true', }, status: 'READY', diskSizeGb: '20', },],);
            /**
             Image from a family.
             */
            const image = parseGcloudJson({
              answer: await runGcloud({
                args: [
                  'compute',
                  'images',
                  'describe-from-family',
                  'ubuntu-2404-lts-amd64',
                  '--project=ubuntu-os-cloud',
                ],
              },),
              what: 'images describe-from-family',
            },);
            expect(image,).toEqual({ name: 'ubuntu-test-image', status: 'READY', },);
            /**
             Region record.
             */
            const region = parseGcloudJson({
              answer: await runGcloud({ args: ['compute', 'regions', 'describe', 'us-central1',], },),
              what: 'regions describe',
            },);
            expect(region,).toEqual({ name: 'us-central1', quotas: [], },);
            /**
             One instance by name.
             */
            const instance = parseGcloudJson({
              answer: await runGcloud({ args: ['compute', 'instances', 'describe', 'mvm-dev', `--zone=${ZONE}`,], },),
              what: 'instances describe',
            },);
            expect(instance,).toEqual({ name: 'mvm-dev', status: 'RUNNING', zone: ZONE, },);
          },
        },);
        expect(await fixture.calls(),).toEqual([],);
        expect(server.requests.length,).toBeGreaterThan(0,);
        expect(server.requests.every(function localToken(request,) {
          return request.authorization === `Bearer ${GCLOUD_LOCAL_TEST_TOKEN}`;
        },),).toBe(true,);
      },
    },),
    it({
      name: 'ordinary reads start no gcloud program',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        await using server = await startGcloudHttpsServer(function handle(_request, response, url,) {
          if (url.pathname.endsWith('/disks',))
            answerJson(response, 200, { items: [], },);
          else if (url.pathname.endsWith('/instances',))
            answerJson(response, 200, { items: [], },);
          else
            answerJson(
              response,
              200,
              { items: [{ name: ZONE, region: 'https://example/regions/us-central1', status: 'UP', },], },
            );
        },);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => {
            expect(await listGcloudDisks({
              project: projectOf(fixture,),
              zones: [ZONE,],
            },),).toEqual([],);
            expect(await listGcloudMachines({
              project: projectOf(fixture,),
              zones: [ZONE,],
            },),).toEqual([],);
            expect(await listGcloudZones({ project: projectOf(fixture,), },),).toHaveLength(1,);
          },
        },);
        expect(await fixture.calls(),).toEqual([],);
      },
    },),
    it({
      name: 'asks a list again when the first answer is 503 and answers from the second',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        /**
         Number of requests the server got.
         */
        let seen = 0;
        await using server = await startGcloudHttpsServer(function handle(_request, response, url,) {
          seen += 1;
          if (seen === 1) {
            answerJson(response, 503, { error: { message: 'unavailable', }, },);
            return;
          }
          if (url.pathname.endsWith('/disks',)) {
            answerJson(response, 200, { items: [{ name: 'mvm-dev', zone: ZONE, status: 'READY', },], },);
            return;
          }
          answerJson(response, 200, { items: [], },);
        },);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => {
            /**
             Disks read after the server recovered.
             */
            const disks = await listGcloudDisks({
              project: projectOf(fixture,),
              zones: [ZONE,],
            },);
            expect(disks,).toHaveLength(1,);
          },
        },);
        expect(seen,).toBeGreaterThanOrEqual(2,);
        expect(await fixture.calls(),).toEqual([],);
      },
    },),
    it({
      name: 'gets a new token once on 401 and answers from the retry',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        await using server = await startGcloudHttpsServer(function handle(request, response, url,) {
          if (request.headers.authorization !== `Bearer ${fixture.freshToken}`) {
            answerJson(response, 401, { error: { message: 'token expired', status: 'UNAUTHENTICATED', }, },);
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
          answerJson(response, 200, { items: [], },);
        },);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          redirectFetch: true,
          work: async () => {
            /**
             Zones read with the renewed token.
             */
            const zones = await listGcloudZones({ project: projectOf(fixture,), },);
            expect(zones,).toHaveLength(1,);
          },
        },);
        expect(await fixture.calls(),).toEqual(['auth print-access-token',],);
      },
    },),
    it({
      name: 'refuses a 401 after one renewal, saying to sign in and never printing a token',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        await using server = await startGcloudHttpsServer(function handle(_request, response,) {
          answerJson(
            response,
            401,
            { error: { message: `bad token ${fixture.cachedToken} ${fixture.freshToken}`, status: 'UNAUTHENTICATED', }, },
          );
        },);
        /**
         Failure thrown for the unrecoverable 401.
         */
        let caught: unknown;
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          redirectFetch: true,
          work: async () => {
            try {
              await listGcloudZones({ project: projectOf(fixture,), },);
            }
            catch (error: unknown) {
              caught = error;
            }
          },
        },);
        expect(String(caught,),).toContain('gcloud auth login',);
        expect(String(caught,),).not.toContain(fixture.cachedToken,);
        expect(String(caught,),).not.toContain(fixture.freshToken,);
        expect(await fixture.calls(),).toEqual(['auth print-access-token',],);
      },
    },),
    it({
      name: 'reports a 404 with the provider words and the project id masked',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        await using server = await startGcloudHttpsServer(function handle(_request, response,) {
          answerJson(
            response,
            404,
            { error: { message: `The resource 'projects/${fixture.project}/zones/${ZONE}' was not found`, status: 'NOT_FOUND', }, },
          );
        },);
        /**
         Failure thrown for the missing zone.
         */
        let caught: unknown;
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => {
            try {
              await listGcloudZones({ project: projectOf(fixture,), },);
            }
            catch (error: unknown) {
              caught = error;
            }
          },
        },);
        expect(String(caught,),).toContain('was not found',);
        expect(String(caught,),).not.toContain(fixture.project,);
      },
    },),
    it({
      name: 'ends a hanging answer at its deadline as an answer that did not arrive whole',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        await using server = await startGcloudHttpsServer(function handle(_request, response,) {
          response.writeHead(200, { 'content-type': 'application/json', },);
          response.write('{"items":[');
        },);
        /**
         Answer of the request that outlived its deadline.
         */
        const answer = await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => await runGcloud({
            args: ['compute', 'zones', 'list',],
            deadlineMs: 150,
          },),
        },);
        expect(answer.timedOut,).toBe(true,);
        expect(answer.deadlineMs,).toBe(150,);
        expect(() => parseGcloudJson({
          answer,
          what: 'zones list',
        },),).toThrow(GcloudAnswerNotWholeError,);
      },
    },),
    it({
      name: 'says a request its deadline ended as timed out when the wall clock stands still',
      fn: async ctx => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        await using server = await startGcloudHttpsServer(function neverAnswers() {},);
        /**
         Moment the wall clock stays at while the request waits.
         */
        const frozenNow = Date.now();
        ctx.sinon.stub(Date, 'now',).returns(frozenNow,);
        /**
         Answer of the request that outlived its deadline.
         */
        const answer = await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => await runGcloud({
            args: ['compute', 'zones', 'list',],
            deadlineMs: HANGING_DEADLINE_MS,
          },),
        },);
        expect(answer.timedOut,).toBe(true,);
        expect(answer.deadlineMs,).toBe(HANGING_DEADLINE_MS,);
        expect(answer.apiUnanswered,).not.toBe(true,);
      },
    },),
    it({
      name: 'reports a cut-off JSON body as a list that did not arrive whole',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        await using server = await startGcloudHttpsServer(function handle(_request, response,) {
          response.writeHead(200, { 'content-type': 'application/json', },);
          response.end('[{"name":"cut',);
        },);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => {
            /**
             Answer carrying the cut JSON text.
             */
            const answer = await runGcloud({ args: ['compute', 'zones', 'list',], },);
            expect(answer.status,).toBe(0,);
            let caught: unknown;
            try {
              parseGcloudJson({
                answer,
                what: 'zones list',
              },);
            }
            catch (error: unknown) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(GcloudAnswerNotWholeError,);
            expect(String(caught,),).toContain('cut off or damaged',);
          },
        },);
      },
    },),
    it({
      name: 'treats a connection ended mid-body as a call that got no answer',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        await using server = await startGcloudHttpsServer(function handle(_request, response,) {
          response.writeHead(200, { 'content-type': 'application/json', },);
          response.write('{"items":[');
          response.destroy();
        },);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => {
            /**
             Answer of the broken connection.
             */
            const answer = await runGcloud({ args: ['compute', 'zones', 'list',], },);
            expect(answer.apiUnanswered,).toBe(true,);
            expect(() => parseGcloudJson({
              answer,
              what: 'zones list',
            },),).toThrow(GcloudAnswerNotWholeError,);
          },
        },);
      },
    },),
    it({
      name: 'renews through gcloud auth print-access-token once when the token database is missing',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        await fixture.setCachedToken('missing',);
        await expectRenewedRead({ fixture, });
      },
    },),
    it({
      name: 'renews through gcloud auth print-access-token once when the token database token is stale',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({ tokenExpiryMs: Date.now() - 1_000, },);
        await expectRenewedRead({ fixture, });
      },
    },),
    it({
      name: 'renews through gcloud auth print-access-token once when the token database is locked',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        /**
         Connection holding the token database locked.
         */
        using lock = new DatabaseSync(join(
          fixture.configDir,
          'access_tokens.db',
        ),);
        lock.exec('PRAGMA locking_mode = EXCLUSIVE; BEGIN EXCLUSIVE;',);
        await expectRenewedRead({ fixture, });
      },
    },),
    it({
      name: 'reads every page of the aggregated routers list over HTTPS, starting no gcloud',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        await using server = await startGcloudHttpsServer(function handle(_request, response, url,) {
          if (url.pathname.endsWith('/aggregated/routers',)) {
            if (url.searchParams.get('pageToken',) === 'routers-2') {
              answerJson(response, 200, {
                items: {
                  'regions/us-east1': {
                    routers: [{
                      name: 'router-b',
                      nats: [],
                      network: 'https://example/global/networks/default',
                      region: 'https://example/regions/us-east1',
                    },],
                  },
                },
              },);
              return;
            }
            answerJson(response, 200, {
              items: {
                'regions/us-central1': {
                  routers: [{
                    name: 'router-a',
                    nats: [{
                      autoNetworkTier: 'PREMIUM',
                      enableEndpointIndependentMapping: false,
                      endpointTypes: ['ENDPOINT_TYPE_VM',],
                      name: 'nat-a',
                      natIpAllocateOption: 'AUTO_ONLY',
                      sourceSubnetworkIpRangesToNat: 'ALL_SUBNETWORKS_ALL_IP_RANGES',
                      type: 'PUBLIC',
                    },],
                    network: 'https://example/global/networks/default',
                    region: 'https://example/regions/us-central1',
                  },],
                },
              },
              nextPageToken: 'routers-2',
            },);
            return;
          }
          answerJson(response, 200, { items: [], },);
        },);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => {
            /**
             Every router the listing answered, across both pages.
             */
            const routers = await listGcloudRouters({ project: projectOf(fixture,), },);
            expect(routers.map(function nameOf(router,) {
              return router.name;
            },),).toEqual(['router-a', 'router-b',],);
          },
        },);
        expect(await fixture.calls(),).toEqual([],);
      },
    },),
    it({
      name: 'reports a refused routers list answer with the provider words and no gcloud start',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        await using server = await startGcloudHttpsServer(function handle(_request, response,) {
          answerJson(
            response,
            403,
            { error: { message: 'routers listing forbidden', status: 'PERMISSION_DENIED', }, },
          );
        },);
        /**
         Failure thrown for the refused routers listing.
         */
        let caught: unknown;
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => {
            try {
              await listGcloudRouters({ project: projectOf(fixture,), },);
            }
            catch (error: unknown) {
              caught = error;
            }
          },
        },);
        expect(String(caught,),).toContain('routers listing forbidden',);
        expect(await fixture.calls(),).toEqual([],);
      },
    },),
    it({
      name: 'falls back to gcloud for a read it does not handle and runs gcloud as a stand-in when named there',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        await withGcloudHttpsEnvironment({
          apiUrl: 'http://127.0.0.1:1/compute/v1',
          extra: {
            MVM_TEST_GCLOUD_ANSWER: '[{"name":"router-a"}]',
            MVM_GCLOUD_COMMAND: JSON.stringify([join(
              fixture.bin,
              'gcloud',
            ),],),
          },
          fixture,
          work: async () => {
            /**
             Answer of the fallback command.
             */
            const answer = await runGcloud({ args: ['compute', 'routers', 'list',], },);
            expect(answer.status,).toBe(0,);
            expect(answer.stdout,).toContain('router-a',);
          },
        },);
        expect(await fixture.calls(),).toEqual(['compute routers list --format=json',],);
      },
    },),
    it({
      name: 'falls back to gcloud with one line when no token can be obtained',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        await fixture.setCachedToken('missing',);
        await using server = await startGcloudHttpsServer(function handle(_request, response,) {
          answerJson(response, 200, { items: [], },);
        },);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          extra: {
            MVM_TEST_GCLOUD_ANSWER: '[{"name":"zone-a","region":"https://example/regions/reg-a","status":"UP"}]',
            MVM_TEST_GCLOUD_TOKEN_FAIL: '1',
          },
          fixture,
          redirectFetch: true,
          work: async () => {
            /**
             Answer the gcloud fallback printed.
             */
            const answer = await runGcloud({ args: ['compute', 'zones', 'list',], },);
            expect(answer.status,).toBe(0,);
            expect(answer.stdout,).toContain('zone-a',);
          },
        },);
        expect(await fixture.calls(),).toEqual([
          'auth print-access-token',
          'compute zones list --format=json',
        ],);
        expect(server.requests,).toHaveLength(0,);
      },
    },),
    it({
      name: 'refuses a read with no configured project without starting gcloud',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        await fixture.setCachedToken('missing',);
        await withGcloudHttpsEnvironment({
          apiUrl: 'http://127.0.0.1:1/compute/v1',
          fixture,
          work: async () => {
            // Write a configuration with no project into this fixture's folder.
            await writeFile(
              join(
                fixture.configDir,
                'configurations',
                'config_work',
              ),
              '[core]\n',
            );
            let caught: unknown;
            try {
              await resolveGcloudProject();
            }
            catch (error: unknown) {
              caught = error;
            }
            expect(String(caught,),).toContain('no Google Cloud project is configured',);
          },
        },);
        expect(await fixture.calls(),).toEqual([],);
      },
    },),
    it({
      name: 'falls back to gcloud for an unknown filter or unknown narrowing flag',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        await withGcloudHttpsEnvironment({
          apiUrl: 'http://127.0.0.1:1/compute/v1',
          extra: {
            MVM_TEST_GCLOUD_ANSWER: '[]',
          },
          fixture,
          work: async () => {
            /**
             Image read with a filter form mvm does not write.
             */
            const imageAnswer = await runGcloud({
              args: ['compute', 'images', 'list', '--no-standard-images', '--filter=name=other',],
            },);
            expect(imageAnswer.status,).toBe(0,);
            /**
             Instance read carrying a narrowing flag the HTTPS path does not know.
             */
            const instanceAnswer = await runGcloud({
              args: ['compute', 'instances', 'list', `--zones=${ZONE}`, '--limit=1',],
            },);
            expect(instanceAnswer.status,).toBe(0,);
            /**
             Machine type read with a malformed name filter.
             */
            const typeAnswer = await runGcloud({
              args: ['compute', 'machine-types', 'list', `--zones=${ZONE}`, '--filter=name=bad',],
            },);
            expect(typeAnswer.status,).toBe(0,);
          },
        },);
        expect(await fixture.calls(),).toEqual([
          'compute images list --no-standard-images --filter=name=other --format=json',
          'compute instances list --zones=us-central1-a --limit=1 --format=json',
          'compute machine-types list --zones=us-central1-a --filter=name=bad --format=json',
        ],);
      },
    },),
    it({
      name: 'refuses a non-local compute API address, naming the variable, and sends no token to it',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        await using server = await startGcloudHttpsServer(function handle(_request, response,) {
          answerJson(response, 200, { items: [], },);
        },);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          extra: {
            MVM_GCLOUD_COMPUTE_API_URL: 'https://example.invalid/compute/v1',
            MVM_TEST_GCLOUD_ANSWER: '[{"name":"zone-a","region":"https://example/regions/reg-a","status":"UP"}]',
          },
          fixture,
          work: async () => {
            /**
             Answer the gcloud fallback printed.
             */
            const answer = await runGcloud({ args: ['compute', 'zones', 'list',], },);
            expect(answer.status,).toBe(0,);
            expect(answer.stdout,).toContain('zone-a',);
          },
        },);
        expect(server.requests,).toHaveLength(0,);
        expect(await fixture.calls(),).toEqual(['compute zones list --format=json',],);
      },
    },),
    it({
      name: 'honors gcloud environment overrides for active config, project and account',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        await writeFile(
          join(
            fixture.configDir,
            'configurations',
            'config_other',
          ),
          '[core]\nproject = other-example-project\naccount = other-account@example.invalid\n',
        );
        await writeFile(
          join(
            fixture.configDir,
            'configurations',
            'config_work',
          ),
          '[core]\n',
        );
        await withGcloudHttpsEnvironment({
          apiUrl: 'http://127.0.0.1:1/compute/v1',
          extra: {
            CLOUDSDK_ACTIVE_CONFIG_NAME: 'other',
          },
          fixture,
          work: async () => {
            /**
             Values from the environment-selected configuration.
             */
            const configured = await readGcloudCoreConfiguration();
            expect(configured.project,).toBe('other-example-project',);
            expect(configured.account,).toBe('other-account@example.invalid',);
          },
        },);
        await withGcloudHttpsEnvironment({
          apiUrl: 'http://127.0.0.1:1/compute/v1',
          extra: {
            CLOUDSDK_CORE_ACCOUNT: 'env-account@example.invalid',
            CLOUDSDK_CORE_PROJECT: 'env-example-project',
          },
          fixture,
          work: async () => {
            /**
             Values the core environment variables override.
             */
            const configured = await readGcloudCoreConfiguration();
            expect(configured.project,).toBe('env-example-project',);
            expect(configured.account,).toBe('env-account@example.invalid',);
            /**
             Project resolved from the environment while the file has none.
             */
            const project = await resolveGcloudProject();
            expect(project.id,).toBe('env-example-project',);
          },
        },);
        expect(await fixture.calls(),).toEqual([],);
      },
    },),
    it({
      name: 'falls back to gcloud when an auth setting changes who asks',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        await writeFile(
          join(
            fixture.configDir,
            'configurations',
            'config_work',
          ),
          `[core]\nproject = ${fixture.project}\naccount = ${fixture.account}\n[auth]\nimpersonate_service_account = fake-service@example.invalid\n`,
        );
        await using server = await startGcloudHttpsServer(function handle(_request, response,) {
          answerJson(response, 200, { items: [], },);
        },);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          extra: {
            MVM_TEST_GCLOUD_ANSWER: '[{"name":"zone-a","region":"https://example/regions/reg-a","status":"UP"}]',
          },
          fixture,
          work: async () => {
            /**
             Answer the gcloud fallback printed.
             */
            const answer = await runGcloud({ args: ['compute', 'zones', 'list',], },);
            expect(answer.status,).toBe(0,);
            expect(answer.stdout,).toContain('zone-a',);
          },
        },);
        expect(server.requests,).toHaveLength(0,);
        expect(await fixture.calls(),).toEqual(['compute zones list --format=json',],);
      },
    },),
    it({
      name: 'asks again on 429 and on a 403 rateLimitExceeded refusal',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        /**
         Requests the server received.
         */
        const statuses: number[] = [];
        await using server = await startGcloudHttpsServer(function handle(_request, response, url,) {
          statuses.push(1,);
          if (statuses.length === 1) {
            answerJson(response, 429, { error: { message: 'too many requests', }, },);
            return;
          }
          if (statuses.length === 2) {
            answerJson(
              response,
              403,
              { error: { errors: [{ reason: 'rateLimitExceeded', },], message: 'rate limit', }, },
            );
            return;
          }
          if (url.pathname.endsWith('/disks',)) {
            answerJson(response, 200, { items: [{ name: 'mvm-dev', zone: ZONE, status: 'READY', },], },);
            return;
          }
          answerJson(response, 200, { items: [], },);
        },);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          fixture,
          work: async () => {
            /**
             Disks read after both rate-limit answers.
             */
            const disks = await listGcloudDisks({
              project: projectOf(fixture,),
              zones: [ZONE,],
            },);
            expect(disks,).toHaveLength(1,);
          },
        },);
        expect(statuses.length,).toBeGreaterThanOrEqual(3,);
        expect(await fixture.calls(),).toEqual([],);
      },
    },),
    it({
      name: 'falls back to gcloud when a CLOUDSDK_AUTH_ variable changes who asks',
      fn: async () => {
        await using fixture = await prepareGcloudHttpsFixture({},);
        await using server = await startGcloudHttpsServer(function handle(_request, response,) {
          answerJson(response, 200, { items: [], },);
        },);
        await withGcloudHttpsEnvironment({
          apiUrl: server.apiUrl,
          extra: {
            CLOUDSDK_AUTH_ACCESS_TOKEN_FILE: '/nonexistent/made-up-token-file',
            MVM_TEST_GCLOUD_ANSWER: '[{name:zone-a,region:https://example/regions/reg-a,status:UP}]',
          },
          fixture,
          work: async () => {
            /**
             Answer the gcloud fallback printed.
             */
            const answer = await runGcloud({ args: ['compute', 'zones', 'list',], },);
            expect(answer.status,).toBe(0,);
            expect(answer.stdout,).toContain('zone-a',);
          },
        },);
        expect(server.requests,).toHaveLength(0,);
        expect(await fixture.calls(),).toEqual(['compute zones list --format=json',],);
      },
    },),
  ],
},);

//region Shared cases

/**
 Reads disks with the server answering one record and checks the stand-in
 gcloud was started once to renew the token.

 @param params - fixture to use and the server's answer

 @returns nothing once checked
 */
async function expectRenewedRead({
  fixture,
}: {
  readonly fixture: GcloudHttpsFixture;
},): Promise<void> {
  await using server = await startGcloudHttpsServer(function handle(request, response, url,) {
    if (request.headers.authorization !== `Bearer ${fixture.freshToken}`) {
      answerJson(response, 401, { error: { message: 'bad token', }, },);
      return;
    }
    if (url.pathname.endsWith('/disks',)) {
      answerJson(
        response,
        200,
        { items: [{ name: 'mvm-dev', zone: ZONE, status: 'READY', },], },
      );
      return;
    }
    answerJson(response, 200, { items: [], },);
  },);
  await withGcloudHttpsEnvironment({
    apiUrl: server.apiUrl,
    fixture,
    redirectFetch: true,
    work: async () => {
      /**
       Disks read with the renewed token.
       */
      const disks = await listGcloudDisks({
        project: projectOf(fixture,),
        zones: [ZONE,],
      },);
      expect(disks,).toHaveLength(1,);
    },
  },);
  expect(await fixture.calls(),).toHaveLength(1,);
  expect((await fixture.calls())[0],).toContain('auth print-access-token',);
}

//endregion Shared cases
