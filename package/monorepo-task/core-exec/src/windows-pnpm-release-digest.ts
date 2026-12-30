/**
 The Windows x64 pnpm archive digest GitHub publishes on the pnpm release page, and the file path where the daily
 update records it for `mvm`'s Windows dev-tools recipe.

 `chromapm.lock.json` records no Windows archive row, and pnpm publishes no checksum file beside its release archives. It
 publishes each archive's SHA-256 as the GitHub release asset's digest
 (`https://github.com/pnpm/pnpm/releases/tag/v12.31.0` lists `sha256:...` beside every asset). The daily update records
 the locked release's digest in {@link WINDOWS_PNPM_CHECKSUM_PATH} before a bake; a checksum fetched at the same time as
 the archive proves an unbroken download and no more, so the recipe checks against the digest recorded when the daily
 update last moved the lock.

 @module
 */

//region Names and shapes

/**
 Repository-relative path of the checksum file the Windows dev-tools recipe reads.
 */
export const WINDOWS_PNPM_CHECKSUM_PATH = 'package/mvm/cli/src/windows-pnpm-win32-x64.sha256.json';

/**
 Repository the pnpm releases are published from.
 */
const PNPM_REPOSITORY = 'pnpm/pnpm';

/**
 File name of the Windows x64 pnpm archive in its release.
 */
export const PNPM_WINDOWS_ARCHIVE_NAME = 'pnpm-win32-x64.zip';

/**
 Prefix GitHub puts before an asset's SHA-256 digest.
 */
const SHA256_PREFIX = 'sha256:';

/**
 Count of lowercase hexadecimal digits in a SHA-256 digest.
 */
const SHA256_HEX_LENGTH = 64;

/**
 Lowercase hexadecimal digits a SHA-256 digest is made of.
 */
const HEX_DIGITS = '0123456789abcdef';

/**
 Answer of GitHub for a request that succeeded.
 */
const HTTP_OK = 200;

/**
 Longest one GitHub request may take, in milliseconds.
 */
export const WINDOWS_PNPM_CHECKSUM_REQUEST_TIMEOUT_MS = 30_000;

/**
 How this module fetches a URL, defaulting to Node's own `fetch`.
 */
export type WindowsPnpmChecksumFetch = (
  url: string,
  init?: RequestInit,
) => Promise<Response>;

/**
 The pnpm release and Windows x64 archive SHA-256 one checksum file records.
 */
export type WindowsPnpmArchiveChecksum = {
  /**
   The pnpm version the checksum belongs to.
   */
  readonly release: string;
  /**
   Lowercase hexadecimal SHA-256 of the release's `pnpm-win32-x64.zip`.
   */
  readonly sha256: string;
};

//endregion Names and shapes

//region Reading the release page

/**
 Whether a value is an object whose fields can be read by name.

 @param value - the value to check

 @returns true when the value is a non-null object

 @example
 ```ts
 isRecord({ version: '1.0.0', }); // true
 ```
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null);
}

/**
 Whether a text is 64 lowercase hexadecimal digits.

 @param text - candidate SHA-256 digest

 @returns true when every character is a lowercase hexadecimal digit and there are 64

 @example
 ```ts
 isLowerHexSha256(`${'0'.repeat(64)}`); // true
 ```
 */
export function isLowerHexSha256(text: string,): boolean {
  if (text.length !== SHA256_HEX_LENGTH) return false;
  for (const character of text) {
    if (!HEX_DIGITS.includes(character,)) return false;
  }
  return true;
}

/**
 The lowercase hexadecimal SHA-256 in GitHub's asset digest text.

 @param digest - the release asset's `digest` field

 @param release - the pnpm release the answer is about, for the refusal

 @returns the 64 lowercase hex digits after `sha256:`

 @throws {@link Error} When the digest is absent or not a SHA-256 digest

 @example
 ```ts
 const sha256 = sha256FromAssetDigest({ digest: `sha256:${'0'.repeat(64)}`, release: '12.31.0', });
 ```
 */
function sha256FromAssetDigest({
  digest,
  release,
}: {
  readonly digest: unknown;
  readonly release: string;
},): string {
  if (((typeof digest) !== 'string') || (!digest.startsWith(SHA256_PREFIX,))) {
    throw new Error(
      `GitHub's answer for pnpm ${release} carries no sha256 asset digest for ${PNPM_WINDOWS_ARCHIVE_NAME}, so `
        + `${WINDOWS_PNPM_CHECKSUM_PATH} was left as it was`,
    );
  }
  /**
   The hexadecimal digits after the prefix.
   */
  const hex = digest.slice(SHA256_PREFIX.length,);
  if (!isLowerHexSha256(hex,)) {
    throw new Error(
      `GitHub's answer for pnpm ${release} carries a malformed SHA-256 digest for `
        + `${PNPM_WINDOWS_ARCHIVE_NAME}: ${digest}`,
    );
  }
  return hex;
}

/**
 Fetches one release page from GitHub.

 @param url - release page address

 @param fetchImpl - fetch implementation

 @param timeoutMs - longest the request may take

 @param release - pnpm release, for the refusal

 @returns the response

 @throws {@link Error} When the request fails
 */
async function releasePageOf({
  url,
  fetchImpl,
  timeoutMs,
  release,
}: {
  readonly url: string;
  readonly fetchImpl: WindowsPnpmChecksumFetch;
  readonly timeoutMs: number;
  readonly release: string;
},): Promise<Response> {
  try {
    return await fetchImpl(
      url,
      {
        headers: {
          Accept: 'application/vnd.github+json',
          'User-Agent': 'Monochromatic-windows-pnpm-checksum',
        },
        redirect: 'follow',
        signal: AbortSignal.timeout(timeoutMs,),
      },
    );
  }
  catch (error: unknown) {
    throw new Error(
      `the release page of pnpm ${release} could not be read at ${url}: ${String(error,)}`,
      { cause: error, },
    );
  }
}

/**
 Reads a release page response's text.

 @param response - GitHub's answer

 @param url - release page address

 @param release - pnpm release, for the refusal

 @returns the response text

 @throws {@link Error} When the body cannot be read
 */
async function responseTextOf({
  response,
  url,
  release,
}: {
  readonly response: Response;
  readonly url: string;
  readonly release: string;
},): Promise<string> {
  try {
    return await response.text();
  }
  catch (error: unknown) {
    throw new Error(
      `the release page of pnpm ${release} at ${url} could not be read after GitHub answered: ${String(error,)}`,
      { cause: error, },
    );
  }
}

/**
 Parses a release page's text as JSON.

 @param text - the release page text

 @param url - release page address

 @param release - pnpm release, for the refusal

 @returns the parsed value, whose shape the caller checks

 @throws {@link Error} When the text is not JSON
 */
function parsedReleasePageOf({
  text,
  url,
  release,
}: {
  readonly text: string;
  readonly url: string;
  readonly release: string;
},): unknown {
  try {
    return JSON.parse(text,);
  }
  catch (error: unknown) {
    throw new Error(
      `GitHub's answer for pnpm ${release} at ${url} is not JSON: ${String(error,)}`,
      { cause: error, },
    );
  }
}

/**
 Fetches the locked pnpm release's Windows x64 archive digest from GitHub.

 @param release - the pnpm version the lock names

 @param fetchImpl - fetch implementation, defaulting to Node's own `fetch`

 @param timeoutMs - longest the request may take

 @returns the archive's lowercase hexadecimal SHA-256

 @throws {@link Error} When the request fails, GitHub answers another status, the answer is unreadable, or it lists no
 `pnpm-win32-x64.zip` asset with a SHA-256 digest

 @example
 ```ts
 const sha256 = await publishedPnpmWindowsSha256({ release: '12.31.0', });
 ```
 */
export async function publishedPnpmWindowsSha256({
  release,
  fetchImpl = fetch,
  timeoutMs = WINDOWS_PNPM_CHECKSUM_REQUEST_TIMEOUT_MS,
}: {
  readonly release: string;
  readonly fetchImpl?: WindowsPnpmChecksumFetch;
  readonly timeoutMs?: number;
},): Promise<string> {
  /**
   The release page whose asset list carries the digest.
   */
  const url = `https://api.github.com/repos/${PNPM_REPOSITORY}/releases/tags/v${release}`;
  /**
   The release page's answer.
   */
  const response = await releasePageOf({
    url,
    fetchImpl,
    timeoutMs,
    release,
  },);
  if (response.status !== HTTP_OK) {
    throw new Error(
      `GitHub answered HTTP ${String(response.status,)} for the release page of pnpm ${release} at ${url}, so the `
        + `SHA-256 of ${PNPM_WINDOWS_ARCHIVE_NAME} is unknown and ${WINDOWS_PNPM_CHECKSUM_PATH} was left as it was`,
    );
  }
  /**
   The release page's text.
   */
  const text = await responseTextOf({
    response,
    url,
    release,
  },);
  /**
   The parsed release page, whose shape this function checks.
   */
  const parsed = parsedReleasePageOf({
    text,
    url,
    release,
  },);
  if (!isRecord(parsed,)) {
    throw new Error(
      `GitHub's answer for pnpm ${release} at ${url} is not a release page, so the SHA-256 of `
        + `${PNPM_WINDOWS_ARCHIVE_NAME} is unknown`,
    );
  }
  /**
   The release page's asset list.
   */
  const { assets, } = parsed;
  if (!Array.isArray(assets,)) {
    throw new Error(
      `GitHub's answer for pnpm ${release} at ${url} lists no assets, so the SHA-256 of ${PNPM_WINDOWS_ARCHIVE_NAME} `
        + 'is unknown',
    );
  }
  for (const asset of assets) {
    if (!isRecord(asset,)) continue;
    if (asset.name !== PNPM_WINDOWS_ARCHIVE_NAME) continue;
    return sha256FromAssetDigest({
      digest: asset.digest,
      release,
    },);
  }
  throw new Error(
    `the release page of pnpm ${release} at ${url} lists no ${PNPM_WINDOWS_ARCHIVE_NAME} asset, so `
      + `${WINDOWS_PNPM_CHECKSUM_PATH} was left as it was`,
  );
}

//endregion Reading the release page
