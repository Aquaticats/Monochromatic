/**
 Repository path and asciicast v3 checks for one README recording input.
 
 The accepted path shape is the player page's own check, imported so the
 clip command and the page can never disagree about which files a README may
 link. Cast format and size checks reuse the player page validation, and the
 version is restricted to asciicast v3 because asg rejects version 2.
 
 @module
 */

import {
  access,
  readFile,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  isAbsolute,
  join,
  relative,
  resolve,
  sep,
} from 'node:path';

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';
import {
  isAcceptedRecordingPath,
  validateCastText,
} from '@monochromatic-dev/terminal-recording-player-page/ts';

import {
  ReadmeImagesError,
} from './errors.ts';

/**
 Marker file that identifies the repository root.
 */
const REPOSITORY_MARKER = 'pants.toml';

/**
 Suffix of every recording file.
 */
const CAST_SUFFIX = '.cast';

/**
 Version that asg accepts.
 */
const ASCIICAST_VERSION_3 = 3;

/**
 Character separating decimal digits of a still time.
 */
const DECIMAL_POINT = '.';

/**
 First decimal digit character.
 */
const DIGIT_ZERO = '0';

/**
 Last decimal digit character.
 */
const DIGIT_NINE = '9';

/**
 Carriage return stripped from a cast header line.
 */
const CARRIAGE_RETURN = '\r';

/**
 Checked cast input ready to render.
 */
export type CastInput = {
  /**
   Absolute path of the repository root.
   */
  readonly repositoryRoot: string;
  /**
   Repository-relative path of the cast file.
   */
  readonly castPath: string;
  /**
   Absolute path of the cast file.
   */
  readonly castAbsolutePath: string;
  /**
   Absolute path of the folder holding the cast file and its pictures.
   */
  readonly castDirectory: string;
  /**
   Cast file name including `.cast`.
   */
  readonly castFileName: string;
  /**
   Cast file name without `.cast`.
   */
  readonly stem: string;
  /**
   Cast text read from disk.
   */
  readonly text: string;
  /**
   Header terminal columns.
   */
  readonly cols: number;
  /**
   Header terminal rows.
   */
  readonly rows: number;
};

/**
 Tells whether one path exists without failing on ENOENT.
 
 @param path - absolute path to check
 
 @returns true when the path can be accessed
 
 @throws when access fails for a reason other than ENOENT
 */
async function pathExists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    if (((typeof error) === 'object') && (error !== null)
      && ('code' in error)
      && (error.code === 'ENOENT')) {
      return false;
    }
    throw error;
  }
}

/**
 Most ancestor folders walked while looking for the repository marker.
 */
const MAXIMUM_ANCESTOR_DEPTH = 256;

/**
 Collects one folder and its ancestors up to the filesystem root.
 
 @param directory - current absolute folder
 
 @param collected - ancestor folders collected so far
 
 @param depth - number of parent steps already taken
 
 @returns absolute ancestor folders from nearest to farthest
 
 @throws ReadmeImagesError when the directory is nested deeper than the bound
 */
function collectAncestorDirectories({
  directory,
  collected,
  depth,
}: {
  readonly directory: string;
  readonly collected: readonly string[];
  readonly depth: number;
},): readonly string[] {
  /**
   Ancestors including this folder.
   */
  const next = [
    ...collected,
    directory,
  ];
  /**
   Parent folder of this one.
   */
  const parent = dirname(directory,);
  if (parent === directory) {
    return next;
  }
  if (depth >= MAXIMUM_ANCESTOR_DEPTH) {
    throw new ReadmeImagesError({
      detail: `cannot walk more than ${String(MAXIMUM_ANCESTOR_DEPTH,)} folders above ${directory}`,
    },);
  }
  return collectAncestorDirectories({
    directory: parent,
    collected: next,
    depth: depth + 1,
  },);
}

/**
 Collects the start folder and every ancestor up to the filesystem root.
 
 @param startDirectory - folder to start from
 
 @returns absolute ancestor folders from nearest to farthest
 */
function ancestorDirectories(startDirectory: string,): readonly string[] {
  return collectAncestorDirectories({
    directory: resolve(startDirectory,),
    collected: [],
    depth: 0,
  },);
}

/**
 Finds the repository root by walking up to the folder holding `pants.toml`.
 
 @param startDirectory - folder to start from
 
 @returns absolute repository root
 
 @throws ReadmeImagesError when no ancestor holds `pants.toml`
 
 @example
 ```ts
 await findRepositoryRoot({ startDirectory: process.cwd() });
 ```
 */
export async function findRepositoryRoot({
  startDirectory,
}: {
  readonly startDirectory: string;
},): Promise<string> {
  /**
   Ancestor folders searched for the repository marker.
   */
  const directories = ancestorDirectories(startDirectory,);
  /**
   Whether each ancestor holds the repository marker.
   */
  const found = await Promise.all(directories.map(function markerExists(directory: string,): Promise<boolean> {
    return pathExists(join(
      directory,
      REPOSITORY_MARKER,
    ),);
  },),);
  /**
   Position of the nearest ancestor holding the marker.
   */
  const index = found.indexOf(true,);
  /**
   Repository root, when an ancestor held the marker.
   */
  const root = index === (-1) ? undefined : directories[index];
  if (root === undefined) {
    throw new ReadmeImagesError({
      detail: `cannot find ${REPOSITORY_MARKER} above ${startDirectory}`,
    },);
  }
  return root;
}

/**
 Resolves one cast argument to an accepted repository recording path.
 
 A relative path starting with `package/` is read from the repository root;
 any other relative path is read from the current working directory, and an
 absolute path is resolved as given. The result must satisfy the player
 page's `package/.../asset/readme/<name>.cast` check.
 
 @param inputPath - path given on the command line
 
 @param repositoryRoot - absolute repository root
 
 @param cwd - absolute current working directory for other relative paths
 
 @returns repository path and absolute path of the cast
 
 @throws ReadmeImagesError when the path is outside the repository or not an accepted recording path
 
 @example
 ```ts
 resolveCastPath({ inputPath: 'package/a/cli/asset/readme/a.cast', repositoryRoot: '/repo', cwd: '/repo' });
 ```
 */
export function resolveCastPath({
  inputPath,
  repositoryRoot,
  cwd,
}: {
  readonly inputPath: string;
  readonly repositoryRoot: string;
  readonly cwd: string;
},): {
  readonly castPath: string;
  readonly castAbsolutePath: string;
} {
  if (inputPath.length === 0) {
    throw new ReadmeImagesError({
      detail: 'the cast path is empty',
    },);
  }
  /**
   Absolute candidate path before the repository check.
   */
  const candidate = isAbsolute(inputPath,)
    ? resolve(inputPath,)
    : inputPath.startsWith('package/',)
      ? resolve(
        repositoryRoot,
        inputPath,
      )
      : resolve(
        cwd,
        inputPath,
      );
  /**
   Candidate relative to the repository root.
   */
  const relativePath = relative(
    repositoryRoot,
    candidate,
  );
  /**
   Stable slash-separated repository path.
   */
  const castPath = relativePath.split(sep,)
    .join('/',);
  if ((castPath.length === 0) || castPath.startsWith('..',)
    || isAbsolute(relativePath,)) {
    throw new ReadmeImagesError({
      detail: `the cast "${inputPath}" is outside the repository at ${repositoryRoot}`,
    },);
  }
  if (!isAcceptedRecordingPath(castPath,)) {
    throw new ReadmeImagesError({
      detail: `the cast "${inputPath}" is not under package/.../asset/readme/<name>.cast`,
    },);
  }
  return {
    castPath,
    castAbsolutePath: candidate,
  };
}

/**
 Reads the asciicast version from a cast header line.
 
 @param text - validated cast text
 
 @returns version value when the header has one, else undefined
 
 @throws when JSON parsing fails for a reason other than invalid JSON
 */
function headerVersionOf(text: string,): unknown {
  /**
   First line of the cast file.
   */
  const rawFirstLine = text.split('\n',)[0] ?? '';
  /**
   First line without a trailing carriage return.
   */
  const firstLine = rawFirstLine.endsWith(CARRIAGE_RETURN,)
    ? rawFirstLine.slice(
      0,
      -CARRIAGE_RETURN.length,
    )
    : rawFirstLine;
  try {
    /**
     Parsed header value.
     */
    const header: unknown = JSON.parse(firstLine,);
    if (((typeof header) === 'object') && (header !== null)
      && (!Array.isArray(header,))
      && ('version' in header)) {
      return header.version;
    }
  }
  catch (error) {
    if (error instanceof SyntaxError) {
      return undefined;
    }
    throw error;
  }
  return undefined;
}

/**
 Reads one cast file or reports why it cannot be read.
 
 @param castAbsolutePath - absolute file path
 
 @param castPath - repository path for the diagnostic
 
 @returns file text
 
 @throws ReadmeImagesError when the file cannot be read
 */
async function readCastText({
  castAbsolutePath,
  castPath,
}: {
  readonly castAbsolutePath: string;
  readonly castPath: string;
},): Promise<string> {
  try {
    return await readFile(
      castAbsolutePath,
      'utf8',
    );
  }
  catch (error) {
    throw new ReadmeImagesError({
      detail: `cannot read the cast "${castPath}": ${caughtValueText(error,)}`,
      cause: error,
    },);
  }
}

/**
 Validates cast text with the player page rules or reports the refusal.
 
 @param text - cast text
 
 @param castPath - repository path for the diagnostic
 
 @returns checked cast bounds
 
 @throws ReadmeImagesError when the cast is malformed or too large
 */
function checkedCastText({
  text,
  castPath,
}: {
  readonly text: string;
  readonly castPath: string;
},): ReturnType<typeof validateCastText> {
  try {
    return validateCastText(text,);
  }
  catch (error) {
    throw new ReadmeImagesError({
      detail: `the cast "${castPath}" is not a valid asciicast: ${caughtValueText(error,)}`,
      cause: error,
    },);
  }
}

/**
 Reads and validates one asciicast v3 recording.
 
 @param inputPath - path given on the command line
 
 @param repositoryRoot - absolute repository root
 
 @param cwd - absolute current working directory for other relative paths
 
 @returns checked cast data
 
 @throws ReadmeImagesError when the path is refused, the file cannot be read, the cast is malformed or too large, or its version is not 3
 
 @example
 ```ts
 await readCastInput({ inputPath: 'package/a/cli/asset/readme/a.cast', repositoryRoot: '/repo', cwd: '/repo' });
 ```
 */
export async function readCastInput({
  inputPath,
  repositoryRoot,
  cwd,
}: {
  readonly inputPath: string;
  readonly repositoryRoot: string;
  readonly cwd: string;
},): Promise<CastInput> {
  /**
   Resolved repository path and absolute file path.
   */
  const {
    castPath,
    castAbsolutePath,
  } = resolveCastPath({
    inputPath,
    repositoryRoot,
    cwd,
  },);
  /**
   Cast text read from disk.
   */
  const text = await readCastText({
    castAbsolutePath,
    castPath,
  },);
  /**
   Checked cast bounds from the player page validation.
   */
  const checked = checkedCastText({
    text,
    castPath,
  },);
  if (headerVersionOf(text,) !== ASCIICAST_VERSION_3) {
    throw new ReadmeImagesError({
      detail: `the cast "${castPath}" is not asciicast version ${String(ASCIICAST_VERSION_3,)}; asg accepts only version 3`,
    },);
  }
  /**
   Cast file name including `.cast`.
   */
  const castFileName = basename(castAbsolutePath,);
  return {
    repositoryRoot,
    castPath,
    castAbsolutePath,
    castDirectory: dirname(castAbsolutePath,),
    castFileName,
    stem: castFileName.slice(
      0,
      -CAST_SUFFIX.length,
    ),
    text,
    cols: checked.cols,
    rows: checked.rows,
  };
}

/**
 Parses the still frame time in seconds.
 
 Only a plain non-negative decimal number is accepted, so flags, exponents,
 hex values and non-finite values are refused.
 
 @param value - time text from the command line
 
 @returns non-negative seconds
 
 @throws ReadmeImagesError when the text is not a non-negative decimal number
 
 @example
 ```ts
 parseStillTime('2.5'); // 2.5
 ```
 */
export function parseStillTime(value: string,): number {
  if (value.length === 0) {
    throw new ReadmeImagesError({
      detail: 'the still time is empty',
    },);
  }
  /**
   Whether a decimal point was seen.
   */
  let decimalPointSeen = false;
  /**
   Whether at least one digit was seen.
   */
  let digitSeen = false;
  for (const character of value) {
    if ((character >= DIGIT_ZERO) && (character <= DIGIT_NINE)) {
      digitSeen = true;
      continue;
    }
    if ((character === DECIMAL_POINT) && (!decimalPointSeen)) {
      decimalPointSeen = true;
      continue;
    }
    throw new ReadmeImagesError({
      detail: `the still time "${value}" is not a non-negative decimal number of seconds`,
    },);
  }
  /**
   Numeric value of the decimal text.
   */
  const seconds = Number(value,);
  if ((!digitSeen) || (!Number.isFinite(seconds,))
    || (seconds < 0)) {
    throw new ReadmeImagesError({
      detail: `the still time "${value}" is not a non-negative decimal number of seconds`,
    },);
  }
  return seconds;
}
