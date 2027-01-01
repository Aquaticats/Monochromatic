/**
 In-memory {@link ObjectStore} for unit tests. Exported from the package entry as `\@internal` so tests import it through the built artifact.

 @module
 */

import { nonNullishOrThrow, } from '@monochromatic-dev/or-throw-core/ts';

import {
  type ObjectStore,
  type ObjectStorePutOptions,
  R2_BAD_DIGEST_CODE,
  type StoredObject,
  type StoredObjectHead,
} from './object-store.ts';

/**
 Render bytes as lowercase hexadecimal.

 @param bytes - bytes to render

 @returns two hex characters per byte
 */
function hexOf(bytes: Uint8Array,): string {
  return Array.from(
    bytes,
    function toHex(byte: number,): string {
      return byte
        .toString(16,)
        .padStart(
        2,
        '0',
        );
    },
  )
    .join('',);
}

/**
 Parameters for {@link badDigestError}.
 */
type BadDigestErrorParams = {
  /**
   Checksum the write named.
   */
  readonly expected: string;
  /**
   Checksum the received bytes actually had.
   */
  readonly actual: string;
};

/**
 Build the error a checksum mismatch raises from an R2 `put()`.

 Stand-in for the platform's error, built the way Cloudflare workerd builds it:
 `src/workerd/api/r2-rpc.c++` wraps R2's message as `put: <message> (<v4code>)`,
 and `src/workerd/server/r2/r2.js` gives BadDigest code 10037 and this message.
 Only the trailing code is what the Worker matches.

 @param expected - checksum the write named

 @param actual - checksum the received bytes actually had

 @returns error whose message ends with the BadDigest code
 */
function badDigestError({
  expected,
  actual,
}: BadDigestErrorParams,): Error {
  return new Error(
    [
      'put: The SHA-256 checksum you specified did not match what we received.',
      `You provided a SHA-256 checksum with value: ${expected}`,
      `Actual SHA-256 was: ${actual} ${R2_BAD_DIGEST_CODE}`,
    ]
      .join('\n',),
  );
}

/**
 Parameters for {@link expectedHex}.
 */
type ExpectedHexParams = {
  /**
   Checksum as hex text or raw digest bytes.
   */
  readonly sha256: ArrayBuffer | string;
};

/**
 Expected SHA-256 digest spelling as lowercase hexadecimal.

 @param sha256 - checksum as hex text or raw digest bytes

 @returns lowercase hex digest
 */
function expectedHex({ sha256, }: ExpectedHexParams,): string {
  if ((typeof sha256) === 'string') {
    return sha256.toLowerCase();
  }
  return hexOf(new Uint8Array(sha256,),);
}

/**
 Memory store plus a view of its contents for assertions.
 */
export type MemoryObjectStore = ObjectStore & {
  /**
   Stored bytes keyed by oid.
   */
  readonly objects: Map<string, Uint8Array<ArrayBuffer>>;
};

/**
 Build an in-memory store, optionally seeded.

 @param initial - objects present before the test starts, keyed by oid

 @returns store whose `objects` map reflects every put

 @example
 ```ts
 const store = createMemoryObjectStore({ [oid]: new TextEncoder().encode('png bytes') });
 ```
 */
export function createMemoryObjectStore(initial: Readonly<Record<string, Uint8Array<ArrayBuffer>>> = {},): MemoryObjectStore {
  /**
   Backing map; seeded from `initial`.
   */
  const objects = new Map<string, Uint8Array<ArrayBuffer>>(Object.entries(initial,),);
  return {
    objects,
    // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- mirrors Cloudflare R2Bucket.head through the ObjectStore contract
    head(key: string,): Promise<StoredObjectHead | null> {
      /**
       Seeded or stored bytes for `key`.
       */
      const bytes = objects.get(key,);
      return Promise.resolve(bytes === undefined ? null : { size: bytes.byteLength, },);
    },
    // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- mirrors Cloudflare R2Bucket.get through the ObjectStore contract
    get(key: string,): Promise<StoredObject | null> {
      /**
       Seeded or stored bytes for `key`.
       */
      const bytes = objects.get(key,);
      if (bytes === undefined) {
        return Promise.resolve(null,);
      }
      return Promise.resolve({
        size: bytes.byteLength,
        body: nonNullishOrThrow(new Response(bytes,).body,),
      },);
    },
    async put(
      key: string,
      body: ReadableStream<Uint8Array>,
      options?: ObjectStorePutOptions,
    ): Promise<void> {
      /**
       Body drained into memory.
       */
      const bytes = new Uint8Array(await new Response(body,).arrayBuffer(),);
      if (options?.sha256 !== undefined) {
        /**
         Digest of the received bytes.
         */
        const digest = await crypto.subtle
          .digest(
          'SHA-256',
          bytes,
          );
        /**
         Lowercase hex digest of the received bytes.
         */
        const actual = hexOf(
          new Uint8Array(digest,),);
        /**
         Digest the write named, normalised to the lowercase hex R2 compares.
         */
        const expected = expectedHex({ sha256: options.sha256, },);
        if (actual !== expected) {
          throw badDigestError({
            expected,
            actual,
          },);
        }
      }
      objects.set(
        key,
        bytes,
      );
    },
  };
}
