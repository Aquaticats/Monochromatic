/**
 Filename and digest primitives shared by the fingerprinting post-process.
 
 Split out of `postprocess.ts` to keep that orchestrator under the
 max-lines budget; these helpers carry no pipeline state.
 */
import { createHash, } from 'node:crypto';

/**
 Number of hex characters to use from the SHA-256 digest.
 */
const HASH_LENGTH = 10;

/**
 Suffix of a fingerprinted asset compressed with zstd.
 */
const ZSTD_SUFFIX = '.zst';

/**
 Tests one character for one of the lowercase ASCII hexadecimal digits.
 
 @param character - character to test
 
 @returns whether the character is `0` through `9` or `a` through `f`
 */
function isLowercaseHexDigit(character: string,): boolean {
  return ((character >= '0') && (character <= '9'))
    || ((character >= 'a') && (character <= 'f'));
}

/**
 Computes a SHA-256 hex digest of a Buffer.
 
 @param input - binary data to hash
 
 @returns hex-encoded SHA-256 digest
 
 @example
 ```ts
 const hash = sha256Buffer(await readFile('image.avif'));
 ```
 */
export function sha256Buffer(input: Buffer,): string {
  return createHash('sha256',)
    .update(input,)
    .digest('hex',);
}

/**
 Inserts a content hash before the file extension.
 
 @param name - original filename (basename only, no directory)
 
 @param hash - full hex hash (sliced to HASH_LENGTH internally)
 
 @returns filename with hash inserted before the last extension
 
 @example
 ```ts
 insertHash({ name: 'styles.css', hash: 'a1b2c3d4ef9876543210' });
 // → 'styles.a1b2c3d4ef.css'
 ```
 */
export function insertHash(
  {
    name,
    hash,
  }: {
    readonly name: string;
    readonly hash: string;
  },
): string {
  /**
   Position of the final dot; `-1` indicates the file has no extension.
   */
  const lastDot = name.lastIndexOf('.',);
  if (lastDot === (-1)) {
    return `${name}.${
      hash.slice(
        0,
        HASH_LENGTH,
      )
    }`;
  }
  /**
   Filename portion before the extension; used as the prefix for the hashed name.
   */
  const stem = name.slice(
    0,
    lastDot,
  );
  /**
   Extension portion including the leading dot; appended after the hash.
   */
  const ext = name.slice(lastDot,);
  return `${stem}.${
    hash.slice(
      0,
      HASH_LENGTH,
    )
  }${ext}`;
}

/**
 Recognises a basename the fingerprinter wrote earlier: a dot, `HASH_LENGTH`
 lowercase hex digits, a dot, and a non-empty extension without another dot.
 The matcher reads the same `HASH_LENGTH` the fingerprinter inserts, and an
 extensionless fingerprinted name (`name.<hash>`) does not match, exactly as
 the original anchored pattern did not.
 
 @param name - basename to inspect
 
 @returns whether the basename carries the earlier fingerprint shape
 
 @example
 ```ts
 isFingerprintedName({ name: 'styles.a1b2c3d4ef.css' }); // true
 isFingerprintedName({ name: 'favicon.a1b2c3d4ef' }); // false
 ```
 */
export function isFingerprintedName({ name, }: { readonly name: string; },): boolean {
  /**
   Position of the last dot, which separates the extension.
   */
  const extensionDot = name.lastIndexOf('.',);
  if ((extensionDot <= 0) || ((extensionDot + 1) === name.length))
    return false;
  /**
   Position of the dot before the hash, or -1 when there is none before the extension.
   */
  const hashDot = name.lastIndexOf(
    '.',
    extensionDot - 1,
  );
  if (hashDot === (-1))
    return false;
  /**
   Number of characters between the hash dot and the extension dot.
   */
  const hashLength = extensionDot
    - hashDot
    - 1;
  if (hashLength !== HASH_LENGTH)
    return false;
  for (let index = hashDot + 1; index < extensionDot; index += 1) {
    if (!isLowercaseHexDigit(name.charAt(index,),))
      return false;
  }
  return true;
}

/**
 Recognises a zstd-compressed basename the fingerprinter wrote earlier, a
 fingerprinted name followed by `.zst`.
 
 @param name - basename to inspect
 
 @returns whether the basename is a compressed earlier fingerprint
 
 @example
 ```ts
 isZstdFingerprintedName({ name: 'styles.a1b2c3d4ef.css.zst' }); // true
 isZstdFingerprintedName({ name: 'styles.a1b2c3d4ef.css' }); // false
 ```
 */
export function isZstdFingerprintedName({ name, }: { readonly name: string; },): boolean {
  if (!name.endsWith(ZSTD_SUFFIX,))
    return false;
  return isFingerprintedName({
    name: name.slice(
      0,
      -ZSTD_SUFFIX.length,
    ),
  },);
}
