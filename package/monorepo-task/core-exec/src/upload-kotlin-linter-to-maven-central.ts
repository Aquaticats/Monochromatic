#!/usr/bin/env node

/**
 The "Upload and publish through Sonatype" step of `.github/workflows/kotlin-linter-publish.yml`: uploads the signed
 bundle to Maven Central, which publishes it and never takes it back, and waits until Sonatype says so.

 Reads `MAVEN_CENTRAL_USERNAME`, `MAVEN_CENTRAL_PASSWORD` and `VERSION`, and appends one line to
 `GITHUB_STEP_SUMMARY` when that is set. It ends with status 1 when a variable is missing or empty, the upload or a
 status request is refused, Sonatype answers no deployment id, the deployment fails, or it has not published after the
 last status request.

 A dry run never starts it: the workflow's `if` on the step holds it back.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/upload-kotlin-linter-to-maven-central.ts
 ```
 */

import {
  appendFile,
  readFile,
} from 'node:fs/promises';
import { basename, } from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';

import {
  jsonAt,
  rawJsonTextOrEmpty,
  requiredEnvironment,
  runStep,
  say,
} from './github-actions-step-support.ts';
import {
  ARTIFACT_ID,
  bundlePathOf,
  GROUP_ID,
  MAXIMUM_STATUS_ATTEMPTS,
  STATUS_INTERVAL_MILLISECONDS,
} from './kotlin-linter-release-rules.ts';

/**
 The Central Publisher API.
 */
const PUBLISHER_API = 'https://central.sonatype.com/api/v1/publisher';

/**
 A variable the upload cannot work without.

 @param name - Variable name

 @returns Its value

 @throws {@link Error} When it is empty

 @example
 ```ts
 const version = filledEnvironment('VERSION');
 ```
 */
function filledEnvironment(name: string,): string {
  /**
   The value, which may be empty.
   */
  const value = requiredEnvironment(name,);
  if (value === '')
    throw new Error(`${name} is not set`,);
  return value;
}

/**
 Sends the bundle.

 @param bundlePath - Bundle to send

 @param version - Version it holds

 @param authorization - The `Authorization` header

 @returns The deployment id Sonatype gave

 @throws {@link Error} When the upload is refused or no id comes back

 @example
 ```ts
 const id = await upload({ bundlePath, version: '1.2.3', authorization, });
 ```
 */
async function upload(
  {
    bundlePath,
    version,
    authorization,
  }: {
    readonly bundlePath: string;
    readonly version: string;
    readonly authorization: string;
  },
): Promise<string> {
  /**
   The multipart body, whose one part is the bundle.
   */
  const form = new FormData();
  form.append(
    'bundle',
    new Blob(
      [await readFile(bundlePath,),],
      { type: 'application/octet-stream', },
    ),
    basename(bundlePath,),
  );
  /**
   Where the bundle goes, publishing as soon as it validates.
   */
  const url = new URL(`${PUBLISHER_API}/upload`,);
  /**
   The address's query.
   */
  const query = url.searchParams;
  query.set(
    'name',
    `${GROUP_ID}:${ARTIFACT_ID}:${version}`,
  );
  query.set(
    'publishingType',
    'AUTOMATIC',
  );
  /**
   Sonatype's answer.
   */
  const response = await fetch(
    url,
    {
      method: 'POST',
      headers: { Authorization: authorization, },
      body: form,
    },
  );
  /**
   The deployment id, or what went wrong.
   */
  const answered = (await response.text()).trim();
  if (!response.ok)
    throw new Error(`Sonatype upload failed (${String(response.status,)}): ${answered}`,);
  if (answered === '')
    throw new Error('Sonatype upload returned an empty deployment ID',);
  return answered;
}

/**
 Asks where a deployment stands.

 @param deploymentId - Deployment

 @param authorization - The `Authorization` header

 @returns The status Sonatype answered, parsed

 @throws {@link Error} When the request is refused or the answer is no JSON

 @example
 ```ts
 const status = await statusOf({ deploymentId, authorization, });
 ```
 */
async function statusOf(
  {
    deploymentId,
    authorization,
  }: {
    readonly deploymentId: string;
    readonly authorization: string;
  },
): Promise<unknown> {
  /**
   Where the deployment's status is asked.
   */
  const url = new URL(`${PUBLISHER_API}/status`,);
  /**
   The address's query.
   */
  const query = url.searchParams;
  query.set(
    'id',
    deploymentId,
  );
  /**
   Sonatype's answer.
   */
  const response = await fetch(
    url,
    {
      method: 'POST',
      headers: { Authorization: authorization, },
    },
  );
  /**
   Its body.
   */
  const text = await response.text();
  if (!response.ok)
    throw new Error(`Sonatype status request failed (${String(response.status,)}): ${text}`,);
  return JSON.parse(text,) as unknown;
}

/**
 Waits until a deployment is published.

 @param deploymentId - Deployment

 @param authorization - The `Authorization` header

 @throws {@link Error} When the deployment fails or does not publish in time

 @example
 ```ts
 await waitUntilPublished({ deploymentId, authorization, });
 ```
 */
async function waitUntilPublished(
  {
    deploymentId,
    authorization,
  }: {
    readonly deploymentId: string;
    readonly authorization: string;
  },
): Promise<void> {
  /**
   Every state printed so far, so only a change is said.
   */
  const printed: string[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- each request is made only after the one before it has answered and the interval has passed. */
  for (let attempt = 0; attempt < MAXIMUM_STATUS_ATTEMPTS; attempt += 1) {
    /**
     Where the deployment stands now.
     */
    const status = await statusOf({
      deploymentId,
      authorization,
    },);
    /**
     Its state.
     */
    const state = rawJsonTextOrEmpty(jsonAt({
      value: status,
      keys: ['deploymentState',],
    },),);
    if (state !== (printed.at(-1,) ?? '')) {
      say(`Deployment ${deploymentId}: ${state}`,);
      printed.push(state,);
    }
    if (state === 'PUBLISHED')
      return;
    if (state === 'FAILED')
      throw new Error(`Sonatype deployment failed: ${JSON.stringify(jsonAt({
        value: status,
        keys: ['errors',],
      },) ?? status,)}`,);
    await wait(STATUS_INTERVAL_MILLISECONDS,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  throw new Error(`Sonatype deployment ${deploymentId} did not publish before the workflow deadline`,);
}

/**
 Uploads the bundle and waits for Sonatype to publish it.

 @throws {@link Error} When anything the step needs is missing or Sonatype does not publish

 @example
 ```ts
 await publish();
 ```
 */
async function publish(): Promise<void> {
  /**
   The portal token's two halves.
   */
  const username = filledEnvironment('MAVEN_CENTRAL_USERNAME',);
  /**
   The second half.
   */
  const password = filledEnvironment('MAVEN_CENTRAL_PASSWORD',);
  /**
   The version being published.
   */
  const version = filledEnvironment('VERSION',);
  /**
   The bearer token the API takes: both halves, joined and in base64.
   */
  const authorization = `Bearer ${Buffer.from(
    `${username}:${password}`,
    'utf8',
  )
    .toString('base64',)}`;
  /**
   The id of the deployment.
   */
  const deploymentId = await upload({
    bundlePath: bundlePathOf(version,),
    version,
    authorization,
  },);
  say(`Uploaded deployment ${deploymentId}`,);
  await waitUntilPublished({
    deploymentId,
    authorization,
  },);
  /**
   The run's summary file, when the runner gives one.
   */
  const summary = process.env
    .GITHUB_STEP_SUMMARY;
  if (summary !== undefined) {
    await appendFile(
      summary,
      `Published ${GROUP_ID}:${ARTIFACT_ID}:${version} as deployment ${deploymentId}.\n`,
    );
  }
}

await runStep(publish,);
