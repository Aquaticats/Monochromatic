/**
 Write authorization: git-lfs sends a machine's own token, or the shared secret that
 secret is replacing, as HTTP Basic auth.

 Two ways in stand side by side while the change-over runs. A password equal to the
 `LFS_WRITE_TOKEN` secret is accepted as the shared way in, and a Basic user name equal
 to a `clients` row's id with that row's token as the password is accepted as the
 per-machine way in. Once every machine holds a token, the shared secret is removed and
 only the second way stands. Reads are anonymous and are not authorized here.

 A refusal answers the same `401` whatever failed; the log line names the check, and no
 log line, error or response ever carries a password or the secret.

 @module
 */

import {
  type Logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import {
  type ClientLookup,
  findClient,
} from './clients.ts';
import {
  type BasicCredentialResult,
  checkClientRow,
  constantTimeEqual,
  parseBasicCredential,
} from './client-tokens.ts';
import type {
  IndexDatabase,
  WorkerEnv,
} from './store.ts';

/**
 Parameters for {@link sharedSecretDecision}.
 */
type SharedSecretDecisionParams = {
  /**
   Password half of the request's Basic credential.
   */
  readonly password: string;
  /**
   Configured shared secret; absent once the change-over completes.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- an unset Worker secret arrives as undefined, and this function's answer is what tells the two states apart
  readonly secret: string | undefined;
};

/**
 How the request stands against the shared secret.
 - `absent`: no secret is configured, so the per-machine path is the only one left.
 - `blank`: a secret was stored empty, which refuses that way in rather than matching
   an empty password.
 - `match`: the password is the secret.
 - `mismatch`: a secret is configured and the password is not it.
 */
export type SharedSecretDecision = 'absent' | 'blank' | 'match' | 'mismatch';

/**
 Compare the presented password against the configured shared secret.

 @param password - password half of the request's Basic credential

 @param secret - configured shared secret

 @returns how the request stands against the shared secret

 @example
 ```ts
 sharedSecretDecision({ password: 's3cr3t', secret: 's3cr3t' }) === 'match';
 ```
 */
function sharedSecretDecision({
  password,
  secret,
}: SharedSecretDecisionParams,): SharedSecretDecision {
  if (secret === undefined) {
    return 'absent';
  }
  if (secret.trim() === '') {
    return 'blank';
  }
  return constantTimeEqual({
    left: password,
    right: secret,
  },)
    ? 'match'
    : 'mismatch';
}

/**
 Parameters for {@link perMachineDecision}.
 */
type PerMachineDecisionParams = {
  /**
   Worker env carrying the clients database binding.
   */
  readonly env: WorkerEnv;
  /**
   User name half of the request's Basic credential, which is a client id.
   */
  readonly username: string;
  /**
   Password half of the request's Basic credential, which is the client's token.
   */
  readonly password: string;
  /**
   Logger for the per-machine decision.
   */
  readonly l: Logger;
};

/**
 Decide whether a client row authorizes the presented password.

 @param env - Worker env carrying the clients database binding

 @param username - user name half of the request's Basic credential

 @param password - password half of the request's Basic credential

 @param l - logger for the per-machine decision

 @returns `true` when a clients row authorizes a write with this password

 @example
 ```ts
 await perMachineDecision({ env, username: 'this-machine', password, l });
 ```
 */
async function perMachineDecision({
  env,
  username,
  password,
  l,
}: PerMachineDecisionParams,): Promise<boolean> {
  /**
   Logger tagged with this function's name.
   */
  const pl = tagged({
    tag: perMachineDecision.name,
    l,
  },);
  if (username === '') {
    pl.warn('the Basic user name is empty, so there is no client id to look up; refusing the write',);
    return false;
  }
  if (password === '') {
    pl.warn('the Basic password is empty; refusing the write',);
    return false;
  }
  /**
   Clients table binding; absent in tests and when the binding is removed.
   */
  const database = env.INDEX;
  if (database === undefined) {
    pl.error('INDEX is not bound, so the clients table cannot be read; refusing the write',);
    return false;
  }
  /**
   What the table answered for the id, or why it could not be asked.
   */
  const lookup = await clientLookup({
    database,
    id: username,
    l: pl,
  },);
  if (lookup.kind === 'unreadable') {
    return false;
  }
  if (lookup.kind === 'none') {
    pl.warn(`unknown client id ${username}; refusing the write`,);
    return false;
  }
  /**
   What the four checks of this row found.
   */
  const verdict = await checkClientRow({
    row: lookup.row,
    password,
    nowMs: Date.now(),
  },);
  if (!verdict.allowed) {
    pl.warn(`client ${lookup.row
      .id} refused: ${verdict.failures
        .join(', ',)}`,);
    return false;
  }
  pl.info(`client ${lookup.row
    .id} authorized for ${lookup.row
      .scope}`,);
  return true;
}

/**
 Parameters for {@link clientLookup}.
 */
type ClientLookupParams = {
  /**
   Clients table binding.
   */
  readonly database: IndexDatabase;
  /**
   Client id from the Basic user name.
   */
  readonly id: string;
  /**
   Logger for a failed query.
   */
  readonly l: Logger;
};

/**
 What the clients query found, or that it could not answer.

 `unreadable` is separate from `none` because a database that could not be asked must not
 read as an unknown client in the log.
 */
type ClientLookupOutcome =
  | ClientLookup
    | {
      /**
       Discriminant: the query threw, and the reason is logged.
       */
      readonly kind: 'unreadable';
    };

/**
 Ask the clients table for one id, turning a failed query into a logged refusal.

 @param database - clients table binding

 @param id - client id from the Basic user name

 @param l - logger for a failed query

 @returns the row, that there is none, or that the table could not be read

 @example
 ```ts
 await clientLookup({ database: env.INDEX, id: 'this-machine', l });
 ```
 */
async function clientLookup({
  database,
  id,
  l,
}: ClientLookupParams,): Promise<ClientLookupOutcome> {
  try {
    return await findClient({
      database,
      id,
    },);
  }
  catch (error) {
    l.error(`clients table lookup failed for ${id}: ${String(error,)}; refusing the write`,);
    return { kind: 'unreadable', };
  }
}

/**
 Parameters for {@link authorized}.
 */
export type AuthorizedParams = {
  /**
   Inbound request whose `Authorization` header is inspected.
   */
  readonly request: Request;
  /**
   Worker env carrying the clients database binding and the shared secret.
   */
  readonly env: WorkerEnv;
  /**
   Logger for the authorization decision.
   */
  readonly l: Logger;
};

/**
 Whether the request may write objects.

 The shared secret is tried first because it costs one comparison and no query; a
 machine token then costs one lookup by primary key and one digest, which the platform
 answers without counting the wait against the request's CPU time
 (`https://developers.cloudflare.com/workers/platform/limits/`, "CPU time", read
 2026-11-29).

 An absent or blank shared secret refuses only that way in: the per-machine path still
 decides, which is what lets the secret be removed before the Worker is redeployed
 without one.

 @param request - inbound request whose `Authorization` header is inspected

 @param env - Worker env carrying the clients database binding and the shared secret

 @param l - logger for the authorization decision

 @returns `true` when the caller may write objects

 @example
 ```ts
 await authorized({ request, env, l });
 ```
 */
export async function authorized({
  request,
  env,
  l,
}: AuthorizedParams,): Promise<boolean> {
  /**
   Logger tagged with this function's name.
   */
  const al = tagged({
    tag: authorized.name,
    l,
  },);
  /**
   The request's Basic credential, or why it carried none.
   */
  const credential: BasicCredentialResult = parseBasicCredential({
    header: request.headers
      .get('Authorization',),
  },);
  if (credential.kind !== 'credential') {
    al.warn(`refusing the write: ${describeMissingCredential({ kind: credential.kind, },)}`,);
    return false;
  }
  /**
   How the password stands against the shared secret.
   */
  const shared = sharedSecretDecision({
    password: credential.password,
    secret: env.LFS_WRITE_TOKEN,
  },);
  if (shared === 'match') {
    al.info('the shared upload secret was accepted; the clients table was not consulted',);
    return true;
  }
  if (shared === 'blank') {
    al.warn('LFS_WRITE_TOKEN is blank; refusing that way in',);
  }
  if (shared === 'mismatch') {
    al.debug('the password is not the shared upload secret; trying the clients table',);
  }
  return await perMachineDecision({
    env,
    username: credential.username,
    password: credential.password,
    l: al,
  },);
}

/**
 Parameters for {@link describeMissingCredential}.
 */
type DescribeMissingCredentialParams = {
  /**
   Why no Basic credential was decoded.
   */
  readonly kind: Exclude<BasicCredentialResult['kind'], 'credential'>;
};

/**
 Say why a request carried no Basic credential, naming nothing the caller sent.

 @param kind - why no Basic credential was decoded

 @returns a phrase for the log line

 @example
 ```ts
 describeMissingCredential({ kind: 'absent' }); // 'no Authorization header was sent'
 ```
 */
function describeMissingCredential({ kind, }: DescribeMissingCredentialParams,): string {
  if (kind === 'absent') {
    return 'no Authorization header was sent';
  }
  if (kind === 'other-scheme') {
    return 'the Authorization header does not carry the Basic scheme';
  }
  return 'the Basic credential is not valid base64';
}
