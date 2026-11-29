/**
 Tests for the clients table: the lookup the Worker runs, the statements the package's
 admin tasks send to D1, and the in-memory stand-in the other tests use.

 @module
 */

import {
  type ClientRow,
  createMemoryClientsIndex,
  findClient,
  type IndexDatabase,
  type IndexStatement,
  insertClientStatement,
  revokeClientStatement,
  SELECT_CLIENT_SQL,
  sqlStringLiteral,
  WRITE_SCOPE,
} from '@monochromatic-dev/config-lfs-r2-worker';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Id of the row under test.
 */
const CLIENT_ID = 'this-machine-a3f19c4d';

/**
 Label of the row under test.
 */
const LABEL = 'this machine';

/**
 SHA-256 hex the row under test stores; its value is irrelevant to these cases.
 */
const HASH = 'a'.repeat(64,);

/**
 A clients row as the table holds it; a case spreads it and changes the fields it is about.

 @returns the row
 */
function clientRow(): ClientRow {
  return {
    id: CLIENT_ID,
    label: LABEL,
    scope: WRITE_SCOPE,
    hash: HASH,
    created: '2026-11-29T00:00:00Z',
    expires: null,
    revoked: null,
  };
}

/**
 What a stub database answers with.
 */
type StubAnswer =
  | {
      /**
       Discriminant: the query matched a row.
       */
    readonly kind: 'row';
      /**
       Row the query answers.
       */
    readonly row: Record<string, unknown>;
  }
    | {
      /**
       Discriminant: the query matched nothing.
       */
      readonly kind: 'none';
    };

/**
 Database answering one fixed row, so the lookup's row reading is exercised against the
 shapes a real D1 query can return.

 @param answer - row the query answers, or that it matched nothing

 @returns database whose `first` answers `answer`, and whose statements refuse every other
   method, because the lookup uses none of them
 */
function stubDatabase(answer: StubAnswer,): IndexDatabase {
  return {
    prepare(sql: string,): IndexStatement {
      expect(sql,).toBe(SELECT_CLIENT_SQL,);
      /**
       Statement under construction.
       */
      const statement: IndexStatement = {
        bind(_id: string,): IndexStatement {
          return statement;
        },
        all() {
          return Promise.reject(new Error('the clients lookup reads one row with first()',),);
        },
        first() {
          if (answer.kind === 'none') {
            return Promise.resolve(null,);
          }
          return Promise.resolve(answer.row,);
        },
        run(): Promise<unknown> {
          return Promise.reject(new Error('the clients lookup writes nothing',),);
        },
      };
      return statement;
    },
  };
}

/**
 Run one call and answer the value it rejected with.

 @param call - call under test

 @returns the rejected value, or `undefined` when the call resolved
 */
async function rejectionOf(call: () => Promise<unknown>,): Promise<unknown> {
  try {
    await call();
    return undefined;
  }
  catch (error) {
    return error;
  }
}

await describe({
  name: '',
  children: [
    describe({
      name: SELECT_CLIENT_SQL,
      children: [
        it({
          name: 'selects every column the table declares, by the bound id',
          fn: async () => {
            for (const column of ['id', 'label', 'scope', 'hash', 'created', 'expires', 'revoked',]) {
              expect(SELECT_CLIENT_SQL,).toContain(column,);
            }
            expect(SELECT_CLIENT_SQL,).toContain('FROM clients WHERE id = ?1',);
          },
        },),
      ],
    },),
    describe({
      name: findClient.name,
      children: [
        it({
          name: 'answers the row the table holds for the id',
          fn: async () => {
            /**
             Table holding the fixture row.
             */
            const database = createMemoryClientsIndex({ rows: [clientRow()], },);
            expect(await findClient({
              database,
              id: CLIENT_ID,
            },),).toEqual({
              kind: 'row',
              row: clientRow(),
            },);
          },
        },),
        it({
          name: 'answers null for an id the table does not hold',
          fn: async () => {
            /**
             Table holding no row.
             */
            const database = createMemoryClientsIndex({ rows: [clientRow()], },);
            expect(await findClient({
              database,
              id: 'another-machine-91be77aa',
            },),).toEqual({ kind: 'none', },);
          },
        },),
        it({
          name: 'reads a nullable column as null when SQL holds NULL',
          fn: async () => {
            /**
             Row with both nullable columns NULL, as the table declares them.
             */
            const row = clientRow();
            expect(await findClient({
              database: stubDatabase({
                kind: 'row',
                row: { ...row, },
              },),
              id: CLIENT_ID,
            },),).toEqual({
              kind: 'row',
              row,
            },);
          },
        },),
        it({
          name: 'reports a broken row as a broken row instead of an unknown client',
          fn: async () => {
            /**
             Row missing the label column.
             */
            const { label: _unusedLabel, ...withoutLabel } = clientRow();
            /**
             Error the lookup raised, if any.
             */
            const caught = await rejectionOf(async function lookUp() {
              return await findClient({
                database: stubDatabase({
                  kind: 'row',
                  row: { ...withoutLabel, },
                },),
                id: CLIENT_ID,
              },);
            },);
            expect(caught,).toBeInstanceOf(TypeError,);
            expect((caught as TypeError).message,).toContain('label',);
          },
        },),
        it({
          name: 'reports a nullable column of the wrong type as a broken row',
          fn: async () => {
            /**
             Row whose expiry holds a number.
             */
            const row = { ...clientRow(), expires: 7, };
            /**
             Error the lookup raised, if any.
             */
            const caught = await rejectionOf(async function lookUp() {
              return await findClient({
                database: stubDatabase({
                  kind: 'row',
                  row,
                },),
                id: CLIENT_ID,
              },);
            },);
            expect(caught,).toBeInstanceOf(TypeError,);
            expect((caught as TypeError).message,).toContain('expires',);
          },
        },),
      ],
    },),
    describe({
      name: sqlStringLiteral.name,
      children: [
        it({
          name: 'quotes the value and doubles every single quote in it',
          fn: async () => {
            expect(sqlStringLiteral({ value: 'plain', },),).toBe("'plain'",);
            expect(sqlStringLiteral({ value: "Ana's laptop", },),).toBe("'Ana''s laptop'",);
            expect(sqlStringLiteral({ value: "'; DROP TABLE clients; --", },),).toBe("'''; DROP TABLE clients; --'",);
          },
        },),
      ],
    },),
    describe({
      name: insertClientStatement.name,
      children: [
        it({
          name: 'writes the hash and never the token it came from',
          fn: async () => {
            /**
             Token whose digits must not reach the statement.
             */
            const token = 'f'.repeat(64,);
            /**
             Statement the task sends.
             */
            const statement = insertClientStatement({ row: clientRow(), },);
            expect(statement.startsWith('INSERT INTO clients (',),).toBe(true,);
            expect(statement,).toContain(`'${HASH}'`,);
            expect(statement,).not.toContain(token,);
            expect(statement.endsWith(';',),).toBe(true,);
          },
        },),
        it({
          name: 'writes an absent expiry as NULL',
          fn: async () => {
            expect(insertClientStatement({ row: clientRow(), },),).toContain("'2026-11-29T00:00:00Z', NULL, NULL);",);
          },
        },),
        it({
          name: 'writes a present expiry as a quoted timestamp',
          fn: async () => {
            expect(insertClientStatement({
              row: { ...clientRow(), expires: '2027-01-01T00:00:00Z', },
            },),).toContain("'2027-01-01T00:00:00Z', NULL);",);
          },
        },),
        it({
          name: 'escapes a label that carries a quote',
          fn: async () => {
            expect(insertClientStatement({
              row: { ...clientRow(), label: "Ana's laptop", },
            },),).toContain("'Ana''s laptop'",);
          },
        },),
      ],
    },),
    describe({
      name: revokeClientStatement.name,
      children: [
        it({
          name: 'timestamps the revocation of one row and deletes nothing',
          fn: async () => {
            expect(revokeClientStatement({
              id: CLIENT_ID,
              revoked: '2026-11-29T13:00:00Z',
            },),).toBe(`UPDATE clients SET revoked = '2026-11-29T13:00:00Z' WHERE id = '${CLIENT_ID}';`,);
          },
        },),
        it({
          name: 'escapes an id that carries a quote',
          fn: async () => {
            expect(revokeClientStatement({
              id: "a'b",
              revoked: '2026-11-29T13:00:00Z',
            },),).toContain("WHERE id = 'a''b';",);
          },
        },),
      ],
    },),
    describe({
      name: createMemoryClientsIndex.name,
      children: [
        it({
          name: 'answers the seeded row and shows it in rows',
          fn: async () => {
            /**
             Table seeded with the fixture row.
             */
            const database = createMemoryClientsIndex({ rows: [clientRow()], },);
            expect(database.rows.get(CLIENT_ID,),).toEqual(clientRow(),);
            expect(await database
              .prepare(SELECT_CLIENT_SQL,)
              .bind(CLIENT_ID,)
              .first(),).toEqual(clientRow(),);
          },
        },),
        it({
          name: 'refuses a statement the clients lookup does not prepare',
          fn: async () => {
            expect(function preparePresence() {
              return createMemoryClientsIndex().prepare('SELECT 1',);
            },).toThrow();
          },
        },),
        it({
          name: 'refuses the presence statements methods on a clients statement',
          fn: async () => {
            /**
             Statement for the fixture id.
             */
            const statement = createMemoryClientsIndex().prepare(SELECT_CLIENT_SQL,)
              .bind(CLIENT_ID,);
            /**
             What each unused method rejected with.
             */
            const rejected = await Promise.all([
              rejectionOf(async function readAll() {
                return await statement.all();
              },),
              rejectionOf(async function run() {
                return await statement.run();
              },),
            ]);
            expect(rejected,).toHaveLength(2,);
            expect([...rejected]
              .every(function isError(value: unknown,): boolean {
                return Error.isError(value,);
              },),).toBe(true,);
          },
        },),
        it({
          name: 'reports the configured failure as a rejected query',
          fn: async () => {
            /**
             Error the stand-in reports for every query.
             */
            const failure = new Error('D1 is unreachable',);
            expect(await rejectionOf(async function query() {
              return await createMemoryClientsIndex({ failure, },)
                .prepare(SELECT_CLIENT_SQL,)
                .bind(CLIENT_ID,)
                .first();
            },),).toBe(failure,);
          },
        },),
      ],
    },),
  ],
},);
