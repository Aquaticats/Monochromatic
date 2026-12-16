/**
 Tests for write authorization: the shared secret while the change-over runs, the
 per-machine clients row that replaces it, and what the log says when a write is refused.

 @module
 */

import { createHash, } from 'node:crypto';

import {
  createLogger,
  type Logger,
  type LogRecord,
  type Sink,
  tagged,
} from '@monochromatic-dev/logger-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  authorized,
  type ClientRow,
  createMemoryClientsIndex,
  createMemoryObjectStore,
  type WorkerEnv,
  WRITE_SCOPE,
} from '@monochromatic-dev/config-lfs-r2-worker';

/**
 Logger shared by every case that asserts nothing about the log.
 */
const l = tagged({ tag: 'authorize.unit.test', },);

/**
 Shared upload secret configured on the env under test.
 */
const SECRET = 'se:cret';

/**
 Id of the client row under test.
 */
const CLIENT_ID = 'this-machine-a3f19c4d';

/**
 Token the client row under test is written for.
 */
const CLIENT_TOKEN = 'a1b2c3d4e5f6'.repeat(5,).slice(0, 64,);

/**
 A token that is not {@link CLIENT_TOKEN}.
 */
const OTHER_TOKEN = 'b'.repeat(64,);

/**
 Hash the client row stores, computed by Node rather than by the package.
 */
const CLIENT_HASH = createHash('sha256',)
  .update(CLIENT_TOKEN,)
  .digest('hex',);

/**
 A clients row that authorizes {@link CLIENT_TOKEN}; a case spreads it and changes the
 fields it is about.

 @returns the row
 */
function clientRow(): ClientRow {
  return {
    id: CLIENT_ID,
    label: 'this machine',
    scope: WRITE_SCOPE,
    hash: CLIENT_HASH,
    created: '2026-11-29T00:00:00Z',
    expires: null,
    revoked: null,
  };
}

/**
 Env for one case.

 @param secret - shared secret to configure; omit for none at all

 @param rows - client rows the table holds

 @param failure - error the clients query throws instead of answering

 @param withIndex - whether the clients database is bound

 @returns env under test
 */
function envFor({
  secret,
  rows = [],
  failure,
  withIndex = true,
}: {
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- an omitted secret is the absent Worker secret the change-over's last state has
  readonly secret?: string | undefined;
  readonly rows?: readonly ClientRow[];
  readonly failure?: Error;
  readonly withIndex?: boolean;
} = {},): WorkerEnv {
  return {
    BUCKET: createMemoryObjectStore(),
    ...secret === undefined ? {} : { LFS_WRITE_TOKEN: secret, },
    ...withIndex
      ? {
        INDEX: createMemoryClientsIndex({
          rows,
          ...failure === undefined ? {} : { failure, },
        },),
      }
      : {},
  };
}

/**
 Build a PUT request carrying the given `Authorization` header, or none.

 @param authorization - header value; omit for no header

 @returns request against a fixed URL
 */
function requestWith(authorization?: string,): Request {
  return new Request('https://lfs.test/put', {
    method: 'PUT',
    ...authorization === undefined ? {} : { headers: { Authorization: authorization, }, },
  },);
}

/**
 Basic credential for one user name and password.

 @param username - user name half

 @param password - password half

 @returns the header value
 */
function credential(username: string, password: string,): string {
  return `Basic ${btoa(`${username}:${password}`,)}`;
}

/**
 Authorize one request and report the answer.

 @param request - request under test

 @param env - env under test

 @param logger - logger to authorize with; defaults to the shared one

 @returns whether the write is authorized
 */
async function allowed({
  request,
  env,
  logger = l,
}: {
  readonly request: Request;
  readonly env: WorkerEnv;
  readonly logger?: Logger;
},): Promise<boolean> {
  return await authorized({
    request,
    env,
    l: logger,
  },);
}

/**
 A logger whose records the case can read.

 @returns logger and the records it has written so far
 */
function recordingLogger(): { readonly l: Logger; readonly records: LogRecord[]; } {
  /**
   Records written by the sink.
   */
  const records: LogRecord[] = [];
  /**
   Sink that keeps every record in memory.
   */
  const sink: Sink = {
    verify(): Promise<boolean> {
      return Promise.resolve(true,);
    },
    write(record: LogRecord,): Promise<void> {
      records.push(record,);
      return Promise.resolve();
    },
  };
  /**
   Root logger over that sink.
   */
  const { logger, } = createLogger({ sinks: [sink,], },);
  return {
    l: tagged({
      tag: 'authorize.unit.test',
      l: logger,
    },),
    records,
  };
}

/**
 Every message a logger has written, joined.

 @param records - records the sink kept

 @returns the messages, one per line
 */
function messagesOf(records: readonly LogRecord[],): string {
  return records.map(function toMessage(record: LogRecord,): string {
    return record.message;
  },)
    .join('\n',);
}

await describe({
  name: authorized.name,
  children: [
    //region The shared secret while it is still configured

    describe({
      name: 'both ways in stand',
      children: [
        it({
          name: 'accepts the shared secret as the Basic password with any user name',
          fn: async () => {
            expect(await allowed({
              request: requestWith(credential('lfs', SECRET,),),
              env: envFor({ secret: SECRET, },),
            },),).toBe(true,);
            expect(await allowed({
              request: requestWith(credential('anyone', SECRET,),),
              env: envFor({ secret: SECRET, },),
            },),).toBe(true,);
          },
        },),
        it({
          name: 'accepts a client token while the shared secret is still set',
          fn: async () => {
            expect(await allowed({
              request: requestWith(credential(CLIENT_ID, CLIENT_TOKEN,),),
              env: envFor({
                secret: SECRET,
                rows: [clientRow(),],
              },),
            },),).toBe(true,);
          },
        },),
        it({
          name: 'refuses a client token the row does not hold while the secret is set',
          fn: async () => {
            expect(await allowed({
              request: requestWith(credential(CLIENT_ID, OTHER_TOKEN,),),
              env: envFor({
                secret: SECRET,
                rows: [clientRow(),],
              },),
            },),).toBe(false,);
          },
        },),
      ],
    },),

    //endregion The shared secret while it is still configured

    //region After the shared secret is removed

    describe({
      name: 'the shared secret is gone',
      children: [
        it({
          name: 'accepts a client token and refuses the removed secret',
          fn: async () => {
            /**
             Env after `wrangler secret delete`, with this machine's row in place.
             */
            const env = envFor({ rows: [clientRow(),], },);
            expect(await allowed({
              request: requestWith(credential(CLIENT_ID, CLIENT_TOKEN,),),
              env,
            },),).toBe(true,);
            expect(await allowed({
              request: requestWith(credential('lfs', SECRET,),),
              env,
            },),).toBe(false,);
          },
        },),
        it({
          name: 'accepts a client token while the shared secret is blank, and refuses an empty password then',
          fn: async () => {
            /**
             Env whose secret was stored empty, as `wrangler secret put` does when its stdin yields nothing.
             */
            const env = envFor({
              secret: '',
              rows: [clientRow(),],
            },);
            expect(await allowed({
              request: requestWith(credential(CLIENT_ID, CLIENT_TOKEN,),),
              env,
            },),).toBe(true,);
            expect(await allowed({
              request: requestWith(credential('lfs', '',),),
              env,
            },),).toBe(false,);
            expect(await allowed({
              request: requestWith(credential(CLIENT_ID, '',),),
              env,
            },),).toBe(false,);
          },
        },),
        it({
          name: 'refuses a blank secret offered as the password',
          fn: async () => {
            /**
             Env whose secret was stored empty.
             */
            const env = envFor({
              secret: '',
              rows: [clientRow(),],
            },);
            expect(await allowed({
              request: requestWith(credential('lfs', ' ',),),
              env,
            },),).toBe(false,);
          },
        },),
        it({
          name: 'refuses a secret that holds only whitespace',
          fn: async () => {
            /**
             Env whose secret carries no credential characters.
             */
            const env = envFor({ secret: ' ', },);
            expect(await allowed({
              request: requestWith(credential('lfs', ' ',),),
              env,
            },),).toBe(false,);
          },
        },),
      ],
    },),

    //endregion After the shared secret is removed

    //region The four checks on a clients row

    describe({
      name: 'the checks a clients row makes',
      children: [
        it({
          name: 'refuses a revoked client',
          fn: async () => {
            expect(await allowed({
              request: requestWith(credential(CLIENT_ID, CLIENT_TOKEN,),),
              env: envFor({
                rows: [{ ...clientRow(), revoked: '2026-11-29T09:00:00Z', },],
              },),
            },),).toBe(false,);
          },
        },),
        it({
          name: 'refuses an expired client and accepts one that has not expired yet',
          fn: async () => {
            expect(await allowed({
              request: requestWith(credential(CLIENT_ID, CLIENT_TOKEN,),),
              env: envFor({ rows: [{ ...clientRow(), expires: '2000-01-01T00:00:00Z', },], },),
            },),).toBe(false,);
            expect(await allowed({
              request: requestWith(credential(CLIENT_ID, CLIENT_TOKEN,),),
              env: envFor({ rows: [{ ...clientRow(), expires: '2999-01-01T00:00:00Z', },], },),
            },),).toBe(true,);
          },
        },),
        it({
          name: 'refuses a client whose scope is not write',
          fn: async () => {
            expect(await allowed({
              request: requestWith(credential(CLIENT_ID, CLIENT_TOKEN,),),
              env: envFor({ rows: [{ ...clientRow(), scope: 'read', },], },),
            },),).toBe(false,);
          },
        },),
        it({
          name: 'refuses an unknown client id',
          fn: async () => {
            expect(await allowed({
              request: requestWith(credential('another-machine-91be77aa', CLIENT_TOKEN,),),
              env: envFor({ rows: [clientRow(),], },),
            },),).toBe(false,);
          },
        },),
        it({
          name: 'refuses a known client id with an empty password',
          fn: async () => {
            expect(await allowed({
              request: requestWith(credential(CLIENT_ID, '',),),
              env: envFor({ rows: [clientRow(),], },),
            },),).toBe(false,);
          },
        },),
        it({
          name: 'refuses a credential whose user name is empty',
          fn: async () => {
            expect(await allowed({
              request: requestWith(credential('', CLIENT_TOKEN,),),
              env: envFor({ rows: [clientRow(),], },),
            },),).toBe(false,);
          },
        },),
        it({
          name: 'refuses a client token when no clients database is bound',
          fn: async () => {
            expect(await allowed({
              request: requestWith(credential(CLIENT_ID, CLIENT_TOKEN,),),
              env: envFor({ withIndex: false, },),
            },),).toBe(false,);
          },
        },),
        it({
          name: 'refuses instead of throwing when the clients query fails',
          fn: async () => {
            expect(await allowed({
              request: requestWith(credential(CLIENT_ID, CLIENT_TOKEN,),),
              env: envFor({
                rows: [clientRow(),],
                failure: new Error('D1 is unreachable',),
              },),
            },),).toBe(false,);
          },
        },),
      ],
    },),

    //endregion The four checks on a clients row

    //region Credentials the request may or may not carry

    describe({
      name: 'the credential on the request',
      children: [
        it({
          name: 'refuses a request without an Authorization header',
          fn: async () => {
            expect(await allowed({
              request: requestWith(),
              env: envFor({ secret: SECRET, },),
            },),).toBe(false,);
          },
        },),
        it({
          name: 'refuses a non-Basic scheme',
          fn: async () => {
            expect(await allowed({
              request: requestWith(`Bearer ${SECRET}`,),
              env: envFor({ secret: SECRET, },),
            },),).toBe(false,);
          },
        },),
        it({
          name: 'refuses a credential that is not base64',
          fn: async () => {
            expect(await allowed({
              request: requestWith('Basic %%%',),
              env: envFor({ secret: SECRET, },),
            },),).toBe(false,);
          },
        },),
        it({
          name: 'refuses a wrong shared secret with no client row behind it',
          fn: async () => {
            expect(await allowed({
              request: requestWith(credential('lfs', 'wrong',),),
              env: envFor({ secret: SECRET, },),
            },),).toBe(false,);
          },
        },),
        it({
          name: 'splits on the first colon so a secret containing colons still matches',
          fn: async () => {
            expect(await allowed({
              request: requestWith(credential('u', SECRET,),),
              env: envFor({ secret: SECRET, },),
            },),).toBe(true,);
            expect(await allowed({
              request: requestWith(credential('u', 'se',),),
              env: envFor({ secret: SECRET, },),
            },),).toBe(false,);
          },
        },),
      ],
    },),

    //endregion Credentials the request may or may not carry

    //region What the log says

    describe({
      name: 'the log',
      children: [
        it({
          name: 'names the check that refused, which the caller is never told',
          fn: async () => {
            /**
             Cases whose row fails one check, with the word the log must carry.
             */
            const cases = [
              { name: 'revoked', word: 'revoked', row: { ...clientRow(), revoked: '2026-11-29T09:00:00Z', }, },
              { name: 'expired', word: 'expired', row: { ...clientRow(), expires: '2000-01-01T00:00:00Z', }, },
              { name: 'scope', word: 'scope', row: { ...clientRow(), scope: 'read', }, },
              { name: 'hash', word: 'hash', row: clientRow(), password: OTHER_TOKEN, },
            ] as const;
            await Promise.all(cases.map(async function runCase(oneCase) {
              /**
               Logger and records for this case.
               */
              const { l: logger, records, } = recordingLogger();
              /**
               Whether the write was authorized, which must be no for every case here.
               */
              const answer = await allowed({
                request: requestWith(credential(CLIENT_ID, 'password' in oneCase ? oneCase.password : CLIENT_TOKEN,),),
                env: envFor({ rows: [oneCase.row,], },),
                logger,
              },);
              await logger.flush();
              expect(answer,).toBe(false,);
              expect(messagesOf(records,),).toContain(oneCase.word,);
            },),);
          },
        },),
        it({
          name: 'names an unknown client id by that id',
          fn: async () => {
            /**
             Logger and records for this case.
             */
            const { l: logger, records, } = recordingLogger();
            await allowed({
              request: requestWith(credential('another-machine-91be77aa', CLIENT_TOKEN,),),
              env: envFor({ rows: [clientRow(),], },),
              logger,
            },);
            await logger.flush();
            expect(messagesOf(records,),).toContain('unknown client id another-machine-91be77aa',);
          },
        },),
        it({
          name: 'never carries a password or the shared secret, for a refusal or an acceptance',
          fn: async () => {
            /**
             Logger and records for this case.
             */
            const { l: logger, records, } = recordingLogger();
            /**
             Requests covering both ways in and every refusal this file produces.
             */
            const requests = [
              requestWith(credential(CLIENT_ID, CLIENT_TOKEN,),),
              requestWith(credential(CLIENT_ID, OTHER_TOKEN,),),
              requestWith(credential('lfs', SECRET,),),
              requestWith(credential('lfs', 'wrong',),),
              requestWith(credential(CLIENT_ID, '',),),
              requestWith(`Bearer ${CLIENT_TOKEN}`,),
              requestWith('Basic %%%',),
              requestWith(),
            ];
            /**
             Env holding both ways in.
             */
            const env = envFor({
              secret: SECRET,
              rows: [clientRow(), { ...clientRow(), id: 'revoked-one', revoked: '2026-11-29T09:00:00Z', },],
            },);
            await Promise.all(requests.map(async function ask(request: Request,) {
              return await allowed({
                request,
                env,
                logger,
              },);
            },),);
            await logger.flush();
            /**
             Everything the log wrote.
             */
            const logged = messagesOf(records,);
            expect(logged.length,).toBeGreaterThan(0,);
            for (const secret of [CLIENT_TOKEN, OTHER_TOKEN, SECRET, 'wrong', btoa(`${CLIENT_ID}:${CLIENT_TOKEN}`,),]) {
              expect(logged,).not.toContain(secret,);
            }
          },
        },),
        it({
          name: 'says which way in accepted the write',
          fn: async () => {
            /**
             Logger and records for the shared secret.
             */
            const shared = recordingLogger();
            await allowed({
              request: requestWith(credential('lfs', SECRET,),),
              env: envFor({ secret: SECRET, },),
              logger: shared.l,
            },);
            await shared.l.flush();
            expect(messagesOf(shared.records,),).toContain('shared upload secret was accepted',);
            /**
             Logger and records for a client token.
             */
            const perMachine = recordingLogger();
            await allowed({
              request: requestWith(credential(CLIENT_ID, CLIENT_TOKEN,),),
              env: envFor({ rows: [clientRow(),], },),
              logger: perMachine.l,
            },);
            await perMachine.l.flush();
            expect(messagesOf(perMachine.records,),).toContain(`client ${CLIENT_ID} authorized for ${WRITE_SCOPE}`,);
          },
        },),
      ],
    },),

    //endregion What the log says
  ],
},);
