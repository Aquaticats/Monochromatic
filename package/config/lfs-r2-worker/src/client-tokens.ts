/**
 The credentials a pushing machine presents: how a client token becomes the hash the
 clients table stores, how a presented password is compared against it, and how the
 Basic credential git-lfs sends is read.

 A token is 256 bits of platform randomness, so the hash exists to keep the token out of
 the database and out of a backup of it, not to slow a guess down: an offline search for
 the preimage of a 256-bit random value is infeasible whatever the digest costs, and a
 deliberately slow key-derivation function would spend the 10 ms of CPU a Workers Free
 request has on every push. See `doc/troubleshooting/lfs-r2-worker-error-1102.md`.

 @module
 */

import type { ClientRow, } from './clients.ts';

/**
 Digest a stored hash is made with.

 SHA-256 is the only digest Cloudflare Workers documents for `crypto.subtle.digest`
 (`https://developers.cloudflare.com/workers/runtime-apis/web-crypto/`, read
 2026-11-29), and the same call exists in Node, so the tests exercise the deployed path.
 */
export const HASH_ALGORITHM: string = 'SHA-256';

/**
 Random bytes in a client token: 32 bytes, 256 bits, twice the 128 bits the design asks
 for, in the 64 hexadecimal characters the runbook's probes already use.
 */
export const TOKEN_BYTES: number = 32;

/**
 Hex characters in a client token.
 */
export const TOKEN_LENGTH: number = TOKEN_BYTES * 2;

/**
 Random bytes in the suffix that keeps two clients of the same label apart.
 */
export const ID_SUFFIX_BYTES: number = 4;

/**
 Longest label slug kept in a client id, so an id stays readable in a log line.
 */
export const ID_SLUG_MAX_LENGTH: number = 32;

/**
 The one scope a write may carry; reads stay anonymous.
 */
export const WRITE_SCOPE: string = 'write';

/**
 Prefix of the `Authorization` scheme the Worker accepts.
 */
export const BASIC_PREFIX: string = 'Basic ';

/**
 Outcome of reading a request's `Authorization` header.
 */
export type BasicCredentialResult =
  | {
    /**
     Discriminant: a Basic credential was decoded.
     */
    readonly kind: 'credential';
    /**
     User name half, which is a client id for the per-machine path.
     */
    readonly username: string;
    /**
     Password half, which is a client token.
     */
    readonly password: string;
  }
  | {
    /**
     Discriminant: no header was sent.
     */
    readonly kind: 'absent';
  }
  | {
    /**
     Discriminant: the header names a scheme other than Basic.
     */
    readonly kind: 'other-scheme';
  }
  | {
    /**
     Discriminant: the credential is not base64.
     */
    readonly kind: 'not-base64';
  };

/**
 Parameters for {@link parseBasicCredential}.
 */
export type ParseBasicCredentialParams = {
  /**
   Raw `Authorization` header, or `undefined` when the request carried none.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- a Request's header map answers null for an absent header, which the caller passes through
  readonly header: string | null;
};

/**
 Read the user name and password out of a Basic `Authorization` header.

 The split is at the first colon, because a token may itself contain colons. A credential
 with no colon yields an empty user name and the whole text as the password, which lets a
 caller that sends only a token still match the shared secret.

 @param header - raw `Authorization` header, or `null` when the request carried none

 @returns the decoded pair, or why there is none; no part of the header is echoed

 @example
 ```ts
 parseBasicCredential({ header: `Basic ${btoa('this-machine:s3cr3t')}` });
 // { kind: 'credential', username: 'this-machine', password: 's3cr3t' }
 ```
 */
export function parseBasicCredential({ header, }: ParseBasicCredentialParams,): BasicCredentialResult {
  if ((header === null) || (header === '')) {
    return { kind: 'absent', };
  }
  if (!header.startsWith(BASIC_PREFIX,)) {
    return { kind: 'other-scheme', };
  }
  /**
   Decoded `user:password` text, or a refusal when the encoding is not base64.
   */
  let decoded: string;
  try {
    decoded = atob(header.slice(BASIC_PREFIX.length,)
      .trim(),);
  }
  catch {
    return { kind: 'not-base64', };
  }
  /**
   Boundary between the user name and the password.
   */
  const separator = decoded.indexOf(':',);
  if (separator === (-1)) {
    return {
      kind: 'credential',
      username: '',
      password: decoded,
    };
  }
  return {
    kind: 'credential',
    username: decoded.slice(
      0,
      separator,
    ),
    password: decoded.slice(separator + 1,),
  };
}

/**
 Parameters for {@link constantTimeEqual}.
 */
export type ConstantTimeEqualParams = {
  /**
   One text to compare.
   */
  readonly left: string;
  /**
   Other text to compare.
   */
  readonly right: string;
};

/**
 Compare two credentials without letting the position of the first difference shorten
 the work.

 Every code unit of both texts is visited, so the run time follows the longer text's
 length alone, and no branch depends on a byte of either value. UTF-16 code units are
 compared, which covers the ASCII credentials this package handles.

 The read is the same shape the tests run: the Workers runtime offers
 `crypto.subtle.timingSafeEqual`, and using it would leave a second comparison path that
 Node, where the tests run, never exercises.

 @param left - one text to compare

 @param right - other text to compare

 @returns `true` when both texts are the same length and every code unit matches

 @example
 ```ts
 constantTimeEqual({ left: 'a3f1', right: 'a3f1' }) === true;
 ```
 */
export function constantTimeEqual({
  left,
  right,
}: ConstantTimeEqualParams,): boolean {
  if (left.length !== right.length) {
    return false;
  }
  /**
   Bitwise OR of every position's difference; zero means the texts match.
   */
  let difference = 0;
  for (let index = 0; index < left.length; index += 1) {
    difference |= left.charCodeAt(index,) ^ right.charCodeAt(index,);
  }
  return difference === 0;
}

/**
 Parameters for {@link hashClientToken}.
 */
export type HashClientTokenParams = {
  /**
   Token to hash.
   */
  readonly token: string;
};

/**
 Hash a client token into the value the clients table stores.

 @param token - token to hash

 @returns lowercase hexadecimal SHA-256 of the token's UTF-8 bytes

 @example
 ```ts
 await hashClientToken({ token: 's3cr3t' });
 // '…64 hex characters…'
 ```
 */
export async function hashClientToken({ token, }: HashClientTokenParams,): Promise<string> {
  /**
   Digest of the token's UTF-8 bytes.
   */
  const digest = await crypto.subtle.digest(
    HASH_ALGORITHM,
    new TextEncoder()
      .encode(token,),
  );
  return hexOf({
    bytes: new Uint8Array(digest,),
  },);
}

/**
 Parameters for {@link hexOf}.
 */
type HexOfParams = {
  /**
   Bytes to render as lowercase hexadecimal.
   */
  readonly bytes: Uint8Array;
};

/**
 Render bytes as lowercase hexadecimal.

 @param bytes - bytes to render

 @returns two hex characters per byte
 */
function hexOf({ bytes, }: HexOfParams,): string {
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
 Parameters for {@link randomHex}.
 */
type RandomHexParams = {
  /**
   Bytes of platform randomness to draw.
   */
  readonly bytes: number;
};

/**
 Draw platform randomness and render it as lowercase hexadecimal.

 @param bytes - bytes to draw

 @returns two hex characters per byte
 */
function randomHex({ bytes, }: RandomHexParams,): string {
  return hexOf({
    bytes: crypto.getRandomValues(new Uint8Array(bytes,),),
  },);
}

/**
 Generate a client token.

 @returns {@link TOKEN_LENGTH} lowercase hex characters, from the platform's CSPRNG

 @example
 ```ts
 generateClientToken().length === 64;
 ```
 */
export function generateClientToken(): string {
  return randomHex({ bytes: TOKEN_BYTES, },);
}

/**
 Generate the suffix that makes a client id unique.

 @returns eight lowercase hex characters

 @example
 ```ts
 generateIdSuffix().length === 8;
 ```
 */
export function generateIdSuffix(): string {
  return randomHex({ bytes: ID_SUFFIX_BYTES, },);
}

/**
 Parameters for {@link slugOfLabel}.
 */
export type SlugOfLabelParams = {
  /**
   Operator's label for the machine.
   */
  readonly label: string;
};

/**
 Reduce a label to the part of a client id that names the machine.

 Every run of characters outside `a-z`, `0-9` and `-` becomes one hyphen, leading and
 trailing hyphens are dropped, and the result is cut to
 {@link ID_SLUG_MAX_LENGTH} characters. A label with nothing left becomes `client`.

 @param label - operator's label for the machine

 @returns the slug, safe in a Basic user name and a log line

 @example
 ```ts
 slugOfLabel({ label: 'Work Laptop #1' }) === 'work-laptop-1';
 ```
 */
export function slugOfLabel({ label, }: SlugOfLabelParams,): string {
  /**
   Label folded to the characters a client id may carry.
   */
  const slug = label
    .toLowerCase()
    .replace(
      /[^a-z0-9]+/gu,
      '-',
    )
    .replace(
      /^-+|-+$/gu,
      '',
    )
    .slice(
      0,
      ID_SLUG_MAX_LENGTH,
    )
    .replace(
      /-+$/gu,
      '',
    );
  return slug === '' ? 'client' : slug;
}

/**
 Parameters for {@link clientIdFor}.
 */
export type ClientIdForParams = {
  /**
   Operator's label for the machine.
   */
  readonly label: string;
  /**
   Unique suffix, from {@link generateIdSuffix}.
   */
  readonly suffix: string;
};

/**
 Build the id a machine's credential file is written under and its row is keyed by.

 @param label - operator's label for the machine

 @param suffix - unique suffix, from {@link generateIdSuffix}

 @returns `<label slug>-<suffix>`, which fits a Basic user name and a log line

 @example
 ```ts
 clientIdFor({ label: 'Work Laptop #1', suffix: 'a3f19c4d' }) === 'work-laptop-1-a3f19c4d';
 ```
 */
export function clientIdFor({
  label,
  suffix,
}: ClientIdForParams,): string {
  return `${slugOfLabel({ label, },)}-${suffix}`;
}

/**
 Why a clients row does not authorize a write.
 */
export type ClientRowFailure = 'expired' | 'hash' | 'revoked' | 'scope';

/**
 What checking one clients row against a presented password found.
 */
export type ClientRowVerdict = {
  /**
   Whether every check passed.
   */
  readonly allowed: boolean;
  /**
   The checks that failed, in a fixed order so one refusal reads the same every time.
   */
  readonly failures: readonly ClientRowFailure[];
};

/**
 Parameters for {@link checkClientRow}.
 */
export type CheckClientRowParams = {
  /**
   Row the id selected.
   */
  readonly row: ClientRow;
  /**
   Password half of the request's Basic credential.
   */
  readonly password: string;
  /**
   Current time as milliseconds since the epoch, so a caller can pin it.
   */
  readonly nowMs: number;
};

/**
 Decide whether one clients row authorizes the presented password.

 The four checks are independent: the row must not be revoked, must not be past its
 expiry, must carry the `write` scope, and its hash must equal the digest of the
 password. The message never says which of them failed; the caller's log line does.

 @param row - row the id selected

 @param password - password half of the request's Basic credential

 @param nowMs - current time as milliseconds since the epoch

 @returns whether the row authorizes a write, and which checks failed when it does not

 @example
 ```ts
 await checkClientRow({ row, password: 's3cr3t', nowMs: Date.now() });
 ```
 */
export async function checkClientRow({
  row,
  password,
  nowMs,
}: CheckClientRowParams,): Promise<ClientRowVerdict> {
  /**
   Digest of the presented password, in the same form the table stores.
   */
  const presented = await hashClientToken({ token: password, },);
  /**
   Whether the presented password is the one this row was written for.
   */
  const hashMatches = constantTimeEqual({
    left: presented,
    right: row.hash,
  },);
  /**
   Expiry as a number, or NaN when the column does not hold a date.
   */
  const expiresAt = row.expires === null ? Number.NaN : Date.parse(row.expires,);
  /**
   Every check that failed, in the fixed order this function documents.
   */
  const failures: ClientRowFailure[] = [];
  if ((row.revoked !== null) && (row.revoked.trim() !== '')) {
    failures.push('revoked',);
  }
  if ((row.expires !== null) && (Number.isNaN(expiresAt,) || (expiresAt <= nowMs))) {
    failures.push('expired',);
  }
  if (row.scope !== WRITE_SCOPE) {
    failures.push('scope',);
  }
  if (!hashMatches) {
    failures.push('hash',);
  }
  return {
    allowed: failures.length === 0,
    failures,
  };
}
