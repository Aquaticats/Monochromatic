/**
 Structural view of the R2 bucket binding the Worker depends on.

 Declared here instead of importing Cloudflare's runtime types so unit tests can
 substitute an in-memory store and the handlers stay typed against web
 standards only. Cloudflare's `R2Bucket` satisfies the shape unchanged.

 @module
 */

/**
 Metadata a head lookup returns: the byte length the object was stored with.
 */
export type StoredObjectHead = {
  /**
   Byte length of the stored object.
   */
  readonly size: number;
};

/**
 Stored object together with its streaming body.
 */
export type StoredObject = StoredObjectHead & {
  /**
   Object bytes as a readable stream.
   */
  readonly body: ReadableStream<Uint8Array>;
};

/**
 Error code R2 appends to `put()`'s error message when the uploaded bytes do not
 hash to the `sha256` checksum given (BadDigest, HTTP 400).
 */
export const R2_BAD_DIGEST_CODE = '(10037)';

/**
 Options for one store write.
 */
export type ObjectStorePutOptions = {
  /**
   SHA-256 digest the platform checks while receiving the body; a lowercase
   64-character hex string as the Worker passes its oid, or the raw 32 digest bytes.
   */
  readonly sha256?: ArrayBuffer | string;
};

/**
 Minimal key-value object store the handlers need.

 The method signatures mirror `R2Bucket` so the binding is assignable without
 an adapter; they keep positional parameters for that reason instead of the
 single-object-parameter convention, and `head` and `get` mirror R2's `null`
 for an absent key because the binding cannot be reshaped before it reaches
 the Worker.
 */
export type ObjectStore = {
  /**
   Look up size metadata without reading the body; `null` when absent.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- mirrors Cloudflare R2Bucket.head, which resolves to null for an absent key and is bound by the platform, not constructed here
  readonly head: (key: string,) => Promise<StoredObjectHead | null>;
  /**
   Read the object and its body; `null` when absent.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- mirrors Cloudflare R2Bucket.get, which resolves to null for an absent key and is bound by the platform, not constructed here
  readonly get: (key: string,) => Promise<StoredObject | null>;
  /**
   Store `body` under `key`, replacing any previous object; when `options.sha256`
   is given, the platform verifies the bytes against it while receiving the body
   and rejects a mismatch without storing anything.
   */
  readonly put: (
    key: string,
    body: ReadableStream<Uint8Array>,
    options?: ObjectStorePutOptions,
  ) => Promise<unknown>;
};

/**
 One prepared statement of the index database.

 Mirrors the slice of Cloudflare's `D1PreparedStatement` this package uses, so unit
 tests substitute an in-memory database without an adapter. Rows arrive as the columns
 returned them, and each reader checks the columns it needs.
 */
export type IndexStatement = {
  /**
   Attach the one value the statement's `?1` reads: a JSON array of oids for a
   presence query, a client id for a clients query.
   */
  readonly bind: (value: string,) => IndexStatement;
  /**
   Run a query and collect every matching row, as the columns returned them.
   */
  readonly all: () => Promise<{ readonly results: readonly Readonly<Record<string, unknown>>[]; }>;
  /**
   Run a query and read its first row, as the columns returned it; `null` when it
   matched nothing.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- mirrors Cloudflare D1PreparedStatement.first, which resolves to null for no row and is bound by the platform, not constructed here
  readonly first: () => Promise<Readonly<Record<string, unknown>> | null>;
  /**
   Run a write.
   */
  readonly run: () => Promise<unknown>;
};

/**
 Index database: Cloudflare D1 in production.

 Holds two tables: `present`, which records the oids the bucket holds so a batch can
 learn that in one query instead of one `head` per object, and `clients`, which records
 one row per machine allowed to upload.
 */
export type IndexDatabase = {
  /**
   Compile one SQL statement.
   */
  readonly prepare: (sql: string,) => IndexStatement;
};

/**
 Bindings and secrets wrangler hands the Worker on every request.
 */
export type WorkerEnv = {
  /**
   R2 bucket binding declared in `wrangler.toml`.
   */
  readonly BUCKET: ObjectStore;
  /**
   D1 database declared in `wrangler.toml`; absent in tests and when the binding is
   removed, in which case every presence lookup falls back to the bucket and no
   per-machine write credential can be checked.
   */
  readonly INDEX?: IndexDatabase;
  /**
   Shared upload secret set with `wrangler secret put`, kept only while a machine still
   pushes with it. Absent once every machine holds a token of its own, and absent or
   blank refuses that way in without touching the clients table.
   */
  readonly LFS_WRITE_TOKEN?: string;
};

/**
 Structural view of the execution context wrangler passes as the third
 handler argument; only `waitUntil` is needed, to keep the log flush alive
 after the response is returned.
 */
export type ExecutionContextLike = {
  /**
   Extend the request lifetime until `promise` settles.
   */
  readonly waitUntil: (promise: Promise<unknown>,) => void;
};
