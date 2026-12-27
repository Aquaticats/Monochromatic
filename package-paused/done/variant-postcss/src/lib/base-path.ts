/**
 The browser-visible mount prefix contract between the reverse proxy and Done.

 The deployment spec has the browser under `/u/<user-id>/` and the proxy strip
 that prefix before forwarding to the app. The proxy tells the app the stripped
 prefix in the {@link BASE_PATH_HEADER} request header, and every page link,
 client navigation, API request and bundle address is built from that one
 prefix through {@link joinBasePath}. A root deployment sends no header and
 keeps its addresses at the root.

 @module
 */

/**
 Request header the proxy sets to the prefix it stripped from the request path.
 */
export const BASE_PATH_HEADER: string = 'x-forwarded-prefix';

/**
 Name of the meta element a rendered page carries for the browser to read the
 mount prefix from.
 */
export const BASE_PATH_META_NAME: string = 'done-base-path';

/**
 Characters one plain path segment may hold: letters, digits and the
 unreserved URL punctuation that is not a path separator. A quote, backslash,
 whitespace, control character or percent escape is absent on purpose.
 */
const PLAIN_SEGMENT_CHARACTERS: ReadonlySet<string> = new Set(
  'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789._~-'.split(
    '',
  ),
);

/**
 Refusal carried when a prefix is not a plain path.
 
 @example
 ```ts
 throw new InvalidBasePathError({ value: '//other.example', });
 ```
 */
export class InvalidBasePathError extends Error {
  /**
   The refused prefix value exactly as it arrived.
   */
  readonly value: string;

  /**
   Builds the refusal naming the offending value in JSON-escaped form so a line
   break or quote stays visible and one line long.
   
   @param value - Value that failed the plain-path check
   
   @example
   ```ts
   new InvalidBasePathError({ value: '/u/../', });
   ```
   */
  constructor({ value, }: {
    readonly value: string;
  },) {
    super(`refusing ${BASE_PATH_HEADER} value ${JSON.stringify(value,)}: expected a plain /-separated URL path without empty or .. segments, quotes, whitespace, control characters or escapes`,);
    this.name = 'InvalidBasePathError';
    this.value = value;
  }
}

/**
 Route patterns the h3 router matches after the proxy has stripped the mount
 prefix. Keeping them beside the address builder leaves no root path written
 by hand in the page, API or server modules.
 */
export const APP_ROUTES = {
  home: '/',
  inProgress: '/in-progress',
  taskDetails: '/tasks/:id',
  search: '/search',
  settings: '/settings',
  createTask: '/api/tasks',
  taskById: '/api/tasks/:id',
  startTask: '/api/tasks/:id/start',
  stopTask: '/api/tasks/:id/stop',
  completeTask: '/api/tasks/:id/complete',
  autofill: '/api/ai/autofill',
  clientAssets: '/dist/client/**',
} as const;

/**
 Reports whether one path segment is nonempty plain unreserved text and not a
 dot segment.
 
 @param segment - One `/`-separated piece of a prefix path
 
 @returns True when the segment is plain and not `.` or `..`
 
 @example
 ```ts
 const ok = isPlainSegment('test-user');
 ```
 */
function isPlainSegment(segment: string,): boolean {
  if (segment.length === 0)
    return false;
  if (segment === '.')
    return false;
  if (segment === '..')
    return false;
  for (const character of segment) {
    if (!PLAIN_SEGMENT_CHARACTERS.has(character,))
      return false;
  }
  return true;
}

/**
 Reports whether a non-root prefix value opens with one slash and holds no
 empty segment, backslash or trailing slash pair.
 
 @param raw - Prefix text other than the root `/`
 
 @returns True when the raw prefix has the plain-path shape
 
 @example
 ```ts
 const ok = hasPlainPrefixShape('/u/test-user');
 ```
 */
function hasPlainPrefixShape(raw: string,): boolean {
  if (!raw.startsWith('/',))
    return false;
  if (raw.startsWith('//',))
    return false;
  if (raw.includes('//',))
    return false;
  if (raw.includes('\\',))
    return false;
  return true;
}

/**
 Validates and normalizes a browser-visible mount prefix.
 
 An absent value means a root deployment and returns the empty string. The
 root path `/` also normalizes to the empty string. Any other value must be a
 plain path: leading slash, unreserved path segments only, no empty or dot
 segments, and at most one trailing slash.
 
 @param raw - Prefix header value, absent when the header is not sent
 
 @returns Normalized prefix without a trailing slash, or `''` at the root
 
 @throws {@link InvalidBasePathError} When the value is not a plain path
 
 @example
 ```ts
 const basePath = parseBasePath('/u/test-user/');
 // '/u/test-user'
 ```
 */
export function parseBasePath(raw?: string,): string {
  if (raw === undefined)
    return '';
  if (raw === '/')
    return '';
  if (!hasPlainPrefixShape(raw,))
    throw new InvalidBasePathError({ value: raw, });
  /**
   Prefix without its one optional trailing slash.
   */
  const trimmed = raw.endsWith('/',)
    ? raw.slice(
      0,
      -1,
    )
    : raw;
  for (const segment of trimmed.slice(1,)
    .split('/',)) {
    if (!isPlainSegment(segment,))
      throw new InvalidBasePathError({ value: raw, });
  }
  return trimmed;
}

/**
 Builds one application address from the mount prefix and a logical path.
 
 The logical path is written relative to the app root without a leading slash
 (an empty path, a single `/`, or any `/` prefix is normalized away). Every
 page, link, request and bundle address in Done goes through this function.
 
 @param basePath - Normalized mount prefix, `''` at the root
 
 @param path - Logical app path relative to the app root
 
 @returns Browser-visible address anchored under the prefix
 
 @throws {@link InvalidBasePathError} When the supplied prefix is not a plain path
 
 @example
 ```ts
 const address = joinBasePath({ basePath: '/u/test-user', path: 'search', });
 // '/u/test-user/search'
 ```
 */
export function joinBasePath({
  basePath,
  path,
}: {
  readonly basePath: string;
  readonly path: string;
},): string {
  /**
   Normalized prefix so an empty or `/` base stays at the root.
   */
  const normalizedBase = basePath === '' ? parseBasePath() : parseBasePath(basePath,);
  /**
   Logical path with any leading slash removed before joining.
   */
  const relative = path.startsWith('/',) ? path.slice(1,) : path;
  if (relative === '')
    return normalizedBase === '' ? '/' : `${normalizedBase}/`;
  return normalizedBase === '' ? `/${relative}` : `${normalizedBase}/${relative}`;
}
