// The crates an executable names through their registry source paths, read with a cursor scan instead of a regular
// expression.
// What: every `name version` pair that a `/registry/src/index.crates.io-<hash>/<name>-<version>/` path in a binary
// names, in the order the paths appear.
// Why: cargo stores an unpacked crate under the registry folder and its own directory name, so a binary that names a
// source path also names the crate that path belongs to. The bundle check uses that to confirm every crate whose source
// the executable names has a license text embedded with it.
// Tested in registry-crate-paths.test.ts.
import {
  isAsciiDigit,
  isLowercaseHexadecimalDigit
} from './scan-characters.ts';

/**
 The ASCII_ZERO value used by this script.
 */
const ASCII_ZERO = 0x30;
/**
 The ASCII_NINE value used by this script.
 */
const ASCII_NINE = 0x39;
/**
 The ASCII_UPPERCASE_A value used by this script.
 */
const ASCII_UPPERCASE_A = 0x41;
/**
 The ASCII_UPPERCASE_Z value used by this script.
 */
const ASCII_UPPERCASE_Z = 0x5A;
/**
 The ASCII_LOWERCASE_A value used by this script.
 */
const ASCII_LOWERCASE_A = 0x61;
/**
 The ASCII_LOWERCASE_Z value used by this script.
 */
const ASCII_LOWERCASE_Z = 0x7A;
/**
 The ASCII_PLUS_SIGN value used by this script.
 */
const ASCII_PLUS_SIGN = 0x2B;
/**
 The ASCII_HYPHEN_MINUS value used by this script.
 */
const ASCII_HYPHEN_MINUS = 0x2D;
/**
 The ASCII_FULL_STOP value used by this script.
 */
const ASCII_FULL_STOP = 0x2E;

/**
 The path segment every registry crate source sits below, hash folder included up to its separating hyphen.
 */
const REGISTRY_SOURCE_PREFIX = '/registry/src/index.crates.io-';

/**
 The character that separates a crate name from its version in the registry folder's directory name.
 */
const NAME_VERSION_SEPARATOR = '-';

/**
 Whether one character may appear in the `-`/`+` suffix a release carries.

 What: the name characters less `_`, which a crate name may hold and a release suffix may not.

 Why: a directory named `serde-1.0.219-_` must name nothing, so the suffix has to stop where the pattern's class
 stopped rather than swallow the underscore.

 @param character - one character of the text
 
 @returns whether the character is an ASCII letter, a digit, or one of `.`, `+`, `-`
 */
function isVersionSuffixCharacter(character: string): boolean {
  /**
   The code unit value.
   */
  const codeUnit = character.codePointAt(0) ?? Number.NaN;
  return ((codeUnit >= ASCII_ZERO) && (codeUnit <= ASCII_NINE))
    || ((codeUnit >= ASCII_UPPERCASE_A) && (codeUnit <= ASCII_UPPERCASE_Z))
    || ((codeUnit >= ASCII_LOWERCASE_A) && (codeUnit <= ASCII_LOWERCASE_Z))
    || (codeUnit === ASCII_PLUS_SIGN)
    || (codeUnit === ASCII_HYPHEN_MINUS)
    || (codeUnit === ASCII_FULL_STOP);
}

/**
 Whether one character may appear in a crate name.

 @param character - one character of the text
 
 @returns whether the character is an ASCII letter, a digit, or one of `.`, `+`, `-`, `_`
 */
function isNameCharacter(character: string): boolean {
  return isVersionSuffixCharacter(character) || (character === '_');
}

/**
 The end of the run of characters below `from` that `accepts` holds.

 @param text - text the run sits in
 
 @param from - first code unit of the run
 
 @param accepts - predicate one character answers
 
 @returns the index of the first code unit after the run, which is `from` when the run is empty
 */
function runEnd({
  text,
  from,
  accepts
}: {
  readonly text: string;
  readonly from: number;
  readonly accepts: (character: string) => boolean
}): number {
  /**
   The end value.
   */
  let end = from;
  while ((end < text.length) && accepts(text[end] ?? '')) end += 1;
  return end;
}

/**
 The end of a `major.minor.patch` release followed by its optional `-`/`+` suffix, or a negative number when `from` holds
 none.

 What: three non-empty digit runs separated by dots, then a maximal run of suffix characters when the next code unit is
 `-` or `+`. A failure after the first field cannot be repaired by a shorter field, because the character a field must
 be followed by is never one a field holds.

 @param text - text the release sits in
 
 @param from - first code unit of the release
 
 @returns the index of the first code unit after the release, or a negative number
 */
function releaseEnd({
  text,
  from
}: {
  readonly text: string;
  readonly from: number
}): number {
  /**
   The end value.
   */
  let end = runEnd({
    text,
    from,
    accepts: isAsciiDigit
  });
  if ((end === from) || (text[end] !== '.')) return -1;
  /**
   The minor start value.
   */
  const minorStart = end + 1;
  end = runEnd({
    text,
    from: minorStart,
    accepts: isAsciiDigit
  });
  if ((end === minorStart) || (text[end] !== '.')) return -1;
  /**
   The patch start value.
   */
  const patchStart = end + 1;
  end = runEnd({
    text,
    from: patchStart,
    accepts: isAsciiDigit
  });
  if (end === patchStart) return -1;
  /**
   The suffix value.
   */
  const suffix = text.codePointAt(end);
  if ((suffix === ASCII_PLUS_SIGN) || (suffix === ASCII_HYPHEN_MINUS)) end = runEnd({
    text,
    from: end + 1,
    accepts: isVersionSuffixCharacter
  });
  return end;
}

/**
 The crate one registry source path names, starting at its hash folder, or nothing when the text there names none.

 What: the hash folder is one or more lowercase hexadecimal digits and a `/`; the directory name after it is a crate name
 and a release divided by a hyphen. The name is the shortest one whose release reads and which a `/` closes, which is
 the split the lazy name in the pattern the scan replaced reached first.

 @param text - text one path sits in
 
 @param hashStart - first code unit of the hash folder's name
 
 @returns the crate and the index after the closing `/`, or nothing
 */
/**
 Sentinel returned when the text at the hash start names no crate.
 */
const NO_CRATE: unique symbol = Symbol('text names no registry crate');
/**
 The crateAt function.
 
 @param text - The text argument.
 
 @param hashStart - The hash start argument.
 
 @returns The crateAt result.
 */
function crateAt({
  text,
  hashStart
}: {
  readonly text: string;
  readonly hashStart: number
}): {
  readonly name: string;
  readonly version: string;
  readonly end: number
} | typeof NO_CRATE {
  /**
   The hash end value.
   */
  const hashEnd = runEnd({
    text,
    from: hashStart,
    accepts: isLowercaseHexadecimalDigit
  });
  if ((hashEnd === hashStart) || (text[hashEnd] !== '/')) return NO_CRATE;
  /**
   The directory start value.
   */
  const directoryStart = hashEnd + 1;
  if (!isNameCharacter(text[directoryStart] ?? '')) return NO_CRATE;
  for (let hyphen = directoryStart + 1; hyphen < text.length; hyphen += 1) {
    if (!isNameCharacter(text[hyphen] ?? '')) return NO_CRATE;
    if (text[hyphen] !== NAME_VERSION_SEPARATOR) continue;
    /**
     The version start value.
     */
    const versionStart = hyphen + 1;
    /**
     The version end value.
     */
    const versionEnd = releaseEnd({
      text,
      from: versionStart
    });
    if ((versionEnd < 0) || (text[versionEnd] !== '/')) continue;
    return {
      name: text.slice(
        directoryStart,
        hyphen
      ),
      version: text.slice(
        versionStart,
        versionEnd
      ),
      end: versionEnd + 1
    };
  }
  return NO_CRATE;
}

/**
 Every crate whose registry source path `text` holds, in the order the paths appear.

 What: one pass with a moving cursor: each path starts at the registry prefix, a failure resumes at the next code unit of
 the text, and a match resumes after the `/` that closes it, so nothing is rescanned.

 Why: a binary names the source of every crate it was built from, and the pattern this replaces found the same paths
 leftmost first.

 
 @returns the named crates, duplicates included, in the order they appear
 
 @param text - one code unit per byte, as `Buffer#toString('latin1')` reads a binary
 
 @internal
 */
export function registryCratesNamedIn(text: string): {
  readonly name: string;
  readonly version: string
}[] {
  /**
   The crates value.
   */
  const crates: {
    readonly name: string;
    readonly version: string
  }[] = [];
  /**
   The search value.
   */
  let search = 0;
  while (search < text.length) {
    /**
     The prefix start value.
     */
    const prefixStart = text.indexOf(
      REGISTRY_SOURCE_PREFIX,
      search
    );
    if (prefixStart === (-1)) break;
    /**
     The crate value.
     */
    const crate = crateAt({
      text,
      hashStart: prefixStart + REGISTRY_SOURCE_PREFIX.length
    });
    if (crate === NO_CRATE) {
      search = prefixStart + 1;
      continue;
    }
    crates.push({
      name: crate.name,
      version: crate.version
    });
    search = crate.end;
  }
  return crates;
}
