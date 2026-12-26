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

import { constantTimeEqual, } from '@monochromatic-dev/config-r2-bucket-worker-support/ts';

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
  const digest = await crypto.subtle
    .digest(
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
   Label folded to the characters a client id may carry, each run of others collapsed to
   one hyphen and no hyphen at the start.
   */
  const folded = foldToIdCharacters({ label, },);
  /**
   Index of the last character that is not a collapsing hyphen, or `-1` when every
   character was one.
   */
  const lastSignificant = folded.findLastIndex(function isNotHyphen(character: string,): boolean {
    return character !== '-';
  },);
  /**
   Folded label without the hyphens a trailing run left.
   */
  const trimmed = folded.slice(
    0,
    lastSignificant + 1,
  )
    .join('',);
  /**
   Trimmed label cut to the length an id allows, which can cut at a hyphen.
   */
  const cut = trimmed.slice(
    0,
    ID_SLUG_MAX_LENGTH,
  );
  /**
   Cut label without the hyphen the cut may have left at its end.
   */
  const kept = cut.endsWith('-',)
    ? cut.slice(
      0,
      (-1),
    )
    : cut;
  return kept === '' ? 'client' : kept;
}

/**
 Characters a client id keeps from a label.
 */
const ID_CHARACTERS: string = 'abcdefghijklmnopqrstuvwxyz0123456789';

/**
 Parameters for {@link foldToIdCharacters}.
 */
type FoldToIdCharactersParams = {
  /**
   Operator's label for the machine.
   */
  readonly label: string;
};

/**
 Reduce a label to the characters a client id may carry.

 @param label - operator's label for the machine

 @returns one character per allowed character, and one hyphen per run of others
 */
function foldToIdCharacters({ label, }: FoldToIdCharactersParams,): readonly string[] {
  /**
   Folding under construction.
   */
  const folded: string[] = [];
  for (const character of label.toLowerCase()) {
    if (ID_CHARACTERS.includes(character,)) {
      folded.push(character,);
      continue;
    }
    if ((folded.length > 0) && (folded.at(-1) !== '-')) {
      folded.push('-',);
    }
  }
  return folded;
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
  if ((row.revoked !== null) && (row.revoked
    .trim()
    !== '')) {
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
