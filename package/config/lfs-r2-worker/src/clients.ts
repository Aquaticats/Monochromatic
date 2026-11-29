/**
 The clients table: one row per machine allowed to upload, read by client id.

 A row holds the client's id, its label, its scope, the SHA-256 hex of its token, the
 moment it was created, and optionally when it expires and whether it was revoked. The
 token itself is never stored, so a read of this table cannot leak one.

 Rows are written with `wrangler d1 execute` from the package's `client:add` and
 `client:revoke` tasks, never by an endpoint. The column names are the ones
 `doc/troubleshooting/lfs-credential-in-url.md` lists for the table.

 @module
 */

import type { IndexDatabase, } from './store.ts';

/**
 SQL selecting one client by the id the Basic user name carries; `?1` is the id.
 */
export const SELECT_CLIENT_SQL = 'SELECT id, label, scope, hash, created, expires, revoked FROM clients WHERE id = ?1';

/**
 The row {@link SELECT_CLIENT_SQL} returns.
 */
export type ClientRow = {
  /**
   Client id sent as the Basic user name.
   */
  readonly id: string;
  /**
   Human label naming the machine, for an operator reading the table.
   */
  readonly label: string;
  /**
   What the client may do; only `write` is built, because reads stay anonymous.
   */
  readonly scope: string;
  /**
   Lowercase hex SHA-256 of the client's token, never the token.
   */
  readonly hash: string;
  /**
   ISO 8601 moment the row was written.
   */
  readonly created: string;
  /**
   ISO 8601 moment after which the row no longer authorizes a write; `null` when it
   never expires.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- mirrors the nullable SQL column the table declares, which the platform's D1 binding returns as null
  readonly expires: string | null;
  /**
   ISO 8601 moment the row was revoked; `null` while it stands.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- mirrors the nullable SQL column the table declares, which the platform's D1 binding returns as null
  readonly revoked: string | null;
};

/**
 Parameters for {@link findClient}.
 */
export type FindClientParams = {
  /**
   Database holding the table.
   */
  readonly database: IndexDatabase;
  /**
   Client id from the Basic user name.
   */
  readonly id: string;
};

/**
 Read the clients row for one id.

 @param database - database holding the table

 @param id - client id from the Basic user name

 @returns the row, or `null` when the table holds no row with that id

 @throws {@link TypeError} when the row lacks a field the table declares, so a broken schema is reported as such instead of as an unknown client

 @example
 ```ts
 const row = await findClient({ database: env.INDEX, id: 'this-machine' });
 ```
 */
// oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- mirrors D1PreparedStatement.first, which answers null for no matching row
export async function findClient({
  database,
  id,
}: FindClientParams,): Promise<ClientRow | null> {
  /**
   Unvalidated row the query returned.
   */
  const row = await database
    .prepare(SELECT_CLIENT_SQL,)
    .bind(id,)
    .first<Record<string, unknown>>();
  if (row === null) {
    return null;
  }
  return readClientRow({ row, },);
}

/**
 Parameters for {@link readClientRow}.
 */
type ReadClientRowParams = {
  /**
   Row as the database returned it.
   */
  readonly row: Record<string, unknown>;
};

/**
 Check one database row against the columns the table declares.

 @param row - row as the database returned it

 @returns the row as a {@link ClientRow}

 @throws {@link TypeError} naming the first field that is missing or of the wrong type
 */
function readClientRow({ row, }: ReadClientRowParams,): ClientRow {
  return {
    id: requiredText({
      row,
      field: 'id',
    },),
    label: requiredText({
      row,
      field: 'label',
    },),
    scope: requiredText({
      row,
      field: 'scope',
    },),
    hash: requiredText({
      row,
      field: 'hash',
    },),
    created: requiredText({
      row,
      field: 'created',
    },),
    expires: nullishText({
      row,
      field: 'expires',
    },),
    revoked: nullishText({
      row,
      field: 'revoked',
    },),
  };
}

/**
 Parameters for {@link requiredText}.
 */
type RequiredTextParams = {
  /**
   Row as the database returned it.
   */
  readonly row: Record<string, unknown>;
  /**
   Column the row must hold as text.
   */
  readonly field: string;
};

/**
 Read a text column the table declares `NOT NULL`.

 @param row - row as the database returned it

 @param field - column the row must hold as text

 @returns the column's text

 @throws {@link TypeError} naming the column, so a broken schema reads as such
 */
function requiredText({
  row,
  field,
}: RequiredTextParams,): string {
  /**
   Value of the column.
   */
  const { [field]: value, } = row;
  if ((typeof value) !== 'string') {
    throw new TypeError(`clients row has no string ${field}`,);
  }
  return value;
}

/**
 Parameters for {@link nullishText}.
 */
type NullishTextParams = {
  /**
   Row as the database returned it.
   */
  readonly row: Record<string, unknown>;
  /**
   Nullable column to read.
   */
  readonly field: string;
};

/**
 Read a nullable text column.

 @param row - row as the database returned it

 @param field - nullable column to read

 @returns the column's text, or `null` for a SQL NULL

 @throws {@link TypeError} when the value is neither text nor NULL
 */
// oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- mirrors the nullable SQL column this reads
function nullishText({
  row,
  field,
}: NullishTextParams,): string | null {
  /**
   Value of the column.
   */
  const { [field]: value, } = row;
  if (value === null) {
    return null;
  }
  if ((typeof value) !== 'string') {
    throw new TypeError(`clients row has a ${field} that is neither text nor null`,);
  }
  return value;
}

/**
 Parameters for {@link sqlStringLiteral}.
 */
type SqlStringLiteralParams = {
  /**
   Text to render as a SQL string literal.
   */
  readonly value: string;
};

/**
 Render text as a SQL string literal.

 A single quote is the only character that can end the literal early, and SQLite reads a
 doubled one as the quote itself, so doubling it is the whole escape.

 @param value - text to render

 @returns the text in single quotes, with every quote doubled

 @example
 ```ts
 sqlStringLiteral({ value: "Ana's laptop" }); // "'Ana''s laptop'"
 ```
 */
export function sqlStringLiteral({ value, }: SqlStringLiteralParams,): string {
  return `'${value.replaceAll("'", "''",)}'`;
}

/**
 Row {@link insertClientStatement} writes, without the token.
 */
export type ClientRowWrite = {
  /**
   Client id the Basic user name carries.
   */
  readonly id: string;
  /**
   Operator's label for the machine.
   */
  readonly label: string;
  /**
   Scope, `write` for every machine this package adds.
   */
  readonly scope: string;
  /**
   Lowercase hex SHA-256 of the client's token.
   */
  readonly hash: string;
  /**
   ISO 8601 moment the row is written.
   */
  readonly created: string;
  /**
   ISO 8601 expiry, or `null` for a row that never expires.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- mirrors the nullable SQL column the table declares
  readonly expires: string | null;
};

/**
 Parameters for {@link insertClientStatement}.
 */
export type InsertClientStatementParams = {
  /**
   Row to write.
   */
  readonly row: ClientRowWrite;
};

/**
 Build the statement that adds one client row.

 It carries the token's hash and never the token, so the private file it is written to
 cannot leak a usable credential.

 @param row - row to write

 @returns one `INSERT` statement ending in a semicolon

 @example
 ```ts
 insertClientStatement({ row });
 ```
 */
export function insertClientStatement({ row, }: InsertClientStatementParams,): string {
  return [
    'INSERT INTO clients (id, label, scope, hash, created, expires, revoked) VALUES (',
    sqlStringLiteral({ value: row.id, },),
    ', ',
    sqlStringLiteral({ value: row.label, },),
    ', ',
    sqlStringLiteral({ value: row.scope, },),
    ', ',
    sqlStringLiteral({ value: row.hash, },),
    ', ',
    sqlStringLiteral({ value: row.created, },),
    ', ',
    row.expires === null ? 'NULL' : sqlStringLiteral({ value: row.expires, },),
    ', NULL);',
  ].join('',);
}

/**
 Parameters for {@link revokeClientStatement}.
 */
export type RevokeClientStatementParams = {
  /**
   Id of the client to revoke.
   */
  readonly id: string;
  /**
   ISO 8601 moment of the revocation.
   */
  readonly revoked: string;
};

/**
 Build the statement that revokes one client row.

 Revoking writes a timestamp rather than deleting the row, so an operator can still read
 when a machine lost its way in and what it was called.

 @param id - id of the client to revoke

 @param revoked - ISO 8601 moment of the revocation

 @returns one `UPDATE` statement ending in a semicolon

 @example
 ```ts
 revokeClientStatement({ id: 'this-machine-a3f19c4d', revoked });
 ```
 */
export function revokeClientStatement({
  id,
  revoked,
}: RevokeClientStatementParams,): string {
  return `UPDATE clients SET revoked = ${sqlStringLiteral({ value: revoked, },)} WHERE id = ${sqlStringLiteral({ value: id, },)};`;
}
