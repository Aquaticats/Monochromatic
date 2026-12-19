import {
  mkdtemp,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { readEnvLocalJson, } from '@monochromatic-dev/env-local-json-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { scratchParent, } from '@monochromatic-dev/scratch-parent/ts';
import spawn from 'nano-spawn';

import { planPackageBuild, } from './build-plan.ts';
import {
  fieldOf,
  isJsonRecord,
} from './json-shape.ts';
import { inspectPackedTarball, } from './packed-tarball.ts';
import {
  prepareManifestForPnpr,
  type PnprPublishTarget,
} from './publish-plan.ts';
import {
  REPOSITORY_ROOT,
  type WorkspaceEntry,
} from './registry-read.ts';

//region Build, pack, token, publish

/**
 Logger root for per-package publish steps.
 */
const moduleLogger = tagged({ tag: 'pnpr-publish-steps', },);

/**
 Entry point of the repository's task CLI. Spawned through the current node, not through a launcher on `PATH`,
 so a local dry run does not depend on a shim. The Pants target that does the same build is
 `pants --no-pantsd export-codegen //<dir>:build`.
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
 Builds a package through its `task.ts` `build` task when it declares one.

 @param entry - Workspace package to build.

 @throws {@link MissingCiBuildTaskError} when the package declares a build only in `mise.toml`, which CI cannot run.

 @throws {@link MiseTomlParseError} when the package's `mise.toml` is not valid TOML.

 @throws {@link BuiltFilesWithoutBuildTaskError} when the manifest points at built files and no file declares a build task.

 @example
 ```ts
 await buildIfDeclared({ entry });
 ```
 */
export async function buildIfDeclared({ entry, }: { readonly entry: WorkspaceEntry; },): Promise<void> {
  /**
   How this package builds.
   */
  const plan = await planPackageBuild({
    packageDirectory: join(
      REPOSITORY_ROOT,
      entry.directory,
    ),
    directory: entry.directory,
  },);
  if (plan.kind === 'none') {
    moduleLogger.info(`${entry.name}: no build task; packing sources as-is`,);
    return;
  }
  moduleLogger.info(`${entry.name}: pants --no-pantsd export-codegen //${entry.directory}:build`,);
  await spawn(
    process.execPath,
    [
      TASK_CLI_ENTRY,
      `//${entry.directory}:build`,
    ],
    {
      cwd: REPOSITORY_ROOT,
      stdio: 'inherit',
    },
  );
}

/**
 Packs a package with pnpm, rewrites the manifest inside the tarball for pnpr,
 and refuses the result when its manifest names an entry file the archive lacks,
 so the worktree itself is never modified.

 @param entry - Workspace package to pack.

 @returns Path of the rewritten tarball.

 @throws PackedTarballEntryError when the rewritten archive lacks a file its packed manifest names.

 @throws Error when pnpm writes no tarball or the packed manifest is not an object.

 @example
 ```ts
 await packForPnpr({ entry });
 ```
 */
export async function packForPnpr({ entry, }: { readonly entry: WorkspaceEntry; },): Promise<string> {
  /**
   Scratch directory for this package's tarballs.
   */
  const scratch = await mkdtemp(join(
    await scratchParent({ name: 'pnpr', },),
    'pnpr-pack-',
  ),);
  await spawn(
    'pnpm',
    [
      'pack',
      '--pack-destination',
      scratch,
    ],
    { cwd: join(
      REPOSITORY_ROOT,
      entry.directory,
    ), },
  );
  /**
   Tarball pnpm wrote.
   */
  const packed = (await readdir(scratch,)).find(function isTarball(file,) {
    return file.endsWith('.tgz',);
  },);
  if (packed === undefined)
    throw new Error(`pnpm pack wrote no tarball for ${entry.name}`,);
  /**
   Extraction directory holding the `package/` root.
   */
  const extracted = await mkdtemp(join(
    scratch,
    'extract-',
  ),);
  await spawn(
    'tar',
    [
      '--extract',
      '--gzip',
      '--file',
      join(
        scratch,
        packed,
      ),
      '--directory',
      extracted,
    ],
  );
  /**
   Packed manifest path.
   */
  const manifestPath = join(
    extracted,
    'package',
    'package.json',
  );
  /**
   Manifest as packed, with workspace specifiers already rewritten by pnpm.
   */
  const packedManifest: unknown = JSON.parse(await readFile(
    manifestPath,
    'utf8',
  ),);
  if (!isJsonRecord(packedManifest,))
    throw new Error(`packed manifest for ${entry.name} is not an object`,);
  await writeFile(
    manifestPath,
    `${JSON.stringify(
      prepareManifestForPnpr(packedManifest,),
      null,
      2,
    )}\n`,
  );
  /**
   Rewritten tarball path.
   */
  const rewritten = join(
    scratch,
    `pnpr-${packed}`,
  );
  await spawn(
    'tar',
    [
      '--create',
      '--gzip',
      '--file',
      rewritten,
      '--directory',
      extracted,
      'package',
    ],
  );
  await inspectPackedTarball({ tarball: rewritten, },);
  return rewritten;
}

/**
 Environment variable name holding the local test-registry credential, which the environment
 or the repository's encrypted `.env.local.json` may supply.
 */
const LOCAL_PUBLISH_TOKEN_NAME = 'PNPR_PUBLISH_TOKEN';

/**
 Obtains a pnpr workload credential from GitHub Actions, or a local test-registry token from
 the environment or the repository's encrypted `.env.local.json`.

 @param audience - OIDC audience configured in pnpr.

 @returns Registry token.

 @throws Error outside Actions when no local token is set, when GitHub answers with a non-success
 status, or when its body carries no string `value`.

 @example
 ```ts
 await requestPublishToken({ audience: 'https://pnpr.c.aquati.cat' });
 ```
 */
export async function requestPublishToken({
  audience,
  env = process.env,
  readStore = readEnvLocalJson,
}: {
  readonly audience: string;
  readonly env?: Readonly<NodeJS.ProcessEnv>;
  readonly readStore?: typeof readEnvLocalJson;
},): Promise<string> {
  /**
   Tokens the encrypted store supplied for names the environment lacked.
   */
  const { values: storedTokens, } = await readStore({
    keys: [LOCAL_PUBLISH_TOKEN_NAME,],
    cwd: REPOSITORY_ROOT,
    env,
  },);
  /**
   Local-test token, never set in CI; the environment keeps precedence over the store.
   */
  const override = storedTokens[LOCAL_PUBLISH_TOKEN_NAME]
    ?? env[LOCAL_PUBLISH_TOKEN_NAME];
  if ((override !== undefined) && (override.trim() !== ''))
    return override;
  /**
   GitHub's ID token request endpoint and bearer, present only with `id-token: write`.
   */
  const {
    ACTIONS_ID_TOKEN_REQUEST_URL: requestUrl,
    ACTIONS_ID_TOKEN_REQUEST_TOKEN: requestToken,
  } = env;
  if ((requestUrl === undefined) || (requestToken === undefined))
    throw new Error('no GitHub OIDC request environment; the job needs permissions id-token: write',);
  /**
   GitHub ID token response.
   */
  const response = await fetch(
    `${requestUrl}&audience=${encodeURIComponent(audience,)}`,
    {
      headers: { authorization: `bearer ${requestToken}`, },
    },
  );
  // A refusal can carry an HTML proxy page rather than JSON, so the status is reported before the body is parsed.
  if (!response.ok)
    throw new Error(`GitHub ID token request failed with HTTP ${response.status}`,);
  /**
   Token value from GitHub, untrusted until narrowed.
   */
  const value = fieldOf({
    value: await response.json(),
    key: 'value',
  },);
  if ((typeof value) !== 'string')
    throw new Error('GitHub ID token response carries no string value',);
  // Mask before any later log line could echo the credential.
  console.log(`::add-mask::${value}`,);
  return `pnpr_workload_${value}`;
}

/**
 Publishes a tarball to the hosted registry path the workload credential allows.

 @param tarball - Rewritten tarball path.

 @param target - Registry target from config.

 @param origin - Registry origin to publish to.

 @param tag - Dist-tag for this version.

 @param token - Registry credential.

 @example
 ```ts
 await publishTarball({ tarball, target, origin, tag: 'latest', token });
 ```
 */
export async function publishTarball(
  {
    tarball,
    target,
    origin,
    tag,
    token,
  }: {
    readonly tarball: string;
    readonly target: PnprPublishTarget;
    readonly origin: string;
    readonly tag: string;
    readonly token: string;
  },
): Promise<void> {
  /**
   Named hosted registry URL under the ecosystem prefix the 0.1.0-alpha.16 base mounts npm at.
   */
  const registry = new URL(`${origin}/npm/~${target.registryName}/`,);
  /**
   Per-run npm userconfig referencing the token through the environment, so it never reaches disk.
   */
  const userconfig = join(
    await mkdtemp(join(
      await scratchParent({ name: 'pnpr', },),
      'pnpr-npmrc-',
    ),),
    '.npmrc',
  );
  await writeFile(
    userconfig,
    `//${registry.host}${registry.pathname}:_authToken=\${NODE_AUTH_TOKEN}\n`,
  );
  /**
   Child environment without GitHub's ID token request variables:
   npm's CI OIDC exchange would otherwise post the GitHub ID token to pnpr's absent npm exchange endpoint.
   */
  const {
    ACTIONS_ID_TOKEN_REQUEST_URL: _requestUrl,
    ACTIONS_ID_TOKEN_REQUEST_TOKEN: _requestToken,
    ...inheritedEnvironment
  } = process.env;
  try {
    /**
     Completed publish with npm's captured output.
     */
    const result = await spawn(
      'npm',
      [
        'publish',
        tarball,
        '--registry',
        registry.href,
        '--tag',
        tag,
        '--provenance=false',
        '--userconfig',
        userconfig,
      ],
      {
        env: {
          ...inheritedEnvironment,
          NODE_AUTH_TOKEN: token,
        },
      // Output is captured rather than inherited so the caller can recognize an `E403` refusal and retry it.
        stdin: 'ignore',
      },
    );
    moduleLogger.info(result.output,);
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('output' in error))
      moduleLogger.error(String(error.output,),);
    throw error;
  }
}

//endregion Build, pack, token, publish
