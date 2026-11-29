/**
 In-memory clients table for unit tests. Exported from the package entry as `\@internal` so tests import it through the built artifact.

 It answers the one statement `clients.ts` prepares, and refuses any other, so a test
 cannot pass by the Worker asking the table something production does not.

 @module
 */

import {
  type ClientRow,
  SELECT_CLIENT_SQL,
} from './clients.ts';
import type {
  IndexDatabase,
  IndexStatement,
} from './store.ts';

/**
 In-memory clients table plus a view of its rows for assertions.
 */
export type MemoryClientsIndex = IndexDatabase & {
  /**
   Rows the table holds, keyed by client id.
   */
  readonly rows: Map<string, ClientRow>;
};

/**
 Parameters for {@link createMemoryClientsIndex}.
 */
export type CreateMemoryClientsIndexParams = {
  /**
   Rows the table holds before the test starts.
   */
  readonly rows?: readonly ClientRow[];
  /**
   Error every query throws, to exercise a database that cannot answer.
   */
  readonly failure?: Error;
};

/**
 Build an in-memory clients table, optionally seeded.

 @param rows - rows the table holds before the test starts

 @param failure - error every query throws

 @returns database whose `rows` reflects the seed

 @throws when a statement other than the clients lookup is prepared

 @example
 ```ts
 const clients = createMemoryClientsIndex({ rows: [row] });
 ```
 */
export function createMemoryClientsIndex({
  rows = [],
  failure,
}: CreateMemoryClientsIndexParams = {},): MemoryClientsIndex {
  /**
   Rows held, keyed by client id.
   */
  const table = new Map<string, ClientRow>(rows.map(function toEntry(row: ClientRow,) {
    return [row.id, row,];
  },),);
  return {
    rows: table,
    prepare(sql: string,): IndexStatement {
      if (sql !== SELECT_CLIENT_SQL) {
        throw new Error(`unexpected statement: ${sql}`,);
      }
      /**
       Id the statement's `?1` reads.
       */
      let boundId = '';
      /**
       Statement under construction.
       */
      const statement: IndexStatement = {
        bind(id: string,): IndexStatement {
          boundId = id;
          return statement;
        },
        all<Row,>(): Promise<{ readonly results: readonly Row[]; }> {
          return Promise.reject(new Error('a clients statement is read with first(), not all()',),);
        },
        // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- mirrors D1PreparedStatement.first through the IndexStatement contract
        first<Row,>(): Promise<Row | null> {
          if (failure !== undefined) {
            return Promise.reject(failure,);
          }
          /**
           Seeded row for the bound id; a stand-in hands the row shape the query names.
           */
          return Promise.resolve((table.get(boundId,) ?? null) as Row | null,);
        },
        run(): Promise<unknown> {
          return Promise.reject(new Error('a clients statement is read with first(), not run()',),);
        },
      };
      return statement;
    },
  };
}
