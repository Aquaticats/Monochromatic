/**
 Tests for the per-machine credentials: the Basic credential git-lfs sends, the token hash
 the clients table stores, and the four checks a row makes.

 The expected hash is computed with `node:crypto`, independently of the package, so a
 change to the Worker's digest shows up here instead of agreeing with itself.

 @module
 */

import { createHash, } from 'node:crypto';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  type ClientRow,
  checkClientRow,
  clientIdFor,
  type ClientRowFailure,
  constantTimeEqual,
  generateClientToken,
  generateIdSuffix,
  hashClientToken,
  ID_SLUG_MAX_LENGTH,
  parseBasicCredential,
  slugOfLabel,
  TOKEN_BYTES,
  TOKEN_LENGTH,
  WRITE_SCOPE,
} from '@monochromatic-dev/config-lfs-r2-worker';

/**
 A token as the tasks generate them: 64 lowercase hexadecimal characters.
 */
const TOKEN = 'c'.repeat(TOKEN_LENGTH,);

/**
 Another token, for the hashes that must differ.
 */
const OTHER_TOKEN = 'd'.repeat(TOKEN_LENGTH,);

/**
 Id of the client row under test.
 */
const CLIENT_ID = 'this-machine-a3f19c4d';

/**
 Whether every character of a text is a lowercase hexadecimal digit.

 @param text - text to check

 @returns `true` when the text is hex and not empty
 */
function isHex(text: string,): boolean {
  return (text.length > 0)
    && Array.from(text,)
      .every(function isHexDigit(character: string,): boolean {
        return '0123456789abcdef'.includes(character,);
      },);
}

/**
 Expected hash of a token, computed by Node rather than by the package.

 @param token - token to hash

 @returns lowercase hexadecimal SHA-256 of its UTF-8 bytes
 */
function nodeHashOf(token: string,): string {
  return createHash('sha256',)
    .update(token,)
    .digest('hex',);
}

/**
 A clients row that authorizes {@link TOKEN}; a case spreads it and changes the fields it
 is about.

 @returns the row
 */
function clientRow(): ClientRow {
  return {
    id: CLIENT_ID,
    label: 'this machine',
    scope: WRITE_SCOPE,
    hash: nodeHashOf(TOKEN,),
    created: '2026-11-29T00:00:00Z',
    expires: null,
    revoked: null,
  };
}

/**
 Current time every case compares against: 2026-11-29T12:00:00Z.
 */
const NOW_MS = Date.parse('2026-11-29T12:00:00Z',);

/**
 Check one row against one password at {@link NOW_MS}.

 @param row - row to check

 @param password - password presented by the client

 @returns the failures the row raised, in the order `checkClientRow` documents
 */
async function failuresOf({
  row,
  password = TOKEN,
}: {
  readonly row: ClientRow;
  readonly password?: string;
},): Promise<readonly ClientRowFailure[]> {
  /**
   What the checks found.
   */
  const verdict = await checkClientRow({
    row,
    password,
    nowMs: NOW_MS,
  },);
  return verdict.failures;
}

await describe({
  name: '',
  children: [
    describe({
      name: parseBasicCredential.name,
      children: [
        it({
          name: 'reports an absent header rather than an empty credential',
          fn: async () => {
            expect(parseBasicCredential({ header: null, },).kind,).toBe('absent',);
            expect(parseBasicCredential({ header: '', },).kind,).toBe('absent',);
          },
        },),
        it({
          name: 'refuses a scheme other than Basic without echoing it',
          fn: async () => {
            expect(parseBasicCredential({ header: `Bearer ${TOKEN}`, },),).toEqual({ kind: 'other-scheme', },);
          },
        },),
        it({
          name: 'refuses a credential that is not base64',
          fn: async () => {
            /**
             Outcome for a header whose credential is not base64.
             */
            const outcome = parseBasicCredential({ header: 'Basic %%%', },);
            expect(outcome.kind,).toBe('not-base64',);
            expect('reason' in outcome,).toBe(true,);
            expect('reason' in outcome ? outcome.reason : '',).toContain('InvalidCharacterError',);
          },
        },),
        it({
          name: 'splits the user name from the password at the first colon',
          fn: async () => {
            expect(parseBasicCredential({ header: `Basic ${btoa(`${CLIENT_ID}:${TOKEN}`,)}`, },),).toEqual({
              kind: 'credential',
              username: CLIENT_ID,
              password: TOKEN,
            },);
            expect(parseBasicCredential({ header: `Basic ${btoa('u:se:cret',)}`, },),).toEqual({
              kind: 'credential',
              username: 'u',
              password: 'se:cret',
            },);
          },
        },),
        it({
          name: 'reads a credential with no colon as a password with an empty user name',
          fn: async () => {
            expect(parseBasicCredential({ header: `Basic ${btoa(TOKEN,)}`, },),).toEqual({
              kind: 'credential',
              username: '',
              password: TOKEN,
            },);
          },
        },),
        it({
          name: 'keeps an empty password empty instead of filling it',
          fn: async () => {
            expect(parseBasicCredential({ header: `Basic ${btoa(`${CLIENT_ID}:`,)}`, },),).toEqual({
              kind: 'credential',
              username: CLIENT_ID,
              password: '',
            },);
          },
        },),
      ],
    },),
    describe({
      name: constantTimeEqual.name,
      children: [
        it({
          name: 'matches equal texts',
          fn: async () => {
            expect(constantTimeEqual({ left: TOKEN, right: TOKEN, },),).toBe(true,);
            expect(constantTimeEqual({ left: '', right: '', },),).toBe(true,);
          },
        },),
        it({
          name: 'refuses texts of equal length that differ anywhere',
          fn: async () => {
            /**
             Positions to change, so the first, a middle and the last code unit are each covered.
             */
            const positions = [0, Math.floor(TOKEN_LENGTH / 2,), TOKEN_LENGTH - 1,];
            for (const position of positions) {
              /**
               Token whose only difference sits at `position`.
               */
              const changed = `${TOKEN.slice(0, position,)}${TOKEN[position] === 'c' ? 'd' : 'c'}${TOKEN.slice(position + 1,)}`;
              expect(constantTimeEqual({ left: TOKEN, right: changed, },),).toBe(false,);
            }
          },
        },),
        it({
          name: 'refuses texts of different length',
          fn: async () => {
            expect(constantTimeEqual({ left: TOKEN, right: TOKEN.slice(0, (-1),), },),).toBe(false,);
            expect(constantTimeEqual({ left: TOKEN, right: `${TOKEN} `, },),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: hashClientToken.name,
      children: [
        it({
          name: 'is the SHA-256 hex Node computes for the same bytes',
          fn: async () => {
            expect(await hashClientToken({ token: TOKEN, },),).toBe(nodeHashOf(TOKEN,),);
            expect(await hashClientToken({ token: '', },),).toBe(nodeHashOf('',),);
          },
        },),
        it({
          name: 'hashes a token with characters outside ASCII the same way',
          fn: async () => {
            /**
             Token holding a multi-byte character, which a byte and a code-unit digest disagree on.
             */
            const unicodeToken = 'tökén-ü';
            expect(await hashClientToken({ token: unicodeToken, },),).toBe(nodeHashOf(unicodeToken,),);
          },
        },),
        it({
          name: 'renders the hash as the lowercase hex the table stores',
          fn: async () => {
            /**
             Digest of the fixture token.
             */
            const hash = await hashClientToken({ token: TOKEN, },);
            expect(isHex(hash,),).toBe(true,);
            expect(hash.length,).toBe(64,);
          },
        },),
        it({
          name: 'gives two tokens two hashes',
          fn: async () => {
            expect(await hashClientToken({ token: TOKEN, },),).not.toBe(await hashClientToken({ token: OTHER_TOKEN, },),);
          },
        },),
      ],
    },),
    describe({
      name: generateClientToken.name,
      children: [
        it({
          name: 'is 256 bits of hex, twice the 128 the design asks for',
          fn: async () => {
            /**
             One generated token.
             */
            const token = generateClientToken();
            expect(TOKEN_BYTES * 8,).toBeGreaterThanOrEqual(128,);
            expect(isHex(token,),).toBe(true,);
            expect(token.length,).toBe(TOKEN_LENGTH,);
          },
        },),
        it({
          name: 'draws a fresh token each call',
          fn: async () => {
            expect(generateClientToken(),).not.toBe(generateClientToken(),);
          },
        },),
      ],
    },),
    describe({
      name: slugOfLabel.name,
      children: [
        it({
          name: 'folds a label to the characters a client id may carry',
          fn: async () => {
            expect(slugOfLabel({ label: 'Work Laptop #1', },),).toBe('work-laptop-1',);
            expect(slugOfLabel({ label: '  spaced  out  ', },),).toBe('spaced-out',);
          },
        },),
        it({
          name: 'falls back to client when nothing is left',
          fn: async () => {
            expect(slugOfLabel({ label: '', },),).toBe('client',);
            expect(slugOfLabel({ label: '###', },),).toBe('client',);
            expect(slugOfLabel({ label: '中文字符', },),).toBe('client',);
          },
        },),
        it({
          name: 'cuts a long label without leaving a trailing hyphen',
          fn: async () => {
            /**
             Slug of a label long enough that the cut lands mid-word.
             */
            const slug = slugOfLabel({ label: `${'a'.repeat(ID_SLUG_MAX_LENGTH,)} tail`, },);
            expect(slug.length,).toBeLessThanOrEqual(ID_SLUG_MAX_LENGTH,);
            expect(slug.endsWith('-',),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: clientIdFor.name,
      children: [
        it({
          name: 'names the machine and keeps the suffix',
          fn: async () => {
            expect(clientIdFor({
              label: 'Work Laptop #1',
              suffix: 'a3f19c4d',
            },),).toBe('work-laptop-1-a3f19c4d',);
          },
        },),
        it({
          name: 'fits a Basic user name, which cannot carry a colon',
          fn: async () => {
            /**
             Id built from the worst label the slug has to survive.
             */
            const id = clientIdFor({
              label: 'a:b\nc',
              suffix: generateIdSuffix(),
            },);
            expect(id.includes(':',),).toBe(false,);
            expect(Array.from(id,)
              .every(function isIdCharacter(character: string,): boolean {
                return 'abcdefghijklmnopqrstuvwxyz0123456789-'.includes(character,);
              },),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: generateIdSuffix.name,
      children: [
        it({
          name: 'is eight hex characters',
          fn: async () => {
            expect(
              isHex(generateIdSuffix(),),
            ).toBe(true,);
            expect(generateIdSuffix().length,).toBe(8,);
          },
        },),
      ],
    },),
    describe({
      name: checkClientRow.name,
      children: [
        it({
          name: 'allows an unrevoked, unexpired write row whose hash matches',
          fn: async () => {
            expect(await failuresOf({ row: clientRow(), },),).toEqual([],);
          },
        },),
        it({
          name: 'allows a row whose revoked column holds only whitespace',
          fn: async () => {
            expect(await failuresOf({ row: { ...clientRow(), revoked: ' ', }, },),).toEqual([],);
          },
        },),
        it({
          name: 'allows a row that was never revoked and never expires',
          fn: async () => {
            expect(await failuresOf({ row: { ...clientRow(), expires: null, revoked: null, }, },),).toEqual([],);
          },
        },),
        it({
          name: 'refuses a revoked row',
          fn: async () => {
            expect(await failuresOf({ row: { ...clientRow(), revoked: '2026-11-29T01:00:00Z', }, },),).toEqual(['revoked',],);
          },
        },),
        it({
          name: 'refuses a row past its expiry and allows one before it',
          fn: async () => {
            expect(await failuresOf({ row: { ...clientRow(), expires: '2026-11-29T11:59:59Z', }, },),).toEqual(['expired',],);
            expect(await failuresOf({ row: { ...clientRow(), expires: '2026-11-29T12:00:01Z', }, },),).toEqual([],);
          },
        },),
        it({
          name: 'refuses a row whose expiry does not hold a date',
          fn: async () => {
            expect(await failuresOf({ row: { ...clientRow(), expires: 'the end of time', }, },),).toEqual(['expired',],);
          },
        },),
        it({
          name: 'refuses a row whose scope is not write',
          fn: async () => {
            expect(await failuresOf({ row: { ...clientRow(), scope: 'read', }, },),).toEqual(['scope',],);
          },
        },),
        it({
          name: 'refuses a password that hashes to another value',
          fn: async () => {
            expect(await failuresOf({ row: clientRow(), password: OTHER_TOKEN, },),).toEqual(['hash',],);
          },
        },),
        it({
          name: 'refuses an empty password against a row written for a token',
          fn: async () => {
            expect(await failuresOf({ row: clientRow(), password: '', },),).toEqual(['hash',],);
          },
        },),
        it({
          name: 'reports every failing check in one fixed order',
          fn: async () => {
            expect(await failuresOf({
              row: {
                ...clientRow(),
                scope: 'read',
                revoked: '2026-11-29T01:00:00Z',
                expires: '2026-11-29T11:00:00Z',
              },
              password: OTHER_TOKEN,
            },),).toEqual(['revoked', 'expired', 'scope', 'hash',],);
          },
        },),
      ],
    },),
  ],
},);
