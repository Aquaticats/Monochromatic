/**
 Tests for the fingerprinting name and digest primitives.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  insertHash,
  isFingerprintedName,
  isZstdFingerprintedName,
  sha256Buffer,
} from '../../dist/final/node/index.mjs';

/**
 Hash long enough to exercise the truncation.
 */
const LONG_HASH = 'a1b2c3d4ef9876543210';

/**
 Hash shorter than the inserted prefix length.
 */
const SHORT_HASH = 'abc';

/**
 SHA-256 of an empty buffer, a fixed value defined by the algorithm.
 */
const EMPTY_SHA256 = 'e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855';

/**
 Cases for recognising a previously fingerprinted basename, paired with the
 answer the old patterns gave each.
 */
const FINGERPRINTED_NAME_CASES = [
  {
    name: 'styles.a1b2c3d4ef.css',
    expected: true,
    reason: 'an ordinary fingerprinted asset',
  },
  {
    name: 'archive.tar.a1b2c3d4ef.gz',
    expected: true,
    reason: 'a compound original extension',
  },
  {
    name: '.a1b2c3d4ef.css',
    expected: true,
    reason: 'an empty stem before the hash',
  },
  {
    name: 'styles.a1b2c3d4ef.é',
    expected: true,
    reason: 'an extension outside ASCII',
  },
  {
    name: 'styles.a1b2c3d4ef.css\n',
    expected: true,
    reason: 'a line terminator inside the extension',
  },
  {
    name: 'favicon.a1b2c3d4ef',
    expected: false,
    reason: 'no extension after the hash, which insertHash writes for an extensionless name',
  },
  {
    name: 'styles.a1b2c3d4e.css',
    expected: false,
    reason: 'nine hex characters',
  },
  {
    name: 'styles.a1b2c3d4efg.css',
    expected: false,
    reason: 'ten hex characters followed by a letter',
  },
  {
    name: 'styles.A1B2C3D4EF.css',
    expected: false,
    reason: 'uppercase hex characters',
  },
  {
    name: 'styles.a1b2c3d4ef.',
    expected: false,
    reason: 'an empty extension',
  },
  {
    name: 'styles.a1b2c3d4ef..css',
    expected: false,
    reason: 'a dot inside the extension',
  },
  {
    name: 'styles.a1b2c3d4ef.ts.zst',
    expected: false,
    reason: 'plain compression after an extension, without the hash before it',
  },
  {
    name: '',
    expected: false,
    reason: 'empty text',
  },
  {
    name: '.hidden',
    expected: false,
    reason: 'a dotfile with no dot before its extension',
  },
] as const;

/**
 Cases for recognising a previously fingerprinted basename carrying zstd
 compression, paired with the answer the old patterns gave each.
 */
const ZSTD_FINGERPRINTED_NAME_CASES = [
  {
    name: 'styles.a1b2c3d4ef.css.zst',
    expected: true,
    reason: 'a fingerprinted asset compressed with zstd',
  },
  {
    name: '.a1b2c3d4ef.ts.zst',
    expected: true,
    reason: 'an empty stem before the compressed fingerprinted name',
  },
  {
    name: 'favicon.a1b2c3d4ef',
    expected: false,
    reason: 'no compression suffix',
  },
  {
    name: 'styles.a1b2c3d4ef.css.ZST',
    expected: false,
    reason: 'uppercase compression suffix',
  },
  {
    name: 'styles.a1b2c3d4ef.css.zst\n',
    expected: false,
    reason: 'a line terminator after the compression suffix',
  },
  {
    name: 'styles.a1b2c3d4ef.css.zst.zst',
    expected: false,
    reason: 'compressed twice, leaving the hash outside the last extension',
  },
  {
    name: 'styles.a1b2c3d4ef..zst',
    expected: false,
    reason: 'an empty extension before the compression suffix',
  },
  {
    name: '',
    expected: false,
    reason: 'empty text',
  },
] as const;

/**
 Cases for hash insertion, each pairing an input name with its expected output.
 */
const INSERT_HASH_CASES = [
  {
    name: 'styles.css',
    hash: LONG_HASH,
    expected: 'styles.a1b2c3d4ef.css',
    reason: 'one extension',
  },
  {
    name: 'archive.tar.gz',
    hash: LONG_HASH,
    expected: 'archive.tar.a1b2c3d4ef.gz',
    reason: 'a compound extension, where only the last part is kept',
  },
  {
    name: 'favicon',
    hash: LONG_HASH,
    expected: 'favicon.a1b2c3d4ef',
    reason: 'no extension at all',
  },
  {
    name: 'styles.css',
    hash: SHORT_HASH,
    expected: 'styles.abc.css',
    reason: 'a hash shorter than the inserted prefix',
  },
  {
    name: '.hidden',
    hash: LONG_HASH,
    expected: '.a1b2c3d4ef.hidden',
    reason: 'a dotfile, where the leading dot is read as the extension',
  },
] as const;

await describe({
  name: '',
  children: [
    describe({
      name: insertHash.name,
      children: INSERT_HASH_CASES.map(function insertCase({ name, hash, expected, reason, },) {
        return it({
          name: `inserts the hash for ${name} (${reason})`,
          fn: async function insertsHash(): Promise<void> {
            expect(insertHash({
              name,
              hash,
            },),).toBe(expected,);
          },
        },);
      },),
    },),
    describe({
      name: isFingerprintedName.name,
      children: FINGERPRINTED_NAME_CASES.map(function fingerprintCase({ name, expected, reason, },) {
        return it({
          name: `returns ${String(expected,)} for ${JSON.stringify(name,)} (${reason})`,
          fn: async function checksFingerprintedName(): Promise<void> {
            expect(isFingerprintedName({ name, },),).toBe(expected,);
          },
        },);
      },),
    },),
    describe({
      name: isZstdFingerprintedName.name,
      children: ZSTD_FINGERPRINTED_NAME_CASES.map(function zstdCase({ name, expected, reason, },) {
        return it({
          name: `returns ${String(expected,)} for ${JSON.stringify(name,)} (${reason})`,
          fn: async function checksZstdFingerprintedName(): Promise<void> {
            expect(isZstdFingerprintedName({ name, },),).toBe(expected,);
          },
        },);
      },),
    },),
    describe({
      name: sha256Buffer.name,
      children: [
        it({
          name: 'digests an empty buffer',
          fn: async function digestsEmptyBuffer(): Promise<void> {
            /**
             Digest of zero bytes of input.
             */
            const digest = sha256Buffer(Buffer.alloc(0,),);

            expect(digest,).toBe(EMPTY_SHA256,);
          },
        },),
        it({
          name: 'digests distinct buffers to distinct hashes',
          fn: async function digestsDistinctBuffers(): Promise<void> {
            /**
             Digest of a single `a` byte.
             */
            const first = sha256Buffer(Buffer.from('a',),);
            /**
             Digest of a single `b` byte.
             */
            const second = sha256Buffer(Buffer.from('b',),);

            expect(first,).not.toBe(second,);
          },
        },),
      ],
    },),
  ],
},);
