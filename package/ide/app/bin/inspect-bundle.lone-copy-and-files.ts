// lone copy and files for inspect-bundle.
import {
  join,
  sep
} from 'node:path';
import {
  chmod,
  copyFile,
  mkdir,
  readFile,
  readdir
} from 'node:fs/promises';
import {
  NO_SPAN_COUNT,
  preparedSyntaxSpanCount
} from './prepared-syntax-record.ts';
import { isRuntimeCacheKeyFolderName } from './runtime-cache-key.ts';
import {
  loggedElapsedMicroseconds,
  NO_ELAPSED
} from './logged-elapsed-time.ts';
import {
  artifact,
  executable,
  EXECUTABLE_FILE_MODE,
  demand,
  source,
  isDirectory,
  runtime
} from './inspect-bundle.setup.ts';
import { unavailable } from './inspect-bundle.sweep-and-settle.ts';
/**
 A copy of the executable alone in its own folder below the scratch root, so nothing can lie beside it.
 
@param name - The name argument.
 
 @returns The loneCopy result.

 @internal
 */
export async function loneCopy(name: string): Promise< string > {
  /**
   The directory value.
   */
  const directory = join(
    artifact,
    name
  );
  (await mkdir(directory));
  /**
   The copy value.
   */
  const copy = join(
    directory,
    'monochromatic-ide'
  );
  (await copyFile(
    executable,
    copy
  ));
  (await chmod(
    copy,
    EXECUTABLE_FILE_MODE
  ));
  demand({
    condition: !copy.startsWith(source + sep),
    message: 'the application copy must lie outside the source tree'
  });
  demand({
    condition: (await readdir(directory))
      .length
      === 1,
    message: 'the copy is not alone in its folder'
  });
  return copy;
}
/**
 The spansOf function.

 @returns The spansOf result.

 @internal
 */
export function spansOf({
  output,
  what
}: {
  readonly output: string;
  readonly what: string
}): number {
  demand({
    condition: !output.includes(unavailable),
    message: `${what
       } could not highlight: ${
       output.split('\n')
         .find(function findLine(line) { return line.includes(unavailable); })}`
  });
  /**
   The spans value.
   */
  const spans = preparedSyntaxSpanCount(output);
  if (spans === NO_SPAN_COUNT) throw new Error(`${what  } printed no record of prepared syntax for fixture.sql`);
  demand({
    condition: spans > 0,
    message: `${what  } prepared no highlighted span for fixture.sql`
  });
  return spans;
}
/**
 The one cache folder of this executable's embedded runtime, below a cache home.
 
@param cache - The cache argument.
 
 @returns The keyFolder result.

 @internal
 */
export async function keyFolder(cache: string): Promise< string > {
  /**
   The root value.
   */
  const root = join(
    cache,
    'monochromatic-ide',
    'runtime'
  );
  demand({
    condition: (await isDirectory(root)),
    message: `no unpacked runtime below ${  root}`
  });
  /**
   The keys value.
   */
  const keys = (await readdir(root));
  /**
   The key value.
   */
  const [key] = keys;
  if ((keys.length !== 1) || (key === undefined)
    || (!isRuntimeCacheKeyFolderName(key))) throw new Error(`expected one runtime key folder below ${  root
       }, found ${
       JSON.stringify(keys)}`);
  return join(
    root,
    key
  );
}
/**
 The cachedSql function.

 @param cache - The cache argument.

 @returns The cachedSql result.

 @internal
 */
export async function cachedSql(cache: string): Promise<string> {
  return join(
    (await keyFolder(cache)),
    'grammars',
    'sql.so'
  );
}
/**
 The sqlLibrary function.

 @returns The sqlLibrary result.

 @internal
 */
export async function sqlLibrary(): Promise< Buffer > {
  return (await readFile(join(
    runtime,
    'grammars',
    'sql.so'
  )));
}
/**
 The partials function.

 @param cache - The cache argument.

 @returns The partials result.

 @internal
 */
export async function partials(cache: string): Promise< string[] > {
  return (await readdir(join(
    (await keyFolder(cache)),
    'grammars'
  )))
    .filter(function filterName(name) { return !name.endsWith('.so'); });
}
/**
 The microseconds the first line naming `phrase` states, or NaN when no line names it or none states a count.
 
 @returns The elapsed result.

 @internal
 */
export function elapsed({
  output,
  phrase
}: {
  readonly output: string;
  readonly phrase: string
}): number {
  /**
   The line value.
   */
  const line = output.split('\n')
    .find(function findCandidate(candidate) { return candidate.includes(phrase); });
  /**
   The microseconds value.
   */
  const microseconds = line === undefined ? NO_ELAPSED : loggedElapsedMicroseconds(line);
  return microseconds === NO_ELAPSED ? Number.NaN : microseconds;
}
