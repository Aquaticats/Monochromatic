/**
 Resolving the digest of one Playwright image tag in the image registry, and checking that the answer is the digest of a
 multi-platform manifest list.

 The digest is the SHA-256 of the response body, which the registry also names in `docker-content-digest`. Only an index
 or manifest list for all platforms is accepted: a platform-specific manifest would pin one machine and break the other.
 A tag the registry does not have is answered as `no-image`, and a registry that does not answer or answers something
 unreadable is answered as `unanswered`; neither is a failure, because Playwright publishes its image later than its
 package and the daily update leaves the line alone and tries again the next night.

 @module
 */

import { createHash, } from 'node:crypto';

//region Names and shapes

/**
 Registry the Playwright image is published under.
 */
export const PLAYWRIGHT_REGISTRY_URL = 'https://mcr.microsoft.com';

/**
 Repository path of the Playwright image in that registry.
 */
export const PLAYWRIGHT_REGISTRY_REPOSITORY = 'playwright';

/**
 Media types that name a multi-platform manifest list, the only answer this resolver accepts.
 */
const MANIFEST_LIST_MEDIA_TYPES = new Set([
  'application/vnd.oci.image.index.v1+json',
  'application/vnd.docker.distribution.manifest.list.v2+json',
]);

/**
 Media types a manifest request accepts, so the registry answers the multi-platform list rather than one platform.
 */
const MANIFEST_ACCEPT = [...MANIFEST_LIST_MEDIA_TYPES,].join(', ',);

/**
 Longest one registry request may take, in milliseconds.
 */
export const REGISTRY_REQUEST_TIMEOUT_MS = 30_000;

/**
 Answer of the registry for a 404, which means the image for that release is not published yet.
 */
const HTTP_NOT_FOUND = 404;

/**
 Answer of the registry for a 200.
 */
const HTTP_OK = 200;

/**
 How this module fetches a URL, defaulting to Node's own `fetch`.
 */
export type FetchLike = (
  url: string,
  init?: RequestInit,
) => Promise<Response>;

/**
 What a lookup of one Playwright image tag answered.
 */
export type PlaywrightImageLookup =
  | {
    readonly kind: 'found';
    readonly digest: string;
  }
    | {
      readonly kind: 'no-image';
    }
    | {
      readonly kind: 'unanswered';
      readonly reason: string;
    };

/**
 What reading the request or its body left, as a value instead of a second return path.
 */
type ReadResult<T> =
  | {
    readonly ok: true;
    readonly value: T;
  }
    | {
      readonly ok: false;
      readonly reason: string;
    };

//endregion Names and shapes

//region Reading the manifest

/**
 Builds the manifest address of one image tag in a registry.

 @param registryBaseUrl - registry origin, such as `https://mcr.microsoft.com`

 @param tag - image tag, such as `v1.66.0-noble`

 @returns address of the tag's manifest

 @example
 ```ts
 const url = manifestAddress({ registryBaseUrl: 'https://mcr.microsoft.com', tag: 'v1.66.0-noble', });
 ```
 */
function manifestAddress({
  registryBaseUrl,
  tag,
}: {
  readonly registryBaseUrl: string;
  readonly tag: string;
},): string {
  /**
   The base URL without a trailing slash, so joining the path adds one slash.
   */
  const base = registryBaseUrl.endsWith('/',)
    ? registryBaseUrl.slice(
      0,
      -1,
    )
    : registryBaseUrl;
  return `${base}/v2/${PLAYWRIGHT_REGISTRY_REPOSITORY}/manifests/${tag}`;
}

/**
 Whether an answer body is a multi-platform manifest list.

 @param body - parsed response body

 @returns true when the body is an object with a manifest-list media type and a non-empty `manifests` array

 @example
 ```ts
 isManifestList({ mediaType: 'application/vnd.oci.image.index.v1+json', manifests: [{ digest: 'sha256:...', },], }); // true
 ```
 */
function isManifestList(body: unknown,): boolean {
  if (((typeof body) !== 'object') || (body === null)) return false;
  if (!(('mediaType' in body) && ((typeof body.mediaType) === 'string'))) return false;
  if (!MANIFEST_LIST_MEDIA_TYPES.has(body.mediaType,)) return false;
  if (!(('manifests' in body) && Array.isArray(body.manifests,))) return false;
  /**
   The list of platform manifests.
   */
  const manifests: readonly unknown[] = body.manifests;
  return manifests.length > 0;
}

/**
 Reads the SHA-256 of a response body as a Docker digest.

 @param bytes - response body

 @returns `sha256:` followed by 64 lowercase hex digits

 @example
 ```ts
 const digest = digestOf(bytes);
 ```
 */
function digestOf(bytes: Uint8Array,): string {
  return `sha256:${createHash('sha256',)
    .update(bytes,)
    .digest('hex',)}`;
}

/**
 Requests the manifest list of one tag, turning a transport failure into its reason.

 @param url - address requested

 @param fetchImpl - fetch implementation

 @param timeoutMs - longest the request may take

 @returns the response, or why the request failed

 @example
 ```ts
 const result = await requestManifest({ url, fetchImpl: fetch, timeoutMs: 30000, });
 ```
 */
async function requestManifest({
  url,
  fetchImpl,
  timeoutMs,
}: {
  readonly url: string;
  readonly fetchImpl: FetchLike;
  readonly timeoutMs: number;
},): Promise<ReadResult<Response>> {
  try {
    /**
     The response the registry answered.
     */
    const response = await fetchImpl(
      url,
      {
        headers: { Accept: MANIFEST_ACCEPT, },
        redirect: 'follow',
        signal: AbortSignal.timeout(timeoutMs,),
      },
    );
    return {
      ok: true,
      value: response,
    };
  }
  catch (error) {
    return {
      ok: false,
      reason: `the request to ${url} failed (${String(error,)})`,
    };
  }
}

/**
 Reads the bytes of a successful response body.

 @param response - the response

 @param url - address requested, named in the refusal

 @returns the bytes, or why they could not be read

 @example
 ```ts
 const result = await readBody({ response, url, });
 ```
 */
async function readBody({
  response,
  url,
}: {
  readonly response: Response;
  readonly url: string;
},): Promise<ReadResult<Uint8Array>> {
  try {
    return {
      ok: true,
      value: new Uint8Array(await response.arrayBuffer(),),
    };
  }
  catch (error) {
    return {
      ok: false,
      reason: `the body of ${url} could not be read (${String(error,)})`,
    };
  }
}

/**
 Parses a response body as JSON.

 @param bytes - response body

 @param url - address requested, named in the refusal

 @returns the parsed value, or why the text is not JSON

 @example
 ```ts
 const result = parseBody({ bytes, url, });
 ```
 */
function parseBody({
  bytes,
  url,
}: {
  readonly bytes: Uint8Array;
  readonly url: string;
},): ReadResult<unknown> {
  try {
    return {
      ok: true,
      value: JSON.parse(new TextDecoder().decode(bytes,),) as unknown,
    };
  }
  catch (error) {
    return {
      ok: false,
      reason: `${url} answered a body that is not JSON (${String(error,)})`,
    };
  }
}

//endregion Reading the manifest

//region Resolving one release

/**
 Resolves the digest of the multi-platform image for one Playwright version.

 @param version - Playwright version, such as `1.66.0`

 @param registryBaseUrl - registry origin, defaulting to {@link PLAYWRIGHT_REGISTRY_URL}

 @param fetchImpl - fetch implementation, defaulting to Node's `fetch`

 @param timeoutMs - longest one request may take, defaulting to {@link REGISTRY_REQUEST_TIMEOUT_MS}

 @returns the digest when the tag is published as a manifest list, or why there is none yet

 @example
 ```ts
 const lookup = await resolvePlaywrightImageDigest({ version: '1.66.0', });
 ```
 */
export async function resolvePlaywrightImageDigest({
  version,
  registryBaseUrl = PLAYWRIGHT_REGISTRY_URL,
  fetchImpl = fetch,
  timeoutMs = REGISTRY_REQUEST_TIMEOUT_MS,
}: {
  readonly version: string;
  readonly registryBaseUrl?: string;
  readonly fetchImpl?: FetchLike;
  readonly timeoutMs?: number;
},): Promise<PlaywrightImageLookup> {
  /**
   Address requested.
   */
  const url = manifestAddress({
    registryBaseUrl,
    tag: `v${version}-noble`,
  },);
  /**
   The response, or why the request failed.
   */
  const requested = await requestManifest({
    url,
    fetchImpl,
    timeoutMs,
  },);
  if (!requested.ok) {
    return {
      kind: 'unanswered',
      reason: requested.reason,
    };
  }
  /**
   The response the registry answered.
   */
  const { value: response, } = requested;
  if (response.status === HTTP_NOT_FOUND) {
    return {
      kind: 'no-image',
    };
  }
  if (response.status !== HTTP_OK) {
    return {
      kind: 'unanswered',
      reason: `the registry answered HTTP ${String(response.status,)} for ${url}`,
    };
  }
  /**
   The bytes of the answer, or why they could not be read.
   */
  const bodyBytes = await readBody({
    response,
    url,
  },);
  if (!bodyBytes.ok) {
    return {
      kind: 'unanswered',
      reason: bodyBytes.reason,
    };
  }
  /**
   The parsed answer, or why it is not JSON.
   */
  const parsed = parseBody({
    bytes: bodyBytes.value,
    url,
  },);
  if (!parsed.ok) {
    return {
      kind: 'unanswered',
      reason: parsed.reason,
    };
  }
  if (!isManifestList(parsed.value,)) {
    return {
      kind: 'unanswered',
      reason: `${url} did not answer a multi-platform manifest list`,
    };
  }
  /**
   Digest computed from the bytes the registry answered.
   */
  const digest = digestOf(bodyBytes.value,);
  /**
   Digest the registry named in its header, absent when the registry sent none.
   */
  const headerDigest = response.headers
    .get(
    'docker-content-digest',
    );
  if ((headerDigest !== null) && (headerDigest.trim() !== digest)) {
    return {
      kind: 'unanswered',
      reason: `${url} named digest ${headerDigest.trim()} but its body hashes to ${digest}`,
    };
  }
  return {
    kind: 'found',
    digest,
  };
}

//endregion Resolving one release
