/**
 Reads the lists and version numbers that cargo-about and the notice title need.
 
 @module
 */

import { newline, } from './format.ts';

/**
 Finds the opening bracket of a quoted string array assigned to `key`.
 
 @param aboutConfig - text of an `about.toml` file
 
 @param key - top-level key whose array is wanted
 
 @returns index of `[` in `aboutConfig`
 */
function arrayStartAfterKey({
  aboutConfig,
  key,
}: {
  readonly aboutConfig: string;
  readonly key: string;
}): number {
  /**
   Lines of the about.toml text.
   */
  const lines = aboutConfig.split(newline,);
  /**
   Index of the line holding the requested array.
   */
  const lineIndex = lines.findIndex(function holdsKey(line: string,): boolean {
    /**
     Line without leading whitespace, which a formatter may change.
     */
    const trimmed = line.trimStart();
    if (!trimmed.startsWith(key,)) return false;
    /**
     Character right after the key, which must be a separator or assignment.
     */
    const boundary = trimmed.charAt(key.length,);
    if ((boundary !== ' ') && (boundary !== '\t')
      && (boundary !== '=')) return false;
    /**
     Text after `key`, with whitespace before `=` and `[` removed.
     */
    const rest = trimmed.slice(key.length,)
      .trimStart();
    return rest.startsWith('=',)
      && rest.slice(1,)
        .trimStart()
        .startsWith('[',);
  },);
  if (lineIndex === (-1)) {
    throw new Error(`about.toml has no ${key} list`,);
  }
  /**
   Line holding the requested array.
   */
  const line = lines[lineIndex] ?? '';
  /**
   Line without leading whitespace.
   */
  const trimmed = line.trimStart();
  /**
   Number of characters before the array on that line in the whole file.
   */
  const byteOffset = lines.slice(
    0,
    lineIndex,
  )
    .reduce(
    function totalOfLengths(
      total: number,
      prior: string,
    ): number {
      return total + prior.length
        + newline.length;
    },
    0,
    );
  return byteOffset + (line.length - trimmed.length)
    + trimmed.indexOf('[',);
}

/**
 Reads every non-empty double-quoted value between two indexes.
 
 @param body - text between the array brackets
 
 @returns quoted values in source order
 */
function quotedValues(body: string,): string[] {
  /**
   Body split at double quotes: odd indexes are quoted values.
   */
  const pieces = body.split('"',);
  /**
   Quoted values found so far.
   */
  const values: string[] = [];
  for (let index = 0; index < pieces.length; index += 1) {
    if ((index % 2) === 1) {
      /**
       Text between this pair of quotes.
       */
      const piece = pieces[index] ?? '';
      if (piece.length > 0) values.push(piece,);
    }
  }
  return values;
}

/**
 Reads one quoted-string array from an `about.toml` text.
 
 @param aboutConfig - text of the crate's `about.toml`
 
 @param key - name of the array to read
 
 @returns values in declaration order
 
 @throws when the key, its closing bracket, or its values are missing
 */
function tomlStringArray({
  aboutConfig,
  key,
}: {
  readonly aboutConfig: string;
  readonly key: string;
}): string[] {
  /**
   Index of the array's opening bracket.
   */
  const arrayStart = arrayStartAfterKey({
    aboutConfig,
    key,
  },);
  /**
   Index of the array's closing bracket at or after its opening.
   */
  const arrayEnd = aboutConfig.indexOf(
    ']',
    arrayStart,
  );
  if (arrayEnd === (-1)) throw new Error(`about.toml ${key} list is not closed`,);
  /**
   Text between the brackets.
   */
  const body = aboutConfig.slice(
    arrayStart + 1,
    arrayEnd,
  );
  /**
   Quoted values found between the brackets.
   */
  const values = quotedValues(body,);
  if (values.length === 0) throw new Error(`about.toml ${key} list is empty`,);
  return values;
}

/**
 Reads the accepted-license list out of an `about.toml` text, in the order it declares.
 
 Only the `accepted = [...]` array counts: the `targets` array uses the same indentation and must not appear in
 the notice intro that names the accepted licenses (issue 3648).
 
 @param aboutConfig - text of the crate's `about.toml`
 
 @returns SPDX identifiers in the order cargo-about prefers them
 
 @throws when `about.toml` has no closed, non-empty accepted list
 
 @example
 ```ts
 const licenses = acceptedLicenses('accepted = ["MIT"]\n');
 ```
 */
export function acceptedLicenses(aboutConfig: string,): string[] {
  return tomlStringArray({
    aboutConfig,
    key: 'accepted',
  },);
}

/**
 Reads the target list cargo-about and cargo tree cover.
 
 @param aboutConfig - text of the crate's `about.toml`
 
 @returns Rust target triples in declaration order
 
 @throws when `about.toml` has no closed, non-empty targets list
 
 @example
 ```ts
 const targets = aboutTargets('targets = ["x86_64-unknown-linux-gnu"]\n');
 ```
 */
export function aboutTargets(aboutConfig: string,): string[] {
  return tomlStringArray({
    aboutConfig,
    key: 'targets',
  },);
}

/**
 Reads the `[package]` version from a `Cargo.toml` text.
 
 @param cargoToml - text of a crate's `Cargo.toml`
 
 @returns version string without quotes
 
 @throws when no `[package]` version line exists
 
 @example
 ```ts
 const version = versionFromCargoToml('[package]\nversion = "1.2.3"\n');
 ```
 */
export function versionFromCargoToml(cargoToml: string,): string {
  /**
   Lines of the manifest.
   */
  const lines = cargoToml.split(newline,);
  /**
   Index of the `[package]` table line.
   */
  const packageStart = lines.findIndex(function isPackageTable(line: string,): boolean {
    return line.trim() === '[package]';
  },);
  if (packageStart === (-1)) {
    throw new Error('No [package] version in Cargo.toml',);
  }
  /**
   Lines after the `[package]` line.
   */
  const afterPackage = lines.slice(packageStart + 1,);
  /**
   Index of the next table header after `[package]`.
   */
  const nextTable = afterPackage.findIndex(function isNextTable(line: string,): boolean {
    return line.trimStart()
      .startsWith('[',);
  },);
  /**
   Lines that belong to the `[package]` table.
   */
  const packageLines = nextTable === (-1) ? afterPackage : afterPackage.slice(
    0,
    nextTable,
  );
  /**
   Version text found in the package lines, or undefined.
   */
  const version = packageLines.map(function versionOfLine(line: string,): string {
    /**
     Line without surrounding whitespace.
     */
    const trimmed = line.trim();
    if (!trimmed.startsWith('version',)) return '';
    /**
     Text after the `version` key and its equals sign.
     */
    const afterKey = trimmed.slice('version'.length,)
      .trimStart();
    if (!afterKey.startsWith('=',)) return '';
    /**
     Text after the equals sign.
     */
    const afterEquals = afterKey.slice(1,)
      .trimStart();
    if (!afterEquals.startsWith('"',)) return '';
    /**
     Index of the closing quote of the version string.
     */
    const close = afterEquals.indexOf(
      '"',
      1,
    );
    return close > 1 ? afterEquals.slice(
      1,
      close,
    ) : '';
  },)
    .find(function nonEmptyVersion(value: string,): boolean {
      return value.length > 0;
    },);
  if (version === undefined) {
    throw new Error('No [package] version in Cargo.toml',);
  }
  return version;
}
