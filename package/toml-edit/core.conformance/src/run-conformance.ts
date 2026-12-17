/**
 Run the upstream `toml-test` suite against this package's decode and encode
 adapters for TOML 1.0 and 1.1.

 The runner is resolved from the latest GitHub release and cached under
 `node_modules/.monochromatic/toml-test`, so the task needs neither mise nor an
 old npm wrapper and still follows the moving upstream corpus. The release
 asset's SHA-256 digest, published by the GitHub release API, is checked before
 the binary runs.

 @module
 */

import {
  spawnSync,
} from 'node:child_process';
import {
  createHash,
} from 'node:crypto';
import {
  chmodSync,
  existsSync,
  mkdirSync,
  writeFileSync,
} from 'node:fs';
import {
  dirname,
  join,
} from 'node:path';
import {
  fileURLToPath,
} from 'node:url';
import {
  gunzipSync,
} from 'node:zlib';

import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

//region Names, paths and bounds

/**
 Repository root four levels above this package's `src` folder.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Source folder holding the two adapter entry points.
 */
const ADAPTER_DIRECTORY = join(
  REPOSITORY_ROOT,
  'package',
  'toml-edit',
  'core.conformance',
  'src',
);

/**
 Source entry of the mise-free task CLI, used to build the runtime package the
 adapters import.
 */
const TASK_CLI_ENTRY = join(
  REPOSITORY_ROOT,
  'package',
  'monorepo-task',
  'cli',
  'src',
  'run.ts',
);

/**
 Task that builds the runtime package before the adapters import its artifact.
 */
const RUNTIME_BUILD_TASK = '//package/toml-edit/core:build';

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
 TOML adapter selector and matching `toml-test` version label for each run.
 */
const TOML_VERSIONS: readonly {
  readonly adapterVersion: string;
  readonly runnerVersion: string;
}[] = [
  { adapterVersion: '1.0', runnerVersion: '1.0', },
  { adapterVersion: '1.1', runnerVersion: '1.1', },
];

/**
 Per-case timeout passed to the runner, because each case starts a fresh Node
 adapter process.
 */
const RUNNER_CASE_TIMEOUT = '30s';

/**
 Prefix of the GitHub-published SHA-256 digest field.
 */
const GITHUB_DIGEST_PREFIX = 'sha256:';

/**
 Environment shared by every runner call: silence the package's CRLF warning
 and any mise shim warning so clean adapter runs keep standard error empty.
 */
const RUNNER_ENVIRONMENT: NodeJS.ProcessEnv = {
  ...process.env,
  MISE_LOG_LEVEL: 'error',
  MONOCHROMATIC_WARN: 'false',
};

//endregion Names, paths and bounds

//region Release asset resolution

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
type RunnerAsset = {
  readonly binaryPath: string;
  readonly compressedUrl: string;
  readonly digest: string;
};

/**
 Validate one GitHub release asset entry.

 @param asset - element of the release response asset list

 @returns selected fields, or no entry when any required field is absent
 */
function assetOf({
  asset,
}: {
  readonly asset: Readonly<Record<string, unknown>>;
},): SelectedReleaseAsset | undefined {
  const {
    name,
    browser_download_url: url,
    digest,
  } = asset;
  if ((typeof name) !== 'string') return undefined;
  if ((typeof url) !== 'string') return undefined;
  if ((typeof digest) !== 'string') return undefined;
  return {
    name,
    url,
    digest,
  };
}

/**
 Cache folder holding one release tag's executable.

 @param tag - release tag such as `v2.2.0`

 @returns absolute cache folder for the tag
 */
function cacheDirectoryOf({ tag, }: { readonly tag: string; },): string {
  return join(
    REPOSITORY_ROOT,
    'node_modules',
    '.monochromatic',
    'toml-test',
    tag,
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
  const { tag_name: tag, assets, } = release;
  if ((typeof tag) !== 'string')
    throw new Error('toml-test conformance: latest release response names no tag',);
  if (!Array.isArray(assets,))
    throw new Error(`toml-test conformance: release ${tag} names no asset list`,);
  const platform = ASSET_PLATFORM_BY_NODE[process.platform];
  const architecture = ASSET_ARCHITECTURE_BY_NODE[process.arch];
  if ((platform === undefined) || (architecture === undefined))
    throw new Error(`toml-test conformance: no release asset for ${process.platform}-${process.arch}`,);
  const expectedName = `toml-test-${tag}-${platform}-${architecture}.gz`;
  let selected: SelectedReleaseAsset | undefined;
  for (const candidate of assets) {
    if (!isRecord(candidate,)) continue;
    const parsed = assetOf({ asset: candidate, },);
    if ((parsed !== undefined) && (parsed.name === expectedName)) {
      selected = parsed;
      break;
    }
  }
  if ((selected === undefined) || !selected.digest.startsWith(GITHUB_DIGEST_PREFIX,))
    throw new Error(`toml-test conformance: release ${tag} publishes no ${expectedName} with a SHA-256 digest`,);
  const cacheDirectory = cacheDirectoryOf({ tag, },);
  return {
    binaryPath: join(cacheDirectory, expectedName.slice(0, -'.gz'.length,),),
    compressedUrl: selected.url,
    digest: selected.digest.slice(GITHUB_DIGEST_PREFIX.length,),
  };
}

/**
 Fetch the latest release description from GitHub.

 @returns parsed JSON response body

 @throws When the request fails or answers a non-success status
 */
async function fetchLatestRelease(): Promise<unknown> {
  const response = await fetch(RELEASE_API_URL, {
    headers: {
      accept: GITHUB_API_ACCEPT,
      'user-agent': GITHUB_USER_AGENT,
    },
  },);
  if (!response.ok)
    throw new Error(`toml-test conformance: release API answered ${String(response.status,)}`,);
  return response.json();
}

/**
 Ensure the selected runner executable is cached, downloading and verifying it
 when absent.

 @param asset - selected release asset description

 @throws When the download fails or its SHA-256 differs from the published digest
 */
async function ensureRunnerBinary({ asset, }: { readonly asset: RunnerAsset; },): Promise<void> {
  if (existsSync(asset.binaryPath,)) return;
  const response = await fetch(asset.compressedUrl, {
    headers: { 'user-agent': GITHUB_USER_AGENT, },
  },);
  if (!response.ok)
    throw new Error(`toml-test conformance: runner download answered ${String(response.status,)}`,);
  const compressed = Buffer.from(await response.arrayBuffer(),);
  const actualDigest = createHash('sha256',)
    .update(compressed,)
    .digest('hex',);
  if (actualDigest !== asset.digest)
    throw new Error(`toml-test conformance: runner digest ${actualDigest} differs from published ${asset.digest}`,);
  mkdirSync(dirname(asset.binaryPath,), { recursive: true, },);
  writeFileSync(
    asset.binaryPath,
    gunzipSync(compressed,),
  );
  chmodSync(asset.binaryPath, 0o755,);
}

/**
 Resolve the latest published runner, downloading it if needed.

 @returns cached executable path
 */
async function resolveRunnerBinary(): Promise<string> {
  const release = await fetchLatestRelease();
  const asset = runnerAssetOf({ release, },);
  await ensureRunnerBinary({ asset, },);
  return asset.binaryPath;
}

//endregion Release asset resolution

//region Build and runner invocation

/**
 Build the runtime package whose built entry the adapters import.

 @throws When the build exits nonzero or cannot start
 */
function buildRuntimePackage(): void {
  const result = spawnSync(
    process.execPath,
    [
      TASK_CLI_ENTRY,
      RUNTIME_BUILD_TASK,
    ],
    {
      stdio: 'inherit',
      env: { ...process.env, TASK_CLI_CHILD: '1', },
    },
  );
  if (result.error !== undefined)
    throw result.error;
  if (result.status !== 0)
    throw new Error(`toml-test conformance: runtime build failed with status ${String(result.status,)}`,);
}

/**
 Run the resolved runner with inherited streams and reject on a nonzero status.

 @param runnerPath - cached runner executable
 @param argumentsAfterRunner - arguments passed to the runner
 @param label - run label used in the thrown diagnostic

 @throws When the runner cannot start or ends nonzero
 */
function runRunner({
  runnerPath,
  argumentsAfterRunner,
  label,
}: {
  readonly runnerPath: string;
  readonly argumentsAfterRunner: readonly string[];
  readonly label: string;
},): void {
  const result = spawnSync(
    runnerPath,
    [...argumentsAfterRunner,],
    {
      stdio: 'inherit',
      env: RUNNER_ENVIRONMENT,
    },
  );
  if (result.error !== undefined)
    throw result.error;
  if (result.status !== 0)
    throw new Error(`toml-test conformance: ${label} failed with status ${String(result.status,)}`,);
}

/**
 Run the decoder and encoder adapters for one TOML version.

 @param runnerPath - cached runner executable
 @param adapterVersion - version label passed to the adapter
 @param runnerVersion - version label passed to the runner
 */
function runVersion({
  runnerPath,
  adapterVersion,
  runnerVersion,
}: {
  readonly runnerPath: string;
  readonly adapterVersion: string;
  readonly runnerVersion: string;
},): void {
  console.log(`toml-test conformance: TOML ${runnerVersion}`,);
  runRunner({
    runnerPath,
    label: `TOML ${runnerVersion}`,
    argumentsAfterRunner: [
      'test',
      `-decoder=node ${join(
        ADAPTER_DIRECTORY,
        'decode.ts',
      )} ${adapterVersion}`,
      `-encoder=node ${join(
        ADAPTER_DIRECTORY,
        'encode.ts',
      )} ${adapterVersion}`,
      `-toml=${runnerVersion}`,
      `-timeout=${RUNNER_CASE_TIMEOUT}`,
    ],
  },);
}

//endregion Build and runner invocation

buildRuntimePackage();
const runnerPath = await resolveRunnerBinary();
runRunner({
  runnerPath,
  label: 'version',
  argumentsAfterRunner: ['version',],
},);
for (const version of TOML_VERSIONS) {
  runVersion({
    runnerPath,
    ...version,
  },);
}
console.log('toml-test conformance: all decoder, encoder, and invalid cases passed for 1.0 and 1.1',);
