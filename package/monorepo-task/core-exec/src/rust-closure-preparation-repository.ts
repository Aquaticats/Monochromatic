/**
 What the preparation program reads from the checkout: a package's prerequisite manifest, the lock's Zig archive and
 Rust toolchain, and the pinned Helix revision the IDE build embeds.

 Every version, address and digest comes from these repository files, never from a value typed in this program.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { isNotFound, } from './chromapm-lock-fetch.ts';
import { hostLockPlatformId, } from './chromapm-lock-read.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region Prerequisite manifests

/**
 The prerequisites the preparation program acts on, read from one package's manifest.

 @example
 ```ts
 const needs = await readPreparationNeeds('/repo/package/ide/app',);
 ```
 */
export type PreparationNeeds = {
  /**
   Whether the build embeds `target/debug/runtime` and `target/crate-licenses.json`.
   */
  readonly ideRuntimeArtifacts: boolean;
  /**
   Whether `libghostty-vt-sys` reads the offline Ghostty source and Zig packages.
   */
  readonly ghosttyOfflineInputs: boolean;
  /**
   The Rust target the package's closure check compiles for, when it names one.
   */
  readonly rustTarget?: string;
};

/**
 Whether a parsed JSON value is a plain string-keyed object.

 @param value - value to check

 @returns true for a non-array object

 @example
 ```ts
 isRecord({}); // true
 ```
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object')
    && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Removes line comments, block comments and trailing commas from JSONC text while leaving quoted strings untouched.

 @param text - JSONC source

 @returns Plain JSON text

 @example
 ```ts
 stripJsonComments('{ // note\n  "a": true, }'); // '{ \n  "a": true }'
 ```
 */
export function stripJsonComments(text: string,): string {
  /**
   Output collected so far.
   */
  let result = '';
  /**
   Whether the scan is inside a quoted string.
   */
  let inString = false;
  /**
   Whether the previous character in a string was a backslash.
   */
  let escaped = false;
  /**
   Current character index.
   */
  let index = 0;
  while (index < text.length) {
    /**
     Current character.
     */
    const character = text[index] ?? '';
    /**
     Following character, or an empty string at the end.
     */
    const next = text[index + 1] ?? '';
    if (inString) {
      result += character;
      if (escaped) escaped = false;
      else if (character === '\\') escaped = true;
      else if (character === '"') inString = false;
      index += 1;
      continue;
    }
    if (character === '"') {
      inString = true;
      result += character;
      index += 1;
      continue;
    }
    if ((character === '/') && (next === '/')) {
      index += 2;
      while ((index < text.length) && ((text[index] ?? '') !== '\n')) index += 1;
      continue;
    }
    if ((character === '/') && (next === '*')) {
      index += 2;
      while (index < text.length) {
        /**
         Character at the scan position.
         */
        const blockCharacter = text[index] ?? '';
        /**
         Following character in the comment.
         */
        const blockNext = text[index + 1] ?? '';
        if ((blockCharacter === '*') && (blockNext === '/')) break;
        index += 1;
      }
      index += 2;
      continue;
    }
    result += character;
    index += 1;
  }
  /**
   Text with comments removed.
   */
  const withoutComments = result;
  /**
   Output with trailing commas before `}` or `]` removed.
   */
  let cleaned = '';
  /**
   Whether the cleanup scan is inside a quoted string.
   */
  let cleanInString = false;
  /**
   Whether the previous cleanup character was a backslash inside a string.
   */
  let cleanEscaped = false;
  /**
   Cleanup scan index.
   */
  let cleanIndex = 0;
  while (cleanIndex < withoutComments.length) {
    /**
     Current cleanup character.
     */
    const character = withoutComments[cleanIndex] ?? '';
    if (cleanInString) {
      cleaned += character;
      if (cleanEscaped) cleanEscaped = false;
      else if (character === '\\') cleanEscaped = true;
      else if (character === '"') cleanInString = false;
      cleanIndex += 1;
      continue;
    }
    if (character === '"') {
      cleanInString = true;
      cleaned += character;
      cleanIndex += 1;
      continue;
    }
    if (character === ',') {
      /**
       Next non-whitespace index after the comma.
       */
      let lookahead = cleanIndex + 1;
      while (lookahead < withoutComments.length) {
        /**
         Character at the lookahead position.
         */
        const nextCharacter = withoutComments[lookahead] ?? '';
        if (!' \t\r\n'.includes(nextCharacter,)) break;
        lookahead += 1;
      }
      /**
       Next non-whitespace character, or empty at the end.
       */
      const after = withoutComments[lookahead] ?? '';
      if ((after === '}') || (after === ']')) {
        cleanIndex += 1;
        continue;
      }
    }
    cleaned += character;
    cleanIndex += 1;
  }
  return cleaned;
}

/**
 Reads a text file, answering absence when it does not exist and rethrowing other failures.

 @param path - File path to read

 @returns The text when present, or nothing when absent

 @example
 ```ts
 const read = await readTextIfPresent('/repo/chromapm.lock.json');
 ```
 */
async function readTextIfPresent(path: string,): Promise<Absence<string>> {
  try {
    return present(await readFile(
      path,
      'utf8',
    ),);
  }
  catch (error) {
    if (isNotFound(error,)) return NOTHING_FOUND;
    throw error;
  }
}

/**
 Reads one package folder's prerequisite manifest and picks out the kinds this program prepares.

 A folder without the manifest, or whose manifest names only prerequisites Ubuntu packages cover, returns all three
 fields false.

 @param packageFolder - Absolute package folder

 @returns The preparation needs of the folder

 @throws When the manifest exists but is not a JSONC object or names a malformed `rust-target`

 @example
 ```ts
 const needs = await readPreparationNeeds('/repo/package/terminal/app',);
 ```
 */
export async function readPreparationNeeds(packageFolder: string,): Promise<PreparationNeeds> {
  /**
   Path of the package's prerequisite manifest.
   */
  const manifestPath = join(
    packageFolder,
    'monochromatic-lint.prerequisites.jsonc',
  );
  /**
   The manifest text, or nothing when the package has no manifest.
   */
  const manifestRead = await readTextIfPresent(manifestPath,);
  if (!manifestRead.present) {
    return {
      ideRuntimeArtifacts: false,
      ghosttyOfflineInputs: false,
    };
  }
  /**
   Parsed manifest value after comments are removed.
   */
  const parsed: unknown = JSON.parse(stripJsonComments(manifestRead.value,),);
  if (!isRecord(parsed,)) {
    throw new Error(`The prerequisite manifest ${manifestPath} must be a JSONC object.`,);
  }
  /**
   The raw `rust-target` value, when the manifest names one.
   */
  const rustTargetValue = parsed['rust-target'];
  if ((rustTargetValue !== undefined) && ((typeof rustTargetValue) !== 'string')) {
    throw new Error(`The prerequisite manifest ${manifestPath} must name a string in rust-target.`,);
  }
  if (rustTargetValue === '') {
    throw new Error(`The prerequisite manifest ${manifestPath} must not name an empty rust-target.`,);
  }
  return {
    ideRuntimeArtifacts: parsed['ide-runtime-artifacts'] === true,
    ghosttyOfflineInputs: parsed['libghostty-offline-inputs'] === true,
    ...(rustTargetValue === undefined ? {} : { rustTarget: rustTargetValue, }),
  };
}

//endregion Prerequisite manifests

//region Lock pins

/**
 The locked Zig archive and version one platform installs.

 @example
 ```ts
 const pin: ZigPin = { version: '0.17.1', url: 'https://example.invalid/zig.tar.xz', sha256: digest, };
 ```
 */
export type ZigPin = {
  /**
   Version the lock records for Zig.
   */
  readonly version: string;
  /**
   Archive address for this machine's lock platform.
   */
  readonly url: string;
  /**
   Lower-case hex SHA-256 the archive must have.
   */
  readonly sha256: string;
};

/**
 The toolchain and archive pins the closure preparation reads from `chromapm.lock.json`.

 @example
 ```ts
 const pins = await readRepositoryPins({ repoRoot: '/repo', },);
 ```
 */
export type RepositoryPins = {
  /**
   The Zig version, archive address and digest for this machine.
   */
  readonly zig: ZigPin;
  /**
   The dated nightly toolchain the lock installs.
   */
  readonly rustToolchain: string;
  /**
   Every Rust target the lock's row asks rustup to install.
   */
  readonly rustTargets: readonly string[];
};

/**
 Reads a string property from a record, refusing a missing or malformed value.

 @param record - object to read

 @param key - property name

 @param context - sentence prefix naming the file and row

 @returns The non-empty string value

 @throws When the value is not a non-empty string

 @example
 ```ts
 const url = requiredString({ record: { url: 'https://example.invalid/a', }, key: 'url', context: 'the lock', });
 ```
 */
function requiredString({
  record,
  key,
  context,
}: {
  readonly record: Readonly<Record<string, unknown>>;
  readonly key: string;
  readonly context: string;
},): string {
  /**
   The value at the property.
   */
  const value = record[key];
  if (((typeof value) !== 'string') || (value === '')) {
    throw new Error(`${context} must hold a non-empty string in ${key}.`,);
  }
  return value;
}

/**
 Reads the Zig archive pin and Rust toolchain row from the lock at the repository root.

 @param repoRoot - Repository root holding `chromapm.lock.json`

 @param platformId - Lock platform id, overridden only by a test

 @returns The Zig pin, Rust toolchain and Rust targets

 @throws When the lock lacks a row field or the Zig row has no archive for this platform

 @example
 ```ts
 const pins = await readRepositoryPins({ repoRoot: cwd, },);
 ```
 */
export async function readRepositoryPins({
  repoRoot,
  platformId,
}: {
  readonly repoRoot: string;
  readonly platformId?: string;
},): Promise<RepositoryPins> {
  /**
   Path of the repository lock.
   */
  const lockPath = join(
    repoRoot,
    'chromapm.lock.json',
  );
  /**
   Parsed lock document.
   */
  const parsed: unknown = JSON.parse(await readFile(
    lockPath,
    'utf8',
  ),);
  if (!isRecord(parsed,)) {
    throw new Error(`${lockPath} must hold a JSON object.`,);
  }
  /**
   The lock's tool table.
   */
  const { tools, } = parsed;
  if (!isRecord(tools,)) {
    throw new Error(`${lockPath} must hold a tools object.`,);
  }
  /**
   The Zig row.
   */
  const zigRow = tools.zig;
  if (!isRecord(zigRow,)) {
    throw new Error(`${lockPath} must hold a tools.zig row, which pins the Zig the terminal build runs.`,);
  }
  /**
   The platform id whose archive row is selected.
   */
  const resolvedPlatform = platformId ?? await hostLockPlatformId();
  /**
   The Zig row's archive table.
   */
  const { artifacts, } = zigRow;
  if (!isRecord(artifacts,)) {
    throw new Error(`${lockPath} tools.zig must hold an artifacts object.`,);
  }
  /**
   The Zig archive row for this machine.
   */
  const artifact = artifacts[resolvedPlatform];
  if (!isRecord(artifact,)) {
    throw new Error(`${lockPath} tools.zig.artifacts has no ${resolvedPlatform} row for the Zig archive.`,);
  }
  /**
   The lock's Rust row.
   */
  const rustRow = tools.rust;
  if (!isRecord(rustRow,)) {
    throw new Error(`${lockPath} must hold a tools.rust row, which names the toolchain the target is added to.`,);
  }
  /**
   The rust row's options.
   */
  const { options, } = rustRow;
  if (!isRecord(options,)) {
    throw new Error(`${lockPath} tools.rust must hold an options object naming its Rust targets.`,);
  }
  /**
   The raw Rust target list.
   */
  const { rustTargets: targetsValue, } = options;
  if (!Array.isArray(targetsValue,)) {
    throw new Error(`${lockPath} tools.rust.options.rustTargets must be a list.`,);
  }
  /**
   Every validated target triple the lock installs.
   */
  const rustTargets: string[] = [];
  for (const entry of targetsValue) {
    if (((typeof entry) !== 'string') || (entry === '')) {
      throw new Error(`${lockPath} tools.rust.options.rustTargets must hold non-empty strings.`,);
    }
    rustTargets.push(entry,);
  }
  return {
    zig: {
      version: requiredString({
        record: zigRow,
        key: 'version',
        context: `${lockPath} tools.zig`,
      },),
      url: requiredString({
        record: artifact,
        key: 'url',
        context: `${lockPath} tools.zig.artifacts.${resolvedPlatform}`,
      },),
      sha256: requiredString({
        record: artifact,
        key: 'sha256',
        context: `${lockPath} tools.zig.artifacts.${resolvedPlatform}`,
      },),
    },
    rustToolchain: requiredString({
      record: rustRow,
      key: 'version',
      context: `${lockPath} tools.rust`,
    },),
    rustTargets,
  };
}

/**
 Refuses a package's Rust target that the lock does not install, before reaching rustup.

 @param pins - The lock's repository pins

 @param folder - The package folder asking for the target

 @param target - The Rust target triple the package names

 @throws When the target is missing from the lock's `rustTargets`

 @example
 ```ts
 requireRustTargetInLock({ pins, folder: 'package/windows-firewall/cli', target, });
 ```
 */
export function requireRustTargetInLock({
  pins,
  folder,
  target,
}: {
  readonly pins: RepositoryPins;
  readonly folder: string;
  readonly target: string;
}): void {
  /**
   The Rust targets the lock lists.
   */
  const { rustTargets, } = pins;
  if (!rustTargets.includes(target,)) {
    /**
     Comma-separated target list for the refusal message.
     */
    const listedTargets = rustTargets.join(', ',);
    throw new Error(
      `${folder} asks for the Rust target ${target}, which chromapm.lock.json does not list under tools.rust.options.rustTargets (${listedTargets},).`,
    );
  }
}

//endregion Lock pins

//region The IDE's pinned Helix revision

/**
 Reads the Helix revision the IDE's Cargo.toml pins for `helix-loader`.

 @param packageFolder - Absolute IDE package folder

 @returns The pinned 40-digit revision

 @throws When the Cargo.toml names no `helix-loader` revision

 @example
 ```ts
 const revision = await readPinnedHelixRevision('/repo/package/ide/app',);
 ```
 */
export async function readPinnedHelixRevision(packageFolder: string,): Promise<string> {
  /**
   Path of the IDE crate manifest.
   */
  const manifestPath = join(
    packageFolder,
    'Cargo.toml',
  );
  /**
   Text of the IDE manifest.
   */
  const manifestText = await readFile(
    manifestPath,
    'utf8',
  );
  /**
   Prefix of the marker that introduces the pinned revision value.
   */
  const revisionMarker = 'rev = "';
  for (const line of manifestText.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (!trimmed.startsWith('helix-loader =',)) continue;
    if (!trimmed.includes(revisionMarker,)) continue;
    /**
     Position of the revision value after the marker.
     */
    const markerAt = trimmed.indexOf(revisionMarker,);
    /**
     Text after the marker's opening quote.
     */
    const afterMarker = trimmed.slice(markerAt + revisionMarker.length,);
    if (!afterMarker.includes('"',)) continue;
    /**
     Position of the closing quote.
     */
    const closingAt = afterMarker.indexOf('"',);
    /**
     The revision value.
     */
    const revision = afterMarker.slice(
      0,
      closingAt,
    );
    if (revision !== '') return revision;
  }
  throw new Error(`Cannot find the helix-loader revision in ${manifestPath}; the IDE's runtime manifest needs it.`,);
}

//endregion The IDE's pinned Helix revision
