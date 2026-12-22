/**
 Parsing and checking the recording a page URL names.
 
 Only a `.cast` file under `package/.../asset/readme/` of this repository on
 its `main` branch is accepted. The check is a single linear character scan,
 so hostile input cannot backtrack and no scheme, `..` segment, backslash,
 duplicate separator or percent-encoded character is accepted.
 
 @module
 */

/**
 Repository page linked from error messages and the page footer.
 */
export const REPOSITORY_URL: string = 'https://github.com/Aquaticats/Monochromatic';

/**
 Raw file base URL the page reads recordings from; the repository owner and
 name are fixed here, so a query can never choose another host.
 */
export const RECORDING_RAW_BASE_URL: string = 'https://raw.githubusercontent.com/Aquaticats/Monochromatic/main/';

/**
 Name of the query parameter that names a recording.
 */
const RECORDING_PARAMETER = 'recording';

/**
 Prefix every accepted recording path starts with.
 */
const PACKAGE_PREFIX = 'package/';

/**
 Folder directly beneath a package that holds README recordings.
 */
const README_FOLDER = 'readme';

/**
 Folder holding README assets beneath a package.
 */
const ASSET_FOLDER = 'asset';

/**
 Suffix an accepted recording file name ends with.
 */
const CAST_SUFFIX = '.cast';

/**
 Smallest number of slash-separated segments an accepted path holds:
 `package`, one package path segment, `asset`, `readme` and the file name.
 */
const MINIMUM_SEGMENTS = 2 + 2
  + 1;

/**
 Offset of the `asset` folder from the end of an accepted path's segments.
 */
const ASSET_OFFSET_FROM_END = 2 + 1;

/**
 Outcome of reading the page query string.
 */
export type RecordingRequest =
  | {
    /**
     No recording parameter or an empty one was given.
     */
    readonly kind: 'missing';
  }
    | {
    /**
     The parameter was present but refused; `reason` says why and `raw` keeps
     the value the page received for the message.
     */
      readonly kind: 'refused';
    /**
     Refusal reason shown to the reader.
     */
      readonly reason: string;
    /**
     Raw path value from the query string, never rendered as HTML.
     */
      readonly raw: string;
    }
    | {
    /**
     The parameter names an accepted repository recording.
     */
      readonly kind: 'accepted';
    /**
     Repository-relative path of the accepted recording.
     */
      readonly path: string;
    };

/**
 Reports whether one path segment is a lowercase package path segment.
 
 @param segment - segment between two slashes
 
 @returns true when segment has at least one character and only lowercase
 letters, digits, dots, hyphens or underscores, starting with a letter or digit
 */
function isPackageSegment(segment: string,): boolean {
  if (segment.length === 0) {
    return false;
  }
  /**
   First character of the segment, checked separately so no segment is `.` or
   `..` and every segment starts with a letter or digit.
   */
  const first = segment.charAt(0,);
  if (!isLowercaseLetterOrDigit(first,)) {
    return false;
  }
  for (const character of segment) {
    if (!isPackageSegmentCharacter(character,)) {
      return false;
    }
  }
  return true;
}

/**
 Reports whether one character is a lowercase ASCII letter or a digit.
 
 @param character - one character of a path segment
 
 @returns true for `a` to `z` and `0` to `9`
 */
function isLowercaseLetterOrDigit(character: string,): boolean {
  return ((character >= 'a') && (character <= 'z'))
    || ((character >= '0') && (character <= '9'));
}

/**
 Reports whether one character may appear after the first character of a
 package path segment.
 
 @param character - one character of a path segment
 
 @returns true for lowercase letters, digits, dots, hyphens and underscores
 */
function isPackageSegmentCharacter(character: string,): boolean {
  return isLowercaseLetterOrDigit(character,)
    || (character === '.')
    || (character === '-')
    || (character === '_');
}

/**
 Reports whether one character may appear in a recording file name.
 
 @param character - one character of a recording file name
 
 @returns true for lowercase letters, digits, dots, hyphens and underscores
 */
function isRecordingFileNameCharacter(character: string,): boolean {
  return isPackageSegmentCharacter(character,);
}

/**
 Reports whether one path segment is a recording file name ending in `.cast`.
 
 @param fileName - last path segment
 
 @returns true when the name starts with a letter or digit, ends in `.cast`,
 contains only accepted characters and has content before `.cast`
 */
function isRecordingFileName(fileName: string,): boolean {
  if (!fileName.endsWith(CAST_SUFFIX,)) {
    return false;
  }
  /**
   Part of the file name before `.cast`; it must not be empty.
   */
  const stem = fileName.slice(
    0,
    -CAST_SUFFIX.length,
  );
  if (stem.length === 0) {
    return false;
  }
  /**
   First character of the stem, checked like a segment start.
   */
  const first = stem.charAt(0,);
  if (!isLowercaseLetterOrDigit(first,)) {
    return false;
  }
  for (const character of fileName) {
    if (!isRecordingFileNameCharacter(character,)) {
      return false;
    }
  }
  return true;
}

/**
 Reports whether a repository-relative path names an accepted recording.
 
 The path must be
 `package/<one or more package segments>/asset/readme/<name>.cast`, with no
 scheme, colon, backslash, percent escape, empty segment, `..` text or other
 unexpected character. A query parameter can only reach a repository file
 through this check, so the raw URL base never leaves this repository.
 
 @param path - candidate repository-relative path
 
 @returns true when the path is an accepted recording path
 
 @example
 ```ts
 isAcceptedRecordingPath('package/watch-restart/cli/asset/readme/watch.cast'); // true
 isAcceptedRecordingPath('package/../secret.cast'); // false
 ```
 */
export function isAcceptedRecordingPath(path: string,): boolean {
  if (!path.startsWith(PACKAGE_PREFIX,)) {
    return false;
  }
  if (!path.endsWith(CAST_SUFFIX,)) {
    return false;
  }
  if (path.includes('..',) || path.includes('%',)
    || path.includes('\\',)
    || path.includes(':',)
    || path.includes('?',)
    || path.includes('#',)
    || path.includes('//',)) {
    return false;
  }
  /**
   Slash-separated segments of the path.
   */
  const segments = path.split('/',);
  if (segments.length < MINIMUM_SEGMENTS) {
    return false;
  }
  /**
   File name at the end of the path.
   */
  const fileName = segments.at(-1,);
  /**
   Folder directly before the file name.
   */
  const readmeSegment = segments.at(-2,);
  /**
   Folder before the readme folder.
   */
  const assetSegment = segments.at(-ASSET_OFFSET_FROM_END,);
  if ((fileName === undefined) || (readmeSegment === undefined)
    || (assetSegment === undefined)) {
    return false;
  }
  if ((readmeSegment !== README_FOLDER) || (assetSegment !== ASSET_FOLDER)) {
    return false;
  }
  if (!isRecordingFileName(fileName,)) {
    return false;
  }
  /**
   Package path segments between `package` and `asset`; at least one is
   required by MINIMUM_SEGMENTS.
   */
  const packageSegments = segments.slice(
    1,
    -ASSET_OFFSET_FROM_END,
  );
  for (const segment of packageSegments) {
    if (!isPackageSegment(segment,)) {
      return false;
    }
  }
  return true;
}

/**
 Reads the recording path from a page's raw query string without decoding it.
 
 Decoding would turn `%2F` into a separator and `%2E` into a dot before the
 path check, so a value holding any percent sign is refused. The scan takes
 the first non-empty `recording` value; a second one is refused.
 
 @param search - location search string, with or without a leading `?`
 
 @returns missing, refused or accepted request
 
 @example
 ```ts
 parseRecordingRequest('?recording=package/watch-restart/cli/asset/readme/watch.cast');
 ```
 */
export function parseRecordingRequest(search: string,): RecordingRequest {
  /**
   Query text without its leading question mark.
   */
  const query = search.startsWith('?',) ? search.slice(1,) : search;
  if (query.length === 0) {
    return { kind: 'missing', };
  }
  /**
   Values seen for the recording parameter, in query order.
   */
  const values: string[] = [];
  for (const pair of query.split('&',)) {
    if (pair.length === 0) {
      continue;
    }
    /**
     Position of the `=` separating name and value, or -1 when absent.
     */
    const equalsAt = pair.indexOf('=',);
    /**
     Raw parameter name before `=`, or the whole pair when no `=` is present.
     */
    const name = equalsAt === (-1) ? pair : pair.slice(
      0,
      equalsAt,
    );
    if (name !== RECORDING_PARAMETER) {
      continue;
    }
    /**
     Raw parameter value after `=`, empty when absent.
     */
    const value = equalsAt === (-1) ? '' : pair.slice(equalsAt + 1,);
    values.push(value,);
  }
  if (values.length === 0) {
    return { kind: 'missing', };
  }
  /**
   Only value given for the recording parameter.
   */
  const raw = values.at(0,);
  if ((raw === undefined) || (raw.length === 0)) {
    return { kind: 'missing', };
  }
  if (values.length > 1) {
    return {
      kind: 'refused',
      reason: 'more than one recording parameter was given',
      raw,
    };
  }
  if (raw.includes('%',)) {
    return {
      kind: 'refused',
      reason: 'percent escapes are not accepted in a recording path',
      raw,
    };
  }
  if (!isAcceptedRecordingPath(raw,)) {
    return {
      kind: 'refused',
      reason: 'only a package/.../asset/readme/<name>.cast path in this repository is accepted',
      raw,
    };
  }
  return {
    kind: 'accepted',
    path: raw,
  };
}

/**
 Builds the raw.githubusercontent.com URL for an accepted recording path.
 
 @param path - repository-relative recording path already accepted by
 {@link isAcceptedRecordingPath}
 
 @returns absolute raw file URL on the fixed repository `main` branch
 
 @throws Error when the path is not an accepted recording path
 
 @example
 ```ts
 recordingRawUrl('package/watch-restart/cli/asset/readme/watch.cast');
 ```
 */
export function recordingRawUrl(path: string,): string {
  if (!isAcceptedRecordingPath(path,)) {
    throw new Error(`The recording path "${path}" is not accepted, so no URL was built.`,);
  }
  return `${RECORDING_RAW_BASE_URL}${path}`;
}
