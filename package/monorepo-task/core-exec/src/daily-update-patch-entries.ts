/**
 Reads the exact-version patch entries of `pnpm-workspace.yaml` before the dependency update runs.

 A patch keyed to one exact version would make `pnpm update --recursive --no-save` refuse the whole update with
 `ERR_PNPM_UNUSED_PATCH` once pnpm resolves a newer version, so these entries name the packages a hold must keep at
 their patched versions for this run.

 @module
 */

import { splitLine, } from './daily-update-catalog-hold-line.ts';

//region Constants

/**
 Top-level key of `pnpm-workspace.yaml` that lists exact-version patches.
 */
const PATCHED_KEY = 'patchedDependencies';

/**
 Separator between a package name and its version in a patch key.
 */
const VERSION_SEPARATOR = '@';

/**
 Number of numeric parts in a version core.
 */
const CORE_PARTS = 3;

/**
 Characters allowed in a prerelease or build identifier after the letters and digits.
 */
const VERSION_IDENTIFIER_EXTRA = '.-';

//endregion Constants

//region Types

/**
 One exact-version patch entry of `pnpm-workspace.yaml`.
 */
export type PatchedPackage = {
  /**
   The package name before the version in the patch key.
   */
  readonly name: string;
  /**
   The exact version the patch key names, which the package is held at.
   */
  readonly version: string;
  /**
   The patch key as written, `name@version`.
   */
  readonly patchKey: string;
  /**
   The patch file path the entry points at.
   */
  readonly patchPath: string;
};

//endregion Types

//region Reading one version

/**
 Whether one character is an ASCII digit.

 @param character - character to test

 @returns true for `0` to `9`
 */
function isDigit(character: string,): boolean {
  return (character >= '0') && (character <= '9');
}

/**
 Whether one character can stand in a prerelease or build identifier.

 @param character - character to test

 @returns true for a letter, digit, dot or hyphen
 */
function isIdentifierCharacter(character: string,): boolean {
  return ((character >= 'a') && (character <= 'z'))
    || ((character >= 'A') && (character <= 'Z'))
    || isDigit(character,)
    || VERSION_IDENTIFIER_EXTRA.includes(character,);
}

/**
 Whether a run of characters is a non-empty identifier of the allowed characters.

 @param text - text to test

 @returns true when it is non-empty and every character is allowed
 */
function isIdentifier(text: string,): boolean {
  if (text === '')
    return false;
  return text.split('',)
    .every(isIdentifierCharacter,);
}

/**
 Whether a core numeral is a non-empty run of digits.

 @param part - one dot-separated part

 @returns true for digits only
 */
function isNumberPart(part: string,): boolean {
  if (part === '')
    return false;
  return part.split('',)
    .every(isDigit,);
}

/**
 Whether a version is one exact semantic version rather than a range or tag.

 @param version - version text after the patch key's `@`

 @returns true for `major.minor.patch` with optional prerelease and build metadata
 */
function isExactVersion(version: string,): boolean {
  if (version === '')
    return false;
  /**
   The part before build metadata.
   */
  const beforeBuild = version.split('+',)[0] ?? '';
  /**
   Position of the prerelease separator.
   */
  const dash = beforeBuild.indexOf('-',);
  /**
   The numeric core.
   */
  const core = dash === (-1) ? beforeBuild : beforeBuild.slice(
    0,
    dash,
  );
  /**
   The prerelease text, empty when none is present.
   */
  const prerelease = dash === (-1) ? '' : beforeBuild.slice(dash + 1,);
  /**
   The core's numeric parts.
   */
  const parts = core.split('.',);
  if ((parts.length !== CORE_PARTS) || (!parts.every(isNumberPart,)))
    return false;
  if ((dash !== (-1)) && (!isIdentifier(prerelease,)))
    return false;
  /**
   The build metadata, empty when no `+` is present.
   */
  const plus = version.indexOf('+',);
  if (plus !== (-1)) {
    /**
     The build metadata after the plus.
     */
    const build = version.slice(plus + 1,);
    if (!isIdentifier(build,))
      return false;
  }
  return true;
}

//endregion Reading one version

//region Reading the workspace

/**
 The exact-version patch entries of `pnpm-workspace.yaml`.

 @param workspaceText - whole workspace file

 @returns entries in the order the file writes them

 @example
 ```ts
 const patches = patchEntriesOf({ workspaceText: "patchedDependencies:\n  'a@1.0.0': patches/a.patch\n", });
 ```
 */
export function patchEntriesOf({ workspaceText }: { readonly workspaceText: string; },): readonly PatchedPackage[] {
  /**
   Entries found so far.
   */
  const found: PatchedPackage[] = [];
  /**
   Whether the walk is inside the `patchedDependencies` block, and its entry indentation.
   */
  const state = {
    inside: false,
    entryIndent: -1,
  };
  for (const line of workspaceText.split('\n',)) {
    /**
     The line's indentation, key and value columns.
     */
    const split = splitLine(line,);
    if ((split.indent === 0) && (split.key !== '')) {
      state.inside = split.key === PATCHED_KEY;
      state.entryIndent = -1;
      continue;
    }
    if ((!state.inside) || (split.key === ''))
      continue;
    if (split.valueStart === (-1))
      continue;
    if (state.entryIndent === (-1))
      state.entryIndent = split.indent;
    if (split.indent !== state.entryIndent)
      continue;
    /**
     The patch key, `name@version`.
     */
    const patchKey = split.key;
    /**
     Position of the `@` before the exact version.
     */
    const separator = patchKey.lastIndexOf(VERSION_SEPARATOR,);
    if (separator <= 0)
      continue;
    /**
     The package name before the separator.
     */
    const name = patchKey.slice(
      0,
      separator,
    );
    /**
     The version after the separator.
     */
    const version = patchKey.slice(separator + 1,);
    if (!isExactVersion(version,))
      continue;
    found.push({
      name,
      version,
      patchKey,
      patchPath: line.slice(
        split.valueStart,
        split.valueEnd,
      ),
    },);
  }
  return found;
}

//endregion Reading the workspace
