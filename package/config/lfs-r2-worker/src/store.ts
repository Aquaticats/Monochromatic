/**
 Structural view of the D1 bindings and secrets the LFS Worker depends on.

 The object store shape it reuses lives in the shared Worker support package so
 both Workers share one contract and one in-memory stand-in.

 @module
 */

import type { ObjectStore, } from '@monochromatic-dev/config-r2-bucket-worker-support/ts';

export type {
  ExecutionContextLike,
  ObjectStore,
  ObjectStorePutOptions,
  StoredObject,
  StoredObjectHead,
} from '@monochromatic-dev/config-r2-bucket-worker-support/ts';
export { R2_BAD_DIGEST_CODE, } from '@monochromatic-dev/config-r2-bucket-worker-support/ts';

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
