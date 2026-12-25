/**
 The publish of the image check of `.github/workflows/pnpr-publish.yml`: one package's newest production archive, published into the
 disposable registry that runs the image to check, with this job's real GitHub workload identity, while every other write is
 refused. Nothing is published anywhere else: the production registry is only read.

 Imports only `node:` modules and a sibling that does, because the job installs no dependency.

 @module
 */

import assert from 'node:assert/strict';

import {
  DISPOSABLE_REGISTRY_ORIGIN,
  READY_DEADLINE_MILLISECONDS,
  READY_PAUSE_MILLISECONDS,
  waitUntilRegistryAnswers,
} from './disposable-registry.ts';

/**
 The production registry, which the check only reads an archive from, and the audience a publish token is asked for.
 */
export const PRODUCTION_REGISTRY_ORIGIN: string = 'https://pnpr.c.aquati.cat';

/**
 The package whose newest version the check copies into the disposable registry.
 */
export const IMAGE_CHECK_PACKAGE: string = '@monochromatic-dev/logger-core';

/**
 The status of an answer that gives what was asked for.
 */
const OK_STATUS = 200;

/**
 The status a registry refuses a write with that carries no credential.
 */
const UNAUTHORIZED_STATUS = 401;

/**
 The status a registry refuses a write with that the credential does not allow.
 */
const FORBIDDEN_STATUS = 403;

/**
 The status of a path a registry does not serve.
 */
const NOT_FOUND_STATUS = 404;

/**
 One field of an answer a registry or GitHub gave.

 @param value - the answer or a part of it

 @param key - the field

 @returns the field, or nothing for a value without it

 @example
 ```ts
 fieldOf({ value: { dist: {}, }, key: 'dist', },);
 ```
 */
function fieldOf({
  value,
  key,
}: {
  readonly value: unknown;
  readonly key: string;
},): unknown {
  if (((typeof value) !== 'object') || (value === null)) return undefined;
  return Reflect.get(
    value,
    key,
  );
}

/**
 A field that has to hold text.

 @param value - the answer or a part of it

 @param key - the field

 @returns the text

 @throws Error naming the field when it holds anything else

 @example
 ```ts
 textOf({ value: { latest: '1.0.0', }, key: 'latest', },);
 ```
 */
function textOf({
  value,
  key,
}: {
  readonly value: unknown;
  readonly key: string;
},): string {
  /**
   What the field holds.
   */
  const field = fieldOf({
    value,
    key,
  },);
  if ((typeof field) !== 'string') throw new Error(`the registry's answer holds no ${key}`,);
  return field;
}

/**
 What a registry's document says of one version.

 @param document - the package's document

 @param version - the version

 @returns what the document holds for it

 @example
 ```ts
 versionIn({ document, version: '1.0.0', },);
 ```
 */
function versionIn({
  document,
  version,
}: {
  readonly document: unknown;
  readonly version: string;
},): unknown {
  return fieldOf({
    value: fieldOf({
      value: document,
      key: 'versions',
    },),
    key: version,
  },);
}

/**
 Where a registry's document says a version's archive is.

 @param metadata - what the document holds for the version

 @returns the address

 @throws Error when the version names none

 @example
 ```ts
 archiveAddressOf(metadata,);
 ```
 */
function archiveAddressOf(metadata: unknown,): string {
  return textOf({
    value: fieldOf({
      value: metadata,
      key: 'dist',
    },),
    key: 'tarball',
  },);
}

/**
 Publishes the newest production archive of one package into the disposable registry with this job's workload identity, and
 checks that the registry refuses an anonymous write and a write outside its names, keeps the archive's bytes, and serves no
 metrics and no upstream package.

 @param environment - GitHub's `ACTIONS_ID_TOKEN_REQUEST_URL` and `ACTIONS_ID_TOKEN_REQUEST_TOKEN`

 @param say - where a line is printed; the token is printed once, in the command that masks it

 @param origin - the disposable registry

 @param source - the production registry, only read

 @param deadlineMilliseconds - how long the disposable registry may take to be ready

 @param pauseMilliseconds - the pause between two questions

 @throws Error when the registry is not ready in time or any of the answers is not the expected one

 @example
 ```ts
 await verifyImagePublish({ environment: process.env, say: console.log, },);
 ```
 */
export async function verifyImagePublish({
  environment,
  say,
  origin = DISPOSABLE_REGISTRY_ORIGIN,
  source = PRODUCTION_REGISTRY_ORIGIN,
  deadlineMilliseconds = READY_DEADLINE_MILLISECONDS,
  pauseMilliseconds = READY_PAUSE_MILLISECONDS,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
  readonly say: (line: string,) => void;
  readonly origin?: string;
  readonly source?: string;
  readonly deadlineMilliseconds?: number;
  readonly pauseMilliseconds?: number;
},): Promise<void> {
  /**
   Where the registry holds the package.
   */
  const route = `/npm/~monochromatic-dev/${encodeURIComponent(IMAGE_CHECK_PACKAGE,)}`;
  await waitUntilRegistryAnswers({
    origin,
    deadlineMilliseconds,
    pauseMilliseconds,
    refused: function sayStatus(status,) {
      say(`Waiting for readiness: HTTP ${String(status,)}`,);
    },
    unreachable: function sayWhy(why,) {
      say(`Waiting for readiness: ${why}`,);
    },
    timedOut: 'Disposable pnpr did not become ready within the probe deadline',
  },);
  /**
   What the production registry says of the package.
   */
  const originalResponse = await fetch(`${source}${route}`,);
  assert.equal(
    originalResponse.status,
    OK_STATUS,
  );
  /**
   Its document.
   */
  const original: unknown = await originalResponse.json();
  /**
   The newest version.
   */
  const version = textOf({
    value: fieldOf({
      value: original,
      key: 'dist-tags',
    },),
    key: 'latest',
  },);
  /**
   What the document says of that version.
   */
  const metadata = versionIn({
    document: original,
    version,
  },);
  /**
   The production registry's answer for the version's archive.
   */
  const archiveResponse = await fetch(archiveAddressOf(metadata,),);
  assert.equal(
    archiveResponse.status,
    OK_STATUS,
  );
  /**
   The archive's bytes.
   */
  const archive = Buffer.from(await archiveResponse.arrayBuffer(),);
  /**
   The archive's name in the publish, as npm names it: `<name>-<version>.tgz`. The registry's own address of the archive ends
   with `<name>@<version>`, which it refuses as a file name (run 51766923139 of the workflow).
   */
  const filename = `${IMAGE_CHECK_PACKAGE}-${version}.tgz`;
  /**
   GitHub's ID token request endpoint and its bearer, present only with `id-token: write`.
   */
  const {
    ACTIONS_ID_TOKEN_REQUEST_URL: requestUrl,
    ACTIONS_ID_TOKEN_REQUEST_TOKEN: requestToken,
  } = environment;
  if ((requestUrl === undefined) || (requestToken === undefined))
    throw new Error('no GitHub OIDC request environment; the job needs permissions id-token: write',);
  /**
   GitHub's ID token request.
   */
  const request = new URL(requestUrl,);
  request.searchParams
    .set(
    'audience',
    source,
    );
  /**
   GitHub's answer.
   */
  const tokenResponse = await fetch(
    request,
    {
      headers: {
        authorization: `bearer ${requestToken}`,
      },
    },
  );
  assert.equal(
    tokenResponse.status,
    OK_STATUS,
  );
  /**
   The token, not yet checked to be text.
   */
  const token = fieldOf({
    value: await tokenResponse.json(),
    key: 'value',
  },);
  if ((typeof token) !== 'string') throw new Error('GitHub\'s ID token answer holds no token',);
  // Masked before any later line could hold the credential.
  say(`::add-mask::${token}`,);
  /**
   The header of a workload publish.
   */
  const authorization = `Bearer pnpr_workload_${token}`;
  /**
   An anonymous write.
   */
  const denied = await fetch(
    `${origin}${route}`,
    {
      method: 'PUT',
      body: '{}',
    },
  );
  assert.equal(
    denied.status,
    UNAUTHORIZED_STATUS,
  );
  /**
   A write of a name the workload may not publish.
   */
  const outside = await fetch(
    `${origin}/npm/~monochromatic-dev/@monochromatic-dev%2Foidc-claims-probe`,
    {
      method: 'PUT',
      headers: { authorization, },
      body: '{}',
    },
  );
  assert.equal(
    outside.status,
    FORBIDDEN_STATUS,
  );
  /**
   The signed publish of the copied version.
   */
  const published = await fetch(
    `${origin}${route}`,
    {
      method: 'PUT',
      headers: {
        authorization,
        'content-type': 'application/json',
      },
      body: JSON.stringify({
        name: IMAGE_CHECK_PACKAGE,
        _id: IMAGE_CHECK_PACKAGE,
        'dist-tags': { latest: version, },
        versions: { [version]: metadata, },
        _attachments: {
          [filename]: {
            content_type: 'application/octet-stream',
            data: archive.toString('base64',),
            length: archive.length,
          },
        },
      },),
    },
  );
  assert.ok(
    published.ok,
    `Signed publish: HTTP ${String(published.status,)}: ${published.ok ? '' : await published.text()}`,
  );
  /**
   The disposable registry's answer for the package after the publish.
   */
  const copiedResponse = await fetch(`${origin}${route}`,);
  /**
   What it now says of the package.
   */
  const copied: unknown = await copiedResponse.json();
  /**
   The archive as the disposable registry serves it.
   */
  const downloaded = await fetch(
    archiveAddressOf(versionIn({
      document: copied,
      version,
    },),),
  );
  assert.equal(
    downloaded.status,
    OK_STATUS,
  );
  assert.deepEqual(
    Buffer.from(await downloaded.arrayBuffer(),),
    archive,
  );
  /**
   The registry's metrics, which it must not serve.
   */
  const metrics = await fetch(`${origin}/-/metrics`,);
  assert.equal(
    metrics.status,
    NOT_FOUND_STATUS,
  );
  /**
   A package of the public registry, which it must not proxy.
   */
  const upstream = await fetch(`${origin}/npm/left-pad`,);
  assert.equal(
    upstream.status,
    NOT_FOUND_STATUS,
  );
  say(`Verified ${IMAGE_CHECK_PACKAGE}@${version}: anonymous write rejected, off-target workload rejected, signed publish accepted, ${String(archive.length,)} archive bytes preserved, metrics and upstream proxy absent`,);
}
