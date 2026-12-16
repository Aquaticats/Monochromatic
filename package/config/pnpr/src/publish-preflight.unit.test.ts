/**
 Unit tests for the registry trust probe that runs before any package builds.

 pnpr checks a workload credential's exact package list before its publish handler runs
 (`pnpr/crates/pnpr/src/server/authentication.rs:188` and `pnpr/crates/pnpr/src/server/oidc.rs:147`
 at pnpm `f38f11e`), and rejects the probe's malformed publish body with HTTP 400 before taking the
 package lock or writing storage (`pnpr/crates/pnpr/src/server/publishing/attachments.rs:56` and
 `pnpr/crates/storage/src/publish.rs:54`, before `pnpr/crates/pnpr/src/server/publishing.rs:208`
 at that commit). Those statuses are pnpr's own: `RegistryError::BadRequest` maps to 400 and
 `RegistryError::Forbidden` maps to 403 in `pnpr/crates/error/src/lib.rs:472` and `:483` at that
 commit.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  FORBIDDEN_RETRY_DELAY_MS,
  preflightPnprPublishTrust,
  PnprPublishProbeError,
  PnprPublishRefusedError,
  probePnprPublishTrust,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 Registry origin the cases point at.
 */
const ORIGIN = 'https://pnpr.example.test';

/**
 Hosted registry name the cases publish through.
 */
const REGISTRY_NAME = 'monochromatic-dev';

/**
 Config target for the probe cases.
 */
const TARGET = {
  origin: ORIGIN,
  registryName: REGISTRY_NAME,
  packageNames: [],
} as const;

/**
 Package name whose registry refusal is the subject of these cases.
 */
const REFUSED_PACKAGE = '@monochromatic-dev/type-guard-core';

/**
 Package name the scripted registry admits.
 */
const ACCEPTED_PACKAGE = '@monochromatic-dev/or-throw-core';

/**
 Workload credential the cases pass to the probe.
 */
const TOKEN = 'pnpr_workload_test-token';

/**
 Fixed clock reading for deadline arithmetic.
 */
const NOW = 1_000_000;

/**
 Reads the URL of a fetch input without calling Object's default stringification.

 @param input - Fetch input the probe passed.

 @returns Request URL as a string.

 @example
 ```ts
 requestUrlOf(new URL('https://pnpr.example.test/npm/~mono/x'));
 ```
 */
function requestUrlOf(input: string | URL | Request,): string {
  if ((typeof input) === 'string')
    return input;
  if (input instanceof URL)
    return input.href;
  return input.url;
}

/**
 Captures the error an async call rejects with.

 @param call - Operation expected to reject.

 @returns The rejection value, or `undefined` when the call resolved.

 @example
 ```ts
 const caught = await caughtBy(async () => { throw new Error('x'); });
 ```
 */
async function caughtBy(call: () => Promise<unknown>,): Promise<unknown> {
  try {
    await call();
  }
  catch (error) {
    return error;
  }
  return undefined;
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: probePnprPublishTrust.name,
      children: [
        it({
          name: 'sends a malformed publish body to the npm publish path and accepts the 400 pnpr returns for a trusted name',
          fn: async ({ sinon, }) => {
            /**
             Request the probe made.
             */
            const captured: {
              readonly urlBox: { value: string };
              readonly initBox: { value: RequestInit };
            } = {
              urlBox: { value: '', },
              initBox: { value: {}, },
            };
            sinon.stub(globalThis, 'fetch',)
              .callsFake(async function answerProbe(input, init,) {
                captured.urlBox.value = requestUrlOf(input,);
                captured.initBox.value = init ?? {};
                return new Response('{"error":"bad_request"}', { status: 400, },);
              },);
            await probePnprPublishTrust({
              origin: ORIGIN,
              target: TARGET,
              name: REFUSED_PACKAGE,
              token: TOKEN,
            },);
            expect(captured.urlBox.value,).toBe(
              `${ORIGIN}/npm/~${REGISTRY_NAME}/@monochromatic-dev%2ftype-guard-core`,
            );
            expect(captured.initBox.value.method,).toBe('PUT',);
            expect(captured.initBox.value.body,).toBe(JSON.stringify({ _attachments: 7, },),);
            expect(new Headers(captured.initBox.value.headers).get('authorization',),).toBe(`Bearer ${TOKEN}`,);
          },
        },),
        it({
          name: 'throws PnprPublishRefusedError naming the package when pnpr answers 403',
          fn: async ({ sinon, }) => {
            sinon.stub(globalThis, 'fetch',)
              .resolves(new Response('Forbidden', { status: 403, },),);
            const caught = await caughtBy(async () => {
              await probePnprPublishTrust({
                origin: ORIGIN,
                target: TARGET,
                name: REFUSED_PACKAGE,
                token: TOKEN,
              },);
            },);
            expect(caught,).toBeInstanceOf(PnprPublishRefusedError,);
            expect((caught as PnprPublishRefusedError).packageName,).toBe(REFUSED_PACKAGE,);
            expect((caught as PnprPublishRefusedError).status,).toBe(403,);
            expect(String(caught,),).toContain('HTTP 403',);
            expect(String(caught,),).toContain(REFUSED_PACKAGE,);
          },
        },),
        it({
          name: 'throws PnprPublishProbeError for statuses other than 400 and 403',
          fn: async ({ sinon, }) => {
            sinon.stub(globalThis, 'fetch',)
              .resolves(new Response('Authentication required', { status: 401, },),);
            const caught = await caughtBy(async () => {
              await probePnprPublishTrust({
                origin: ORIGIN,
                target: TARGET,
                name: REFUSED_PACKAGE,
                token: TOKEN,
              },);
            },);
            expect(caught,).toBeInstanceOf(PnprPublishProbeError,);
            expect((caught as PnprPublishProbeError).status,).toBe(401,);
            expect(String(caught,),).toContain('HTTP 401',);
          },
        },),
      ],
    },),
    describe({
      name: preflightPnprPublishTrust.name,
      children: [
        it({
          name: 'returns no failures and requests no token when no package is planned',
          fn: async ({ sinon, }) => {
            sinon.stub(globalThis, 'fetch',);
            /**
             Token requests made by the preflight.
             */
            let tokenRequests = 0;
            const result = await preflightPnprPublishTrust({
              origin: ORIGIN,
              target: TARGET,
              packageNames: [],
              requestToken: async function requestToken() {
                tokenRequests += 1;
                return TOKEN;
              },
              deadline: NOW,
              now: function fixedNow() {
                return NOW;
              },
              sleep: async function sleep() {},
              onRetry: function onRetry() {},
            },);
            expect(result.failures.size,).toBe(0,);
            expect(tokenRequests,).toBe(0,);
          },
        },),
        it({
          name: 'retries a refused name with a fresh token and reports no failure once the registry admits it',
          fn: async ({ sinon, }) => {
            /**
             Attempt count per package name.
             */
            const attempts = new Map<string, number>();
            sinon.stub(globalThis, 'fetch',)
              .callsFake(async function answerProbe(input,) {
                /**
                 Package name the requested URL names.
                 */
                const name = requestUrlOf(input,)
                  .includes('type-guard-core',)
                  ? REFUSED_PACKAGE
                  : ACCEPTED_PACKAGE;
                /**
                 Attempt number for this package.
                 */
                const attempt = (attempts.get(name,) ?? 0) + 1;
                attempts.set(name, attempt,);
                return new Response(
                  '',
                  { status: (name === REFUSED_PACKAGE) && (attempt === 1) ? 403 : 400, },
                );
              },);
            /**
             Token values returned per probe round.
             */
            const tokens = [
              `${TOKEN}-1`,
              `${TOKEN}-2`,
            ];
            /**
             Pause durations requested.
             */
            const sleeps: number[] = [];
            /**
             Retry reports made.
             */
            const retries: { readonly packageNames: readonly string[]; readonly retryNumber: number; }[] = [];
            const result = await preflightPnprPublishTrust({
              origin: ORIGIN,
              target: TARGET,
              packageNames: [
                REFUSED_PACKAGE,
                ACCEPTED_PACKAGE,
              ],
              requestToken: async function requestToken() {
                /**
                 Fresh credential for this round.
                 */
                const next = tokens.shift();
                if (next === undefined)
                  throw new Error('token requests exhausted',);
                return next;
              },
              deadline: NOW + (2 * FORBIDDEN_RETRY_DELAY_MS) + 1,
              now: function fixedNow() {
                return NOW;
              },
              sleep: async function recordSleep(milliseconds,) {
                sleeps.push(milliseconds,);
              },
              onRetry: function recordRetry({
                packageNames,
                retryNumber,
              },) {
                retries.push({
                  packageNames,
                  retryNumber,
                },);
              },
            },);
            expect(result.failures.size,).toBe(0,);
            expect(sleeps,).toEqual([FORBIDDEN_RETRY_DELAY_MS,],);
            expect(retries,).toEqual([{
              packageNames: [REFUSED_PACKAGE,],
              retryNumber: 1,
            },],);
            expect(attempts.get(REFUSED_PACKAGE,),).toBe(2,);
            expect(attempts.get(ACCEPTED_PACKAGE,),).toBe(1,);
            expect(tokens,).toEqual([],);
          },
        },),
        it({
          name: 'reports a name still refused after the retry window and keeps admitted names out of failures',
          fn: async ({ sinon, }) => {
            sinon.stub(globalThis, 'fetch',)
              .callsFake(async function answerProbe(input,) {
                return new Response(
                  '',
                  {
                    status: requestUrlOf(input,)
                      .includes('type-guard-core',)
                      ? 403
                      : 400,
                  },
                );
              },);
            /**
             Retry reports made.
             */
            const retries: number[] = [];
            const result = await preflightPnprPublishTrust({
              origin: ORIGIN,
              target: TARGET,
              packageNames: [
                REFUSED_PACKAGE,
                ACCEPTED_PACKAGE,
              ],
              requestToken: async function requestToken() {
                return TOKEN;
              },
              deadline: NOW + FORBIDDEN_RETRY_DELAY_MS,
              now: function fixedNow() {
                return NOW;
              },
              sleep: async function sleep() {},
              onRetry: function recordRetry({
                retryNumber,
              },) {
                retries.push(retryNumber,);
              },
            },);
            expect(result.failures.has(REFUSED_PACKAGE,),).toBe(true,);
            expect(result.failures.has(ACCEPTED_PACKAGE,),).toBe(false,);
            expect(result.failures.get(REFUSED_PACKAGE,),).toContain('HTTP 403',);
            expect(retries,).toEqual([1,],);
          },
        },),
        it({
          name: 'does not retry an unexpected probe status and reports it as a failure',
          fn: async ({ sinon, }) => {
            sinon.stub(globalThis, 'fetch',)
              .resolves(new Response('Server Error', { status: 500, },),);
            /**
             Pause durations requested.
             */
            const sleeps: number[] = [];
            const result = await preflightPnprPublishTrust({
              origin: ORIGIN,
              target: TARGET,
              packageNames: [REFUSED_PACKAGE,],
              requestToken: async function requestToken() {
                return TOKEN;
              },
              deadline: NOW + (2 * FORBIDDEN_RETRY_DELAY_MS),
              now: function fixedNow() {
                return NOW;
              },
              sleep: async function recordSleep(milliseconds,) {
                sleeps.push(milliseconds,);
              },
              onRetry: function ignoreRetry() {},
            },);
            expect(result.failures.has(REFUSED_PACKAGE,),).toBe(true,);
            expect(result.failures.get(REFUSED_PACKAGE,),).toContain('HTTP 500',);
            expect(sleeps,).toEqual([],);
          },
        },),
      ],
    },),
  ],
},);
