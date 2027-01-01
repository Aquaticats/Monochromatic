/**
 The Android app's Gradle build cache key and the entries of its local cache folder a run used or wrote.

 The folder keeps one file for each cacheable task output, named by Gradle's cache key, which is a digest of the task's
 inputs, and Gradle's metadata files beside them. A build loads the entries it can reuse and stores the entries it built,
 so the names of the files it leaves are the same for the same inputs and change when any input changes. The key here is
 the family, the runner's system and architecture, and a digest of the sorted names of the files left after the build.

 Imports only `node:` modules, because the workflow runs the step program before any dependency is installed, on the
 runner's own Node.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  mkdir,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

//region Names and paths

/**
 What the local cache folder is called below the Gradle user home's `caches` folder.
 */
const GRADLE_BUILD_CACHE_FOLDER: string = 'build-cache-1';

/**
 The runner temporary file the check step writes the cache entry names to for the key step to read.
 */
export const GRADLE_BUILD_CACHE_ENTRY_NAMES_FILE_NAME: string = 'android-app-gradle-build-cache-entry-names.txt';

/**
 How long a Gradle cache entry name is: the hexadecimal digest of the task's cache key.
 */
const CACHE_ENTRY_NAME_LENGTH = 32;

/**
 The words before the task name in Gradle's info-level log line for a cache entry it loaded.
 */
const LOADED_ENTRY_LEAD = 'Loaded cache entry for ';

/**
 The words before the task name in Gradle's info-level log line for a cache entry it stored.
 */
const STORED_ENTRY_LEAD = 'Stored cache entry for ';

/**
 The words before the cache entry name in those two log lines.
 */
const CACHE_ENTRY_NAME_LEAD = ' with cache key ';

/**
 The Gradle property that makes it log the build cache entries it loads and stores.
 */
const GRADLE_LOGGING_PROPERTY = 'org.gradle.logging.level';

/**
 The log level those two lines need.
 */
const GRADLE_LOGGING_LEVEL = 'info';

//endregion Names and paths

//region Gradle's log lines

/**
 Whether text is a Gradle cache entry name: exactly the 32 lowercase hexadecimal characters of a cache key digest.

 @param text - the text to check

 @returns whether it can name an entry file

 @example
 ```ts
 isGradleBuildCacheEntryName('0123456789abcdef0123456789abcdef'); // true
 ```
 */
function isGradleBuildCacheEntryName(text: string,): boolean {
  if (text.length !== CACHE_ENTRY_NAME_LENGTH) return false;
  for (const character of text) {
    if (((character < '0') || (character > '9')) && ((character < 'a') || (character > 'f'))) return false;
  }
  return true;
}

/**
 The cache entry name one Gradle info-level line names, or the empty string for any other line.

 @param line - one line of Gradle's output

 @returns the entry name, or the empty string

 @example
 ```ts
 gradleBuildCacheEntryNameOf("Loaded cache entry for task ':app:generateUniffiKotlin' with cache key 0123456789abcdef0123456789abcdef");
 ```
 */
function gradleBuildCacheEntryNameOf(line: string,): string {
  /**
   The line without surrounding whitespace.
   */
  const text = line.trim();
  /**
   Where the line starts a cache entry message, if it does.
   */
  const messageAt = text.includes(LOADED_ENTRY_LEAD,)
    ? text.indexOf(LOADED_ENTRY_LEAD,)
    : text.indexOf(STORED_ENTRY_LEAD,);
  if (messageAt === (-1)) return '';
  /**
   Where the entry name starts after the message.
   */
  const nameLeadAt = text.indexOf(
    CACHE_ENTRY_NAME_LEAD,
    messageAt,
  );
  if (nameLeadAt === (-1)) return '';
  /**
   The text after that lead, which is the entry name.
   */
  const name = text.slice(nameLeadAt + CACHE_ENTRY_NAME_LEAD.length,)
    .trim();
  return isGradleBuildCacheEntryName(name,) ? name : '';
}

/**
 The Gradle build cache entries a task's output lines name as loaded or stored, sorted and once each.

 @param lines - what the task printed

 @returns each entry name Gradle logged as loaded or stored

 @example
 ```ts
 gradleBuildCacheEntryNamesOf({ lines: ['Loaded cache entry for task \':app:x\' with cache key 0123456789abcdef0123456789abcdef'] });
 ```
 */
export function gradleBuildCacheEntryNamesOf({ lines, }: {
  readonly lines: readonly string[];
},): readonly string[] {
  /**
   The entry names seen so far.
   */
  const names = new Set<string>();
  for (const line of lines) {
    /**
     The entry name this line names, or the empty string.
     */
    const name = gradleBuildCacheEntryNameOf(line,);
    if (name !== '') names.add(name,);
  }
  return [...names,].toSorted();
}

//endregion Gradle's log lines

//region The cache key

/**
 The digest of the sorted names of the files in the local build cache folder.

 @param fileNames - the folder's file names

 @returns the SHA-256 digest in lowercase hexadecimal

 @example
 ```ts
 gradleBuildCacheDigestOf({ fileNames: ['b', 'a'] }) === gradleBuildCacheDigestOf({ fileNames: ['a', 'b'] }); // true
 ```
 */
export function gradleBuildCacheDigestOf({ fileNames, }: {
  readonly fileNames: readonly string[];
},): string {
  /**
   The file names once each, in the order the digest hashes them.
   */
  const sortedNames = [...fileNames,].toSorted()
    .join('\n',);
  return createHash('sha256',)
    .update(sortedNames,)
    .digest('hex',);
}

/**
 The GitHub Actions cache key of the Android app's Gradle build cache for one runner and one set of entry files.

 @param family - the first part of the key, which names the family in `doc/decision/ci-caching.md`

 @param os - the runner's operating system as `runner.os` writes it

 @param arch - the runner's architecture as `runner.arch` writes it

 @param fileNames - the sorted or unsorted names of the files in the local build cache folder

 @returns the key: the family, the runner and the digest of the sorted names

 @throws {@link Error} When the family or the runner's system or architecture is empty

 @example
 ```ts
 gradleBuildCacheKeyOf({ family: 'music-player-gradle-lint-v1', os: 'Linux', arch: 'X64', fileNames: ['a'] });
 ```
 */
export function gradleBuildCacheKeyOf({
  family,
  os,
  arch,
  fileNames,
}: {
  readonly family: string;
  readonly os: string;
  readonly arch: string;
  readonly fileNames: readonly string[];
},): string {
  if (
    (family === '')
      || (os === '')
      || (arch === '')
  ) {
    throw new Error('The cache family, the runner system and the architecture are all needed in the Gradle build cache key.',);
  }
  return `${family}-${os}-${arch}-${gradleBuildCacheDigestOf({ fileNames, },)}`;
}

//endregion The cache key

//region The folder

/**
 The Gradle user home a runner's environment names.

 @param environment - the process environment

 @returns `GRADLE_USER_HOME`, or `HOME`'s `.gradle` folder

 @throws {@link Error} When neither variable is set

 @example
 ```ts
 gradleUserHomeOf({ environment: { HOME: '/home/runner' } }); // '/home/runner/.gradle'
 ```
 */
export function gradleUserHomeOf({ environment, }: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
},): string {
  /**
   The explicitly configured Gradle user home.
   */
  const explicit = environment.GRADLE_USER_HOME;
  if ((explicit !== undefined) && (explicit !== '')) return explicit;
  /**
   The account's home folder.
   */
  const home = environment.HOME;
  if ((home === undefined) || (home === '')) {
    throw new Error('Neither GRADLE_USER_HOME nor HOME is set, so the Gradle user home is not known.',);
  }
  return join(
    home,
    '.gradle',
  );
}

/**
 The local Gradle build cache folder the runner's environment names.

 @param environment - the process environment

 @returns the folder `caches/build-cache-1` below the Gradle user home

 @example
 ```ts
 gradleBuildCacheDirectoryOf({ environment: { HOME: '/home/runner' } });
 ```
 */
export function gradleBuildCacheDirectoryOf({ environment, }: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
},): string {
  return join(
    gradleUserHomeOf({ environment, },),
    'caches',
    GRADLE_BUILD_CACHE_FOLDER,
  );
}

/**
 The runner temporary file that carries the entry names from the check step to the key step.

 @param environment - the process environment

 @returns the file's path under `RUNNER_TEMP`

 @throws {@link Error} When `RUNNER_TEMP` is unset

 @example
 ```ts
 gradleBuildCacheEntryNamesFileOf({ environment: { RUNNER_TEMP: '/tmp/runner' } });
 ```
 */
export function gradleBuildCacheEntryNamesFileOf({ environment, }: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
},): string {
  /**
   The runner temporary folder.
   */
  const runnerTemp = environment.RUNNER_TEMP;
  if ((runnerTemp === undefined) || (runnerTemp === '')) {
    throw new Error('RUNNER_TEMP is not set, so the Gradle build cache entry names file has no path.',);
  }
  return join(
    runnerTemp,
    GRADLE_BUILD_CACHE_ENTRY_NAMES_FILE_NAME,
  );
}

/**
 Writes the cache entry names the check step's tasks loaded or stored.

 @param path - the runner temporary file to write

 @param entryNames - the entry names from every task of the leg

 @example
 ```ts
 await writeGradleBuildCacheEntryNames({ path: '/tmp/runner/names.txt', entryNames: ['a'] });
 ```
 */
export async function writeGradleBuildCacheEntryNames({
  path,
  entryNames,
}: {
  readonly path: string;
  readonly entryNames: readonly string[];
},): Promise<void> {
  /**
   The names once each, in the order the key hashes them.
   */
  const names = [...new Set(entryNames.filter(function isName(name: string,): boolean {
    return isGradleBuildCacheEntryName(name,);
  },),),].toSorted();
  await writeFile(
    path,
    names.length === 0 ? '' : `${names.join('\n',)}\n`,
    'utf8',
  );
}

/**
 The cache entry names the check step wrote to the runner temporary file.

 @param path - the runner temporary file to read

 @returns each name, sorted and once each

 @throws {@link Error} When the file cannot be read or holds a line that names no cache entry

 @example
 ```ts
 await readGradleBuildCacheEntryNames({ path: '/tmp/runner/names.txt' });
 ```
 */
export async function readGradleBuildCacheEntryNames({ path, }: {
  readonly path: string;
},): Promise<readonly string[]> {
  /**
   The file's text.
   */
  const text = await readFile(
    path,
    'utf8',
  );
  /**
   Every line that names a cache entry.
   */
  const names = new Set<string>();
  for (const rawLine of text.split('\n',)) {
    /**
     The line without surrounding whitespace.
     */
    const line = rawLine.trim();
    if (line === '') continue;
    if (!isGradleBuildCacheEntryName(line,)) {
      throw new Error(`${path} holds ${JSON.stringify(line,)}, which is no Gradle cache entry name.`,);
    }
    names.add(line,);
  }
  return [...names,].toSorted();
}

/**
 The names of the files in the local build cache folder, sorted.

 @param directory - the local build cache folder

 @returns each file's name, metadata files included

 @example
 ```ts
 await gradleBuildCacheFileNamesOf({ directory: '/home/runner/.gradle/caches/build-cache-1' });
 ```
 */
export async function gradleBuildCacheFileNamesOf({ directory, }: {
  readonly directory: string;
},): Promise<readonly string[]> {
  /**
   The folder's entries.
   */
  const entries = await readdir(
    directory,
    { withFileTypes: true, },
  );
  return entries.filter(function isFile(entry,) {
    return entry.isFile();
  },)
    .map(function nameOf(entry,) {
      return entry.name;
    },)
    .toSorted();
}

//endregion The folder

//region Logging

/**
 The property name a line of a Gradle properties file sets, or the empty string for a line that sets none.

 @param line - one line of the properties file

 @returns the trimmed property name before the equals sign

 @example
 ```ts
 gradlePropertyNameOf('org.gradle.caching=true'); // 'org.gradle.caching'
 ```
 */
function gradlePropertyNameOf(line: string,): string {
  /**
   Where the property name ends.
   */
  const equalsAt = line.indexOf('=',);
  return equalsAt === (-1) ? '' : line.slice(
    0,
    equalsAt,
  )
    .trim();
}

/**
 A Gradle user properties file's text, or the empty string when the file is not there yet.

 @param path - the properties file

 @returns the file's text

 @example
 ```ts
 await gradlePropertiesTextOf('/home/runner/.gradle/gradle.properties');
 ```
 */
async function gradlePropertiesTextOf(path: string,): Promise<string> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT')) return '';
    throw error;
  }
}

/**
 Makes the runner's Gradle log the build cache entries it loads and stores, so the check step can name the files the
 build used or wrote.

 @param gradleUserHome - the Gradle user home folder

 @returns the `gradle.properties` file written

 @example
 ```ts
 await writeGradleBuildCacheLogging({ gradleUserHome: '/home/runner/.gradle' });
 ```
 */
export async function writeGradleBuildCacheLogging({ gradleUserHome, }: {
  readonly gradleUserHome: string;
},): Promise<string> {
  /**
   The user Gradle properties file.
   */
  const path = join(
    gradleUserHome,
    'gradle.properties',
  );
  /**
   The file's existing text.
   */
  const existing = await gradlePropertiesTextOf(path,);
  /**
   The file's existing lines.
   */
  const lines = existing.split('\n',);
  /**
   The line break before an appended logging property.
   */
  const before = existing === ''
    ? ''
    : (existing.endsWith('\n',) ? '' : '\n');
  /**
   The file's text with the logging property set to info, appended when absent.
   */
  const nextText = lines.some(function setsLoggingLevel(line: string,): boolean {
    return gradlePropertyNameOf(line,) === GRADLE_LOGGING_PROPERTY;
  },)
    ? lines.map(function setLoggingLevel(line: string,): string {
      return gradlePropertyNameOf(line,) === GRADLE_LOGGING_PROPERTY
        ? `${GRADLE_LOGGING_PROPERTY}=${GRADLE_LOGGING_LEVEL}`
        : line;
    },)
      .join('\n',)
    : `${existing}${before}${GRADLE_LOGGING_PROPERTY}=${GRADLE_LOGGING_LEVEL}\n`;
  await mkdir(
    dirname(path,),
    { recursive: true, },
  );
  await writeFile(
    path,
    nextText,
    'utf8',
  );
  return path;
}

//endregion Logging
