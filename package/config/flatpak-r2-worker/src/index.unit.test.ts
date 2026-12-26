/**
 Tests for the Flatpak repository routes through the library entry: GET and HEAD
 of stored files, cache headers by file kind, 404 for absent and unsafe paths,
 and PUT with and without the write secret.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  BAD_REQUEST,
  handleRequest,
  IMMUTABLE_CACHE_CONTROL,
  METHOD_NOT_ALLOWED,
  NO_CACHE_CONTROL,
  NO_STORE_CACHE_CONTROL,
  NOT_FOUND,
  UNAUTHORIZED,
  type WorkerEnv,
} from '@monochromatic-dev/config-flatpak-r2-worker';
import { createMemoryObjectStore, } from '@monochromatic-dev/config-r2-bucket-worker-support/ts';

/**
 Logger shared by every case.
 */
const l = tagged({ tag: 'index.unit.test', },);

/**
 Upload secret configured on the env under test.
 */
const TOKEN = 'secret';

/**
 Basic credential carrying the token with a user name.
 */
const AUTHORIZATION = `Basic ${btoa(`release:${TOKEN}`,)}`;

/**
 Basic credential carrying only the token, with no colon.
 */
const BARE_AUTHORIZATION = `Basic ${btoa(TOKEN,)}`;

/**
 Origin every request targets.
 */
const ORIGIN = 'https://flatpak.test';

/**
 Bytes seeded under the content-addressed object path.
 */
const OBJECT_BYTES = new TextEncoder().encode('object bytes',);

/**
 Path of a content-addressed object file.
 */
const OBJECT_PATH = 'repo/objects/ab/cdef.filez';

/**
 Relative path of a stored file inside the bucket.
 */
const SUMMARY_PATH = 'repo/summary.idx';

/**
 Fresh store and env holding one object and one summary file.

 @returns store and env for one case
 */
function fresh(): { readonly env: WorkerEnv; readonly store: ReturnType<typeof createMemoryObjectStore>; } {
  const store = createMemoryObjectStore({
    [OBJECT_PATH]: OBJECT_BYTES,
    [SUMMARY_PATH]: new TextEncoder().encode('summary',),
  },);
  return { store, env: { BUCKET: store, FLATPAK_WRITE_TOKEN: TOKEN, }, };
}

await describe({
  name: '',
  children: [
    //region GET and HEAD

    describe({
      name: 'GET and HEAD',
      children: [
        it({
          name: 'streams a stored content-addressed object with immutable caching',
          fn: async () => {
            const { env, } = fresh();
            const response = await handleRequest({
              request: new Request(`${ORIGIN}/${OBJECT_PATH}`,),
              env,
              l,
            },);
            expect(response.status,).toBe(200,);
            expect(response.headers.get('Cache-Control',),).toBe(IMMUTABLE_CACHE_CONTROL,);
            expect(response.headers.get('Content-Type',),).toBe('application/octet-stream',);
            expect(response.headers.get('Content-Length',),).toBe(String(OBJECT_BYTES.byteLength,),);
            const bytes = new Uint8Array(await response.arrayBuffer(),);
            expect(bytes,).toEqual(OBJECT_BYTES,);
          },
        },),
        it({
          name: 'answers every content-addressed section with immutable caching',
          fn: async () => {
            const sections = [
              'repo/objects/ab/cdef.filez',
              'repo/deltas/4a/superblock',
              'repo/delta-indexes/4a/name.index',
              'repo/summaries/fedcba.gz',
            ];
            await Promise.all(sections.map(async function answer(path: string,): Promise<void> {
              const store = createMemoryObjectStore({ [path]: OBJECT_BYTES, },);
              const response = await handleRequest({
                request: new Request(`${ORIGIN}/${path}`,),
                env: { BUCKET: store, },
                l,
              },);
              expect(response.status,).toBe(200,);
              expect(response.headers.get('Cache-Control',),).toBe(IMMUTABLE_CACHE_CONTROL,);
            },),);
          },
        },),
        it({
          name: 'serves every summary pointer with no-store caching',
          fn: async () => {
            const summaries = ['repo/summary', 'repo/summary.idx', 'repo/summary.sig', 'repo/summary.idx.sig',];
            await Promise.all(summaries.map(async function answer(path: string,): Promise<void> {
              const store = createMemoryObjectStore({ [path]: OBJECT_BYTES, },);
              const response = await handleRequest({
                request: new Request(`${ORIGIN}/${path}`,),
                env: { BUCKET: store, },
                l,
              },);
              expect(response.status,).toBe(200,);
              expect(response.headers.get('Cache-Control',),).toBe(NO_STORE_CACHE_CONTROL,);
            },),);
          },
        },),
        it({
          name: 'serves configuration and the root description files with no-cache and their media types',
          fn: async () => {
            const others: readonly { readonly path: string; readonly type: string; }[] = [
              { path: 'repo/config', type: 'text/plain; charset=utf-8', },
              { path: 'repo/refs/heads/app/dev.monochromatic.musicplayer/x86_64/stable', type: 'application/octet-stream', },
              { path: 'music-player.flatpakrepo', type: 'text/plain; charset=utf-8', },
              { path: 'music-player.flatpakref', type: 'text/plain; charset=utf-8', },
            ];
            await Promise.all(others.map(async function answer({ path, type, },): Promise<void> {
              const store = createMemoryObjectStore({ [path]: OBJECT_BYTES, },);
              const response = await handleRequest({
                request: new Request(`${ORIGIN}/${path}`,),
                env: { BUCKET: store, },
                l,
              },);
              expect(response.status,).toBe(200,);
              expect(response.headers.get('Cache-Control',),).toBe(NO_CACHE_CONTROL,);
              expect(response.headers.get('Content-Type',),).toBe(type,);
            },),);
          },
        },),
        it({
          name: 'answers HEAD with the headers and no body',
          fn: async () => {
            const { env, } = fresh();
            const response = await handleRequest({
              request: new Request(`${ORIGIN}/${OBJECT_PATH}`, { method: 'HEAD', },),
              env,
              l,
            },);
            expect(response.status,).toBe(200,);
            expect(response.headers.get('Cache-Control',),).toBe(IMMUTABLE_CACHE_CONTROL,);
            expect(response.headers.get('Content-Length',),).toBe(String(OBJECT_BYTES.byteLength,),);
            expect(await response.text(),).toBe('',);
          },
        },),
        it({
          name: 'answers 404 for an absent file on GET and HEAD',
          fn: async () => {
            const { env, } = fresh();
            const responses = await Promise.all(['GET', 'HEAD',].map(async function request(method: string,) {
              return await handleRequest({
                request: new Request(`${ORIGIN}/repo/absent`, { method, },),
                env,
                l,
              },);
            },));
            for (const response of responses) {
              expect(response.status,).toBe(NOT_FOUND,);
            }
          },
        },),
        it({
          name: 'ignores a Range header and serves the whole file',
          fn: async () => {
            const { env, } = fresh();
            const response = await handleRequest({
              request: new Request(`${ORIGIN}/${OBJECT_PATH}`, { headers: { Range: 'bytes=0-3', }, },),
              env,
              l,
            },);
            expect(response.status,).toBe(200,);
            const bytes = new Uint8Array(await response.arrayBuffer(),);
            expect(bytes,).toEqual(OBJECT_BYTES,);
          },
        },),
        it({
          name: 'answers 404 for an unsafe or empty path',
          fn: async () => {
            const { env, } = fresh();
            const paths = [
              '/',
              '//repo/summary.idx',
              '/repo//summary.idx',
              '/repo/../summary.idx',
              '/repo/%2e%2e/summary.idx',
              '/repo/summary.idx/',
              '/repository-index.json',
              '/epoch-1',
            ];
            await Promise.all(paths.map(async function answer(path: string,): Promise<void> {
              const response = await handleRequest({
                request: new Request(`${ORIGIN}${path}`,),
                env,
                l,
              },);
              expect(response.status,).toBe(NOT_FOUND,);
            },),);
          },
        },),
      ],
    },),

    //endregion GET and HEAD

    //region PUT

    describe({
      name: 'PUT',
      children: [
        it({
          name: 'rejects a write without a credential, with the wrong secret, or without a secret configured',
          fn: async () => {
            const cases: readonly { readonly name: string; readonly env: WorkerEnv; readonly authorization?: string; }[] = [
              { name: 'no header', env: { BUCKET: createMemoryObjectStore(), FLATPAK_WRITE_TOKEN: TOKEN, }, },
              { name: 'wrong secret', env: { BUCKET: createMemoryObjectStore(), FLATPAK_WRITE_TOKEN: TOKEN, }, authorization: `Basic ${btoa('release:wrong',)}`, },
              { name: 'secret not configured', env: { BUCKET: createMemoryObjectStore(), }, authorization: AUTHORIZATION, },
              { name: 'blank secret', env: { BUCKET: createMemoryObjectStore(), FLATPAK_WRITE_TOKEN: '   ', }, authorization: `Basic ${btoa('release:   ',)}`, },
              { name: 'non-Basic scheme', env: { BUCKET: createMemoryObjectStore(), FLATPAK_WRITE_TOKEN: TOKEN, }, authorization: `Bearer ${TOKEN}`, },
            ];
            const results = await Promise.all(cases.map(async function attempt(one) {
              const response = await handleRequest({
                request: new Request(`${ORIGIN}/repo/objects/ab/cdef.filez`, {
                  method: 'PUT',
                  ...(one.authorization === undefined ? {} : { headers: { Authorization: one.authorization, }, }),
                  body: 'new bytes',
                },),
                env: one.env,
                l,
              },);
              const head = await one.env.BUCKET.head('repo/objects/ab/cdef.filez',);
              return { response, head, };
            },));
            for (const result of results) {
              expect(result.response.status,).toBe(UNAUTHORIZED,);
              expect(result.head,).toBeNull();
            }
          },
        },),
        it({
          name: 'stores the body for a write carrying the secret, with or without a user name',
          fn: async () => {
            const results = await Promise.all([AUTHORIZATION, BARE_AUTHORIZATION,].map(async function storeOne(authorization: string,) {
              const store = createMemoryObjectStore();
              const body = new TextEncoder().encode('uploaded bytes',);
              const response = await handleRequest({
                request: new Request(`${ORIGIN}/repo/objects/ab/cdef.filez`, {
                  method: 'PUT',
                  headers: { Authorization: authorization, },
                  body,
                },),
                env: { BUCKET: store, FLATPAK_WRITE_TOKEN: TOKEN, },
                l,
              },);
              const text = await response.text();
              const stored = store.objects.get('repo/objects/ab/cdef.filez',);
              return { response, text, stored, body, };
            },));
            for (const result of results) {
              expect(result.response.status,).toBe(200,);
              expect(result.text,).toBe('',);
              expect(result.stored,).toEqual(result.body,);
            }
          },
        },),
        it({
          name: 'rejects an authorized write without a body as a bad request',
          fn: async () => {
            const store = createMemoryObjectStore();
            const response = await handleRequest({
              request: new Request(`${ORIGIN}/repo/summary.idx`, {
                method: 'PUT',
                headers: { Authorization: AUTHORIZATION, },
              },),
              env: { BUCKET: store, FLATPAK_WRITE_TOKEN: TOKEN, },
              l,
            },);
            expect(response.status,).toBe(BAD_REQUEST,);
            expect(store.objects.size,).toBe(0,);
          },
        },),
        it({
          name: 'answers 405 with Allow for another method on a valid path',
          fn: async () => {
            const { env, } = fresh();
            const response = await handleRequest({
              request: new Request(`${ORIGIN}/repo/summary.idx`, { method: 'DELETE', },),
              env,
              l,
            },);
            expect(response.status,).toBe(METHOD_NOT_ALLOWED,);
            expect(response.headers.get('Allow',),).toBe('GET, HEAD, PUT',);
          },
        },),
      ],
    },),

    //endregion PUT
  ],
},);
