/**
 Resolve and cache the latest published `toml-test` release executable for the
 conformance runner.

 The GitHub release API supplies the current tag, download URL, and published
 SHA-256 digest. The executable is cached under
 `node_modules/.monochromatic/toml-test/<tag>`, so a changed release is fetched
 once per checkout and an unchanged one runs from disk.

 @module
 */

import {
  createHash,
} from 'node:crypto';
import {
  chmod,
  mkdir,
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import {
  fileURLToPath,
} from 'node:url';
import {
  promisify,
} from 'node:util';
import {
  gunzip,
} from 'node:zlib';

import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

//region Names, paths and bounds

/**
 Repository root four levels above this package's `src` folder.
 */
const REPOSITORY_ROOT = fileURLToPath(
  new URL(
    '../../../../',
    import.meta.url,
  ),
);

/**
 GitHub API endpoint naming the latest `toml-test` release.
 */
const RELEASE_API_URL = 'https://api.github.com/repos/toml-lang/toml-test/releases/latest';

/**
 Header GitHub's release API requires on anonymous requests.
 */
const GITHUB_API_ACCEPT = 'application/vnd.github+json';

/**
 User agent GitHub requires on anonymous API and asset requests.
 */
const GITHUB_USER_AGENT = 'monochromatic-toml-edit-conformance';

/**
 Release asset platform spelling by Node platform.
 */
const ASSET_PLATFORM_BY_NODE: Readonly<Record<string, string>> = {
  darwin: 'darwin',
  linux: 'linux',
};

/**
 Release asset architecture spelling by Node architecture.
 */
const ASSET_ARCHITECTURE_BY_NODE: Readonly<Record<string, string>> = {
  arm64: 'arm64',
  x64: 'amd64',
};

/**
 Prefix of the GitHub-published SHA-256 digest field.
 */
const GITHUB_DIGEST_PREFIX = 'sha256:';

/**
 Executable permission bits for the cached runner.
 */
const EXECUTABLE_MODE = 0o755;

/**
 Suffix of the compressed release asset name.
 */
const COMPRESSED_ASSET_SUFFIX = '.gz';

/**
 Deadline for one release API or asset request in milliseconds.
 A release asset is about 2.7 MB and mise installed the same asset in 3.6 s
 on 2026-12-17; 60 s leaves room for a slower network without waiting forever.
 */
const REQUEST_TIMEOUT_MILLISECONDS = 60_000;

/**
 Absence signal for a release asset entry missing a required string field.
 */
const NOT_A_SELECTED_ASSET: unique symbol = Symbol('release asset lacks required string fields');

/**
 Absence signal for a release with no matching asset for this host.
 */
const NO_MATCHING_ASSET: unique symbol = Symbol('release lists no matching asset for this host');

//endregion Names, paths and bounds

//region Release asset selection

/**
 One release asset selected for this host.
 */
type SelectedReleaseAsset = {
  readonly name: string;
  readonly url: string;
  readonly digest: string;
};

/**
 Executable resolved from one GitHub release asset.
 */
export type RunnerAsset = {
  readonly binaryPath: string;
  readonly compressedUrl: string;
  readonly digest: string;
};

/**
 Validate one GitHub release asset entry.

 @param asset - element of the release response asset list

 @returns selected fields, or {@link NOT_A_SELECTED_ASSET} when a field is absent
 */
function assetOf({
  asset,
}: {
  readonly asset: Readonly<Record<string, unknown>>;
},): SelectedReleaseAsset | typeof NOT_A_SELECTED_ASSET {
  /**
   Asset file name, when the response carries one.
   */
  const { name, } = asset;
  if ((typeof name) !== 'string') return NOT_A_SELECTED_ASSET;
  /**
   Download URL, when the response carries one.
   */
  const { browser_download_url: url, } = asset;
  if ((typeof url) !== 'string') return NOT_A_SELECTED_ASSET;
  /**
   Published SHA-256 digest, when the response carries one.
   */
  const { digest, } = asset;
  if ((typeof digest) !== 'string') return NOT_A_SELECTED_ASSET;
  return {
    name,
    url,
    digest,
  };
}

/**
 Find the first release asset entry whose file name is `expectedName`.

 @param assets - release response asset elements

 @param expectedName - compressed asset file name this host needs

 @returns matching asset fields, or {@link NO_MATCHING_ASSET}
 */
function matchingAssetOf({
  assets,
  expectedName,
}: {
  readonly assets: readonly unknown[];
  readonly expectedName: string;
},): SelectedReleaseAsset | typeof NO_MATCHING_ASSET {
  return assets.reduce<SelectedReleaseAsset | typeof NO_MATCHING_ASSET>(
    /**
     Keeps the first matching asset and walks the rest without work.

     @param found - first matching asset seen so far, or the absence sentinel

     @param candidate - next asset element from the release response

     @returns matching asset, previous match, or the absence sentinel
     */
    function pickAsset(
      found,
      candidate,
    ) {
      if (found !== NO_MATCHING_ASSET) return found;
      if (!isRecord(candidate,)) return NO_MATCHING_ASSET;
      /**
       Validated fields of this candidate asset entry.
       */
      const parsed = assetOf({ asset: candidate, },);
      if ((typeof parsed) === 'symbol') return NO_MATCHING_ASSET;
      if (parsed.name === expectedName) return parsed;
      return NO_MATCHING_ASSET;
    },
    NO_MATCHING_ASSET,
  );
}

/**
 Select the release asset for this host from the latest release response.

 @param release - parsed response from the GitHub release API

 @returns selected release asset with its cache path and verified digest

 @throws When the response shape, host platform, or matching asset is absent
 */
function runnerAssetOf({
  release,
}: {
  readonly release: unknown;
},): RunnerAsset {
  if (!isRecord(release,))
    throw new Error('toml-test conformance: latest release response is not an object',);
  /**
   Release tag the latest release answers.
   */
  const { tag_name: tag, } = release;
  if ((typeof tag) !== 'string')
    throw new Error('toml-test conformance: latest release response names no tag',);
  /**
   Release asset entries from the latest release response.
   */
  const { assets, } = release;
  if (!Array.isArray(assets))
    throw new Error(`toml-test conformance: release ${tag} names no asset list`,);
  /**
   Release asset platform for this host.
   */
  const platform = ASSET_PLATFORM_BY_NODE[process.platform];
  /**
   Release asset architecture for this host.
   */
  const architecture = ASSET_ARCHITECTURE_BY_NODE[process.arch];
  if ((platform === undefined) || (architecture === undefined))
    throw new Error(`toml-test conformance: no release asset for ${process.platform}-${process.arch}`,);
  /**
   Compressed asset file name this host needs.
   */
  const expectedName = `toml-test-${tag}-${platform}-${architecture}${COMPRESSED_ASSET_SUFFIX}`;
  /**
   Matching asset entry, or {@link NO_MATCHING_ASSET}.
   */
  const selected = matchingAssetOf({
    assets,
    expectedName,
  },);
  if (selected === NO_MATCHING_ASSET)
    throw new Error(`toml-test conformance: release ${tag} publishes no ${expectedName}`,);
  /**
   Whether the published digest uses the expected SHA-256 prefix.
   */
  const hasDigest = selected.digest
    .startsWith(GITHUB_DIGEST_PREFIX,);
  if (!hasDigest)
    throw new Error(`toml-test conformance: release asset ${expectedName} carries no SHA-256 digest`,);
  /**
   Cache folder holding this release tag's executable.
   */
  const cacheDirectory = join(
    REPOSITORY_ROOT,
    'node_modules',
    '.monochromatic',
    'toml-test',
    tag,
  );
  /**
   Binary file name after decompression.
   */
  const binaryName = expectedName.slice(
    0,
    -COMPRESSED_ASSET_SUFFIX.length,
  );
  /**
   Digest hex value after the algorithm prefix.
   */
  const digest = selected.digest
    .slice(GITHUB_DIGEST_PREFIX.length,);
  return {
    binaryPath: join(
      cacheDirectory,
      binaryName,
    ),
    compressedUrl: selected.url,
    digest,
  };
}

//endregion Release asset selection

//region Download and cache

/**
 Fetch the latest release description from GitHub.

 @returns parsed JSON response body

 @throws When the request fails or answers a non-success status
 */
async function fetchLatestRelease(): Promise<unknown> {
  /**
   GitHub release API response for the latest release.
   */
  const response = await fetch(
    RELEASE_API_URL,
    {
      headers: {
        accept: GITHUB_API_ACCEPT,
        'user-agent': GITHUB_USER_AGENT,
      },
      signal: AbortSignal.timeout(REQUEST_TIMEOUT_MILLISECONDS,),
    },
  );
  if (!response.ok)
    throw new Error(`toml-test conformance: release API answered ${String(response.status,)}`,);
  return response.json();
}

/**
 Decompress one compressed runner asset through the asynchronous zlib API.

 @param compressed - gzip-compressed release asset bytes

 @returns decompressed executable bytes
 */
const gunzipBuffer: (buffer: Buffer) => Promise<Buffer> = promisify(gunzip,);

/**
 Ensure the selected runner executable is cached, downloading and verifying it
 when absent.

 @param asset - selected release asset description

 @throws When the download fails or its SHA-256 differs from the published digest
 */
async function ensureRunnerBinary({ asset, }: { readonly asset: RunnerAsset; },): Promise<void> {
  /**
   Metadata of a previously cached runner executable.
   */
  const cached = await stat(
    asset.binaryPath,
    { throwIfNoEntry: false, },
  );
  if ((cached !== undefined) && cached.isFile()) return;
  /**
   GitHub release asset download response.
   */
  const response = await fetch(
    asset.compressedUrl,
    {
      headers: { 'user-agent': GITHUB_USER_AGENT, },
      signal: AbortSignal.timeout(REQUEST_TIMEOUT_MILLISECONDS,),
    },
  );
  if (!response.ok)
    throw new Error(`toml-test conformance: runner download answered ${String(response.status,)}`,);
  /**
   Downloaded compressed asset bytes.
   */
  const compressed = Buffer.from(await response.arrayBuffer(),);
  /**
   Actual SHA-256 hex digest of the downloaded asset.
   */
  const actualDigest = createHash('sha256',)
    .update(compressed,)
    .digest('hex',);
  if (actualDigest !== asset.digest)
    throw new Error(`toml-test conformance: runner digest ${actualDigest} differs from published ${asset.digest}`,);
  /**
   Decompressed runner executable bytes.
   */
  const decompressed = await gunzipBuffer(compressed,);
  await mkdir(
    dirname(asset.binaryPath,),
    { recursive: true, },
  );
  await writeFile(
    asset.binaryPath,
    decompressed,
  );
  await chmod(
    asset.binaryPath,
    EXECUTABLE_MODE,
  );
}

/**
 Resolve the latest published runner, downloading it if needed.

 @returns cached executable path

 @example
 ```ts
 const runner = await resolveRunnerBinary();
 ```
 */
export async function resolveRunnerBinary(): Promise<string> {
  /**
   Latest release JSON response.
   */
  const release = await fetchLatestRelease();
  /**
   Selected release asset and cache paths.
   */
  const asset = runnerAssetOf({ release, },);
  await ensureRunnerBinary({ asset, },);
  return asset.binaryPath;
}

//endregion Download and cache
