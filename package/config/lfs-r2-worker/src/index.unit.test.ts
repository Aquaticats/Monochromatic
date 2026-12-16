/**
 Tests for request routing and the object routes through the library entry.

 @module
 */

import { createHash, } from 'node:crypto';

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  type ClientRow,
  createMemoryClientsIndex,
  createMemoryObjectStore,
  handleRequest,
  type MemoryObjectStore,
  IMMUTABLE_CACHE_CONTROL,
  LFS_JSON,
  OCTET_STREAM,
  splitPath,
  type WorkerEnv,
  METHOD_NOT_ALLOWED,
  NOT_FOUND,
  NOT_MODIFIED,
  OBJECT_BAD_REQUEST,
  OBJECT_NOT_FOUND,
  OBJECT_UNAUTHORIZED,
  WRITE_SCOPE,
} from '@monochromatic-dev/config-lfs-r2-worker';

/**
 Logger shared by every case.
 */
const l = tagged({ tag: 'index.unit.test', },);

/**
 Upload secret configured on the env under test.
 */
const TOKEN = 'secret';

/**
 Basic credential carrying the token.
 */
const AUTHORIZATION = `Basic ${btoa(`lfs:${TOKEN}`,)}`;

/**
 oid of the object seeded into the store.
 */
const PRESENT_OID = 'a'.repeat(64,);

/**
 oid of an object absent from the store.
 */
const ABSENT_OID = 'b'.repeat(64,);

/**
 Bytes seeded under {@link PRESENT_OID}.
 */
const PRESENT_BYTES = new TextEncoder().encode('present object',);

/**
 Origin every request targets.
 */
const ORIGIN = 'https://lfs.test';

/**
 Repo-relative path suffix a README link would carry.
 */
const PNG_SUFFIX = 'package/music-player/asset/readme/desktop-wide-empty.png';

/**
 Fresh store and env holding only the present object.

 @returns store and env for one case
 */
function fresh(): { readonly store: MemoryObjectStore; readonly env: WorkerEnv; } {
  /**
   Store seeded with the present object.
   */
  const store = createMemoryObjectStore({ [PRESENT_OID]: PRESENT_BYTES, },);
  return { store, env: { BUCKET: store, LFS_WRITE_TOKEN: TOKEN, }, };
}

/**
 Send one request through the router.

 @param path - request path including the leading slash

 @param init - request options

 @param env - env override; defaults to a fresh one

 @returns router response
 */
async function send({
  path,
  init = {},
  env = fresh().env,
}: {
  readonly path: string;
  readonly init?: RequestInit;
  readonly env?: WorkerEnv;
},): Promise<Response> {
  return await handleRequest({ request: new Request(`${ORIGIN}${path}`, init,), env, l, },);
}

/**
 Compute the lowercase hex sha256 oid of some object bytes.

 @param bytes - object bytes to digest

 @returns 64-character lowercase hex oid
 */
function oidOf(bytes: Uint8Array,): string {
  return createHash('sha256',)
    .update(bytes,)
    .digest('hex',);
}

/**
 Assert the immutable object headers for the present object.

 @param response - response under test

 @param mediaType - expected content type
 */
function expectObjectHeaders({
  response,
  mediaType,
}: {
  readonly response: Response;
  readonly mediaType: string;
},): void {
  expect(response.headers.get('Content-Type',),).toBe(mediaType,);
  expect(response.headers.get('Content-Length',),).toBe(String(PRESENT_BYTES.byteLength,),);
  expect(response.headers.get('Cache-Control',),).toBe(IMMUTABLE_CACHE_CONTROL,);
  expect(response.headers.get('ETag',),).toBe(`"${PRESENT_OID}"`,);
}

await describe({
  name: '',
  children: [
    describe({
      name: splitPath.name,
      children: [
        it({
          name: 'splits a bare segment with an empty rest',
          fn: async () => {
            expect(splitPath(`/${PRESENT_OID}`,),).toEqual({ first: PRESENT_OID, rest: '', },);
          },
        },),
        it({
          name: 'splits the first segment from a nested suffix',
          fn: async () => {
            expect(splitPath(`/${PRESENT_OID}/${PNG_SUFFIX}`,),).toEqual({ first: PRESENT_OID, rest: PNG_SUFFIX, },);
          },
        },),
        it({
          name: 'keeps an empty rest for a trailing slash',
          fn: async () => {
            expect(splitPath(`/${PRESENT_OID}/`,),).toEqual({ first: PRESENT_OID, rest: '', },);
          },
        },),
        it({
          name: 'returns empty parts for the root path',
          fn: async () => {
            expect(splitPath('/',),).toEqual({ first: '', rest: '', },);
          },
        },),
        it({
          name: 'tolerates a missing leading slash',
          fn: async () => {
            expect(splitPath('objects/batch',),).toEqual({ first: 'objects', rest: 'batch', },);
          },
        },),
      ],
    },),
    describe({
      name: `${handleRequest.name} routing`,
      children: [
        it({
          name: 'dispatches POST /objects/batch to the batch handler',
          fn: async () => {
            /**
             Response for a download batch of the present object.
             */
            const response = await send({
              path: '/objects/batch',
              init: {
                method: 'POST',
                body: JSON.stringify({ operation: 'download', objects: [{ oid: PRESENT_OID, size: 14, },], },),
              },
            },);
            expect(response.status,).toBe(200,);
            expect(response.headers.get('Content-Type',),).toBe(LFS_JSON,);
          },
        },),
        it({
          name: 'answers not-found for a path whose first segment is not an oid',
          fn: async () => {
            expect((await send({ path: '/objects/batch', },)).status,).toBe(NOT_FOUND,);
            expect((await send({ path: '/', },)).status,).toBe(NOT_FOUND,);
            expect((await send({ path: `/${PRESENT_OID.toUpperCase()}`, },)).status,).toBe(NOT_FOUND,);
          },
        },),
        it({
          name: 'answers method-not-allowed with Allow for an unsupported method on a bare oid',
          fn: async () => {
            /**
             Response for a DELETE.
             */
            const response = await send({ path: `/${PRESENT_OID}`, init: { method: 'DELETE', }, },);
            expect(response.status,).toBe(METHOD_NOT_ALLOWED,);
            expect(response.headers.get('Allow',),).toBe('GET, HEAD, PUT',);
          },
        },),
        it({
          name: 'answers method-not-allowed for a PUT on a path-suffixed oid',
          fn: async () => {
            /**
             Response for a PUT with a suffix.
             */
            const response = await send({
              path: `/${ABSENT_OID}/${PNG_SUFFIX}`,
              init: { method: 'PUT', body: 'bytes', headers: { Authorization: AUTHORIZATION, }, },
            },);
            expect(response.status,).toBe(METHOD_NOT_ALLOWED,);
            expect(response.headers.get('Allow',),).toBe('GET, HEAD',);
          },
        },),
      ],
    },),
    describe({
      name: 'GET',
      children: [
        it({
          name: 'streams a present object as octet-stream on the bare oid',
          fn: async () => {
            /**
             Response for the bare oid.
             */
            const response = await send({ path: `/${PRESENT_OID}`, },);
            expect(response.status,).toBe(200,);
            expectObjectHeaders({ response, mediaType: OCTET_STREAM, },);
            expect(
              new Uint8Array(await response.arrayBuffer(),),
            ).toEqual(PRESENT_BYTES,);
          },
        },),
        it({
          name: 'serves the image media type when the path suffix has a known extension',
          fn: async () => {
            /**
             Response for the README-style URL.
             */
            const response = await send({ path: `/${PRESENT_OID}/${PNG_SUFFIX}`, },);
            expect(response.status,).toBe(200,);
            expectObjectHeaders({ response, mediaType: 'image/png', },);
            expect(
              new Uint8Array(await response.arrayBuffer(),),
            ).toEqual(PRESENT_BYTES,);
          },
        },),
        it({
          name: 'answers not-found for an absent object',
          fn: async () => {
            expect((await send({ path: `/${ABSENT_OID}`, },)).status,).toBe(OBJECT_NOT_FOUND,);
            expect((await send({ path: `/${ABSENT_OID}/${PNG_SUFFIX}`, },)).status,).toBe(OBJECT_NOT_FOUND,);
          },
        },),
      ],
    },),
    describe({
      name: 'HEAD',
      children: [
        it({
          name: 'answers with the object headers and no body',
          fn: async () => {
            /**
             Response for a HEAD of the README-style URL.
             */
            const response = await send({ path: `/${PRESENT_OID}/${PNG_SUFFIX}`, init: { method: 'HEAD', }, },);
            expect(response.status,).toBe(200,);
            expectObjectHeaders({ response, mediaType: 'image/png', },);
            expect(response.body,).toBeNull();
          },
        },),
        it({
          name: 'answers not-found for an absent object',
          fn: async () => {
            expect((await send({ path: `/${ABSENT_OID}`, init: { method: 'HEAD', }, },)).status,).toBe(OBJECT_NOT_FOUND,);
          },
        },),
      ],
    },),
    describe({
      name: 'If-None-Match',
      children: [
        ...[
          ['the strong tag', `"${PRESENT_OID}"`,],
          ['a weak tag', `W/"${PRESENT_OID}"`,],
          ['a list containing the tag', `"other", "${PRESENT_OID}"`,],
          ['a wildcard', '*',],
        ].map(function mapCase([label, header,],) {
          return it({
            name: `answers not-modified with the object headers for ${label}`,
            fn: async () => {
              /**
               Conditional GET response.
               */
              const response = await send({
                path: `/${PRESENT_OID}/${PNG_SUFFIX}`,
                init: { headers: { 'If-None-Match': String(header,), }, },
              },);
              expect(response.status,).toBe(NOT_MODIFIED,);
              expectObjectHeaders({ response, mediaType: 'image/png', },);
              expect(response.body,).toBeNull();
            },
          },);
        },),
        it({
          name: 'serves the body when the tag does not match',
          fn: async () => {
            /**
             Conditional GET response with a stale tag.
             */
            const response = await send({
              path: `/${PRESENT_OID}`,
              init: { headers: { 'If-None-Match': '"stale"', }, },
            },);
            expect(response.status,).toBe(200,);
            expect(
              new Uint8Array(await response.arrayBuffer(),),
            ).toEqual(PRESENT_BYTES,);
          },
        },),
        it({
          name: 'answers not-found for an absent object even when the tag matches',
          fn: async () => {
            /**
             Conditional GET response for an absent object.
             */
            const response = await send({
              path: `/${ABSENT_OID}`,
              init: { headers: { 'If-None-Match': `"${ABSENT_OID}"`, }, },
            },);
            expect(response.status,).toBe(OBJECT_NOT_FOUND,);
          },
        },),
      ],
    },),
    describe({
      name: 'PUT',
      children: [
        it({
          name: 'rejects an unauthorized write and stores nothing',
          fn: async () => {
            const { store, env, } = fresh();
            /**
             Response for an anonymous PUT.
             */
            const response = await send({
              path: `/${ABSENT_OID}`,
              init: { method: 'PUT', body: 'new bytes', },
              env,
            },);
            expect(response.status,).toBe(OBJECT_UNAUTHORIZED,);
            expect(store.objects.has(ABSENT_OID,),).toBe(false,);
          },
        },),
        it({
          name: 'stores the body under the oid for an authorized write',
          fn: async () => {
            const { store, env, } = fresh();
            /**
             Bytes uploaded.
             */
            const uploaded = new TextEncoder().encode('new bytes',);
            /**
             oid the uploaded bytes hash to.
             */
            const oid = oidOf(uploaded,);
            /**
             Response for the authorized PUT.
             */
            const response = await send({
              path: `/${oid}`,
              init: { method: 'PUT', body: uploaded, headers: { Authorization: AUTHORIZATION, }, },
              env,
            },);
            expect(response.status,).toBe(200,);
            expect(await response.text(),).toBe('',);
            expect(store.objects.get(oid,),).toEqual(uploaded,);
            /**
             Response serving the stored object.
             */
            const served = await send({ path: `/${oid}`, env, },);
            expect(served.status,).toBe(200,);
            expect(
              new Uint8Array(await served.arrayBuffer(),),
            ).toEqual(uploaded,);
          },
        },),
        it({
          name: 'rejects a body whose sha256 differs from the oid and stores nothing',
          fn: async () => {
            const { store, env, } = fresh();
            /**
             Bytes that do not hash to {@link ABSENT_OID}.
             */
            const uploaded = new TextEncoder().encode('wrong bytes',);
            /**
             Response for the mismatched PUT.
             */
            const response = await send({
              path: `/${ABSENT_OID}`,
              init: { method: 'PUT', body: uploaded, headers: { Authorization: AUTHORIZATION, }, },
              env,
            },);
            expect(response.status,).toBe(OBJECT_BAD_REQUEST,);
            expect(store.objects.has(ABSENT_OID,),).toBe(false,);
          },
        },),
        it({
          name: 'leaves an existing object unchanged when the body does not match its oid',
          fn: async () => {
            const { store, env, } = fresh();
            /**
             Bytes whose sha256 is not {@link PRESENT_OID}.
             */
            const replacement = new TextEncoder().encode('replacement bytes',);
            /**
             Response for the mismatched PUT over the present object.
             */
            const response = await send({
              path: `/${PRESENT_OID}`,
              init: { method: 'PUT', body: replacement, headers: { Authorization: AUTHORIZATION, }, },
              env,
            },);
            expect(response.status,).toBe(OBJECT_BAD_REQUEST,);
            expect(store.objects.get(PRESENT_OID,),).toEqual(PRESENT_BYTES,);
          },
        },),
        it({
          name: "stores a PUT authorized by this machine's own client token",
          fn: async () => {
            /**
             Token this machine's clients row is written for.
             */
            const clientToken = 'a1b2c3d4e5f6'.repeat(5,).slice(0, 64,);
            /**
             Row the clients table holds for this machine.
             */
            const row: ClientRow = {
              id: 'this-machine-a3f19c4d',
              label: 'this machine',
              scope: WRITE_SCOPE,
              hash: createHash('sha256',)
                .update(clientToken,)
                .digest('hex',),
              created: '2026-11-29T00:00:00Z',
              expires: null,
              revoked: null,
            };
            /**
             Env with no shared secret and this machine's row.
             */
            const { store, env: bare, } = fresh();
            /**
             The env's fields without the shared secret, which the change-over removes.
             */
            const { LFS_WRITE_TOKEN: _unusedSecret, ...withoutSecret } = bare;
            /**
             Bytes uploaded.
             */
            const uploaded = new TextEncoder().encode('client token bytes',);
            /**
             oid the uploaded bytes hash to.
             */
            const oid = oidOf(uploaded,);
            /**
             Response for the PUT.
             */
            const response = await send({
              path: `/${oid}`,
              init: {
                method: 'PUT',
                body: uploaded,
                headers: { Authorization: `Basic ${btoa(`${row.id}:${clientToken}`,)}`, },
              },
              env: {
                ...withoutSecret,
                INDEX: createMemoryClientsIndex({ rows: [row,], },),
              },
            },);
            expect(response.status,).toBe(200,);
            expect(store.objects.get(oid,),).toEqual(uploaded,);
          },
        },),
        it({
          name: 'rejects an authorized write without a body as a bad request',
          fn: async () => {
            const { store, env, } = fresh();
            /**
             Response for a body-less PUT.
             */
            const response = await send({
              path: `/${ABSENT_OID}`,
              init: { method: 'PUT', headers: { Authorization: AUTHORIZATION, }, },
              env,
            },);
            expect(response.status,).toBe(OBJECT_BAD_REQUEST,);
            expect(store.objects.has(ABSENT_OID,),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: createMemoryObjectStore.name,
      children: [
        it({
          name: 'verifies a raw 32-byte sha256 digest as well as a hex oid',
          fn: async () => {
            const store = createMemoryObjectStore();
            /**
             Object bytes to store.
             */
            const bytes = new TextEncoder().encode('raw digest bytes',);
            /**
             Raw sha256 digest of those bytes.
             */
            const digest = new Uint8Array(
              createHash('sha256',)
                .update(bytes,)
                .digest(),
            ).buffer;
            await store.put(
              'raw-digest',
              new ReadableStream({
                start(controller,): void {
                  controller.enqueue(bytes,);
                  controller.close();
                },
              },),
              { sha256: digest, },
            );
            expect(store.objects.get('raw-digest',),).toEqual(bytes,);
          },
        },),
      ],
    },),
  ],
},);
